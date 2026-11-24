//! # Lemuria AAA Physics, Spatial BVH, Splat Convex-Hull Interaction & Siren Acoustic Engine
//!
//! Implements the deterministic gameplay simulation, continuous collision detection (CCD),
//! Pacejka "Magic Formula" vehicle dynamics, interactive 3D Gaussian Splat convex-hull picking/grabbing,
//! cache-aligned 32-byte `FlatBvhNode` acceleration structures, and Sabine RT60 spatial audio
//! decoding for the Siren Frequency DJ channel.

use super::*;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Quat, Vec3};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// 1. DETERMINISTIC 60HZ PHYSICS STEPPER, CCD & KINEMATIC CHARACTER CONTROLLER
// ============================================================================

/// Axis-Aligned Bounding Box used for broadphase spatial queries, BVH construction, and world geometry.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
pub struct Aabb {
    pub min: [f32; 3],
    pub _pad0: f32,
    pub max: [f32; 3],
    pub _pad1: f32,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self {
            min: min.to_array(),
            _pad0: 0.0,
            max: max.to_array(),
            _pad1: 0.0,
        }
    }

    #[inline]
    pub fn min_vec(&self) -> Vec3 {
        Vec3::from_array(self.min)
    }

    #[inline]
    pub fn max_vec(&self) -> Vec3 {
        Vec3::from_array(self.max)
    }

    #[inline]
    pub fn center(&self) -> Vec3 {
        (self.min_vec() + self.max_vec()) * 0.5
    }

    #[inline]
    pub fn half_extents(&self) -> Vec3 {
        (self.max_vec() - self.min_vec()) * 0.5
    }

    #[inline]
    pub fn union(&self, other: &Self) -> Self {
        Self::new(
            self.min_vec().min(other.min_vec()),
            self.max_vec().max(other.max_vec()),
        )
    }

    #[inline]
    pub fn surface_area(&self) -> f32 {
        let d = (self.max_vec() - self.min_vec()).max(Vec3::ZERO);
        2.0 * (d.x * d.y + d.y * d.z + d.z * d.x)
    }
}

/// Result of a Continuous Collision Detection (CCD) ray or sphere-sweep cast.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CcdSweepHit {
    /// Time of impact normalized in `[0.0, 1.0]` along the sweep displacement or ray length.
    pub toi: f32,
    /// World-space contact point at time of impact.
    pub impact_point: Vec3,
    /// Outward surface normal at impact point.
    pub normal: Vec3,
    /// Optional index of the hit collider or entity.
    pub collider_index: u32,
}

/// Kinematic Character Controller (KCC) with stair autostep and walkable slope sliding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KinematicCharacterController {
    pub position: Vec3,
    pub velocity: Vec3,
    pub capsule_radius: f32,
    pub capsule_half_height: f32,
    /// Maximum vertical obstacle height (in meters) the character can automatically step up.
    pub max_step_height: f32,
    /// Maximum walkable slope angle in radians (slopes steeper than this cause sliding).
    pub max_slope_angle_rad: f32,
    pub grounded: bool,
    pub ground_normal: Vec3,
}

impl Default for KinematicCharacterController {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 1.0, 0.0),
            velocity: Vec3::ZERO,
            capsule_radius: 0.4,
            capsule_half_height: 0.9,
            max_step_height: 0.35,
            max_slope_angle_rad: 45.0_f32.to_radians(),
            grounded: false,
            ground_normal: Vec3::Y,
        }
    }
}

impl KinematicCharacterController {
    pub fn new(position: Vec3, capsule_radius: f32, capsule_half_height: f32) -> Self {
        Self {
            position,
            capsule_radius,
            capsule_half_height,
            ..Self::default()
        }
    }

    /// Computes a slope-constrained velocity vector. If the surface normal is steeper than
    /// `max_slope_angle_rad`, projects the movement vector along the slide plane.
    pub fn compute_slope_slide(&self, desired_displacement: Vec3, surface_normal: Vec3) -> Vec3 {
        let n = surface_normal.normalize_or_zero();
        if n == Vec3::ZERO {
            return desired_displacement;
        }
        let cos_angle = n.dot(Vec3::Y).clamp(-1.0, 1.0);
        let slope_angle = cos_angle.acos();

        if slope_angle <= self.max_slope_angle_rad {
            // Walkable slope: project horizontal motion smoothly onto the slope tangent plane
            let into_surface = desired_displacement.dot(n);
            if into_surface < 0.0 {
                desired_displacement - n * into_surface
            } else {
                desired_displacement
            }
        } else {
            // Too steep to climb: remove any upward climb against the steep normal and slide down
            let slide_vec = desired_displacement - n * desired_displacement.dot(n);
            slide_vec
        }
    }
}

/// Fixed 60Hz deterministic physics accumulator with Continuous Collision Detection (CCD)
/// and Kinematic Character Controller (KCC) stepping.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeterministicPhysicsStepper {
    /// Fixed simulation delta time (default `1.0 / 60.0` seconds).
    pub fixed_dt: f32,
    /// Unconsumed frame delta time accumulator.
    pub accumulator: f32,
    /// Maximum substeps per frame to prevent spiral-of-death under heavy load.
    pub max_substeps: u32,
    /// Monotonically increasing deterministic tick counter.
    pub tick_count: u64,
    /// World gravity vector (m/s²).
    pub gravity: Vec3,
}

impl Default for DeterministicPhysicsStepper {
    fn default() -> Self {
        Self {
            fixed_dt: 1.0 / 60.0,
            accumulator: 0.0,
            max_substeps: 8,
            tick_count: 0,
            gravity: Vec3::new(0.0, -9.81, 0.0),
        }
    }
}

impl DeterministicPhysicsStepper {
    pub const FIXED_60HZ_DT: f32 = 1.0 / 60.0;

    pub fn new() -> Self {
        Self::default()
    }

    /// Advances the accumulator by `frame_dt` and executes deterministic 60Hz substeps.
    /// Returns the number of fixed substeps executed and the interpolation alpha in `[0.0, 1.0)`.
    pub fn accumulate_and_step<F>(&mut self, frame_dt: f32, mut step_fn: F) -> (u32, f32)
    where
        F: FnMut(f32, u64),
    {
        let clamped_dt = frame_dt.max(0.0).min(self.fixed_dt * (self.max_substeps as f32));
        self.accumulator += clamped_dt;

        let mut steps_executed = 0;
        while self.accumulator >= self.fixed_dt && steps_executed < self.max_substeps {
            self.tick_count += 1;
            step_fn(self.fixed_dt, self.tick_count);
            self.accumulator -= self.fixed_dt;
            steps_executed += 1;
        }

        let alpha = (self.accumulator / self.fixed_dt).clamp(0.0, 1.0);
        (steps_executed, alpha)
    }

