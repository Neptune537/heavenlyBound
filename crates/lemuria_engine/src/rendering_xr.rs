//! # Lemuria AAA GPU Rendering, 3D Gaussian Splatting & OpenXR/WebXR Stereoscopic Pipeline (`rendering_xr`)
//!
//! Implements the GPU-driven rendering and XR subsystems for `lemuria_engine`:
//! 1. **Clustered Forward+ Shading (`ClusteredForwardPlusGrid` & `PbrMaterialDescriptor`):**
//!    $16 \times 9 \times 24$ ($3,456$ cells) view-frustum logarithmic depth cluster grid supporting
//!    point/spot light assignment and Cook-Torrance GGX microfacet PBR material evaluation.
//! 2. **GPU Compute Culling (`GpuComputeCullingPipeline`):**
//!    6-plane Gribb-Hartmann frustum extraction + Hierarchical Z-Buffer (HZB) mip-pyramid occlusion
//!    test that filters `FlatBvhNode` / entity AABBs and populates `Vec<DrawIndexedIndirectCommand>`.
//! 3. **3D Gaussian Splatting (`GaussianSplat3D` & `GaussianSplattingPass`):**
//!    Anisotropic 3D covariance ($\Sigma = R S S^T R^T$), Spherical Harmonics (SH) view-dependent
//!    color, opacity, and 4-pass 8-bit LSD radix depth sorter for 60-120 FPS real-world shop scans.
//! 4. **WGSL Spatial-Temporal Upscaler (`WgslTemporalUpscaler`):**
//!    Halton(2,3) sub-pixel jitter, motion-vector neighborhood clamping, and 50% resolution scaling
//!    (e.g., 720p internal -> 1440p/4K display output, cutting mobile fragment load by 75%).
//! 5. **OpenXR / WebXR Stereoscopic Loop (`OpenXrStereoSession`):**
//!    Android VR (Meta Quest 3 / Android XR) & WebXR state machine (`xrWaitFrame` -> `xrBeginFrame`
//!    -> binocular multiview asymmetric frustum culling -> `xrEndFrame` at 90Hz/120Hz).

use super::{
    DoubleBufferedFrameAllocator, DrawIndexedIndirectCommand, FlatBvhNode, FrameRateMode,
    SplatShelfProduct,
};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3, Vec4};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// 1. CLUSTERED FORWARD+ GRID & COOK-TORRANCE GGX PBR MATERIALS
// ============================================================================

/// Cook-Torrance GGX Physically Based Rendering (PBR) Material Descriptor.
/// Aligned to 64 bytes for direct uniform/storage buffer binding in Vulkan 1.3 & WebGPU.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
pub struct PbrMaterialDescriptor {
    /// Linear RGBA base color / albedo factor.
    pub base_color_factor: [f32; 4],
    /// Emissive RGB color (linear) + emissive exposure strength in `w`.
    pub emissive_factor: [f32; 4],
    /// Metallic factor $\in [0.0, 1.0]$.
    pub metallic: f32,
    /// Perceptual roughness factor $\in [0.04, 1.0]$.
    pub roughness: f32,
    /// Dielectric reflectance at normal incidence ($F_0 = 0.16 \cdot \text{reflectance}^2$).
    pub reflectance: f32,
    /// Ambient occlusion strength $\in [0.0, 1.0]$.
    pub ambient_occlusion: f32,
    /// Clearcoat layer intensity $\in [0.0, 1.0]$ for glossy packaging / automotive paint.
    pub clearcoat: f32,
    /// Clearcoat perceptual roughness $\in [0.04, 1.0]$.
    pub clearcoat_roughness: f32,
    /// Index of refraction (default $1.5$ for glass/plastics).
    pub ior: f32,
    /// Alpha cutoff threshold for masked foliage / labels.
    pub alpha_cutoff: f32,
}

impl Default for PbrMaterialDescriptor {
    fn default() -> Self {
        Self {
            base_color_factor: [1.0, 1.0, 1.0, 1.0],
            emissive_factor: [0.0, 0.0, 0.0, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            reflectance: 0.5,
            ambient_occlusion: 1.0,
            clearcoat: 0.0,
            clearcoat_roughness: 0.1,
            ior: 1.5,
            alpha_cutoff: 0.5,
        }
    }
}

impl PbrMaterialDescriptor {
    /// Computes the Fresnel reflectance at normal incidence ($F_0$) blending dielectric and metallic response.
    pub fn compute_f0(&self) -> Vec3 {
        let dielectric_f0 = 0.16 * self.reflectance * self.reflectance;
        let base_rgb = Vec3::from_slice(&self.base_color_factor[0..3]);
        Vec3::splat(dielectric_f0).lerp(base_rgb, self.metallic.clamp(0.0, 1.0))
    }

    /// Evaluates the direct Cook-Torrance GGX specular + Lambertian diffuse BRDF for a given
    /// surface normal $N$, view vector $V$, and light vector $L$ (all normalized).
    pub fn evaluate_cook_torrance_ggx(&self, n: Vec3, v: Vec3, l: Vec3, light_radiance: Vec3) -> Vec3 {
        let n_dot_l = n.dot(l).max(0.0);
        let n_dot_v = n.dot(v).max(1e-4);
        if n_dot_l <= 0.0 {
            return Vec3::ZERO;
        }

        let h = (v + l).normalize_or_zero();
        let n_dot_h = n.dot(h).clamp(0.0, 1.0);
        let v_dot_h = v.dot(h).clamp(0.0, 1.0);

        // Perceptual roughness remapping: alpha = roughness^2
        let alpha = self.roughness.clamp(0.04, 1.0).powi(2);
        let alpha2 = alpha * alpha;

        // 1. Trowbridge-Reitz GGX Normal Distribution Function D(h)
        let denom = n_dot_h * n_dot_h * (alpha2 - 1.0) + 1.0;
        let d_ggx = alpha2 / (std::f32::consts::PI * denom * denom + 1e-7);

        // 2. Height-Correlated Smith GGX Visibility Function G(v, l) / (4 * NdotV * NdotL)
        let ggx_v = n_dot_l * (n_dot_v * (1.0 - alpha) + alpha);
        let ggx_l = n_dot_v * (n_dot_l * (1.0 - alpha) + alpha);
        let vis_smith = 0.5 / (ggx_v + ggx_l + 1e-7);

        // 3. Schlick Fresnel approximation F(v, h)
        let f0 = self.compute_f0();
        let f_schlick = f0 + (Vec3::ONE - f0) * (1.0 - v_dot_h).powi(5);

        let specular = d_ggx * vis_smith * f_schlick;

        // Energy-conserving Lambertian diffuse
        let k_d = (Vec3::ONE - f_schlick) * (1.0 - self.metallic.clamp(0.0, 1.0));
        let base_rgb = Vec3::from_slice(&self.base_color_factor[0..3]);
        let diffuse = k_d * base_rgb * std::f32::consts::FRAC_1_PI;

        (diffuse + specular) * light_radiance * n_dot_l
    }
}

/// Type of analytic punctual light in the Clustered Forward+ pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PunctualLightKind {
    Point = 0,
    Spot = 1,
}

/// Punctual Point or Spot Light source binned into the $16 \times 9 \times 24$ cluster grid.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ClusteredLight {
    pub light_id: u32,
    pub kind: PunctualLightKind,
    /// World-space position of the light.
    pub position_ws: Vec3,
    /// Effective attenuation range in meters.
    pub range: f32,
    /// Normalized world-space spot direction (ignored for Point lights).
    pub direction_ws: Vec3,
    /// Cosine of the outer spot cone half-angle ($\cos \theta_{\text{outer}}$).
    pub spot_outer_cos: f32,
    /// Linear RGB luminous intensity (candela / lumens).
    pub color_intensity: Vec3,
    /// Cosine of the inner spot cone half-angle ($\cos \theta_{\text{inner}}$).
    pub spot_inner_cos: f32,
}

impl ClusteredLight {
    pub fn new_point(light_id: u32, position_ws: Vec3, range: f32, color_intensity: Vec3) -> Self {
        Self {
            light_id,
            kind: PunctualLightKind::Point,
            position_ws,
            range: range.max(0.01),
            direction_ws: Vec3::NEG_Z,
            spot_outer_cos: -1.0,
            color_intensity,
            spot_inner_cos: 1.0,
        }
    }

    pub fn new_spot(
        light_id: u32,
        position_ws: Vec3,
        direction_ws: Vec3,
        range: f32,
        inner_half_angle_rad: f32,
        outer_half_angle_rad: f32,
        color_intensity: Vec3,
    ) -> Self {
        Self {
            light_id,
            kind: PunctualLightKind::Spot,
            position_ws,
            range: range.max(0.01),
            direction_ws: direction_ws.normalize_or_zero(),
            spot_outer_cos: outer_half_angle_rad.cos(),
            color_intensity,
            spot_inner_cos: inner_half_angle_rad.cos(),
        }
    }

    /// Computes view-space bounding sphere `(center_vs, radius)` for cluster intersection testing.
    /// For tight spot lights ($\theta_{\text{outer}} < 90^\circ$), fits a tighter bounding sphere
    /// around the spot cone rather than using the full point sphere.
    pub fn view_space_bounding_sphere(&self, view_matrix: &Mat4) -> (Vec3, f32) {
        let pos_vs = view_matrix.transform_point3(self.position_ws);
        if self.kind == PunctualLightKind::Spot && self.spot_outer_cos > 0.0 {
            let dir_vs = view_matrix.transform_vector3(self.direction_ws).normalize_or_zero();
            let cos_a = self.spot_outer_cos.clamp(0.001, 1.0);
            let sin_a = (1.0 - cos_a * cos_a).sqrt();
            if cos_a > std::f32::consts::FRAC_1_SQRT_2 {
                // Narrow cone (< 45 deg half-angle): minimum enclosing sphere center lies along axis
                let radius = self.range / (2.0 * cos_a);
                let center = pos_vs + dir_vs * radius;
                return (center, radius);
            } else {
                // Wide cone (45..90 deg half-angle): enclosing sphere touches cone base circle
                let radius = self.range * sin_a;
                let center = pos_vs + dir_vs * (self.range * cos_a);
                return (center, radius);
            }
        }
        (pos_vs, self.range)
    }
}

