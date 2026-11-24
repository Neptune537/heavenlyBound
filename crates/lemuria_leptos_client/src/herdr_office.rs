//! Kuroshio Executive Office 11-station fortress layout, landmarks, and obstacle-free patrol paths.
//!
//! Pure-Rust (`wasm32-unknown-unknown` friendly) port of `dist/herdr-office.js` core topology.

use serde::{Deserialize, Serialize};
use std::f64::consts::FRAC_PI_2;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FortressStation {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub team: &'static str,
    pub x: f64,
    pub z: f64,
    pub heading: f64,
    pub rig: &'static str,
    pub zone: &'static str,
    pub node: &'static str,
    pub color: &'static str,
    pub is_leader: bool,
}

pub const FORTRESS_STATIONS: [FortressStation; 11] = [
    FortressStation { id: "scuttle", name: "Scuttle", role: "Head Overseer • Herdr Orchestrator & Sovereign Tyler", team: "Command & Oversight", x: -1.7, z: -16.8, heading: 0.0, rig: "coop", zone: "Central Atrium · Sovereign Tyler Gate", node: "Olympus Root (:8899)", color: "#f59e0b", is_leader: true },
    FortressStation { id: "triton", name: "Triton", role: "Chief of Staff & Core Verifier", team: "Executive & Consensus", x: -9.0, z: -32.4, heading: 0.0, rig: "storm", zone: "Executive & Marketing · Leader Desk", node: "Seed Pi (10.0.0.58)", color: "#38bdf8", is_leader: true },
    FortressStation { id: "sebastian", name: "Sebastian", role: "Marketing Director & Edge Sentinel", team: "Executive & Consensus", x: -12.2, z: -29.0, heading: FRAC_PI_2, rig: "gold", zone: "Executive & Marketing · West Desk 1", node: "Screen Pi (10.0.0.60)", color: "#f43f5e", is_leader: false },
    FortressStation { id: "siren", name: "Siren", role: "24/7 Audio Stream Producer", team: "Executive & Consensus", x: -12.2, z: -24.8, heading: FRAC_PI_2, rig: "violet", zone: "Executive & Marketing · West Desk 2 (Radio Wing)", node: "Audio Pi (10.0.0.61)", color: "#a855f7", is_leader: false },
    FortressStation { id: "kael", name: "Kael", role: "Content & Narrative Architect", team: "Executive & Consensus", x: -12.2, z: -20.6, heading: FRAC_PI_2, rig: "gold", zone: "Executive & Marketing · West Desk 3", node: "Workstation Node 02", color: "#06b6d4", is_leader: false },
    FortressStation { id: "nautilus", name: "Nautilus", role: "Community & Telemetry Analyst", team: "Executive & Consensus", x: -6.1, z: -29.0, heading: -FRAC_PI_2, rig: "storm", zone: "Executive & Marketing · East Desk 1", node: "Telemetry Relay (10.0.0.59)", color: "#eab308", is_leader: false },
    FortressStation { id: "echo", name: "Echo", role: "Brand & Visual Designer", team: "Executive & Marketing", x: -6.1, z: -20.6, heading: -FRAC_PI_2, rig: "violet", zone: "Executive & Marketing · Design Studio Desk", node: "Design Workstation", color: "#ec4899", is_leader: false },
    FortressStation { id: "ursula", name: "Ursula", role: "Chief Growth Strategist & Allocator", team: "Strategy & Trading", x: 9.5, z: -27.3, heading: 0.0, rig: "violet", zone: "Trading & Sales · East Wing Leader Desk", node: "Workstation Dual-GPU", color: "#c084fc", is_leader: true },
    FortressStation { id: "herdr_arb", name: "tr7n7y7 Arb", role: "Jupiter DEX Liquidity Sentinel", team: "Strategy & Trading", x: 6.1, z: -21.5, heading: FRAC_PI_2, rig: "coop", zone: "Trading & Sales · DEX Arbitrage Desk", node: "Seed Pi (10.0.0.58)", color: "#22c55e", is_leader: false },
    FortressStation { id: "aegis", name: "Aegis", role: "Risk & Treasury Invariant Guard", team: "Strategy & Trading", x: 6.1, z: -17.8, heading: FRAC_PI_2, rig: "storm", zone: "Trading & Sales · Vault Sentinel Desk", node: "Vault Sentinel", color: "#3b82f6", is_leader: false },
    FortressStation { id: "kraken", name: "Kraken", role: "MEV & Spread Route Executor", team: "Strategy & Trading", x: 11.2, z: -15.8, heading: std::f64::consts::PI, rig: "flame", zone: "Lounge & Recreation · Break Lounge", node: "Execution Blade 01", color: "#14b8a6", is_leader: false },
];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PatrolLandmark {
    pub id: &'static str,
    pub label: &'static str,
    pub x: f64,
    pub z: f64,
    pub wing: &'static str,
}

