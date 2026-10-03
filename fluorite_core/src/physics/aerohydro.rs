// src/physics/aerohydro.rs
//! Archimedes Fluid Volume Buoyancy and Quadratic Aerodynamic Drag/Lift.

use glam::Vec3;

pub struct Hydrodynamics {
    pub water_density: f32, // 1000 kg/m^3
    pub gravity: f32,       // 9.81 m/s^2
}

impl Default for Hydrodynamics {
    fn default() -> Self {
        Self {
            water_density: 1000.0,
            gravity: 9.81,
        }
    }
}

impl Hydrodynamics {
    /// Computes buoyant upward force: F = rho * V_submerged * g
    pub fn compute_buoyancy(&self, submerged_volume_m3: f32) -> Vec3 {
        Vec3::new(0.0, self.water_density * submerged_volume_m3 * self.gravity, 0.0)
    }
}

pub struct Aerodynamics {
    pub air_density: f32, // ~1.225 kg/m^3 at sea level
    pub drag_coefficient_cd: f32,
    pub frontal_area_m2: f32,
}

impl Default for Aerodynamics {
    fn default() -> Self {
        Self {
            air_density: 1.225,
            drag_coefficient_cd: 0.32,
            frontal_area_m2: 2.2,
        }
    }
}

impl Aerodynamics {
    /// Computes quadratic aerodynamic drag opposite to velocity:
    /// F_drag = -0.5 * rho * v^2 * Cd * A * v_hat
    pub fn compute_drag(&self, velocity: Vec3) -> Vec3 {
        let speed = velocity.length();
        if speed <= 0.001 {
            return Vec3::ZERO;
        }
        let force_mag = 0.5 * self.air_density * speed * speed * self.drag_coefficient_cd * self.frontal_area_m2;
        -velocity.normalize() * force_mag
    }
}
