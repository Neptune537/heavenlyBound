//! Shared office state for the panel and the fortress renderer.

use std::cell::{Cell, RefCell};

use leptos::prelude::*;
use serde_json::{json, Value};

use crate::api::{request_json, sanitize_base_url, ApiError};
use crate::patrol::{AgentTelemetry, PatrolWorld, PendingOp, Phase, Telemetry};

pub const STORAGE_KEY: &str = "kuroshio_herdr_office_url";
const DEFAULT_LOCAL_URL: &str = "http://127.0.0.1:8899";

thread_local! {
    static WORLD: RefCell<PatrolWorld> = RefCell::new(PatrolWorld::new());
    static DATA: RefCell<OfficeData> = RefCell::new(OfficeData::default());
    static BASE: RefCell<String> = RefCell::new(String::new());
    static HOOKS: RefCell<Option<UiHooks>> = const { RefCell::new(None) };
    static LAST_BUMP: Cell<f64> = const { Cell::new(0.0) };
    static LAST_EXTERNAL: Cell<f64> = const { Cell::new(0.0) };
    static STREAM: RefCell<Option<web_sys::EventSource>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
pub struct UiHooks {
    pub data: RwSignal<OfficeData>,
    pub base: RwSignal<String>,
    pub selected: RwSignal<String>,
    pub tab: RwSignal<String>,
    pub notice: RwSignal<String>,
    pub syncing: RwSignal<bool>,
    pub embed: RwSignal<bool>,
    pub rev: RwSignal<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfficeData {
    pub workforce: Value,
    pub herdr: Value,
    pub blackboard: Value,
    pub cluster: Value,
    pub radio: Value,
    pub logs: Value,
    pub online: bool,
    pub error: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AgentView {
    pub id: &'static str,
    pub name: String,
    pub avatar: String,
    pub role: String,
    pub team: String,
    pub zone: &'static str,
    pub node: String,
    pub color: String,
    pub rig: &'static str,
    pub status: String,
    pub activity: String,
    pub last_directive: String,
    pub last_reply: String,
    pub x: f64,
    pub z: f64,
    pub heading: f64,
    pub is_leader: bool,
    pub is_moving: bool,
    pub thread_state: String,
    pub slices: u32,
    pub patrol_phase: &'static str,
    pub landmark: String,
    pub noted_issue: String,
    pub last_api_key: String,
    pub tasks_completed: u32,
    pub speech: String,
}

pub fn bind(hooks: UiHooks) {
    HOOKS.with(|slot| *slot.borrow_mut() = Some(hooks));
    let base = BASE.with(|b| b.borrow().clone());
    hooks.base.set(base);
    hooks.data.set(DATA.with(|d| d.borrow().clone()));
}

pub fn hooks() -> Option<UiHooks> {
    HOOKS.with(|slot| *slot.borrow())
}

pub fn set_notice(text: impl Into<String>) {
    let text = text.into();
    if let Some(hooks) = hooks() {
        hooks.notice.set(text);
    }
}

pub fn base_url() -> String {
    BASE.with(|b| b.borrow().clone())
}

pub fn resolve_initial_base() -> String {
    let Some(window) = web_sys::window() else {
        return String::new();
    };
    if let Ok(search) = window.location().search() {
        if let Some(value) = search
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| pair.strip_prefix("herdr=").or_else(|| pair.strip_prefix("herdr%3D")))
        {
            let clean = sanitize_base_url(&js_unescape(value));
            if !clean.is_empty() {
                return clean;
            }
        }
    }
    if let Ok(Some(storage)) = window.local_storage() {
        if let Ok(Some(saved)) = storage.get_item(STORAGE_KEY) {
            let clean = sanitize_base_url(&saved);
            if !clean.is_empty() {
                return clean;
            }
        }
    }
    match window.location().hostname().unwrap_or_default().as_str() {
        "localhost" | "127.0.0.1" | "[::1]" => DEFAULT_LOCAL_URL.to_string(),
        _ => String::new(),
    }
}

fn js_unescape(value: &str) -> String {
    js_sys::decode_uri_component(value)
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| value.to_string())
}

pub fn boot_base() {
    let base = resolve_initial_base();
    BASE.with(|b| *b.borrow_mut() = base.clone());
    if let Some(hooks) = hooks() {
        hooks.base.set(base);
    }
}

pub fn store_base(raw: &str) {
    let clean = sanitize_base_url(raw);
    BASE.with(|b| *b.borrow_mut() = clean.clone());
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            if clean.is_empty() {
                let _ = storage.remove_item(STORAGE_KEY);
            } else {
                let _ = storage.set_item(STORAGE_KEY, &clean);
            }
        }
    }
    if let Some(hooks) = hooks() {
        hooks.base.set(clean.clone());
        hooks.embed.set(false);
    }
    disconnect_stream();
}

