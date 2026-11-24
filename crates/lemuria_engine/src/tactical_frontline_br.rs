//! # Tactical Frontline & Battle Royale Engine (`tactical_frontline_br`)
//!
//! Pure-Rust simulation core for **HeavenlyBound: Seraphim Unbound (Lemuria V2)**:
//! - **Command & Conquer (C&C) Tactical Base Building**: Construction Yard, Power Plants, Fuel Refineries,
//!   War Factories, Airfields, Obelisks of Radiance, PDC Turrets, Harvester logistics, and Orbital Ion Cannons.
//! - **Frontlines: Fuel of War Dynamic Frontline Push**: Connected sector chain (`FrontlineSectorPoint`) where
//!   only adjacent frontline sectors can be contested; capturing pushes the physical territory boundary forward,
//!   bleeding enemy tickets and unlocking forward spawn pads & combat drones (Recon UAV, EMP Drone, Pocket Tank).
//! - **Battle Royale Planetary Contraction**: Multi-phase Karman Vortex Storm Ring (`BattleRoyaleStormZone`)
//!   that collapses across the 64-bit WGS84 ECEF terrain, swallowing outer sectors into `InStormVoid`, dropping
//!   high-tier orbital supply pods, and forcing surviving squads into a final extraction showdown.

use glam::{DVec3, Vec3};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 7 Elemental Factions rooted in Seraphim Unbound lore aligned with C&C tactical warfare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TacticalFaction {
    HouseFlame,
    HouseStorm,
    HouseTide,
    HouseTerra,
    HouseGale,
    HouseRadiance,
    HouseShadow,
}

impl TacticalFaction {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::HouseFlame => "House Flame (Ignis)",
            Self::HouseStorm => "House Storm (Tempestas)",
            Self::HouseTide => "House Tide (Pelagic)",
            Self::HouseTerra => "House Terra (Lithos)",
            Self::HouseGale => "House Gale (Zephyr)",
            Self::HouseRadiance => "House Radiance (Sol)",
            Self::HouseShadow => "House Shadow (Umbra)",
        }
    }

    pub fn color_rgb(&self) -> [f32; 3] {
        match self {
            Self::HouseFlame => [1.0, 0.28, 0.12],
            Self::HouseStorm => [0.15, 0.85, 1.0],
            Self::HouseTide => [0.05, 0.45, 0.95],
            Self::HouseTerra => [0.75, 0.60, 0.25],
            Self::HouseGale => [0.35, 0.95, 0.65],
            Self::HouseRadiance => [1.0, 0.88, 0.35],
            Self::HouseShadow => [0.68, 0.25, 0.95],
        }
    }

    pub const ALL_HOUSES: [TacticalFaction; 7] = [
        Self::HouseStorm,
        Self::HouseFlame,
        Self::HouseTide,
        Self::HouseTerra,
        Self::HouseGale,
        Self::HouseRadiance,
        Self::HouseShadow,
    ];

    pub fn from_code(code: u32) -> Self {
        match code % 7 {
            0 => Self::HouseStorm,
            1 => Self::HouseFlame,
            2 => Self::HouseTide,
            3 => Self::HouseTerra,
            4 => Self::HouseGale,
            5 => Self::HouseRadiance,
            _ => Self::HouseShadow,
        }
    }

    pub fn code(&self) -> u32 {
        match self {
            Self::HouseStorm => 0,
            Self::HouseFlame => 1,
            Self::HouseTide => 2,
            Self::HouseTerra => 3,
            Self::HouseGale => 4,
            Self::HouseRadiance => 5,
            Self::HouseShadow => 6,
        }
    }
}

/// Dynamic Frontline Grid capture state (Frontlines: Fuel of War mechanism).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FrontlineSectorStatus {
    Uncontested(TacticalFaction),
    Contested {
        progress_pct: f32,
        attacking_faction: TacticalFaction,
        defending_faction: TacticalFaction,
    },
    Neutral,
    InStormVoid,
}

/// Strategic Control Point on the planetary battlefield.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontlineSectorPoint {
    pub sector_id: Uuid,
    pub code: String,
    pub name: String,
    pub ecef_position: DVec3,
    pub local_pos: Vec3,
    pub capture_radius_meters: f32,
    pub status: FrontlineSectorStatus,
    pub fuel_generation_rate_per_sec: f32,
    pub ticket_bleed_rate: f32,
    /// Indices of connected sectors in the Frontline chain.
    pub linked_sector_indices: Vec<usize>,
    /// Remaining crude fuel reserve in this deposit for C&C Harvesters.
    pub fuel_deposit_reserve: f32,
}

/// C&C Tactical Structure Types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TacticalBuildingType {
    ConstructionYard,
    PowerPlant,
    FuelRefinery,
    WarFactory,
    Airfield,
    Barracks,
    DefenseTurretPDC,
    IonCannonBeacon,
    ObeliskOfRadiance,
}

impl TacticalBuildingType {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::ConstructionYard => "MCV Construction Yard",
            Self::PowerPlant => "Fusion Power Reactor",
            Self::FuelRefinery => "Tiberium-Fuel Refinery",
            Self::WarFactory => "Heavy War Factory",
            Self::Airfield => "VTOL Orbit Pad",
            Self::Barracks => "Paladin Infantry Barracks",
            Self::DefenseTurretPDC => "Vulcan Point-Defense Turret",
            Self::IonCannonBeacon => "Orbital Ion Uplink",
            Self::ObeliskOfRadiance => "Obelisk of Radiance Laser",
        }
    }

    pub fn fuel_cost(&self) -> f32 {
        match self {
            Self::ConstructionYard => 2500.0,
            Self::PowerPlant => 300.0,
            Self::FuelRefinery => 1200.0,
            Self::WarFactory => 1500.0,
            Self::Airfield => 1400.0,
            Self::Barracks => 400.0,
            Self::DefenseTurretPDC => 550.0,
            Self::ObeliskOfRadiance => 1350.0,
            Self::IonCannonBeacon => 3000.0,
        }
    }

    pub fn power_delta(&self) -> (f32, f32) {
        // Returns (power_generated, power_consumed)
        match self {
            Self::ConstructionYard => (50.0, 10.0),
            Self::PowerPlant => (120.0, 0.0),
            Self::FuelRefinery => (0.0, 30.0),
            Self::WarFactory => (0.0, 45.0),
            Self::Airfield => (0.0, 40.0),
            Self::Barracks => (0.0, 15.0),
            Self::DefenseTurretPDC => (0.0, 25.0),
            Self::ObeliskOfRadiance => (0.0, 85.0),
            Self::IonCannonBeacon => (0.0, 150.0),
        }
    }

    pub fn max_health(&self) -> f32 {
        match self {
            Self::ConstructionYard => 4000.0,
            Self::PowerPlant => 950.0,
            Self::FuelRefinery => 1800.0,
            Self::WarFactory => 2400.0,
            Self::Airfield => 1600.0,
            Self::Barracks => 1100.0,
            Self::DefenseTurretPDC => 850.0,
            Self::ObeliskOfRadiance => 1500.0,
            Self::IonCannonBeacon => 2800.0,
        }
    }
}

/// C&C Tactical Unit Types, Spaceships & Frontlines: Fuel of War Combat Drones
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TacticalUnitType {
    JulianAssaultMech,
    HarvesterRefineryRover,
    HeavyTankPaladin,
    TacticalRocketBattery,
    FrontlineCombatDroneUAV,
    EmpStrikeDrone,
    MicroGunshipHelo,
    SaboteurSpecialForces,
    NautilusOrbitalDart,
    KuroshioTitanHauler,
}

impl TacticalUnitType {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::JulianAssaultMech => "Jules 'Seraph' Assault Mech",
            Self::HarvesterRefineryRover => "Armored Fuel Harvester",
            Self::HeavyTankPaladin => "Paladin Twin-Rail MBT",
            Self::TacticalRocketBattery => "MLRS Katyusha Salvo Truck",
            Self::FrontlineCombatDroneUAV => "AQM-Recon/Kamikaze UAV",
            Self::EmpStrikeDrone => "Frontline EMP Pocket Drone",
            Self::MicroGunshipHelo => "Orca VTOL Strike Gunship",
            Self::SaboteurSpecialForces => "Shadow Commando Saboteur",
            Self::NautilusOrbitalDart => "Nautilus Dart // High-Speed Orbital Scout",
            Self::KuroshioTitanHauler => "Kuroshio Titan // Heavy Industrial Hauler & Frigate",
        }
    }

    pub fn fuel_cost(&self) -> f32 {
        match self {
            Self::JulianAssaultMech => 1800.0,
            Self::HarvesterRefineryRover => 900.0,
            Self::HeavyTankPaladin => 1100.0,
            Self::TacticalRocketBattery => 950.0,
            Self::FrontlineCombatDroneUAV => 250.0,
            Self::EmpStrikeDrone => 320.0,
            Self::MicroGunshipHelo => 1250.0,
            Self::SaboteurSpecialForces => 600.0,
            Self::NautilusOrbitalDart => 1500.0,
            Self::KuroshioTitanHauler => 2400.0,
        }
    }

    pub fn max_health(&self) -> f32 {
        match self {
            Self::JulianAssaultMech => 1600.0,
            Self::HarvesterRefineryRover => 1400.0,
            Self::HeavyTankPaladin => 1150.0,
            Self::TacticalRocketBattery => 520.0,
            Self::FrontlineCombatDroneUAV => 180.0,
            Self::EmpStrikeDrone => 220.0,
            Self::MicroGunshipHelo => 720.0,
            Self::SaboteurSpecialForces => 340.0,
            Self::NautilusOrbitalDart => 1200.0,
            Self::KuroshioTitanHauler => 3800.0,
        }
    }

    pub fn move_speed_mps(&self) -> f32 {
        match self {
            Self::JulianAssaultMech => 22.0,
            Self::HarvesterRefineryRover => 11.0,
            Self::HeavyTankPaladin => 15.0,
            Self::TacticalRocketBattery => 14.0,
            Self::FrontlineCombatDroneUAV => 38.0,
            Self::EmpStrikeDrone => 32.0,
            Self::MicroGunshipHelo => 44.0,
            Self::SaboteurSpecialForces => 18.0,
            Self::NautilusOrbitalDart => 58.0,
            Self::KuroshioTitanHauler => 26.0,
        }
    }

    pub fn weapon_range_meters(&self) -> f32 {
        match self {
            Self::JulianAssaultMech => 110.0,
            Self::HarvesterRefineryRover => 25.0,
            Self::HeavyTankPaladin => 145.0,
            Self::TacticalRocketBattery => 260.0,
            Self::FrontlineCombatDroneUAV => 75.0,
            Self::EmpStrikeDrone => 45.0,
            Self::MicroGunshipHelo => 165.0,
            Self::SaboteurSpecialForces => 65.0,
            Self::NautilusOrbitalDart => 210.0,
            Self::KuroshioTitanHauler => 280.0,
        }
    }

    pub fn weapon_dps(&self) -> f32 {
        match self {
            Self::JulianAssaultMech => 145.0,
            Self::HarvesterRefineryRover => 15.0,
            Self::HeavyTankPaladin => 95.0,
            Self::TacticalRocketBattery => 130.0,
            Self::FrontlineCombatDroneUAV => 65.0,
            Self::EmpStrikeDrone => 55.0,
            Self::MicroGunshipHelo => 110.0,
            Self::SaboteurSpecialForces => 85.0,
            Self::NautilusOrbitalDart => 160.0,
            Self::KuroshioTitanHauler => 220.0,
        }
    }
}

