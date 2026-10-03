use std::sync::{Arc, Mutex};
use fluorite_core::ai::skirmish::{DozerState, SkirmishCommander};
use fluorite_core::cnc::Offset;

#[test]
fn test_commander_initialization() {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let base_pos = Offset::new(-500.0, 0.0, 0.0);
    let commander = SkirmishCommander::new(base_pos, buffer.clone());

    assert_eq!(commander.base_pos, base_pos);
    assert_eq!(commander.dozer_state, DozerState::Idle);
    assert_eq!(commander.economy.credits, 0);
    assert_eq!(commander.squads.len(), 0);
}

#[test]
fn test_commander_base_building_sequence() {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let base_pos = Offset::new(100.0, 0.0, 100.0);
    let mut commander = SkirmishCommander::new(base_pos, buffer.clone());

    // Tick 1: Commander evaluates next build target, changes to MovingToSite, then Building (0 progress)
    commander.tick(1.0);
    
    match commander.dozer_state {
        DozerState::Building { target: _, progress } => {
            // It gets set to 0.0 and doesn't get ticked again in this tick
            assert_eq!(progress, 0.0);
        },
        _ => panic!("Expected dozer to be Building, got {:?}", commander.dozer_state),
    }

    // The placeholder build target takes 10.0 seconds. We've ticked 1.0, so we need 10 more seconds
    for _ in 0..10 {
        commander.tick(1.0);
    }

    // After 10+ seconds, the Dozer should be Idle again
    assert_eq!(commander.dozer_state, DozerState::Idle);
}

#[test]
fn test_commander_economy_and_squads() {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let base_pos = Offset::new(0.0, 0.0, 0.0);
    let mut commander = SkirmishCommander::new(base_pos, buffer.clone());

    // Tick for 20 seconds with dt=1.0 so credits accrue > 0 when cast to i32
    for _ in 0..20 {
        commander.tick(1.0);
    }

    assert!(commander.economy.credits > 0 || commander.economy.supply_trucks.len() > 0);
    
    // It should have formed at least one squad
    assert!(commander.squads.len() > 0);
}

#[test]
fn test_commander_telemetry_snapshots() {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let base_pos = Offset::new(50.0, 0.0, -50.0);
    let mut commander = SkirmishCommander::new(base_pos, buffer.clone());

    // Run one tick
    commander.tick(0.1);

    let snapshots = buffer.lock().unwrap().clone();
    
    // Should have Dozer and Base PowerPlant at least
    assert!(snapshots.len() >= 2);

    let dozer = snapshots.iter().find(|s| s.entity_type == 0).unwrap();
    assert_eq!(dozer.x, 50.0);
    assert_eq!(dozer.z, -50.0);

    let base = snapshots.iter().find(|s| s.entity_type == 1).unwrap();
    assert_eq!(base.x, 90.0); // self.base_pos.x + 40.0
    assert_eq!(base.z, -10.0); // self.base_pos.z + 40.0
}
