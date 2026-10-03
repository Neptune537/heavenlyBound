// src/lighting/bvh.rs
//! Hardware BVH Acceleration Structures (VK_KHR_ray_tracing_pipeline) and SDF Clipmaps.

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct AccelerationStructureInstance {
    pub transform: [f32; 12], // 3x4 row-major transform
    pub instance_custom_index_and_mask: u32,
    pub instance_shader_binding_table_record_offset_and_flags: u32,
    pub acceleration_structure_reference: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct SdfClipmapVolume {
    pub center_xyz: [f32; 3],
    pub voxel_extent: f32, // e.g. 0.05m
    pub resolution: u32,   // e.g. 256
    pub clipmap_level: u32,
    pub _pad: [u32; 2],
}
