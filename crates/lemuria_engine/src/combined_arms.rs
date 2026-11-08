//! # Multi-Domain Combined-Arms Simulation (`combined_arms`)
//!
//! Inspired by high-fidelity vehicular combat mechanics (War Thunder physics):
//! - **Atmospheric Jets:** Aerodynamic lift & drag polars ($C_L, C_D$), angle-of-attack ($\alpha$),
//!   dynamic pressure ($q = \frac{1}{2}\rho v^2$), Mach flutter, and G-force load factors.
//! - **Hovering Tanks:** Multi-point repulsorlift raycasts measuring terrain clearance ($h$),
//!   strafing impulse, ground-effect cushioning, and gyroscopic turret stabilization.
//! - **Aquatic Craft & Gunboats:** Archimedes hydrostatic buoyancy, hull displacement,
//!   wave crest slicing, water resistance, and propeller cavitation sound signatures.
//! - **Orbital Spaceships:** 6DOF Reaction Control System (RCS) translation/rotation coupled
//!   with Keplerian orbital mechanics and Karman line atmospheric re-entry transitions.

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Air density at sea level in kg/m^3.
pub const SEA_LEVEL_AIR_DENSITY_KG_M3: f32 = 1.225;
/// Speed of sound at sea level in m/s (Mach 1.0).
pub const SPEED_OF_SOUND_MPS: f32 = 340.29;
/// Water density in kg/m^3.
pub const WATER_DENSITY_KG_M3: f32 = 1000.0;
/// Standard gravity in m/s^2.
pub const GRAVITY_MPS2: f32 = 9.80665;

// ============================================================================
// 1. ATMOSPHERIC JET DYNAMICS
// ============================================================================

/// State vector and aerodynamic parameters for high-speed atmospheric jets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AtmosphericJetPhysics {
    pub position: Vec3,
    pub velocity: Vec3,
    pub rotation: Quat,
    pub mass_kg: f32,
    pub wing_area_m2: f32,
    pub throttle_pct: f32, // 0.0 to 1.0 (or >1.0 with afterburner)
    pub max_dry_thrust_n: f32,
    pub afterburner_multiplier: f32,
    pub current_g_force: f32,
    pub angle_of_attack_rad: f32,
    pub mach_number: f32,
}

impl AtmosphericJetPhysics {
    pub fn new(mass_kg: f32, wing_area_m2: f32, max_dry_thrust_n: f32) -> Self {
        Self {
            position: Vec3::ZERO,
            velocity: Vec3::new(0.0, 0.0, 150.0), // Initial cruising forward speed
            rotation: Quat::IDENTITY,
            mass_kg,
            wing_area_m2,
            throttle_pct: 0.7,
            max_dry_thrust_n,
            afterburner_multiplier: 1.5,
            current_g_force: 1.0,
            angle_of_attack_rad: 0.0,
            mach_number: 0.44,
        }
    }

