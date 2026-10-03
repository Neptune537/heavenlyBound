// src/streaming/virtual_texture.rs
//! Virtual Texturing sparse physical tile cache with GPU feedback processing.

use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileCoord {
    pub page_x: u16,
    pub page_y: u16,
    pub mip: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct PhysicalTileEntry {
    pub slot_index: u32,
    pub last_access_frame: u64,
}

pub struct VirtualTextureSystem {
    pub max_physical_slots: u32,
    pub loaded_tiles: HashMap<TileCoord, PhysicalTileEntry>,
    pub free_slots: VecDeque<u32>,
    pub feedback_queue: VecDeque<TileCoord>,
}

impl VirtualTextureSystem {
    pub fn new(max_physical_slots: u32) -> Self {
        let mut free_slots = VecDeque::with_capacity(max_physical_slots as usize);
        for i in 0..max_physical_slots {
            free_slots.push_back(i);
        }
        Self {
            max_physical_slots,
            loaded_tiles: HashMap::new(),
            free_slots,
            feedback_queue: VecDeque::new(),
        }
    }

    /// Ingests GPU residency feedback buffer records
    pub fn ingest_gpu_feedback(&mut self, needed_tiles: &[TileCoord]) {
        for &tile in needed_tiles {
            if !self.loaded_tiles.contains_key(&tile) && !self.feedback_queue.contains(&tile) {
                self.feedback_queue.push_back(tile);
            }
        }
    }

    /// Allocates or evicts least-recently-used slot for a pending streaming tile
    pub fn allocate_slot(&mut self, tile: TileCoord, current_frame: u64) -> Option<u32> {
        if let Some(slot) = self.free_slots.pop_front() {
            self.loaded_tiles.insert(tile, PhysicalTileEntry { slot_index: slot, last_access_frame: current_frame });
            Some(slot)
        } else {
            // Evict oldest tile
            let oldest_tile = self.loaded_tiles.iter()
                .min_by_key(|(_, entry)| entry.last_access_frame)
                .map(|(k, _)| *k)?;

            let old_entry = self.loaded_tiles.remove(&oldest_tile).unwrap();
            self.loaded_tiles.insert(tile, PhysicalTileEntry { slot_index: old_entry.slot_index, last_access_frame: current_frame });
            Some(old_entry.slot_index)
        }
    }
}
