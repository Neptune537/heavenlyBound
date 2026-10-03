// src/ai/skirmish.rs
//! Skirmish AI commander for the Fluorite Core.
//!
//! This module implements a high‑level AI opponent that mimics the original
//! SAGE Skirmish AI from Command & Conquer Generals. The design follows the
//! multi‑phase plan created in `skirmish_ai_plan.md`.
//!
//! The commander runs as a job fiber on every tick and drives base construction,
//! economy management, squad formation, and threat assessment. It also publishes
//! AI entity snapshots via a new telemetry ring so the Flutter UI (Fluoropod) can
//! render enemy structures and units.
//!
//! The implementation is intentionally modular – each subsystem is encapsulated
//! in its own struct/enum. The code below provides the skeleton and basic logic;
//! detailed behaviours (e.g., path‑finding, unit commands) will be fleshed out
//! in subsequent iterations.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

// Re‑export types from existing modules for convenience.
use crate::cnc::{Offset, UnitId, BuildTarget};
use crate::ai::squad::Squad; // Assuming a Squad implementation exists or will be added.
use crate::telemetry_ring::AiEntitySnapshot;

/// Represents the state of the Dozer (construction unit) used by the AI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DozerState {
    /// Dozer is idle, waiting for next construction order.
    Idle,
    /// Moving to the chosen build site.
    MovingToSite(Offset),
    /// Currently building a target. `progress` is fraction 0.0‑1.0.
    Building { target: BuildTarget, progress: f32 },
}

/// Tracks the AI's economy – credits and supply trucks.
#[derive(Debug, Default)]
pub struct EconomyState {
    /// Current available credits.
    pub credits: i32,
    /// Queue of supply truck IDs that are currently en‑route.
    pub supply_trucks: VecDeque<UnitId>,
}

/// High‑level commander orchestrating AI actions.
pub struct SkirmishCommander {
    /// Position of the AI base (opposite side of the map).
    pub base_pos: Offset,
    /// Dozer FSM handling construction.
    pub dozer_state: DozerState,
    /// Economy tracking.
    pub economy: EconomyState,
    /// Active squads controlled by the AI.
    pub squads: Vec<Squad>,
    /// Simple tick accumulator for timing actions.
    tick_accumulator: f32,
    /// Shared output buffer for UI telemetry
    pub snapshot_buffer: Arc<Mutex<Vec<AiEntitySnapshot>>>,
}

impl SkirmishCommander {
    /// Create a new commander at the given base position.
    pub fn new(base_pos: Offset, snapshot_buffer: Arc<Mutex<Vec<AiEntitySnapshot>>>) -> Self {
        Self {
            base_pos,
            dozer_state: DozerState::Idle,
            economy: EconomyState::default(),
            squads: Vec::new(),
            tick_accumulator: 0.0,
            snapshot_buffer,
        }
    }

    /// Main per‑frame update called by the Rust core scheduler.
    /// `dt` is the elapsed time in seconds since the previous tick.
    pub fn tick(&mut self, dt: f32) {
        self.tick_accumulator += dt;
        // Run logic at a fixed 0.1 s step to keep behaviour deterministic.
        while self.tick_accumulator >= 0.1 {
            self.do_base_building(0.1);
            self.update_economy(0.1);
            self.manage_squads(0.1);
            self.evaluate_threats();
            self.tick_accumulator -= 0.1;
        }
        self.publish_snapshots();
    }

    /// Update the shared telemetry buffer
    fn publish_snapshots(&self) {
        let mut buffer = self.snapshot_buffer.lock().unwrap();
        buffer.clear();
        let mut next_id = 5000;

        // 1. Dozer
        buffer.push(AiEntitySnapshot {
            id: next_id,
            entity_type: 0,
            x: self.base_pos.x,
            y: self.base_pos.y,
            z: self.base_pos.z,
            health: 100.0,
        });
        next_id += 1;

        // 2. Base Power Plant (placeholder logic)
        buffer.push(AiEntitySnapshot {
            id: next_id,
            entity_type: 1,
            x: self.base_pos.x + 40.0,
            y: self.base_pos.y,
            z: self.base_pos.z + 40.0,
            health: 100.0,
        });
        next_id += 1;

        // 3. Squad units
        for squad in &self.squads {
            buffer.push(AiEntitySnapshot {
                id: next_id,
                entity_type: 2,
                x: squad.rally_point.x,
                y: squad.rally_point.y,
                z: squad.rally_point.z,
                health: 100.0,
            });
            next_id += 1;
        }
    }