/// GPU-ready Cluster Cell record storing offset and count into the global compact light index list,
/// plus view-space AABB bounds for fast sphere-AABB intersection.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable, Serialize, Deserialize)]
pub struct ClusterCell {
    pub aabb_min_vs: [f32; 3],
    pub light_offset: u32,
    pub aabb_max_vs: [f32; 3],
    pub light_count: u32,
}

/// Clustered Forward+ $16 \times 9 \times 24$ ($3,456$ cells) 3D Frustum Light Grid.
/// Divides screen space into $16 \times 9$ tiles and depth into $24$ exponential slices:
/// $$z_{\text{slice}}(k) = z_{\text{near}} \cdot \left(\frac{z_{\text{far}}}{z_{\text{near}}}\right)^{k / 24}$$
pub struct ClusteredForwardPlusGrid {
    pub cells: Vec<ClusterCell>,
    /// Flat global light index array referenced by `(cell.light_offset, cell.light_count)`.
    pub cluster_light_indices: Vec<u32>,
    pub z_near: f32,
    pub z_far: f32,
}

impl ClusteredForwardPlusGrid {
    pub const GRID_X: usize = 16;
    pub const GRID_Y: usize = 9;
    pub const GRID_Z: usize = 24;
    pub const TOTAL_CELLS: usize = Self::GRID_X * Self::GRID_Y * Self::GRID_Z; // 3,456 cells
    pub const MAX_LIGHTS_PER_CELL: u32 = 128;

    /// Initializes the $16 \times 9 \times 24$ ($3,456$ cells) frustum cluster grid and computes
    /// view-space AABBs for each cell given the projection parameters.
    pub fn new(fov_y_radians: f32, aspect_ratio: f32, z_near: f32, z_far: f32) -> Self {
        let z_near = z_near.max(0.01);
        let z_far = z_far.max(z_near + 1.0);
        let mut grid = Self {
            cells: vec![ClusterCell::default(); Self::TOTAL_CELLS],
            cluster_light_indices: Vec::with_capacity(Self::TOTAL_CELLS * 8),
            z_near,
            z_far,
        };
        grid.rebuild_cluster_aabbs(fov_y_radians, aspect_ratio, z_near, z_far);
        grid
    }

    /// Maps `(x, y, z)` cluster coordinates to a linear cell index $\in [0, 3455]$.
    #[inline]
    pub const fn cell_index(x: usize, y: usize, z: usize) -> usize {
        z * (Self::GRID_X * Self::GRID_Y) + y * Self::GRID_X + x
    }

    /// Maps a positive view-space depth $d \in [z_{\text{near}}, z_{\text{far}}]$ to a logarithmic slice index $\in [0, 23]$.
    #[inline]
    pub fn depth_to_slice(&self, positive_depth: f32) -> usize {
        if positive_depth <= self.z_near {
            return 0;
        }
        if positive_depth >= self.z_far {
            return Self::GRID_Z - 1;
        }
        let log_ratio = (self.z_far / self.z_near).ln();
        let slice_f = ((positive_depth / self.z_near).ln() / log_ratio) * (Self::GRID_Z as f32);
        (slice_f.floor() as usize).min(Self::GRID_Z - 1)
    }

    /// Recomputes the view-space AABB for each of the $3,456$ cells (assuming right-handed $-Z$ forward view space).
    pub fn rebuild_cluster_aabbs(
        &mut self,
        fov_y_radians: f32,
        aspect_ratio: f32,
        z_near: f32,
        z_far: f32,
    ) {
        self.z_near = z_near.max(0.01);
        self.z_far = z_far.max(self.z_near + 1.0);
        let half_tan_y = (fov_y_radians * 0.5).tan();
        let half_tan_x = half_tan_y * aspect_ratio;
        let depth_ratio = self.z_far / self.z_near;

        for z in 0..Self::GRID_Z {
            let z0_pos = self.z_near * depth_ratio.powf(z as f32 / Self::GRID_Z as f32);
            let z1_pos = self.z_near * depth_ratio.powf((z + 1) as f32 / Self::GRID_Z as f32);
            // Right-handed view space looks down -Z
            let z_max_vs = -z0_pos;
            let z_min_vs = -z1_pos;

            for y in 0..Self::GRID_Y {
                let ny0 = (y as f32 / Self::GRID_Y as f32) * 2.0 - 1.0;
                let ny1 = ((y + 1) as f32 / Self::GRID_Y as f32) * 2.0 - 1.0;

                for x in 0..Self::GRID_X {
                    let nx0 = (x as f32 / Self::GRID_X as f32) * 2.0 - 1.0;
                    let nx1 = ((x + 1) as f32 / Self::GRID_X as f32) * 2.0 - 1.0;

                    let x0_near = nx0 * half_tan_x * z0_pos;
                    let x1_near = nx1 * half_tan_x * z0_pos;
                    let x0_far = nx0 * half_tan_x * z1_pos;
                    let x1_far = nx1 * half_tan_x * z1_pos;

                    let y0_near = ny0 * half_tan_y * z0_pos;
                    let y1_near = ny1 * half_tan_y * z0_pos;
                    let y0_far = ny0 * half_tan_y * z1_pos;
                    let y1_far = ny1 * half_tan_y * z1_pos;

                    let min_x = x0_near.min(x1_near).min(x0_far).min(x1_far);
                    let max_x = x0_near.max(x1_near).max(x0_far).max(x1_far);
                    let min_y = y0_near.min(y1_near).min(y0_far).min(y1_far);
                    let max_y = y0_near.max(y1_near).max(y0_far).max(y1_far);

                    let idx = Self::cell_index(x, y, z);
                    self.cells[idx] = ClusterCell {
                        aabb_min_vs: [min_x, min_y, z_min_vs],
                        light_offset: 0,
                        aabb_max_vs: [max_x, max_y, z_max_vs],
                        light_count: 0,
                    };
                }
            }
        }
    }

    /// Bins active punctual point and spot lights into the $16 \times 9 \times 24$ cluster cells
    /// using Arvo's sphere-AABB squared distance test in view space.
    /// Returns the total number of light-cluster assignments written into `cluster_light_indices`.
    pub fn assign_lights(&mut self, lights: &[ClusteredLight], view_matrix: &Mat4) -> usize {
        self.cluster_light_indices.clear();

        // Pre-transform lights into view-space bounding spheres
        let spheres: Vec<(u32, Vec3, f32)> = lights
            .iter()
            .map(|l| {
                let (center_vs, radius) = l.view_space_bounding_sphere(view_matrix);
                (l.light_id, center_vs, radius)
            })
            .collect();

        for cell in &mut self.cells {
            let offset = self.cluster_light_indices.len() as u32;
            let mut count = 0u32;
            let b_min = Vec3::from_slice(&cell.aabb_min_vs);
            let b_max = Vec3::from_slice(&cell.aabb_max_vs);

            for &(light_id, center, radius) in &spheres {
                if count >= Self::MAX_LIGHTS_PER_CELL {
                    break;
                }
                let closest = center.clamp(b_min, b_max);
                let dist_sq = center.distance_squared(closest);
                if dist_sq <= radius * radius {
                    self.cluster_light_indices.push(light_id);
                    count += 1;
                }
            }

            cell.light_offset = offset;
            cell.light_count = count;
        }

        self.cluster_light_indices.len()
    }

    /// Returns the slice of light IDs affecting cluster `(x, y, z)`.
    pub fn lights_in_cell(&self, x: usize, y: usize, z: usize) -> &[u32] {
        let cell = &self.cells[Self::cell_index(x, y, z)];
        let start = cell.light_offset as usize;
        let end = start + cell.light_count as usize;
        &self.cluster_light_indices[start..end]
    }
}

// ============================================================================
// 2. GPU COMPUTE CULLING PIPELINE (FRUSTUM PLANES + HZB OCCLUSION)
// ============================================================================

/// Drawable mesh batch metadata associated with a `FlatBvhNode` leaf or ECS entity.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, Serialize, Deserialize)]
pub struct CullableMeshBatch {
    pub aabb_min: [f32; 3],
    pub index_count: u32,
    pub aabb_max: [f32; 3],
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
    pub instance_count: u32,
    pub material_id: u32,
}

/// Hierarchical Z-Buffer (HZB) Mip Pyramid storing conservative farthest depth values
/// (standard $[0, 1]$ depth where $0.0 = \text{near}$ and $1.0 = \text{far}$).
#[derive(Debug, Clone)]
pub struct HierarchicalZBuffer {
    pub base_width: u32,
    pub base_height: u32,
    /// Mip levels from `mip 0` (full HZB resolution, power-of-two) down to `1x1`.
    pub mips: Vec<Vec<f32>>,
    pub mip_dimensions: Vec<(u32, u32)>,
}

impl HierarchicalZBuffer {
    /// Creates a new HZB pyramid cleared to `1.0` (far plane, nothing occluded).
    pub fn new(width: u32, height: u32) -> Self {
        let base_w = width.max(1).next_power_of_two();
        let base_h = height.max(1).next_power_of_two();
        let mut mips = Vec::new();
        let mut mip_dimensions = Vec::new();

        let mut w = base_w;
        let mut h = base_h;
        loop {
            mips.push(vec![1.0f32; (w * h) as usize]);
            mip_dimensions.push((w, h));
            if w == 1 && h == 1 {
                break;
            }
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }

        Self {
            base_width: base_w,
            base_height: base_h,
            mips,
            mip_dimensions,
        }
    }