pub fn select_agent(id: &str) {
    let known = lemuria_leptos_client::herdr_office::FORTRESS_STATIONS
        .iter()
        .any(|st| st.id == id);
    if known {
        if let Some(hooks) = hooks() {
            hooks.selected.set(id.to_string());
            hooks.tab.set("tab-workforce".into());
        }
    }
}

pub fn agents() -> Vec<AgentView> {
    let data = DATA.with(|d| d.borrow().clone());
    let world = WORLD.with(|w| {
        w.borrow()
            .sims
            .iter()
            .map(|sim| (sim.id, sim.clone()))
            .collect::<Vec<_>>()
    });
    lemuria_leptos_client::herdr_office::FORTRESS_STATIONS
        .iter()
        .filter_map(|st| {
            let sim = world.iter().find(|(id, _)| *id == st.id)?.1.clone();
            let live = data.workforce.get(st.id).cloned().unwrap_or(Value::Null);
            let status = live
                .get("status")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    if data.online {
                        "available".into()
                    } else {
                        "offline".into()
                    }
                });
            let thread = thread_for(&data.herdr, st.id);
            let thread_state = if sim.phase == Phase::Working {
                "running_slice".into()
            } else {
                thread
                    .get("state")
                    .and_then(Value::as_str)
                    .unwrap_or("parked")
                    .to_string()
            };
            let slices = thread
                .get("slices_executed")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u32
                + sim.tasks_completed;
            let landmark = lemuria_leptos_client::herdr_office::GAME_PATROL_LANDMARKS
                .get(sim.landmark_idx)
                .map(|lm| lm.label.to_string())
                .unwrap_or_else(|| st.zone.to_string());
            let speech = speech_for(&live, &sim, &landmark);
            Some(AgentView {
                id: st.id,
                name: text_field(&live, "name", st.name),
                avatar: text_field(&live, "avatar", st.avatar),
                role: text_field(&live, "role", st.role),
                team: text_field(&live, "team", st.team),
                zone: st.zone,
                node: text_field(&live, "node", st.node),
                color: text_field(&live, "color", st.color),
                rig: st.rig,
                status,
                activity: text_field(
                    &live,
                    "activity",
                    if data.online {
                        "Stationed in Atlantis Fortress"
                    } else {
                        "Herdr Office offline"
                    },
                ),
                last_directive: text_field(&live, "last_directive", ""),
                last_reply: if sim.last_op_reply.is_empty() {
                    text_field(&live, "last_reply", "")
                } else {
                    sim.last_op_reply.clone()
                },
                x: sim.x,
                z: sim.z,
                heading: sim.heading,
                is_leader: live
                    .get("is_leader")
                    .and_then(Value::as_bool)
                    .unwrap_or(st.is_leader),
                is_moving: sim.is_moving,
                thread_state,
                slices,
                patrol_phase: sim.phase.as_str(),
                landmark,
                noted_issue: sim.noted_issue.clone(),
                last_api_key: sim.last_api_key.clone(),
                tasks_completed: sim.tasks_completed,
                speech,
            })
        })
        .collect()
}

