//! Pure-Rust HeavenlyBound HTTP static server & authoritative multiplayer WebSocket world relay.

mod ability_lab;
mod flight_log;
mod orbital_lab;

use axum::{
    body::Body,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path as AxumPath, State,
    },
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::{mpsc, Mutex};
use uuid::Uuid;

pub type PeerTx = mpsc::UnboundedSender<Message>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BossState {
    pub hp: i64,
    #[serde(rename = "maxHp")]
    pub max_hp: i64,
    pub defeated: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SealsState {
    pub water_seal: bool,
    pub fire_seal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatEntry {
    pub id: u64,
    pub sender: String,
    pub callsign: String,
    pub sector: String,
    pub text: String,
    #[serde(rename = "sentAt")]
    pub sent_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub bosses: HashMap<String, BossState>,
    pub chests: HashMap<String, Value>,
    pub doors: HashMap<String, Value>,
    pub seals: SealsState,
    pub chat: VecDeque<ChatEntry>,
    #[serde(rename = "combatSeq")]
    pub combat_seq: u64,
}

impl Default for WorldState {
    fn default() -> Self {
        let mut bosses = HashMap::new();
        bosses.insert(
            "seraph_guardian".to_string(),
            BossState {
                hp: 1000,
                max_hp: 1000,
                defeated: false,
            },
        );
        Self {
            bosses,
            chests: HashMap::new(),
            doors: HashMap::new(),
            seals: SealsState::default(),
            chat: VecDeque::new(),
            combat_seq: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub id: String,
    pub callsign: String,
    pub sector: String,
    #[serde(rename = "activeHero")]
    pub active_hero: String,
    #[serde(rename = "isShip")]
    pub is_ship: bool,
    #[serde(rename = "lastSeen")]
    pub last_seen: u64,
    #[serde(skip)]
    pub last_chat_at: u64,
    #[serde(skip)]
    pub last_combat_at: u64,
}

pub struct WorldHub {
    pub peers: HashMap<String, (PeerInfo, PeerTx)>,
    pub state: WorldState,
    pub chat_seq: u64,
}

impl Default for WorldHub {
    fn default() -> Self {
        Self {
            peers: HashMap::new(),
            state: WorldState::default(),
            chat_seq: 0,
        }
    }
}

pub struct ServerAppState {
    pub dist_dir: PathBuf,
    pub hub: Mutex<WorldHub>,
    pub radio_upstreams: Vec<String>,
    pub office_upstream: String,
    pub http_client: reqwest::Client,
    pub stream_client: reqwest::Client,
}

fn resolve_screen_pi_ip_from_arp() -> Option<String> {
    let arp = std::fs::read_to_string("/proc/net/arp").ok()?;
    for line in arp.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 4
            && cols[2] != "0x0"
            && cols[3].eq_ignore_ascii_case("d8:3a:dd:6a:ca:c4")
        {
            return Some(cols[0].to_string());
        }
    }
    None
}

fn default_radio_upstreams() -> Vec<String> {
    let mut upstreams = Vec::new();
    if let Some(ip) = resolve_screen_pi_ip_from_arp() {
        upstreams.push(format!("http://{ip}:8082"));
    }
    for candidate in [
        "http://10.0.0.59:8082",
        "http://10.0.0.60:8082",
        "https://radio.tr7n7t7.com",
        "http://127.0.0.1:8082",
    ] {
        if !upstreams.iter().any(|u| u == candidate) {
            upstreams.push(candidate.to_string());
        }
    }
    upstreams
}

impl ServerAppState {
    pub fn new(dist_dir: PathBuf) -> Arc<Self> {
        let radio_upstreams = std::env::var("RADIO_UPSTREAM")
            .ok()
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().trim_end_matches('/').to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .filter(|v| !v.is_empty())
            .unwrap_or_else(default_radio_upstreams);
        let office_upstream = std::env::var("OFFICE_UPSTREAM")
            .unwrap_or_else(|_| "http://127.0.0.1:8899".to_string());
        Self::with_radio_upstreams(dist_dir, radio_upstreams, office_upstream)
    }

    pub fn with_radio_upstream(dist_dir: PathBuf, radio_upstream: impl Into<String>) -> Arc<Self> {
        Self::with_upstreams(dist_dir, radio_upstream, "http://127.0.0.1:8899")
    }

    pub fn with_upstreams(
        dist_dir: PathBuf,
        radio_upstream: impl Into<String>,
        office_upstream: impl Into<String>,
    ) -> Arc<Self> {
        let single = radio_upstream.into().trim_end_matches('/').to_string();
        Self::with_radio_upstreams(dist_dir, vec![single], office_upstream)
    }

    pub fn with_radio_upstreams(
        dist_dir: PathBuf,
        radio_upstreams: Vec<String>,
        office_upstream: impl Into<String>,
    ) -> Arc<Self> {
        let http_client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_millis(450))
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let stream_client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_millis(450))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Arc::new(Self {
            dist_dir,
            hub: Mutex::new(WorldHub::default()),
            radio_upstreams: radio_upstreams
                .into_iter()
                .map(|u| u.trim().trim_end_matches('/').to_string())
                .filter(|u| !u.is_empty())
                .collect(),
            office_upstream: office_upstream.into().trim_end_matches('/').to_string(),
            http_client,
            stream_client,
        })
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn send_json(tx: &PeerTx, payload: &Value) {
    if let Ok(text) = serde_json::to_string(payload) {
        let _ = tx.send(Message::Text(text));
    }
}

fn broadcast_json(hub: &WorldHub, payload: &Value, exclude_id: Option<&str>) {
    if let Ok(text) = serde_json::to_string(payload) {
        for (id, (_, tx)) in &hub.peers {
            if exclude_id != Some(id.as_str()) {
                let _ = tx.send(Message::Text(text.clone()));
            }
        }
    }
}

fn presence_snapshot(hub: &WorldHub) -> Value {
    let players: Vec<&PeerInfo> = hub.peers.values().map(|(info, _)| info).collect();
    json!({
        "type": "PRESENCE_SNAPSHOT",
        "players": players,
    })
}

fn valid_combat_element(el: &str) -> bool {
    matches!(el, "water" | "fire" | "earth" | "air")
}

fn valid_combat_skill(sk: &str) -> bool {
    matches!(sk, "stance" | "strike" | "guard" | "counter" | "burst" | "seal")
}

async fn handle_client_text(state: &Arc<ServerAppState>, peer_id: &str, raw: &str) {
    let Ok(msg) = serde_json::from_str::<Value>(raw) else {
        return;
    };
    let Some(msg_type) = msg.get("type").and_then(Value::as_str) else {
        return;
    };
    let now = now_ms();
    let mut hub = state.hub.lock().await;
    if !hub.peers.contains_key(peer_id) {
        return;
    }

    match msg_type {
        "HELLO" | "FRAME_UPDATE" => {
            let (callsign, sector, active_hero, is_ship, tx_clone) = {
                let (peer, tx) = hub.peers.get_mut(peer_id).unwrap();
                peer.last_seen = now;
                if let Some(c) = msg.get("callsign").and_then(Value::as_str) {
                    let t = c.trim();
                    if !t.is_empty() {
                        peer.callsign = t.chars().take(32).collect();
                    }
                }
                if let Some(s) = msg.get("sector").and_then(Value::as_str) {
                    let t = s.trim();
                    if !t.is_empty() {
                        peer.sector = t.chars().take(32).collect();
                    }
                }
                if let Some(h) = msg.get("activeHero").and_then(Value::as_str) {
                    peer.active_hero = h.to_string();
                }
                if let Some(ship) = msg.get("isShip").and_then(Value::as_bool) {
                    peer.is_ship = ship;
                }
                (
                    peer.callsign.clone(),
                    peer.sector.clone(),
                    peer.active_hero.clone(),
                    peer.is_ship,
                    tx.clone(),
                )
            };

            if msg_type == "HELLO" {
                send_json(&tx_clone, &json!({ "type": "WORLD_STATE", "state": hub.state }));
                let snap = presence_snapshot(&hub);
                broadcast_json(&hub, &snap, None);
            } else {
                let frame = json!({
                    "type": "FRAME_UPDATE",
                    "sender": peer_id,
                    "callsign": callsign,
                    "x": msg.get("x").and_then(Value::as_f64).unwrap_or(0.0),
                    "y": msg.get("y").and_then(Value::as_f64).unwrap_or(0.0),
                    "z": msg.get("z").and_then(Value::as_f64).unwrap_or(0.0),
                    "heading": msg.get("heading").and_then(Value::as_f64).unwrap_or(0.0),
                    "pitch": msg.get("pitch").and_then(Value::as_f64).unwrap_or(0.0),
                    "isShip": is_ship,
                    "sector": sector,
                    "activeHero": active_hero,
                });
                broadcast_json(&hub, &frame, Some(peer_id));
            }
        }
        "WORLD_ACTION" => {
            let callsign = hub.peers.get(peer_id).map(|(p, _)| p.callsign.clone()).unwrap_or_default();
            if let Some((p, _)) = hub.peers.get_mut(peer_id) {
                p.last_seen = now;
            }
            match msg.get("action").and_then(Value::as_str) {
                Some("DAMAGE_BOSS") => {
                    if let Some(boss_id) = msg.get("bossId").and_then(Value::as_str) {
                        let dmg = msg.get("amount").and_then(Value::as_f64).unwrap_or(0.0).max(0.0) as i64;
                        let entry = hub.state.bosses.entry(boss_id.to_string()).or_insert(BossState {
                            hp: 1000,
                            max_hp: 1000,
                            defeated: false,
                        });
                        entry.hp = (entry.hp - dmg).max(0);
                        entry.defeated = entry.hp == 0;
                    }
                }
                Some("UNLOCK_CHEST") => {
                    if let Some(chest_id) = msg.get("chestId").and_then(Value::as_str) {
                        hub.state.chests.insert(chest_id.to_string(), json!({ "unlocked": true, "by": callsign }));
                    }
                }
                Some("TOGGLE_DOOR") => {
                    if let Some(door_id) = msg.get("doorId").and_then(Value::as_str) {
                        let prev = hub.state.doors.get(door_id).and_then(|v| v.get("open")).and_then(Value::as_bool).unwrap_or(false);
                        hub.state.doors.insert(door_id.to_string(), json!({ "open": !prev, "by": callsign }));
                    }
                }
                _ => {}
            }
            let ws_msg = json!({ "type": "WORLD_STATE", "state": hub.state });
            broadcast_json(&hub, &ws_msg, None);
        }
        "CHAT_MESSAGE" => {
            let text_raw = msg.get("text").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let has_control = text_raw.chars().any(|c| (c as u32) < 0x20 || (c as u32) == 0x7f);
            let tx_clone = hub.peers.get(peer_id).unwrap().1.clone();
            if text_raw.is_empty() || text_raw.chars().count() > 500 || has_control {
                send_json(&tx_clone, &json!({ "type": "CHAT_REJECTED", "reason": "Message must be 1-500 printable characters" }));
                return;
            }
            let (callsign, sector) = {
                let (peer, _) = hub.peers.get_mut(peer_id).unwrap();
                peer.last_seen = now;
                if peer.last_chat_at > 0 && now.saturating_sub(peer.last_chat_at) < 500 {
                    send_json(&tx_clone, &json!({ "type": "CHAT_REJECTED", "reason": "Chat rate limit exceeded" }));
                    return;
                }
                peer.last_chat_at = now;
                (peer.callsign.clone(), peer.sector.clone())
            };
            hub.chat_seq += 1;
            let entry = ChatEntry {
                id: hub.chat_seq,
                sender: peer_id.to_string(),
                callsign: callsign.clone(),
                sector: sector.clone(),
                text: text_raw.clone(),
                sent_at: now,
            };
            hub.state.chat.push_back(entry.clone());
            while hub.state.chat.len() > 50 {
                hub.state.chat.pop_front();
            }
            broadcast_json(&hub, &json!({
                "type": "CHAT_MESSAGE",
                "id": entry.id,
                "sender": entry.sender,
                "callsign": entry.callsign,
                "sector": entry.sector,
                "text": entry.text,
                "sentAt": entry.sent_at,
            }), None);
        }
        "COMBAT_INTENT" => {
            let tx_clone = hub.peers.get(peer_id).unwrap().1.clone();
            let element = msg.get("element").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
            let skill = msg.get("skill").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
            let target = msg.get("target").and_then(Value::as_str).map(|s| s.trim().chars().take(48).collect::<String>()).unwrap_or_else(|| "field".into());
            let px = msg.get("pos_x").and_then(Value::as_f64);
            let pz = msg.get("pos_z").and_then(Value::as_f64);

            if !valid_combat_element(&element) {
                send_json(&tx_clone, &json!({ "type": "COMBAT_REJECTED", "reason": "Unknown elemental discipline" }));
                return;
            }
            if !valid_combat_skill(&skill) {
                send_json(&tx_clone, &json!({ "type": "COMBAT_REJECTED", "reason": "Unknown combat skill" }));
                return;
            }
            let (Some(px), Some(pz)) = (px, pz) else {
                send_json(&tx_clone, &json!({ "type": "COMBAT_REJECTED", "reason": "Coordinates out of bounds" }));
                return;
            };
            if !px.is_finite() || !pz.is_finite() || px.abs() > 10_000.0 || pz.abs() > 10_000.0 {
                send_json(&tx_clone, &json!({ "type": "COMBAT_REJECTED", "reason": "Coordinates out of bounds" }));
                return;
            }
            let (callsign, sector) = {
                let (peer, _) = hub.peers.get_mut(peer_id).unwrap();
                peer.last_seen = now;
                if peer.last_combat_at > 0 && now.saturating_sub(peer.last_combat_at) < 250 {
                    send_json(&tx_clone, &json!({ "type": "COMBAT_REJECTED", "reason": "Combat intent cooldown active" }));
                    return;
                }
                peer.last_combat_at = now;
                (peer.callsign.clone(), peer.sector.clone())
            };

            if target == "water_seal" && element == "water" {
                hub.state.seals.water_seal = true;
            } else if target == "fire_seal" && element == "fire" {
                hub.state.seals.fire_seal = true;
            } else if target == "guardian" || target == "seraph_guardian" {
                let dmg = match skill.as_str() {
                    "burst" => 120,
                    "strike" => 55,
                    "counter" => 35,
                    _ => 0,
                };
                if dmg > 0 {
                    if let Some(boss) = hub.state.bosses.get_mut("seraph_guardian") {
                        boss.hp = (boss.hp - dmg).max(0);
                        boss.defeated = boss.hp == 0;
                    }
                }
            }
            hub.state.combat_seq += 1;
            let seq = hub.state.combat_seq;
            broadcast_json(&hub, &json!({
                "type": "COMBAT_EVENT",
                "seq": seq,
                "sender": peer_id,
                "callsign": callsign,
                "sector": sector,
                "element": element,
                "skill": skill,
                "target": target,
                "pos_x": px,
                "pos_z": pz,
                "accepted": true,
                "state": hub.state,
            }), None);
        }
        _ => {}
    }
}

async fn handle_socket(socket: WebSocket, state: Arc<ServerAppState>) {
    let id = format!("peer-{}", &Uuid::new_v4().to_string()[..8]);
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    {
        let mut hub = state.hub.lock().await;
        hub.peers.insert(
            id.clone(),
            (
                PeerInfo {
                    id: id.clone(),
                    callsign: id.clone(),
                    sector: "Houston".into(),
                    active_hero: "Seraph".into(),
                    is_ship: false,
                    last_seen: now_ms(),
                    last_chat_at: 0,
                    last_combat_at: 0,
                },
                tx,
            ),
        );
    }

    let (mut ws_tx, mut ws_rx) = socket.split();
    let writer = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_tx.send(msg).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = ws_rx.next().await {
        match msg {
            Message::Text(text) => handle_client_text(&state, &id, &text).await,
            Message::Close(_) => break,
            _ => {}
        }
    }

    {
        let mut hub = state.hub.lock().await;
        hub.peers.remove(&id);
        let snap = presence_snapshot(&hub);
        broadcast_json(&hub, &snap, None);
    }
    writer.abort();
}

async fn get_health(State(state): State<Arc<ServerAppState>>) -> Json<Value> {
    let hub = state.hub.lock().await;
    Json(json!({ "ok": true, "clients": hub.peers.len() }))
}

async fn get_presence(State(state): State<Arc<ServerAppState>>) -> Json<Value> {
    let hub = state.hub.lock().await;
    let players: Vec<&PeerInfo> = hub.peers.values().map(|(p, _)| p).collect();
    Json(json!({ "players": players, "worldState": hub.state }))
}

async fn ws_upgrade_route(ws: WebSocketUpgrade, State(state): State<Arc<ServerAppState>>) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn root_or_ws(ws: Option<WebSocketUpgrade>, State(state): State<Arc<ServerAppState>>) -> Response {
    if let Some(upgrade) = ws {
        return upgrade.on_upgrade(move |socket| handle_socket(socket, state));
    }
    serve_relative_asset(&state.dist_dir, "index.html").await
}

async fn static_asset(
    AxumPath(path): AxumPath<String>,
    State(state): State<Arc<ServerAppState>>,
) -> Response {
    serve_relative_asset(&state.dist_dir, &path).await
}

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("json") => "application/json; charset=utf-8",
        Some("glb") => "model/gltf-binary",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}

async fn serve_relative_asset(dist_dir: &Path, rel: &str) -> Response {
    let clean_rel = rel.trim_start_matches('/');
    if clean_rel.is_empty()
        || clean_rel.contains("..")
        || clean_rel.contains('\\')
        || clean_rel.to_ascii_lowercase().contains("%2e")
    {
        return (StatusCode::BAD_REQUEST, "Invalid path").into_response();
    }
    let Ok(base) = tokio::fs::canonicalize(dist_dir).await else {
        return (StatusCode::NOT_FOUND, "Dist root unavailable").into_response();
    };
    let mut candidate = base.join(clean_rel);
    if candidate.is_dir() {
        candidate = candidate.join("index.html");
    }
    let Ok(resolved) = tokio::fs::canonicalize(&candidate).await else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    if !resolved.starts_with(&base) {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }
    let Ok(bytes) = tokio::fs::read(&resolved).await else {
        return (StatusCode::NOT_FOUND, "Read failed").into_response();
    };
    let ctype = content_type_for(&resolved);
    let mut resp = Response::new(Body::from(bytes));
    resp.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(ctype));
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    resp
}

async fn proxy_radio_status(State(state): State<Arc<ServerAppState>>) -> Response {
    let mut last_error: Option<String> = None;
    let mut last_status: Option<u16> = None;
    for base in &state.radio_upstreams {
        let target = format!("{base}/api/status");
        match state.http_client.get(&target).send().await {
            Ok(upstream) if upstream.status().is_success() => {
                let content_type = upstream
                    .headers()
                    .get(header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("application/json; charset=utf-8")
                    .to_string();
                match upstream.bytes().await {
                    Ok(bytes) => {
                        let mut resp = Response::new(Body::from(bytes));
                        if let Ok(hv) = HeaderValue::from_str(&content_type) {
                            resp.headers_mut().insert(header::CONTENT_TYPE, hv);
                        }
                        resp.headers_mut()
                            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache, no-store"));
                        return resp;
                    }
                    Err(err) => last_error = Some(err.to_string()),
                }
            }
            Ok(upstream) => last_status = Some(upstream.status().as_u16()),
            Err(err) => last_error = Some(err.to_string()),
        }
    }
    if let Some(code) = last_status {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "unavailable", "upstream_status": code })),
        )
            .into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "unavailable", "error": last_error.unwrap_or_else(|| "no radio upstreams configured".into()) })),
        )
            .into_response()
    }
}

