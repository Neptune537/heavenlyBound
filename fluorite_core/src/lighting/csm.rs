// src/lighting/csm.rs
//! 4-Cascade Shadow Maps (CSM) with Practical Split Scheme and Texel Snapping.

use glam::{Mat4, Vec3, Vec4};

pub const CASCADE_COUNT: usize = 4;

pub struct CascadeShadowMap {
    pub split_distances: [f32; CASCADE_COUNT],
    pub light_view_proj: [Mat4; CASCADE_COUNT],
    pub resolution: u32,
}

impl CascadeShadowMap {
    pub fn new(near: f32, far: f32, lambda: f32, resolution: u32) -> Self {
        let mut splits = [0.0; CASCADE_COUNT];

        // Practical split scheme: blend between uniform and logarithmic split
        for i in 1..=CASCADE_COUNT {
            let p = i as f32 / CASCADE_COUNT as f32;
            let log_split = near * (far / near).powf(p);
            let uniform_split = near + (far - near) * p;
            splits[i - 1] = lambda * log_split + (1.0 - lambda) * uniform_split;
        }

        Self {
            split_distances: splits,
            light_view_proj: [Mat4::IDENTITY; CASCADE_COUNT],
            resolution,
        }
    }

    /// Snaps light projection to shadow texel grid to eliminate shadow shimmering on camera pan
    pub fn snap_to_texels(&self, light_vp: Mat4) -> Mat4 {
        let shadow_origin = light_vp * Vec4::new(0.0, 0.0, 0.0, 1.0);
        let shadow_coord = shadow_origin.truncate() * (self.resolution as f32 * 0.5);

        let snapped_coord = shadow_coord.round();
        let diff = (snapped_coord - shadow_coord) * (2.0 / self.resolution as f32);

        Mat4::from_translation(Vec3::new(diff.x, diff.y, 0.0)) * light_vp
    }
}