fn speech_for(live: &Value, sim: &crate::patrol::Sim, landmark: &str) -> String {
    if sim.visited_count == 0 {
        return text_field(live, "speech", "");
    }
    match sim.phase {
        Phase::Roaming => format!("Roaming → {landmark}"),
        Phase::Inspecting => format!("Noting: {}", if sim.noted_issue.is_empty() { landmark } else { &sim.noted_issue }),
        Phase::Returning => format!("Returning to PC: {}", if sim.noted_issue.is_empty() { landmark } else { &sim.noted_issue }),
        Phase::Working => format!("PC [{}]: {}", sim.last_api_key, if sim.noted_issue.is_empty() { landmark } else { &sim.noted_issue }),
        Phase::Complete if !sim.last_model.is_empty() => format!("Done ({}): {landmark}", sim.last_model),
        _ => text_field(live, "speech", ""),
    }
}

fn thread_for(herdr: &Value, id: &str) -> Value {
    herdr
        .get("threads")
        .and_then(Value::as_array)
        .and_then(|threads| {
            threads.iter().find(|t| {
                t.get("thread_id")
                    .or_else(|| t.get("agent_id"))
                    .and_then(Value::as_str)
                    .is_some_and(|key| key.eq_ignore_ascii_case(id))
            })
        })
        .cloned()
        .unwrap_or(Value::Null)
}