async fn proxy_radio_live(State(state): State<Arc<ServerAppState>>) -> Response {
    let mut last_error: Option<String> = None;
    for base in &state.radio_upstreams {
        let target = format!("{base}/live.mp3");
        match state.stream_client.get(&target).send().await {
            Ok(upstream) if upstream.status().is_success() => {
                let content_type = upstream
                    .headers()
                    .get(header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("audio/mpeg")
                    .to_string();
                let content_len = upstream.headers().get(header::CONTENT_LENGTH).cloned();
                let mut resp = Response::new(Body::from_stream(upstream.bytes_stream()));
                if let Ok(hv) = HeaderValue::from_str(&content_type) {
                    resp.headers_mut().insert(header::CONTENT_TYPE, hv);
                }
                if let Some(len) = content_len {
                    resp.headers_mut().insert(header::CONTENT_LENGTH, len);
                }
                resp.headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache, no-store"));
                resp.headers_mut()
                    .insert(header::PRAGMA, HeaderValue::from_static("no-cache"));
                resp.headers_mut()
                    .insert(header::ACCEPT_RANGES, HeaderValue::from_static("none"));
                resp.headers_mut()
                    .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
                resp.headers_mut().insert(
                    header::HeaderName::from_static("cross-origin-resource-policy"),
                    HeaderValue::from_static("cross-origin"),
                );
                return resp;
            }
            Ok(upstream) => last_error = Some(format!("upstream returned {}", upstream.status())),
            Err(err) => last_error = Some(err.to_string()),
        }
    }
    (
        StatusCode::SERVICE_UNAVAILABLE,
        format!("Radio stream unavailable: {}", last_error.unwrap_or_else(|| "no upstreams".into())),
    )
        .into_response()
}

async fn proxy_office_upstream(
    state: &ServerAppState,
    path: &str,
    default_content_type: &str,
) -> Response {
    let target = format!("{}{}", state.office_upstream, path);
    match state.http_client.get(&target).send().await {
        Ok(upstream) if upstream.status().is_success() => {
            let content_type = upstream
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or(default_content_type)
                .to_string();
            match upstream.bytes().await {
                Ok(bytes) => {
                    let mut resp = Response::new(Body::from(bytes));
                    if let Ok(hv) = HeaderValue::from_str(&content_type) {
                        resp.headers_mut().insert(header::CONTENT_TYPE, hv);
                    }
                    resp.headers_mut()
                        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache, no-store"));
                    resp.headers_mut()
                        .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
                    resp
                }
                Err(err) => (
                    StatusCode::SERVICE_UNAVAILABLE,
                    format!("Office upstream read failed: {err}"),
                )
                    .into_response(),
            }
        }
        Ok(upstream) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("Office upstream returned {}", upstream.status()),
        )
            .into_response(),
        Err(err) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("Office upstream unavailable: {err}"),
        )
            .into_response(),
    }
}

