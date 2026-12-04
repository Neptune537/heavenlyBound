//! Desk-to-landmark patrol. Routes come from `build_patrol_path`, and wall
//! clearance uses the same fortress boxes as the office core.

use lemuria_leptos_client::herdr_office::{
    build_patrol_path, segment_clears_fortress_walls, FORTRESS_STATIONS, GAME_PATROL_LANDMARKS,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    AtDesk,
    Roaming,
    Inspecting,
    Returning,
    Working,
    Complete,
}

impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AtDesk => "at_desk",
            Self::Roaming => "roaming_game",
            Self::Inspecting => "inspecting_site",
            Self::Returning => "returning_to_desk",
            Self::Working => "working_at_computer",
            Self::Complete => "task_complete",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Sim {
    pub id: &'static str,
    pub rig: &'static str,
    pub desk_x: f64,
    pub desk_z: f64,
    pub desk_heading: f64,
    pub x: f64,
    pub z: f64,
    pub heading: f64,
    pub phase: Phase,
    pub path: Vec<[f64; 2]>,
    pub path_idx: usize,
    pub phase_until_ms: f64,
    pub next_start_offset_ms: f64,
    pub landmark_idx: usize,
    pub noted_issue: String,
    pub last_api_key: String,
    pub last_model: String,
    pub last_op_reply: String,
    pub tasks_completed: u32,
    pub is_moving: bool,
    pub in_flight: bool,
    pub visited_count: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Telemetry {
    pub fps: Option<f64>,
    pub dart_alt: Option<f64>,
    pub wasm_units: Option<f64>,
    pub wasm_buildings: Option<f64>,
    pub holodeck_program: Option<String>,
}

#[derive(Clone, Debug)]
pub struct PendingOp {
    pub agent_id: &'static str,
    pub zone_id: &'static str,
    pub zone_label: &'static str,
    pub x: f64,
    pub z: f64,
    pub noted_issue: String,
    pub preferred_key: &'static str,
}

#[derive(Clone, Debug)]
pub struct AgentTelemetry {
    pub agent_id: &'static str,
    pub x: f64,
    pub z: f64,
    pub phase: &'static str,
    pub zone_id: &'static str,
    pub zone_label: &'static str,
    pub noted_issue: String,
    pub api_key_used: String,
    pub tasks_completed: u32,
}

#[derive(Clone, Debug)]
pub struct GameOp {
    pub agent_id: &'static str,
    pub zone_label: &'static str,
    pub noted_issue: String,
    pub api_key_used: String,
    pub model_used: String,
    pub reply: String,
}

pub struct TickOutcome {
    pub ops: Vec<PendingOp>,
    pub telemetry: Option<Vec<AgentTelemetry>>,
}

pub struct PatrolWorld {
    pub sims: Vec<Sim>,
    pub enabled: bool,
    pub speed_mps: f64,
    pub api_cycle: u32,
    pub last_tick_ms: f64,
    pub last_telemetry_ms: f64,
    pub last_dispatch_ms: f64,
    pub in_flight: u32,
    pub history: Vec<GameOp>,
    pub wall_ms: f64,
    primed: bool,
}

impl PatrolWorld {
    pub fn new() -> Self {
        let sims = FORTRESS_STATIONS
            .iter()
            .enumerate()
            .map(|(idx, st)| {
                let lm_idx = (idx * 2) % GAME_PATROL_LANDMARKS.len();
                Sim {
                    id: st.id,
                    rig: st.rig,
                    desk_x: st.x,
                    desk_z: st.z,
                    desk_heading: st.heading,
                    x: st.x,
                    z: st.z,
                    heading: st.heading,
                    phase: Phase::AtDesk,
                    path: Vec::new(),
                    path_idx: 0,
                    phase_until_ms: 0.0,
                    next_start_offset_ms: 1200.0 + idx as f64 * 1800.0,
                    landmark_idx: lm_idx,
                    noted_issue: String::new(),
                    last_api_key: if idx % 2 == 0 {
                        "GEMINI_API_KEY".into()
                    } else {
                        "OPENAI_API_KEY".into()
                    },
                    last_model: String::new(),
                    last_op_reply: String::new(),
                    tasks_completed: 0,
                    is_moving: false,
                    in_flight: false,
                    visited_count: 0,
                }
            })
            .collect();
        Self {
            sims,
            enabled: true,
            speed_mps: 3.4,
            api_cycle: 0,
            last_tick_ms: 0.0,
            last_telemetry_ms: 0.0,
            last_dispatch_ms: 0.0,
            in_flight: 0,
            history: Vec::new(),
            wall_ms: 0.0,
            primed: false,
        }
    }

    pub fn landmark_id(&self, sim: &Sim) -> &'static str {
        GAME_PATROL_LANDMARKS
            .get(sim.landmark_idx)
            .map(|lm| lm.id)
            .unwrap_or("")
    }

    pub fn set_enabled(&mut self, enabled: bool) -> &'static str {
        self.enabled = enabled;
        if !enabled {
            for sim in &mut self.sims {
                sim.x = sim.desk_x;
                sim.z = sim.desk_z;
                sim.heading = sim.desk_heading;
                sim.is_moving = false;
                sim.phase = Phase::AtDesk;
            }
        }
        if enabled {
            "Autonomous Game Patrol ENABLED"
        } else {
            "Autonomous Game Patrol PAUSED"
        }
    }

    pub fn trigger_audit(&mut self, agent_id: &str) -> Option<PendingOp> {
        let idx = self.sims.iter().position(|s| s.id == agent_id).or(Some(0))?;
        let sim = &mut self.sims[idx];
        let lm = GAME_PATROL_LANDMARKS.get(sim.landmark_idx)?;
        if sim.noted_issue.is_empty() {
            sim.noted_issue = noted_issue(lm.id, &Telemetry::default(), sim.visited_count + 1);
        }
        sim.x = sim.desk_x;
        sim.z = sim.desk_z;
        sim.heading = sim.desk_heading;
        sim.phase = Phase::Working;
        sim.visited_count = sim.visited_count.max(1);
        if self.wall_ms == 0.0 {
            self.wall_ms = wall_clock();
        }
        self.queue_op(idx)
    }

    pub fn finish_op(&mut self, agent_id: &str, model: &str, reply: &str, api_key: &str) {
        let Some(pos) = self
            .sims
            .iter()
            .position(|s| s.id == agent_id && s.in_flight)
        else {
            return;
        };
        let id = self.sims[pos].id;
        let zone_label = GAME_PATROL_LANDMARKS
            .get(self.sims[pos].landmark_idx)
            .map(|lm| lm.label)
            .unwrap_or("Station");
        let noted = self.sims[pos].noted_issue.clone();
        let sim = &mut self.sims[pos];
        sim.last_model = model.to_string();
        sim.last_op_reply = reply.to_string();
        sim.tasks_completed = sim.tasks_completed.saturating_add(1);
        sim.phase = Phase::Complete;
        sim.phase_until_ms = self.last_tick_ms + 5000.0;
        sim.in_flight = false;
        self.in_flight = self.in_flight.saturating_sub(1);
        self.history.insert(
            0,
            GameOp {
                agent_id: id,
                zone_label,
                noted_issue: noted,
                api_key_used: api_key.to_string(),
                model_used: model.to_string(),
                reply: reply.to_string(),
            },
        );
        self.history.truncate(18);
    }

    pub fn tick(&mut self, now_ms: f64, wall_ms: f64, telemetry: &Telemetry) -> TickOutcome {
        let mut outcome = TickOutcome {
            ops: Vec::new(),
            telemetry: None,
        };
        if !self.enabled || !now_ms.is_finite() {
            return outcome;
        }
        let prev = self.last_tick_ms;
        self.last_tick_ms = now_ms;
        self.wall_ms = wall_ms;
        if !self.primed {
            self.primed = true;
            for sim in &mut self.sims {
                if sim.phase == Phase::AtDesk && sim.phase_until_ms == 0.0 {
                    sim.phase_until_ms = now_ms + sim.next_start_offset_ms;
                }
            }
            return outcome;
        }
        let dt = ((now_ms - prev) / 1000.0).clamp(0.001, 0.1);
        let count = self.sims.len();
        for i in 0..count {
            match self.sims[i].phase {
                Phase::AtDesk => {
                    self.sims[i].is_moving = false;
                    self.sims[i].heading = self.sims[i].desk_heading;
                    if now_ms >= self.sims[i].phase_until_ms {
                        let next = (self.sims[i].landmark_idx + 1) % GAME_PATROL_LANDMARKS.len();
                        let lm = GAME_PATROL_LANDMARKS[next];
                        let path = build_patrol_path(self.sims[i].x, self.sims[i].z, lm.x, lm.z);
                        let sim = &mut self.sims[i];
                        sim.landmark_idx = next;
                        sim.path = path;
                        sim.path_idx = 0;
                        sim.visited_count = sim.visited_count.saturating_add(1);
                        sim.phase = Phase::Roaming;
                    }
                }
                Phase::Roaming => {
                    if self.step_along(i, dt) {
                        let lm_id = self.landmark_id(&self.sims[i]);
                        let issue = noted_issue(lm_id, telemetry, self.sims[i].visited_count);
                        let sim = &mut self.sims[i];
                        sim.phase = Phase::Inspecting;
                        sim.phase_until_ms = now_ms + 3500.0;
                        sim.noted_issue = issue;
                    }
                }
                Phase::Inspecting => {
                    self.sims[i].is_moving = false;
                    self.sims[i].heading += dt * 1.4;
                    if now_ms >= self.sims[i].phase_until_ms {
                        let path = build_patrol_path(
                            self.sims[i].x,
                            self.sims[i].z,
                            self.sims[i].desk_x,
                            self.sims[i].desk_z,
                        );
                        let sim = &mut self.sims[i];
                        sim.path = path;
                        sim.path_idx = 0;
                        sim.phase = Phase::Returning;
                    }
                }
                Phase::Returning => {
                    if self.step_along(i, dt) {
                        let sim = &mut self.sims[i];
                        sim.x = sim.desk_x;
                        sim.z = sim.desk_z;
                        sim.heading = sim.desk_heading;
                        sim.phase = Phase::Working;
                        sim.phase_until_ms = now_ms + 15000.0;
                    }
                }
                Phase::Working => {
                    self.sims[i].is_moving = false;
                    self.sims[i].heading = self.sims[i].desk_heading;
                    let ready = !self.sims[i].in_flight
                        && self.in_flight < 2
                        && wall_ms - self.last_dispatch_ms >= 4200.0;
                    if ready {
                        if let Some(op) = self.queue_op(i) {
                            outcome.ops.push(op);
                        }
                    } else if !self.sims[i].in_flight && now_ms >= self.sims[i].phase_until_ms {
                        self.sims[i].phase = Phase::Complete;
                        self.sims[i].phase_until_ms = now_ms + 4000.0;
                    }
                }
                Phase::Complete => {
                    self.sims[i].is_moving = false;
                    self.sims[i].heading = self.sims[i].desk_heading;
                    if now_ms >= self.sims[i].phase_until_ms {
                        self.sims[i].phase = Phase::AtDesk;
                        self.sims[i].phase_until_ms = now_ms + 1800.0;
                    }
                }
            }
        }
        if wall_ms - self.last_telemetry_ms >= 2500.0 {
            self.last_telemetry_ms = wall_ms;
            outcome.telemetry = Some(
                self.sims
                    .iter()
                    .map(|s| AgentTelemetry {
                        agent_id: s.id,
                        x: (s.x * 100.0).round() / 100.0,
                        z: (s.z * 100.0).round() / 100.0,
                        phase: s.phase.as_str(),
                        zone_id: GAME_PATROL_LANDMARKS
                            .get(s.landmark_idx)
                            .map(|lm| lm.id)
                            .unwrap_or(""),
                        zone_label: GAME_PATROL_LANDMARKS
                            .get(s.landmark_idx)
                            .map(|lm| lm.label)
                            .unwrap_or(""),
                        noted_issue: s.noted_issue.clone(),
                        api_key_used: s.last_api_key.clone(),
                        tasks_completed: s.tasks_completed,
                    })
                    .collect(),
            );
        }
        outcome
    }

    fn queue_op(&mut self, idx: usize) -> Option<PendingOp> {
        let sim = self.sims.get_mut(idx)?;
        if sim.in_flight {
            return None;
        }
        let lm = GAME_PATROL_LANDMARKS.get(sim.landmark_idx)?;
        let use_openai = self.api_cycle % 2 == 1;
        self.api_cycle = self.api_cycle.wrapping_add(1);
        sim.in_flight = true;
        sim.last_api_key = if use_openai {
            "OPENAI_API_KEY".into()
        } else {
            "GEMINI_API_KEY".into()
        };
        let noted = if sim.noted_issue.is_empty() {
            format!("Audit {}", lm.label)
        } else {
            sim.noted_issue.clone()
        };
        self.in_flight = self.in_flight.saturating_add(1);
        self.last_dispatch_ms = self.wall_ms;
        Some(PendingOp {
            agent_id: sim.id,
            zone_id: lm.id,
            zone_label: lm.label,
            x: (sim.x * 100.0).round() / 100.0,
            z: (sim.z * 100.0).round() / 100.0,
            noted_issue: noted,
            preferred_key: if use_openai { "openai" } else { "gemini" },
        })
    }

    fn step_along(&mut self, idx: usize, dt: f64) -> bool {
        if self.sims[idx].path_idx >= self.sims[idx].path.len() {
            self.sims[idx].is_moving = false;
            return true;
        }
        let target = self.sims[idx].path[self.sims[idx].path_idx];
        let x = self.sims[idx].x;
        let z = self.sims[idx].z;
        let dx = target[0] - x;
        let dz = target[1] - z;
        let dist = dx.hypot(dz);
        let step = self.speed_mps * dt;
        if dist <= step.max(0.28) && segment_clears_fortress_walls(x, z, target[0], target[1], 0.30)
        {
            self.sims[idx].x = target[0];
            self.sims[idx].z = target[1];
            self.sims[idx].path_idx += 1;
            if self.sims[idx].path_idx >= self.sims[idx].path.len() {
                self.sims[idx].is_moving = false;
                return true;
            }
            self.sims[idx].is_moving = true;
            return false;
        }
        let raw_vx = (dx / dist.max(0.001)) * step;
        let raw_vz = (dz / dist.max(0.001)) * step;
        let mut vx = raw_vx;
        let mut vz = raw_vz;
        let others: Vec<(f64, f64)> = self
            .sims
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != idx)
            .map(|(_, s)| (s.x, s.z))
            .collect();
        for (ox, oz) in others {
            let sx = x - ox;
            let sz = z - oz;
            let sdist = sx.hypot(sz);
            if sdist > 0.02 && sdist < 1.1 {
                let push = ((1.1 - sdist) / 1.1) * step * 0.42;
                vx += (sx / sdist) * push;
                vz += (sz / sdist) * push;
            }
        }
        let moved = if segment_clears_fortress_walls(x, z, x + vx, z + vz, 0.30) {
            self.sims[idx].x += vx;
            self.sims[idx].z += vz;
            true
        } else if segment_clears_fortress_walls(x, z, x + raw_vx, z + raw_vz, 0.30) {
            vx = raw_vx;
            vz = raw_vz;
            self.sims[idx].x += raw_vx;
            self.sims[idx].z += raw_vz;
            true
        } else if raw_vx.abs() > 1e-4 && segment_clears_fortress_walls(x, z, x + raw_vx, z, 0.30) {
            vx = raw_vx;
            vz = 0.0;
            self.sims[idx].x += raw_vx;
            true
        } else if raw_vz.abs() > 1e-4 && segment_clears_fortress_walls(x, z, x, z + raw_vz, 0.30) {
            vx = 0.0;
            vz = raw_vz;
            self.sims[idx].z += raw_vz;
            true
        } else {
            let final_pt = *self.sims[idx].path.last().unwrap_or(&target);
            let rerouted = build_patrol_path(x, z, final_pt[0], final_pt[1]);
            if !rerouted.is_empty() {
                self.sims[idx].path = rerouted;
                self.sims[idx].path_idx = 0;
            }
            false
        };
        if moved {
            self.sims[idx].heading = vx.atan2(vz);
        }
        self.sims[idx].is_moving = true;
        false
    }
}

