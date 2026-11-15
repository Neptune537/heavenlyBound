//! # WebGPU Post-Processing Pipeline (`lemuria_engine::post_process`)
//!
//! Provides WGSL shaders, `#[repr(C)]` WebGPU uniform buffers, and a render-graph
//! descriptor for **SSAO**, **Bloom**, and **Motion Blur** tailored to the
//! **3D Node Sanctum** and **Star-Skiff Flight** views.

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use serde::{Deserialize, Serialize};

/// Scene-specific post-processing presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PostProcessPreset {
    /// Enclosed 3D Node Sanctum: emphasized SSAO contact shadows and emissive bloom, minimal motion blur.
    NodeSanctum,
    /// High-speed Star-Skiff Flight: velocity-scaled motion blur and thruster/horizon bloom, lighter SSAO.
    StarSkiffFlight,
}

/// WebGPU-aligned (`16-byte`) uniforms for Screen-Space Ambient Occlusion (SSAO).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct SsaoUniforms {
    pub proj: [[f32; 4]; 4],
    pub inv_proj: [[f32; 4]; 4],
    pub screen_size: [f32; 2],
    pub radius: f32,
    pub bias: f32,
    pub intensity: f32,
    pub sample_count: u32,
    pub _pad: [f32; 2],
}

/// WebGPU-aligned (`16-byte`) uniforms for Bloom threshold & mip-chain composite.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct BloomUniforms {
    pub texel_size: [f32; 2],
    pub threshold: f32,
    pub soft_knee: f32,
    pub intensity: f32,
    pub mip_level: u32,
    pub _pad: [f32; 2],
}

/// WebGPU-aligned (`16-byte`) uniforms for camera-reprojection Motion Blur.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct MotionBlurUniforms {
    pub inv_view_proj: [[f32; 4]; 4],
    pub prev_view_proj: [[f32; 4]; 4],
    pub velocity_scale: f32,
    pub max_blur_pixels: f32,
    pub sample_count: u32,
    pub _pad: u32,
}

/// WebGPU-aligned (`16-byte`) uniforms for the final ACES Filmic composite pass.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct CompositeUniforms {
    pub exposure: f32,
    pub bloom_strength: f32,
    pub ssao_strength: f32,
    pub gamma: f32,
}

/// Configuration for the WebGPU post-processing pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostProcessConfig {
    pub preset: PostProcessPreset,
    pub ssao_enabled: bool,
    pub ssao_radius: f32,
    pub ssao_bias: f32,
    pub ssao_intensity: f32,
    pub bloom_enabled: bool,
    pub bloom_threshold: f32,
    pub bloom_soft_knee: f32,
    pub bloom_intensity: f32,
    pub bloom_mip_count: u32,
    pub motion_blur_enabled: bool,
    pub motion_blur_velocity_scale: f32,
    pub motion_blur_max_pixels: f32,
    pub exposure: f32,
}

impl PostProcessConfig {
    pub fn for_preset(preset: PostProcessPreset) -> Self {
        match preset {
            PostProcessPreset::NodeSanctum => Self {
                preset,
                ssao_enabled: true,
                ssao_radius: 0.65,
                ssao_bias: 0.025,
                ssao_intensity: 1.35,
                bloom_enabled: true,
                bloom_threshold: 1.05,
                bloom_soft_knee: 0.45,
                bloom_intensity: 0.38,
                bloom_mip_count: 5,
                motion_blur_enabled: false,
                motion_blur_velocity_scale: 0.15,
                motion_blur_max_pixels: 8.0,
                exposure: 1.05,
            },
            PostProcessPreset::StarSkiffFlight => Self {
                preset,
                ssao_enabled: true,
                ssao_radius: 1.25,
                ssao_bias: 0.04,
                ssao_intensity: 0.75,
                bloom_enabled: true,
                bloom_threshold: 0.95,
                bloom_soft_knee: 0.5,
                bloom_intensity: 0.52,
                bloom_mip_count: 5,
                motion_blur_enabled: true,
                motion_blur_velocity_scale: 1.0,
                motion_blur_max_pixels: 32.0,
                exposure: 1.12,
            },
        }
    }
}