    /// Performs a Continuous Collision Detection (CCD) ray or sphere-inflated ray sweep against an AABB
    /// using the slab method, returning the earliest Time of Impact (`toi` in `[0.0, 1.0]`) and normal.
    pub fn ccd_sweep_sphere_aabb(
        ray_origin: Vec3,
        ray_displacement: Vec3,
        sphere_radius: f32,
        target_aabb: &Aabb,
        collider_index: u32,
    ) -> Option<CcdSweepHit> {
        let expanded_min = target_aabb.min_vec() - Vec3::splat(sphere_radius);
        let expanded_max = target_aabb.max_vec() + Vec3::splat(sphere_radius);

        let mut t_min = 0.0_f32;
        let mut t_max = 1.0_f32;
        let mut hit_normal = Vec3::ZERO;

        for axis in 0..3 {
            let orig = ray_origin[axis];
            let dir = ray_displacement[axis];
            let b_min = expanded_min[axis];
            let b_max = expanded_max[axis];

            if dir.abs() < 1e-7 {
                if orig < b_min || orig > b_max {
                    return None;
                }
            } else {
                let inv_d = 1.0 / dir;
                let mut t1 = (b_min - orig) * inv_d;
                let mut t2 = (b_max - orig) * inv_d;
                let mut axis_normal = Vec3::ZERO;
                axis_normal[axis] = if inv_d >= 0.0 { -1.0 } else { 1.0 };

                if t1 > t2 {
                    core::mem::swap(&mut t1, &mut t2);
                }

                if t1 > t_min {
                    t_min = t1;
                    hit_normal = axis_normal;
                }
                t_max = t_max.min(t2);

                if t_min > t_max {
                    return None;
                }
            }
        }

        if t_min <= 1.0 && t_max >= 0.0 {
            let impact_point = ray_origin + ray_displacement * t_min;
            // If started slightly inside expanded box, derive outward normal from closest face
            let normal = if hit_normal == Vec3::ZERO {
                let center = (expanded_min + expanded_max) * 0.5;
                let rel = impact_point - center;
                let half = (expanded_max - expanded_min) * 0.5;
                let dx = (rel.x.abs() - half.x).abs();
                let dy = (rel.y.abs() - half.y).abs();
                let dz = (rel.z.abs() - half.z).abs();
                if dx <= dy && dx <= dz {
                    Vec3::new(rel.x.signum(), 0.0, 0.0)
                } else if dy <= dz {
                    Vec3::new(0.0, rel.y.signum(), 0.0)
                } else {
                    Vec3::new(0.0, 0.0, rel.z.signum())
                }
            } else {
                hit_normal
            };

            Some(CcdSweepHit {
                toi: t_min,
                impact_point,
                normal,
                collider_index,
            })
        } else {
            None
        }
    }

    /// Steps a `KinematicCharacterController` over `dt` against world static AABBs,
    /// handling CCD sweep, stair autostep, and steep slope sliding.
    pub fn step_character_controller(
        &self,
        kcc: &mut KinematicCharacterController,
        desired_horizontal_vel: Vec3,
        world_aabbs: &[Aabb],
        dt: f32,
    ) {
        // Apply gravity if not grounded
        if !kcc.grounded {
            kcc.velocity += self.gravity * dt;
        } else if kcc.velocity.y < 0.0 {
            kcc.velocity.y = 0.0;
        }

        kcc.velocity.x = desired_horizontal_vel.x;
        kcc.velocity.z = desired_horizontal_vel.z;

        let displacement = kcc.velocity * dt;
        let mut earliest_hit: Option<CcdSweepHit> = None;

        for (idx, aabb) in world_aabbs.iter().enumerate() {
            if let Some(hit) = Self::ccd_sweep_sphere_aabb(
                kcc.position,
                displacement,
                kcc.capsule_radius,
                aabb,
                idx as u32,
            ) {
                if earliest_hit.map_or(true, |prev| hit.toi < prev.toi) {
                    earliest_hit = Some(hit);
                }
            }
        }

        if let Some(hit) = earliest_hit {
            let safe_move = displacement * (hit.toi - 1e-4).max(0.0);
            kcc.position += safe_move;
            let remaining = displacement * (1.0 - hit.toi);

            // Check if obstacle is a vertical wall/curb eligible for stair autostep
            let is_wall_like = hit.normal.y.abs() < 0.25;
            if is_wall_like && kcc.grounded {
                let obstacle_aabb = &world_aabbs[hit.collider_index as usize];
                let foot_y = kcc.position.y - kcc.capsule_radius;
                let step_needed = obstacle_aabb.max_vec().y - foot_y;

                if step_needed > 0.0 && step_needed <= kcc.max_step_height {
                    // Autostep up onto the ledge and advance remaining horizontal travel
                    kcc.position.y += step_needed + 0.01;
                    kcc.position.x += remaining.x;
                    kcc.position.z += remaining.z;
                    kcc.grounded = true;
                    kcc.ground_normal = Vec3::Y;
                    return;
                }
            }

            // Otherwise apply slope sliding along the hit surface
            let slid = kcc.compute_slope_slide(remaining, hit.normal);
            kcc.position += slid;

            if hit.normal.dot(Vec3::Y) >= kcc.max_slope_angle_rad.cos() {
                kcc.grounded = true;
                kcc.ground_normal = hit.normal;
                if kcc.velocity.y < 0.0 {
                    kcc.velocity.y = 0.0;
                }
            } else {
                kcc.grounded = false;
            }
        } else {
            kcc.position += displacement;
            kcc.grounded = false;
        }
    }
}

// ============================================================================
// 2. PACEJKA "MAGIC FORMULA" VEHICLE DYNAMICS
// ============================================================================

/// Pacejka "Magic Formula" empirical tire coefficients:
/// $y(x) = D \sin(C \arctan(B x - E (B x - \arctan(B x))))$
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PacejkaCoefficients {
    /// Stiffness factor ($B$)
    pub b_stiffness: f32,
    /// Shape factor ($C$)
    pub c_shape: f32,
    /// Peak value factor ($D$, peak friction coefficient $\mu$)
    pub d_peak: f32,
    /// Curvature factor ($E$)
    pub e_curvature: f32,
}

impl PacejkaCoefficients {
    /// Dry tarmac performance street tire preset (GTA-grade grip).
    pub fn dry_tarmac_radial() -> Self {
        Self {
            b_stiffness: 10.0,
            c_shape: 1.9,
            d_peak: 1.15,
            e_curvature: 0.97,
        }
    }

