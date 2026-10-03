// src/ai/squad.rs
use crate::cnc::{Offset, UnitId};

pub struct Squad {
    pub units: Vec<UnitId>,
    pub rally_point: Offset,
}

impl Squad {
    pub fn new() -> Self {
        Self {
            units: Vec::new(),
            rally_point: Offset::new(0.0, 0.0, 0.0),
        }
    }
    
    pub fn is_finished(&self) -> bool {
        false
    }
    
    pub fn is_ready(&self) -> bool {
        self.units.len() >= 5
    }
    
    pub fn add_unit(&mut self, unit: UnitId) {
        self.units.push(unit);
    }
    
    pub fn set_rally_point(&mut self, rp: Offset) {
        self.rally_point = rp;
    }
    
    pub fn issue_move_order(&mut self, _target: Offset) {
        // Placeholder
    }
}
