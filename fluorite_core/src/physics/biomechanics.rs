// src/physics/biomechanics.rs
//! Euphoria-Style Active Ragdolls with Zero-Moment Point (ZMP) Dynamic Balance Recovery.

use glam::Vec3;

#[derive(Clone, Debug)]
pub struct MuscleJointActuator {
    pub target_angle_rad: f32,
    pub current_angle_rad: f32,
    pub angular_velocity: f32,
    pub spring_stiffness_k: f32,
    pub damping_c: f32,
    pub max_torque_nm: f32,
}

impl MuscleJointActuator {
    pub fn new(stiffness: f32, damping: f32, max_torque: f32) -> Self {
        Self {
            target_angle_rad: 0.0,
            current_angle_rad: 0.0,
            angular_velocity: 0.0,
            spring_stiffness_k: stiffness,
            damping_c: damping,
            max_torque_nm: max_torque,
        }
    }

    /// Evaluates joint motor torque via PD controller
    pub fn compute_torque(&self) -> f32 {
        let error = self.target_angle_rad - self.current_angle_rad;
        let torque = self.spring_stiffness_k * error - self.damping_c * self.angular_velocity;
        torque.clamp(-self.max_torque_nm, self.max_torque_nm)
    }
}

pub struct ActiveBipedBalance {
    pub center_of_mass: Vec3,
    pub support_polygon_min: [f32; 2],
    pub support_polygon_max: [f32; 2],
    pub ground_gravity: f32,
}

impl ActiveBipedBalance {
    pub fn new() -> Self {
        Self {
            center_of_mass: Vec3::new(0.0, 1.0, 0.0),
            support_polygon_min: [-0.2, -0.15],
            support_polygon_max: [0.2, 0.15],
            ground_gravity: 9.81,
        }
    }

    /// Calculates Zero-Moment Point (ZMP):
    /// ZMP_x = CoM_x - (CoM_y / g) * accel_x
    /// ZMP_z = CoM_z - (CoM_y / g) * accel_z
    pub fn compute_zmp(&self, com_accel: Vec3) -> [f32; 2] {
        let zmp_x = self.center_of_mass.x - (self.center_of_mass.y / self.ground_gravity) * com_accel.x;
        let zmp_z = self.center_of_mass.z - (self.center_of_mass.y / self.ground_gravity) * com_accel.z;
        [zmp_x, zmp_z]
    }

    /// Returns true if the Zero-Moment Point is safely contained within the foot support polygon
    pub fn is_balanced(&self, com_accel: Vec3) -> bool {
        let [zx, zz] = self.compute_zmp(com_accel);
        zx >= self.support_polygon_min[0]
            && zx <= self.support_polygon_max[0]
            && zz >= self.support_polygon_min[1]
            && zz <= self.support_polygon_max[1]
    }
}
