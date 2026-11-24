//! Offline balance exercise for the Fortress Elemental Training Arena.

use axum::{
    extract::Query,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    Json,
};
use lemuria_engine::avatar_combat::{ElementalCombatState, ElementalDiscipline};
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize)]
pub(crate) struct AbilityQuery {
    element: Option<String>,
    tempo_pct: Option<u16>,
    export: Option<String>,
}

#[derive(Debug, Serialize)]
struct AbilityDraft {
    element: &'static str,
    label: &'static str,
    windup_ms: u32,
    active_ms: u32,
    recovery_ms: u32,
    recast_ms: u32,
    stamina_cost: f64,
    stamina_after_first_cast: f64,
    requires_grounded: bool,
}

fn draft(element: &str, tempo_pct: u16) -> Option<AbilityDraft> {
    let discipline = match element {
        "water" => ElementalDiscipline::Water,
        "fire" => ElementalDiscipline::Fire,
        "earth" => ElementalDiscipline::Earth,
        "air" => ElementalDiscipline::Air,
        _ => return None,
    };
    if !(50..=200).contains(&tempo_pct) {
        return None;
    }
    let base = discipline.technique_spec();
    let scaled = |ms: u32| (ms * 100).div_ceil(u32::from(tempo_pct));
    let windup_ms = scaled(base.windup_ms);
    let active_ms = scaled(base.active_ms);
    let recovery_ms = scaled(base.recovery_ms);
    let recast_ms = (base.cooldown_ms.ceil() as u32).max(windup_ms + active_ms + recovery_ms);
    let first_cast = ElementalCombatState::default()
        .execute_technique(discipline, None, false, 0.0)
        .ok()?;
    Some(AbilityDraft {
        element: discipline.as_str(),
        label: base.label,
        windup_ms,
        active_ms,
        recovery_ms,
        recast_ms,
        stamina_cost: base.stamina_cost,
        stamina_after_first_cast: first_cast.remaining_stamina,
        requires_grounded: base.requires_grounded,
    })
}

pub(crate) async fn page(Query(query): Query<AbilityQuery>) -> Response {
    let element = query.element.as_deref().unwrap_or("water");
    let tempo = query.tempo_pct.unwrap_or(100);
    let Some(design) = draft(element, tempo) else {
        return (
            StatusCode::BAD_REQUEST,
            "Choose Water, Fire, Earth or Air and a tempo from 50 to 200%.",
        )
            .into_response();
    };
    if query.export.as_deref() == Some("json") {
        return (
            [(
                "Content-Disposition",
                "attachment; filename=ability-draft.json",
            )],
            Json(design),
        )
            .into_response();
    }
    let options = ["water", "fire", "earth", "air"]
        .iter()
        .map(|option| {
            let selected = if *option == design.element {
                " selected"
            } else {
                ""
            };
            format!("<option{selected}>{option}</option>")
        })
        .collect::<String>();
    Html(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Elemental ability lab</title>
<style>body {{ color:#ddf4ff;background:#0a1321;font:1rem/1.55 system-ui;margin:2rem auto;padding:0 1rem;max-width:42rem }} a,h1 {{color:#63e7f2}} label {{display:block;margin:1rem 0}} input,button,select {{font:inherit}} dd {{color:#ff99e0;margin:0 0 .6rem}}</style></head>
<body><main><a href="/">Back to HeavenlyBound</a> · <a href="/orbital-lab">Orbital transfer lab</a><h1>Elemental ability lab</h1>
<p>Choose a discipline and adjust the timing of an ability draft. Export it for review before applying changes to combat.</p>
<form method="get">
<label>Element <select name="element">{options}</select></label>
<label>Tempo (%) <input name="tempo_pct" type="number" min="50" max="200" required value="{tempo}"></label>
<button>Preview</button> <button name="export" value="json">Download draft</button>
</form><h2>{label}</h2>
<dl><dt>Windup / active / recovery</dt><dd>{windup} / {active} / {recovery} ms</dd>
<dt>Earliest recast</dt><dd>{recast} ms</dd><dt>Stamina cost</dt><dd>{stamina}</dd>
<dt>Grounding</dt><dd>{ground}</dd></dl></main></body></html>"#,
        label = design.label, windup = design.windup_ms, active = design.active_ms,
        recovery = design.recovery_ms, recast = design.recast_ms, stamina = design.stamina_cost,
        ground = if design.requires_grounded { "Stable ground required" } else { "Ground or airborne" },
    )).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ability_keeps_engine_cost_and_respects_animation_lockout() {
        let slower = draft("earth", 50).unwrap();
        let faster = draft("earth", 200).unwrap();
        assert_eq!(slower.stamina_cost, faster.stamina_cost);
        assert!(slower.requires_grounded);
        assert!(slower.recast_ms >= slower.windup_ms + slower.active_ms + slower.recovery_ms);
        assert!(slower.recast_ms > faster.recast_ms);
        assert!(draft("earth", 0).is_none());
    }
}