/// Tactical Base Structure instance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacticalBuilding {
    pub id: Uuid,
    pub building_type: TacticalBuildingType,
    pub faction: TacticalFaction,
    pub position: Vec3,
    pub health: f32,
    pub max_health: f32,
    pub power_consumed: f32,
    pub power_generated: f32,
    pub construction_progress_pct: f32,
    pub attack_cooldown: f32,
}

/// Active Tactical Unit / Combat Drone on the 3D field
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacticalUnit {
    pub id: Uuid,
    pub unit_type: TacticalUnitType,
    pub faction: TacticalFaction,
    pub position: Vec3,
    pub velocity: Vec3,
    pub heading_rad: f32,
    pub health: f32,
    pub max_health: f32,
    pub target_position: Option<Vec3>,
    pub target_entity_id: Option<Uuid>,
    pub is_selected: bool,
    /// Fuel carried by Harvester rovers (0..=400).
    pub harvested_fuel_cargo: f32,
    /// EMP disabled timer (from Frontline EMP drones).
    pub emp_disabled_timer: f32,
}

/// Ballistic shell, railgun slug, MLRS rocket, or Ion Cannon beam
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BallisticTracer {
    pub start: Vec3,
    pub end: Vec3,
    pub color: [f32; 4],
    pub ttl: f32,
    pub is_superweapon_beam: bool,
}

/// Battle Royale Orbital Supply Drop Pod
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrbitalSupplyDrop {
    pub id: Uuid,
    pub position: Vec3,
    pub altitude_meters: f32,
    pub fuel_bonus: f32,
    pub ticket_bonus: i32,
    pub claimed: bool,
}

/// Open-World Nautilus Theater Perimeter (No shrinking area limit).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BattleRoyaleStormZone {
    pub center_ecef: DVec3,
    pub local_center: Vec3,
    pub current_radius_meters: f32,
    pub target_radius_meters: f32,
    pub shrink_speed_meters_per_sec: f32,
    pub dps_outside_ring: f32,
    pub is_collapsing: bool,
    pub phase: u32,
    pub phase_countdown_sec: f32,
}

impl BattleRoyaleStormZone {
    pub fn new(center_ecef: DVec3, initial_radius_meters: f32) -> Self {
        Self {
            center_ecef,
            local_center: Vec3::ZERO,
            current_radius_meters: initial_radius_meters.max(10_000.0),
            target_radius_meters: initial_radius_meters.max(10_000.0),
            shrink_speed_meters_per_sec: 0.0,
            dps_outside_ring: 0.0,
            is_collapsing: false,
            phase: 1,
            phase_countdown_sec: 0.0,
        }
    }

    pub fn update(&mut self, _dt_seconds: f32) {
        // Area limit over time removed: full Nautilus open-world theater remains permanently unlocked.
    }

    pub fn trigger_next_phase(&mut self, _new_target_radius: f32, _shrink_speed: f32, _dps: f32) {}

    pub fn is_local_position_safe(&self, _pos: Vec3) -> bool {
        true
    }
}

/// The Four Primordial Elemental Titans (Gaia/Lithos, Oceanus/Hydros, Prometheus/Pyros, Astraeus/Stratos)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TitanBossType {
    LithosEarth,
    HydrosWater,
    PyrosFire,
    StratosWind,
}

impl TitanBossType {
    pub fn name(&self) -> &'static str {
        match self {
            Self::LithosEarth => "Gaia / Lithos (Earth Primordial)",
            Self::HydrosWater => "Oceanus / Hydros (Water Primordial)",
            Self::PyrosFire => "Prometheus / Pyros (Fire Primordial)",
            Self::StratosWind => "Astraeus / Stratos (Wind Primordial)",
        }
    }

    pub fn max_health(&self) -> f32 {
        match self {
            Self::LithosEarth => 14_000.0,
            Self::HydrosWater => 11_500.0,
            Self::PyrosFire => 12_000.0,
            Self::StratosWind => 9_800.0,
        }
    }

    pub fn weapon_range(&self) -> f32 {
        match self {
            Self::LithosEarth => 75.0,
            Self::HydrosWater => 110.0,
            Self::PyrosFire => 95.0,
            Self::StratosWind => 135.0,
        }
    }

    pub fn attack_dps(&self) -> f32 {
        match self {
            Self::LithosEarth => 180.0,
            Self::HydrosWater => 140.0,
            Self::PyrosFire => 210.0,
            Self::StratosWind => 160.0,
        }
    }

    pub fn speed_mps(&self) -> f32 {
        match self {
            Self::LithosEarth => 6.5,
            Self::HydrosWater => 9.0,
            Self::PyrosFire => 8.0,
            Self::StratosWind => 12.0,
        }
    }
}

/// Colossal Roaming Primordial Elemental Titan Boss
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementalTitan {
    pub id: Uuid,
    pub titan_type: TitanBossType,
    pub position: Vec3,
    pub velocity: Vec3,
    pub heading_rad: f32,
    pub health: f32,
    pub max_health: f32,
    pub target_sector_index: usize,
    pub attack_cooldown: f32,
    pub rage_mode: bool,
}

/// Live Commander Peer onboarded via Kuroshio Gyre Sonar Relay (`gyre:sonar:tactical`)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectedPlayerCommander {
    pub player_id: Uuid,
    pub did: String,
    pub callsign: String,
    pub faction: TacticalFaction,
    pub node_tier: String,
    pub hero_unit_id: Uuid,
    pub drop_position: Vec3,
    pub joined_at_sec: f32,
}

/// Frontline Fuel of War Ticket & Fuel Reservoir (Unbounded Squads across all 7 Elemental Houses)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactionWarState {
    pub faction: TacticalFaction,
    pub fuel_stockpile: f32,
    pub power_available: f32,
    pub power_used: f32,
    pub respawn_tickets: i32,
    pub active_harvesters: u32,
    pub frontline_sectors_held: u32,
    pub ion_cannon_cooldown_sec: f32,
    pub active_squads: u32,
}

impl FactionWarState {
    pub fn new(faction: TacticalFaction) -> Self {
        Self {
            faction,
            fuel_stockpile: 2400.0,
            power_available: 170.0,
            power_used: 40.0,
            respawn_tickets: 600,
            active_harvesters: 1,
            frontline_sectors_held: 1,
            ion_cannon_cooldown_sec: 15.0,
            active_squads: 1,
        }
    }

    pub fn is_low_power(&self) -> bool {
        self.power_used > self.power_available
    }
}

const RECOVERY_SECONDS: f32 = 60.0;
const RECOVERY_DRONES: u32 = 3;
const RECOVERY_ALLIES: u32 = 2;
const RECLAIM_SECTOR: &str = "SEC-ALPHA";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryPhase {
    Hospital,
    Reclaiming,
    Reclaimed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignRecovery {
    pub phase: RecoveryPhase,
    pub location: String,
    pub treatment_remaining: f32,
    pub drones: u32,
    pub allies: u32,
    pub drones_required: u32,
    pub allies_required: u32,
    pub target_sector: String,
    survivors: Vec<TacticalUnit>,
    drone_ids: Vec<Uuid>,
}

/// Complete Frontline Tactical Battle Royale Match Session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontlineTacticalMatch {
    pub match_id: Uuid,
    pub player_faction: TacticalFaction,
    pub storm_zone: BattleRoyaleStormZone,
    pub sectors: Vec<FrontlineSectorPoint>,
    pub buildings: Vec<TacticalBuilding>,
    pub units: Vec<TacticalUnit>,
    pub titans: Vec<ElementalTitan>,
    pub tracers: Vec<BallisticTracer>,
    pub supply_drops: Vec<OrbitalSupplyDrop>,
    pub factions: Vec<FactionWarState>,
    pub connected_commanders: Vec<ConnectedPlayerCommander>,
    pub match_elapsed_seconds: f32,
    pub frontline_boundary_z: f32,
    pub combat_log: Vec<String>,
    #[serde(default)]
    pub recovery: Option<CampaignRecovery>,
    #[serde(default)]
    player_base_destroyed: bool,
    ai_spawn_timer: f32,
    supply_drop_timer: f32,
}

