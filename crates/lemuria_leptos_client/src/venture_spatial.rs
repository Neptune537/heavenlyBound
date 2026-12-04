//! Converts owner-authenticated venture spatial projections into God's Eye markers.
use glam::DVec3;
use nautilus_world::{GodsEyeLayerKind, GodsEyeTelemetryKind, GodsEyeTrackedEntity, Wgs84GeoCoord};
use serde::Deserialize;

#[derive(Deserialize)]
struct SpatialView {
    sequence: u64,
    markers: Vec<SpatialMarker>,
}

pub struct DecodedTerritories {
    pub sequence: u64,
    pub entities: Vec<GodsEyeTrackedEntity>,
}

#[derive(Deserialize)]
struct SpatialMarker {
    id: String,
    title: String,
    ecef_m: [f64; 3],
    digital: bool,
}

pub fn decode_territories(bytes: &[u8]) -> Result<DecodedTerritories, &'static str> {
    if bytes.len() > 65_536 {
        return Err("venture projection too large");
    }
    let view: SpatialView =
        serde_json::from_slice(bytes).map_err(|_| "invalid venture projection")?;
    if view.markers.len() > 512 {
        return Err("too many venture markers");
    }
    let entities = view
        .markers
        .into_iter()
        .map(|marker| {
            if marker.id.is_empty()
                || marker.id.len() > 128
                || !marker
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                || marker.title.trim().is_empty()
                || marker.title.len() > 256
            {
                return Err("invalid venture marker");
            }
            let [x, y, z] = marker.ecef_m;
            let ecef = DVec3::new(x, y, z);
            if !ecef.is_finite() || !(6_000_000.0..=7_000_000.0).contains(&ecef.length()) {
                return Err("invalid venture position");
            }
            let geo = Wgs84GeoCoord::from_ecef(ecef);
            Ok(GodsEyeTrackedEntity::new(
                format!("venture_{}", marker.id),
                marker.title,
                GodsEyeLayerKind::VrGuildMarketplace,
                geo,
                0.0,
                0.0,
                0.0,
                GodsEyeTelemetryKind::VentureTerritory {
                    territory_id: marker.id,
                    digital: marker.digital,
                },
                0.0,
            ))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(DecodedTerritories {
        sequence: view.sequence,
        entities,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_earth_anchor_and_rejects_untrusted_positions() {
        let _runtime = crate::runtime_test_guard();
        let pos = Wgs84GeoCoord::new(29.5, -95.0, 0.0).to_ecef_dvec3();
        let payload = serde_json::json!({"sequence":1,"markers":[{"id":"office","title":"Bid office","ecef_m":[pos.x,pos.y,pos.z],"digital":false}]});
        let entities = decode_territories(payload.to_string().as_bytes())
            .unwrap()
            .entities;
        assert_eq!(entities.len(), 1);
        assert!(matches!(
            entities[0].telemetry,
            GodsEyeTelemetryKind::VentureTerritory { .. }
        ));
        let bad =
            br#"{"sequence":2,"markers":[{"id":"office","title":"Bad","ecef_m":[0,0,0],"digital":false}]}"#;
        assert!(decode_territories(bad).is_err());
    }

    #[test]
    fn wasm_hook_places_territory_in_game_snapshot() {
        let _runtime = crate::runtime_test_guard();
        let pos = Wgs84GeoCoord::new(29.5, -95.0, 0.0).to_ecef_dvec3();
        let payload = serde_json::json!({"sequence":1,"markers":[{"id":"office","title":"Bid office","ecef_m":[pos.x,pos.y,pos.z],"digital":false}],"routes":[]}).to_string();
        unsafe {
            std::ptr::copy_nonoverlapping(
                payload.as_ptr(),
                crate::lemuria_wasm_telemetry_input_ptr(),
                payload.len(),
            );
        }
        assert_eq!(crate::lemuria_wasm_ingest_venture_spatial(payload.len()), 1);
        crate::lemuria_wasm_tick(0.016);
        let snapshot = unsafe {
            std::slice::from_raw_parts(
                crate::lemuria_wasm_snapshot_ptr(),
                crate::lemuria_wasm_snapshot_len(),
            )
        };
        let value: serde_json::Value = serde_json::from_slice(snapshot).unwrap();
        let entities = &value["engine_telemetry"]["gods_eye"]["entities"];
        assert!(entities
            .as_array()
            .unwrap()
            .iter()
            .any(|entity| entity["entity_id"] == "venture_office"));
        let stale = br#"{"sequence":0,"markers":[],"routes":[]}"#;
        unsafe {
            std::ptr::copy_nonoverlapping(
                stale.as_ptr(),
                crate::lemuria_wasm_telemetry_input_ptr(),
                stale.len(),
            );
        }
        assert_eq!(crate::lemuria_wasm_ingest_venture_spatial(stale.len()), 0);
        crate::lemuria_wasm_tick(0.016);
        let snapshot = unsafe {
            std::slice::from_raw_parts(
                crate::lemuria_wasm_snapshot_ptr(),
                crate::lemuria_wasm_snapshot_len(),
            )
        };
        let value: serde_json::Value = serde_json::from_slice(snapshot).unwrap();
        assert!(value["engine_telemetry"]["gods_eye"]["entities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entity| entity["entity_id"] == "venture_office"));
    }
}