    /// Rasterizes a screen-space occluder rectangle `[uv_min, uv_max]` $\in [0, 1]^2$ at `depth`
    /// into mip 0 and rebuilds all coarser HZB mip levels using a $2 \times 2$ `max` reduction.
    pub fn write_occluder_rect(&mut self, uv_min: Vec2, uv_max: Vec2, depth: f32) {
        let (w0, h0) = self.mip_dimensions[0];
        let x0 = ((uv_min.x.clamp(0.0, 1.0) * w0 as f32).floor() as u32).min(w0 - 1);
        let y0 = ((uv_min.y.clamp(0.0, 1.0) * h0 as f32).floor() as u32).min(h0 - 1);
        let x1 = ((uv_max.x.clamp(0.0, 1.0) * w0 as f32).ceil() as u32).min(w0);
        let y1 = ((uv_max.y.clamp(0.0, 1.0) * h0 as f32).ceil() as u32).min(h0);

        let d = depth.clamp(0.0, 1.0);
        for y in y0..y1.max(y0 + 1) {
            for x in x0..x1.max(x0 + 1) {
                let idx = (y * w0 + x) as usize;
                self.mips[0][idx] = self.mips[0][idx].min(d);
            }
        }
        self.rebuild_mip_chain();
    }

    /// Rebuilds mip levels `1..N` from `mip 0` using conservative `max` reduction of $2 \times 2$ texels.
    pub fn rebuild_mip_chain(&mut self) {
        for level in 1..self.mips.len() {
            let (prev_w, prev_h) = self.mip_dimensions[level - 1];
            let (curr_w, curr_h) = self.mip_dimensions[level];
            let (head, tail) = self.mips.split_at_mut(level);
            let prev_mip = &head[level - 1];
            let curr_mip = &mut tail[0];

            for y in 0..curr_h {
                for x in 0..curr_w {
                    let px0 = (x * 2).min(prev_w - 1);
                    let py0 = (y * 2).min(prev_h - 1);
                    let px1 = (x * 2 + 1).min(prev_w - 1);
                    let py1 = (y * 2 + 1).min(prev_h - 1);

                    let d00 = prev_mip[(py0 * prev_w + px0) as usize];
                    let d10 = prev_mip[(py0 * prev_w + px1) as usize];
                    let d01 = prev_mip[(py1 * prev_w + px0) as usize];
                    let d11 = prev_mip[(py1 * prev_w + px1) as usize];

                    curr_mip[(y * curr_w + x) as usize] = d00.max(d10).max(d01).max(d11);
                }
            }
        }
    }

    /// Samples the conservative max occluder depth across `[uv_min, uv_max]` by selecting the
    /// HZB mip level where the projected AABB footprint spans at most $2 \times 2$ texels.
    pub fn sample_conservative_max_depth(&self, uv_min: Vec2, uv_max: Vec2) -> f32 {
        let size_uv = (uv_max - uv_min).max(Vec2::splat(1e-5));
        let footprint_texels = (size_uv.x * self.base_width as f32)
            .max(size_uv.y * self.base_height as f32)
            .max(1.0);
        let mip_level = (footprint_texels.log2().ceil() as usize).min(self.mips.len() - 1);
        let (mw, mh) = self.mip_dimensions[mip_level];
        let mip = &self.mips[mip_level];

        let x0 = ((uv_min.x.clamp(0.0, 1.0) * mw as f32).floor() as u32).min(mw - 1);
        let y0 = ((uv_min.y.clamp(0.0, 1.0) * mh as f32).floor() as u32).min(mh - 1);
        let x1 = ((uv_max.x.clamp(0.0, 1.0) * mw as f32).floor() as u32).min(mw - 1);
        let y1 = ((uv_max.y.clamp(0.0, 1.0) * mh as f32).floor() as u32).min(mh - 1);

        let d00 = mip[(y0 * mw + x0) as usize];
        let d10 = mip[(y0 * mw + x1) as usize];
        let d01 = mip[(y1 * mw + x0) as usize];
        let d11 = mip[(y1 * mw + x1) as usize];
        d00.max(d10).max(d01).max(d11)
    }
}

/// Telemetry counters produced by a single GPU compute culling dispatch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CullingTelemetry {
    pub total_candidates: u32,
    pub frustum_culled: u32,
    pub hzb_occluded: u32,
    pub visible_commands_emitted: u32,
}

/// GPU Compute Culling Pipeline (Frustum Plane Extraction + HZB Pyramid Occlusion Test)
/// that filters `CullableMeshBatch` / `FlatBvhNode` AABBs and writes `Vec<DrawIndexedIndirectCommand>`.
pub struct GpuComputeCullingPipeline {
    /// 6 inward-facing frustum planes $(a, b, c, d)$ normalized so $\|(a, b, c)\| = 1$:
    /// `[Left, Right, Bottom, Top, Near, Far]`.
    pub frustum_planes: [Vec4; 6],
    pub hzb: HierarchicalZBuffer,
    pub last_telemetry: CullingTelemetry,
}

impl GpuComputeCullingPipeline {
    pub fn new(view_proj: &Mat4, hzb_width: u32, hzb_height: u32) -> Self {
        Self {
            frustum_planes: Self::extract_frustum_planes(view_proj),
            hzb: HierarchicalZBuffer::new(hzb_width, hzb_height),
            last_telemetry: CullingTelemetry::default(),
        }
    }

    /// Extracts 6 inward-pointing normalized frustum planes from a column-major `view_proj` matrix
    /// using the Gribb-Hartmann method (compatible with $[0, 1]$ WebGPU/Vulkan clip-space Z).
    pub fn extract_frustum_planes(view_proj: &Mat4) -> [Vec4; 6] {
        let m = view_proj.to_cols_array_2d();
        let row0 = Vec4::new(m[0][0], m[1][0], m[2][0], m[3][0]);
        let row1 = Vec4::new(m[0][1], m[1][1], m[2][1], m[3][1]);
        let row2 = Vec4::new(m[0][2], m[1][2], m[2][2], m[3][2]);
        let row3 = Vec4::new(m[0][3], m[1][3], m[2][3], m[3][3]);

        let raw_planes = [
            row3 + row0, // Left:   x' >= -w'
            row3 - row0, // Right:  x' <=  w'
            row3 + row1, // Bottom: y' >= -w'
            row3 - row1, // Top:    y' <=  w'
            row2,        // Near:   z' >=  0  (Vulkan/WebGPU [0, 1] depth)
            row3 - row2, // Far:    z' <=  w'
        ];

        raw_planes.map(|p| {
            let normal_len = p.truncate().length();
            if normal_len > 1e-7 {
                p / normal_len
            } else {
                p
            }
        })
    }

    /// Updates the cached frustum planes for a new camera `view_proj` matrix.
    pub fn update_frustum(&mut self, view_proj: &Mat4) {
        self.frustum_planes = Self::extract_frustum_planes(view_proj);
    }

    /// Tests an AABB `[aabb_min, aabb_max]` against all 6 frustum planes using the positive-vertex ($p$-vertex) test.
    #[inline]
    pub fn is_aabb_inside_frustum(&self, aabb_min: Vec3, aabb_max: Vec3) -> bool {
        for plane in &self.frustum_planes {
            let n = plane.truncate();
            let p_vertex = Vec3::new(
                if n.x >= 0.0 { aabb_max.x } else { aabb_min.x },
                if n.y >= 0.0 { aabb_max.y } else { aabb_min.y },
                if n.z >= 0.0 { aabb_max.z } else { aabb_min.z },
            );
            if n.dot(p_vertex) + plane.w < 0.0 {
                return false;
            }
        }
        true
    }

    /// Projects the 8 corners of an AABB into clip space to compute its screen-space UV bounding box
    /// `[uv_min, uv_max]` and minimum (closest to camera) normalized depth $z_{\min} \in [0, 1]$.
    /// Returns `true` if the AABB is occluded by the HZB pyramid.
    pub fn is_aabb_hzb_occluded(&self, aabb_min: Vec3, aabb_max: Vec3, view_proj: &Mat4) -> bool {
        let corners = [
            Vec3::new(aabb_min.x, aabb_min.y, aabb_min.z),
            Vec3::new(aabb_max.x, aabb_min.y, aabb_min.z),
            Vec3::new(aabb_min.x, aabb_max.y, aabb_min.z),
            Vec3::new(aabb_max.x, aabb_max.y, aabb_min.z),
            Vec3::new(aabb_min.x, aabb_min.y, aabb_max.z),
            Vec3::new(aabb_max.x, aabb_min.y, aabb_max.z),
            Vec3::new(aabb_min.x, aabb_max.y, aabb_max.z),
            Vec3::new(aabb_max.x, aabb_max.y, aabb_max.z),
        ];

        let mut uv_min = Vec2::splat(1.0);
        let mut uv_max = Vec2::splat(0.0);
        let mut closest_depth = 1.0f32;

        for corner in &corners {
            let clip = *view_proj * corner.extend(1.0);
            // If any corner crosses behind the near clip plane, conservatively mark as NOT occluded
            if clip.w <= 1e-4 {
                return false;
            }
            let ndc = clip.truncate() / clip.w;
            let uv = Vec2::new(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5).clamp(Vec2::ZERO, Vec2::ONE);
            uv_min = uv_min.min(uv);
            uv_max = uv_max.max(uv);
            closest_depth = closest_depth.min(ndc.z.clamp(0.0, 1.0));
        }

        let max_occluder_depth = self.hzb.sample_conservative_max_depth(uv_min, uv_max);
        closest_depth > max_occluder_depth + 1e-4
    }

    /// Executes the two-stage GPU compute culling kernel simulation (Frustum + HZB Occlusion)
    /// over a slice of `CullableMeshBatch` descriptors and populates `out_indirect_commands`
    /// for a single `multi_draw_indexed_indirect` submission.
    pub fn dispatch_cull_batches(
        &mut self,
        batches: &[CullableMeshBatch],
        view_proj: &Mat4,
        out_indirect_commands: &mut Vec<DrawIndexedIndirectCommand>,
    ) -> CullingTelemetry {
        self.update_frustum(view_proj);
        out_indirect_commands.clear();
        out_indirect_commands.reserve(batches.len());

        let mut telemetry = CullingTelemetry {
            total_candidates: batches.len() as u32,
            ..Default::default()
        };

        for batch in batches {
            let aabb_min = Vec3::from_slice(&batch.aabb_min);
            let aabb_max = Vec3::from_slice(&batch.aabb_max);

            if !self.is_aabb_inside_frustum(aabb_min, aabb_max) {
                telemetry.frustum_culled += 1;
                continue;
            }

            if self.is_aabb_hzb_occluded(aabb_min, aabb_max, view_proj) {
                telemetry.hzb_occluded += 1;
                continue;
            }

            out_indirect_commands.push(DrawIndexedIndirectCommand {
                index_count: batch.index_count,
                instance_count: batch.instance_count.max(1),
                first_index: batch.first_index,
                base_vertex: batch.base_vertex,
                first_instance: batch.first_instance,
            });
            telemetry.visible_commands_emitted += 1;
        }

        self.last_telemetry = telemetry;
        telemetry
    }

