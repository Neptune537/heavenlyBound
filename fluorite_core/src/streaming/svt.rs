// src/streaming/svt.rs
//! Sparse Virtual Texturing (SVT) page tables and tile cache descriptors.

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VirtualTileId {
    pub layer: u16,
    pub mip: u8,
    pub tile_x: u16,
    pub tile_y: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PhysicalTileSlot {
    pub physical_x: u16,
    pub physical_y: u16,
    pub last_used_frame: u32,
}

pub const VIRTUAL_TEXTURE_EXTENT: u32 = 65536;
pub const TILE_EXTENT_PIXELS: u32 = 128;
pub const PHYSICAL_CACHE_TILES_PER_ROW: u32 = 32; // 4096 / 128