    /// Evaluates the normalized Pacejka Magic Formula for a given slip input $x$
    /// (slip angle in radians for lateral force, or slip ratio for longitudinal force),
    /// scaled by vertical tire load $F_z$ (in Newtons).
    #[inline]
    pub fn evaluate_force(&self, slip_x: f32, normal_load_n: f32) -> f32 {
        if normal_load_n <= 0.0 {
            return 0.0;
        }
        let bx = self.b_stiffness * slip_x;
        let inner = bx - self.e_curvature * (bx - bx.atan());
        let normalized_mu = self.d_peak * (self.c_shape * inner.atan()).sin();
        normalized_mu * normal_load_n
    }
}

/// Individual wheel & spring-damper suspension state.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WheelSuspensionState {
    /// Wheel attachment offset in chassis local coordinates.
    pub local_mount_offset: Vec3,
    /// Uncompressed suspension rest length (m).
    pub rest_length: f32,
    /// Current suspension length (m).
    pub current_length: f32,
    /// Spring stiffness $k$ (N/m).
    pub spring_stiffness: f32,
    /// Damper rate $c$ (N·s/m).
    pub damper_rate: f32,
    /// Wheel radius (m).
    pub wheel_radius: f32,
    /// Angular spin velocity $\omega$ (rad/s).
    pub angular_velocity: f32,
    /// Whether this wheel is steerable (front axle).
    pub is_steerable: bool,
    /// Whether this wheel receives engine drive torque.
    pub is_driven: bool,
}

impl WheelSuspensionState {
    /// Computes vertical suspension normal load $F_z$ from compression and vertical compression velocity.
    #[inline]
    pub fn compute_normal_load(&mut self, new_length: f32, dt: f32) -> f32 {
        let clamped_len = new_length.clamp(0.0, self.rest_length);
        let compression = self.rest_length - clamped_len;
        if compression <= 0.0 {
            self.current_length = self.rest_length;
            return 0.0;
        }
        let compression_vel = if dt > 1e-6 {
            (self.current_length - clamped_len) / dt
        } else {
            0.0
        };
        self.current_length = clamped_len;
        let spring_force = compression * self.spring_stiffness;
        let damper_force = compression_vel * self.damper_rate;
        (spring_force + damper_force).max(0.0)
    }
}

/// Full 4-wheel Pacejka vehicle dynamics solver for AAA open-world driving simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacejkaVehicleDynamics {
    pub chassis_mass_kg: f32,
    pub yaw_inertia: f32,
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub lateral_tire_model: PacejkaCoefficients,
    pub longitudinal_tire_model: PacejkaCoefficients,
    pub wheels: [WheelSuspensionState; 4],
    pub max_steer_angle_rad: f32,
    pub max_engine_torque_nm: f32,
    pub max_brake_torque_nm: f32,
}

impl Default for PacejkaVehicleDynamics {
    fn default() -> Self {
        let make_wheel = |offset: Vec3, steerable: bool, driven: bool| WheelSuspensionState {
            local_mount_offset: offset,
            rest_length: 0.45,
            current_length: 0.30,
            spring_stiffness: 35_000.0,
            damper_rate: 4_200.0,
            wheel_radius: 0.34,
            angular_velocity: 0.0,
            is_steerable: steerable,
            is_driven: driven,
        };

        Self {
            chassis_mass_kg: 1_550.0,
            yaw_inertia: 2_600.0,
            position: Vec3::new(0.0, 0.65, 0.0),
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            lateral_tire_model: PacejkaCoefficients::dry_tarmac_radial(),
            longitudinal_tire_model: PacejkaCoefficients {
                b_stiffness: 11.5,
                c_shape: 1.65,
                d_peak: 1.20,
                e_curvature: 0.95,
            },
            wheels: [
                make_wheel(Vec3::new(-0.85, 0.0, 1.35), true, false),  // Front-Left
                make_wheel(Vec3::new(0.85, 0.0, 1.35), true, false),   // Front-Right
                make_wheel(Vec3::new(-0.85, 0.0, -1.35), false, true), // Rear-Left
                make_wheel(Vec3::new(0.85, 0.0, -1.35), false, true),  // Rear-Right
            ],
            max_steer_angle_rad: 32.0_f32.to_radians(),
            max_engine_torque_nm: 3_800.0,
            max_brake_torque_nm: 5_200.0,
        }
    }
}

impl PacejkaVehicleDynamics {
    pub fn new() -> Self {
        Self::default()
    }

    /// Computes longitudinal slip ratio $\kappa$ and lateral slip angle $\alpha$ (radians)
    /// for a wheel given local forward speed $v_x$, lateral speed $v_y$, and wheel spin $\omega \cdot R$.
    #[inline]
    pub fn compute_wheel_slips(
        v_longitudinal: f32,
        v_lateral: f32,
        wheel_angular_vel: f32,
        wheel_radius: f32,
    ) -> (f32, f32) {
        let v_wheel = wheel_angular_vel * wheel_radius;
        let denom = v_longitudinal.abs().max(1.0);
        let slip_ratio = ((v_wheel - v_longitudinal) / denom).clamp(-1.0, 1.0);
        let slip_angle = (-v_lateral).atan2(v_longitudinal.abs().max(0.5));
        (slip_ratio, slip_angle)
    }