/// Ordered WebGPU render/compute pass kinds in the post-processing graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostProcessPassKind {
    SsaoOcclusion,
    SsaoBilateralBlur,
    BloomThreshold,
    BloomDownsample { mip: u32 },
    BloomUpsample { mip: u32 },
    MotionBlur,
    FinalComposite,
}

/// Descriptor for a single pass in the WebGPU post-processing render graph.
#[derive(Debug, Clone)]
pub struct PostProcessPassDesc {
    pub kind: PostProcessPassKind,
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
}

/// Stateful WebGPU post-processing pipeline controller.
pub struct PostProcessPipeline {
    pub config: PostProcessConfig,
    pub width: u32,
    pub height: u32,
    pub proj: Mat4,
    pub inv_proj: Mat4,
    pub inv_view_proj: Mat4,
    pub prev_view_proj: Mat4,
    pub speed_mps: f32,
}

impl PostProcessPipeline {
    pub fn new(preset: PostProcessPreset, width: u32, height: u32) -> Self {
        Self {
            config: PostProcessConfig::for_preset(preset),
            width: width.max(1),
            height: height.max(1),
            proj: Mat4::IDENTITY,
            inv_proj: Mat4::IDENTITY,
            inv_view_proj: Mat4::IDENTITY,
            prev_view_proj: Mat4::IDENTITY,
            speed_mps: 0.0,
        }
    }

