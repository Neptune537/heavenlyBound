// src/renderer/bindless.rs
//! Vulkan 1.3 Bindless Descriptors and Mesh Shader Indirect Command layouts.

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct BindlessIndex(pub u32);

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct PushConstantFrameData {
    pub view_proj_matrix: [f32; 16],
    pub camera_origin_rebase: [f32; 4], // xyz = offset, w = unused
    pub global_materials_ssbo: BindlessIndex,
    pub global_transforms_ssbo: BindlessIndex,
    pub hiz_texture_index: BindlessIndex,
    pub frame_index: u32,
}

// Equivalent GPU task payload layout in std430 alignment
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct TaskPayload {
    pub meshlet_indices: [u32; 32],
    pub count: u32,
}

// Vulkan 1.3 Mesh Shader Indirect Draw command
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct VkDrawMeshTasksIndirectCommandEXT {
    pub group_count_x: u32, // Number of task shader workgroups to dispatch
    pub group_count_y: u32, // Typically 1
    pub group_count_z: u32, // Typically 1
}