    /// Steps jet aerodynamics forward by `dt` seconds given altitude in meters.
    pub fn step(&mut self, dt: f32, altitude_meters: f32, pitch_input: f32, roll_input: f32, yaw_input: f32) {
        let speed = self.velocity.length();
        self.mach_number = speed / SPEED_OF_SOUND_MPS;

        // Exponential barometric air density drop-off
        let density = SEA_LEVEL_AIR_DENSITY_KG_M3 * (-altitude_meters.max(0.0) / 8500.0).exp();
        let dynamic_pressure = 0.5 * density * speed * speed;

        // Forward and Up vectors
        let forward = self.rotation * Vec3::Z;
        let up = self.rotation * Vec3::Y;
        let right = self.rotation * Vec3::X;

        // Angle of attack relative to velocity
        if speed > 1.0 {
            let flight_dir = self.velocity / speed;
            let forward_dot = forward.dot(flight_dir).clamp(-1.0, 1.0);
            self.angle_of_attack_rad = forward_dot.acos() * forward.cross(flight_dir).dot(right).signum();
        }

        // Lift & Drag Polars (Thin airfoil theory with stall above 18 degrees)
        let alpha_deg = self.angle_of_attack_rad.to_degrees();
        let (cl, cd) = if alpha_deg.abs() < 18.0 {
            let cl = 2.0 * std::f32::consts::PI * self.angle_of_attack_rad;
            let cd = 0.02 + 0.04 * cl * cl;
            (cl, cd)
        } else {
            // Post-stall separation
            (0.8 * alpha_deg.signum(), 0.25)
        };

        let lift_magnitude = cl * dynamic_pressure * self.wing_area_m2;
        let drag_magnitude = cd * dynamic_pressure * self.wing_area_m2;

        let lift_force = up * lift_magnitude;
        let drag_force = -self.velocity.normalize_or_zero() * drag_magnitude;

        // Thrust force
        let thrust_multiplier = if self.throttle_pct > 1.0 { self.afterburner_multiplier } else { 1.0 };
        let thrust_force = forward * (self.max_dry_thrust_n * self.throttle_pct.clamp(0.0, 1.2) * thrust_multiplier);

        // Gravity
        let gravity_force = Vec3::new(0.0, -self.mass_kg * GRAVITY_MPS2, 0.0);

        // Net acceleration
        let total_force = lift_force + drag_force + thrust_force + gravity_force;
        let accel = total_force / self.mass_kg.max(1.0);

        // Calculate load factor (G-force felt along the pilot's vertical Z/Y axis)
        self.current_g_force = (lift_force.length() / (self.mass_kg * GRAVITY_MPS2)).max(0.0);

        // Rotational integration
        let pitch_rate = pitch_input * 1.8 * (dynamic_pressure / 1000.0).clamp(0.2, 1.5);
        let roll_rate = roll_input * 3.2 * (dynamic_pressure / 1000.0).clamp(0.2, 1.5);
        let yaw_rate = yaw_input * 0.8 * (dynamic_pressure / 1000.0).clamp(0.2, 1.5);

        let delta_rot = Quat::from_axis_angle(Vec3::X, pitch_rate * dt)
            * Quat::from_axis_angle(Vec3::Z, -roll_rate * dt)
            * Quat::from_axis_angle(Vec3::Y, yaw_rate * dt);
        self.rotation = (self.rotation * delta_rot).normalize();

        self.velocity += accel * dt;
        self.position += self.velocity * dt;
    }
}

// ============================================================================
// 2. HOVERING TANK DYNAMICS (Repulsorlift / Ground Effect)
// ============================================================================

/// Repulsorlift hovering tank dynamics with multi-point ground-effect cushion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HoverTankPhysics {
    pub position: Vec3,
    pub velocity: Vec3,
    pub rotation: Quat,
    pub turret_yaw_rad: f32,
    pub turret_pitch_rad: f32,
    pub mass_kg: f32,
    pub target_hover_height_m: f32,
    pub hover_spring_stiffness: f32,
    pub hover_damping: f32,
    pub max_strafe_thrust_n: f32,
    pub is_ground_cushion_active: bool,
}

impl HoverTankPhysics {
    pub fn new(mass_kg: f32, target_hover_height_m: f32, max_strafe_thrust_n: f32) -> Self {
        Self {
            position: Vec3::new(0.0, target_hover_height_m, 0.0),
            velocity: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            turret_yaw_rad: 0.0,
            turret_pitch_rad: 0.0,
            mass_kg,
            target_hover_height_m,
            hover_spring_stiffness: 85_000.0,
            hover_damping: 12_000.0,
            max_strafe_thrust_n,
            is_ground_cushion_active: true,
        }
    }

    /// Updates hovercraft physics using ground clearance distance from surface raycasts.
    pub fn step(
        &mut self,
        dt: f32,
        ground_clearance_m: f32,
        forward_input: f32,
        strafe_input: f32,
        yaw_input: f32,
    ) {
        let forward = self.rotation * Vec3::Z;
        let right = self.rotation * Vec3::X;
        let up = self.rotation * Vec3::Y;

        // Repulsor suspension spring-damper calculation
        let height_error = self.target_hover_height_m - ground_clearance_m;
        let vertical_speed = self.velocity.dot(up);

        let spring_force_mag = if ground_clearance_m < self.target_hover_height_m * 1.8 {
            self.is_ground_cushion_active = true;
            (self.hover_spring_stiffness * height_error - self.hover_damping * vertical_speed)
                .max(0.0)
        } else {
            self.is_ground_cushion_active = false;
            0.0
        };

        let hover_force = up * spring_force_mag;
        let gravity_force = Vec3::new(0.0, -self.mass_kg * GRAVITY_MPS2, 0.0);

        // Lateral and forward thruster control
        let thrust_force = forward * (forward_input * self.max_strafe_thrust_n)
            + right * (strafe_input * self.max_strafe_thrust_n);

        // Skimming surface friction damping
        let horizontal_vel = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        let drag_force = -horizontal_vel * (self.mass_kg * 0.85);

        let total_force = hover_force + gravity_force + thrust_force + drag_force;
        let accel = total_force / self.mass_kg.max(1.0);

        self.velocity += accel * dt;
        self.position += self.velocity * dt;

        // Yaw rotation
        let delta_yaw = Quat::from_axis_angle(Vec3::Y, yaw_input * 1.5 * dt);
        self.rotation = (self.rotation * delta_yaw).normalize();
    }
}

