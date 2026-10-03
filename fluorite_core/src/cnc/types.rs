// src/cnc/types.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildTarget {
    PowerPlant,
    SupplyCenter,
    WarFactory,
}

impl BuildTarget {
    pub fn build_time(&self) -> f32 {
        10.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offset {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Offset {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

impl Eq for Offset {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitId(pub usize);

impl UnitId {
    pub fn new() -> Self {
        Self(0)
    }
}