fn wall_clock() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

fn noted_issue(landmark_id: &str, telemetry: &Telemetry, idx: u32) -> String {
    let checks = landmark_checks(landmark_id);
    let base = checks[(idx as usize) % checks.len()];
    if landmark_id == "dart_pad" {
        if let Some(alt) = telemetry.dart_alt {
            return format!("{base} (Dart alt {alt:.1}m)");
        }
    }
    if landmark_id == "dungeon_gate" {
        if let Some(units) = telemetry.wasm_units {
            let buildings = telemetry.wasm_buildings.unwrap_or(0.0);
            return format!("{base} ({units:.0} WASM units, {buildings:.0} structs)");
        }
    }
    if landmark_id == "holodeck_chamber" {
        if let Some(program) = telemetry.holodeck_program.as_deref() {
            let clipped: String = program.chars().take(28).collect();
            return format!("{base} (Program: {clipped})");
        }
    }
    if let Some(fps) = telemetry.fps {
        return format!("{base} ({:.0} FPS)", fps);
    }
    base.to_string()
}

fn landmark_checks(id: &str) -> &'static [&'static str] {
    match id {
        "exec_suite" => &[
            "Executive wall display & browser capability",
            "Chrysalis Approver terminal contrast & queue ring",
            "Triton triple-monitor telemetry & OpenRaft sync",
        ],
        "radio_studio" => &[
            "12-band equalizer alignment & DJ platter spin",
            "Seven Daughters 432Hz-963Hz stream buffer latency",
            "Acoustic glass baffle & studio lighting contrast",
        ],
        "atrium_globe" => &[
            "Nautilus planetary globe rotation & orbital rings",
            "Central Atrium doorway steering clearance",
            "Tyler Gate command podium telemetry readout",
        ],
        "trading_vault" => &[
            "Coral Escrow lock ring & floating diamond sync",
            "DEX triangular spread monitor & slippage guard",
            "East Wing dual-aisle desk spacing & glass gloss",
        ],
        "holodeck_chamber" => &[
            "Holodeck Archway LCARS grid alignment & E trigger",
            "Kuroshio Studio SSE holodeck program state",
            "Amber safety grid luminance & acoustic RT60 lock",
        ],
        "dungeon_gate" => &[
            "Tactical Command Map table unit orders & WASM sync",
            "Dungeon Floor 1 gate descent trigger & boundary",
            "Command Hall ceiling strip & pillar emissives",
        ],
        "fortress_ramp" => &[
            "Fortress ramp terrain height blend & edge rails",
            "South facade layered trim & glowing portal arch",
            "Approach path alignment toward West Hangar",
        ],
        "dart_pad" => &[
            "Atlantis Dart deck elevation & ramp slope",
            "Flight pad service gantry & thruster exhaust prep",
            "Autonomous Dart takeoff & landing pad markers",
        ],
        "asphalt_runway" => &[
            "Asphalt runway markings & taxiway continuity",
            "Surface height sampling & contact shadow offset",
            "Perimeter vehicle Pacejka traction envelope",
        ],
        "radar_tower" => &[
            "Rotating radar sweep & tower foundation seam",
            "Sonar telemetry WebSocket relay handshake",
            "Sector-wide line-of-sight beacon visibility",
        ],
        "west_hangar" => &[
            "Hangar approach terrain & Gaussian splat flora LOD",
            "Solid collision box parity with visual hull",
            "Tactical vehicle staging bay lighting & clearance",
        ],
        "north_sector" => &[
            "64km regional imagery & 3DEP elevation seam",
            "North fortress perimeter LED bollard beacons",
            "Distant LOD culling & horizon impostor transition",
        ],
        _ => &["Inspect geometry & runtime telemetry"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levi_leaves_the_garage_on_a_clear_route() {
        let mut world = PatrolWorld::new();
        assert!(world.sims.iter().any(|s| s.id == "levi"));
        world.tick(0.0, 0.0, &Telemetry::default());
        let levi = world.sims.iter().find(|s| s.id == "levi").unwrap();
        let depart_at = levi.phase_until_ms;
        world.tick(depart_at + 1.0, depart_at, &Telemetry::default());
        let levi = world.sims.iter().find(|s| s.id == "levi").unwrap();
        assert_eq!(levi.phase, Phase::Roaming);
        assert!(!levi.path.is_empty());
        let mut px = levi.x;
        let mut pz = levi.z;
        for [nx, nz] in &levi.path {
            assert!(segment_clears_fortress_walls(px, pz, *nx, *nz, 0.28));
            px = *nx;
            pz = *nz;
        }
    }
}