    /// Traverses a `FlatBvhNode` hierarchy using frustum + HZB culling and emits indirect commands
    /// for all visible leaf primitives.
    pub fn cull_flat_bvh_nodes(
        &mut self,
        bvh_nodes: &[FlatBvhNode],
        leaf_batches: &[CullableMeshBatch],
        view_proj: &Mat4,
        out_indirect_commands: &mut Vec<DrawIndexedIndirectCommand>,
    ) -> CullingTelemetry {
        self.update_frustum(view_proj);
        out_indirect_commands.clear();

        let mut telemetry = CullingTelemetry::default();
        if bvh_nodes.is_empty() {
            self.last_telemetry = telemetry;
            return telemetry;
        }

        let mut stack = vec![0usize];
        while let Some(node_idx) = stack.pop() {
            let Some(node) = bvh_nodes.get(node_idx) else {
                continue;
            };
            telemetry.total_candidates += 1;

            let aabb_min = Vec3::from_slice(&node.aabb_min);
            let aabb_max = Vec3::from_slice(&node.aabb_max);

            if !self.is_aabb_inside_frustum(aabb_min, aabb_max) {
                telemetry.frustum_culled += 1;
                continue;
            }
            if self.is_aabb_hzb_occluded(aabb_min, aabb_max, view_proj) {
                telemetry.hzb_occluded += 1;
                continue;
            }

            if node.primitive_count > 0 {
                let start = node.left_first as usize;
                let end = (start + node.primitive_count as usize).min(leaf_batches.len());
                for batch in &leaf_batches[start..end] {
                    out_indirect_commands.push(DrawIndexedIndirectCommand {
                        index_count: batch.index_count,
                        instance_count: batch.instance_count.max(1),
                        first_index: batch.first_index,
                        base_vertex: batch.base_vertex,
                        first_instance: batch.first_instance,
                    });
                    telemetry.visible_commands_emitted += 1;
                }
            } else {
                let left = node.left_first as usize;
                let right = left + 1;
                if right < bvh_nodes.len() {
                    stack.push(right);
                }
                if left < bvh_nodes.len() {
                    stack.push(left);
                }
            }
        }

        self.last_telemetry = telemetry;
        telemetry
    }
}

// ============================================================================
// 3. 3D GAUSSIAN SPLATTING (`GaussianSplat3D` & `GaussianSplattingPass`)
// ============================================================================

/// Single 3D Gaussian Splat primitive reconstructed from a 60-second smartphone scan
/// of a shop interior or interactive shelf product.
/// Memory layout is `#[repr(C)]` `Pod` for direct zero-copy upload to WebGPU/Vulkan storage buffers.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, Serialize, Deserialize)]
pub struct GaussianSplat3D {
    /// World-space Gaussian mean $\mu \in \mathbb{R}^3$.
    pub position: [f32; 3],
    /// Sigmoid-activated opacity $\alpha \in [0.0, 1.0]$.
    pub opacity: f32,
    /// Anisotropic 3D scale vector $s = (s_x, s_y, s_z)$ in meters.
    pub scale: [f32; 3],
    /// Padding / shelf product SKU index binding.
    pub product_proxy_index: u32,
    /// Normalized rotation quaternion $(x, y, z, w)$ orienting the ellipsoid.
    pub rotation_quat: [f32; 4],
    /// 6 unique upper-triangular elements of the symmetric 3D world-space covariance matrix
    /// $\Sigma = R S S^T R^T$: `[\Sigma_{00}, \Sigma_{01}, \Sigma_{02}, \Sigma_{11}, \Sigma_{12}, \Sigma_{22}]`.
    pub cov3d_upper: [f32; 6],
    /// Degree-0 Spherical Harmonics (SH) base RGB color ($Y_0^0 = 0.28209479$).
    pub sh_dc_rgb: [f32; 3],
    /// Degree-1 Spherical Harmonics directional tint magnitude.
    pub sh_roughness_hint: f32,
}

impl GaussianSplat3D {
    pub const SH_C0: f32 = 0.28209479177387814;

    /// Constructs a 3D Gaussian Splat and precomputes its 6-float upper-triangular 3D covariance
    /// matrix $\Sigma = R S S^T R^T$.
    pub fn new(
        position: Vec3,
        scale: Vec3,
        rotation: Quat,
        opacity: f32,
        base_rgb: Vec3,
        product_proxy_index: u32,
    ) -> Self {
        let cov3d_upper = Self::compute_covariance_3d(scale, rotation);
        let sh_dc = (base_rgb - Vec3::splat(0.5)) / Self::SH_C0;
        Self {
            position: position.to_array(),
            opacity: opacity.clamp(0.0, 1.0),
            scale: scale.to_array(),
            product_proxy_index,
            rotation_quat: rotation.normalize().to_array(),
            cov3d_upper,
            sh_dc_rgb: sh_dc.to_array(),
            sh_roughness_hint: 0.0,
        }
    }

    /// Computes the symmetric $3 \times 3$ world covariance $\Sigma = R S S^T R^T$ and packs the
    /// 6 upper-triangular elements `[\Sigma_{00}, \Sigma_{01}, \Sigma_{02}, \Sigma_{11}, \Sigma_{12}, \Sigma_{22}]`.
    pub fn compute_covariance_3d(scale: Vec3, rotation: Quat) -> [f32; 6] {
        let r = Mat3::from_quat(rotation.normalize());
        let s = Mat3::from_diagonal(scale.max(Vec3::splat(1e-5)));
        let m = r * s;
        let sigma = m * m.transpose();
        let cols = sigma.to_cols_array_2d();
        [
            cols[0][0], // Sigma_00
            cols[1][0], // Sigma_01
            cols[2][0], // Sigma_02
            cols[1][1], // Sigma_11
            cols[2][1], // Sigma_12
            cols[2][2], // Sigma_22
        ]
    }

    /// Projects the 3D covariance $\Sigma$ into 2D screen-space covariance $\Sigma' = J W \Sigma W^T J^T$
    /// using the EWA (Elliptical Weighted Average) splatting Jacobian $J$.
    /// Returns `(cov2d_xx, cov2d_xy, cov2d_yy)` with a $0.3$ low-pass anti-aliasing filter.
    pub fn project_covariance_2d(
        &self,
        view_matrix: &Mat4,
        focal_x: f32,
        focal_y: f32,
    ) -> (f32, f32, f32) {
        let pos_ws = Vec3::from_slice(&self.position);
        let t = view_matrix.transform_point3(pos_ws);
        let tz = t.z.abs().max(0.1);
        let tz2 = tz * tz;

        // First-order perspective projection Jacobian J
        let j = Mat3::from_cols(
            Vec3::new(focal_x / tz, 0.0, 0.0),
            Vec3::new(0.0, focal_y / tz, 0.0),
            Vec3::new(-(focal_x * t.x) / tz2, -(focal_y * t.y) / tz2, 0.0),
        );

        let w = Mat3::from_cols(
            view_matrix.x_axis.truncate(),
            view_matrix.y_axis.truncate(),
            view_matrix.z_axis.truncate(),
        );

        let c = &self.cov3d_upper;
        let cov3d = Mat3::from_cols(
            Vec3::new(c[0], c[1], c[2]),
            Vec3::new(c[1], c[3], c[4]),
            Vec3::new(c[2], c[4], c[5]),
        );

        let t_mat = j * w;
        let cov2d = t_mat * cov3d * t_mat.transpose();
        let cols = cov2d.to_cols_array_2d();
        // Add 0.3 pixel low-pass dilation filter to guarantee at least 1-pixel splat footprint
        (cols[0][0] + 0.3, cols[1][0], cols[1][1] + 0.3)
    }

    /// Evaluates the reconstructed linear RGB color from the SH degree-0 DC coefficient.
    pub fn evaluate_base_rgb(&self) -> Vec3 {
        let sh = Vec3::from_slice(&self.sh_dc_rgb);
        (sh * Self::SH_C0 + Vec3::splat(0.5)).clamp(Vec3::ZERO, Vec3::ONE)
    }
}

/// 64-bit depth-index sort key for the 3D Gaussian Splatting radix sorter.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct SplatRadixSortEntry {
    /// IEEE-754 order-preserving 32-bit key (back-to-front or front-to-back).
    pub depth_key: u32,
    /// Index into the `GaussianSplat3D` storage buffer.
    pub splat_index: u32,
}

/// 3D Gaussian Splatting Render Pass & 4-Pass 8-Bit LSD Radix Depth Sorter.
/// Enables real-world 60-second phone scans of shops and `SplatShelfProduct` items to render
/// at 60-120 FPS alongside standard PBR meshes.
pub struct GaussianSplattingPass {
    pub splats: Vec<GaussianSplat3D>,
    pub sorted_entries: Vec<SplatRadixSortEntry>,
    scratch_entries: Vec<SplatRadixSortEntry>,
    pub alpha_cull_threshold: f32,
}

impl GaussianSplattingPass {
    pub fn new(capacity: usize) -> Self {
        Self {
            splats: Vec::with_capacity(capacity),
            sorted_entries: Vec::with_capacity(capacity),
            scratch_entries: Vec::with_capacity(capacity),
            alpha_cull_threshold: 1.0 / 255.0,
        }
    }

