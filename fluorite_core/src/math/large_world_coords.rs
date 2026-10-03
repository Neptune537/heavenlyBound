// src/math/large_world_coords.rs
//! Large-World Coordinates (f64) and Camera Origin Rebasing (f32) for sub-millimeter precision.

use bytemuck::{Pod, Zeroable};

/// Absolute 64-bit World Position in millimeters/meters
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPosition64 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// 32-bit Camera-Relative Position sent to GPU
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct CameraRelativePosition32 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl WorldPosition64 {
    pub const ORIGIN: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Transforms absolute 64-bit world coordinates to camera-relative 32-bit render coordinates:
    /// P_camera_relative = cast_f32(P_world - C_world)
    #[inline(always)]
    pub fn to_camera_relative(&self, camera_origin: &WorldPosition64) -> CameraRelativePosition32 {
        CameraRelativePosition32 {
            x: (self.x - camera_origin.x) as f32,
            y: (self.y - camera_origin.y) as f32,
            z: (self.z - camera_origin.z) as f32,
        }
    }
}