pub const GAME_PATROL_LANDMARKS: [PatrolLandmark; 12] = [
    PatrolLandmark { id: "exec_suite", label: "Executive Suite", x: -9.0, z: -27.2, wing: "west" },
    PatrolLandmark { id: "radio_studio", label: "Siren Radio Booth", x: -9.5, z: -17.2, wing: "west" },
    PatrolLandmark { id: "atrium_globe", label: "Nautilus Globe Atrium", x: 0.0, z: -20.5, wing: "center" },
    PatrolLandmark { id: "trading_vault", label: "Coral Escrow & Trading", x: 7.8, z: -22.5, wing: "east" },
    PatrolLandmark { id: "holodeck_chamber", label: "Star Trek Holodeck Arch", x: -11.2, z: -40.5, wing: "meeting" },
    PatrolLandmark { id: "dungeon_gate", label: "Dungeon Portal & Map Table", x: 0.0, z: -39.5, wing: "center" },
    PatrolLandmark { id: "fortress_ramp", label: "Fortress Entrance Ramp", x: 0.0, z: -4.5, wing: "exterior" },
    PatrolLandmark { id: "dart_pad", label: "Atlantis Dart Flight Pad", x: 16.0, z: 12.0, wing: "exterior" },
    PatrolLandmark { id: "asphalt_runway", label: "Asphalt Runway Strip", x: 0.0, z: 22.0, wing: "exterior" },
    PatrolLandmark { id: "radar_tower", label: "Radar Control Tower", x: 44.0, z: 35.0, wing: "exterior" },
    PatrolLandmark { id: "west_hangar", label: "West Military Hangar", x: -42.0, z: 28.0, wing: "exterior" },
    PatrolLandmark { id: "north_sector", label: "North Sector Perimeter", x: -32.0, z: -60.0, wing: "exterior" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FortressZone {
    Center,
    West,
    East,
    Meeting,
    Exterior,
}

pub fn classify_fortress_zone(x: f64, z: f64) -> FortressZone {
    if z > -12.3 || x.abs() > 15.0 || z < -44.0 {
        FortressZone::Exterior
    } else if x < -4.0 && z < -35.0 {
        FortressZone::Meeting
    } else if x < -4.0 {
        FortressZone::West
    } else if x > 4.0 {
        FortressZone::East
    } else {
        FortressZone::Center
    }
}

fn push_pt(pts: &mut Vec<[f64; 2]>, px: f64, pz: f64) {
    if let Some(prev) = pts.last() {
        if (prev[0] - px).hypot(prev[1] - pz) <= 0.25 {
            return;
        }
    }
    pts.push([px, pz]);
}

/// Builds a collision-free waypoint route between any interior wing and exterior landmark.
pub fn build_patrol_path(from_x: f64, from_z: f64, to_x: f64, to_z: f64) -> Vec<[f64; 2]> {
    let start_zone = classify_fortress_zone(from_x, from_z);
    let end_zone = classify_fortress_zone(to_x, to_z);
    let mut pts = Vec::new();

    if start_zone == end_zone {
        if start_zone == FortressZone::Exterior && from_z.max(to_z) > -11.0 && from_z.min(to_z) < -44.0 {
            push_pt(&mut pts, -21.0, -28.0);
        }
        push_pt(&mut pts, to_x, to_z);
        return pts;
    }

    match start_zone {
        FortressZone::Meeting => {
            push_pt(&mut pts, -11.1, -35.0);
            push_pt(&mut pts, -5.8, -25.1);
            push_pt(&mut pts, 0.0, -25.1);
        }
        FortressZone::West => {
            push_pt(&mut pts, -5.8, -25.1);
            push_pt(&mut pts, 0.0, -25.1);
        }
        FortressZone::East => {
            push_pt(&mut pts, 5.8, -25.1);
            push_pt(&mut pts, 0.0, -25.1);
        }
        FortressZone::Exterior => {
            if from_z < -42.0 && from_x.abs() < 16.5 {
                let side_x = if from_x < 0.0 { -20.5 } else { 20.5 };
                push_pt(&mut pts, side_x, from_z);
                push_pt(&mut pts, side_x, -6.0);
            } else if from_z < -10.5 && from_x.abs() < 16.5 {
                let side_x = if from_x < 0.0 { -20.5 } else { 20.5 };
                push_pt(&mut pts, side_x, -6.0);
            }
            push_pt(&mut pts, 0.0, -6.0);
            push_pt(&mut pts, 0.0, -13.0);
        }
        FortressZone::Center => {}
    }

    match end_zone {
        FortressZone::Exterior => {
            push_pt(&mut pts, 0.0, -13.0);
            push_pt(&mut pts, 0.0, -5.5);
            if to_z < -12.0 && to_x.abs() < 17.5 {
                let side_x = if to_x < 0.0 { -20.5 } else { 20.5 };
                push_pt(&mut pts, side_x, -5.5);
                push_pt(&mut pts, side_x, to_z);
            } else if to_z < -42.0 {
                let side_x = if to_x < 0.0 { -21.0 } else { 21.0 };
                push_pt(&mut pts, side_x, -5.5);
                push_pt(&mut pts, side_x, -48.0);
            }
        }
        FortressZone::West => {
            push_pt(&mut pts, 0.0, -25.1);
            push_pt(&mut pts, -5.8, -25.1);
        }
        FortressZone::Meeting => {
            push_pt(&mut pts, 0.0, -25.1);
            push_pt(&mut pts, -5.8, -25.1);
            push_pt(&mut pts, -11.1, -35.0);
        }
        FortressZone::East => {
            push_pt(&mut pts, 0.0, -25.1);
            push_pt(&mut pts, 5.8, -25.1);
        }
        FortressZone::Center => {
            push_pt(&mut pts, 0.0, to_z.clamp(-39.0, -15.0));
        }
    }

    push_pt(&mut pts, to_x, to_z);
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_stations_and_obstacle_free_routing() {
        assert_eq!(FORTRESS_STATIONS.len(), 11);
        assert_eq!(GAME_PATROL_LANDMARKS.len(), 12);
        assert_eq!(classify_fortress_zone(-9.0, -32.4), FortressZone::West);
        assert_eq!(classify_fortress_zone(9.5, -27.3), FortressZone::East);
        assert_eq!(classify_fortress_zone(-11.2, -40.5), FortressZone::Meeting);
        assert_eq!(classify_fortress_zone(16.0, 12.0), FortressZone::Exterior);

        let route = build_patrol_path(-9.0, -32.4, -32.0, -60.0);
        assert!(route.contains(&[-5.8, -25.1]));
        assert!(route.contains(&[0.0, -13.0]));
        assert!(route.contains(&[-21.0, -48.0]));
        assert_eq!(route.last().copied(), Some([-32.0, -60.0]));
    }
}