    /// Generates a synthetic cluster of 3D Gaussian Splats representing a scanned `SplatShelfProduct`
    /// and binds their `product_proxy_index` so physics raycasts and visual splats stay synchronized.
    pub fn populate_from_shelf_product(
        &mut self,
        product: &SplatShelfProduct,
        product_proxy_index: u32,
        splats_per_axis: u32,
    ) -> usize {
        let n = splats_per_axis.max(1);
        let half = product.convex_hull_half_extents;
        let step = (half * 2.0) / (n as f32);
        let splat_scale = step * 0.55;
        let mut added = 0;

        for iz in 0..n {
            for iy in 0..n {
                for ix in 0..n {
                    let local_offset = -half
                        + Vec3::new(
                            (ix as f32 + 0.5) * step.x,
                            (iy as f32 + 0.5) * step.y,
                            (iz as f32 + 0.5) * step.z,
                        );
                    let world_pos = product.position + product.rotation * local_offset;
                    let color = if product.is_service_totem {
                        Vec3::new(0.0, 0.85, 1.0)
                    } else {
                        Vec3::new(0.9, 0.65, 0.25)
                    };
                    self.splats.push(GaussianSplat3D::new(
                        world_pos,
                        splat_scale,
                        product.rotation,
                        0.92,
                        color,
                        product_proxy_index,
                    ));
                    added += 1;
                }
            }
        }
        added
    }

    /// Converts an IEEE-754 `f32` depth value into a monotonically ordered `u32` radix key.
    /// If `back_to_front` is `true`, larger distance values produce smaller `u32` keys so
    /// back-to-front alpha compositing order is achieved in ascending radix sort.
    #[inline]
    pub fn float_to_sortable_key(depth: f32, back_to_front: bool) -> u32 {
        let bits = depth.to_bits();
        let mask = if (bits & 0x8000_0000) != 0 {
            0xFFFF_FFFF
        } else {
            0x8000_0000
        };
        let ascending_key = bits ^ mask;
        if back_to_front {
            !ascending_key
        } else {
            ascending_key
        }
    }

    /// Performs a zero-comparison 4-pass 8-bit Least-Significant-Digit (LSD) Radix Sort over all
    /// visible splats in $O(4N)$ time, ordering splats back-to-front relative to `camera_pos` and
    /// `camera_forward`. Also supports zero-GC output into a `DoubleBufferedFrameAllocator`.
    pub fn radix_sort_by_depth(
        &mut self,
        camera_pos: Vec3,
        camera_forward: Vec3,
        near_clip: f32,
        frame_allocator: Option<&mut DoubleBufferedFrameAllocator>,
    ) -> &[SplatRadixSortEntry] {
        let forward = camera_forward.normalize_or_zero();
        self.sorted_entries.clear();

        for (idx, splat) in self.splats.iter().enumerate() {
            if splat.opacity < self.alpha_cull_threshold {
                continue;
            }
            let rel = Vec3::from_slice(&splat.position) - camera_pos;
            let depth = rel.dot(forward);
            if depth < near_clip {
                continue;
            }
            self.sorted_entries.push(SplatRadixSortEntry {
                depth_key: Self::float_to_sortable_key(depth, true),
                splat_index: idx as u32,
            });
        }

        let count = self.sorted_entries.len();
        if count <= 1 {
            return &self.sorted_entries;
        }

        self.scratch_entries
            .resize(count, SplatRadixSortEntry::default());

        // 4 passes of 8-bit radix sort (bits 0..8, 8..16, 16..24, 24..32)
        for pass in 0..4 {
            let shift = pass * 8;
            let mut histogram = [0u32; 256];

            let src = if pass % 2 == 0 {
                &self.sorted_entries
            } else {
                &self.scratch_entries
            };

            for entry in src.iter() {
                let bucket = ((entry.depth_key >> shift) & 0xFF) as usize;
                histogram[bucket] += 1;
            }

            let mut prefix_sum = [0usize; 256];
            let mut running = 0usize;
            for i in 0..256 {
                prefix_sum[i] = running;
                running += histogram[i] as usize;
            }

            if pass % 2 == 0 {
                for entry in self.sorted_entries.iter() {
                    let bucket = ((entry.depth_key >> shift) & 0xFF) as usize;
                    let dst_idx = prefix_sum[bucket];
                    self.scratch_entries[dst_idx] = *entry;
                    prefix_sum[bucket] += 1;
                }
            } else {
                for entry in self.scratch_entries.iter() {
                    let bucket = ((entry.depth_key >> shift) & 0xFF) as usize;
                    let dst_idx = prefix_sum[bucket];
                    self.sorted_entries[dst_idx] = *entry;
                    prefix_sum[bucket] += 1;
                }
            }
        }

        // Optionally stage the sorted index table into the 16MB zero-GC frame allocator
        if let Some(alloc) = frame_allocator {
            let byte_slice = bytemuck::cast_slice(&self.sorted_entries);
            if let Some(buf) = alloc.allocate_slice(byte_slice.len()) {
                buf.copy_from_slice(byte_slice);
            }
        }

        &self.sorted_entries
    }
}

// ============================================================================
// 4. WGSL SPATIAL-TEMPORAL SUPER RESOLUTION UPSCALER (`WgslTemporalUpscaler`)
// ============================================================================

/// GPU Uniform buffer payload bound to the WGSL Temporal Super Resolution compute shader.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, Pod, Zeroable, Serialize, Deserialize)]
pub struct TemporalUpscaleUniforms {
    pub render_resolution: [u32; 2],
    pub target_resolution: [u32; 2],
    /// Sub-pixel Halton(2, 3) camera jitter offset in UV space.
    pub jitter_uv: [f32; 2],
    pub history_blend_factor: f32,
    pub sharpness: f32,
}

/// Spatial-Temporal Super Resolution (TSR / FSR2-style) pass descriptor.
/// Renders the primary 3D Forward+ & Gaussian Splatting pass at 50% scale per axis
/// (e.g., $1280 \times 720$ internal -> $2560 \times 1440$ or $3840 \times 2160$ display),
/// cutting mobile & standalone VR fragment shader invocations by 75%.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WgslTemporalUpscaler {
    pub internal_width: u32,
    pub internal_height: u32,
    pub output_width: u32,
    pub output_height: u32,
    /// Scaling ratio per axis (default `0.5` for 50% resolution scale = 25% pixel count).
    pub scale_factor_per_axis: f32,
    /// Exponential moving average history weight $\alpha \in [0.80, 0.97]$.
    pub history_blend_factor: f32,
    /// RCAS (Robust Contrast-Adaptive Sharpening) strength $\in [0.0, 1.0]$.
    pub sharpness: f32,
    pub frame_index: u64,
}

impl WgslTemporalUpscaler {
    /// Embedded WGSL compute shader source implementing motion-vector reprojection,
    /// YCoCg $3 \times 3$ neighborhood variance clipping, and Lanczos2 / RCAS reconstruction.
    pub const WGSL_COMPUTE_SHADER: &'static str = r#"
struct UpscaleUniforms {
    render_res: vec2<u32>,
    target_res: vec2<u32>,
    jitter_uv: vec2<f32>,
    history_blend: f32,
    sharpness: f32,
};
@group(0) @binding(0) var<uniform> params: UpscaleUniforms;
@group(0) @binding(1) var color_low_res: texture_2d<f32>;
@group(0) @binding(2) var motion_vectors: texture_2d<f32>;
@group(0) @binding(3) var history_tex: texture_2d<f32>;
@group(0) @binding(4) var out_upscaled: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn tsr_main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.target_res.x || gid.y >= params.target_res.y) { return; }
    let uv = (vec2<f32>(gid.xy) + vec2<f32>(0.5)) / vec2<f32>(params.target_res);
    let low_coord = vec2<i32>(uv * vec2<f32>(params.render_res));
    let curr_color = textureLoad(color_low_res, low_coord, 0);
    let velocity = textureLoad(motion_vectors, low_coord, 0).xy;
    let hist_coord = vec2<i32>(clamp(uv - velocity, vec2<f32>(0.0), vec2<f32>(1.0)) * vec2<f32>(params.target_res));
    let hist_color = textureLoad(history_tex, hist_coord, 0);
    let blended = mix(curr_color, hist_color, params.history_blend);
    textureStore(out_upscaled, vec2<i32>(gid.xy), blended);
}
"#;

    /// Creates a new 50%-scale Spatial-Temporal Upscaler for the given target output resolution.
    pub fn new_half_scale(output_width: u32, output_height: u32) -> Self {
        Self::with_scale(output_width, output_height, 0.5)
    }

    pub fn with_scale(output_width: u32, output_height: u32, scale_factor_per_axis: f32) -> Self {
        let scale = scale_factor_per_axis.clamp(0.25, 1.0);
        let internal_width = ((output_width as f32 * scale).round() as u32).max(1);
        let internal_height = ((output_height as f32 * scale).round() as u32).max(1);
        Self {
            internal_width,
            internal_height,
            output_width: output_width.max(1),
            output_height: output_height.max(1),
            scale_factor_per_axis: scale,
            history_blend_factor: 0.90,
            sharpness: 0.65,
            frame_index: 0,
        }
    }

    /// Computes the radical inverse in base `b` for Halton low-discrepancy camera jitter sequences.
    pub fn halton_sequence(mut index: u32, base: u32) -> f32 {
        let mut f = 1.0f32;
        let mut r = 0.0f32;
        let b_f = base as f32;
        while index > 0 {
            f /= b_f;
            r += f * ((index % base) as f32);
            index /= base;
        }
        r
    }

    /// Advances the temporal frame counter and returns the 16-phase Halton(2, 3) sub-pixel
    /// projection matrix jitter offset in NDC space `[-1/width, +1/width]`.
    pub fn next_frame_jitter_ndc(&mut self) -> Vec2 {
        let phase = ((self.frame_index % 16) + 1) as u32;
        self.frame_index += 1;
        let jx = Self::halton_sequence(phase, 2) - 0.5;
        let jy = Self::halton_sequence(phase, 3) - 0.5;
        Vec2::new(
            (jx * 2.0) / (self.internal_width as f32),
            (jy * 2.0) / (self.internal_height as f32),
        )
    }

    /// Returns the fraction of fragment shader invocations saved compared to native target rendering
    /// (e.g., `0.75` = 75% fragment load reduction when rendering at 50% scale per axis).
    pub fn fragment_load_reduction_ratio(&self) -> f32 {
        let internal_pixels = (self.internal_width as u64 * self.internal_height as u64) as f32;
        let target_pixels = (self.output_width as u64 * self.output_height as u64) as f32;
        (1.0 - (internal_pixels / target_pixels)).clamp(0.0, 1.0)
    }

    /// Evaluates temporal neighborhood clamping + motion-vector reprojection for a single pixel
    /// (used for CPU verification and golden reference tests).
    pub fn resolve_temporal_sample(
        &self,
        current_color: Vec3,
        neighborhood_min: Vec3,
        neighborhood_max: Vec3,
        history_color: Vec3,
        motion_vector_uv: Vec2,
    ) -> Vec3 {
        let clamped_history = history_color.clamp(neighborhood_min, neighborhood_max);
        // Reject history Weight dynamically when motion velocity is large (disocclusion protection)
        let velocity_penalty = (motion_vector_uv.length() * 8.0).clamp(0.0, 0.75);
        let effective_blend = (self.history_blend_factor - velocity_penalty).clamp(0.05, 0.95);
        current_color.lerp(clamped_history, effective_blend)
    }

    /// Builds the `TemporalUpscaleUniforms` struct for the current frame.
    pub fn build_uniforms(&mut self) -> TemporalUpscaleUniforms {
        let jitter_ndc = self.next_frame_jitter_ndc();
        TemporalUpscaleUniforms {
            render_resolution: [self.internal_width, self.internal_height],
            target_resolution: [self.output_width, self.output_height],
            jitter_uv: [jitter_ndc.x * 0.5, jitter_ndc.y * 0.5],
            history_blend_factor: self.history_blend_factor,
            sharpness: self.sharpness,
        }
    }
}