    /// Phase 1 – base construction using the Dozer FSM.
    fn do_base_building(&mut self, dt: f32) {
        match self.dozer_state {
            DozerState::Idle => {
                // Choose the next building in the opening sequence.
                if let Some(target) = self.next_build_target() {
                    self.dozer_state = DozerState::MovingToSite(self.base_pos);
                    // Store the target for when we arrive.
                    self.dozer_state = DozerState::Building { target, progress: 0.0 };
                }
            }
            DozerState::MovingToSite(_dest) => {
                // TODO: integrate path‑finding to move the Dozer.
                // For now we immediately consider it arrived.
                self.dozer_state = DozerState::Idle;
            }
            DozerState::Building { target, ref mut progress } => {
                // Simulate construction progress.
                *progress += dt / target.build_time(); // Assuming `build_time` returns seconds.
                if *progress >= 1.0 {
                    let completed_target = target;
                    self.dozer_state = DozerState::Idle;
                    // Building completed – record the structure in the game state.
                    self.on_build_complete(&completed_target);
                }
            }
        }
    }

    /// Determine the next structure to erect.
    fn next_build_target(&self) -> Option<BuildTarget> {
        // Simplified opening order: PowerPlant → SupplyCenter → WarFactory.
        // In a full implementation we would inspect existing structures.
        // Placeholder returns a PowerPlant always for now.
        Some(BuildTarget::PowerPlant)
    }

    /// Called when a building finishes construction.
    fn on_build_complete(&mut self, target: &BuildTarget) {
        // TODO: insert building into the shared world state.
        // For now we just log via EVA (placeholder).
        log_eva(&format!("[AI] Built {:?}", target));
    }

    /// Phase 2 – economy updates (credits, supply trucks).
    fn update_economy(&mut self, dt: f32) {
        // Simple credit accrual based on power plants.
        // TODO: query the actual number of PowerPlants.
        let power_plant_count = 1; // placeholder
        self.economy.credits += (power_plant_count as f32 * dt * 5.0) as i32;
        // Dispatch supply trucks if we have enough credits.
        if self.economy.credits >= 50 {
            self.economy.credits -= 50;
            // In a real engine we would request a new supply truck unit.
            // Here we push a dummy ID.
            self.economy.supply_trucks.push_back(UnitId::new());
            log_eva("[AI] Dispatched supply truck");
        }
    }

    /// Phase 3 – squad management and unit grouping.
    fn manage_squads(&mut self, _dt: f32) {
        // Remove finished squads.
        self.squads.retain(|s| !s.is_finished());
        // If we have enough units, form a new squad.
        if self.can_form_squad() {
            let mut squad = Squad::new();
            // Pull a few units from the global unit pool (placeholder).
            for _ in 0..5 {
                let uid = UnitId::new();
                squad.add_unit(uid);
            }
            squad.set_rally_point(self.base_pos);
            self.squads.push(squad);
            log_eva("[AI] Formed new squad");
        }
        // Issue orders to existing squads.
        for squad in &mut self.squads {
            if squad.is_ready() {
                // Placeholder target – will be refined by threat assessment.
                let target = self.base_pos; // currently just hold position.
                squad.issue_move_order(target);
            }
        }
    }

    /// Determine whether we have enough idle units to create a squad.
    fn can_form_squad(&self) -> bool {
        // Placeholder: always true for demo purposes.
        true
    }

    /// Phase 4 – assess enemy threats and assign squad targets.
    fn evaluate_threats(&mut self) {
        // Placeholder heuristic: pick the nearest player building.
        // Real implementation would query the world state via a shared
        // `GameWorld` reference.
        let threat_pos = Offset::new(100.0, 0.0, 0.0); // dummy position
        for squad in &mut self.squads {
            if squad.is_ready() {
                squad.issue_move_order(threat_pos);
                log_eva("[AI] Squad targeting enemy structure");
            }
        }
    }
}

/// Simple helper to emit EVA‑style messages.
fn log_eva(message: &str) {
    // In the full system this would push to `CncGameState` via a callback.
    // For now we just print to stdout for debugging.
    println!("{}", message);
}

// ---------------------------------------------------------------------------
// Integration hook – register the commander as a background job.
// This will be called from the core initialization (e.g., `initialize`).
// ---------------------------------------------------------------------------
use crate::scheduler::FiberScheduler;

/// Registers the Skirmish AI with the global scheduler.
pub fn register_skirmish_ai(scheduler: &FiberScheduler, buffer: Arc<Mutex<Vec<AiEntitySnapshot>>>) {
    // Create the commander at a default base location (negative X side of the map).
    let mut commander = SkirmishCommander::new(Offset::new(-500.0, 0.0, 0.0), buffer);
    // Schedule a one‑time tick as a proof‑of‑concept. In a full engine this would be
    // integrated into the per‑frame update loop.
    scheduler.schedule(0, move || {
        // Assume a fixed 16 ms frame time for this demo tick.
        commander.tick(0.016);
    });
}
