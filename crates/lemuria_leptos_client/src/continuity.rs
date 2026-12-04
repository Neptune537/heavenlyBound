//! Versioned local checkpoints for the solo campaign simulation.

use std::cell::RefCell;
use std::io::{self, Write};

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::{with_runtime, FrontlineTacticalMatch, SimReadyAvatarTelemetry, TacticalFaction};

const CHECKPOINT_VERSION: u32 = 1;
const MAX_CHECKPOINT_BYTES: usize = 2 * 1024 * 1024;

thread_local! {
    static CHECKPOINT_INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static CHECKPOINT_OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[derive(Serialize, Deserialize)]
struct AvatarCheckpoint {
    position: [f32; 3],
    heading_rad: f32,
    health: f32,
    shield: f32,
    energy: f32,
    active_seal: String,
}

impl AvatarCheckpoint {
    fn capture(avatar: &SimReadyAvatarTelemetry) -> Self {
        Self {
            position: avatar.position,
            heading_rad: avatar.heading_rad,
            health: avatar.health,
            shield: avatar.shield,
            energy: avatar.energy,
            active_seal: avatar.active_seal.clone(),
        }
    }

    fn valid(&self) -> bool {
        self.position.into_iter().all(f32::is_finite)
            && self.heading_rad.is_finite()
            && [self.health, self.shield, self.energy]
                .into_iter()
                .all(|value| (0.0..=100.0).contains(&value))
            && matches!(
                self.active_seal.as_str(),
                "Water" | "Fire" | "Earth" | "Air"
            )
    }

    fn apply(self, avatar: &mut SimReadyAvatarTelemetry) {
        avatar.position = self.position;
        avatar.heading_rad = self.heading_rad;
        avatar.speed_mps = 0.0;
        avatar.health = self.health;
        avatar.shield = self.shield;
        avatar.energy = self.energy;
        avatar.active_seal = self.active_seal;
        avatar.active_animation_clip = "standing".to_string();
        avatar.is_charging_station_docked = false;
        avatar.nearest_station_name.clear();
    }
}

#[derive(Serialize, Deserialize)]
struct CampaignCheckpoint {
    version: u32,
    campaign: FrontlineTacticalMatch,
    avatar: AvatarCheckpoint,
}

impl CampaignCheckpoint {
    fn capture(campaign: &FrontlineTacticalMatch, avatar: &SimReadyAvatarTelemetry) -> Self {
        let mut campaign = campaign.clone();
        discard_live_data(&mut campaign);
        Self {
            version: CHECKPOINT_VERSION,
            campaign,
            avatar: AvatarCheckpoint::capture(avatar),
        }
    }

    fn decode(bytes: &[u8], current_map: &FrontlineTacticalMatch) -> Option<Self> {
        if bytes.is_empty() || bytes.len() > MAX_CHECKPOINT_BYTES {
            return None;
        }

        let mut checkpoint: Self = serde_json::from_slice(bytes).ok()?;
        let saved = &mut checkpoint.campaign;
        if checkpoint.version != CHECKPOINT_VERSION
            || !checkpoint.avatar.valid()
            || !saved.match_elapsed_seconds.is_finite()
            || saved.match_elapsed_seconds < 0.0
            || saved
                .storm_zone
                .center_ecef
                .distance_squared(current_map.storm_zone.center_ecef)
                > 0.000_001
            || !saved
                .sectors
                .iter()
                .map(|sector| &sector.code)
                .eq(current_map.sectors.iter().map(|sector| &sector.code))
            || !saved
                .factions
                .iter()
                .map(|faction| faction.faction)
                .eq(TacticalFaction::ALL_HOUSES)
            || saved
                .titans
                .iter()
                .any(|titan| titan.target_sector_index >= saved.sectors.len())
        {
            return None;
        }

        discard_live_data(saved);
        // The sector totems already use the current map's coordinate frame and entity IDs.
        for (sector, current) in saved.sectors.iter_mut().zip(&current_map.sectors) {
            let status = sector.status;
            let fuel = sector.fuel_deposit_reserve;
            *sector = current.clone();
            sector.status = status;
            sector.fuel_deposit_reserve = fuel;
        }
        Some(checkpoint)
    }
}

fn discard_live_data(campaign: &mut FrontlineTacticalMatch) {
    // Units retain their battlefield state without carrying any connection identity.
    for unit in &mut campaign.units {
        unit.is_selected = false;
    }
    campaign.connected_commanders.clear();
    campaign.combat_log.clear();
    campaign.tracers.clear();
}

#[derive(Default)]
struct CheckpointBytes(Vec<u8>);

impl Write for CheckpointBytes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_CHECKPOINT_BYTES - self.0.len() {
            return Err(io::Error::other(
                "Campaign checkpoint exceeds the size limit",
            ));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Encodes a checkpoint. Returns its byte length, or zero if the snapshot cannot be encoded.
#[no_mangle]
pub extern "C" fn lemuria_wasm_checkpoint_capture() -> usize {
    let checkpoint =
        with_runtime(|rt| CampaignCheckpoint::capture(&rt.tactical_match, &rt.simready_avatar));
    let mut encoded = CheckpointBytes::default();
    if serde_json::to_writer(&mut encoded, &checkpoint).is_err() {
        encoded.0.clear();
    }
    CHECKPOINT_OUTPUT.with(|output| {
        let mut output = output.borrow_mut();
        *output = encoded.0;
        output.len()
    })
}

/// Points to the last captured checkpoint until the next capture. Copy its bytes before calling other exports.
#[no_mangle]
pub extern "C" fn lemuria_wasm_checkpoint_output_ptr() -> *const u8 {
    CHECKPOINT_OUTPUT.with(|output| output.borrow().as_ptr())
}

/// Reserves restore input. Write exactly the requested byte count before calling the restore export.
#[no_mangle]
pub extern "C" fn lemuria_wasm_checkpoint_input_ptr(len: usize) -> *mut u8 {
    CHECKPOINT_INPUT.with(|input| {
        let mut input = input.borrow_mut();
        input.clear();
        if len == 0 || len > MAX_CHECKPOINT_BYTES {
            return std::ptr::null_mut();
        }
        input.resize(len, 0);
        input.as_mut_ptr()
    })
}

/// Restores a validated checkpoint atomically and refreshes the runtime snapshot.
/// Returns zero on rejection, leaving the campaign unchanged.
#[no_mangle]
pub extern "C" fn lemuria_wasm_checkpoint_restore(len: usize) -> u32 {
    let bytes = CHECKPOINT_INPUT.with(|input| std::mem::take(&mut *input.borrow_mut()));
    if len != bytes.len() {
        return 0;
    }

    with_runtime(|rt| {
        let Some(checkpoint) = CampaignCheckpoint::decode(&bytes, &rt.tactical_match) else {
            return 0;
        };
        rt.tactical_match = checkpoint.campaign;
        checkpoint.avatar.apply(&mut rt.simready_avatar);
        rt.seraph_avatar_kcc.position = Vec3::from_array(rt.simready_avatar.position);
        rt.seraph_avatar_kcc.velocity = Vec3::ZERO;
        rt.avatar_sample_remaining = 0.0;
        rt.refresh_snapshot(0);
        1
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_tactical_progress_and_avatar_without_replaying_elapsed_time() {
        let _runtime = crate::runtime_test_guard();
        let anchor = nautilus_world::ATLANTIS_HOME.to_ecef_dvec3();
        let mut campaign = FrontlineTacticalMatch::new(anchor);
        let building_id = campaign
            .construct_building(super::super::TacticalBuildingType::PowerPlant, 4.0, -14.0)
            .unwrap();
        campaign.tick(0.05);
        let seeded_commander = campaign.connected_commanders[0].clone();
        campaign.combat_log.push("current session event".into());
        let avatar = SimReadyAvatarTelemetry {
            position: [610.0, 7.0, -18.0],
            heading_rad: 1.75,
            energy: 43.0,
            active_seal: "Fire".into(),
            ..Default::default()
        };
        let bytes = serde_json::to_vec(&CampaignCheckpoint::capture(&campaign, &avatar)).unwrap();
        assert!(!std::str::from_utf8(&bytes)
            .unwrap()
            .contains(&seeded_commander.did));
        let fresh = FrontlineTacticalMatch::new(anchor);
        let checkpoint = CampaignCheckpoint::decode(&bytes, &fresh).unwrap();
        assert!(checkpoint
            .campaign
            .buildings
            .iter()
            .any(|b| b.id == building_id));
        assert_eq!(checkpoint.campaign.match_id, campaign.match_id);
        assert_eq!(
            checkpoint.campaign.match_elapsed_seconds,
            campaign.match_elapsed_seconds
        );
        assert_eq!(
            checkpoint.campaign.sectors[0].sector_id,
            fresh.sectors[0].sector_id
        );
        assert_eq!(
            checkpoint.campaign.factions[0].fuel_stockpile,
            campaign.factions[0].fuel_stockpile
        );
        assert!(checkpoint.campaign.combat_log.is_empty());
        assert!(checkpoint.campaign.connected_commanders.is_empty());
        assert!(checkpoint
            .campaign
            .units
            .iter()
            .any(|unit| unit.id == seeded_commander.hero_unit_id));

        let mut restored_avatar = SimReadyAvatarTelemetry::default();
        checkpoint.avatar.apply(&mut restored_avatar);
        assert_eq!(restored_avatar.position, avatar.position);
        assert_eq!(restored_avatar.heading_rad, avatar.heading_rad);
        assert_eq!(restored_avatar.active_seal, avatar.active_seal);
        assert_eq!(restored_avatar.energy, avatar.energy);
        assert_eq!(restored_avatar.speed_mps, 0.0);
    }

    #[test]
    fn rejects_incompatible_or_partial_local_data() {
        let _runtime = crate::runtime_test_guard();
        let anchor = nautilus_world::ATLANTIS_HOME.to_ecef_dvec3();
        let fresh = FrontlineTacticalMatch::new(anchor);
        let mut checkpoint = CampaignCheckpoint::capture(&fresh, &Default::default());
        checkpoint.campaign.sectors.pop();
        let wrong_map = serde_json::to_vec(&checkpoint).unwrap();
        assert!(CampaignCheckpoint::decode(&wrong_map, &fresh).is_none());
        assert!(CampaignCheckpoint::decode(b"{\"version\":1,", &fresh).is_none());

        let mut checkpoint = CampaignCheckpoint::capture(&fresh, &Default::default());
        checkpoint.version += 1;
        let future_version = serde_json::to_vec(&checkpoint).unwrap();
        assert!(CampaignCheckpoint::decode(&future_version, &fresh).is_none());
        assert!(lemuria_wasm_checkpoint_input_ptr(MAX_CHECKPOINT_BYTES + 1).is_null());
    }
}