    /// Integrates vehicle suspension, Pacejka tire forces, steering (`[-1.0, 1.0]`),
    /// throttle (`[0.0, 1.0]`), and brake (`[0.0, 1.0]`) over `dt` seconds on a ground plane at `ground_y`.
    pub fn step_vehicle(
        &mut self,
        steer_input: f32,
        throttle_input: f32,
        brake_input: f32,
        ground_y: f32,
        dt: f32,
    ) {
        if dt <= 0.0 {
            return;
        }
        let steer_angle = steer_input.clamp(-1.0, 1.0) * self.max_steer_angle_rad;
        let throttle = throttle_input.clamp(0.0, 1.0);
        let brake = brake_input.clamp(0.0, 1.0);

        let mut total_force = Vec3::new(0.0, -9.81 * self.chassis_mass_kg, 0.0);
        let mut total_yaw_torque = 0.0_f32;
        let wheel_inertia = 1.4_f32;

        for wheel in &mut self.wheels {
            let world_mount = self.position + self.rotation * wheel.local_mount_offset;
            let ray_dist_to_ground = (world_mount.y - ground_y) - wheel.wheel_radius;
            let normal_load = wheel.compute_normal_load(ray_dist_to_ground, dt);

            if normal_load > 0.0 {
                // Upward suspension force
                total_force.y += normal_load;

                // Wheel orientation in world space
                let wheel_rot = if wheel.is_steerable {
                    self.rotation * Quat::from_rotation_y(-steer_angle)
                } else {
                    self.rotation
                };
                let wheel_forward = wheel_rot * Vec3::Z;
                let wheel_right = wheel_rot * Vec3::X;

                // Point velocity of wheel patch in world space
                let r_arm = wheel.local_mount_offset;
                let patch_local_vel =
                    self.rotation.inverse() * self.linear_velocity + self.angular_velocity.cross(r_arm);
                let patch_world_vel = self.rotation * patch_local_vel;

                let v_long = patch_world_vel.dot(wheel_forward);
                let v_lat = patch_world_vel.dot(wheel_right);

                // Apply drive and brake torques to wheel angular velocity before slip evaluation
                let drive_torque = if wheel.is_driven {
                    throttle * self.max_engine_torque_nm
                } else {
                    0.0
                };
                let brake_sign = if wheel.angular_velocity.abs() > 1e-3 {
                    -wheel.angular_velocity.signum()
                } else {
                    0.0
                };
                let brake_torque = brake * self.max_brake_torque_nm * brake_sign;
                wheel.angular_velocity += ((drive_torque + brake_torque) / wheel_inertia) * dt;

                let (slip_ratio, slip_angle) = Self::compute_wheel_slips(
                    v_long,
                    v_lat,
                    wheel.angular_velocity,
                    wheel.wheel_radius,
                );

                let f_long = self
                    .longitudinal_tire_model
                    .evaluate_force(slip_ratio, normal_load);
                let f_lat = self
                    .lateral_tire_model
                    .evaluate_force(slip_angle, normal_load);

                // Road reaction torque back onto the spinning wheel
                wheel.angular_velocity -= ((f_long * wheel.wheel_radius) / wheel_inertia) * dt * 0.15;

                let tire_world_force = wheel_forward * f_long + wheel_right * f_lat;
                total_force += tire_world_force;

                // Yaw torque around chassis Y axis
                let world_arm = self.rotation * wheel.local_mount_offset;
                total_yaw_torque += world_arm.cross(tire_world_force).y;
            }
        }

        // Integrate linear and angular velocities
        let accel = total_force / self.chassis_mass_kg;
        self.linear_velocity += accel * dt;
        // Aerodynamic drag
        self.linear_velocity *= (1.0 - 0.08 * dt).max(0.0);

        let yaw_accel = total_yaw_torque / self.yaw_inertia;
        self.angular_velocity.y += yaw_accel * dt;
        self.angular_velocity.y *= (1.0 - 0.6 * dt).max(0.0);

        self.position += self.linear_velocity * dt;
        if self.position.y < ground_y + 0.35 {
            self.position.y = ground_y + 0.35;
            if self.linear_velocity.y < 0.0 {
                self.linear_velocity.y = 0.0;
            }
        }

        let delta_yaw = Quat::from_rotation_y(self.angular_velocity.y * dt);
        self.rotation = (delta_yaw * self.rotation).normalize();
    }
}

// ============================================================================
// 3. SPLAT CONVEX HULL COLLIDER (STOREFRONT SHELF PICKING, GRAB & CART DROP)
// ============================================================================

/// Result of a raycast or VR hand-grab against a `SplatShelfProduct` convex-hull proxy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplatRaycastHit {
    pub entity_id: Uuid,
    pub sku_id: String,
    pub distance: f32,
    pub hit_point_world: Vec3,
    pub hit_normal_world: Vec3,
    pub is_service_totem: bool,
}

/// Interactive state for a customer grabbing, inspecting, and dropping a 3D Gaussian Splat
/// product or Service Totem into their shopping cart in browser or VR.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplatConvexHullCollider {
    /// Currently held `SplatShelfProduct` entity ID, if any.
    pub grabbed_entity_id: Option<Uuid>,
    /// Shopping cart AABB zone in world coordinates.
    pub cart_drop_zone: Aabb,
    /// SKUs successfully dropped into the customer's cart.
    pub cart_sku_items: Vec<String>,
}

impl SplatConvexHullCollider {
    pub fn new(cart_drop_zone: Aabb) -> Self {
        Self {
            grabbed_entity_id: None,
            cart_drop_zone,
            cart_sku_items: Vec::new(),
        }
    }

    /// Computes the world-space AABB enclosing an oriented `SplatShelfProduct` convex hull proxy.
    pub fn world_aabb_for_product(product: &SplatShelfProduct) -> Aabb {
        let rot_mat = Mat3::from_quat(product.rotation);
        let abs_mat = Mat3::from_cols(
            rot_mat.x_axis.abs(),
            rot_mat.y_axis.abs(),
            rot_mat.z_axis.abs(),
        );
        let world_extents = abs_mat * product.convex_hull_half_extents;
        Aabb::new(
            product.position - world_extents,
            product.position + world_extents,
        )
    }

    /// Performs an exact oriented bounding box / convex-hull proxy raycast against a single `SplatShelfProduct`.
    pub fn raycast_product(
        ray_origin: Vec3,
        ray_dir: Vec3,
        max_distance: f32,
        product: &SplatShelfProduct,
    ) -> Option<SplatRaycastHit> {
        let dir_norm = ray_dir.normalize_or_zero();
        if dir_norm == Vec3::ZERO {
            return None;
        }

        // Transform ray into the product's local convex-hull coordinate frame
        let inv_rot = product.rotation.inverse();
        let local_origin = inv_rot * (ray_origin - product.position);
        let local_dir = inv_rot * dir_norm;

        let local_aabb = Aabb::new(
            -product.convex_hull_half_extents,
            product.convex_hull_half_extents,
        );

        let hit = DeterministicPhysicsStepper::ccd_sweep_sphere_aabb(
            local_origin,
            local_dir * max_distance,
            0.0,
            &local_aabb,
            0,
        )?;

        let distance = hit.toi * max_distance;
        let hit_point_world = ray_origin + dir_norm * distance;
        let hit_normal_world = (product.rotation * hit.normal).normalize_or_zero();

        Some(SplatRaycastHit {
            entity_id: product.entity_id,
            sku_id: product.sku_id.clone(),
            distance,
            hit_point_world,
            hit_normal_world,
            is_service_totem: product.is_service_totem,
        })
    }

    /// Raycasts against all `SplatShelfProduct`s in `LemuriaEcsWorld` and returns the closest hit.
    pub fn raycast_shelf_products(
        world: &LemuriaEcsWorld,
        ray_origin: Vec3,
        ray_dir: Vec3,
        max_distance: f32,
    ) -> Option<SplatRaycastHit> {
        let mut closest: Option<SplatRaycastHit> = None;
        for product in &world.splat_products {
            if let Some(hit) = Self::raycast_product(ray_origin, ray_dir, max_distance, product) {
                if closest.as_ref().map_or(true, |c| hit.distance < c.distance) {
                    closest = Some(hit);
                }
            }
        }
        closest
    }