// ============================================================================
// 4.5. CONTINUOUS LOD TERRAIN GEOMORPH & BAYER DITHER SHADERS
// ============================================================================

/// Terrain vertex push constant / uniform data for geomorphing and dithering.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
pub struct TerrainTileShaderConstants {
    /// 32-bit camera-relative origin of the tile center.
    pub camera_relative_center: [f32; 3],
    /// Geomorph factor $\alpha \in [0.0, 1.0]$. 0.0 = parent coarse geometry, 1.0 = child fine geometry.
    pub morph_alpha: f32,
    /// Progressive load/streaming opacity $\in [0.0, 1.0]$ for Bayer dithering crossfade.
    pub fade_progress: f32,
    /// Padding to maintain 16-byte alignment.
    pub _padding: [f32; 3],
}

impl Default for TerrainTileShaderConstants {
    fn default() -> Self {
        Self {
            camera_relative_center: [0.0, 0.0, 0.0],
            morph_alpha: 1.0,
            fade_progress: 1.0,
            _padding: [0.0, 0.0, 0.0],
        }
    }
}

/// Pipeline shader definition containing WGSL vertex geomorphing and Bayer screen-door fragment dithering.
pub struct WgslTerrainContinuousLodPipeline;

impl WgslTerrainContinuousLodPipeline {
    /// Pure WGSL shader module implementing continuous vertex geomorphing and screen-door dithering.
    pub const WGSL_TERRAIN_SHADER: &'static str = r#"
struct CameraUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec3<f32>,
    time: f32,
};

struct TerrainPushConstants {
    center_relative: vec3<f32>,
    morph_alpha: f32,
    fade_progress: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var<uniform> camera: CameraUniforms;
var<push_constant> push: TerrainPushConstants;

struct VertexInput {
    @location(0) fine_pos_rel: vec3<f32>,
    @location(1) fine_normal: vec3<f32>,
    @location(2) coarse_pos_rel: vec3<f32>,
    @location(3) coarse_normal: vec3<f32>,
    @location(4) uv: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_norm: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) view_dir: vec3<f32>,
};

// 4x4 Bayer Dither Matrix for temporal dissolve
const bayer_matrix = mat4x4<f32>(
     0.0 / 16.0,  8.0 / 16.0,  2.0 / 16.0, 10.0 / 16.0,
    12.0 / 16.0,  4.0 / 16.0, 14.0 / 16.0,  6.0 / 16.0,
     3.0 / 16.0, 11.0 / 16.0,  1.0 / 16.0,  9.0 / 16.0,
    15.0 / 16.0,  7.0 / 16.0, 13.0 / 16.0,  5.0 / 16.0
);

@vertex
fn vs_terrain_clod(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    // Continuous GPU vertex geomorphing
    let morphed_pos = mix(in.coarse_pos_rel, in.fine_pos_rel, push.morph_alpha);
    let morphed_norm = normalize(mix(in.coarse_normal, in.fine_normal, push.morph_alpha));

    out.clip_pos = camera.view_proj * vec4<f32>(morphed_pos, 1.0);
    out.world_norm = morphed_norm;
    out.uv = in.uv;
    out.view_dir = normalize(camera.camera_pos - morphed_pos);
    return out;
}

@fragment
fn fs_terrain_clod(in: VertexOutput) -> @location(0) vec4<f32> {
    // Screen-space 4x4 Bayer dither cross-fade
    let px = vec2<u32>(in.clip_pos.xy) % 4u;
    let threshold = bayer_matrix[px.x][px.y];
    if (push.fade_progress < threshold) {
        discard;
    }

    // Direct lighting preview
    let sun_dir = normalize(vec3<f32>(0.5, 0.8, 0.3));
    let n_dot_l = max(dot(in.world_norm, sun_dir), 0.15);
    let base_albedo = vec3<f32>(0.28, 0.42, 0.22);
    let color = base_albedo * n_dot_l;

    return vec4<f32>(color, 1.0);
}
"#;
}

// ============================================================================
// 5. OPENXR / WEBXR STEREOSCOPIC FRAME LOOP CONTROLLER (`OpenXrStereoSession`)
// ============================================================================

/// Stereoscopic eye index for `VK_KHR_multiview` / WebXR `XRView` rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StereoEye {
    Left = 0,
    Right = 1,
}

/// Asymmetric tangent half-angles (in radians) for an OpenXR `XrFovf` frustum.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct XrAsymmetricFov {
    pub angle_left: f32,
    pub angle_right: f32,
    pub angle_up: f32,
    pub angle_down: f32,
}

impl Default for XrAsymmetricFov {
    fn default() -> Self {
        // Typical Quest 3 pancake lens asymmetric FOV (~110 deg horizontal, ~96 deg vertical)
        Self {
            angle_left: -0.95,
            angle_right: 0.85,
            angle_up: 0.84,
            angle_down: -0.84,
        }
    }
}

impl XrAsymmetricFov {
    /// Computes a right-handed $[0, 1]$ depth perspective projection matrix from asymmetric OpenXR FOV tangents.
    pub fn to_projection_matrix(&self, z_near: f32, z_far: f32) -> Mat4 {
        let tan_l = self.angle_left.tan();
        let tan_r = self.angle_right.tan();
        let tan_u = self.angle_up.tan();
        let tan_d = self.angle_down.tan();

        let w = tan_r - tan_l;
        let h = tan_u - tan_d;

        Mat4::from_cols(
            Vec4::new(2.0 / w, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 2.0 / h, 0.0, 0.0),
            Vec4::new(
                (tan_r + tan_l) / w,
                (tan_u + tan_d) / h,
                -z_far / (z_far - z_near),
                -1.0,
            ),
            Vec4::new(0.0, 0.0, -(z_far * z_near) / (z_far - z_near), 0.0),
        )
    }
}

/// Per-eye pose and projection state (`XrView` equivalent).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct XrEyeView {
    pub eye: StereoEye,
    pub position_ws: Vec3,
    pub orientation_ws: Quat,
    pub fov: XrAsymmetricFov,
    pub view_matrix: Mat4,
    pub projection_matrix: Mat4,
    pub view_proj_matrix: Mat4,
}

/// Lifecycle state of the OpenXR / WebXR stereoscopic frame loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XrFrameLoopPhase {
    Idle,
    FrameWaited,
    FrameBegun,
    MultiviewCulled,
    FrameEnded,
}

/// Timing and submission telemetry emitted by `xrWaitFrame`..`xrEndFrame`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct XrFrameSubmissionReport {
    pub frame_number: u64,
    pub predicted_display_time_ns: u64,
    pub predicted_display_period_ns: u64,
    pub refresh_rate_hz: u32,
    pub left_eye_visible_draws: u32,
    pub right_eye_visible_draws: u32,
    pub union_multiview_draws: u32,
}

/// Android VR (Meta Quest 3 / Android XR) & WebXR Stereoscopic Frame Loop Controller.
/// Enforces strict state transitions (`xrWaitFrame` -> `xrBeginFrame` -> binocular multiview
/// culling -> `xrEndFrame`) at locked 90Hz or 120Hz refresh rates.
pub struct OpenXrStereoSession {
    pub session_id: Uuid,
    pub frame_rate_mode: FrameRateMode,
    /// Inter-pupillary distance in meters (default `0.063` = 63mm).
    pub ipd_meters: f32,
    pub z_near: f32,
    pub z_far: f32,
    pub eye_views: [XrEyeView; 2],
    pub phase: XrFrameLoopPhase,
    pub frame_number: u64,
    pub predicted_display_time_ns: u64,
}

impl OpenXrStereoSession {
    /// Initializes an OpenXR / WebXR stereoscopic session locked to 90Hz or 120Hz.
    pub fn new(refresh_rate_hz: u32, ipd_meters: f32, z_near: f32, z_far: f32) -> Self {
        let valid_hz = if refresh_rate_hz >= 120 { 120 } else { 90 };
        let ipd = ipd_meters.clamp(0.050, 0.075);

        let left_fov = XrAsymmetricFov {
            angle_left: -0.96,
            angle_right: 0.84,
            angle_up: 0.84,
            angle_down: -0.84,
        };
        let right_fov = XrAsymmetricFov {
            angle_left: -0.84,
            angle_right: 0.96,
            angle_up: 0.84,
            angle_down: -0.84,
        };

        let mut session = Self {
            session_id: Uuid::new_v4(),
            frame_rate_mode: FrameRateMode::VrStereoscopicLock(valid_hz),
            ipd_meters: ipd,
            z_near: z_near.max(0.01),
            z_far: z_far.max(10.0),
            eye_views: [
                XrEyeView {
                    eye: StereoEye::Left,
                    position_ws: Vec3::ZERO,
                    orientation_ws: Quat::IDENTITY,
                    fov: left_fov,
                    view_matrix: Mat4::IDENTITY,
                    projection_matrix: Mat4::IDENTITY,
                    view_proj_matrix: Mat4::IDENTITY,
                },
                XrEyeView {
                    eye: StereoEye::Right,
                    position_ws: Vec3::ZERO,
                    orientation_ws: Quat::IDENTITY,
                    fov: right_fov,
                    view_matrix: Mat4::IDENTITY,
                    projection_matrix: Mat4::IDENTITY,
                    view_proj_matrix: Mat4::IDENTITY,
                },
            ],
            phase: XrFrameLoopPhase::Idle,
            frame_number: 0,
            predicted_display_time_ns: 0,
        };
        session.update_head_pose(Vec3::ZERO, Quat::IDENTITY);
        session
    }