fn text_field(live: &Value, key: &str, fallback: &str) -> String {
    live.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

pub fn history() -> Vec<crate::patrol::GameOp> {
    WORLD.with(|w| w.borrow().history.clone())
}

pub fn patrol_enabled() -> bool {
    WORLD.with(|w| w.borrow().enabled)
}

pub async fn refresh_all() {
    let base = base_url();
    if let Some(hooks) = hooks() {
        hooks.syncing.set(true);
    }
    if base.is_empty() {
        let data = OfficeData {
            error: "No Herdr Office URL configured for remote host".into(),
            ..OfficeData::default()
        };
        store_data(data);
        if let Some(hooks) = hooks() {
            hooks.syncing.set(false);
        }
        update_hud();
        return;
    }
    let workforce = request_json(&base, "/api/workforce", None).await;
    let herdr = request_json(&base, "/api/herdr/status", None).await;
    let blackboard = request_json(&base, "/api/blackboard", None).await;
    let cluster = request_json(&base, "/api/cluster/health", None).await;
    let radio = request_json(&base, "/api/radio/status", None).await;
    let logs = request_json(&base, "/api/logs", None).await;
    let mut data = OfficeData::default();
    let mut any_ok = false;
    if let Ok(value) = workforce {
        data.workforce = value;
        any_ok = true;
    }
    if let Ok(value) = &herdr {
        data.herdr = value.clone();
        any_ok = true;
    }
    if let Ok(value) = blackboard {
        data.blackboard = value;
        any_ok = true;
    }
    if let Ok(value) = cluster {
        data.cluster = value;
        any_ok = true;
    }
    if let Ok(value) = radio {
        data.radio = value;
        any_ok = true;
    }
    if let Ok(value) = logs {
        data.logs = value;
        any_ok = true;
    }
    data.online = any_ok;
    if !any_ok {
        data.error = herdr
            .err()
            .map(|err| err.message)
            .unwrap_or_else(|| "Unable to reach Herdr Office".into());
    }
    store_data(data);
    if let Some(hooks) = hooks() {
        hooks.syncing.set(false);
    }
    update_hud();
}

fn store_data(data: OfficeData) {
    if let Some(hooks) = hooks() {
        hooks.data.set(data.clone());
    }
    DATA.with(|slot| *slot.borrow_mut() = data);
}

pub fn tick_patrol(now_ms: f64, wall_ms: f64, telemetry: Telemetry, from_game: bool) {
    if from_game {
        LAST_EXTERNAL.with(|cell| cell.set(wall_ms));
    } else if LAST_EXTERNAL.with(|cell| wall_ms - cell.get() < 400.0) {
        return;
    }
    let outcome = WORLD.with(|world| world.borrow_mut().tick(now_ms, wall_ms, &telemetry));
    let base = base_url();
    for op in outcome.ops {
        let telemetry = telemetry.clone();
        let base = base.clone();
        leptos::task::spawn_local(async move {
            dispatch_game_op(base, op, telemetry).await;
        });
    }
    if let Some(rows) = outcome.telemetry {
        let base = base_url();
        leptos::task::spawn_local(async move {
            post_telemetry(&base, &rows).await;
        });
    }
    bump(wall_ms);
    update_hud();
}

async fn dispatch_game_op(base: String, op: PendingOp, telemetry: Telemetry) {
    let agent_id = op.agent_id;
    let api_key = op.preferred_key;
    let body = crate::api::game_task_body(&op, &telemetry);
    let result = if base.is_empty() {
        Err(ApiError {
            status: 0,
            data: Value::Null,
            message: "offline".into(),
        })
    } else {
        request_json(&base, "/api/herdr/game-task", Some(&body)).await
    };
    let (model, reply, key) = match result {
        Ok(value) => (
            value
                .get("model_used")
                .and_then(Value::as_str)
                .unwrap_or(api_key)
                .to_string(),
            value
                .get("reply")
                .and_then(Value::as_str)
                .unwrap_or("Computer op completed.")
                .to_string(),
            value
                .get("api_key_used")
                .and_then(Value::as_str)
                .unwrap_or(api_key)
                .to_string(),
        ),
        Err(_) => (
            "local-desk-fallback".into(),
            format!("Queued {} fix locally.", op.zone_label),
            api_key.into(),
        ),
    };
    WORLD.with(|world| world.borrow_mut().finish_op(agent_id, &model, &reply, &key));
    if !base.is_empty() {
        if let Ok(board) = request_json(&base, "/api/blackboard", None).await {
            DATA.with(|data| data.borrow_mut().blackboard = board.clone());
            if let Some(hooks) = hooks() {
                hooks.data.update(|data| data.blackboard = board);
            }
        }
    }
    bump(js_sys::Date::now());
}

async fn post_telemetry(base: &str, rows: &[AgentTelemetry]) {
    if base.is_empty() {
        return;
    }
    let agents: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "agent_id": row.agent_id,
                "x": row.x,
                "z": row.z,
                "phase": row.phase,
                "zone_id": row.zone_id,
                "zone_label": row.zone_label,
                "noted_issue": row.noted_issue,
                "api_key_used": row.api_key_used,
                "tasks_completed": row.tasks_completed,
            })
        })
        .collect();
    let _ = request_json(base, "/api/herdr/agent-telemetry", Some(&json!({ "agents": agents }))).await;
}

fn bump(wall_ms: f64) {
    let last = LAST_BUMP.with(|cell| cell.get());
    if wall_ms - last < 200.0 {
        return;
    }
    LAST_BUMP.with(|cell| cell.set(wall_ms));
    if let Some(hooks) = hooks() {
        hooks.rev.update(|n| *n = n.wrapping_add(1));
    }
}