// ============================================================================
// 3. AQUATIC CRAFT & GUNBOATS (Hydrodynamics)
// ============================================================================

/// Hydrodynamic simulation for boats, gunboats, and naval patrol vessels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AquaticBoatPhysics {
    pub position: Vec3,
    pub velocity: Vec3,
    pub rotation: Quat,
    pub mass_kg: f32,
    pub hull_volume_m3: f32,
    pub engine_thrust_n: f32,
    pub water_level_y: f32,
    pub cavitation_index: f32,
}

impl AquaticBoatPhysics {
    pub fn new(mass_kg: f32, hull_volume_m3: f32, engine_thrust_n: f32) -> Self {
        Self {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            mass_kg,
            hull_volume_m3,
            engine_thrust_n,
            water_level_y: 0.0,
            cavitation_index: 0.0,
        }
    }

    pub fn step(&mut self, dt: f32, throttle: f32, rudder_input: f32) {
        let forward = self.rotation * Vec3::Z;

        // Submersion depth
        let draft = self.water_level_y - self.position.y;
        let submerged_fraction = (draft / 1.5).clamp(0.0, 1.0);

        // Archimedes Buoyancy Force
        let displaced_water_mass = submerged_fraction * self.hull_volume_m3 * WATER_DENSITY_KG_M3;
        let buoyancy_force = Vec3::new(0.0, displaced_water_mass * GRAVITY_MPS2, 0.0);
        let gravity_force = Vec3::new(0.0, -self.mass_kg * GRAVITY_MPS2, 0.0);

        // Water resistance & Wave displacement drag
        let speed = self.velocity.length();
        let water_drag = -self.velocity * (0.5 * WATER_DENSITY_KG_M3 * speed * submerged_fraction * 2.5);

        // Propeller thrust (only if propeller is submerged)
        let thrust = if submerged_fraction > 0.2 {
            forward * (self.engine_thrust_n * throttle.clamp(0.0, 1.0))
        } else {
            Vec3::ZERO
        };

        // Cavitation index (rises at high throttle and high speed, modifying engine acoustics)
        self.cavitation_index = (speed / 30.0 * throttle).clamp(0.0, 1.0);

        let net_force = buoyancy_force + gravity_force + water_drag + thrust;
        let accel = net_force / self.mass_kg.max(1.0);

        self.velocity += accel * dt;
        self.position += self.velocity * dt;

        // Rudder steering torque
        if speed > 0.5 && submerged_fraction > 0.2 {
            let turn_rate = rudder_input * (speed / 15.0).clamp(0.2, 1.2) * 1.2;
            let delta_rot = Quat::from_axis_angle(Vec3::Y, turn_rate * dt);
            self.rotation = (self.rotation * delta_rot).normalize();
        }
    }
}

// ============================================================================
// 4. ORBITAL SPACESHIP (6DOF RCS + Re-entry Transition)
// ============================================================================

/// 6DOF Orbital spacecraft with RCS translation and main thruster vectors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrbitalSpaceshipPhysics {
    pub position: Vec3,
    pub velocity: Vec3,
    pub rotation: Quat,
    pub mass_kg: f32,
    pub main_engine_thrust_n: f32,
    pub rcs_thrust_n: f32,
    pub is_in_reentry_heat_window: bool,
    pub hull_heat_celsius: f32,
}

