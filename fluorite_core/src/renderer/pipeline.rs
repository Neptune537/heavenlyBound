// src/renderer/pipeline.rs
//! Vulkan graphics pipeline setup for 3D model and scene rendering with 48-byte Vertex3D layout.

use ash::{Device, vk};
use bytemuck::{Pod, Zeroable};

/// Push constant block matching GLSL PushConstants layout in model.vert & model.frag (112 bytes)
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ModelPushConstants {
    pub mvp: [f32; 16],        // 64 bytes (column-major)
    pub camera_pos: [f32; 4],  // 16 bytes
    pub light_dir: [f32; 4],   // 16 bytes
    pub weather: [f32; 4],     // 16 bytes (weather_type, intensity, wind_speed, unused)
}

const _: () = {
    assert!(std::mem::size_of::<ModelPushConstants>() == 112);
    assert!(std::mem::offset_of!(ModelPushConstants, mvp) == 0);
    assert!(std::mem::offset_of!(ModelPushConstants, camera_pos) == 64);
    assert!(std::mem::offset_of!(ModelPushConstants, light_dir) == 80);
    assert!(std::mem::offset_of!(ModelPushConstants, weather) == 96);
};

pub struct OffscreenPipeline {
    pub pipeline_layout: vk::PipelineLayout,
    pub pipeline: vk::Pipeline,
}

impl OffscreenPipeline {
    pub unsafe fn destroy(&mut self, device: &Device) {
        device.destroy_pipeline(self.pipeline, None);
        device.destroy_pipeline_layout(self.pipeline_layout, None);
    }
}