    /// Tests if a VR hand sphere (`hand_pos`, `grab_radius`) intersects a `SplatShelfProduct`'s
    /// oriented convex-hull proxy and grabs it.
    pub fn try_grab_with_hand(
        &mut self,
        world: &LemuriaEcsWorld,
        hand_pos: Vec3,
        grab_radius: f32,
    ) -> Option<Uuid> {
        let mut best_id = None;
        let mut best_dist_sq = f32::MAX;

        for product in &world.splat_products {
            let inv_rot = product.rotation.inverse();
            let local_hand = inv_rot * (hand_pos - product.position);
            let clamped = local_hand.clamp(
                -product.convex_hull_half_extents,
                product.convex_hull_half_extents,
            );
            let dist_sq = local_hand.distance_squared(clamped);
            if dist_sq <= grab_radius * grab_radius && dist_sq < best_dist_sq {
                best_dist_sq = dist_sq;
                best_id = Some(product.entity_id);
            }
        }

        if best_id.is_some() {
            self.grabbed_entity_id = best_id;
        }
        best_id
    }

    /// Updates the pose of the currently grabbed `SplatShelfProduct` during customer inspection,
    /// and if released inside `cart_drop_zone`, adds its SKU to `cart_sku_items`.
    pub fn update_or_release_grabbed_product(
        &mut self,
        world: &mut LemuriaEcsWorld,
        hand_pos: Vec3,
        hand_rot: Quat,
        release_into_cart: bool,
    ) -> Option<String> {
        let target_id = self.grabbed_entity_id?;
        let product = world
            .splat_products
            .iter_mut()
            .find(|p| p.entity_id == target_id)?;

        product.position = hand_pos;
        product.rotation = hand_rot;

        if release_into_cart {
            self.grabbed_entity_id = None;
            let min = self.cart_drop_zone.min_vec();
            let max = self.cart_drop_zone.max_vec();
            if hand_pos.cmpge(min).all() && hand_pos.cmple(max).all() {
                self.cart_sku_items.push(product.sku_id.clone());
                return Some(product.sku_id.clone());
            }
        }
        None
    }
}

// ============================================================================
// 4. FLAT BVH BUILDER & FAST SLAB RAY INTERSECTION (32-BYTE CACHE-ALIGNED)
// ============================================================================

/// Builds a contiguous array of 32-byte `FlatBvhNode`s from entity AABBs using median centroid
/// partitioning and performs fast ray-AABB slab traversal.
pub struct FlatBvhBuilder;

impl FlatBvhBuilder {
    /// Builds a flat, pointerless BVH array (`Vec<FlatBvhNode>`) and reordered primitive index list
    /// from a slice of entity `Aabb`s.
    ///
    /// Convention for `FlatBvhNode` (32 bytes):
    /// - Leaf node (`primitive_count > 0`): `left_first` is the starting index in the returned `primitive_indices` slice.
    /// - Internal node (`primitive_count == 0`): `left_first` is the index of the left child node, and `left_first + 1` is the right child node.
    pub fn build(primitive_aabbs: &[Aabb]) -> (Vec<FlatBvhNode>, Vec<u32>) {
        if primitive_aabbs.is_empty() {
            return (Vec::new(), Vec::new());
        }

        let mut primitive_indices: Vec<u32> = (0..primitive_aabbs.len() as u32).collect();
        let mut nodes = Vec::with_capacity(primitive_aabbs.len() * 2);

        // Push root node placeholder at index 0
        nodes.push(FlatBvhNode::zeroed());
        Self::build_recursive(
            primitive_aabbs,
            &mut primitive_indices,
            &mut nodes,
            0,
            0,
            primitive_aabbs.len() as u32,
        );

        (nodes, primitive_indices)
    }

    fn build_recursive(
        aabbs: &[Aabb],
        indices: &mut [u32],
        nodes: &mut Vec<FlatBvhNode>,
        node_idx: usize,
        first_prim: u32,
        prim_count: u32,
    ) {
        let start = first_prim as usize;
        let end = (first_prim + prim_count) as usize;

        let mut bounds = aabbs[indices[start] as usize];
        for &idx in &indices[start + 1..end] {
            bounds = bounds.union(&aabbs[idx as usize]);
        }

        // Leaf threshold: 2 primitives or fewer
        if prim_count <= 2 {
            nodes[node_idx] = FlatBvhNode {
                aabb_min: bounds.min,
                left_first: first_prim,
                aabb_max: bounds.max,
                primitive_count: prim_count,
            };
            return;
        }

        // Split along largest extent axis at median centroid
        let extent = bounds.max_vec() - bounds.min_vec();
        let axis = if extent.x >= extent.y && extent.x >= extent.z {
            0
        } else if extent.y >= extent.z {
            1
        } else {
            2
        };

        let slice = &mut indices[start..end];
        slice.sort_unstable_by(|&a, &b| {
            let ca = aabbs[a as usize].center()[axis];
            let cb = aabbs[b as usize].center()[axis];
            ca.partial_cmp(&cb).unwrap_or(core::cmp::Ordering::Equal)
        });

        let left_count = prim_count / 2;
        let right_count = prim_count - left_count;

        let left_child_idx = nodes.len() as u32;
        nodes.push(FlatBvhNode::zeroed());
        nodes.push(FlatBvhNode::zeroed());

        nodes[node_idx] = FlatBvhNode {
            aabb_min: bounds.min,
            left_first: left_child_idx,
            aabb_max: bounds.max,
            primitive_count: 0, // Internal node marker
        };

        Self::build_recursive(
            aabbs,
            indices,
            nodes,
            left_child_idx as usize,
            first_prim,
            left_count,
        );
        Self::build_recursive(
            aabbs,
            indices,
            nodes,
            (left_child_idx + 1) as usize,
            first_prim + left_count,
            right_count,
        );
    }

    /// Fast branchless ray-AABB slab test against a 32-byte `FlatBvhNode`.
    /// Returns `Some(t_enter)` if the ray intersects the node within `[0.0, max_t]`.
    #[inline]
    pub fn ray_intersect_node_slab(
        node: &FlatBvhNode,
        ray_origin: Vec3,
        inv_ray_dir: Vec3,
        max_t: f32,
    ) -> Option<f32> {
        let min = Vec3::from_array(node.aabb_min);
        let max = Vec3::from_array(node.aabb_max);

        let t1 = (min - ray_origin) * inv_ray_dir;
        let t2 = (max - ray_origin) * inv_ray_dir;

        let tmin_v = t1.min(t2);
        let tmax_v = t1.max(t2);

        let t_enter = tmin_v.x.max(tmin_v.y).max(tmin_v.z).max(0.0);
        let t_exit = tmax_v.x.min(tmax_v.y).min(tmax_v.z).min(max_t);

        if t_enter <= t_exit {
            Some(t_enter)
        } else {
            None
        }
    }

