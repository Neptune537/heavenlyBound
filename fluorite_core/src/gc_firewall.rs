// src/gc_firewall.rs
//! Garbage Collection Firewall protecting Flutter Isolate from 3D Simulation Jitter.

use bytemuck::{Pod, Zeroable};

/// Compact, sanitized UI snapshot containing zero pointer trees or transform matrices
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct SanitizedUiSnapshot {
    pub player_health: f32,
    pub player_shield: f32,
    pub aether_cores: f32,
    pub nanite_alloy: f32,
    pub power_grid_load: f32,
    pub time_of_day: f32,
    pub active_radar_blips: u32,
    pub current_wanted_stars: u32,
    pub frame_counter: u64,
}

impl Default for SanitizedUiSnapshot {
    fn default() -> Self {
        Self {
            player_health: 100.0,
            player_shield: 100.0,
            aether_cores: 500.0,
            nanite_alloy: 1000.0,
            power_grid_load: 65.0,
            time_of_day: 0.35,
            active_radar_blips: 4,
            current_wanted_stars: 0,
            frame_counter: 0,
        }
    }
}
