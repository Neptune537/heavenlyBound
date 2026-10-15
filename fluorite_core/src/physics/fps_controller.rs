//! CoD Warzone Inspired First-Person Shooter (FPS) Controller.
//! Integrates snappy boots-on-the-ground locomotion (sprint, tactical sprint, tactical slide),
//! fluid weapon mechanics (ADS camera zoom, recoil bloom), hitscan/ballistics raycasting,
//! and seamless transition to Julian Vance's Seraphim winged aerial ascent.

use super::character_controller::CharacterController;
use super::world::PhysicsWorld;
use rapier3d::na::{Point3, Vector3};
use rapier3d::pipeline::QueryFilter;
use rapier3d::prelude::ColliderHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpsMovementState {
    Walking,
    Sprinting,
    TacticalSprinting,
    Sliding,
    InAir,
    SeraphimFlight,
}

#[derive(Debug, Clone)]
pub struct FpsControllerConfig {
    pub walk_speed: f32,
    pub sprint_speed: f32,
    pub tac_sprint_speed: f32,
    pub slide_initial_speed: f32,
    pub slide_friction: f32,
    pub slide_duration_max: f32,
    pub jump_impulse: f32,
    pub gravity: f32,
    pub ads_fov_multiplier: f32,
    pub hipfire_spread: f32,
    pub ads_spread: f32,
}

