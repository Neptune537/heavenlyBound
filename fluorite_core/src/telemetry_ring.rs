// src/telemetry_ring.rs
//! Cacheline-Aligned SPSC Circular Ring Buffer for Zero-Allocation Telemetry Streaming.

use bytemuck::{Pod, Zeroable};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const TELEMETRY_CAPACITY: usize = 256;

pub const MAX_AI_SNAPSHOTS: usize = 16;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct AiEntitySnapshot {
    pub id: u32,
    pub entity_type: u32, // 0: Dozer, 1: PowerPlant, 2: Unit
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub health: f32,
}

impl Default for AiEntitySnapshot {
    fn default() -> Self {
        Self {
            id: 0,
            entity_type: 0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            health: 0.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct TelemetryPacket {
    pub health: f32,
    pub shield: f32,
    pub energy_cores: f32,
    pub nanite_alloy: f32,
    pub power_grid_load: f32,
    pub time_of_day: f32,
    pub frame_id: u32,
    pub radar_blip_count: u32,
    pub ai_snapshot_count: u32,
    pub camera_altitude: f32,
    pub ai_snapshots: [AiEntitySnapshot; MAX_AI_SNAPSHOTS],
}

impl Default for TelemetryPacket {
    fn default() -> Self {
        Self {
            health: 100.0,
            shield: 100.0,
            energy_cores: 0.0,
            nanite_alloy: 0.0,
            power_grid_load: 0.0,
            time_of_day: 0.0,
            frame_id: 0,
            radar_blip_count: 0,
            ai_snapshot_count: 0,
            camera_altitude: 0.0,
            ai_snapshots: [AiEntitySnapshot::default(); MAX_AI_SNAPSHOTS],
        }
    }
}

// Compile-time layout verification asserts
const _: () = {
    assert!(std::mem::size_of::<AiEntitySnapshot>() == 24);
    assert!(std::mem::size_of::<TelemetryPacket>() == 424);
    assert!(std::mem::offset_of!(TelemetryPacket, ai_snapshot_count) == 32);
    assert!(std::mem::offset_of!(TelemetryPacket, camera_altitude) == 36);
    assert!(std::mem::offset_of!(TelemetryPacket, ai_snapshots) == 40);
};

#[repr(C, align(64))]
pub struct SpscTelemetryRing {
    pub buffer: [TelemetryPacket; TELEMETRY_CAPACITY],
    pub head: AtomicUsize, // Written by Producer (Rust)
    pub tail: AtomicUsize, // Read by Consumer (Dart)
}

impl SpscTelemetryRing {
    pub fn new() -> Self {
        Self {
            buffer: [TelemetryPacket::default(); TELEMETRY_CAPACITY],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    /// Pushes a telemetry packet without allocation or lock contention
    pub fn push(&mut self, packet: TelemetryPacket) -> bool {
        let current_head = self.head.load(Ordering::Relaxed);
        let next_head = (current_head + 1) % TELEMETRY_CAPACITY;
        let current_tail = self.tail.load(Ordering::Acquire);

        if next_head == current_tail {
            return false; // Ring buffer full, drop or overwrite
        }

        self.buffer[current_head] = packet;
        self.head.store(next_head, Ordering::Release);
        true
    }

    /// Pops the latest telemetry packet for UI consumption
    pub fn pop(&self) -> Option<TelemetryPacket> {
        let current_tail = self.tail.load(Ordering::Relaxed);
        let current_head = self.head.load(Ordering::Acquire);

        if current_tail == current_head {
            return None; // Empty
        }

        let packet = self.buffer[current_tail];
        let next_tail = (current_tail + 1) % TELEMETRY_CAPACITY;
        self.tail.store(next_tail, Ordering::Release);
        Some(packet)
    }
}

impl Default for SpscTelemetryRing {
    fn default() -> Self {
        Self::new()
    }
}
