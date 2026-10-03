// src/physics/mod.rs
pub mod aerohydro;
pub mod biomechanics;
pub mod vehicle;

pub use aerohydro::{Aerodynamics, Hydrodynamics};
pub use biomechanics::{ActiveBipedBalance, MuscleJointActuator};
pub use vehicle::{FourWheelVehicle, PacejkaTireCoefficients, RaycastWheelSuspension};