impl Default for FpsControllerConfig {
    fn default() -> Self {
        Self {
            walk_speed: 4.5,            // 4.5 m/s standard walk
            sprint_speed: 7.2,          // 7.2 m/s sprint
            tac_sprint_speed: 9.6,      // 9.6 m/s double-time tactical sprint
            slide_initial_speed: 10.5,  // 10.5 m/s initial slide impulse
            slide_friction: 8.0,        // Slide deceleration factor
            slide_duration_max: 1.2,    // 1.2s max slide cancel window
            jump_impulse: 5.5,          // 5.5 m/s jump takeoff
            gravity: 19.6,              // Snappy high-gravity (COD feel)
            ads_fov_multiplier: 0.75,   // 25% FOV reduction on ADS
            hipfire_spread: 0.05,       // Bullet dispersion radius
            ads_spread: 0.005,          // Precision ADS accuracy
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FpsInput {
    pub move_forward: f32, // -1.0 to 1.0
    pub move_right: f32,   // -1.0 to 1.0
    pub sprint: bool,
    pub tac_sprint: bool,
    pub crouch_slide: bool,
    pub jump: bool,
    pub ads: bool,
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Debug, Clone)]
pub struct HitscanResult {
    pub hit: bool,
    pub hit_position: [f32; 3],
    pub hit_normal: [f32; 3],
    pub distance: f32,
    pub collider_handle: Option<ColliderHandle>,
}

pub struct FpsPlayerController {
    pub config: FpsControllerConfig,
    pub kcc: CharacterController,
    pub state: FpsMovementState,
    pub velocity: glam::Vec3,
    pub position: glam::Vec3,
    pub slide_timer: f32,
    pub slide_dir: glam::Vec3,
    pub current_fov_factor: f32,
    pub is_grounded: bool,
}

impl FpsPlayerController {
    pub fn new(position: glam::Vec3) -> Self {
        Self {
            config: FpsControllerConfig::default(),
            kcc: CharacterController::default(),
            state: FpsMovementState::Walking,
            velocity: glam::Vec3::ZERO,
            position,
            slide_timer: 0.0,
            slide_dir: glam::Vec3::ZERO,
            current_fov_factor: 1.0,
            is_grounded: true,
        }
    }

    /// Primary tick update driving movement kinematics and camera blending
    pub fn update(
        &mut self,
        input: &FpsInput,
        dt: f32,
        world: &mut PhysicsWorld,
        character_body: rapier3d::prelude::RigidBodyHandle,
        character_collider: ColliderHandle,
    ) {
        // 1. Calculate camera forward and right directions based on yaw
        let yaw_rad = input.yaw.to_radians();
        let forward = glam::vec3(yaw_rad.sin(), 0.0, -yaw_rad.cos()).normalize_or_zero();
        let right = glam::vec3(yaw_rad.cos(), 0.0, yaw_rad.sin()).normalize_or_zero();

        let wish_dir = (forward * input.move_forward + right * input.move_right).normalize_or_zero();

        // 2. State transition machine (Walking, Sprinting, Tac-Sprint, Slide)
        if self.is_grounded {
            if input.crouch_slide && (input.sprint || input.tac_sprint) && self.state != FpsMovementState::Sliding {
                // Enter Tactical Slide
                self.state = FpsMovementState::Sliding;
                self.slide_timer = 0.0;
                self.slide_dir = if wish_dir.length_squared() > 0.01 { wish_dir } else { forward };
                self.velocity = self.slide_dir * self.config.slide_initial_speed;
            } else if self.state == FpsMovementState::Sliding {
                self.slide_timer += dt;
                // Apply slide friction deceleration
                let current_speed = (self.velocity.length() - self.config.slide_friction * dt).max(0.0);
                self.velocity = self.slide_dir * current_speed;

                if self.slide_timer >= self.config.slide_duration_max || current_speed < self.config.walk_speed {
                    self.state = FpsMovementState::Walking;
                }
            } else if input.tac_sprint && wish_dir.length_squared() > 0.1 {
                self.state = FpsMovementState::TacticalSprinting;
                self.velocity = wish_dir * self.config.tac_sprint_speed;
            } else if input.sprint && wish_dir.length_squared() > 0.1 {
                self.state = FpsMovementState::Sprinting;
                self.velocity = wish_dir * self.config.sprint_speed;
            } else {
                self.state = FpsMovementState::Walking;
                self.velocity = wish_dir * self.config.walk_speed;
            }

            // Jump handling
            if input.jump {
                self.velocity.y = self.config.jump_impulse;
                self.is_grounded = false;
                self.state = FpsMovementState::InAir;
            }
        } else {
            // Air mechanics
            self.velocity.y -= self.config.gravity * dt;
            // Air strafe control
            let air_accel = wish_dir * (self.config.walk_speed * 0.4);
            self.velocity.x += air_accel.x * dt;
            self.velocity.z += air_accel.z * dt;
        }

        // 3. Move via Rapier3D Kinematic Character Controller
        let displacement = self.velocity * dt;
        let move_res = self.kcc.move_character(
            world,
            character_body,
            character_collider,
            displacement,
            dt,
        );

        self.position += move_res.applied_translation;
        self.is_grounded = move_res.grounded;

        if self.is_grounded && self.velocity.y < 0.0 {
            self.velocity.y = 0.0;
        }

        // 4. Smooth ADS FOV Transition
        let target_fov = if input.ads { self.config.ads_fov_multiplier } else { 1.0 };
        self.current_fov_factor += (target_fov - self.current_fov_factor) * (15.0 * dt).min(1.0);
    }

    /// Fast hitscan raycast for COD-style shooting mechanics against the physics world
    pub fn fire_hitscan(
        &self,
        world: &PhysicsWorld,
        origin: glam::Vec3,
        forward: glam::Vec3,
        max_distance: f32,
        self_collider: ColliderHandle,
    ) -> HitscanResult {
        let ray_origin = Point3::new(origin.x, origin.y, origin.z);
        let ray_dir = Vector3::new(forward.x, forward.y, forward.z);
        let ray = rapier3d::geometry::Ray::new(ray_origin, ray_dir);

        let filter = QueryFilter::default().exclude_collider(self_collider);

        if let Some((handle, intersection)) = world.query_pipeline.cast_ray_and_get_normal(
            &world.rigid_body_set,
            &world.collider_set,
            &ray,
            max_distance,
            true,
            filter,
        ) {
            let hit_pos = origin + forward * intersection.toi;
            let normal = [intersection.normal.x, intersection.normal.y, intersection.normal.z];

            HitscanResult {
                hit: true,
                hit_position: [hit_pos.x, hit_pos.y, hit_pos.z],
                hit_normal: normal,
                distance: intersection.toi,
                collider_handle: Some(handle),
            }
        } else {
            HitscanResult {
                hit: false,
                hit_position: [0.0, 0.0, 0.0],
                hit_normal: [0.0, 1.0, 0.0],
                distance: max_distance,
                collider_handle: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fps_controller_slide_and_ads() {
        let mut world = PhysicsWorld::new();
        // Spawn floor
        let floor_collider = rapier3d::prelude::ColliderBuilder::cuboid(50.0, 0.5, 50.0)
            .translation(Vector3::new(0.0, -0.5, 0.0))
            .build();
        world.collider_set.insert(floor_collider);

        // Player body and collider
        let player_body = rapier3d::prelude::RigidBodyBuilder::kinematic_position_based()
            .translation(Vector3::new(0.0, 1.0, 0.0))
            .build();
        let body_handle = world.rigid_body_set.insert(player_body);

        let player_collider = rapier3d::prelude::ColliderBuilder::capsule_y(0.75, 0.4).build();
        let collider_handle = world.collider_set.insert_with_parent(
            player_collider,
            body_handle,
            &mut world.rigid_body_set,
        );

        let mut controller = FpsPlayerController::new(glam::vec3(0.0, 1.0, 0.0));

        // Test sprint into slide
        let slide_input = FpsInput {
            move_forward: 1.0,
            move_right: 0.0,
            sprint: true,
            tac_sprint: true,
            crouch_slide: true,
            jump: false,
            ads: true,
            yaw: 0.0,
            pitch: 0.0,
        };

        controller.update(&slide_input, 0.016, &mut world, body_handle, collider_handle);
        assert_eq!(controller.state, FpsMovementState::Sliding);
        assert!(controller.current_fov_factor < 1.0); // ADS zoom beginning
    }
}