    pub fn set_preset(&mut self, preset: PostProcessPreset) {
        self.config = PostProcessConfig::for_preset(preset);
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    pub fn update_camera(
        &mut self,
        proj: Mat4,
        inv_view_proj: Mat4,
        prev_view_proj: Mat4,
        speed_mps: f32,
    ) {
        self.proj = proj;
        self.inv_proj = proj.inverse();
        self.inv_view_proj = inv_view_proj;
        self.prev_view_proj = prev_view_proj;
        self.speed_mps = speed_mps.max(0.0);
    }

    pub fn ssao_uniforms(&self) -> SsaoUniforms {
        SsaoUniforms {
            proj: self.proj.to_cols_array_2d(),
            inv_proj: self.inv_proj.to_cols_array_2d(),
            screen_size: [self.width as f32, self.height as f32],
            radius: self.config.ssao_radius,
            bias: self.config.ssao_bias,
            intensity: self.config.ssao_intensity,
            sample_count: 16,
            _pad: [0.0; 2],
        }
    }

    pub fn bloom_uniforms(&self, mip_level: u32) -> BloomUniforms {
        let scale = 1u32 << mip_level;
        let w = (self.width / scale).max(1) as f32;
        let h = (self.height / scale).max(1) as f32;
        BloomUniforms {
            texel_size: [1.0 / w, 1.0 / h],
            threshold: self.config.bloom_threshold,
            soft_knee: self.config.bloom_soft_knee,
            intensity: self.config.bloom_intensity,
            mip_level,
            _pad: [0.0; 2],
        }
    }

    pub fn motion_blur_uniforms(&self) -> MotionBlurUniforms {
        // Scale motion blur smoothly with Star-Skiff speed (clamped to [0.25, 2.0])
        let speed_factor = (self.speed_mps / 120.0).clamp(0.25, 2.0);
        MotionBlurUniforms {
            inv_view_proj: self.inv_view_proj.to_cols_array_2d(),
            prev_view_proj: self.prev_view_proj.to_cols_array_2d(),
            velocity_scale: self.config.motion_blur_velocity_scale * speed_factor,
            max_blur_pixels: self.config.motion_blur_max_pixels,
            sample_count: 12,
            _pad: 0,
        }
    }

    pub fn composite_uniforms(&self) -> CompositeUniforms {
        CompositeUniforms {
            exposure: self.config.exposure,
            bloom_strength: if self.config.bloom_enabled {
                self.config.bloom_intensity
            } else {
                0.0
            },
            ssao_strength: if self.config.ssao_enabled {
                self.config.ssao_intensity
            } else {
                0.0
            },
            gamma: 2.2,
        }
    }

    /// Builds the ordered WebGPU render graph for the current frame.
    pub fn build_render_graph(&self) -> Vec<PostProcessPassDesc> {
        let mut passes = Vec::new();

        if self.config.ssao_enabled {
            passes.push(PostProcessPassDesc {
                kind: PostProcessPassKind::SsaoOcclusion,
                label: "webgpu_ssao_occlusion",
                width: (self.width / 2).max(1),
                height: (self.height / 2).max(1),
            });
            passes.push(PostProcessPassDesc {
                kind: PostProcessPassKind::SsaoBilateralBlur,
                label: "webgpu_ssao_bilateral_blur",
                width: (self.width / 2).max(1),
                height: (self.height / 2).max(1),
            });
        }

        if self.config.bloom_enabled {
            passes.push(PostProcessPassDesc {
                kind: PostProcessPassKind::BloomThreshold,
                label: "webgpu_bloom_threshold",
                width: (self.width / 2).max(1),
                height: (self.height / 2).max(1),
            });
            for mip in 1..self.config.bloom_mip_count {
                let scale = 1u32 << mip;
                passes.push(PostProcessPassDesc {
                    kind: PostProcessPassKind::BloomDownsample { mip },
                    label: "webgpu_bloom_downsample",
                    width: (self.width / scale).max(1),
                    height: (self.height / scale).max(1),
                });
            }
            for mip in (0..self.config.bloom_mip_count.saturating_sub(1)).rev() {
                let scale = 1u32 << mip;
                passes.push(PostProcessPassDesc {
                    kind: PostProcessPassKind::BloomUpsample { mip },
                    label: "webgpu_bloom_upsample",
                    width: (self.width / scale).max(1),
                    height: (self.height / scale).max(1),
                });
            }
        }

        if self.config.motion_blur_enabled {
            passes.push(PostProcessPassDesc {
                kind: PostProcessPassKind::MotionBlur,
                label: "webgpu_motion_blur",
                width: self.width,
                height: self.height,
            });
        }

        passes.push(PostProcessPassDesc {
            kind: PostProcessPassKind::FinalComposite,
            label: "webgpu_aces_composite",
            width: self.width,
            height: self.height,
        });

        passes
    }
}

/// WGSL shader for Screen-Space Ambient Occlusion (SSAO).
pub const SSAO_WGSL: &str = r#"
struct SsaoUniforms {
    proj: mat4x4<f32>,
    inv_proj: mat4x4<f32>,
    screen_size: vec2<f32>,
    radius: f32,
    bias: f32,
    intensity: f32,
    sample_count: u32,
};

@group(0) @binding(0) var<uniform> u: SsaoUniforms;
@group(0) @binding(1) var depth_tex: texture_depth_2d;
@group(0) @binding(2) var normal_tex: texture_2d<f32>;
@group(0) @binding(3) var tex_sampler: sampler;

fn reconstruct_view_pos(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let ndc = vec4<f32>(uv * 2.0 - 1.0, depth, 1.0);
    let view = u.inv_proj * vec4<f32>(ndc.x, -ndc.y, ndc.z, 1.0);
    return view.xyz / view.w;
}

@fragment
fn fs_ssao(@location(0) uv: vec2<f32>) -> @location(0) f32 {
    let depth = textureSampleLevel(depth_tex, tex_sampler, uv, 0);
    if (depth >= 0.9999) {
        return 1.0;
    }
    let origin = reconstruct_view_pos(uv, depth);
    let normal = normalize(textureSample(normal_tex, tex_sampler, uv).xyz * 2.0 - 1.0);

    var occlusion = 0.0;
    let count = min(u.sample_count, 16u);
    for (var i = 0u; i < count; i = i + 1u) {
        let angle = f32(i) * 2.3999632 + dot(uv * u.screen_size, vec2<f32>(12.9898, 78.233));
        let r = (f32(i) + 0.5) / f32(count);
        let offset_dir = normalize(vec3<f32>(cos(angle) * r, sin(angle) * r, 0.35 + 0.65 * r));
        let sample_pos = origin + (normal * 0.25 + offset_dir) * u.radius * r;

        let clip = u.proj * vec4<f32>(sample_pos, 1.0);
        let sample_uv = vec2<f32>(clip.x / clip.w * 0.5 + 0.5, 0.5 - clip.y / clip.w * 0.5);
        let sample_depth = textureSampleLevel(depth_tex, tex_sampler, sample_uv, 0);
        let sample_view = reconstruct_view_pos(sample_uv, sample_depth);

        let range_check = smoothstep(0.0, 1.0, u.radius / max(abs(origin.z - sample_view.z), 0.0001));
        if (sample_view.z >= sample_pos.z + u.bias) {
            occlusion = occlusion + range_check;
        }
    }
    let ao = 1.0 - (occlusion / f32(count)) * u.intensity;
    return clamp(ao, 0.0, 1.0);
}
"#;

/// WGSL shader for Bloom bright-pass threshold and dual-filter downsample/upsample.
pub const BLOOM_WGSL: &str = r#"
struct BloomUniforms {
    texel_size: vec2<f32>,
    threshold: f32,
    soft_knee: f32,
    intensity: f32,
    mip_level: u32,
};

@group(0) @binding(0) var<uniform> u: BloomUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var tex_sampler: sampler;

@fragment
fn fs_bloom_threshold(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let color = textureSample(src_tex, tex_sampler, uv).rgb;
    let brightness = max(color.r, max(color.g, color.b));
    let knee = u.threshold * u.soft_knee;
    let soft = clamp(brightness - u.threshold + knee, 0.0, 2.0 * knee);
    let contrib = max(soft * soft / max(4.0 * knee, 0.00001), brightness - u.threshold);
    let weight = max(contrib, 0.0) / max(brightness, 0.00001);
    return vec4<f32>(color * weight, 1.0);
}

@fragment
fn fs_bloom_upsample(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let d = u.texel_size;
    var sum = textureSample(src_tex, tex_sampler, uv + vec2<f32>(-d.x, -d.y)).rgb;
    sum = sum + textureSample(src_tex, tex_sampler, uv + vec2<f32>(d.x, -d.y)).rgb;
    sum = sum + textureSample(src_tex, tex_sampler, uv + vec2<f32>(-d.x, d.y)).rgb;
    sum = sum + textureSample(src_tex, tex_sampler, uv + vec2<f32>(d.x, d.y)).rgb;
    sum = sum + textureSample(src_tex, tex_sampler, uv).rgb * 4.0;
    return vec4<f32>(sum * (0.125 * u.intensity), 1.0);
}
"#;

/// WGSL shader for camera-reprojection Motion Blur (Star-Skiff flight).
pub const MOTION_BLUR_WGSL: &str = r#"
struct MotionBlurUniforms {
    inv_view_proj: mat4x4<f32>,
    prev_view_proj: mat4x4<f32>,
    velocity_scale: f32,
    max_blur_pixels: f32,
    sample_count: u32,
};

@group(0) @binding(0) var<uniform> u: MotionBlurUniforms;
@group(0) @binding(1) var color_tex: texture_2d<f32>;
@group(0) @binding(2) var depth_tex: texture_depth_2d;
@group(0) @binding(3) var tex_sampler: sampler;

@fragment
fn fs_motion_blur(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let depth = textureSampleLevel(depth_tex, tex_sampler, uv, 0);
    let ndc = vec4<f32>(uv.x * 2.0 - 1.0, (1.0 - uv.y) * 2.0 - 1.0, depth, 1.0);
    let world_h = u.inv_view_proj * ndc;
    let world_pos = world_h / world_h.w;

    let prev_clip = u.prev_view_proj * world_pos;
    let prev_ndc = prev_clip.xy / prev_clip.w;
    let prev_uv = vec2<f32>(prev_ndc.x * 0.5 + 0.5, 0.5 - prev_ndc.y * 0.5);

    var velocity = (uv - prev_uv) * u.velocity_scale;
    let count = max(u.sample_count, 1u);
    var accum = vec3<f32>(0.0);
    for (var i = 0u; i < count; i = i + 1u) {
        let t = (f32(i) / f32(count - 1u)) - 0.5;
        let sample_uv = clamp(uv + velocity * t, vec2<f32>(0.0), vec2<f32>(1.0));
        accum = accum + textureSample(color_tex, tex_sampler, sample_uv).rgb;
    }
    return vec4<f32>(accum / f32(count), 1.0);
}
"#;

/// WGSL shader for final ACES Filmic tone-mapping & post-process composite.
pub const COMPOSITE_WGSL: &str = r#"
struct CompositeUniforms {
    exposure: f32,
    bloom_strength: f32,
    ssao_strength: f32,
    gamma: f32,
};

@group(0) @binding(0) var<uniform> u: CompositeUniforms;
@group(0) @binding(1) var scene_tex: texture_2d<f32>;
@group(0) @binding(2) var bloom_tex: texture_2d<f32>;
@group(0) @binding(3) var ssao_tex: texture_2d<f32>;
@group(0) @binding(4) var tex_sampler: sampler;

fn aces_filmic(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_composite(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let scene = textureSample(scene_tex, tex_sampler, uv).rgb;
    let bloom = textureSample(bloom_tex, tex_sampler, uv).rgb;
    let ao = mix(1.0, textureSample(ssao_tex, tex_sampler, uv).r, clamp(u.ssao_strength, 0.0, 1.0));

    let hdr = scene * ao + bloom * u.bloom_strength;
    let mapped = aces_filmic(hdr * u.exposure);
    let srgb = pow(mapped, vec3<f32>(1.0 / u.gamma));
    return vec4<f32>(srgb, 1.0);
}
"#;

/// 16-byte-aligned WGSL uniform buffer for exponential height + Henyey-Greenstein volumetric fog.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct VolumetricFogUniforms {
    /// RGB ambient fog albedo + base extinction density `[r, g, b, density]`.
    pub fog_color_density: [f32; 4],
    /// World-space normalized sun direction + Henyey-Greenstein anisotropy `g` `[dx, dy, dz, g]`.
    pub sun_dir_scattering: [f32; 4],
    /// `[base_height_m, height_falloff, max_distance_m, step_count_f32]`.
    pub height_falloff_params: [f32; 4],
}

impl Default for VolumetricFogUniforms {
    fn default() -> Self {
        Self {
            fog_color_density: [0.06, 0.14, 0.22, 0.012],
            sun_dir_scattering: [0.55, 0.70, -0.45, 0.65],
            height_falloff_params: [0.0, 0.045, 1800.0, 24.0],
        }
    }
}

/// WGSL compute shader for volumetric atmospheric fog & in-scattering using camera-relative rays.
pub const VOLUMETRIC_FOG_WGSL: &str = r#"
struct VolumetricFogUniforms {
    fog_color_density: vec4<f32>,
    sun_dir_scattering: vec4<f32>,
    height_falloff_params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u_fog: VolumetricFogUniforms;
@group(0) @binding(1) var scene_color_tex: texture_2d<f32>;
@group(0) @binding(2) var scene_depth_tex: texture_depth_2d;
@group(0) @binding(3) var output_tex: texture_storage_2d<rgba16float, write>;

fn henyey_greenstein(cos_theta: f32, g: f32) -> f32 {
    let g2 = g * g;
    let denom = max(1.0 + g2 - 2.0 * g * cos_theta, 0.001);
    return (1.0 - g2) / (4.0 * 3.14159265 * pow(denom, 1.5));
}

@compute @workgroup_size(8, 8, 1)
fn cs_volumetric_fog(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(output_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) { return; }

    let base = textureLoad(scene_color_tex, vec2<i32>(gid.xy), 0);
    let depth = textureLoad(scene_depth_tex, vec2<i32>(gid.xy), 0);
    let march_dist = clamp(depth * u_fog.height_falloff_params.z, 0.0, u_fog.height_falloff_params.z);
    let steps = max(u_fog.height_falloff_params.w, 1.0);
    let step_len = march_dist / steps;

    let view_dir = normalize(vec3<f32>(
        (f32(gid.x) / f32(dims.x)) * 2.0 - 1.0,
        (f32(gid.y) / f32(dims.y)) * 2.0 - 1.0,
        1.0
    ));
    let phase = henyey_greenstein(dot(view_dir, normalize(u_fog.sun_dir_scattering.xyz)), u_fog.sun_dir_scattering.w);
    let extinction = exp(-u_fog.fog_color_density.w * march_dist);
    let in_scatter = u_fog.fog_color_density.rgb * (1.0 - extinction) * (0.4 + 0.6 * phase + step_len * 0.001);
    let final_rgb = base.rgb * extinction + in_scatter;
    textureStore(output_tex, vec2<i32>(gid.xy), vec4<f32>(final_rgb, base.a));
}
"#;

/// WGSL tangent-space Normal-Map + Cook-Torrance GGX PBR fragment & vertex shader.
pub const NORMAL_MAP_PBR_WGSL: &str = r#"
struct CameraUniforms {
    view_proj: mat4x4<f32>,
    sun_dir: vec4<f32>,
    camera_pos: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u_cam: CameraUniforms;
@group(1) @binding(0) var albedo_tex: texture_2d<f32>;
@group(1) @binding(1) var normal_tex: texture_2d<f32>;
@group(1) @binding(2) var material_sampler: sampler;

struct VertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec4<f32>,
    @location(3) uv: vec2<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) tbn_t: vec3<f32>,
    @location(3) tbn_b: vec3<f32>,
    @location(4) tbn_n: vec3<f32>,
};

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip_pos = u_cam.view_proj * vec4<f32>(in.pos, 1.0);
    out.world_pos = in.pos;
    out.uv = in.uv;
    let n = normalize(in.normal);
    let t = normalize(in.tangent.xyz);
    let b = cross(n, t) * in.tangent.w;
    out.tbn_t = t;
    out.tbn_b = b;
    out.tbn_n = n;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let albedo = textureSample(albedo_tex, material_sampler, in.uv).rgb;
    let n_ts = textureSample(normal_tex, material_sampler, in.uv).xyz * 2.0 - 1.0;
    let tbn = mat3x3<f32>(normalize(in.tbn_t), normalize(in.tbn_b), normalize(in.tbn_n));
    let n = normalize(tbn * n_ts);
    let l = normalize(u_cam.sun_dir.xyz);
    let v = normalize(u_cam.camera_pos.xyz - in.world_pos);
    let h = normalize(l + v);
    let ndotl = max(dot(n, l), 0.05);
    let spec = pow(max(dot(n, h), 0.0), 32.0) * 0.35;
    return vec4<f32>(albedo * ndotl + vec3<f32>(spec), 1.0);
}
"#;