pub fn update_hud() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let online = DATA.with(|d| d.borrow().online);
    let count = lemuria_leptos_client::herdr_office::FORTRESS_STATIONS.len();
    let configured = !base_url().is_empty();
    if let Some(badge) = document.get_element_by_id("herdr-office-conn-badge") {
        let (text, color, border) = if !configured {
            ("UNCONFIGURED".to_string(), "#fbbf24", "#92400e")
        } else if online {
            let seq = DATA
                .with(|d| d.borrow().herdr.get("board_head_seq").and_then(serde_json::Value::as_u64))
                .unwrap_or(0);
            (format!("ONLINE · {count} AGENTS · SEQ #{seq}"), "#00ff9d", "#059669")
        } else {
            ("OFFLINE".to_string(), "#f87171", "#991b1b")
        };
        badge.set_text_content(Some(&text));
        let _ = badge.set_attribute(
            "style",
            &format!("margin-left:auto;font-size:11px;padding:3px 8px;border-radius:6px;background:rgba(67,212,229,0.12);color:{color};border:1px solid {border}"),
        );
    }
    if let Some(button) = document.get_element_by_id("herdr-office-hud-btn") {
        let text = if !configured {
            "🏢 Kuroshio Boardroom".to_string()
        } else if online {
            format!("🏢 Kuroshio Boardroom · Live ({count})")
        } else {
            "🏢 Kuroshio Boardroom · Offline".to_string()
        };
        button.set_text_content(Some(&text));
    }
}

pub fn toggle_patrol() {
    let notice = WORLD.with(|world| {
        let enabled = world.borrow().enabled;
        world.borrow_mut().set_enabled(!enabled).to_string()
    });
    set_notice(notice);
    bump(js_sys::Date::now());
}

pub fn audit_now(agent_id: &str) {
    let op = WORLD.with(|world| world.borrow_mut().trigger_audit(agent_id));
    if let Some(op) = op {
        let label = op.zone_label;
        let id = op.agent_id;
        let base = base_url();
        leptos::task::spawn_local(async move {
            dispatch_game_op(base, op, Telemetry::default()).await;
        });
        set_notice(format!("Dispatched desk API op for {id} ({label})"));
    }
}

pub async fn post_action(path: &str, body: Value) -> Result<Value, ApiError> {
    let base = base_url();
    let value = request_json(&base, path, Some(&body)).await?;
    if let Some(status) = value.get("status").cloned() {
        DATA.with(|data| data.borrow_mut().herdr = status.clone());
        if let Some(hooks) = hooks() {
            hooks.data.update(|data| data.herdr = status);
        }
    }
    if let Some(workforce) = value.get("workforce").cloned() {
        DATA.with(|data| {
            data.borrow_mut().workforce = workforce.clone();
            data.borrow_mut().online = true;
        });
        if let Some(hooks) = hooks() {
            hooks.data.update(|data| {
                data.workforce = workforce;
                data.online = true;
            });
        }
    }
    if let Some(items) = value.get("items").cloned() {
        DATA.with(|data| data.borrow_mut().blackboard = items.clone());
        if let Some(hooks) = hooks() {
            hooks.data.update(|data| data.blackboard = items);
        }
    }
    Ok(value)
}

pub fn connect_stream() {
    let base = base_url();
    if base.is_empty() || STREAM.with(|slot| slot.borrow().is_some()) {
        return;
    }
    let Ok(source) = web_sys::EventSource::new(&format!("{base}/api/herdr/stream")) else {
        return;
    };
    let on_message = wasm_bindgen::closure::Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
        let Some(text) = event.data().as_string() else {
            return;
        };
        let Ok(payload) = serde_json::from_str::<Value>(&text) else {
            return;
        };
        if payload.get("type").and_then(Value::as_str) == Some("holodeck_updated") {
            if let Some(holodeck) = payload.get("holodeck").cloned() {
                store_holodeck(holodeck);
            }
            return;
        }
        if let Some(status) = payload.get("status").filter(|v| v.is_object()).cloned() {
            DATA.with(|data| {
                data.borrow_mut().herdr = status.clone();
                data.borrow_mut().online = true;
            });
            if let Some(hooks) = hooks() {
                hooks.data.update(|data| {
                    data.herdr = status;
                    data.online = true;
                });
            }
            update_hud();
        } else {
            leptos::task::spawn_local(refresh_all());
        }
    }) as Box<dyn FnMut(web_sys::MessageEvent)>);
    source.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();
    let on_error = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
        disconnect_stream();
    }) as Box<dyn FnMut()>);
    source.set_onerror(Some(on_error.as_ref().unchecked_ref()));
    on_error.forget();
    STREAM.with(|slot| *slot.borrow_mut() = Some(source));
}