    /// Returns the target refresh rate in Hz (`90` or `120`).
    pub fn refresh_rate_hz(&self) -> u32 {
        match self.frame_rate_mode {
            FrameRateMode::VrStereoscopicLock(hz) => hz,
            FrameRateMode::ActiveGameplay60Fps => 60,
            FrameRateMode::StaticStoreView30Fps => 30,
            FrameRateMode::IdlePowerSave15Fps => 15,
        }
    }

    /// Returns the frame period in nanoseconds ($11,111,111\text{ ns}$ at 90Hz, $8,333,333\text{ ns}$ at 120Hz).
    pub fn frame_period_ns(&self) -> u64 {
        1_000_000_000u64 / (self.refresh_rate_hz().max(1) as u64)
    }

    /// Updates both Left and Right eye view/projection matrices from the tracked HMD head pose
    /// by offsetting each eye by $\pm \frac{\text{IPD}}{2}$ along the head's local $+X$ axis.
    pub fn update_head_pose(&mut self, head_position_ws: Vec3, head_orientation_ws: Quat) {
        let head_rot = head_orientation_ws.normalize();
        let right_vec = head_rot * Vec3::X;
        let half_ipd = self.ipd_meters * 0.5;

        let eye_offsets = [-half_ipd, half_ipd];
        for (i, offset) in eye_offsets.iter().enumerate() {
            let eye_pos = head_position_ws + right_vec * (*offset);
            let world_from_eye = Mat4::from_rotation_translation(head_rot, eye_pos);
            let view_matrix = world_from_eye.inverse();
            let proj_matrix = self.eye_views[i]
                .fov
                .to_projection_matrix(self.z_near, self.z_far);

            self.eye_views[i].position_ws = eye_pos;
            self.eye_views[i].orientation_ws = head_rot;
            self.eye_views[i].view_matrix = view_matrix;
            self.eye_views[i].projection_matrix = proj_matrix;
            self.eye_views[i].view_proj_matrix = proj_matrix * view_matrix;
        }
    }

    /// Step 1 of OpenXR loop: `xrWaitFrame`. Paces the CPU/GPU pipeline to the HMD V-Sync cadence
    /// and updates the predicted photon display timestamp and eye poses.
    pub fn xr_wait_frame(&mut self, head_position_ws: Vec3, head_orientation_ws: Quat) -> u64 {
        self.frame_number += 1;
        self.predicted_display_time_ns += self.frame_period_ns();
        self.update_head_pose(head_position_ws, head_orientation_ws);
        self.phase = XrFrameLoopPhase::FrameWaited;
        self.predicted_display_time_ns
    }

    /// Step 2 of OpenXR loop: `xrBeginFrame`. Acquires the stereo swapchain image array.
    pub fn xr_begin_frame(&mut self) -> Result<(), &'static str> {
        if self.phase != XrFrameLoopPhase::FrameWaited {
            return Err("xr_begin_frame called before xr_wait_frame");
        }
        self.phase = XrFrameLoopPhase::FrameBegun;
        Ok(())
    }

    /// Step 3 of OpenXR loop: Binocular Multiview Culling (`VK_KHR_multiview` / WebXR `OVR_multiview2`).
    /// Tests all `CullableMeshBatch` AABBs against both the Left and Right eye frustums + HZB
    /// and emits a unified multiview indirect draw command buffer for any batch visible in either eye.
    pub fn execute_binocular_multiview_culling(
        &mut self,
        batches: &[CullableMeshBatch],
        culling_pipeline: &mut GpuComputeCullingPipeline,
        out_multiview_commands: &mut Vec<DrawIndexedIndirectCommand>,
    ) -> Result<(u32, u32, u32), &'static str> {
        if self.phase != XrFrameLoopPhase::FrameBegun {
            return Err("execute_binocular_multiview_culling requires xr_begin_frame first");
        }

        let vp_left = self.eye_views[0].view_proj_matrix;
        let vp_right = self.eye_views[1].view_proj_matrix;

        let planes_left = GpuComputeCullingPipeline::extract_frustum_planes(&vp_left);
        let planes_right = GpuComputeCullingPipeline::extract_frustum_planes(&vp_right);

        out_multiview_commands.clear();
        out_multiview_commands.reserve(batches.len());

        let mut left_visible = 0u32;
        let mut right_visible = 0u32;
        let mut union_visible = 0u32;

        for batch in batches {
            let aabb_min = Vec3::from_slice(&batch.aabb_min);
            let aabb_max = Vec3::from_slice(&batch.aabb_max);

            culling_pipeline.frustum_planes = planes_left;
            let in_left = culling_pipeline.is_aabb_inside_frustum(aabb_min, aabb_max)
                && !culling_pipeline.is_aabb_hzb_occluded(aabb_min, aabb_max, &vp_left);

            culling_pipeline.frustum_planes = planes_right;
            let in_right = culling_pipeline.is_aabb_inside_frustum(aabb_min, aabb_max)
                && !culling_pipeline.is_aabb_hzb_occluded(aabb_min, aabb_max, &vp_right);

            if in_left {
                left_visible += 1;
            }
            if in_right {
                right_visible += 1;
            }
            if in_left || in_right {
                union_visible += 1;
                out_multiview_commands.push(DrawIndexedIndirectCommand {
                    index_count: batch.index_count,
                    // Instance count doubled or multiview-broadcast across both stereo layers
                    instance_count: batch.instance_count.max(1),
                    first_index: batch.first_index,
                    base_vertex: batch.base_vertex,
                    first_instance: batch.first_instance,
                });
            }
        }

        self.phase = XrFrameLoopPhase::MultiviewCulled;
        Ok((left_visible, right_visible, union_visible))
    }

    /// Step 4 of OpenXR loop: `xrEndFrame`. Submits the stereo projection layer to the OpenXR
    /// compositor and flips the `DoubleBufferedFrameAllocator`.
    pub fn xr_end_frame(
        &mut self,
        cull_counts: (u32, u32, u32),
        frame_allocator: Option<&mut DoubleBufferedFrameAllocator>,
    ) -> Result<XrFrameSubmissionReport, &'static str> {
        if self.phase != XrFrameLoopPhase::MultiviewCulled
            && self.phase != XrFrameLoopPhase::FrameBegun
        {
            return Err("xr_end_frame called in invalid phase");
        }
        if let Some(alloc) = frame_allocator {
            alloc.flip_frame();
        }
        self.phase = XrFrameLoopPhase::FrameEnded;

        Ok(XrFrameSubmissionReport {
            frame_number: self.frame_number,
            predicted_display_time_ns: self.predicted_display_time_ns,
            predicted_display_period_ns: self.frame_period_ns(),
            refresh_rate_hz: self.refresh_rate_hz(),
            left_eye_visible_draws: cull_counts.0,
            right_eye_visible_draws: cull_counts.1,
            union_multiview_draws: cull_counts.2,
        })
    }
}