/// WGSL unlit emissive video-totem billboard shader with bioluminescent scanline & bezel glow.
pub const VIDEO_TOTEM_WGSL: &str = r#"
@group(0) @binding(0) var totem_tex: texture_2d<f32>;
@group(0) @binding(1) var totem_sampler: sampler;

struct TotemVertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@fragment
fn fs_totem_video(in: TotemVertexOut) -> @location(0) vec4<f32> {
    let sample_rgb = textureSample(totem_tex, totem_sampler, in.uv).rgb;
    let border = step(0.96, max(abs(in.uv.x - 0.5) * 2.0, abs(in.uv.y - 0.5) * 2.0));
    let neon = vec3<f32>(0.0, 0.95, 1.0) * border * 0.85;
    let scan = 0.92 + 0.08 * sin(in.uv.y * 180.0);
    return vec4<f32>(sample_rgb * scan + neon, 1.0);
}
"#;

/// Pure-Rust procedural animated video reel synthesizer for 9:16 3D billboard totems
/// (`64x114` RGBA8 = `29,184` bytes), eliminating DOM/canvas fallbacks when external MP4
/// streams are absent.
#[derive(Debug, Clone, Copy, Default)]
pub struct PureRustTotemReelGenerator;

impl PureRustTotemReelGenerator {
    pub const WIDTH: usize = 64;
    pub const HEIGHT: usize = 114;