impl FrontlineTacticalMatch {
    pub fn new(center_ecef: DVec3) -> Self {
        let player_faction = TacticalFaction::HouseStorm;
        // All 7 Elemental Houses active on the playing field with no squad limit
        let factions = TacticalFaction::ALL_HOUSES
            .iter()
            .copied()
            .map(FactionWarState::new)
            .collect();

        // 12-Sector Global Planetary Territory Chain spanning North, South, East, West and Center
        let sectors = vec![
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-ALPHA".to_string(),
                name: "Alpha Southern Command HQ".to_string(),
                ecef_position: center_ecef + DVec3::new(0.0, 0.0, -360.0),
                local_pos: Vec3::new(-40.0, 0.0, -340.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseStorm),
                fuel_generation_rate_per_sec: 25.0,
                ticket_bleed_rate: 1.0,
                linked_sector_indices: vec![1, 5],
                fuel_deposit_reserve: 18000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-BRAVO".to_string(),
                name: "Bravo Tiberium Refinery".to_string(),
                ecef_position: center_ecef + DVec3::new(-110.0, 0.0, -180.0),
                local_pos: Vec3::new(-120.0, 0.0, -180.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseStorm),
                fuel_generation_rate_per_sec: 35.0,
                ticket_bleed_rate: 1.5,
                linked_sector_indices: vec![0, 2, 6],
                fuel_deposit_reserve: 22000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-CHARLIE".to_string(),
                name: "Charlie Central Citadel Spire".to_string(),
                ecef_position: center_ecef,
                local_pos: Vec3::new(0.0, 0.0, 0.0),
                capture_radius_meters: 68.0,
                status: FrontlineSectorStatus::Contested {
                    progress_pct: 50.0,
                    attacking_faction: TacticalFaction::HouseStorm,
                    defending_faction: TacticalFaction::HouseFlame,
                },
                fuel_generation_rate_per_sec: 60.0,
                ticket_bleed_rate: 3.0,
                linked_sector_indices: vec![1, 3, 7, 8],
                fuel_deposit_reserve: 35000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-DELTA".to_string(),
                name: "Delta Orbital Radar Array".to_string(),
                ecef_position: center_ecef + DVec3::new(110.0, 0.0, 180.0),
                local_pos: Vec3::new(120.0, 0.0, 180.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseFlame),
                fuel_generation_rate_per_sec: 35.0,
                ticket_bleed_rate: 1.5,
                linked_sector_indices: vec![2, 4, 9],
                fuel_deposit_reserve: 22000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-ECHO".to_string(),
                name: "Echo Northern Citadel".to_string(),
                ecef_position: center_ecef + DVec3::new(40.0, 0.0, 360.0),
                local_pos: Vec3::new(40.0, 0.0, 340.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseFlame),
                fuel_generation_rate_per_sec: 25.0,
                ticket_bleed_rate: 1.0,
                linked_sector_indices: vec![3, 10],
                fuel_deposit_reserve: 18000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-FOXTROT".to_string(),
                name: "Foxtrot Eastern Bastion (House Terra)".to_string(),
                ecef_position: center_ecef + DVec3::new(260.0, 0.0, -120.0),
                local_pos: Vec3::new(260.0, 0.0, -120.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseTerra),
                fuel_generation_rate_per_sec: 30.0,
                ticket_bleed_rate: 1.2,
                linked_sector_indices: vec![0, 7],
                fuel_deposit_reserve: 20000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-GOLF".to_string(),
                name: "Golf Western Ocean Depths (House Tide)".to_string(),
                ecef_position: center_ecef + DVec3::new(-260.0, 0.0, -120.0),
                local_pos: Vec3::new(-260.0, 0.0, -120.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseTide),
                fuel_generation_rate_per_sec: 30.0,
                ticket_bleed_rate: 1.2,
                linked_sector_indices: vec![1, 8],
                fuel_deposit_reserve: 20000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-HOTEL".to_string(),
                name: "Hotel Eastern Tiberium Fields".to_string(),
                ecef_position: center_ecef + DVec3::new(240.0, 0.0, 80.0),
                local_pos: Vec3::new(240.0, 0.0, 80.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Contested {
                    progress_pct: 40.0,
                    attacking_faction: TacticalFaction::HouseTerra,
                    defending_faction: TacticalFaction::HouseStorm,
                },
                fuel_generation_rate_per_sec: 40.0,
                ticket_bleed_rate: 2.0,
                linked_sector_indices: vec![2, 5, 9],
                fuel_deposit_reserve: 28000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-INDIA".to_string(),
                name: "India Western Gale Ridge (House Gale)".to_string(),
                ecef_position: center_ecef + DVec3::new(-240.0, 0.0, 80.0),
                local_pos: Vec3::new(-240.0, 0.0, 80.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseGale),
                fuel_generation_rate_per_sec: 35.0,
                ticket_bleed_rate: 1.5,
                linked_sector_indices: vec![2, 6, 11],
                fuel_deposit_reserve: 24000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-JULIETT".to_string(),
                name: "Juliett Northern Radiance Spire (House Sol)".to_string(),
                ecef_position: center_ecef + DVec3::new(180.0, 0.0, 260.0),
                local_pos: Vec3::new(180.0, 0.0, 260.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseRadiance),
                fuel_generation_rate_per_sec: 30.0,
                ticket_bleed_rate: 1.2,
                linked_sector_indices: vec![3, 7, 4],
                fuel_deposit_reserve: 20000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-KILO".to_string(),
                name: "Kilo Northwestern Shadow Redoubt".to_string(),
                ecef_position: center_ecef + DVec3::new(-160.0, 0.0, 310.0),
                local_pos: Vec3::new(-160.0, 0.0, 310.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseShadow),
                fuel_generation_rate_per_sec: 30.0,
                ticket_bleed_rate: 1.2,
                linked_sector_indices: vec![4, 11],
                fuel_deposit_reserve: 20000.0,
            },
            FrontlineSectorPoint {
                sector_id: Uuid::new_v4(),
                code: "SEC-LIMA".to_string(),
                name: "Lima South-Western Fuel Reserve".to_string(),
                ecef_position: center_ecef + DVec3::new(-180.0, 0.0, -280.0),
                local_pos: Vec3::new(-180.0, 0.0, -280.0),
                capture_radius_meters: 55.0,
                status: FrontlineSectorStatus::Uncontested(TacticalFaction::HouseStorm),
                fuel_generation_rate_per_sec: 35.0,
                ticket_bleed_rate: 1.5,
                linked_sector_indices: vec![0, 6, 8],
                fuel_deposit_reserve: 25000.0,
            },
        ];

        let mut match_state = Self {
            match_id: Uuid::new_v4(),
            player_faction,
            storm_zone: BattleRoyaleStormZone::new(center_ecef, 680.0),
            sectors,
            buildings: Vec::new(),
            units: Vec::new(),
            titans: Vec::new(),
            tracers: Vec::new(),
            supply_drops: Vec::new(),
            factions,
            connected_commanders: Vec::new(),
            match_elapsed_seconds: 0.0,
            frontline_boundary_z: 0.0,
            combat_log: vec![
                "[KUROSHIO SONAR // gyre:sonar:tactical] Operation Black Gyre live. Push SEC-CHARLIE.".to_string(),
                "[SIREN FREQUENCY // siren:frequency:guardians-creed] Theater audio & Sabine RT60 spatial relay online.".to_string(),
                "[NAUTILUS ECEF // did:atlantis] Unbounded 7-House Tactical Theater active (0m-500m Local Lock).".to_string(),
                "[TITAN SURGE] Primordial Titans (Lithos, Hydros, Pyros, Stratos) roaming planetary sectors!".to_string(),
            ],
            ai_spawn_timer: 8.0,
            supply_drop_timer: 18.0,
            recovery: None,
            player_base_destroyed: false,
        };

        match_state.seed_initial_bases_and_squads();
        match_state.seed_primordial_titans();
        match_state
    }