    /// Traverses the flat BVH for a ray and collects all hit primitive indices and their entry distances.
    pub fn traverse_ray(
        nodes: &[FlatBvhNode],
        primitive_indices: &[u32],
        primitive_aabbs: &[Aabb],
        ray_origin: Vec3,
        ray_dir: Vec3,
        max_t: f32,
    ) -> Vec<(u32, f32)> {
        let mut hits = Vec::new();
        if nodes.is_empty() {
            return hits;
        }

        let safe_inv = Vec3::new(
            if ray_dir.x.abs() > 1e-8 { 1.0 / ray_dir.x } else { f32::INFINITY.copysign(ray_dir.x) },
            if ray_dir.y.abs() > 1e-8 { 1.0 / ray_dir.y } else { f32::INFINITY.copysign(ray_dir.y) },
            if ray_dir.z.abs() > 1e-8 { 1.0 / ray_dir.z } else { f32::INFINITY.copysign(ray_dir.z) },
        );

        let mut stack = [0u32; 64];
        let mut stack_ptr = 1usize;
        stack[0] = 0;

        while stack_ptr > 0 {
            stack_ptr -= 1;
            let node_idx = stack[stack_ptr] as usize;
            let node = &nodes[node_idx];

            if Self::ray_intersect_node_slab(node, ray_origin, safe_inv, max_t).is_some() {
                if node.primitive_count > 0 {
                    // Leaf node: test individual primitives
                    let start = node.left_first as usize;
                    let end = start + node.primitive_count as usize;
                    for &prim_id in &primitive_indices[start..end] {
                        let prim_aabb = &primitive_aabbs[prim_id as usize];
                        let leaf_proxy = FlatBvhNode {
                            aabb_min: prim_aabb.min,
                            left_first: 0,
                            aabb_max: prim_aabb.max,
                            primitive_count: 1,
                        };
                        if let Some(t_hit) =
                            Self::ray_intersect_node_slab(&leaf_proxy, ray_origin, safe_inv, max_t)
                        {
                            hits.push((prim_id, t_hit));
                        }
                    }
                } else if stack_ptr + 2 <= stack.len() {
                    let left = node.left_first;
                    stack[stack_ptr] = left + 1;
                    stack[stack_ptr + 1] = left;
                    stack_ptr += 2;
                }
            }
        }

        hits.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal));
        hits
    }
}

// ============================================================================
// 5. SIREN ACOUSTIC ENGINE (SIREN FREQUENCY CHANNEL & KUROSHIO SONAR RELAY)
// ============================================================================

/// Standardized Siren Frequency Channel presets replacing the retired legacy radio widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SirenFrequencyChannel {
    /// Channel 0: Guardians Creed Theater OST (`siren:frequency:guardians-creed`, 108.4 MHz)
    GuardiansCreedOst,
    /// Channel 1: Kuroshio Gyre Tactical Command & Sonar Relay (`siren:frequency:tactical-command`, 144.8 MHz)
    TacticalSonarCommand,
    /// Channel 2: Deep Pelagic Synthwave Relay (`siren:frequency:deep-gyre`, 96.2 MHz)
    DeepPelagicSynth,
}

impl SirenFrequencyChannel {
    pub fn from_code(code: u32) -> Self {
        match code {
            0 => Self::GuardiansCreedOst,
            1 => Self::TacticalSonarCommand,
            _ => Self::DeepPelagicSynth,
        }
    }

    pub fn topic(&self) -> &'static str {
        match self {
            Self::GuardiansCreedOst => atlantis_protocol::topics::SIREN_THEATER_OST,
            Self::TacticalSonarCommand => atlantis_protocol::topics::SIREN_TACTICAL_COMMS,
            Self::DeepPelagicSynth => atlantis_protocol::topics::SIREN_DEEP_GYRE_SYNTH,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::GuardiansCreedOst => "GUARDIANS CREED // THEATER OST",
            Self::TacticalSonarCommand => "KUROSHIO SONAR // TACTICAL COMMS",
            Self::DeepPelagicSynth => "PELAGIC GYRE // DEEP SYNTH",
        }
    }

    pub fn carrier_freq_mhz(&self) -> f32 {
        match self {
            Self::GuardiansCreedOst => 108.4,
            Self::TacticalSonarCommand => 144.8,
            Self::DeepPelagicSynth => 96.2,
        }
    }

    pub fn audio_stream_uri(&self) -> &'static str {
        match self {
            Self::GuardiansCreedOst
            | Self::TacticalSonarCommand
            | Self::DeepPelagicSynth => "assets/audio/guardians_creed_spiritual_rap_ost.mp3",
        }
    }
}

/// Network audio frame broadcast over the dedicated Siren Frequency Channel (`siren:frequency:*`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SirenFrequencyFrame {
    pub sequence_number: u64,
    pub sample_rate_hz: u32,
    pub channels: u8,
    /// Emitter 3D world position (e.g., Frontline Sector Totem or MCV Command Relay).
    pub emitter_position: Vec3,
    /// Quantized 16-bit PCM payload (`i16` little-endian samples) to be decoded into normalized `f32` PCM.
    pub pcm16_payload: Vec<i16>,
}

/// Acoustic room geometry and material absorption profile for Sabine RT60 reverberation.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AcousticRoomProfile {
    /// Total interior room volume $V$ in cubic meters ($m^3$).
    pub volume_m3: f32,
    /// Total interior boundary surface area $S$ in square meters ($m^2$).
    pub surface_area_m2: f32,
    /// Average Sabine absorption coefficient $\bar{\alpha} \in (0.0, 1.0]$.
    pub average_absorption_alpha: f32,
    /// Reference distance $d_0$ (m) where distance attenuation begins.
    pub ref_distance_m: f32,
    /// Rolloff factor for inverse-distance spatial attenuation.
    pub rolloff_factor: f32,
}

impl AcousticRoomProfile {
    /// Default acoustic preset for an Atlantis / Nautilus Command Theater & Nightclub.
    pub fn nautilus_nightclub() -> Self {
        Self {
            volume_m3: 1_800.0,
            surface_area_m2: 950.0,
            average_absorption_alpha: 0.28,
            ref_distance_m: 2.5,
            rolloff_factor: 1.0,
        }
    }

    /// Acoustic preset for the Sovereign Cinema Theater viewing hall (`:8085/tr7n7t7`).
    pub fn cinema_theater() -> Self {
        Self {
            volume_m3: 960.0,
            surface_area_m2: 640.0,
            average_absorption_alpha: 0.34,
            ref_distance_m: 3.0,
            rolloff_factor: 0.85,
        }
    }
}

/// Decodes incoming `SirenFrequencyFrame` packets and applies 3D positional distance attenuation,
/// Sabine RT60 reverberation tail synthesis, and Kuroshio Gyre Sonar Relay channel routing.
#[derive(Debug, Clone)]
pub struct SirenAcousticEngine {
    pub room: AcousticRoomProfile,
    pub active_channel: SirenFrequencyChannel,
    pub stream_playing: bool,
    pub frames_relayed: u64,
    pub last_rms_level: f32,
    reverb_delay_line: Vec<f32>,
    delay_cursor: usize,
}

