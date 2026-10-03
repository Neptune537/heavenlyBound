// src/streaming/world_streamer.rs
//! Continuous World Streaming with Camera Velocity Projection and VRAM Budgeting.

use glam::Vec3;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkCoordinate {
    pub x: i32,
    pub z: i32,
}

#[derive(Clone, Debug)]
pub struct WorldChunk {
    pub coordinate: ChunkCoordinate,
    pub center: Vec3,
    pub vram_bytes: usize,
    pub is_loaded: bool,
    pub priority_score: f32,
}

pub struct WorldStreamer {
    pub chunk_size_meters: f32,
    pub vram_budget_bytes: usize,
    pub current_vram_usage: usize,
    pub chunks: HashMap<ChunkCoordinate, WorldChunk>,
}

impl WorldStreamer {
    pub fn new(chunk_size_meters: f32, vram_budget_mb: usize) -> Self {
        Self {
            chunk_size_meters,
            vram_budget_bytes: vram_budget_mb * 1024 * 1024,
            current_vram_usage: 0,
            chunks: HashMap::new(),
        }
    }

    /// Evaluates priority scores based on projected camera trajectory:
    /// Priority = 1.0 / (Distance to Projected Camera + 1.0)
    pub fn update_streaming_priorities(&mut self, camera_pos: Vec3, camera_vel: Vec3, projection_seconds: f32) {
        let projected_target = camera_pos + camera_vel * projection_seconds;

        for chunk in self.chunks.values_mut() {
            let dist_sq = chunk.center.distance_squared(projected_target);
            chunk.priority_score = 1000.0 / (dist_sq.sqrt() + 1.0);
        }
    }

    /// Unloads lowest priority chunks when exceeding VRAM budget
    pub fn enforce_budget(&mut self) -> Vec<ChunkCoordinate> {
        let mut evicted = Vec::new();
        if self.current_vram_usage > self.vram_budget_bytes {
            let mut active_chunks: Vec<_> = self.chunks.values_mut().filter(|c| c.is_loaded).collect();
            active_chunks.sort_by(|a, b| a.priority_score.partial_cmp(&b.priority_score).unwrap());

            for c in active_chunks {
                if self.current_vram_usage <= self.vram_budget_bytes {
                    break;
                }
                c.is_loaded = false;
                self.current_vram_usage = self.current_vram_usage.saturating_sub(c.vram_bytes);
                evicted.push(c.coordinate);
            }
        }
        evicted
    }
}