pub fn disconnect_stream() {
    STREAM.with(|slot| {
        if let Some(source) = slot.borrow_mut().take() {
            source.close();
        }
    });
}

pub fn on_console_open(agent_id: Option<String>) {
    if let Some(id) = agent_id {
        select_agent(&id);
    }
    leptos::task::spawn_local(async {
        refresh_all().await;
        connect_stream();
    });
}

pub fn on_console_close() {
    disconnect_stream();
}

fn default_holodeck() -> Value {
    json!({
        "preset_id": "holodeck_grid",
        "program_name": "Holodeck Grid 00 — Standby",
        "sky_top": [0.02, 0.024, 0.043],
        "sky_bottom": [0.015, 0.018, 0.032],
        "floor_color": [0.02, 0.025, 0.04],
        "grid_color": [0.96, 0.62, 0.04],
        "grid_opacity": 0.95,
        "arch_visible": true,
        "frozen": false,
        "safety_protocols": true,
        "gravity_g": 1.0,
        "siren_hz": 432.0,
        "rt60_s": 0.62,
        "entities": []
    })
}

thread_local! {
    static HOLODECK: RefCell<Value> = RefCell::new(default_holodeck());
}

fn store_holodeck(value: Value) {
    HOLODECK.with(|slot| *slot.borrow_mut() = value);
}

pub async fn get_holodeck_state() -> Value {
    let base = base_url();
    if !base.is_empty() {
        if let Ok(state) = request_json(&base, "/api/studio/holodeck/state", None).await {
            if state.get("program_name").and_then(Value::as_str).is_some() {
                store_holodeck(state.clone());
                return state;
            }
        }
    }
    HOLODECK.with(|slot| slot.borrow().clone())
}

pub async fn materialize_holodeck(payload: Value) -> Value {
    let base = base_url();
    if !base.is_empty() {
        if let Ok(response) = request_json(
            &base,
            "/api/studio/holodeck/materialize",
            Some(&payload),
        )
        .await
        {
            if let Some(holodeck) = response.get("holodeck").cloned() {
                store_holodeck(holodeck);
                let name = response
                    .pointer("/holodeck/program_name")
                    .and_then(Value::as_str)
                    .unwrap_or("program");
                let model = response
                    .get("model_used")
                    .and_then(Value::as_str)
                    .unwrap_or("matrix");
                set_notice(format!("Holodeck materialized: {name} ({model})"));
                return response;
            }
        }
    }
    json!({
        "success": false,
        "holodeck": HOLODECK.with(|slot| slot.borrow().clone())
    })
}

pub async fn update_holodeck_state(patch: Value) -> Value {
    HOLODECK.with(|slot| {
        let mut current = slot.borrow().clone();
        if let (Some(dst), Some(src)) = (current.as_object_mut(), patch.as_object()) {
            for (key, value) in src {
                dst.insert(key.clone(), value.clone());
            }
        }
        *slot.borrow_mut() = current;
    });
    let base = base_url();
    if !base.is_empty() {
        if let Ok(response) = request_json(&base, "/api/studio/holodeck/state", Some(&patch)).await {
            if let Some(holodeck) = response.get("holodeck").cloned() {
                store_holodeck(holodeck);
            }
            return response;
        }
    }
    json!({
        "success": true,
        "holodeck": HOLODECK.with(|slot| slot.borrow().clone())
    })
}

pub fn start_background_sync() {
    leptos::task::spawn_local(refresh_all());
}

use wasm_bindgen::JsCast;
