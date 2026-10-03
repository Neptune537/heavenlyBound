// src/cnc/factions.rs
//! Command & Conquer Generals Faction & Unit Specifications
//!
//! Models the three asymmetric factions of C&C Generals / Zero Hour:
//! - USA (High-tech, air superiority, point defense lasers, particle cannon)
//! - China (Heavy armor, swarm numerical superiority, napalm/nuke, propaganda buffs)
//! - GLA (Asymmetric guerrilla, scrap salvage upgrades, tunnel networks, bio/toxins)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneralsFaction {
    USA,
    China,
    GLA,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitCategory {
    Infantry,
    Vehicle,
    Aircraft,
    Structure,
    Superweapon,
}

#[derive(Debug, Clone)]
pub struct GeneralsUnitSpec {
    pub name: &'static str,
    pub faction: GeneralsFaction,
    pub category: UnitCategory,
    pub build_cost: u32,
    pub build_time_secs: f32,
    pub max_health: f32,
    pub speed_kmh: f32,
    pub vision_range: f32,
    pub primary_weapon: &'static str,
    pub secondary_weapon: Option<&'static str>,
    pub armor_type: &'static str,
    pub has_first_person_cockpit: bool,
}

pub struct GeneralsRoster;

impl GeneralsRoster {
    pub fn get_iconic_units() -> Vec<GeneralsUnitSpec> {
        vec![
            // USA Units
            GeneralsUnitSpec {
                name: "AmericaTankCrusader",
                faction: GeneralsFaction::USA,
                category: UnitCategory::Vehicle,
                build_cost: 900,
                build_time_secs: 10.0,
                max_health: 480.0,
                speed_kmh: 48.0,
                vision_range: 150.0,
                primary_weapon: "CrusaderTankGun",
                secondary_weapon: Some("CrusaderLaserGuidedMissile"),
                armor_type: "TankArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "AmericaVehicleHumvee",
                faction: GeneralsFaction::USA,
                category: UnitCategory::Vehicle,
                build_cost: 700,
                build_time_secs: 8.0,
                max_health: 240.0,
                speed_kmh: 80.0,
                vision_range: 180.0,
                primary_weapon: "HumveeTOWMissile",
                secondary_weapon: Some("HumveeGun"),
                armor_type: "HumveeArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "AmericaInfantryRanger",
                faction: GeneralsFaction::USA,
                category: UnitCategory::Infantry,
                build_cost: 225,
                build_time_secs: 5.0,
                max_health: 120.0,
                speed_kmh: 18.0,
                vision_range: 100.0,
                primary_weapon: "RangerCombatRifle",
                secondary_weapon: Some("RangerFlashBangGrenade"),
                armor_type: "HumanArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "AmericaStructureParticleCannon",
                faction: GeneralsFaction::USA,
                category: UnitCategory::Superweapon,
                build_cost: 5000,
                build_time_secs: 45.0,
                max_health: 2500.0,
                speed_kmh: 0.0,
                vision_range: 200.0,
                primary_weapon: "ParticleCannonBeam",
                secondary_weapon: None,
                armor_type: "StructureArmor",
                has_first_person_cockpit: false,
            },

            // China Units
            GeneralsUnitSpec {
                name: "ChinaTankOverlord",
                faction: GeneralsFaction::China,
                category: UnitCategory::Vehicle,
                build_cost: 2000,
                build_time_secs: 20.0,
                max_health: 1100.0,
                speed_kmh: 30.0,
                vision_range: 160.0,
                primary_weapon: "OverlordTwinCannons",
                secondary_weapon: Some("OverlordPropagandaTower"),
                armor_type: "OverlordTankArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "ChinaTankBattlemaster",
                faction: GeneralsFaction::China,
                category: UnitCategory::Vehicle,
                build_cost: 800,
                build_time_secs: 10.0,
                max_health: 400.0,
                speed_kmh: 45.0,
                vision_range: 140.0,
                primary_weapon: "BattlemasterTankGun",
                secondary_weapon: None,
                armor_type: "TankArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "ChinaVehicleNukeCannon",
                faction: GeneralsFaction::China,
                category: UnitCategory::Vehicle,
                build_cost: 1600,
                build_time_secs: 15.0,
                max_health: 220.0,
                speed_kmh: 25.0,
                vision_range: 250.0,
                primary_weapon: "NukeArtilleryGun",
                secondary_weapon: None,
                armor_type: "ArtilleryArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "ChinaStructureNuclearSilo",
                faction: GeneralsFaction::China,
                category: UnitCategory::Superweapon,
                build_cost: 5000,
                build_time_secs: 45.0,
                max_health: 2500.0,
                speed_kmh: 0.0,
                vision_range: 200.0,
                primary_weapon: "TacticalNukeMissile",
                secondary_weapon: None,
                armor_type: "StructureArmor",
                has_first_person_cockpit: false,
            },

            // GLA Units
            GeneralsUnitSpec {
                name: "GLAVehicleTechnical",
                faction: GeneralsFaction::GLA,
                category: UnitCategory::Vehicle,
                build_cost: 500,
                build_time_secs: 5.0,
                max_health: 180.0,
                speed_kmh: 90.0,
                vision_range: 180.0,
                primary_weapon: "TechnicalMachineGun",
                secondary_weapon: Some("TechnicalScrapCannon"),
                armor_type: "TruckArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "GLAVehicleScudLauncher",
                faction: GeneralsFaction::GLA,
                category: UnitCategory::Vehicle,
                build_cost: 1200,
                build_time_secs: 12.0,
                max_health: 200.0,
                speed_kmh: 40.0,
                vision_range: 220.0,
                primary_weapon: "ScudAnthraxMissile",
                secondary_weapon: Some("ScudExplosiveMissile"),
                armor_type: "LightArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "GLAInfantryWorker",
                faction: GeneralsFaction::GLA,
                category: UnitCategory::Infantry,
                build_cost: 200,
                build_time_secs: 4.0,
                max_health: 100.0,
                speed_kmh: 16.0,
                vision_range: 100.0,
                primary_weapon: "WorkerToolbox",
                secondary_weapon: None,
                armor_type: "HumanArmor",
                has_first_person_cockpit: true,
            },
            GeneralsUnitSpec {
                name: "GLAStructureScudStorm",
                faction: GeneralsFaction::GLA,
                category: UnitCategory::Superweapon,
                build_cost: 5000,
                build_time_secs: 45.0,
                max_health: 2500.0,
                speed_kmh: 0.0,
                vision_range: 200.0,
                primary_weapon: "ScudStormSalvo",
                secondary_weapon: None,
                armor_type: "StructureArmor",
                has_first_person_cockpit: false,
            },
        ]
    }
}
