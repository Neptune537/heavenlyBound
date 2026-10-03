// src/geometry/meshlet.rs
//! Virtual Geometry Meshlet partitioning and continuous screen-space LOD evaluation.

use bytemuck::{Pod, Zeroable};

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Meshlet {
    pub sphere_center: [f32; 3],
    pub sphere_radius: f32,
    pub cone_axis: [i8; 3],
    pub cone_cutoff: i8, // cos(angle + pi/2)
    pub vertex_offset: u32,
    pub triangle_offset: u32,
    pub vertex_count: u8,
    pub triangle_count: u8,
    pub lod_level: u8,
    pub flags: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct MicroTriangle {
    pub v0: u8,
    pub v1: u8,
    pub v2: u8,
}

impl Meshlet {
    /// Evaluates continuous screen-space project error:
    /// rho = (r * cot(fov/2)) / (2 * d) * H_screen
    #[inline(always)]
    pub fn evaluate_screen_space_error(
        &self,
        distance_to_camera: f32,
        fov_radians: f32,
        screen_height_pixels: f32,
    ) -> f32 {
        if distance_to_camera <= 0.001 {
            return f32::MAX;
        }
        let cot_half_fov = 1.0 / (fov_radians * 0.5).tan();
        (self.sphere_radius * cot_half_fov / (2.0 * distance_to_camera)) * screen_height_pixels
    }

    /// Determines if meshlet qualifies for hardware or software micro-rasterization
    #[inline(always)]
    pub fn qualifies_for_lod(&self, error_threshold_px: f32, projected_error: f32) -> bool {
        projected_error <= error_threshold_px
    }
}
