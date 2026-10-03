// src/physics/vehicle.rs
//! 4-Wheel Raycast Suspension and Pacejka Magic Formula Tire Friction.

use glam::Vec3;

#[derive(Clone, Debug)]
pub struct RaycastWheelSuspension {
    pub rest_length: f32,
    pub spring_stiffness: f32,
    pub damper_rate: f32,
    pub current_compression: f32,
    pub previous_compression: f32,
}

impl RaycastWheelSuspension {
    pub fn new(rest_length: f32, spring_stiffness: f32, damper_rate: f32) -> Self {
        Self {
            rest_length,
            spring_stiffness,
            damper_rate,
            current_compression: 0.0,
            previous_compression: 0.0,
        }
    }

    /// Evaluates suspension normal force: F = -k * x - c * (dx/dt)
    pub fn compute_suspension_force(&mut self, ray_hit_distance: f32, dt: f32) -> f32 {
        self.previous_compression = self.current_compression;
        self.current_compression = (self.rest_length - ray_hit_distance).max(0.0);
        let compression_velocity = if dt > 0.0 {
            (self.current_compression - self.previous_compression) / dt
        } else {
            0.0
        };

        (self.spring_stiffness * self.current_compression + self.damper_rate * compression_velocity).max(0.0)
    }
}

/// Pacejka '96 Magic Formula tire friction model
#[derive(Clone, Copy, Debug)]
pub struct PacejkaTireCoefficients {
    pub b_stiffness: f32,
    pub c_shape: f32,
    pub d_peak: f32,
    pub e_curvature: f32,
}

impl Default for PacejkaTireCoefficients {
    fn default() -> Self {
        Self {
            b_stiffness: 10.0,
            c_shape: 1.30,
            d_peak: 1.0,
            e_curvature: 0.97,
        }
    }
}

impl PacejkaTireCoefficients {
    /// Evaluates lateral tire force:
    /// Fy = D * sin(C * atan(B * slip - E * (B * slip - atan(B * slip))))
    pub fn compute_lateral_force(&self, slip_angle_rad: f32, normal_load_n: f32) -> f32 {
        let b = self.b_stiffness;
        let c = self.c_shape;
        let d = self.d_peak * normal_load_n;
        let e = self.e_curvature;

        let b_slip = b * slip_angle_rad;
        let phi = b_slip - e * (b_slip - b_slip.atan());
        d * (c * phi.atan()).sin()
    }
}

#[derive(Clone, Debug)]
pub struct FourWheelVehicle {
    pub wheels: [RaycastWheelSuspension; 4],
    pub tire_model: PacejkaTireCoefficients,
    pub chassis_mass_kg: f32,
    pub velocity: Vec3,
}

impl FourWheelVehicle {
    pub fn new(mass_kg: f32) -> Self {
        Self {
            wheels: [
                RaycastWheelSuspension::new(0.5, 35000.0, 4500.0),
                RaycastWheelSuspension::new(0.5, 35000.0, 4500.0),
                RaycastWheelSuspension::new(0.5, 35000.0, 4500.0),
                RaycastWheelSuspension::new(0.5, 35000.0, 4500.0),
            ],
            tire_model: PacejkaTireCoefficients::default(),
            chassis_mass_kg: mass_kg,
            velocity: Vec3::ZERO,
        }
    }
}