/// Helper to convert 32-bit SPIR-V words to byte slice
pub fn spv_words_to_bytes(words: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(words.len() * 4);
    for w in words {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    bytes
}

/// Helper to convert raw byte slice to 32-bit SPIR-V words
pub fn spv_bytes_to_words(bytes: &[u8]) -> Vec<u32> {
    assert!(bytes.len() % 4 == 0, "SPIR-V bytecode must be 4-byte word aligned");
    bytes.chunks_exact(4)
        .map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect()
}

/// Creates shader module from 32-bit SPIR-V words
pub fn create_shader_module(device: &Device, words: &[u32]) -> Result<vk::ShaderModule, String> {
    let create_info = vk::ShaderModuleCreateInfo::default().code(words);
    unsafe { device.create_shader_module(&create_info, None) }
        .map_err(|e| format!("Failed to create shader module: {:?}", e))
}

/// Creates shader module from raw byte slice
pub fn create_shader_module_from_bytes(device: &Device, bytes: &[u8]) -> Result<vk::ShaderModule, String> {
    let words = spv_bytes_to_words(bytes);
    create_shader_module(device, &words)
}

/// Creates pipeline layout with push constant range (128 bytes)
pub fn create_pipeline_layout(device: &Device) -> Result<vk::PipelineLayout, String> {
    let push_constant_range = vk::PushConstantRange::default()
        .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
        .offset(0)
        .size(128);

    let ranges = [push_constant_range];
    let create_info = vk::PipelineLayoutCreateInfo::default()
        .push_constant_ranges(&ranges);

    unsafe { device.create_pipeline_layout(&create_info, None) }
        .map_err(|e| format!("Failed to create pipeline layout: {:?}", e))
}

/// Compiled SPIR-V bytecode for 3D glTF model vertex shader with MVP push constant transformation
pub static MODEL_VERT_SPV: &[u32] = &[
    0x07230203, 0x00010000, 0x00080007, 0x00000030, 0x00000000,
    0x00020011, 0x00000001,
    0x0006000b, 0x00000001, 0x4c534c47, 0x2e746473, 0x3035342e, 0x00000000,
    0x0003000e, 0x00000000, 0x00000001,
    0x000d000f, 0x00000000, 0x00000004, 0x6e69616d, 0x00000000, 0x00000011, 0x00000012, 0x00000014, 0x00000016, 0x00000018, 0x0000001a, 0x0000001b, 0x0000001e,
    0x00030047, 0x0000000d, 0x00000002,
    0x00050048, 0x0000000d, 0x00000000, 0x00000023, 0x00000000,
    0x00040048, 0x0000000d, 0x00000000, 0x00000005,
    0x00050048, 0x0000000d, 0x00000000, 0x00000007, 0x00000010,
    0x00050048, 0x0000000d, 0x00000001, 0x00000023, 0x00000040,
    0x00050048, 0x0000000d, 0x00000002, 0x00000023, 0x00000050,
    0x00050048, 0x0000000d, 0x00000003, 0x00000023, 0x00000060,
    0x00040047, 0x00000011, 0x0000001e, 0x00000000,
    0x00040047, 0x00000012, 0x0000001e, 0x00000001,
    0x00040047, 0x00000014, 0x0000001e, 0x00000002,
    0x00040047, 0x00000016, 0x0000001e, 0x00000003,
    0x00040047, 0x00000018, 0x0000001e, 0x00000000,
    0x00040047, 0x0000001a, 0x0000001e, 0x00000001,
    0x00040047, 0x0000001b, 0x0000001e, 0x00000002,
    0x00050048, 0x0000001c, 0x00000000, 0x0000000b, 0x00000000,
    0x00030047, 0x0000001c, 0x00000002,
    0x00020013, 0x00000002,
    0x00030021, 0x00000003, 0x00000002,
    0x00030016, 0x00000006, 0x00000020,
    0x00040017, 0x00000007, 0x00000006, 0x00000004,
    0x00040017, 0x00000008, 0x00000006, 0x00000003,
    0x00040017, 0x00000009, 0x00000006, 0x00000002,
    0x00040018, 0x0000000c, 0x00000007, 0x00000004,
    0x0006001e, 0x0000000d, 0x0000000c, 0x00000007, 0x00000007, 0x00000007,
    0x00040020, 0x0000000e, 0x00000009, 0x0000000d,
    0x0004003b, 0x0000000e, 0x0000000f, 0x00000009,
    0x00040020, 0x00000010, 0x00000001, 0x00000008,
    0x0004003b, 0x00000010, 0x00000011, 0x00000001,
    0x0004003b, 0x00000010, 0x00000012, 0x00000001,
    0x00040020, 0x00000013, 0x00000001, 0x00000007,
    0x0004003b, 0x00000013, 0x00000014, 0x00000001,
    0x00040020, 0x00000015, 0x00000001, 0x00000009,
    0x0004003b, 0x00000015, 0x00000016, 0x00000001,
    0x00040020, 0x00000017, 0x00000003, 0x00000008,
    0x0004003b, 0x00000017, 0x00000018, 0x00000003,
    0x00040020, 0x00000019, 0x00000003, 0x00000009,
    0x0004003b, 0x00000019, 0x0000001a, 0x00000003,
    0x0004003b, 0x00000017, 0x0000001b, 0x00000003,
    0x0003001e, 0x0000001c, 0x00000007,
    0x00040020, 0x0000001d, 0x00000003, 0x0000001c,
    0x0004003b, 0x0000001d, 0x0000001e, 0x00000003,
    0x00040015, 0x0000001f, 0x00000020, 0x00000001,
    0x0004002b, 0x0000001f, 0x00000020, 0x00000000,
    0x0004002b, 0x00000006, 0x00000021, 0x3f800000,
    0x00040020, 0x00000022, 0x00000009, 0x0000000c,
    0x00040020, 0x00000023, 0x00000003, 0x00000007,
    0x00050036, 0x00000002, 0x00000004, 0x00000000, 0x00000003,
    0x000200f8, 0x00000024,
    0x0004003d, 0x00000008, 0x00000025, 0x00000012,
    0x0003003e, 0x00000018, 0x00000025,
    0x0004003d, 0x00000009, 0x00000026, 0x00000016,
    0x0003003e, 0x0000001a, 0x00000026,
    0x0004003d, 0x00000008, 0x00000027, 0x00000011,
    0x0003003e, 0x0000001b, 0x00000027,
    0x00050051, 0x00000006, 0x00000028, 0x00000027, 0x00000000,
    0x00050051, 0x00000006, 0x00000029, 0x00000027, 0x00000001,
    0x00050051, 0x00000006, 0x0000002a, 0x00000027, 0x00000002,
    0x00070050, 0x00000007, 0x0000002b, 0x00000028, 0x00000029, 0x0000002a, 0x00000021,
    0x00050041, 0x00000022, 0x0000002c, 0x0000000f, 0x00000020,
    0x0004003d, 0x0000000c, 0x0000002d, 0x0000002c,
    0x00050091, 0x00000007, 0x0000002e, 0x0000002d, 0x0000002b,
    0x00050041, 0x00000023, 0x0000002f, 0x0000001e, 0x00000020,
    0x0003003e, 0x0000002f, 0x0000002e,
    0x000100fd, 0x00010038,
];

/// Compiled SPIR-V bytecode for 3D glTF model fragment shader with directional lighting
pub static MODEL_FRAG_SPV: &[u32] = &[
    0x07230203, 0x00010000, 0x00080007, 0x00000032, 0x00000000,
    0x00020011, 0x00000001,
    0x0006000b, 0x00000001, 0x4c534c47, 0x2e746473, 0x3035342e, 0x00000000,
    0x0003000e, 0x00000000, 0x00000001,
    0x0008000f, 0x00000004, 0x00000004, 0x6e69616d, 0x00000000, 0x00000011, 0x00000012, 0x00000013, 0x00000014,
    0x00030010, 0x00000004, 0x00000007,
    0x00030047, 0x0000000d, 0x00000002,
    0x00050048, 0x0000000d, 0x00000000, 0x00000023, 0x00000000,
    0x00040048, 0x0000000d, 0x00000000, 0x00000005,
    0x00050048, 0x0000000d, 0x00000000, 0x00000007, 0x00000010,
    0x00050048, 0x0000000d, 0x00000001, 0x00000023, 0x00000040,
    0x00050048, 0x0000000d, 0x00000002, 0x00000023, 0x00000050,
    0x00050048, 0x0000000d, 0x00000003, 0x00000023, 0x00000060,
    0x00040047, 0x00000011, 0x0000001e, 0x00000000,
    0x00040047, 0x00000012, 0x0000001e, 0x00000001,
    0x00040047, 0x00000013, 0x0000001e, 0x00000002,
    0x00040047, 0x00000014, 0x0000001e, 0x00000000,
    0x00020013, 0x00000002,
    0x00030021, 0x00000003, 0x00000002,
    0x00030016, 0x00000006, 0x00000020,
    0x00040017, 0x00000007, 0x00000006, 0x00000004,
    0x00040017, 0x00000008, 0x00000006, 0x00000003,
    0x00040017, 0x00000009, 0x00000006, 0x00000002,
    0x00040018, 0x0000000c, 0x00000007, 0x00000004,
    0x0006001e, 0x0000000d, 0x0000000c, 0x00000007, 0x00000007, 0x00000007,
    0x00040020, 0x0000000e, 0x00000009, 0x0000000d,
    0x0004003b, 0x0000000e, 0x0000000f, 0x00000009,
    0x00040020, 0x00000010, 0x00000001, 0x00000008,
    0x0004003b, 0x00000010, 0x00000011, 0x00000001,
    0x00040020, 0x00000015, 0x00000001, 0x00000009,
    0x0004003b, 0x00000015, 0x00000012, 0x00000001,
    0x0004003b, 0x00000010, 0x00000013, 0x00000001,
    0x00040020, 0x00000016, 0x00000003, 0x00000007,
    0x0004003b, 0x00000016, 0x00000014, 0x00000003,
    0x00040015, 0x00000017, 0x00000020, 0x00000001,
    0x0004002b, 0x00000017, 0x00000018, 0x00000002,
    0x0004002b, 0x00000006, 0x00000019, 0x3e19999a,
    0x0004002b, 0x00000006, 0x0000001a, 0x3f333333,
    0x0004002b, 0x00000006, 0x0000001b, 0x3f400000,
    0x0004002b, 0x00000006, 0x0000001c, 0x3f59999a,
    0x0004002b, 0x00000006, 0x0000001d, 0x3f800000,
    0x00040020, 0x0000001e, 0x00000009, 0x00000007,
    0x00050036, 0x00000002, 0x00000004, 0x00000000, 0x00000003,
    0x000200f8, 0x0000001f,
    0x0004003d, 0x00000008, 0x00000020, 0x00000011,
    0x0006000c, 0x00000008, 0x00000021, 0x00000001, 0x00000045, 0x00000020,
    0x00050041, 0x0000001e, 0x00000022, 0x0000000f, 0x00000018,
    0x0004003d, 0x00000007, 0x00000023, 0x00000022,
    0x00050051, 0x00000006, 0x00000024, 0x00000023, 0x00000000,
    0x00050051, 0x00000006, 0x00000025, 0x00000023, 0x00000001,
    0x00050051, 0x00000006, 0x00000026, 0x00000023, 0x00000002,
    0x00060050, 0x00000008, 0x00000027, 0x00000024, 0x00000025, 0x00000026,
    0x0006000c, 0x00000008, 0x00000028, 0x00000001, 0x00000045, 0x00000027,
    0x00050094, 0x00000006, 0x00000029, 0x00000021, 0x00000028,
    0x0007000c, 0x00000006, 0x0000002a, 0x00000001, 0x00000028, 0x00000029, 0x00000019,
    0x00050085, 0x00000006, 0x0000002b, 0x0000001a, 0x0000002a,
    0x00050085, 0x00000006, 0x0000002c, 0x0000001b, 0x0000002a,
    0x00050085, 0x00000006, 0x0000002d, 0x0000001c, 0x0000002a,
    0x00070050, 0x00000007, 0x0000002e, 0x0000002b, 0x0000002c, 0x0000002d, 0x0000001d,
    0x0003003e, 0x00000014, 0x0000002e,
    0x000100fd, 0x00010038,
];

/// Compiled SPIR-V bytecode for sky gradient vertex shader
pub static SKY_VERT_SPV: &[u32] = &[
    0x07230203, 0x00010000, 0x00080007, 0x00000019, 0x00000000,
    0x00020011, 0x00000001,
    0x0006000b, 0x00000001, 0x4c534c47, 0x2e746473, 0x3035342e, 0x00000000,
    0x0003000e, 0x00000000, 0x00000001,
    0x0007000f, 0x00000000, 0x00000004, 0x6e69616d, 0x00000000, 0x00000009, 0x0000000b,
    0x00030003, 0x00000002, 0x000001c2, 0x00040005, 0x00000004, 0x6e69616d, 0x00000000,
    0x00030005, 0x00000009, 0x00000000, 0x00050006, 0x00000009, 0x00000000, 0x505f6c67, 0x7469736f, 0x00006e6f,
    0x00050005, 0x0000000b, 0x6f506e69, 0x69746973, 0x00006e6f, 0x00050048, 0x00000009, 0x00000000, 0x0000000b,
    0x00000000, 0x00030047, 0x00000009, 0x00000002, 0x00040047, 0x0000000b, 0x0000001e, 0x00000000,
    0x00020013, 0x00000002, 0x00030021, 0x00000003, 0x00000002, 0x00030016, 0x00000006, 0x00000020,
    0x00040017, 0x00000007, 0x00000006, 0x00000004, 0x00040017, 0x00000008, 0x00000006, 0x00000003,
    0x0003001e, 0x00000009, 0x00000007, 0x00040020, 0x0000000a, 0x00000003, 0x00000009, 0x0004003b,
    0x0000000a, 0x0000000b, 0x00000003, 0x00040020, 0x0000000c, 0x00000001, 0x00000008, 0x0004003b,
    0x0000000c, 0x0000000d, 0x00000001, 0x0004002b, 0x00000006, 0x0000000e, 0x3f800000, 0x00040015,
    0x00000010, 0x00000020, 0x00000001, 0x0004002b, 0x00000010, 0x00000011, 0x00000000, 0x00040020,
    0x00000012, 0x00000003, 0x00000007, 0x00050036, 0x00000002, 0x00000004, 0x00000000, 0x00000003,
    0x000200f8, 0x00000005, 0x0004003d, 0x00000008, 0x0000000f, 0x0000000d, 0x00050051, 0x00000006,
    0x00000013, 0x0000000f, 0x00000000, 0x00050051, 0x00000006, 0x00000014, 0x0000000f, 0x00000001,
    0x00050051, 0x00000006, 0x00000015, 0x0000000f, 0x00000002, 0x00070050, 0x00000007, 0x00000016,
    0x00000013, 0x00000014, 0x00000015, 0x0000000e, 0x00050041, 0x00000012, 0x00000017, 0x0000000b,
    0x00000011, 0x0003003e, 0x00000017, 0x00000016, 0x000100fd, 0x00010038,
];

/// Compiled SPIR-V bytecode for sky gradient fragment shader
pub static SKY_FRAG_SPV: &[u32] = &[
    0x07230203, 0x00010000, 0x00080007, 0x00000012, 0x00000000,
    0x00020011, 0x00000001,
    0x0006000b, 0x00000001, 0x4c534c47, 0x2e746473, 0x3035342e, 0x00000000,
    0x0003000e, 0x00000000, 0x00000001,
    0x0006000f, 0x00000004, 0x00000004, 0x6e69616d, 0x00000000, 0x00000009,
    0x00030010, 0x00000004, 0x00000007,
    0x00030003, 0x00000002, 0x000001c2, 0x00040005, 0x00000004, 0x6e69616d, 0x00000000,
    0x00040005, 0x00000009, 0x4374756f, 0x726f6c6f, 0x00000000, 0x00040047, 0x00000009, 0x0000001e, 0x00000000,
    0x00020013, 0x00000002, 0x00030021, 0x00000003, 0x00000002, 0x00030016, 0x00000006, 0x00000020,
    0x00040017, 0x00000007, 0x00000006, 0x00000004, 0x00040020, 0x00000008, 0x00000003, 0x00000007,
    0x0004003b, 0x00000008, 0x00000009, 0x00000003,
    0x0004002b, 0x00000006, 0x0000000a, 0x3e4ccccd, // 0.2
    0x0004002b, 0x00000006, 0x0000000b, 0x3ecccccd, // 0.4
    0x0004002b, 0x00000006, 0x0000000c, 0x3f4ccccd, // 0.8
    0x0004002b, 0x00000006, 0x0000000d, 0x3f800000, // 1.0
    0x0007002c, 0x00000007, 0x0000000e, 0x0000000a, 0x0000000b, 0x0000000c, 0x0000000d,
    0x00050036, 0x00000002, 0x00000004, 0x00000000, 0x00000003,
    0x000200f8, 0x00000005, 0x0003003e, 0x00000009, 0x0000000e, 0x000100fd, 0x00010038,
];

/// Compiled SPIR-V bytecode for terrain vertex shader
pub static TERRAIN_VERT_SPV: &[u32] = SKY_VERT_SPV;

/// Compiled SPIR-V bytecode for terrain fragment shader
pub static TERRAIN_FRAG_SPV: &[u32] = &[
    0x07230203, 0x00010000, 0x00080007, 0x00000012, 0x00000000,
    0x00020011, 0x00000001,
    0x0006000b, 0x00000001, 0x4c534c47, 0x2e746473, 0x3035342e, 0x00000000,
    0x0003000e, 0x00000000, 0x00000001,
    0x0006000f, 0x00000004, 0x00000004, 0x6e69616d, 0x00000000, 0x00000009,
    0x00030010, 0x00000004, 0x00000007,
    0x00030003, 0x00000002, 0x000001c2, 0x00040005, 0x00000004, 0x6e69616d, 0x00000000,
    0x00040005, 0x00000009, 0x4374756f, 0x726f6c6f, 0x00000000, 0x00040047, 0x00000009, 0x0000001e, 0x00000000,
    0x00020013, 0x00000002, 0x00030021, 0x00000003, 0x00000002, 0x00030016, 0x00000006, 0x00000020,
    0x00040017, 0x00000007, 0x00000006, 0x00000004, 0x00040020, 0x00000008, 0x00000003, 0x00000007,
    0x0004003b, 0x00000008, 0x00000009, 0x00000003,
    0x0004002b, 0x00000006, 0x0000000a, 0x3e99999a, // 0.3
    0x0004002b, 0x00000006, 0x0000000b, 0x3e4ccccd, // 0.2
    0x0004002b, 0x00000006, 0x0000000c, 0x3dcccccd, // 0.1
    0x0004002b, 0x00000006, 0x0000000d, 0x3f800000, // 1.0
    0x0007002c, 0x00000007, 0x0000000e, 0x0000000a, 0x0000000b, 0x0000000c, 0x0000000d,
    0x00050036, 0x00000002, 0x00000004, 0x00000000, 0x00000003,
    0x000200f8, 0x00000005, 0x0003003e, 0x00000009, 0x0000000e, 0x000100fd, 0x00010038,
];

/// Compiled SPIR-V bytecode for precipitation vertex shader
pub static PRECIPITATION_VERT_SPV: &[u32] = SKY_VERT_SPV;

/// Compiled SPIR-V bytecode for precipitation fragment shader
pub static PRECIPITATION_FRAG_SPV: &[u32] = &[
    0x07230203, 0x00010000, 0x00080007, 0x00000012, 0x00000000,
    0x00020011, 0x00000001,
    0x0006000b, 0x00000001, 0x4c534c47, 0x2e746473, 0x3035342e, 0x00000000,
    0x0003000e, 0x00000000, 0x00000001,
    0x0006000f, 0x00000004, 0x00000004, 0x6e69616d, 0x00000000, 0x00000009,
    0x00030010, 0x00000004, 0x00000007,
    0x00030003, 0x00000002, 0x000001c2, 0x00040005, 0x00000004, 0x6e69616d, 0x00000000,
    0x00040005, 0x00000009, 0x4374756f, 0x726f6c6f, 0x00000000, 0x00040047, 0x00000009, 0x0000001e, 0x00000000,
    0x00020013, 0x00000002, 0x00030021, 0x00000003, 0x00000002, 0x00030016, 0x00000006, 0x00000020,
    0x00040017, 0x00000007, 0x00000006, 0x00000004, 0x00040020, 0x00000008, 0x00000003, 0x00000007,
    0x0004003b, 0x00000008, 0x00000009, 0x00000003,
    0x0004002b, 0x00000006, 0x0000000a, 0x3f19999a, // 0.6
    0x0004002b, 0x00000006, 0x0000000b, 0x3f333333, // 0.7
    0x0004002b, 0x00000006, 0x0000000c, 0x3f800000, // 1.0
    0x0004002b, 0x00000006, 0x0000000d, 0x3f800000, // 1.0
    0x0007002c, 0x00000007, 0x0000000e, 0x0000000a, 0x0000000b, 0x0000000c, 0x0000000d,
    0x00050036, 0x00000002, 0x00000004, 0x00000000, 0x00000003,
    0x000200f8, 0x00000005, 0x0003003e, 0x00000009, 0x0000000e, 0x000100fd, 0x00010038,
];

/// Creates standard 3D graphics pipeline bound to offscreen render pass using MODEL_VERT_SPV & MODEL_FRAG_SPV
pub fn create_graphics_pipeline(
    device: &Device,
    render_pass: vk::RenderPass,
    pipeline_layout: vk::PipelineLayout,
    width: u32,
    height: u32,
) -> Result<vk::Pipeline, String> {
    let vert_module = create_shader_module(device, MODEL_VERT_SPV)?;
    let frag_module = create_shader_module(device, MODEL_FRAG_SPV)?;

    let entry_name = std::ffi::CString::new("main").unwrap();

    let vert_stage = vk::PipelineShaderStageCreateInfo::default()
        .stage(vk::ShaderStageFlags::VERTEX)
        .module(vert_module)
        .name(&entry_name);

    let frag_stage = vk::PipelineShaderStageCreateInfo::default()
        .stage(vk::ShaderStageFlags::FRAGMENT)
        .module(frag_module)
        .name(&entry_name);

    let stages = [vert_stage, frag_stage];

    // Vertex3D 48-byte layout binding
    let binding_desc = vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(48)
        .input_rate(vk::VertexInputRate::VERTEX);

    let attr_pos = vk::VertexInputAttributeDescription::default()
        .location(0)
        .binding(0)
        .format(vk::Format::R32G32B32_SFLOAT)
        .offset(0);

    let attr_norm = vk::VertexInputAttributeDescription::default()
        .location(1)
        .binding(0)
        .format(vk::Format::R32G32B32_SFLOAT)
        .offset(12);

    let attr_tan = vk::VertexInputAttributeDescription::default()
        .location(2)
        .binding(0)
        .format(vk::Format::R32G32B32A32_SFLOAT)
        .offset(24);

    let attr_uv = vk::VertexInputAttributeDescription::default()
        .location(3)
        .binding(0)
        .format(vk::Format::R32G32_SFLOAT)
        .offset(40);

    let bindings = [binding_desc];
    let attributes = [attr_pos, attr_norm, attr_tan, attr_uv];

    let vertex_input_info = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&bindings)
        .vertex_attribute_descriptions(&attributes);

    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
        .primitive_restart_enable(false);

    let viewport = vk::Viewport::default()
        .x(0.0)
        .y(0.0)
        .width(width as f32)
        .height(height as f32)
        .min_depth(0.0)
        .max_depth(1.0);

    let scissor = vk::Rect2D::default()
        .offset(vk::Offset2D { x: 0, y: 0 })
        .extent(vk::Extent2D { width, height });

    let viewports = [viewport];
    let scissors = [scissor];

    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewports(&viewports)
        .scissors(&scissors);

    let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
        .depth_clamp_enable(false)
        .rasterizer_discard_enable(false)
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .depth_bias_enable(false);

    let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
        .sample_shading_enable(false)
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);

    // Reverse-Z depth comparison: GreaterOrEqual
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(true)
        .depth_compare_op(vk::CompareOp::GREATER_OR_EQUAL)
        .depth_bounds_test_enable(false)
        .stencil_test_enable(false);

    let color_blend_attachment = vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(
            vk::ColorComponentFlags::R
                | vk::ColorComponentFlags::G
                | vk::ColorComponentFlags::B
                | vk::ColorComponentFlags::A,
        )
        .blend_enable(false);

    let attachments = [color_blend_attachment];
    let color_blending = vk::PipelineColorBlendStateCreateInfo::default()
        .logic_op_enable(false)
        .attachments(&attachments);

    let pipeline_info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input_info)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterizer)
        .multisample_state(&multisampling)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&color_blending)
        .layout(pipeline_layout)
        .render_pass(render_pass)
        .subpass(0);

    let infos = [pipeline_info];
    let pipelines = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &infos, None) }
        .map_err(|(_, err)| format!("Failed to create graphics pipeline: {:?}", err))?;

    unsafe {
        device.destroy_shader_module(vert_module, None);
        device.destroy_shader_module(frag_module, None);
    }

    Ok(pipelines[0])
}