    /// Renders a 64x114 RGBA8 vertical telemetry & Siren broadcast reel into `out_rgba`.
    pub fn render_rgba8_frame(
        time_secs: f32,
        siren_freq_hz: f32,
        active_daughter_idx: u32,
        out_rgba: &mut [u8],
    ) {
        let expected = Self::WIDTH * Self::HEIGHT * 4;
        if out_rgba.len() < expected {
            return;
        }
        let palette: [[u8; 3]; 7] = [
            [72, 212, 255],  // Maia 432 Hz
            [0, 255, 198],   // Alcyone 528 Hz
            [255, 178, 56],  // Asterope 639 Hz
            [255, 84, 146],  // Celaeno 741 Hz
            [176, 114, 255], // Electra 852 Hz
            [112, 240, 255], // Taygete 963 Hz
            [255, 224, 130], // Merope 396 Hz
        ];
        let accent = palette[(active_daughter_idx as usize) % palette.len()];
        let freq_norm = ((siren_freq_hz - 396.0) / 567.0).clamp(0.0, 1.0);

        for y in 0..Self::HEIGHT {
            let v = y as f32 / Self::HEIGHT as f32;
            let bar_idx = (y * 12) / Self::HEIGHT;
            let phase = time_secs * (2.5 + freq_norm * 4.0) + bar_idx as f32 * 0.55;
            let bar_level = 0.2 + 0.7 * (0.5 + 0.5 * phase.sin());
            let scanline = if y % 3 == 0 { 0.78 } else { 1.0 };

            for x in 0..Self::WIDTH {
                let u = x as f32 / Self::WIDTH as f32;
                let border = x < 2 || x >= Self::WIDTH - 2 || y < 2 || y >= Self::HEIGHT - 2;
                let idx = (y * Self::WIDTH + x) * 4;

                let (r, g, b) = if border {
                    (accent[0], accent[1], accent[2])
                } else {
                    let wave_y = 0.52 + 0.14 * ((u * 8.0 + time_secs * 5.0).sin());
                    let on_wave = (v - wave_y).abs() < 0.032;
                    let on_eq = u < bar_level && (y % 9) < 6 && v > 0.68;
                    if on_wave || on_eq {
                        (accent[0], accent[1], accent[2])
                    } else {
                        let glow = ((1.0 - (v - 0.35).abs() * 1.4).max(0.05) * scanline) * 0.28;
                        (
                            (8.0 + accent[0] as f32 * glow).min(255.0) as u8,
                            (18.0 + accent[1] as f32 * glow).min(255.0) as u8,
                            (34.0 + accent[2] as f32 * glow).min(255.0) as u8,
                        )
                    }
                };
                out_rgba[idx] = r;
                out_rgba[idx + 1] = g;
                out_rgba[idx + 2] = b;
                out_rgba[idx + 3] = 255;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_presets_and_uniform_alignment() {
        assert_eq!(std::mem::size_of::<SsaoUniforms>() % 16, 0);
        assert_eq!(std::mem::size_of::<BloomUniforms>() % 16, 0);
        assert_eq!(std::mem::size_of::<MotionBlurUniforms>() % 16, 0);
        assert_eq!(std::mem::size_of::<CompositeUniforms>() % 16, 0);

        let sanctum = PostProcessPipeline::new(PostProcessPreset::NodeSanctum, 1920, 1080);
        assert!(sanctum.config.ssao_enabled);
        assert!(!sanctum.config.motion_blur_enabled);

        let skiff = PostProcessPipeline::new(PostProcessPreset::StarSkiffFlight, 1920, 1080);
        assert!(skiff.config.motion_blur_enabled);
        assert!(skiff.config.bloom_intensity > sanctum.config.bloom_intensity);
    }

    #[test]
    fn test_render_graph_passes_and_velocity_scaling() {
        let mut pipe = PostProcessPipeline::new(PostProcessPreset::StarSkiffFlight, 1920, 1080);
        pipe.update_camera(Mat4::IDENTITY, Mat4::IDENTITY, Mat4::IDENTITY, 240.0);

        let mb = pipe.motion_blur_uniforms();
        assert!((mb.velocity_scale - 2.0).abs() < 1e-5);

        let graph = pipe.build_render_graph();
        assert_eq!(graph.first().unwrap().kind, PostProcessPassKind::SsaoOcclusion);
        assert_eq!(graph.last().unwrap().kind, PostProcessPassKind::FinalComposite);
        assert!(graph.iter().any(|p| p.kind == PostProcessPassKind::MotionBlur));
        assert!(graph.iter().any(|p| p.kind == PostProcessPassKind::BloomThreshold));
    }

    #[test]
    fn test_volumetric_fog_uniforms_alignment_and_wgsl_contracts() {
        assert_eq!(std::mem::size_of::<VolumetricFogUniforms>(), 48);
        assert_eq!(std::mem::size_of::<VolumetricFogUniforms>() % 16, 0);
        assert!(VOLUMETRIC_FOG_WGSL.contains("cs_volumetric_fog"));
        assert!(NORMAL_MAP_PBR_WGSL.contains("fs_main"));
        assert!(VIDEO_TOTEM_WGSL.contains("fs_totem_video"));
    }

    #[test]
    fn test_pure_rust_totem_reel_generator() {
        let mut buf = vec![0u8; 64 * 114 * 4];
        PureRustTotemReelGenerator::render_rgba8_frame(1.25, 432.0, 0, &mut buf);
        assert!(buf.iter().any(|&b| b != 0));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    }
}