    fn seed_initial_bases_and_squads(&mut self) {
        // Player Base (House Storm - South)
        self.spawn_building_internal(
            TacticalBuildingType::ConstructionYard,
            TacticalFaction::HouseStorm,
            Vec3::new(-40.0, 0.0, -310.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::PowerPlant,
            TacticalFaction::HouseStorm,
            Vec3::new(-95.0, 0.0, -305.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::PowerPlant,
            TacticalFaction::HouseStorm,
            Vec3::new(-70.0, 0.0, -305.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::FuelRefinery,
            TacticalFaction::HouseStorm,
            Vec3::new(-125.0, 0.0, -210.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::WarFactory,
            TacticalFaction::HouseStorm,
            Vec3::new(15.0, 0.0, -280.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::DefenseTurretPDC,
            TacticalFaction::HouseStorm,
            Vec3::new(-25.0, 0.0, -110.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::IonCannonBeacon,
            TacticalFaction::HouseStorm,
            Vec3::new(-80.0, 0.0, -355.0),
        );

        // Player Starting Strike Force (Julian "Jules" Vance Mech + Paladin Tanks + Harvester + Drones)
        self.spawn_unit_internal(
            TacticalUnitType::JulianAssaultMech,
            TacticalFaction::HouseStorm,
            Vec3::new(0.0, 0.0, -75.0),
            Some(Vec3::new(0.0, 0.0, -10.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::HarvesterRefineryRover,
            TacticalFaction::HouseStorm,
            Vec3::new(-115.0, 0.0, -185.0),
            Some(Vec3::new(-110.0, 0.0, -160.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::HeavyTankPaladin,
            TacticalFaction::HouseStorm,
            Vec3::new(-35.0, 0.0, -85.0),
            Some(Vec3::new(-20.0, 0.0, -5.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::HeavyTankPaladin,
            TacticalFaction::HouseStorm,
            Vec3::new(35.0, 0.0, -85.0),
            Some(Vec3::new(20.0, 0.0, -5.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::TacticalRocketBattery,
            TacticalFaction::HouseStorm,
            Vec3::new(-15.0, 0.0, -125.0),
            Some(Vec3::new(-10.0, 0.0, -55.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::FrontlineCombatDroneUAV,
            TacticalFaction::HouseStorm,
            Vec3::new(10.0, 18.0, -45.0),
            Some(Vec3::new(0.0, 18.0, 15.0)),
        );

        // Enemy Base (House Flame - North)
        self.spawn_building_internal(
            TacticalBuildingType::ConstructionYard,
            TacticalFaction::HouseFlame,
            Vec3::new(35.0, 0.0, 310.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::PowerPlant,
            TacticalFaction::HouseFlame,
            Vec3::new(90.0, 0.0, 300.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::FuelRefinery,
            TacticalFaction::HouseFlame,
            Vec3::new(115.0, 0.0, 200.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::WarFactory,
            TacticalFaction::HouseFlame,
            Vec3::new(-20.0, 0.0, 275.0),
        );
        self.spawn_building_internal(
            TacticalBuildingType::ObeliskOfRadiance,
            TacticalFaction::HouseFlame,
            Vec3::new(25.0, 0.0, 115.0),
        );

        // Enemy Starting Force
        self.spawn_unit_internal(
            TacticalUnitType::HeavyTankPaladin,
            TacticalFaction::HouseFlame,
            Vec3::new(-25.0, 0.0, 75.0),
            Some(Vec3::new(-15.0, 0.0, 10.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::HeavyTankPaladin,
            TacticalFaction::HouseFlame,
            Vec3::new(30.0, 0.0, 70.0),
            Some(Vec3::new(15.0, 0.0, 10.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::TacticalRocketBattery,
            TacticalFaction::HouseFlame,
            Vec3::new(0.0, 0.0, 120.0),
            Some(Vec3::new(0.0, 0.0, 50.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::HarvesterRefineryRover,
            TacticalFaction::HouseFlame,
            Vec3::new(105.0, 0.0, 180.0),
            Some(Vec3::new(105.0, 0.0, 165.0)),
        );

        // Seed initial connected commanders across the 7 Elemental Houses via Kuroshio Gyre Sonar Relay
        self.onboard_player_orbital_drop(
            "did:atlantis:8f4e2a91c0b3d7e5112233445566778899aabbccddeeff001122334455667701".to_string(),
            "JULES-SERAPH-01".to_string(),
            TacticalFaction::HouseStorm,
            "Pearl-Enclave-Tier-1".to_string(),
        );
        self.onboard_player_orbital_drop(
            "did:atlantis:7c9d1b44e8a2f009554433221100ffeeddccbbaa99887766554433221100aa02".to_string(),
            "IGNIS-VALKYRIE-02".to_string(),
            TacticalFaction::HouseFlame,
            "Kuroshio-Relay-Tier-1".to_string(),
        );
        self.onboard_player_orbital_drop(
            "did:atlantis:3a6b9c12d4e8f701aabbccddeeff00112233445566778899aabbccddeeff0003".to_string(),
            "PELAGIC-TRIDENT-03".to_string(),
            TacticalFaction::HouseTide,
            "Kuroshio-Relay-Tier-1".to_string(),
        );
    }

    /// Spawns the Four Primordial Elemental Titans (Gaia/Lithos, Oceanus/Hydros, Prometheus/Pyros, Astraeus/Stratos)
    /// distributed around the entire planetary globe perimeter.
    pub fn seed_primordial_titans(&mut self) {
        let titan_configs = [
            (TitanBossType::LithosEarth, Vec3::new(260.0, 0.0, -120.0), 5), // Roams near Foxtrot (East)
            (TitanBossType::HydrosWater, Vec3::new(-260.0, 0.0, -120.0), 6), // Roams near Golf (West Ocean)
            (TitanBossType::PyrosFire, Vec3::new(240.0, 0.0, 80.0), 7),     // Roams near Hotel (North-East)
            (TitanBossType::StratosWind, Vec3::new(-240.0, 18.0, 80.0), 8),  // Roams near India (North-West)
        ];

        for (titan_type, pos, target_sector) in titan_configs {
            let max_hp = titan_type.max_health();
            self.titans.push(ElementalTitan {
                id: Uuid::new_v4(),
                titan_type,
                position: pos,
                velocity: Vec3::ZERO,
                heading_rad: 0.0,
                health: max_hp,
                max_health: max_hp,
                target_sector_index: target_sector % self.sectors.len().max(1),
                attack_cooldown: 0.0,
                rage_mode: false,
            });
        }
    }

    /// Onboards a new player/commander peer (`did:atlantis:`) via the Kuroshio Gyre Sonar Relay
    /// (`gyre:sonar:tactical`), orbital-dropping a Hero Mech + Escort Strike Squad for any of the
    /// 7 Elemental Houses with no squad/player cap.
    pub fn onboard_player_orbital_drop(
        &mut self,
        did: String,
        callsign: String,
        faction: TacticalFaction,
        node_tier: String,
    ) -> ConnectedPlayerCommander {
        let idx = self.connected_commanders.len();
        let angle = (idx as f32) * 1.15;
        let radius = 85.0 + ((idx % 4) as f32) * 32.0;
        let base_z = match faction {
            TacticalFaction::HouseStorm
            | TacticalFaction::HouseTide
            | TacticalFaction::HouseGale
            | TacticalFaction::HouseRadiance => -165.0 + angle.sin() * 55.0,
            _ => 165.0 + angle.cos() * 55.0,
        };
        let drop_pos = Vec3::new(angle.cos() * radius, 0.0, base_z);
        let rally_target = Vec3::new(
            (angle.sin() * 45.0).clamp(-90.0, 90.0),
            0.0,
            self.frontline_boundary_z,
        );

        // Orbital drop Hero Mech + Paladin MBT + Recon Drone escort squad
        let hero_unit_id = self.spawn_unit_internal(
            TacticalUnitType::JulianAssaultMech,
            faction,
            drop_pos,
            Some(rally_target),
        );
        self.spawn_unit_internal(
            TacticalUnitType::HeavyTankPaladin,
            faction,
            drop_pos + Vec3::new(14.0, 0.0, -10.0),
            Some(rally_target + Vec3::new(12.0, 0.0, 0.0)),
        );
        self.spawn_unit_internal(
            TacticalUnitType::FrontlineCombatDroneUAV,
            faction,
            drop_pos + Vec3::new(-12.0, 18.0, 8.0),
            Some(Vec3::new(rally_target.x, 18.0, rally_target.z)),
        );

        // Orbital insertion beam visual tracer
        let col = faction.color_rgb();
        self.tracers.push(BallisticTracer {
            start: Vec3::new(drop_pos.x, 420.0, drop_pos.z),
            end: drop_pos,
            color: [col[0], col[1], col[2], 1.0],
            ttl: 1.8,
            is_superweapon_beam: true,
        });

        if let Some(f_state) = self.factions.iter_mut().find(|f| f.faction == faction) {
            f_state.active_squads += 1;
            f_state.fuel_stockpile += 600.0;
            f_state.respawn_tickets += 100;
        }

        let commander = ConnectedPlayerCommander {
            player_id: Uuid::new_v4(),
            did: did.clone(),
            callsign: callsign.clone(),
            faction,
            node_tier,
            hero_unit_id,
            drop_position: drop_pos,
            joined_at_sec: self.match_elapsed_seconds,
        };
        self.connected_commanders.push(commander.clone());
        self.recalculate_power_grid();
        self.push_log(format!(
            "[GYRE SONAR ONBOARD // gyre:sonar:tactical] {} ({}) orbital-dropped into ({:.0}, {:.0}) [{}]",
            callsign,
            faction.display_name(),
            drop_pos.x,
            drop_pos.z,
            &did[..did.len().min(22)]
        ));
        commander
    }

    fn spawn_building_internal(
        &mut self,
        building_type: TacticalBuildingType,
        faction: TacticalFaction,
        position: Vec3,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let (gen, con) = building_type.power_delta();
        let max_hp = building_type.max_health();
        self.buildings.push(TacticalBuilding {
            id,
            building_type,
            faction,
            position,
            health: max_hp,
            max_health: max_hp,
            power_consumed: con,
            power_generated: gen,
            construction_progress_pct: 100.0,
            attack_cooldown: 0.0,
        });
        self.recalculate_power_grid();
        id
    }

    fn spawn_unit_internal(
        &mut self,
        unit_type: TacticalUnitType,
        faction: TacticalFaction,
        position: Vec3,
        target_position: Option<Vec3>,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let max_hp = unit_type.max_health();
        let is_air = matches!(
            unit_type,
            TacticalUnitType::FrontlineCombatDroneUAV
                | TacticalUnitType::EmpStrikeDrone
                | TacticalUnitType::MicroGunshipHelo
                | TacticalUnitType::NautilusOrbitalDart
                | TacticalUnitType::KuroshioTitanHauler
        );
        let mut pos = position;
        if is_air && pos.y < 14.0 {
            pos.y = if unit_type == TacticalUnitType::KuroshioTitanHauler {
                36.0
            } else if unit_type == TacticalUnitType::NautilusOrbitalDart {
                28.0
            } else {
                18.0
            };
        }
        self.units.push(TacticalUnit {
            id,
            unit_type,
            faction,
            position: pos,
            velocity: Vec3::ZERO,
            heading_rad: if faction == TacticalFaction::HouseStorm {
                0.0
            } else {
                std::f32::consts::PI
            },
            health: max_hp,
            max_health: max_hp,
            target_position,
            target_entity_id: None,
            is_selected: faction == TacticalFaction::HouseStorm
                && unit_type == TacticalUnitType::JulianAssaultMech,
            harvested_fuel_cargo: 0.0,
            emp_disabled_timer: 0.0,
        });
        id
    }

    pub fn recalculate_power_grid(&mut self) {
        for f_state in &mut self.factions {
            let mut gen = 50.0;
            let mut used = 0.0;
            let mut harvesters = 0;
            for b in &self.buildings {
                if b.faction == f_state.faction && b.health > 0.0 {
                    gen += b.power_generated;
                    used += b.power_consumed;
                }
            }
            for u in &self.units {
                if u.faction == f_state.faction
                    && u.health > 0.0
                    && u.unit_type == TacticalUnitType::HarvesterRefineryRover
                {
                    harvesters += 1;
                }
            }
            f_state.power_available = gen;
            f_state.power_used = used;
            f_state.active_harvesters = harvesters;
        }
    }

    /// Player C&C Build Structure command at world position `(x, z)`.
    pub fn construct_building(
        &mut self,
        building_type: TacticalBuildingType,
        world_x: f32,
        world_z: f32,
    ) -> Result<Uuid, String> {
        if self.recovery.as_ref().is_some_and(|r| r.phase != RecoveryPhase::Reclaimed) {
            return Err("Reclaim Alpha before rebuilding field structures".into());
        }
        let cost = building_type.fuel_cost();
        let f_idx = self
            .factions
            .iter()
            .position(|f| f.faction == self.player_faction)
            .unwrap_or(0);

        if self.factions[f_idx].fuel_stockpile < cost {
            return Err(format!(
                "Insufficient Fuel: need {:.0}, have {:.0}",
                cost, self.factions[f_idx].fuel_stockpile
            ));
        }

        self.factions[f_idx].fuel_stockpile -= cost;
        let pos = Vec3::new(world_x, 0.0, world_z);
        let id = self.spawn_building_internal(building_type, self.player_faction, pos);
        self.player_base_destroyed = false;
        self.push_log(format!(
            "[C&C CONYARD] Constructed {} at ({:.0}, {:.0})",
            building_type.display_name(),
            world_x,
            world_z
        ));
        Ok(id)
    }

    /// Player C&C War Factory / Barracks / Drone Uplink production command.
    pub fn produce_unit(&mut self, unit_type: TacticalUnitType) -> Result<Uuid, String> {
        if self.in_hospital() {
            return self.prepare_hospital_reinforcement(unit_type);
        }
        let cost = unit_type.fuel_cost();
        let f_idx = self
            .factions
            .iter()
            .position(|f| f.faction == self.player_faction)
            .unwrap_or(0);

        if self.factions[f_idx].fuel_stockpile < cost {
            return Err(format!(
                "Insufficient Fuel for {}: need {:.0}",
                unit_type.display_name(),
                cost
            ));
        }

        self.factions[f_idx].fuel_stockpile -= cost;

        // Find player's WarFactory or ConYard as spawn origin
        let spawn_origin = self
            .buildings
            .iter()
            .find(|b| {
                b.faction == self.player_faction
                    && matches!(
                        b.building_type,
                        TacticalBuildingType::WarFactory | TacticalBuildingType::ConstructionYard
                    )
            })
            .map(|b| b.position + Vec3::new(0.0, 0.0, 28.0))
            .unwrap_or(Vec3::new(0.0, 0.0, -240.0));

        // Rally toward the active frontline boundary
        let offset_x = ((self.units.len() as f32 * 19.0) % 70.0) - 35.0;
        let rally_target = Vec3::new(offset_x, 0.0, self.frontline_boundary_z);
        let id = self.spawn_unit_internal(
            unit_type,
            self.player_faction,
            spawn_origin,
            Some(rally_target),
        );

        self.recalculate_power_grid();
        self.push_log(format!(
            "[WAR FACTORY] Deployed {} -> rallying to Frontline (z={:.0}m)",
            unit_type.display_name(),
            self.frontline_boundary_z
        ));
        Ok(id)
    }

    /// Issues a tactical move/attack-move order to all selected player units (or all combat units if none selected).
    pub fn issue_tactical_order(&mut self, world_x: f32, world_z: f32) -> usize {
        if self.in_hospital() {
            return self.launch_reclaim(world_x, world_z);
        }
        let any_selected = self
            .units
            .iter()
            .any(|u| u.faction == self.player_faction && u.is_selected);
        self.issue_matching_order(world_x, world_z, |u| !any_selected || u.is_selected)
    }

    pub fn issue_order_for_units(&mut self, ids: &[Uuid], world_x: f32, world_z: f32) -> usize {
        self.issue_matching_order(world_x, world_z, |u| u.health > 0.0 && ids.contains(&u.id))
    }

    fn issue_matching_order(&mut self, world_x: f32, world_z: f32, include: impl Fn(&TacticalUnit) -> bool) -> usize {
        if self.in_hospital() || !world_x.is_finite() || !world_z.is_finite() {
            return 0;
        }

        let mut count = 0;
        for u in &mut self.units {
            if u.faction == self.player_faction
                && u.unit_type != TacticalUnitType::HarvesterRefineryRover
                && include(u)
            {
                let formation_x = ((count % 4) as f32 - 1.5) * 14.0;
                let formation_z = ((count / 4) as f32) * -14.0;
                let y = if u.position.y > 5.0 { 18.0 } else { 0.0 };
                u.target_position = Some(Vec3::new(
                    world_x + formation_x,
                    y,
                    world_z + formation_z,
                ));
                count += 1;
            }
        }
        self.push_log(format!(
            "[TACTICAL ORDER] {} units advancing to sector ({:.0}, {:.0})",
            count, world_x, world_z
        ));
        count
    }

    /// Fires the C&C Orbital Ion Cannon superweapon at `(world_x, world_z)`.
    pub fn fire_orbital_ion_cannon(&mut self, world_x: f32, world_z: f32) -> Result<usize, String> {
        if self.in_hospital() {
            return Err("Field attacks are unavailable during hospital recovery".into());
        }
        let f_idx = self
            .factions
            .iter()
            .position(|f| f.faction == self.player_faction)
            .unwrap_or(0);

        if self.factions[f_idx].ion_cannon_cooldown_sec > 0.0 {
            return Err(format!(
                "Ion Cannon charging: {:.0}s remaining",
                self.factions[f_idx].ion_cannon_cooldown_sec
            ));
        }

        if self.factions[f_idx].is_low_power() {
            return Err("LOW POWER: Construct Fusion Power Reactors to bring Ion Uplink online".to_string());
        }

        self.factions[f_idx].ion_cannon_cooldown_sec = 45.0;
        let target = Vec3::new(world_x, 0.0, world_z);
        let blast_radius = 85.0;
        let mut hits = 0;

        for u in &mut self.units {
            if u.faction != self.player_faction {
                let d = Vec3::new(u.position.x - world_x, 0.0, u.position.z - world_z).length();
                if d <= blast_radius {
                    u.health -= 1400.0 * (1.0 - (d / blast_radius) * 0.5);
                    hits += 1;
                }
            }
        }
        for b in &mut self.buildings {
            if b.faction != self.player_faction {
                let d = Vec3::new(b.position.x - world_x, 0.0, b.position.z - world_z).length();
                if d <= blast_radius {
                    b.health -= 1800.0 * (1.0 - (d / blast_radius) * 0.4);
                    hits += 1;
                }
            }
        }

        self.tracers.push(BallisticTracer {
            start: Vec3::new(world_x, 450.0, world_z),
            end: target,
            color: [0.25, 0.92, 1.0, 1.0],
            ttl: 2.2,
            is_superweapon_beam: true,
        });

        self.units.retain(|u| u.health > 0.0);
        self.buildings.retain(|b| b.health > 0.0);
        self.recalculate_power_grid();

        self.push_log(format!(
            "[ORBITAL ION CANNON] Direct strike at ({:.0}, {:.0}) — {} enemy targets vaporized!",
            world_x, world_z, hits
        ));
        Ok(hits)
    }

    pub fn push_log(&mut self, entry: String) {
        self.combat_log.push(entry);
        if self.combat_log.len() > 8 {
            self.combat_log.remove(0);
        }
    }

    pub fn in_hospital(&self) -> bool {
        self.recovery.as_ref().is_some_and(|recovery| recovery.phase == RecoveryPhase::Hospital)
    }

    fn check_campaign_defeat(&mut self) {
        if !self.player_base_destroyed || self.in_hospital() || self.buildings.iter().any(|b| b.faction == self.player_faction && b.health > 0.0) {
            return;
        }
        if self.units.iter().any(|unit| {
            unit.faction == self.player_faction
                && unit.unit_type != TacticalUnitType::HarvesterRefineryRover
                && unit.health > unit.max_health * 0.25
        }) {
            return;
        }
        let mut survivors = Vec::new();
        self.units.retain_mut(|unit| {
            if unit.faction != self.player_faction {
                return true;
            }
            if unit.health > 0.0 {
                unit.target_position = None;
                unit.target_entity_id = None;
                unit.is_selected = false;
                survivors.push(unit.clone());
            }
            false
        });
        for sector in &mut self.sectors {
            if sector.code == RECLAIM_SECTOR
                && sector.status == FrontlineSectorStatus::Uncontested(self.player_faction)
            {
                sector.status = FrontlineSectorStatus::Neutral;
            }
        }
        self.recovery = Some(CampaignRecovery {
            phase: RecoveryPhase::Hospital,
            location: "Houston Medical District".into(),
            treatment_remaining: RECOVERY_SECONDS,
            drones: 0,
            allies: 0,
            drones_required: RECOVERY_DRONES,
            allies_required: RECOVERY_ALLIES,
            target_sector: RECLAIM_SECTOR.into(),
            survivors,
            drone_ids: Vec::new(),
        });
        self.push_log("[HOSPITAL] Houston Medical District. Stage 3 Recon UAVs. Allies join during treatment, then the team returns to Alpha.".into());
    }

    fn prepare_hospital_reinforcement(&mut self, unit_type: TacticalUnitType) -> Result<Uuid, String> {
        let recovery = self.recovery.as_mut().expect("hospital phase checked");
        if unit_type != TacticalUnitType::FrontlineCombatDroneUAV || recovery.drones >= RECOVERY_DRONES {
            return Err("Use Recon UAV production to stage up to 3 drones. Allies join during treatment.".into());
        }
        let id = Uuid::new_v4();
        recovery.drone_ids.push(id);
        recovery.drones += 1;
        let message = format!("[HOSPITAL] Staged {}/{} drones and {}/{} allies. The team departs once treatment is complete.",
            recovery.drones, RECOVERY_DRONES, recovery.allies, RECOVERY_ALLIES);
        self.push_log(message);
        Ok(id)
    }

    fn launch_reclaim(&mut self, x: f32, z: f32) -> usize {
        let Some(sector) = self.sectors.iter().find(|sector| sector.code == RECLAIM_SECTOR) else { return 0; };
        let target = sector.local_pos;
        if !x.is_finite() || !z.is_finite() || (x - target.x).hypot(z - target.z) > sector.capture_radius_meters {
            return 0;
        }
        let recovery = self.recovery.as_mut().expect("hospital phase checked");
        if recovery.treatment_remaining > 0.0 || recovery.drones < RECOVERY_DRONES || recovery.allies < RECOVERY_ALLIES {
            self.push_log("[HOSPITAL] Finish treatment and stage the full reclaim team before departure.".into());
            return 0;
        }
        recovery.phase = RecoveryPhase::Reclaiming;
        recovery.location = "Alpha reclaim expedition".into();
        let survivors = std::mem::take(&mut recovery.survivors);
        let drones = std::mem::take(&mut recovery.drone_ids);
        let origin = target + Vec3::new(0.0, 0.0, -80.0);
        let mut deployed = 0;
        for mut unit in survivors {
            unit.health = unit.max_health;
            unit.position = origin + Vec3::X * (deployed as f32 * 3.0);
            unit.velocity = Vec3::ZERO;
            unit.target_position = Some(target);
            self.units.push(unit);
            deployed += 1;
        }
        for id in drones {
            self.spawn_unit_internal(TacticalUnitType::FrontlineCombatDroneUAV, self.player_faction, origin + Vec3::X * (deployed as f32 * 3.0), Some(target));
            self.units.last_mut().expect("drone spawned").id = id;
            deployed += 1;
        }
        for _ in 0..RECOVERY_ALLIES {
            self.spawn_unit_internal(TacticalUnitType::SaboteurSpecialForces, self.player_faction, origin + Vec3::X * (deployed as f32 * 3.0), Some(target));
            deployed += 1;
        }
        self.push_log("[RECLAIM] Houston relief force deployed. Capture Alpha to reclaim the district.".into());
        deployed
    }

    /// Simulation step (60Hz deterministic tick): updates storm zone, harvester logistics,
    /// unit movement, frontline sector capture, turret/unit weapons, and ticket bleed.
    pub fn tick(&mut self, dt_seconds: f32) {
        self.tick_with_avatar(dt_seconds, None);
    }

    /// Counts the local House Storm avatar alongside the other units when contesting a sector.
    pub fn tick_with_avatar(&mut self, dt_seconds: f32, avatar_position: Option<Vec3>) {
        let dt = dt_seconds.clamp(0.001, 0.1);
        let avatar_position = if self.in_hospital() { None } else { avatar_position };
        if let Some(recovery) = self.recovery.as_mut().filter(|r| r.phase == RecoveryPhase::Hospital) {
            recovery.treatment_remaining = (recovery.treatment_remaining - dt).max(0.0);
            let volunteers = ((RECOVERY_SECONDS - recovery.treatment_remaining) / 20.0) as u32;
            recovery.allies = recovery.allies.max(volunteers.min(RECOVERY_ALLIES));
        }
        if self.in_hospital()
            && self.recovery.as_ref().is_some_and(|r| {
                r.treatment_remaining == 0.0
                    && r.drones == RECOVERY_DRONES
                    && r.allies == RECOVERY_ALLIES
            })
        {
            if let Some(target) = self.sectors.iter().find(|s| s.code == RECLAIM_SECTOR).map(|s| s.local_pos) {
                self.launch_reclaim(target.x, target.z);
            }
        }
        let previous_ticket_interval = (self.match_elapsed_seconds / 2.0).floor();
        self.match_elapsed_seconds += dt;
        let ticket_interval_elapsed =
            (self.match_elapsed_seconds / 2.0).floor() > previous_ticket_interval;
        self.storm_zone.update(dt);

        // 1. Update tracer lifetimes
        for t in &mut self.tracers {
            t.ttl -= dt;
        }
        self.tracers.retain(|t| t.ttl > 0.0);

        // 2. Cooldowns & passive sector fuel income
        for f in &mut self.factions {
            if f.ion_cannon_cooldown_sec > 0.0 {
                f.ion_cannon_cooldown_sec = (f.ion_cannon_cooldown_sec - dt).max(0.0);
            }
        }

        // 3. Evaluate Frontline Sectors & Storm Boundary
        let mut storm_sectors = 0u32;
        let mut flame_sectors = 0u32;
        let mut contested_z_sum = 0.0f32;
        let mut contested_count = 0usize;

        for sector in &mut self.sectors {
            if !self.storm_zone.is_local_position_safe(sector.local_pos) {
                sector.status = FrontlineSectorStatus::InStormVoid;
                continue;
            }

            // Count units inside capture radius
            let mut storm_presence = 0.0f32;
            let mut flame_presence = 0.0f32;
            if avatar_position.is_some_and(|position| {
                let offset = position - sector.local_pos;
                offset.x.hypot(offset.z) <= sector.capture_radius_meters
            }) {
                storm_presence += 1.2;
            }
            for u in &self.units {
                if u.health <= 0.0 {
                    continue;
                }
                let d = Vec3::new(
                    u.position.x - sector.local_pos.x,
                    0.0,
                    u.position.z - sector.local_pos.z,
                )
                .length();
                if d <= sector.capture_radius_meters {
                    let weight = if u.unit_type == TacticalUnitType::JulianAssaultMech {
                        3.0
                    } else {
                        1.2
                    };
                    if u.faction == TacticalFaction::HouseStorm {
                        storm_presence += weight;
                    } else {
                        flame_presence += weight;
                    }
                }
            }

            let net_push = storm_presence - flame_presence;
            if net_push.abs() > 0.1 {
                let atk = if net_push > 0.0 {
                    TacticalFaction::HouseStorm
                } else {
                    TacticalFaction::HouseFlame
                };
                match sector.status {
                    FrontlineSectorStatus::Uncontested(owner) if owner != atk => {
                        sector.status = FrontlineSectorStatus::Contested {
                            progress_pct: 15.0,
                            attacking_faction: atk,
                            defending_faction: owner,
                        };
                    }
                    FrontlineSectorStatus::Neutral => {
                        sector.status = FrontlineSectorStatus::Contested {
                            progress_pct: 25.0,
                            attacking_faction: atk,
                            defending_faction: TacticalFaction::HouseFlame,
                        };
                    }
                    FrontlineSectorStatus::Contested {
                        mut progress_pct,
                        attacking_faction,
                        defending_faction,
                    } => {
                        if attacking_faction == atk {
                            progress_pct += net_push.abs() * 8.5 * dt;
                            if progress_pct >= 100.0 {
                                sector.status = FrontlineSectorStatus::Uncontested(atk);
                            } else {
                                sector.status = FrontlineSectorStatus::Contested {
                                    progress_pct,
                                    attacking_faction,
                                    defending_faction,
                                };
                            }
                        } else {
                            progress_pct -= net_push.abs() * 8.5 * dt;
                            if progress_pct <= 0.0 {
                                sector.status =
                                    FrontlineSectorStatus::Uncontested(defending_faction);
                            } else {
                                sector.status = FrontlineSectorStatus::Contested {
                                    progress_pct,
                                    attacking_faction,
                                    defending_faction,
                                };
                            }
                        }
                    }
                    _ => {}
                }
            }

            match sector.status {
                FrontlineSectorStatus::Uncontested(TacticalFaction::HouseStorm) => {
                    storm_sectors += 1;
                    if let Some(f) = self
                        .factions
                        .iter_mut()
                        .find(|f| f.faction == TacticalFaction::HouseStorm)
                    {
                        f.fuel_stockpile += sector.fuel_generation_rate_per_sec * dt;
                    }
                }
                FrontlineSectorStatus::Uncontested(TacticalFaction::HouseFlame) => {
                    flame_sectors += 1;
                    if let Some(f) = self
                        .factions
                        .iter_mut()
                        .find(|f| f.faction == TacticalFaction::HouseFlame)
                    {
                        f.fuel_stockpile += sector.fuel_generation_rate_per_sec * dt;
                    }
                }
                FrontlineSectorStatus::Contested { .. } => {
                    contested_z_sum += sector.local_pos.z;
                    contested_count += 1;
                }
                _ => {}
            }
        }

        if contested_count > 0 {
            self.frontline_boundary_z = contested_z_sum / (contested_count as f32);
        } else if storm_sectors > flame_sectors {
            self.frontline_boundary_z = 165.0;
        } else if flame_sectors > storm_sectors {
            self.frontline_boundary_z = -160.0;
        }

        // Keep the frontline active through recurring reinforcements.
        let mut reinforced = None;
        for f in &mut self.factions {
            let (held, opposing) = match f.faction {
                TacticalFaction::HouseStorm => (storm_sectors, flame_sectors),
                TacticalFaction::HouseFlame => (flame_sectors, storm_sectors),
                _ => continue,
            };
            f.frontline_sectors_held = held;
            if ticket_interval_elapsed && held < opposing {
                f.respawn_tickets = f.respawn_tickets.saturating_sub(1);
                if f.respawn_tickets <= 100 {
                    f.respawn_tickets = 600;
                    reinforced = Some(f.faction);
                }
            }
        }
        if let Some(faction) = reinforced {
            self.push_log(format!("{} received frontline reinforcements.", faction.display_name()));
        }

        // 4. Harvester Logistics & Unit Kinematics + Combat
        let refinery_positions: Vec<(TacticalFaction, Vec3)> = self
            .buildings
            .iter()
            .filter(|b| b.building_type == TacticalBuildingType::FuelRefinery && b.health > 0.0)
            .map(|b| (b.faction, b.position))
            .collect();

        let building_obstacles: Vec<(Vec3, f32)> = self
            .buildings
            .iter()
            .filter(|b| b.health > 0.0)
            // Existing client building bounds are +/-11m in X/Z. Enclose that
            // square and leave 4m clearance until per-asset colliders are supplied.
            .map(|b| (b.position, 11.0_f32.hypot(11.0) + 4.0))
            .collect();

        let sector_positions: Vec<Vec3> = self.sectors.iter().map(|s| s.local_pos).collect();

        let unit_snapshots: Vec<(Uuid, TacticalFaction, Vec3, f32, TacticalUnitType)> = self
            .units
            .iter()
            .filter(|u| u.health > 0.0)
            .map(|u| (u.id, u.faction, u.position, u.health, u.unit_type))
            .collect();

        let mut damage_events: Vec<(Uuid, f32, bool)> = Vec::new(); // (target_id, dmg, is_emp)
        let mut new_tracers: Vec<BallisticTracer> = Vec::new();
        let mut refined_fuel: Vec<(TacticalFaction, f32)> = Vec::new();

        for (u_idx, u) in self.units.iter_mut().enumerate() {
            if u.health <= 0.0 {
                continue;
            }

            if u.emp_disabled_timer > 0.0 {
                u.emp_disabled_timer = (u.emp_disabled_timer - dt).max(0.0);
                continue;
            }

            // C&C Harvester autonomous cycle: Refinery <-> Nearest Fuel Sector
            if u.unit_type == TacticalUnitType::HarvesterRefineryRover {
                if u.harvested_fuel_cargo < 300.0 {
                    // Find nearest sector
                    if let Some(&nearest_sec) = sector_positions.iter().min_by(|a, b| {
                        u.position
                            .distance_squared(**a)
                            .partial_cmp(&u.position.distance_squared(**b))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    }) {
                        let dist = Vec3::new(
                            u.position.x - nearest_sec.x,
                            0.0,
                            u.position.z - nearest_sec.z,
                        )
                        .length();
                        if dist > 18.0 {
                            u.target_position = Some(nearest_sec);
                        } else {
                            u.harvested_fuel_cargo += 45.0 * dt;
                        }
                    }
                } else {
                    // Return to friendly refinery
                    if let Some((_, ref_pos)) = refinery_positions
                        .iter()
                        .find(|(fac, _)| *fac == u.faction)
                    {
                        let dist = Vec3::new(
                            u.position.x - ref_pos.x,
                            0.0,
                            u.position.z - ref_pos.z,
                        )
                        .length();
                        if dist > 20.0 {
                            u.target_position = Some(*ref_pos);
                        } else {
                            refined_fuel.push((u.faction, u.harvested_fuel_cargo));
                            u.harvested_fuel_cargo = 0.0;
                        }
                    }
                }
            }

            // Determine if unit has an active movement order or should engage enemies in weapon range
            let range = u.unit_type.weapon_range_meters();
            let mut closest_enemy: Option<(Uuid, Vec3, f32)> = None;
            for (other_id, other_fac, other_pos, _, _) in &unit_snapshots {
                if *other_fac != u.faction {
                    let d = u.position.distance(*other_pos);
                    if d <= range
                        && (closest_enemy.is_none() || d < closest_enemy.unwrap().2)
                    {
                        closest_enemy = Some((*other_id, *other_pos, d));
                    }
                }
            }

            // If an enemy is within range, fire weapons
            if let Some((enemy_id, enemy_pos, _dist)) = closest_enemy {
                let dir = (enemy_pos - u.position).normalize_or_zero();
                if u.target_position.is_none() {
                    u.heading_rad = dir.x.atan2(dir.z);
                }
                let dps = u.unit_type.weapon_dps();
                let is_emp = u.unit_type == TacticalUnitType::EmpStrikeDrone;
                damage_events.push((enemy_id, dps * dt, is_emp));

                // Spawn visible ballistic tracer periodically
                if ((self.match_elapsed_seconds * 12.0) as u32 + (u.id.as_u128() as u32)) % 4 == 0
                {
                    let color = if u.faction == TacticalFaction::HouseStorm {
                        [0.15, 0.92, 1.0, 0.95]
                    } else {
                        [1.0, 0.32, 0.12, 0.95]
                    };
                    new_tracers.push(BallisticTracer {
                        start: u.position + Vec3::new(0.0, 3.2, 0.0),
                        end: enemy_pos + Vec3::new(0.0, 2.5, 0.0),
                        color,
                        ttl: 0.22,
                        is_superweapon_beam: false,
                    });
                }
            }

            // Advance kinematics towards target_position if ordered
            if let Some(target) = u.target_position {
                let delta = Vec3::new(target.x - u.position.x, 0.0, target.z - u.position.z);
                let dist = delta.length();
                if dist > 4.0 {
                    let mut dir = delta / dist;
                    // Obstacle avoidance for ground units & rovers against constructed buildings
                    if u.unit_type == TacticalUnitType::HarvesterRefineryRover || u.unit_type.move_speed_mps() <= 20.0 {
                        for (obs_pos, obs_radius) in &building_obstacles {
                            let obs_delta = Vec3::new(u.position.x - obs_pos.x, 0.0, u.position.z - obs_pos.z);
                            let obs_dist = obs_delta.length();
                            if obs_dist < *obs_radius && obs_dist > 0.001 {
                                let push_away = obs_delta / obs_dist;
                                dir = (dir + push_away * 1.5).normalize_or_zero();
                            }
                        }
                    }
                    u.heading_rad = dir.x.atan2(dir.z);
                    let speed = u.unit_type.move_speed_mps();
                    u.velocity = dir * speed;
                    u.position.x += u.velocity.x * dt;
                    u.position.z += u.velocity.z * dt;
                } else {
                    u.velocity = Vec3::ZERO;
                    // Perpetual dynamic patrol & frontline push so units never stay idle forever
                    if u.unit_type != TacticalUnitType::HarvesterRefineryRover && !sector_positions.is_empty() {
                        let next_sec_idx = ((self.match_elapsed_seconds as usize) + u_idx) % sector_positions.len();
                        let sec_pos = sector_positions[next_sec_idx];
                        let spread_x = (((u_idx * 17) % 50) as f32) - 25.0;
                        let spread_z = if u.faction == TacticalFaction::HouseStorm { -12.0 } else { 12.0 };
                        let y = if u.unit_type == TacticalUnitType::KuroshioTitanHauler {
                            36.0
                        } else if u.unit_type == TacticalUnitType::NautilusOrbitalDart {
                            28.0
                        } else if u.position.y > 5.0 {
                            18.0
                        } else {
                            0.0
                        };
                        u.target_position = Some(Vec3::new(sec_pos.x + spread_x, y, sec_pos.z + spread_z));
                    }
                }
            }
        }

        // Apply harvested fuel deposits
        for (fac, cargo) in refined_fuel {
            if let Some(f_state) = self.factions.iter_mut().find(|f| f.faction == fac) {
                f_state.fuel_stockpile += cargo;
            }
        }

        // Apply combat damage
        for (target_id, dmg, is_emp) in damage_events {
            if let Some(target_u) = self.units.iter_mut().find(|u| u.id == target_id) {
                target_u.health -= dmg;
                if is_emp {
                    target_u.emp_disabled_timer = 3.5;
                }
            }
        }

        // 5. Base Defense Turrets & Obelisks of Radiance firing
        for b in &mut self.buildings {
            if b.health <= 0.0 {
                continue;
            }
            if matches!(
                b.building_type,
                TacticalBuildingType::DefenseTurretPDC | TacticalBuildingType::ObeliskOfRadiance
            ) {
                b.attack_cooldown = (b.attack_cooldown - dt).max(0.0);
                if b.attack_cooldown <= 0.0 {
                    let range = if b.building_type == TacticalBuildingType::ObeliskOfRadiance {
                        185.0
                    } else {
                        130.0
                    };
                    if let Some(enemy) = self
                        .units
                        .iter_mut()
                        .find(|u| u.faction != b.faction && u.health > 0.0 && u.position.distance(b.position) <= range)
                    {
                        let dmg = if b.building_type == TacticalBuildingType::ObeliskOfRadiance {
                            340.0
                        } else {
                            95.0
                        };
                        enemy.health -= dmg;
                        b.attack_cooldown = if b.building_type == TacticalBuildingType::ObeliskOfRadiance {
                            2.4
                        } else {
                            0.65
                        };
                        new_tracers.push(BallisticTracer {
                            start: b.position + Vec3::new(0.0, 12.0, 0.0),
                            end: enemy.position + Vec3::new(0.0, 2.5, 0.0),
                            color: if b.building_type == TacticalBuildingType::ObeliskOfRadiance {
                                [1.0, 0.15, 0.05, 1.0]
                            } else {
                                [0.3, 1.0, 0.85, 0.95]
                            },
                            ttl: 0.35,
                            is_superweapon_beam: b.building_type
                                == TacticalBuildingType::ObeliskOfRadiance,
                        });
                    }
                }
            }
        }

        self.tracers.extend(new_tracers);

        // Remove destroyed units and buildings
        let before_count = self.units.len();
        if self.buildings.iter().any(|b| b.faction == self.player_faction && b.health <= 0.0)
            && !self.buildings.iter().any(|b| b.faction == self.player_faction && b.health > 0.0)
        {
            self.player_base_destroyed = true;
        }
        self.units.retain(|u| u.health > 0.0);
        self.buildings.retain(|b| b.health > 0.0);
        self.check_campaign_defeat();
        if self.sectors.iter().any(|sector| sector.code == RECLAIM_SECTOR
            && sector.status == FrontlineSectorStatus::Uncontested(self.player_faction)) {
            if let Some(recovery) = self.recovery.as_mut().filter(|r| r.phase == RecoveryPhase::Reclaiming) {
                recovery.phase = RecoveryPhase::Reclaimed;
                recovery.location = "Alpha reclaimed".into();
                self.push_log("[RECLAIM] Alpha is yours again. Destroyed structures still need rebuilding.".into());
            }
        }
        let lost = before_count.saturating_sub(self.units.len());
        if lost > 0 {
            self.recalculate_power_grid();
        }

        // 6. Perpetual War Guarantee: Auto-rebuild MCV Bases, Harvesters, Hero Mech & Counter-Attack Waves
        let storm_buildings = self
            .buildings
            .iter()
            .filter(|b| b.faction == TacticalFaction::HouseStorm)
            .count();
        let flame_buildings = self
            .buildings
            .iter()
            .filter(|b| b.faction == TacticalFaction::HouseFlame)
            .count();

        if storm_buildings < 3 && (self.player_faction != TacticalFaction::HouseStorm
            || (!self.player_base_destroyed && self.recovery.is_none())) {
            self.spawn_building_internal(
                TacticalBuildingType::ConstructionYard,
                TacticalFaction::HouseStorm,
                Vec3::new(-40.0, 0.0, -310.0),
            );
            self.spawn_building_internal(
                TacticalBuildingType::FuelRefinery,
                TacticalFaction::HouseStorm,
                Vec3::new(-125.0, 0.0, -210.0),
            );
            self.spawn_building_internal(
                TacticalBuildingType::WarFactory,
                TacticalFaction::HouseStorm,
                Vec3::new(15.0, 0.0, -280.0),
            );
            self.push_log("[C&C MCV] House Storm MCV redeployed southern command base.".to_string());
        }

        if flame_buildings < 3 && (self.player_faction != TacticalFaction::HouseFlame
            || (!self.player_base_destroyed && self.recovery.is_none())) {
            self.spawn_building_internal(
                TacticalBuildingType::ConstructionYard,
                TacticalFaction::HouseFlame,
                Vec3::new(35.0, 0.0, 310.0),
            );
            self.spawn_building_internal(
                TacticalBuildingType::FuelRefinery,
                TacticalFaction::HouseFlame,
                Vec3::new(115.0, 0.0, 200.0),
            );
            self.spawn_building_internal(
                TacticalBuildingType::WarFactory,
                TacticalFaction::HouseFlame,
                Vec3::new(-20.0, 0.0, 275.0),
            );
            self.spawn_building_internal(
                TacticalBuildingType::ObeliskOfRadiance,
                TacticalFaction::HouseFlame,
                Vec3::new(25.0, 0.0, 115.0),
            );
            self.push_log("[FRONTLINE HQ] House Flame MCV re-established northern citadel.".to_string());
        }

        // Ensure Julian "Jules" Vance Hero Mech & Harvesters always respawn if destroyed
        if (self.player_faction != TacticalFaction::HouseStorm || (!self.player_base_destroyed && self.recovery.is_none())) && !self.units.iter().any(|u| {
            u.faction == TacticalFaction::HouseStorm
                && u.unit_type == TacticalUnitType::JulianAssaultMech
        }) {
            self.spawn_unit_internal(
                TacticalUnitType::JulianAssaultMech,
                TacticalFaction::HouseStorm,
                Vec3::new(0.0, 0.0, -220.0),
                Some(Vec3::new(0.0, 0.0, self.frontline_boundary_z)),
            );
            self.push_log("[SERAPH DROP] Hero Mech Jules Vance orbital-dropped back into theater!".to_string());
        }

        for fac in [TacticalFaction::HouseStorm, TacticalFaction::HouseFlame] {
            if fac == self.player_faction && (self.player_base_destroyed || self.recovery.is_some()) {
                continue;
            }
            if !self.units.iter().any(|u| {
                u.faction == fac && u.unit_type == TacticalUnitType::HarvesterRefineryRover
            }) {
                let spawn_z = if fac == TacticalFaction::HouseStorm { -195.0 } else { 195.0 };
                let spawn_x = if fac == TacticalFaction::HouseStorm { -115.0 } else { 105.0 };
                self.spawn_unit_internal(
                    TacticalUnitType::HarvesterRefineryRover,
                    fac,
                    Vec3::new(spawn_x, 0.0, spawn_z),
                    Some(Vec3::new(spawn_x, 0.0, spawn_z * 0.8)),
                );
            }
        }

        self.ai_spawn_timer -= dt;
        if self.ai_spawn_timer <= 0.0 {
            self.ai_spawn_timer = 7.5;
            let wave_seed = (self.match_elapsed_seconds as u32) % 6;
            let wave_type = match wave_seed {
                0 => TacticalUnitType::HeavyTankPaladin,
                1 => TacticalUnitType::TacticalRocketBattery,
                2 => TacticalUnitType::MicroGunshipHelo,
                3 => TacticalUnitType::NautilusOrbitalDart,
                4 => TacticalUnitType::KuroshioTitanHauler,
                _ => TacticalUnitType::FrontlineCombatDroneUAV,
            };
            let spawn_x = ((self.match_elapsed_seconds * 23.0).sin()) * 95.0;
            let house_idx = ((self.match_elapsed_seconds as usize) / 7) % 7;
            let wave_house = TacticalFaction::ALL_HOUSES[house_idx];

            // Keep active field dense across all 7 Elemental Houses while keeping total active mobile entities smooth
            if self.units.len() < 48 && (wave_house != self.player_faction || (!self.player_base_destroyed && self.recovery.is_none())) {
                let spawn_z = match wave_house {
                    TacticalFaction::HouseStorm
                    | TacticalFaction::HouseTide
                    | TacticalFaction::HouseGale
                    | TacticalFaction::HouseRadiance => -255.0,
                    _ => 260.0,
                };
                self.spawn_unit_internal(
                    wave_type,
                    wave_house,
                    Vec3::new(spawn_x, 0.0, spawn_z),
                    Some(Vec3::new(spawn_x * 0.4, 0.0, self.frontline_boundary_z)),
                );
            }
        }

        self.supply_drop_timer -= dt;
        if self.supply_drop_timer <= 0.0 {
            self.supply_drop_timer = 22.0;
            const MAX_ACTIVE_DROPS: usize = 4;
            if self.supply_drops.len() >= MAX_ACTIVE_DROPS {
                let expired = self.supply_drops.len() - MAX_ACTIVE_DROPS + 1;
                self.supply_drops.drain(..expired);
            }
            let drop_x = ((self.match_elapsed_seconds * 31.0).sin()) * 140.0;
            let drop_z = self.frontline_boundary_z
                + ((self.match_elapsed_seconds * 19.0).cos()) * 80.0;
            self.supply_drops.push(OrbitalSupplyDrop {
                id: Uuid::new_v4(),
                position: Vec3::new(drop_x, 0.0, drop_z),
                altitude_meters: 180.0,
                fuel_bonus: 650.0,
                ticket_bonus: 35,
                claimed: false,
            });
            self.push_log(format!(
                "[ORBITAL SUPPLY DROP] Crate descending near ({:.0}, {:.0})",
                drop_x, drop_z
            ));
        }

        // Award landed supplies to the nearest unit or on-foot avatar within reach.
        for drop in &mut self.supply_drops {
            if drop.altitude_meters > 0.0 {
                drop.altitude_meters = (drop.altitude_meters - 45.0 * dt).max(0.0);
            } else if !drop.claimed {
                let distance = |position: Vec3| {
                    let offset = position - drop.position;
                    offset.x.hypot(offset.z)
                };
                let claimer = self.units
                    .iter()
                    .filter(|unit| unit.health > 0.0)
                    .map(|unit| (unit.faction, distance(unit.position)))
                    .chain(avatar_position.map(|position| (TacticalFaction::HouseStorm, distance(position))))
                    .filter(|(_, distance)| *distance <= 28.0)
                    .min_by(|(_, a), (_, b)| a.total_cmp(b));
                if let Some((faction, _)) = claimer {
                    drop.claimed = true;
                    if let Some(f) = self.factions.iter_mut().find(|f| f.faction == faction) {
                        f.fuel_stockpile += drop.fuel_bonus;
                        f.respawn_tickets += drop.ticket_bonus;
                    }
                }
            }
        }
        self.supply_drops.retain(|d| !d.claimed);

        // 7. Primordial Elemental Titans Roaming AI & Territory Combat
        // Titans roam between sectors, attack trespassing units/structures, and contest sectors
        let sector_positions: Vec<Vec3> = self.sectors.iter().map(|s| s.local_pos).collect();
        let mut titan_attacks: Vec<BallisticTracer> = Vec::new();
        let mut titan_damage_to_units: Vec<(Uuid, f32)> = Vec::new();

        for titan in &mut self.titans {
            if titan.health <= 0.0 {
                // Primordial regeneration: Titans revive over time as immortal forces of nature
                titan.health = titan.max_health * 0.4;
                titan.rage_mode = true;
                continue;
            }

            titan.attack_cooldown = (titan.attack_cooldown - dt).max(0.0);

            // Navigate towards target sector
            if let Some(&target_pos) = sector_positions.get(titan.target_sector_index) {
                let delta = Vec3::new(target_pos.x - titan.position.x, 0.0, target_pos.z - titan.position.z);
                let dist = delta.length();
                if dist > 35.0 {
                    let dir = delta / dist;
                    titan.heading_rad = dir.x.atan2(dir.z);
                    let speed = titan.titan_type.speed_mps() * if titan.rage_mode { 1.35 } else { 1.0 };
                    titan.velocity = dir * speed;
                    titan.position.x += titan.velocity.x * dt;
                    titan.position.z += titan.velocity.z * dt;
                } else {
                    // Reached sector, cycle to another sector
                    titan.target_sector_index = (titan.target_sector_index + 1) % sector_positions.len();
                }
            }

            // Engage any nearby units within primordial weapon range
            if titan.attack_cooldown <= 0.0 {
                let range = titan.titan_type.weapon_range();
                if let Some(target_u) = self.units.iter().find(|u| {
                    u.health > 0.0 && u.position.distance(titan.position) <= range
                }) {
                    let dmg = titan.titan_type.attack_dps() * 1.5;
                    titan_damage_to_units.push((target_u.id, dmg));
                    titan.attack_cooldown = 1.8;

                    let tracer_color = match titan.titan_type {
                        TitanBossType::LithosEarth => [0.75, 0.55, 0.2, 0.95],
                        TitanBossType::HydrosWater => [0.1, 0.65, 0.95, 0.95],
                        TitanBossType::PyrosFire => [1.0, 0.25, 0.05, 0.95],
                        TitanBossType::StratosWind => [0.85, 0.95, 1.0, 0.95],
                    };
                    titan_attacks.push(BallisticTracer {
                        start: titan.position + Vec3::new(0.0, 16.0, 0.0),
                        end: target_u.position + Vec3::new(0.0, 2.0, 0.0),
                        color: tracer_color,
                        ttl: 0.38,
                        is_superweapon_beam: true,
                    });
                }
            }
        }

        // Apply Titan damage to struck units
        for (uid, dmg) in titan_damage_to_units {
            if let Some(u) = self.units.iter_mut().find(|u| u.id == uid) {
                u.health -= dmg;
            }
        }
        self.tracers.extend(titan_attacks);
    }

    /// Configures this tactical match to run as an anchored Stadium Battle Arena simulation.
    ///
    /// Clamps the operational boundaries, frontline sectors, and Karman storm perimeter
    /// to the stadium's physical pitch and colosseum radius.
    pub fn configure_for_stadium_arena(
        &mut self,
        pitch_radius_m: f32,
        colosseum_radius_m: f32,
        allowed_network_assets: &[String],
    ) {
        // 1. Constrain Karman storm radius to the stadium's perimeter
        self.storm_zone.current_radius_meters = colosseum_radius_m;
        self.storm_zone.target_radius_meters = pitch_radius_m;

        // 2. Scale sector spacing so battles fit naturally on the stadium field
        let num_sectors = self.sectors.len() as f32;
        for (idx, sector) in self.sectors.iter_mut().enumerate() {
            let t = (idx as f32 / (num_sectors - 1.0)) * 2.0 - 1.0; // -1.0 to 1.0
            sector.local_pos.x = (t * pitch_radius_m * 0.4).clamp(-pitch_radius_m * 0.8, pitch_radius_m * 0.8);
            sector.local_pos.z = (t * pitch_radius_m * 0.7).clamp(-pitch_radius_m * 0.8, pitch_radius_m * 0.8);
            sector.capture_radius_meters = (pitch_radius_m * 0.18).clamp(20.0, 50.0);
        }

        // 3. Move units into the pitch boundaries
        for u in &mut self.units {
            let horiz_dist = (u.position.x * u.position.x + u.position.z * u.position.z).sqrt();
            if horiz_dist > pitch_radius_m * 0.9 && horiz_dist > 0.001 {
                let scale = (pitch_radius_m * 0.85) / horiz_dist;
                u.position.x *= scale;
                u.position.z *= scale;
            }
        }

        self.push_log(format!(
            "[STADIUM ARENA] Stadium Battle Simulation Initialized: pitch radius {:.0}m, {} network assets authorized.",
            pitch_radius_m,
            allowed_network_assets.len()
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_defeated_campaign_in_houston_until_reclaim_force_is_ready() {
        let mut campaign = FrontlineTacticalMatch::new(DVec3::ZERO);
        let faction = campaign.player_faction;
        for building in campaign.buildings.iter_mut().filter(|b| b.faction == faction) {
            building.health = 0.0;
        }
        for unit in campaign.units.iter_mut().filter(|u| u.faction == faction) {
            unit.health = unit.max_health * 0.1;
        }
        campaign.tick(0.05);
        assert!(campaign.in_hospital());
        assert!(campaign.buildings.iter().all(|b| b.faction != faction));
        assert!(campaign.units.iter().all(|u| u.faction != faction));
        let target = campaign.sectors.iter().find(|s| s.code == RECLAIM_SECTOR).unwrap().local_pos;
        assert_eq!(campaign.issue_tactical_order(target.x, target.z), 0);

        let staged = (0..RECOVERY_DRONES)
            .map(|_| campaign.produce_unit(TacticalUnitType::FrontlineCombatDroneUAV).unwrap())
            .collect::<Vec<_>>();
        let bytes = serde_json::to_vec(&campaign).unwrap();
        let mut campaign: FrontlineTacticalMatch = serde_json::from_slice(&bytes).unwrap();
        assert!(campaign.in_hospital());
        assert_eq!(campaign.issue_tactical_order(target.x, target.z), 0);
        campaign.recovery.as_mut().unwrap().treatment_remaining = 0.04;
        campaign.tick(0.05);
        assert_eq!(campaign.recovery.as_ref().unwrap().phase, RecoveryPhase::Reclaiming);
        assert!(campaign.buildings.iter().all(|b| b.faction != faction));
        assert!(staged.iter().all(|id| campaign.units.iter().any(|unit| unit.id == *id)));
        assert_eq!(campaign.units.iter().filter(|unit| unit.faction == faction &&
            unit.unit_type == TacticalUnitType::SaboteurSpecialForces).count(), RECOVERY_ALLIES as usize);
    }

    #[test]
    fn avatar_contests_sectors_and_outnumbered_houses_lose_tickets_on_schedule() {
        for (leader, trailing) in [
            (TacticalFaction::HouseStorm, TacticalFaction::HouseFlame),
            (TacticalFaction::HouseFlame, TacticalFaction::HouseStorm),
        ] {
            let mut campaign = FrontlineTacticalMatch::new(DVec3::ZERO);
            campaign.units.clear();
            campaign.buildings.clear();
            campaign.sectors.truncate(1);
            campaign.sectors[0].status = FrontlineSectorStatus::Uncontested(leader);
            let tickets = |campaign: &FrontlineTacticalMatch| {
                campaign
                    .factions
                    .iter()
                    .find(|state| state.faction == trailing)
                    .unwrap()
                    .respawn_tickets
            };
            let initial_tickets = tickets(&campaign);
            for _ in 0..19 {
                campaign.tick(0.1);
            }
            assert_eq!(tickets(&campaign), initial_tickets);
            for _ in 0..2 {
                campaign.tick(0.1);
            }
            assert_eq!(tickets(&campaign), initial_tickets - 1);

            if leader == TacticalFaction::HouseFlame {
                let position = campaign.sectors[0].local_pos;
                campaign.tick_with_avatar(0.1, Some(position));
                assert!(matches!(campaign.sectors[0].status, FrontlineSectorStatus::Contested {
                    attacking_faction: TacticalFaction::HouseStorm, ..
                }));
                for _ in 0..90 {
                    campaign.tick_with_avatar(0.1, Some(position));
                }
                assert_eq!(
                    campaign.sectors[0].status,
                    FrontlineSectorStatus::Uncontested(TacticalFaction::HouseStorm)
                );
            }
        }
    }

    #[test]
    fn test_frontline_tactical_match_lifecycle_and_cnc_economy() {
        let mut m = FrontlineTacticalMatch::new(DVec3::new(0.0, 0.0, 6_378_137.0));
        assert_eq!(m.sectors.len(), 12);
        assert_eq!(m.factions.len(), 7);
        assert!(m.buildings.len() >= 10);
        assert!(m.units.len() >= 10);
        assert!(m.connected_commanders.len() >= 3);

        // Onboard a new player commander via Kuroshio Gyre Sonar Relay across House Shadow
        let cmdr = m.onboard_player_orbital_drop(
            "did:atlantis:99887766554433221100aabbccddeeff99887766554433221100aabbccddeeff".to_string(),
            "UMBRA-SPECTRE-07".to_string(),
            TacticalFaction::HouseShadow,
            "Kuroshio-Relay-Tier-1".to_string(),
        );
        assert_eq!(cmdr.faction, TacticalFaction::HouseShadow);
        assert!(m.units.iter().any(|u| u.id == cmdr.hero_unit_id));

        // Construct a new Power Plant
        let b_id = m
            .construct_building(TacticalBuildingType::PowerPlant, -70.0, -290.0)
            .expect("should afford PowerPlant");
        assert!(m.buildings.iter().any(|b| b.id == b_id));

        // Produce a Paladin Heavy Tank
        let u_id = m
            .produce_unit(TacticalUnitType::HeavyTankPaladin)
            .expect("should afford HeavyTankPaladin");
        assert!(m.units.iter().any(|u| u.id == u_id));

        // Advance simulation ticks — verify theater never shrinks or voids sectors
        for _ in 0..30 {
            m.tick(0.05);
        }
        assert!(!m.storm_zone.is_collapsing);
        assert!(m.sectors.iter().all(|s| s.status != FrontlineSectorStatus::InStormVoid));
    }

    #[test]
    fn test_tactical_controls_and_character_actions() {
        let mut m = FrontlineTacticalMatch::new(DVec3::new(0.0, 0.0, 6_378_137.0));

        // 1. Verify Jules Vance Hero Mech is selected by default for player control
        let mech = m
            .units
            .iter()
            .find(|u| u.unit_type == TacticalUnitType::JulianAssaultMech && u.faction == m.player_faction)
            .expect("Player Hero Mech must exist");
        assert!(mech.is_selected, "Hero Mech should be selected by default");
        let initial_mech_pos = mech.position;

        // 2. Issue tactical ground order to sector coordinates (50.0, -10.0)
        let count = m.issue_tactical_order(50.0, -10.0);
        assert!(count >= 1, "Tactical order should command selected units");

        // Verify target position is translated to character target_position with formation offset
        let updated_mech = m
            .units
            .iter()
            .find(|u| u.unit_type == TacticalUnitType::JulianAssaultMech && u.faction == m.player_faction)
            .unwrap();
        assert!(updated_mech.target_position.is_some());
        let target = updated_mech.target_position.unwrap();
        assert!((target.x - 50.0).abs() < 25.0);
        assert!((target.z - (-10.0)).abs() < 25.0);

        // 3. Step simulation and verify unit translates along heading toward order target
        m.tick(0.5);
        let moved_mech = m
            .units
            .iter()
            .find(|u| u.unit_type == TacticalUnitType::JulianAssaultMech && u.faction == m.player_faction)
            .unwrap();
        assert!(
            moved_mech.position.distance_squared(initial_mech_pos) > 0.01,
            "Hero Mech should translate toward ordered field target"
        );
        assert!(
            moved_mech.velocity.length() > 0.0,
            "Velocity should be non-zero while moving toward target"
        );

        // 4. Test Superweapon Orbital Ion Cannon control action
        let f_idx = m.factions.iter().position(|f| f.faction == m.player_faction).unwrap();
        m.factions[f_idx].ion_cannon_cooldown_sec = 0.0;
        let ion_hits = m.fire_orbital_ion_cannon(30.0, 70.0).expect("Ion cannon should fire");
        assert!(ion_hits >= 1, "Enemy unit at (30, 70) should be struck");
        assert!(m.tracers.iter().any(|t| t.is_superweapon_beam), "Ion cannon tracer beam must be created");
    }

    #[test]
    fn test_primordial_elemental_titans_and_territorial_defense() {
        let mut m = FrontlineTacticalMatch::new(DVec3::new(0.0, 0.0, 6_378_137.0));

        // 1. Verify the Four Primordial Elemental Titans are spawned
        assert_eq!(m.titans.len(), 4, "All 4 Primordial Titans must exist");
        assert!(m.titans.iter().any(|t| t.titan_type == TitanBossType::LithosEarth));
        assert!(m.titans.iter().any(|t| t.titan_type == TitanBossType::HydrosWater));
        assert!(m.titans.iter().any(|t| t.titan_type == TitanBossType::PyrosFire));
        assert!(m.titans.iter().any(|t| t.titan_type == TitanBossType::StratosWind));

        // 2. Verify colossal health pools (>9,000 HP)
        for titan in &m.titans {
            assert!(titan.health >= 9000.0, "Titans must have world-boss health");
        }

        // 3. Step match and verify Titan roaming kinematics
        let initial_pos = m.titans[0].position;
        for _ in 0..10 {
            m.tick(0.2);
        }
        let updated_pos = m.titans[0].position;
        assert!(
            updated_pos.distance_squared(initial_pos) > 0.001,
            "Titan should roam toward its designated sector"
        );
    }

    #[test]
    fn test_stadium_arena_tactical_configuration() {
        let mut m = FrontlineTacticalMatch::new(DVec3::new(0.0, 0.0, 6_378_137.0));
        let pitch_radius = 200.0;
        let colosseum_radius = 400.0;
        let assets = vec!["mech_julian_v2".to_string(), "tank_paladin".to_string()];

        m.configure_for_stadium_arena(pitch_radius, colosseum_radius, &assets);

        assert_eq!(m.storm_zone.current_radius_meters, colosseum_radius);
        assert_eq!(m.storm_zone.target_radius_meters, pitch_radius);

        for sector in &m.sectors {
            let dist = (sector.local_pos.x * sector.local_pos.x + sector.local_pos.z * sector.local_pos.z).sqrt();
            assert!(dist <= pitch_radius * 0.85 + 1.0, "Sector should fit on stadium field");
        }

        for u in &m.units {
            let dist = (u.position.x * u.position.x + u.position.z * u.position.z).sqrt();
            assert!(dist <= pitch_radius * 0.9 + 1.0, "Units should be inside stadium field");
        }
    }
}
