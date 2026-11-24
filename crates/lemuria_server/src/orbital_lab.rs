//! An Earth orbit exercise for the Fortress Research Department.

use axum::{extract::Query, response::Html};
use serde::Deserialize;

const EARTH_RADIUS_M: f64 = 6_378_137.0;
const EARTH_MU_M3_S2: f64 = 3.986_004_418e14;

#[derive(Deserialize)]
pub(crate) struct Exercise {
    departure_km: Option<f64>,
    destination_km: Option<f64>,
}

#[derive(Debug)]
struct Transfer {
    departure_burn_mps: f64,
    arrival_burn_mps: f64,
    coast_seconds: f64,
    target_lead_degrees: f64,
}

fn transfer(from_km: f64, to_km: f64) -> Option<Transfer> {
    if ![from_km, to_km]
        .iter()
        .all(|alt| (160.0..=40_000.0).contains(alt))
        || from_km == to_km
    {
        return None;
    }
    let r1 = EARTH_RADIUS_M + from_km * 1000.0;
    let r2 = EARTH_RADIUS_M + to_km * 1000.0;
    let semi_major = (r1 + r2) / 2.0;
    let circular_speed = |radius: f64| (EARTH_MU_M3_S2 / radius).sqrt();
    let transfer_speed = |radius: f64| (EARTH_MU_M3_S2 * (2.0 / radius - 1.0 / semi_major)).sqrt();
    let coast_seconds = std::f64::consts::PI * (semi_major.powi(3) / EARTH_MU_M3_S2).sqrt();
    Some(Transfer {
        departure_burn_mps: transfer_speed(r1) - circular_speed(r1),
        arrival_burn_mps: circular_speed(r2) - transfer_speed(r2),
        coast_seconds,
        target_lead_degrees: (std::f64::consts::PI - coast_seconds * circular_speed(r2) / r2)
            .to_degrees(),
    })
}

pub(crate) async fn page(Query(exercise): Query<Exercise>) -> Html<String> {
    let from = exercise.departure_km.unwrap_or(250.0);
    let to = exercise.destination_km.unwrap_or(550.0);
    let result = transfer(from, to).map(|plan| format!(
        "<dl><dt>Departure burn</dt><dd>{:+.1} m/s</dd><dt>Coast</dt><dd>{:.1} min</dd><dt>Arrival burn</dt><dd>{:+.1} m/s</dd><dt>Target angle at departure</dt><dd>{:+.1}°</dd></dl>",
        plan.departure_burn_mps, plan.coast_seconds / 60.0, plan.arrival_burn_mps, plan.target_lead_degrees,
    )).unwrap_or_else(|| "<p>Choose two different altitudes between 160 and 40,000 km.</p>".into());

    Html(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>Orbital transfer lab</title>
<style>body {{ color:#ddf4ff;background:#0a1321;font:1rem/1.55 system-ui;margin:2rem auto;padding:0 1rem;max-width:42rem }} a,h1 {{color:#63e7f2}} label {{display:block;margin:1rem 0}} input,button {{font:inherit}} dd {{color:#ff99e0;margin:0 0 .6rem}}</style></head>
<body><main><a href="/">Back to HeavenlyBound</a><h1>Orbital transfer lab</h1>
<p>Plan a two-burn transfer between circular Earth orbits in the same plane. Positive burns point along the direction of travel. A negative target angle means the target starts behind you.</p>
<form method="get">
<label>Departure altitude (km) <input name="departure_km" type="number" min="160" max="40000" step="any" required value="{from}"></label>
<label>Destination altitude (km) <input name="destination_km" type="number" min="160" max="40000" step="any" required value="{to}"></label>
<button>Calculate transfer</button></form>
<h2>Flight plan</h2>{result}
<p>This exercise starts in orbit. It models central gravity and instantaneous burns. Launch, plane changes, atmospheric drag, object tracking and docking require a separate flight solution.</p>
</main></body></html>"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outbound_and_inbound_transfers_are_symmetric() {
        let outbound = transfer(250.0, 550.0).unwrap();
        let inbound = transfer(550.0, 250.0).unwrap();
        assert!(outbound.departure_burn_mps > 80.0);
        assert!(outbound.arrival_burn_mps > 80.0);
        assert!((outbound.departure_burn_mps + inbound.arrival_burn_mps).abs() < 1e-9);
        assert_eq!(outbound.coast_seconds, inbound.coast_seconds);
        assert!(outbound.target_lead_degrees > 0.0);
        assert!(inbound.target_lead_degrees < 0.0);
        assert!(transfer(0.0, 550.0).is_none());
        assert!(transfer(f64::NAN, 550.0).is_none());
    }
}
