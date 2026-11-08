use crate::{GodsEyeGlobalState, GodsEyeTrackedEntity};
use serde::{Deserialize, Serialize};

pub const TRACK_TTL_MS: u64 = 30_000;
pub const TELEMETRY_RING_BUFFER_CAPACITY: usize = 131_072;

/// Transport signature verification happens before this bounded state update.
#[derive(Debug, Deserialize, Serialize)]
pub struct LiveTelemetryUpdate {
    pub observed_at_unix_ms: u64,
    pub entity: GodsEyeTrackedEntity,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(time: u64) -> LiveTelemetryUpdate {
        let mut entity = GodsEyeGlobalState::new_canonical_global_telemetry().entities.remove(0);
        entity.ecef = glam::DVec3::ZERO;
        LiveTelemetryUpdate { observed_at_unix_ms: time, entity }
    }

    #[test]
    fn live_updates_validate_replay_and_expire_without_simulating_positions() {
        let mut state = GodsEyeGlobalState::awaiting_live_feeds();
        assert!(state.ingest_live_update(update(100_000), 100_100));
        assert_eq!(state.entities[0].ecef, state.entities[0].geo.to_ecef_dvec3());
        assert_eq!(state.entities[0].attached_bounty_cyan, 0.0);
        assert!(!state.ingest_live_update(update(100_000), 100_100));
        assert!(!state.ingest_live_update(update(99_999), 100_100));
        let geo = state.entities[0].geo;
        state.step_telemetry_kinematics(1.0);
        assert_eq!(state.entities[0].geo, geo);
        let id = state.entities[0].entity_id.clone();
        state.lock_cockpit_or_guild_target(&id);
        state.expire_live_tracks(129_999);
        assert_eq!(state.entities.len(), 1);
        state.expire_live_tracks(130_000);
        assert!(state.entities.is_empty());
        assert!(state.selected_entity_id.is_none());
    }

    #[test]
    fn live_updates_reject_stale_future_and_invalid_coordinates() {
        let mut state = GodsEyeGlobalState::awaiting_live_feeds();
        assert!(!state.ingest_live_update(update(70_000), 100_000));
        assert!(!state.ingest_live_update(update(105_001), 100_000));
        for value in [f64::NAN, f64::INFINITY, 91.0, -91.0] {
            let mut invalid = update(100_000);
            invalid.entity.geo.lat_deg = value;
            assert!(!state.ingest_live_update(invalid, 100_000));
        }
        assert!(state.entities.is_empty());
    }

    #[test]
    fn test_dead_reckon_live_tracks_predicts_position() {
        let mut state = GodsEyeGlobalState::awaiting_live_feeds();
        let mut up = update(100_000);
        up.entity.speed_mps = 250.0; // 250 m/s
        up.entity.heading_deg = 90.0; // East
        up.entity.geo.lat_deg = 35.0;
        up.entity.geo.lon_deg = 139.0;
        assert!(state.ingest_live_update(up, 100_100));
        let initial_lon = state.entities[0].geo.lon_deg;
        state.dead_reckon_live_tracks(105_000); // 5 seconds ahead
        assert!(state.entities[0].geo.lon_deg > initial_lon);
    }
}

impl LiveTelemetryUpdate {
    pub fn is_valid(&self, now_ms: u64) -> bool {
        let entity = &self.entity;
        let observed = self.observed_at_unix_ms;
        if observed > now_ms.saturating_add(5_000)
            || now_ms.saturating_sub(observed) >= TRACK_TTL_MS
            || entity.entity_id.is_empty() || entity.entity_id.len() > 160
            || entity.callsign.len() > 240
            || !entity.geo.lat_deg.is_finite() || entity.geo.lat_deg.abs() > 90.0
            || !entity.geo.lon_deg.is_finite() || entity.geo.lon_deg.abs() > 180.0
            || !entity.geo.alt_meters.is_finite()
            || !(-12_000.0..=100_000_000.0).contains(&entity.geo.alt_meters)
            || !entity.heading_deg.is_finite() || !entity.pitch_deg.is_finite()
            || !entity.speed_mps.is_finite() || entity.speed_mps < 0.0
        {
            return false;
        }
        true
    }
}

impl GodsEyeGlobalState {
    pub fn ingest_live_update(&mut self, update: LiveTelemetryUpdate, now_ms: u64) -> bool {
        if !update.is_valid(now_ms) { return false; }
        let mut entity = update.entity;
        let observed = update.observed_at_unix_ms;
        entity.ecef = entity.geo.to_ecef_dvec3();
        entity.observed_at_unix_ms = Some(observed);
        // Telemetry does not grant financial rights or create escrow balances.
        entity.attached_bounty_cyan = 0.0;
        entity.claimed_by_guild_did = None;
        if let Some(existing) = self.entities.iter_mut().find(|e| e.entity_id == entity.entity_id) {
            if existing.observed_at_unix_ms.is_some_and(|t| t >= observed) {
                return false;
            }
            *existing = entity;
        } else {
            if self.entities.len() >= 4096 { return false; }
            self.entities.push(entity);
        }
        true
    }

    pub fn expire_live_tracks(&mut self, now_ms: u64) {
        self.entities.retain(|entity| entity.observed_at_unix_ms
            .is_none_or(|observed| now_ms.saturating_sub(observed) < TRACK_TTL_MS));
        if self.selected_entity_id.as_ref().is_some_and(|id|
            !self.entities.iter().any(|entity| &entity.entity_id == id)) {
            self.selected_entity_id = None;
            self.camera_mode = crate::GodsEyeCameraMode::OrbitalGodsEye;
        }
    }

    /// Predicts dead-reckoned geographic locus between live update bursts.
    pub fn dead_reckon_live_tracks(&mut self, now_ms: u64) {
        for entity in &mut self.entities {
            let Some(observed) = entity.observed_at_unix_ms else { continue; };
            if entity.speed_mps <= 0.01 || now_ms <= observed { continue; }
            let elapsed_sec = ((now_ms - observed).min(TRACK_TTL_MS) as f64) / 1000.0;
            if elapsed_sec <= 0.0 { continue; }

            let heading_rad = (entity.heading_deg as f64).to_radians();
            let radius = crate::WGS84_SEMI_MAJOR_AXIS_A + entity.geo.alt_meters;
            let dist_m = (entity.speed_mps as f64) * elapsed_sec;
            let d_lat_deg = ((dist_m * heading_rad.cos()) / radius).to_degrees();
            let cos_lat = entity.geo.lat_deg.to_radians().cos().abs().max(0.1);
            let d_lon_deg = ((dist_m * heading_rad.sin()) / (radius * cos_lat)).to_degrees();

            entity.geo.lat_deg = (entity.geo.lat_deg + d_lat_deg).clamp(-85.0, 85.0);
            entity.geo.lon_deg = ((entity.geo.lon_deg + d_lon_deg + 180.0).rem_euclid(360.0)) - 180.0;
            entity.ecef = entity.geo.to_ecef_dvec3();
        }
    }
}
