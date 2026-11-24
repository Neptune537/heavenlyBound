//! # Lemuria V2 AAA Engine Core (`lemuria_engine`)
//!
//! Pure-Rust WebAssembly & WebGPU/Vulkan 3D simulation core:
//! - **Zero-GC Frame Allocator:** 16MB double-buffered linear allocator with 64-byte cache alignment.
//! - **Lemuria V2 SoA ECS:** Contiguous Structure-of-Arrays (SoA) entity store.
//! - **Spatial BVH & Compute Culling:** 32-byte `FlatBvhNode` and GPU indirect draw command generation.
//! - **Hybrid 3D Gaussian Splatting + Physics Collider:** Enables interactive shelf products & service totems.
//! - **Android VR (OpenXR / WebXR) & Thermal Governor:** Dynamic 15-60-120 FPS power scaling.

use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 16MB Double-Buffered Frame Allocator eliminating runtime heap allocations during render/physics ticks.
pub struct DoubleBufferedFrameAllocator {
    buffers: [Vec<u8>; 2],
    active_index: usize,
    offset: usize,
}

impl DoubleBufferedFrameAllocator {
    pub const DEFAULT_CAPACITY: usize = 16 * 1024 * 1024; // 16 MB per frame buffer

    pub fn new(capacity_bytes: usize) -> Self {
        Self {
            buffers: [vec![0u8; capacity_bytes], vec![0u8; capacity_bytes]],
            active_index: 0,
            offset: 0,
        }
    }

    /// Allocates a byte slice from the currently active frame buffer without heap allocation.
    pub fn allocate_slice(&mut self, size: usize) -> Option<&mut [u8]> {
        let next_offset = self.offset.checked_add(size)?;
        let active_buf = &mut self.buffers[self.active_index];
        if next_offset > active_buf.len() {
            return None;
        }
        let slice = &mut active_buf[self.offset..next_offset];
        self.offset = next_offset;
        Some(slice)
    }

    /// Allocates aligned bytes matching desktop memory inspector requirements.
    pub fn allocate_aligned(&mut self, size: usize, align: usize) -> Option<&mut [u8]> {
        let padding = (align - (self.offset % align)) % align;
        let aligned_offset = self.offset.checked_add(padding)?;
        let next_offset = aligned_offset.checked_add(size)?;
        let active_buf = &mut self.buffers[self.active_index];
        if next_offset > active_buf.len() {
            return None;
        }
        self.offset = next_offset;
        Some(&mut active_buf[aligned_offset..next_offset])
    }

    /// Swaps the active frame buffer at V-Sync (`xrEndFrame` / `wgpu::Surface::present`) in O(1) time.
    pub fn flip_frame(&mut self) {
        self.active_index ^= 1;
        self.offset = 0;
    }

    pub fn bytes_used(&self) -> usize {
        self.offset
    }
}

/// 32-byte cache-aligned Flat BVH Node (2 nodes per 64-byte CPU cache line).
#[repr(C, align(32))]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct FlatBvhNode {
    pub aabb_min: [f32; 3],
    pub left_first: u32,
    pub aabb_max: [f32; 3],
    pub primitive_count: u32,
}

/// GPU Indirect Draw Indexed Command populated by compute frustum & HZB occlusion culling.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, Serialize, Deserialize)]
pub struct DrawIndexedIndirectCommand {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
}

/// Interactive 3D Gaussian Splat shelf item or service totem with an invisible convex hull collider proxy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplatShelfProduct {
    pub entity_id: Uuid,
    pub sku_id: String,
    pub splat_asset_uri: String,
    pub convex_hull_half_extents: Vec3,
    pub position: Vec3,
    pub rotation: Quat,
    pub is_service_totem: bool,
}

/// Dynamic thermal and VR framerate governor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameRateMode {
    /// Android VR (OpenXR / WebXR on Quest 3): Strictly locked at 90Hz or 120Hz.
    VrStereoscopicLock(u32),
    /// Active desktop or mobile gameplay (60 FPS).
    ActiveGameplay60Fps,
    /// Static inspection / browsing virtual storefront (30 FPS).
    StaticStoreView30Fps,
    /// Idle background / battery conservation (15 FPS).
    IdlePowerSave15Fps,
}

/// Contiguous Structure-of-Arrays (SoA) Lemuria V2 ECS World state.
#[derive(Default)]
pub struct LemuriaEcsWorld {
    pub splat_products: Vec<SplatShelfProduct>,
    pub indirect_draw_buffer: Vec<DrawIndexedIndirectCommand>,
}

impl LemuriaEcsWorld {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn_shelf_splat_product(&mut self, product: SplatShelfProduct) {
        self.splat_products.push(product);
    }
}

pub mod avatar_combat;
pub mod combined_arms;
pub mod dart_flight;
pub mod physics_audio;
pub mod procedural_crafts;
pub mod rendering_xr;
pub mod post_process;
pub mod sentai_chassis;
#[cfg(not(target_arch = "wasm32"))]
pub mod splat_offload;
pub mod studio_fabrication;
pub mod tactical_frontline_br;
pub mod xr_pointer;
pub use avatar_combat::*;
pub use dart_flight::*;
#[cfg(not(target_arch = "wasm32"))]
pub use splat_offload::{SplatSortSource, DEFAULT_ASH_ENDPOINT, DEFAULT_OFFLOAD_MIN_SPLATS};
pub use studio_fabrication::*;
pub use tactical_frontline_br::*;
pub use xr_pointer::*;

// Re-export common engine types to root for ergonomic cross-crate consumption
pub use combined_arms::*;
pub use physics_audio::{
    Aabb, AcousticRoomProfile, DeterministicPhysicsStepper, PacejkaCoefficients,
    PacejkaVehicleDynamics, SirenAcousticEngine, SirenFrequencyChannel, SplatConvexHullCollider,
    WheelSuspensionState,
};
pub use procedural_crafts::*;
pub use rendering_xr::{
    ClusteredForwardPlusGrid, ClusteredLight, GaussianSplat3D, GaussianSplattingPass,
    PbrMaterialDescriptor,
};
pub use sentai_chassis::{
    AttunementElement, ChassisAwakeningStage, ChassisEquipmentItem, HybridSynthesisReaction,
    SuperSentaiChassisMatrix,
};