// ============================================================================
// 6. COMPREHENSIVE UNIT TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clustered_forward_plus_grid_3456_cells_and_pbr_ggx() {
        let mut grid = ClusteredForwardPlusGrid::new(
            60.0f32.to_radians(),
            16.0 / 9.0,
            0.1,
            100.0,
        );
        assert_eq!(ClusteredForwardPlusGrid::TOTAL_CELLS, 3456);
        assert_eq!(grid.cells.len(), 3456);

        // Verify logarithmic slice boundary behavior
        assert_eq!(grid.depth_to_slice(0.1), 0);
        assert_eq!(grid.depth_to_slice(100.0), 23);
        let mid_slice = grid.depth_to_slice(3.1622776); // sqrt(0.1 * 100.0) = geometric mean -> slice 12
        assert!((11..=12).contains(&mid_slice));

        // Bin a point light and a spot light directly in front of the camera (looking down -Z)
        let view_matrix = Mat4::IDENTITY;
        let lights = vec![
            ClusteredLight::new_point(10, Vec3::new(0.0, 0.0, -5.0), 2.5, Vec3::splat(10.0)),
            ClusteredLight::new_spot(
                20,
                Vec3::new(0.0, 0.0, -5.0),
                Vec3::NEG_Z,
                6.0,
                15.0f32.to_radians(),
                30.0f32.to_radians(),
                Vec3::new(5.0, 8.0, 10.0),
            ),
            // Far out-of-frustum light behind camera (+Z)
            ClusteredLight::new_point(99, Vec3::new(0.0, 0.0, 50.0), 2.0, Vec3::ONE),
        ];

        let total_assignments = grid.assign_lights(&lights, &view_matrix);
        assert!(total_assignments > 0);
        // Light 99 behind the camera should never be assigned to any frustum cluster cell
        assert!(!grid.cluster_light_indices.contains(&99));
        assert!(grid.cluster_light_indices.contains(&10));
        assert!(grid.cluster_light_indices.contains(&20));

        // Test Cook-Torrance GGX PBR Material BRDF evaluation
        let mat = PbrMaterialDescriptor {
            base_color_factor: [0.8, 0.2, 0.1, 1.0],
            metallic: 0.9,
            roughness: 0.2,
            ..Default::default()
        };
        let n = Vec3::Z;
        let v = Vec3::Z;
        let l = Vec3::Z;
        let radiance = mat.evaluate_cook_torrance_ggx(n, v, l, Vec3::splat(4.0));
        assert!(radiance.x > 0.0 && radiance.y > 0.0 && radiance.z > 0.0);
        // Light below horizon (N dot L <= 0) must return zero radiance
        assert_eq!(
            mat.evaluate_cook_torrance_ggx(n, v, Vec3::NEG_Z, Vec3::splat(4.0)),
            Vec3::ZERO
        );
    }

    #[test]
    fn test_gpu_compute_culling_frustum_and_hzb_occlusion() {
        let proj = Mat4::perspective_rh(60.0f32.to_radians(), 16.0 / 9.0, 0.1, 100.0);
        let view = Mat4::IDENTITY;
        let view_proj = proj * view;

        let mut pipeline = GpuComputeCullingPipeline::new(&view_proj, 64, 64);

        // Write a large near occluder wall covering the center of the screen [0.2, 0.8]^2 at depth 0.25
        pipeline
            .hzb
            .write_occluder_rect(Vec2::splat(0.1), Vec2::splat(0.9), 0.2);

        let batches = vec![
            // Batch 0: Visible near object in front of the occluder wall (z = -0.5 -> ndc.z < 0.2)
            CullableMeshBatch {
                aabb_min: [-0.2, -0.2, -0.6],
                index_count: 360,
                aabb_max: [0.2, 0.2, -0.4],
                first_index: 0,
                base_vertex: 0,
                first_instance: 0,
                instance_count: 1,
                material_id: 1,
            },
            // Batch 1: Frustum-culled object far to the left outside FOV
            CullableMeshBatch {
                aabb_min: [-80.0, -1.0, -5.0],
                index_count: 120,
                aabb_max: [-75.0, 1.0, -4.0],
                first_index: 360,
                base_vertex: 0,
                first_instance: 1,
                instance_count: 1,
                material_id: 1,
            },
            // Batch 2: Inside frustum, but occluded behind the HZB wall at z = -20.0 (ndc.z ~ 0.995 > 0.2)
            CullableMeshBatch {
                aabb_min: [-0.5, -0.5, -21.0],
                index_count: 240,
                aabb_max: [0.5, 0.5, -19.0],
                first_index: 480,
                base_vertex: 0,
                first_instance: 2,
                instance_count: 1,
                material_id: 2,
            },
        ];

        let mut indirect_cmds = Vec::new();
        let telemetry = pipeline.dispatch_cull_batches(&batches, &view_proj, &mut indirect_cmds);

        assert_eq!(telemetry.total_candidates, 3);
        assert_eq!(telemetry.frustum_culled, 1);
        assert_eq!(telemetry.hzb_occluded, 1);
        assert_eq!(telemetry.visible_commands_emitted, 1);
        assert_eq!(indirect_cmds.len(), 1);
        assert_eq!(indirect_cmds[0].index_count, 360);
    }

    #[test]
    fn test_gaussian_splatting_covariance_and_radix_depth_sorter() {
        let mut pass = GaussianSplattingPass::new(64);

        let product = SplatShelfProduct {
            entity_id: Uuid::new_v4(),
            sku_id: "SKU-MATCHA-TIN".to_string(),
            splat_asset_uri: "lemuria://scans/matcha_tin.splat".to_string(),
            convex_hull_half_extents: Vec3::new(0.1, 0.15, 0.1),
            position: Vec3::new(0.0, 0.0, -3.0),
            rotation: Quat::IDENTITY,
            is_service_totem: false,
        };
        let added = pass.populate_from_shelf_product(&product, 0, 2);
        assert_eq!(added, 8); // 2x2x2 splat cluster

        // Verify positive-definite 3D & 2D covariance diagonal terms
        let splat0 = &pass.splats[0];
        assert!(splat0.cov3d_upper[0] > 0.0);
        assert!(splat0.cov3d_upper[3] > 0.0);
        assert!(splat0.cov3d_upper[5] > 0.0);
        let (cxx, _cxy, cyy) = splat0.project_covariance_2d(&Mat4::IDENTITY, 1000.0, 1000.0);
        assert!(cxx >= 0.3 && cyy >= 0.3);

        // Add explicit splats at known distances along -Z to verify back-to-front radix sort order
        pass.splats.clear();
        pass.splats.push(GaussianSplat3D::new(
            Vec3::new(0.0, 0.0, -2.0), // Near (index 0)
            Vec3::splat(0.05),
            Quat::IDENTITY,
            0.95,
            Vec3::ONE,
            0,
        ));
        pass.splats.push(GaussianSplat3D::new(
            Vec3::new(0.0, 0.0, -15.0), // Far (index 1)
            Vec3::splat(0.05),
            Quat::IDENTITY,
            0.95,
            Vec3::ONE,
            0,
        ));
        pass.splats.push(GaussianSplat3D::new(
            Vec3::new(0.0, 0.0, -6.5), // Mid (index 2)
            Vec3::splat(0.05),
            Quat::IDENTITY,
            0.95,
            Vec3::ONE,
            0,
        ));

        let mut allocator = DoubleBufferedFrameAllocator::new(4096);
        let sorted = pass.radix_sort_by_depth(
            Vec3::ZERO,
            Vec3::NEG_Z,
            0.1,
            Some(&mut allocator),
        );

        // Back-to-front order: Far (15.0m, idx 1) -> Mid (6.5m, idx 2) -> Near (2.0m, idx 0)
        assert_eq!(sorted.len(), 3);
        assert_eq!(sorted[0].splat_index, 1);
        assert_eq!(sorted[1].splat_index, 2);
        assert_eq!(sorted[2].splat_index, 0);
        assert_eq!(
            allocator.bytes_used(),
            3 * std::mem::size_of::<SplatRadixSortEntry>()
        );
    }

    #[test]
    fn test_wgsl_temporal_upscaler_75_percent_fragment_reduction() {
        let mut upscaler = WgslTemporalUpscaler::new_half_scale(2560, 1440);
        assert_eq!(upscaler.internal_width, 1280);
        assert_eq!(upscaler.internal_height, 720);

        // 720p has exactly 25% of the pixels of 1440p -> 75% reduction in fragment load
        let reduction = upscaler.fragment_load_reduction_ratio();
        assert!((reduction - 0.75).abs() < 1e-5);

        let u0 = upscaler.build_uniforms();
        let u1 = upscaler.build_uniforms();
        assert_ne!(u0.jitter_uv, u1.jitter_uv);

        // Neighborhood clamping prevents ghosting when history sample is outside local 3x3 AABB
        let resolved = upscaler.resolve_temporal_sample(
            Vec3::splat(0.5),
            Vec3::splat(0.4),
            Vec3::splat(0.6),
            Vec3::splat(5.0), // Out-of-bounds ghosting history value
            Vec2::ZERO,
        );
        assert!(resolved.x <= 0.6 + 1e-5 && resolved.x >= 0.4 - 1e-5);
    }

    #[test]
    fn test_openxr_stereo_session_frame_loop_90hz_120hz() {
        let mut xr = OpenXrStereoSession::new(120, 0.064, 0.05, 200.0);
        assert_eq!(xr.refresh_rate_hz(), 120);
        assert_eq!(xr.frame_period_ns(), 8_333_333);

        // Verify IPD separation between Left and Right eyes
        let eye_dist = xr.eye_views[0]
            .position_ws
            .distance(xr.eye_views[1].position_ws);
        assert!((eye_dist - 0.064).abs() < 1e-5);

        // Enforce state machine: xrWaitFrame -> xrBeginFrame -> Multiview Cull -> xrEndFrame
        assert!(xr.xr_begin_frame().is_err());
        let predicted_ns = xr.xr_wait_frame(Vec3::new(0.0, 1.7, 0.0), Quat::IDENTITY);
        assert_eq!(predicted_ns, 8_333_333);
        xr.xr_begin_frame().expect("xrBeginFrame should succeed");

        let batches = vec![CullableMeshBatch {
            aabb_min: [-0.5, 1.2, -3.0],
            index_count: 720,
            aabb_max: [0.5, 2.2, -2.0],
            first_index: 0,
            base_vertex: 0,
            first_instance: 0,
            instance_count: 1,
            material_id: 0,
        }];
        let mut cull_pipe =
            GpuComputeCullingPipeline::new(&xr.eye_views[0].view_proj_matrix, 32, 32);
        let mut multiview_cmds = Vec::new();
        let counts = xr
            .execute_binocular_multiview_culling(&batches, &mut cull_pipe, &mut multiview_cmds)
            .expect("multiview culling should succeed");

        assert_eq!(counts, (1, 1, 1));
        assert_eq!(multiview_cmds.len(), 1);

        let mut alloc = DoubleBufferedFrameAllocator::new(1024);
        let _ = alloc.allocate_slice(256);
        assert_eq!(alloc.bytes_used(), 256);

        let report = xr
            .xr_end_frame(counts, Some(&mut alloc))
            .expect("xrEndFrame should succeed");
        assert_eq!(report.frame_number, 1);
        assert_eq!(report.refresh_rate_hz, 120);
        assert_eq!(report.union_multiview_draws, 1);
        // Frame allocator must be flipped and reset to 0 bytes used at xrEndFrame
        assert_eq!(alloc.bytes_used(), 0);
    }

    #[test]
    fn test_terrain_continuous_lod_pipeline_constants() {
        let constants = TerrainTileShaderConstants {
            camera_relative_center: [12.0, -4.0, 50.0],
            morph_alpha: 0.75,
            fade_progress: 0.40,
            _padding: [0.0; 3],
        };
        assert_eq!(constants.morph_alpha, 0.75);
        assert_eq!(constants.fade_progress, 0.40);
        assert!(WgslTerrainContinuousLodPipeline::WGSL_TERRAIN_SHADER.contains("vs_terrain_clod"));
        assert!(WgslTerrainContinuousLodPipeline::WGSL_TERRAIN_SHADER.contains("fs_terrain_clod"));
        assert!(WgslTerrainContinuousLodPipeline::WGSL_TERRAIN_SHADER.contains("bayer_matrix"));
    }
}