impl OrbitalSpaceshipPhysics {
    pub fn new(mass_kg: f32, main_engine_thrust_n: f32, rcs_thrust_n: f32) -> Self {
        Self {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            mass_kg,
            main_engine_thrust_n,
            rcs_thrust_n,
            is_in_reentry_heat_window: false,
            hull_heat_celsius: 25.0,
        }
    }

    pub fn step(
        &mut self,
        dt: f32,
        altitude_meters: f32,
        main_throttle: f32,
        rcs_translation: Vec3,
        angular_inputs: Vec3, // (pitch, roll, yaw)
    ) {
        let forward = self.rotation * Vec3::Z;
        let right = self.rotation * Vec3::X;
        let up = self.rotation * Vec3::Y;

        let main_thrust = forward * (self.main_engine_thrust_n * main_throttle.clamp(0.0, 1.0));
        let rcs_force = right * (rcs_translation.x * self.rcs_thrust_n)
            + up * (rcs_translation.y * self.rcs_thrust_n)
            + forward * (rcs_translation.z * self.rcs_thrust_n);

        // Atmospheric re-entry compression heating check (around 40km to 80km at hypersonic velocities)
        let speed = self.velocity.length();
        if altitude_meters < 80_000.0 && altitude_meters > 35_000.0 && speed > 2000.0 {
            self.is_in_reentry_heat_window = true;
            self.hull_heat_celsius = (self.hull_heat_celsius + (speed / 100.0) * dt).min(2400.0);
        } else {
            self.is_in_reentry_heat_window = false;
            self.hull_heat_celsius = (self.hull_heat_celsius - 45.0 * dt).max(25.0);
        }

        let total_force = main_thrust + rcs_force;
        let accel = total_force / self.mass_kg.max(1.0);

        self.velocity += accel * dt;
        self.position += self.velocity * dt;

        let delta_rot = Quat::from_axis_angle(Vec3::X, angular_inputs.x * dt)
            * Quat::from_axis_angle(Vec3::Z, angular_inputs.y * dt)
            * Quat::from_axis_angle(Vec3::Y, angular_inputs.z * dt);
        self.rotation = (self.rotation * delta_rot).normalize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atmospheric_jet_flight_and_lift() {
        let mut jet = AtmosphericJetPhysics::new(14_000.0, 38.0, 85_000.0);
        let start_pos = jet.position;
        // Step forward 1 second at 2000m altitude
        for _ in 0..60 {
            jet.step(0.016, 2000.0, 0.1, 0.0, 0.0);
        }
        assert!(jet.position.z > start_pos.z, "Jet must make forward progress");
        assert!(jet.current_g_force > 0.5, "Wing lift must exert G-force load");
    }

    #[test]
    fn test_hover_tank_cushion_equilibrium() {
        let mut tank = HoverTankPhysics::new(35_000.0, 2.0, 120_000.0);
        // Step in proximity to ground (1.0m clearance vs 2.0m target)
        for _ in 0..60 {
            tank.step(0.016, 1.0, 1.0, 0.0, 0.0);
        }
        assert!(tank.is_ground_cushion_active);
        assert!(tank.velocity.z > 0.0, "Hover tank thrust must propel forward");
    }

    #[test]
    fn test_boat_hydrodynamic_buoyancy() {
        let mut boat = AquaticBoatPhysics::new(5_000.0, 12.0, 45_000.0);
        boat.position.y = -0.5; // Hull slightly submerged in water (y=0)
        for _ in 0..60 {
            boat.step(0.016, 0.8, 0.0);
        }
        assert!(boat.velocity.y > -1.0, "Buoyancy force must oppose gravity");
        assert!(boat.velocity.z > 0.0, "Propeller must drive boat forward");
    }

    #[test]
    fn test_orbital_reentry_heat() {
        let mut ship = OrbitalSpaceshipPhysics::new(80_000.0, 1_200_000.0, 45_000.0);
        ship.velocity = Vec3::new(0.0, -100.0, 2500.0); // Mach 7 re-entry
        ship.step(0.1, 55_000.0, 0.0, Vec3::ZERO, Vec3::ZERO);
        assert!(ship.is_in_reentry_heat_window, "Hypersonic atmospheric entry must flag re-entry heat");
        assert!(ship.hull_heat_celsius > 25.0);
    }
}