impl SirenAcousticEngine {
    pub fn new(room: AcousticRoomProfile, delay_samples: usize) -> Self {
        Self {
            room,
            active_channel: SirenFrequencyChannel::GuardiansCreedOst,
            stream_playing: true,
            frames_relayed: 0,
            last_rms_level: 0.72,
            reverb_delay_line: vec![0.0; delay_samples.max(64)],
            delay_cursor: 0,
        }
    }

    /// Tunes the Siren Acoustic Engine to a specific `SirenFrequencyChannel`.
    pub fn tune_channel(&mut self, channel: SirenFrequencyChannel) {
        self.active_channel = channel;
    }

    /// Computes the Sabine reverberation time $RT_{60}$ (in seconds) required for sound energy
    /// to decay by 60 dB:
    /// $$RT_{60} = \frac{0.161 \cdot V}{S \cdot \bar{\alpha}}$$
    #[inline]
    pub fn compute_sabine_rt60(&self) -> f32 {
        let equivalent_absorption_area =
            (self.room.surface_area_m2 * self.room.average_absorption_alpha).max(1e-4);
        0.161 * self.room.volume_m3 / equivalent_absorption_area
    }

    /// Computes 3D positional inverse-distance attenuation gain in `[0.0, 1.0]`.
    #[inline]
    pub fn compute_distance_attenuation(&self, listener_pos: Vec3, emitter_pos: Vec3) -> f32 {
        let distance = listener_pos.distance(emitter_pos).max(self.room.ref_distance_m);
        let denom = self.room.ref_distance_m
            + self.room.rolloff_factor * (distance - self.room.ref_distance_m);
        (self.room.ref_distance_m / denom.max(1e-4)).clamp(0.0, 1.0)
    }

    /// Decodes a `SirenFrequencyFrame` from 16-bit integer PCM into normalized `[-1.0, 1.0]` float32
    /// samples, applying 3D distance attenuation and a feedback comb filter calibrated to the Sabine $RT_{60}$.
    pub fn decode_and_spatialize_frame(
        &mut self,
        frame: &SirenFrequencyFrame,
        listener_pos: Vec3,
    ) -> Vec<f32> {
        let direct_gain = self.compute_distance_attenuation(listener_pos, frame.emitter_position);
        let rt60 = self.compute_sabine_rt60().max(0.05);
        let sample_rate = frame.sample_rate_hz.max(8_000) as f32;
        let delay_len = self.reverb_delay_line.len();
        let loop_time_s = (delay_len as f32) / sample_rate;

        // Feedback gain g = 10^(-3 * tau / RT60) so energy decays by 60 dB over RT60 seconds
        let feedback_gain = 10.0_f32.powf((-3.0 * loop_time_s) / rt60).clamp(0.0, 0.98);
        let wet_mix = 0.25_f32;

        let mut output = Vec::with_capacity(frame.pcm16_payload.len());
        let mut sq_sum = 0.0_f32;
        for &pcm_i16 in &frame.pcm16_payload {
            let dry_sample = (pcm_i16 as f32) / 32768.0;
            let delayed = self.reverb_delay_line[self.delay_cursor];
            let new_delay_val = dry_sample * direct_gain + delayed * feedback_gain;
            self.reverb_delay_line[self.delay_cursor] = new_delay_val;
            self.delay_cursor = (self.delay_cursor + 1) % delay_len;

            let mixed = (dry_sample * direct_gain + delayed * wet_mix).clamp(-1.0, 1.0);
            sq_sum += mixed * mixed;
            output.push(mixed);
        }

        self.frames_relayed = self.frames_relayed.saturating_add(1);
        if !output.is_empty() {
            self.last_rms_level = (sq_sum / (output.len() as f32)).sqrt().clamp(0.05, 1.0);
        }

        output
    }
}

