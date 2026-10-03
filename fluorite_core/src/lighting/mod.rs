// src/lighting/mod.rs
pub mod acoustics;
pub mod bvh;
pub mod csm;
pub mod ik;
pub mod rtgi;
pub mod sss;
pub mod volumetrics;

pub use acoustics::AcousticRoom;
pub use bvh::{AccelerationStructureInstance, SdfClipmapVolume};
pub use csm::{CascadeShadowMap, CASCADE_COUNT};
pub use ik::{FabrikChain, TwoBoneIkSolver};
pub use rtgi::SphericalHarmonicsL2;
pub use sss::BurleySssProfile;
pub use volumetrics::VolumetricAtmosphere;