async fn proxy_office_grafana_wall(State(state): State<Arc<ServerAppState>>) -> Response {
    proxy_office_upstream(&state, "/api/grafana/wall.png", "image/png").await
}

async fn proxy_office_blackboard_wall(State(state): State<Arc<ServerAppState>>) -> Response {
    proxy_office_upstream(&state, "/api/blackboard/wall.png", "image/png").await
}

async fn proxy_office_grafana_page(State(state): State<Arc<ServerAppState>>) -> Response {
    proxy_office_upstream(&state, "/grafana", "text/html; charset=utf-8").await
}

async fn proxy_office_metrics(State(state): State<Arc<ServerAppState>>) -> Response {
    proxy_office_upstream(&state, "/metrics", "text/plain; version=0.0.4; charset=utf-8").await
}

async fn proxy_venture_path(state: Arc<ServerAppState>, headers: HeaderMap, path: &'static str) -> Response {
    let Some(auth) = headers.get(header::AUTHORIZATION) else { return StatusCode::UNAUTHORIZED.into_response() };
    let Ok(office_url) = reqwest::Url::parse(&state.office_upstream) else { return StatusCode::SERVICE_UNAVAILABLE.into_response() };
    if office_url.scheme() != "http" || !matches!(office_url.host_str(), Some("127.0.0.1" | "localhost" | "::1" | "[::1]")) {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let target = format!("{}/api/office/venture/{path}", state.office_upstream);
    match state.http_client.get(target).header(header::AUTHORIZATION, auth.clone()).send().await {
        Ok(upstream) => {
            let status = upstream.status();
            match upstream.bytes().await {
                Ok(bytes) => {
                    let mut response = Response::new(Body::from(bytes));
                    *response.status_mut() = status;
                    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
                    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                    response
                }
                Err(_) => StatusCode::BAD_GATEWAY.into_response(),
            }
        }
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

async fn proxy_venture_strategic(State(state): State<Arc<ServerAppState>>, headers: HeaderMap) -> Response {
    proxy_venture_path(state, headers, "strategic").await
}

async fn proxy_venture_spatial(State(state): State<Arc<ServerAppState>>, headers: HeaderMap) -> Response {
    proxy_venture_path(state, headers, "spatial").await
}

async fn proxy_office_lite_app(State(state): State<Arc<ServerAppState>>) -> Response {
    proxy_office_upstream(&state, "/index.html?embed=heavenlybound", "text/html; charset=utf-8").await
}

pub fn build_router(state: Arc<ServerAppState>) -> Router {
    Router::new()
        .route("/health", get(get_health))
        .route("/api/radio/status", get(proxy_radio_status))
        .route("/api/radio/live.mp3", get(proxy_radio_live))
        .route("/api/office/grafana-wall.png", get(proxy_office_grafana_wall))
        .route("/api/office/blackboard-wall.png", get(proxy_office_blackboard_wall))
        .route("/api/office/grafana", get(proxy_office_grafana_page))
        .route("/api/office/metrics", get(proxy_office_metrics))
        .route("/api/venture/strategic", get(proxy_venture_strategic))
        .route("/api/venture/spatial", get(proxy_venture_spatial))
        .route("/lite", get(proxy_office_lite_app))
        .route("/lite/", get(proxy_office_lite_app))
        .route("/orbital-lab", get(orbital_lab::page))
        .route("/ability-lab", get(ability_lab::page))
        .route("/flight-log", get(flight_log::show).post(flight_log::add))
        .route("/flight-log/remove", axum::routing::post(flight_log::remove))
        .route("/presence", get(get_presence))
        .route("/ws", get(ws_upgrade_route))
        .route("/", get(root_or_ws))
        .route("/*path", get(static_asset))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;
    use tokio_tungstenite::{connect_async, tungstenite::Message as TMsg};

    async fn read_msg_of_type(
        rx: &mut futures_util::stream::SplitStream<tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>>,
        expected: &str,
    ) -> Value {
        for _ in 0..16 {
            let frame = tokio::time::timeout(std::time::Duration::from_secs(3), rx.next())
                .await
                .expect("ws timeout")
                .expect("stream end")
                .expect("ws error");
            if let TMsg::Text(txt) = frame {
                let val: Value = serde_json::from_str(&txt).unwrap();
                if val.get("type").and_then(Value::as_str) == Some(expected) {
                    return val;
                }
            }
        }
        panic!("expected ws message {expected}");
    }

    #[tokio::test]
    async fn world_server_relays_frames_chat_combat_and_static_dist() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let dist_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist");
        let state = ServerAppState::new(dist_dir.clone());
        let router = build_router(state);
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let base_http = format!("http://{addr}");
        let health_bytes = reqwest::get(format!("{base_http}/health")).await.unwrap().bytes().await.unwrap();
        let health: Value = serde_json::from_slice(&health_bytes).unwrap();
        assert_eq!(health["ok"], Value::Bool(true));

        let resp_index = reqwest::get(format!("{base_http}/")).await.unwrap();
        assert_eq!(resp_index.status(), StatusCode::OK);
        let resp_traversal = reqwest::get(format!("{base_http}/../Cargo.toml")).await.unwrap();
        assert!(matches!(resp_traversal.status(), StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND));
        assert_eq!(serve_relative_asset(&dist_dir, "../Cargo.toml").await.status(), StatusCode::BAD_REQUEST);

        let (ws_a, _) = connect_async(format!("ws://{addr}/")).await.unwrap();
        let (ws_b, _) = connect_async(format!("ws://{addr}/ws")).await.unwrap();
        let (mut tx_a, mut rx_a) = ws_a.split();
        let (mut tx_b, mut rx_b) = ws_b.split();

        tx_a.send(TMsg::Text(r#"{"type":"HELLO","callsign":"Alice","sector":"Atlantis"}"#.into())).await.unwrap();
        let _ = read_msg_of_type(&mut rx_a, "WORLD_STATE").await;
        tx_b.send(TMsg::Text(r#"{"type":"HELLO","callsign":"Bob","sector":"Atlantis"}"#.into())).await.unwrap();
        let snap = read_msg_of_type(&mut rx_a, "PRESENCE_SNAPSHOT").await;
        assert_eq!(snap["players"].as_array().unwrap().len(), 2);

        tx_a.send(TMsg::Text(r#"{"type":"FRAME_UPDATE","x":12,"y":3,"z":-5,"heading":1.2}"#.into())).await.unwrap();
        let frame = read_msg_of_type(&mut rx_b, "FRAME_UPDATE").await;
        assert_eq!(frame["callsign"], "Alice");

        tx_a.send(TMsg::Text(r#"{"type":"CHAT_MESSAGE","text":"   "}"#.into())).await.unwrap();
        let rejected = read_msg_of_type(&mut rx_a, "CHAT_REJECTED").await;
        assert!(rejected["reason"].as_str().unwrap().contains("1-500"));

        tx_a.send(TMsg::Text(r#"{"type":"CHAT_MESSAGE","text":"Ready in cockpit"}"#.into())).await.unwrap();
        let chat_b = read_msg_of_type(&mut rx_b, "CHAT_MESSAGE").await;
        assert_eq!(chat_b["text"], "Ready in cockpit");

        tx_a.send(TMsg::Text(r#"{"type":"COMBAT_INTENT","element":"void","skill":"strike","target":"field","pos_x":0,"pos_z":0}"#.into())).await.unwrap();
        let c_rej = read_msg_of_type(&mut rx_a, "COMBAT_REJECTED").await;
        assert!(c_rej["reason"].as_str().unwrap().contains("discipline"));

        tx_a.send(TMsg::Text(r#"{"type":"COMBAT_INTENT","element":"water","skill":"seal","target":"water_seal","pos_x":12,"pos_z":-4}"#.into())).await.unwrap();
        let ev1 = read_msg_of_type(&mut rx_b, "COMBAT_EVENT").await;
        assert_eq!(ev1["state"]["seals"]["water_seal"], Value::Bool(true));

        tokio::time::sleep(std::time::Duration::from_millis(260)).await;
        tx_a.send(TMsg::Text(r#"{"type":"COMBAT_INTENT","element":"fire","skill":"burst","target":"seraph_guardian","pos_x":0,"pos_z":-96}"#.into())).await.unwrap();
        let ev2 = read_msg_of_type(&mut rx_b, "COMBAT_EVENT").await;
        assert_eq!(ev2["state"]["bosses"]["seraph_guardian"]["hp"], 880);
    }

    #[tokio::test]
    async fn radio_proxy_forwards_upstream_and_returns_503_when_unreachable() {
        let mock_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mock_addr = mock_listener.local_addr().unwrap();
        let mock_router = Router::new()
            .route(
                "/api/status",
                get(|| async {
                    Json(json!({
                        "status": "ok",
                        "live": true,
                        "now_playing": { "title": "Guardian's Creed OST" }
                    }))
                }),
            )
            .route(
                "/live.mp3",
                get(|| async {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "audio/mpeg")],
                        b"ID3\x03\x00TESTMP3".as_slice(),
                    )
                }),
            );
        tokio::spawn(async move {
            axum::serve(mock_listener, mock_router).await.unwrap();
        });

        let dist_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist");
        let app_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let app_addr = app_listener.local_addr().unwrap();
        let state = ServerAppState::with_radio_upstream(dist_dir.clone(), format!("http://{mock_addr}"));
        let router = build_router(state);
        tokio::spawn(async move {
            axum::serve(app_listener, router).await.unwrap();
        });

        let status_resp = reqwest::get(format!("http://{app_addr}/api/radio/status")).await.unwrap();
        assert_eq!(status_resp.status(), StatusCode::OK);
        let status_json: Value = serde_json::from_slice(&status_resp.bytes().await.unwrap()).unwrap();
        assert_eq!(status_json["live"], Value::Bool(true));

        let mp3_resp = reqwest::get(format!("http://{app_addr}/api/radio/live.mp3")).await.unwrap();
        assert_eq!(mp3_resp.status(), StatusCode::OK);
        assert_eq!(
            mp3_resp.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
            Some("audio/mpeg")
        );
        assert_eq!(&mp3_resp.bytes().await.unwrap()[..3], b"ID3");

        // Dead upstream port -> 503
        let closed_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dead_addr = closed_listener.local_addr().unwrap();
        drop(closed_listener);

        let down_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let down_addr = down_listener.local_addr().unwrap();
        let down_state = ServerAppState::with_radio_upstream(dist_dir, format!("http://{dead_addr}"));
        tokio::spawn(async move {
            axum::serve(down_listener, build_router(down_state)).await.unwrap();
        });

        let down_status = reqwest::get(format!("http://{down_addr}/api/radio/status")).await.unwrap();
        assert_eq!(down_status.status(), StatusCode::SERVICE_UNAVAILABLE);
        let down_mp3 = reqwest::get(format!("http://{down_addr}/api/radio/live.mp3")).await.unwrap();
        assert_eq!(down_mp3.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn radio_proxy_fails_over_to_next_healthy_upstream() {
        let dead_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dead_addr = dead_listener.local_addr().unwrap();
        drop(dead_listener);

        let healthy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let healthy_addr = healthy_listener.local_addr().unwrap();
        let healthy_router = Router::new()
            .route(
                "/api/status",
                get(|| async {
                    Json(json!({
                        "status": "online",
                        "live": true,
                        "now_playing": { "title": "Live And Die" }
                    }))
                }),
            )
            .route(
                "/live.mp3",
                get(|| async {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "audio/mpeg")],
                        b"ID3\x04\x00FAILOVER_MP3".as_slice(),
                    )
                }),
            );
        tokio::spawn(async move {
            axum::serve(healthy_listener, healthy_router).await.unwrap();
        });

        let dist_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist");
        let app_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let app_addr = app_listener.local_addr().unwrap();
        let state = ServerAppState::with_radio_upstreams(
            dist_dir,
            vec![format!("http://{dead_addr}"), format!("http://{healthy_addr}")],
            "http://127.0.0.1:8899",
        );
        tokio::spawn(async move {
            axum::serve(app_listener, build_router(state)).await.unwrap();
        });

        let status_resp = reqwest::get(format!("http://{app_addr}/api/radio/status")).await.unwrap();
        assert_eq!(status_resp.status(), StatusCode::OK);
        let status_json: Value = serde_json::from_slice(&status_resp.bytes().await.unwrap()).unwrap();
        assert_eq!(status_json["now_playing"]["title"], Value::String("Live And Die".into()));

        let mp3_resp = reqwest::get(format!("http://{app_addr}/api/radio/live.mp3")).await.unwrap();
        assert_eq!(mp3_resp.status(), StatusCode::OK);
        assert_eq!(
            mp3_resp.headers().get(header::ACCEPT_RANGES).and_then(|v| v.to_str().ok()),
            Some("none")
        );
        assert_eq!(&mp3_resp.bytes().await.unwrap()[5..17], b"FAILOVER_MP3");
    }

    #[tokio::test]
    async fn office_grafana_wall_proxy_forwards_png_and_returns_503_when_unreachable() {
        let mock_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mock_addr = mock_listener.local_addr().unwrap();
        let mock_router = Router::new()
            .route(
                "/api/grafana/wall.png",
                get(|| async {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "image/png")],
                        b"\x89PNG\r\n\x1a\nTESTGRAFANA".as_slice(),
                    )
                }),
            )
            .route(
                "/api/blackboard/wall.png",
                get(|| async {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "image/png")],
                        b"\x89PNG\r\n\x1a\nTESTBB".as_slice(),
                    )
                }),
            )
            .route(
                "/grafana",
                get(|| async { (StatusCode::OK, [(header::CONTENT_TYPE, "text/html")], "<html>Grafana</html>") }),
            )
            .route(
                "/metrics",
                get(|| async { (StatusCode::OK, [(header::CONTENT_TYPE, "text/plain")], "kuroshio_active_workers 2\n") }),
            );
        tokio::spawn(async move {
            axum::serve(mock_listener, mock_router).await.unwrap();
        });

        let dist_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist");
        let app_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let app_addr = app_listener.local_addr().unwrap();
        let state = ServerAppState::with_upstreams(
            dist_dir.clone(),
            format!("http://{mock_addr}"),
            format!("http://{mock_addr}"),
        );
        tokio::spawn(async move {
            axum::serve(app_listener, build_router(state)).await.unwrap();
        });

        let png_resp = reqwest::get(format!("http://{app_addr}/api/office/grafana-wall.png")).await.unwrap();
        assert_eq!(png_resp.status(), StatusCode::OK);
        assert_eq!(
            png_resp.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
            Some("image/png")
        );
        assert_eq!(&png_resp.bytes().await.unwrap()[..4], b"\x89PNG");

        let bb_resp = reqwest::get(format!("http://{app_addr}/api/office/blackboard-wall.png")).await.unwrap();
        assert_eq!(bb_resp.status(), StatusCode::OK);

        let closed_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dead_addr = closed_listener.local_addr().unwrap();
        drop(closed_listener);

        let down_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let down_addr = down_listener.local_addr().unwrap();
        let down_state = ServerAppState::with_upstreams(
            dist_dir,
            format!("http://{dead_addr}"),
            format!("http://{dead_addr}"),
        );
        tokio::spawn(async move {
            axum::serve(down_listener, build_router(down_state)).await.unwrap();
        });
        let down_png = reqwest::get(format!("http://{down_addr}/api/office/grafana-wall.png")).await.unwrap();
        assert_eq!(down_png.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