// ============================================================================
// 6. UNIT TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deterministic_60hz_stepper_and_ccd_kcc() {
        let mut stepper = DeterministicPhysicsStepper::new();
        let mut substeps_run = 0;

        // 51ms frame triggers 3 deterministic 60Hz substeps (3 * 16.6667ms = 50.0ms)
        let (steps, alpha) = stepper.accumulate_and_step(0.051, |_dt, _tick| {
            substeps_run += 1;
        });
        assert_eq!(steps, 3);
        assert_eq!(substeps_run, 3);
        assert_eq!(stepper.tick_count, 3);
        assert!((0.0..=1.0).contains(&alpha));

        // Test CCD sphere sweep against a wall AABB
        let wall = Aabb::new(Vec3::new(2.0, 0.0, -2.0), Vec3::new(3.0, 4.0, 2.0));
        let hit = DeterministicPhysicsStepper::ccd_sweep_sphere_aabb(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(5.0, 0.0, 0.0),
            0.4,
            &wall,
            0,
        )
        .expect("Expected CCD sphere sweep to hit wall");
        assert!(hit.toi > 0.0 && hit.toi < 1.0);
        assert_eq!(hit.normal, Vec3::new(-1.0, 0.0, 0.0));

        // Test KCC stair autostep over a 0.25m curb
        let mut kcc = KinematicCharacterController::new(Vec3::new(0.0, 0.4, 0.0), 0.4, 0.9);
        kcc.grounded = true;
        let curb = Aabb::new(Vec3::new(0.5, 0.0, -1.0), Vec3::new(2.0, 0.25, 1.0));
        stepper.step_character_controller(&mut kcc, Vec3::new(6.0, 0.0, 0.0), &[curb], 0.1);
        assert!(kcc.position.y > 0.60, "KCC should autostep up onto the 0.25m curb");
        assert!(kcc.grounded);
    }

    #[test]
    fn test_character_controller_controls_and_field_movement() {
        let stepper = DeterministicPhysicsStepper::new();
        let mut kcc = KinematicCharacterController::new(Vec3::new(0.0, 0.0, 0.0), 0.5, 1.0);

        // 1. Direct field displacement without obstacles translates exactly according to controls
        let move_input = Vec3::new(15.0, 0.0, -20.0);
        stepper.step_character_controller(&mut kcc, move_input, &[], 0.1);
        assert!((kcc.position.x - 1.5).abs() < 1e-4);
        assert!((kcc.position.z - (-2.0)).abs() < 1e-4);
        assert_eq!(kcc.velocity.x, 15.0);
        assert_eq!(kcc.velocity.z, -20.0);

        // 2. Walkable slope (normal tilted toward -Z) smoothly projects motion into surface
        let walk_normal = Vec3::new(0.0, 30.0_f32.to_radians().cos(), -30.0_f32.to_radians().sin()).normalize();
        let forward_into_slope = Vec3::new(0.0, 0.0, 5.0); // moving +Z into the tilted slope
        let slide = kcc.compute_slope_slide(forward_into_slope, walk_normal);
        assert!(slide.y > 0.0, "Character should climb upward along walkable slope tangent");

        // 3. Unwalkable cliff (75 deg normal) prevents climbing and slides along face
        let steep_normal = Vec3::new(0.0, 75.0_f32.to_radians().cos(), -75.0_f32.to_radians().sin()).normalize();
        let steep_slide = kcc.compute_slope_slide(forward_into_slope, steep_normal);
        assert!(steep_slide.dot(steep_normal).abs() < 1e-4, "Character should slide perpendicular to steep normal");
    }

    #[test]
    fn test_pacejka_magic_formula_and_vehicle_integration() {
        let tire = PacejkaCoefficients::dry_tarmac_radial();
        let normal_load = 4_000.0; // 4 kN vertical load
        let force_zero = tire.evaluate_force(0.0, normal_load);
        assert!(force_zero.abs() < 1e-4);

        let force_pos = tire.evaluate_force(0.12, normal_load);
        let force_neg = tire.evaluate_force(-0.12, normal_load);
        assert!(force_pos > 3_500.0);
        assert!((force_pos + force_neg).abs() < 1e-2, "Pacejka formula must be anti-symmetric");

        let mut vehicle = PacejkaVehicleDynamics::new();
        for _ in 0..30 {
            vehicle.step_vehicle(0.25, 0.85, 0.0, 0.0, 1.0 / 60.0);
        }
        assert!(
            vehicle.position.z > 0.05,
            "Vehicle should accelerate forward under positive throttle"
        );
        assert!(
            vehicle.angular_velocity.y.abs() > 0.0,
            "Vehicle should yaw when steering angle is applied under forward motion"
        );
    }

    #[test]
    fn test_splat_convex_hull_raycast_grab_and_cart_drop() {
        let mut world = LemuriaEcsWorld::new();
        let product_id = Uuid::new_v4();
        world.spawn_shelf_splat_product(SplatShelfProduct {
            entity_id: product_id,
            sku_id: "SKU-CORAL-ELIXIR-01".to_string(),
            splat_asset_uri: "lemuria://splats/coral_elixir.splat".to_string(),
            convex_hull_half_extents: Vec3::new(0.15, 0.25, 0.15),
            position: Vec3::new(0.0, 1.2, 2.0),
            rotation: Quat::IDENTITY,
            is_service_totem: false,
        });

        let cart_zone = Aabb::new(Vec3::new(-0.5, 0.0, 0.0), Vec3::new(0.5, 1.0, 1.0));
        let mut collider = SplatConvexHullCollider::new(cart_zone);

        // 1. Raycast from browser/VR camera toward shelf item
        let hit = SplatConvexHullCollider::raycast_shelf_products(
            &world,
            Vec3::new(0.0, 1.2, 0.0),
            Vec3::Z,
            10.0,
        )
        .expect("Ray should hit SplatShelfProduct convex hull proxy");
        assert_eq!(hit.entity_id, product_id);
        assert!((hit.distance - 1.85).abs() < 1e-3);

        // 2. Reach out and grab with VR hand
        let grabbed = collider
            .try_grab_with_hand(&world, Vec3::new(0.0, 1.2, 1.9), 0.2)
            .expect("VR hand should grab shelf product");
        assert_eq!(grabbed, product_id);

        // 3. Move hand into shopping cart drop zone and release
        let dropped_sku = collider
            .update_or_release_grabbed_product(
                &mut world,
                Vec3::new(0.0, 0.5, 0.5),
                Quat::IDENTITY,
                true,
            )
            .expect("Releasing inside cart zone should register SKU");
        assert_eq!(dropped_sku, "SKU-CORAL-ELIXIR-01");
        assert_eq!(collider.cart_sku_items.len(), 1);
    }

    #[test]
    fn test_flat_bvh_builder_and_slab_raycast() {
        assert_eq!(core::mem::size_of::<FlatBvhNode>(), 32);
        assert_eq!(core::mem::align_of::<FlatBvhNode>(), 32);

        let aabbs = vec![
            Aabb::new(Vec3::new(-1.0, -1.0, 2.0), Vec3::new(1.0, 1.0, 3.0)),
            Aabb::new(Vec3::new(-1.0, -1.0, 6.0), Vec3::new(1.0, 1.0, 7.0)),
            Aabb::new(Vec3::new(5.0, 5.0, 5.0), Vec3::new(6.0, 6.0, 6.0)),
            Aabb::new(Vec3::new(-1.0, -1.0, 10.0), Vec3::new(1.0, 1.0, 11.0)),
        ];

        let (nodes, prim_indices) = FlatBvhBuilder::build(&aabbs);
        assert!(!nodes.is_empty());
        assert_eq!(prim_indices.len(), 4);

        let hits = FlatBvhBuilder::traverse_ray(
            &nodes,
            &prim_indices,
            &aabbs,
            Vec3::ZERO,
            Vec3::Z,
            20.0,
        );
        assert_eq!(hits.len(), 3);
        assert_eq!(hits[0].0, 0);
        assert_eq!(hits[1].0, 1);
        assert_eq!(hits[2].0, 3);
    }

    #[test]
    fn test_siren_acoustic_engine_sabine_rt60_and_spatial_decode() {
        let room = AcousticRoomProfile::nautilus_nightclub();
        let mut engine = SirenAcousticEngine::new(room, 128);

        // Expected Sabine RT60 = (0.161 * 1800) / (950 * 0.28) = 289.8 / 266.0 ≈ 1.08947 s
        let rt60 = engine.compute_sabine_rt60();
        assert!((rt60 - 1.08947).abs() < 1e-3);

        let near_gain = engine.compute_distance_attenuation(Vec3::ZERO, Vec3::new(0.0, 0.0, 2.0));
        let far_gain = engine.compute_distance_attenuation(Vec3::ZERO, Vec3::new(0.0, 0.0, 25.0));
        assert!((near_gain - 1.0).abs() < 1e-4);
        assert!(far_gain < near_gain && far_gain > 0.0);

        let frame = SirenFrequencyFrame {
            sequence_number: 1,
            sample_rate_hz: 48_000,
            channels: 1,
            emitter_position: Vec3::new(0.0, 0.0, 5.0),
            pcm16_payload: vec![16384; 256],
        };

        let pcm_f32 = engine.decode_and_spatialize_frame(&frame, Vec3::ZERO);
        assert_eq!(pcm_f32.len(), 256);
        // Samples after the 128-sample delay line should include reverberation tail energy
        assert!(pcm_f32[200] > pcm_f32[0]);

        let cinema_engine = SirenAcousticEngine::new(AcousticRoomProfile::cinema_theater(), 128);
        let cinema_rt60 = cinema_engine.compute_sabine_rt60();
        assert!((0.5..=0.9).contains(&cinema_rt60));
    }
}
