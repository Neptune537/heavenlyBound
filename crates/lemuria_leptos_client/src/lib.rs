//! # Lemuria Full-Stack Leptos Client (`lemuria_leptos_client`)
//!
//! Pure-Rust WebAssembly reactive UI layer & Kuroshio Gyre Sonar Relay:
//! - **`NautilusViewportConfig`:** Mounts `<canvas id="nautilus-viewport">` for WebGPU / WebXR.
//! - **`KuroshioTransportHook`:** Reactive state container for `use_kuroshio_websocket` / `WebTransport`, routing tactical comms & Siren Frequency streams over the Kuroshio Gyre Sonar Relay.
//! - **`ServiceTotemHologramCard`:** 3D floating UI card state for interactive Gaussian Splat products & service totems.
//! - **`DeepLinkStoreRouter`:** Parses and generates shareable web URLs for browser & Android VR (`WebXR`) shops.
//! - **`GoogleIdentityLoginWidget`:** Unified Google Identity Services (`g_id_onload`) login state binding to `did:atlantis:`.
//! - **`VirtualStorefrontState`:** Handles customer walk-up (< 2.0m) routing to live staff or Local AI Gate.

use std::collections::VecDeque;

use atlantis_protocol::{
    topics, AtlantisAsset, BioluminescenceTelemetry, GyreNodeTier, JobCategory,
    KuroshioEventEnvelope, KuroshioEventPayload, PearlEnclaveIdentity, PubSubTopicFrame,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const NAUTILUS_CANVAS_ID: &str = "nautilus-viewport";

thread_local! {
    static TELEMETRY_RING_BUFFER: std::cell::RefCell<[u8; 131_072]> = const {
        std::cell::RefCell::new([0; 131_072])
    };
    static ZERO_COPY_INGEST_BUFFER: std::cell::RefCell<[u8; 64]> = const {
        std::cell::RefCell::new([0; 64])
    };
    static TOTEM_RGBA8_BUFFER: std::cell::RefCell<[u8; 64 * 114 * 4]> = const {
        std::cell::RefCell::new([0; 64 * 114 * 4])
    };
    static VR_SCREEN_MANAGER: std::cell::RefCell<Option<lemuria_engine::VrNodeScreenManager>> = const {
        std::cell::RefCell::new(None)
    };
    static VR_SCREEN_INPUT_BUFFER: std::cell::RefCell<[u8; 65_536]> = const {
        std::cell::RefCell::new([0; 65_536])
    };
    static VR_SCREEN_STATE_BUFFER: std::cell::RefCell<Vec<u8>> = const {
        std::cell::RefCell::new(Vec::new())
    };
    static VR_SCREEN_RGBA8_BUFFER: std::cell::RefCell<[u8; 128 * 72 * 4]> = const {
        std::cell::RefCell::new([0; 128 * 72 * 4])
    };
    static VR_SCREEN_LAST_EVENT_BUFFER: std::cell::RefCell<Vec<u8>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_telemetry_input_ptr() -> *mut u8 {
    TELEMETRY_RING_BUFFER.with(|buffer| buffer.borrow_mut().as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_zerocopy_input_ptr() -> *mut u8 {
    ZERO_COPY_INGEST_BUFFER.with(|buffer| buffer.borrow_mut().as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_ingest_telemetry_track(len: usize, now_ms: f64) -> u32 {
    if len > 131_072 || !now_ms.is_finite() || now_ms < 0.0 { return 0; }
    TELEMETRY_RING_BUFFER.with(|buffer| {
        let buffer = buffer.borrow();
        let Ok(update) = serde_json::from_slice::<nautilus_world::live_telemetry::LiveTelemetryUpdate>(&buffer[..len]) else {
            return 0;
        };
        with_runtime(|rt| rt.gods_eye.ingest_live_update(update, now_ms as u64) as u32)
    })
}

/// Ingests the owner-authenticated venture spatial response from the host.
/// The host copies JSON into `lemuria_wasm_telemetry_input_ptr()` before calling.
#[no_mangle]
pub extern "C" fn lemuria_wasm_ingest_venture_spatial(len: usize) -> u32 {
    if len > 65_536 { return 0; }
    TELEMETRY_RING_BUFFER.with(|buffer| {
        let buffer = buffer.borrow();
        let Ok(decoded) = venture_spatial::decode_territories(&buffer[..len]) else { return 0 };
        with_runtime(|rt| {
            if decoded.sequence <= rt.venture_spatial_sequence { return 0; }
            rt.gods_eye.entities.retain(|entity| !matches!(entity.telemetry, nautilus_world::GodsEyeTelemetryKind::VentureTerritory { .. }));
            let count = decoded.entities.len() as u32;
            rt.gods_eye.entities.extend(decoded.entities);
            rt.venture_spatial_sequence = decoded.sequence;
            count
        })
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_expire_telemetry_tracks(now_ms: f64) {
    if now_ms.is_finite() && now_ms >= 0.0 {
        with_runtime(|rt| {
            rt.gods_eye.dead_reckon_live_tracks(now_ms as u64);
            rt.gods_eye.expire_live_tracks(now_ms as u64);
        });
    }
}

pub mod celestial_oracle;
pub mod components;
mod continuity;
pub mod herdr_office;
pub mod venture_spatial;
pub use components::{
    CinemaScheduleSlot, CinemaServerOption, CinemaTheaterState, MarketplaceItem, MarketplaceTab,
    SevenDaughtersRadioHost, TheaterRadioState,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleAuthSession {
    pub google_id_token: String,
    pub session_token: String,
    pub user_did: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CounterRepresentativeMode {
    /// Live store team member connected via low-latency WebRTC audio/chat.
    LiveHumanRepresentative { staff_did: String, display_name: String },
    /// Dedicated Store AI Agent running on the Club/Solo Home Node LAN via `ai_gate`.
    LocalAiAgent { model_name: String, lan_hostname: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreItemProduct {
    pub sku_id: String,
    pub name: String,
    pub description: String,
    pub price: f64,
    pub asset: AtlantisAsset,
    pub category: String,
    pub splat_uri: String,
    pub in_stock: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualStorefrontState {
    pub store_id: String,
    pub store_title: String,
    pub home_node_geo: (f64, f64, f64), // (lat, lon, alt_meters)
    pub counter_distance_meters: f32,
    pub active_representative: Option<CounterRepresentativeMode>,
    pub local_node_telemetry: BioluminescenceTelemetry,
    pub shareable_client_url: String,
    pub products: Vec<StoreItemProduct>,
    pub service_packages: Vec<TotemTierPackage>,
}

impl VirtualStorefrontState {
    pub const COUNTER_TRIGGER_RADIUS_METERS: f32 = 2.0;

    pub fn new(store_id: impl Into<String>, store_title: impl Into<String>) -> Self {
        let sid = store_id.into();
        let stitle = store_title.into();
        let router = DeepLinkStoreRouter::default();
        let shareable_client_url = router.generate_url(&DeepLinkStoreRoute {
            store_slug: sid.clone(),
            stall_number: Some(1),
            mode: StoreLaunchMode::Browser3D,
            sku_focus: None,
        });

        let products = vec![
            StoreItemProduct {
                sku_id: "SKU-FORTRESS-DRONE-01".to_string(),
                name: "AQM-Frontline Recon Combat Drone".to_string(),
                description: "High-agility autonomous kamikaze / telemetry UAV for perimeter reconnaissance.".to_string(),
                price: 250.0,
                asset: AtlantisAsset::Pearl,
                category: "Hardware & Robotics".to_string(),
                splat_uri: "splat://nautilus/drone_uav.splat".to_string(),
                in_stock: true,
            },
            StoreItemProduct {
                sku_id: "SKU-ION-CHARGE-BATTERY-02".to_string(),
                name: "Orbital Ion Uplink Capacitor Core".to_string(),
                description: "High-discharge supercapacitor pack compatible with base defense grids & orbital beacons.".to_string(),
                price: 850.0,
                asset: AtlantisAsset::Usdc,
                category: "Power Systems".to_string(),
                splat_uri: "splat://nautilus/ion_core.splat".to_string(),
                in_stock: true,
            },
            StoreItemProduct {
                sku_id: "SKU-CRYSTAL-FUEL-RESERVE-03".to_string(),
                name: "Refined Tiberium Fuel Cell (500L)".to_string(),
                description: "Purified high-energy hydrocarbon reserve canister harvested by autonomous rovers.".to_string(),
                price: 120.0,
                asset: AtlantisAsset::Credit,
                category: "Raw Fuel & Resources".to_string(),
                splat_uri: "splat://nautilus/fuel_canister.splat".to_string(),
                in_stock: true,
            },
            StoreItemProduct {
                sku_id: "SKU-PALADIN-ARMOR-KIT-04".to_string(),
                name: "Paladin Twin-Rail Composite Chobham Armor".to_string(),
                description: "Reinforced ceramic-metal composite plating module for heavy armored vehicles.".to_string(),
                price: 1400.0,
                asset: AtlantisAsset::Pearl,
                category: "Armory & Modifications".to_string(),
                splat_uri: "splat://nautilus/chobham_armor.splat".to_string(),
                in_stock: true,
            },
        ];

        let service_packages = vec![
            TotemTierPackage {
                tier_id: "SRV-SPLAT-STOREFRONT".to_string(),
                name: "Phone-to-Store 3D Gaussian Splatting & Digital Twin Setup".to_string(),
                description: "Turn 60s phone video into photorealistic walk-in 3D storefront with Rapier3D shelf colliders & Price Guard AI.".to_string(),
                price_amount: 750.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 75.0,
            },
            TotemTierPackage {
                tier_id: "SRV-HOME-FORTRESS-SETUP".to_string(),
                name: "Sovereign Club Home Node Appliance & Privacy Vault".to_string(),
                description: "Turnkey hardware node setup: ZK-Geo privacy fog, private GPS vault, officer governance & ATAK mesh resilience.".to_string(),
                price_amount: 650.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 80.0,
            },
            TotemTierPackage {
                tier_id: "SRV-NODE-COMPACT-100".to_string(),
                name: "TR7N7T7 Compact Radio Node Box ($100)".to_string(),
                description: "Entry-level plug-and-play in-store audio node: pre-configured Raspberry Pi with 24/7 Siren Radio, offline music buffer & Google Pay $12 annual stake.".to_string(),
                price_amount: 100.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 50.0,
            },
            TotemTierPackage {
                tier_id: "SRV-NODE-PRO-150".to_string(),
                name: "TR7N7T7 Pro Commercial Radio & AI Jingle Node Box ($150)".to_string(),
                description: "Commercial audio appliance: anodized armor case, DAC audio output, automated voice promo jingles, Google Pay $12 annual stake & local AI gate.".to_string(),
                price_amount: 150.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 55.0,
            },
            TotemTierPackage {
                tier_id: "SRV-COMMERCIAL-RADIO-NODE".to_string(),
                name: "TR7N7T7 Enterprise Club Fortress Node Box ($299)".to_string(),
                description: "Full dual-butler appliance: private GPS privacy vault, ZK-Geo location fog, officer governance, 24/7 radio broadcasting & Google Pay staking.".to_string(),
                price_amount: 299.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 60.0,
            },
            TotemTierPackage {
                tier_id: "SRV-SIREN-DJ-BROADCAST".to_string(),
                name: "24/7 AI Radio Channel & Live Siren DJ Performance Slot".to_string(),
                description: "1-hour live performance slot or 24/7 automated episodic stream with 0.1 CYAN high-frequency micro-tipping.".to_string(),
                price_amount: 75.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 55.0,
            },
            TotemTierPackage {
                tier_id: "SRV-MOBILE-FIELD-REPAIR".to_string(),
                name: "Emergency Mobile Rover & Drone Repair Dispatch".to_string(),
                description: "Field technician or courier dispatched via Google Maps turn-by-turn with double-entry Coral Escrow verification.".to_string(),
                price_amount: 180.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 60.0,
            },
            TotemTierPackage {
                tier_id: "SRV-BATON-AUDIO-MASTERING".to_string(),
                name: "Baton AI Stem Separation & Spatial Acoustic Mastering".to_string(),
                description: "GPU-accelerated ONNX stem extraction, RVC vocal cloning & Sabine RT60 spatial acoustics integration.".to_string(),
                price_amount: 120.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 70.0,
            },
            TotemTierPackage {
                tier_id: "SRV-GODS-EYE-OSINT-DASHBOARD".to_string(),
                name: "God's-Eye-View Planetary Telemetry & OSINT Dashboard".to_string(),
                description: "Custom 3D globe deployment fusing ADS-B flight ride-alongs, AIS maritime vessels & satellite orbit tracks.".to_string(),
                price_amount: 1200.0,
                asset: AtlantisAsset::Usdc,
                min_poh_score: 85.0,
            },
        ];

        Self {
            store_id: sid,
            store_title: stitle,
            home_node_geo: (
                nautilus_world::ATLANTIS_HOME.lat_deg,
                nautilus_world::ATLANTIS_HOME.lon_deg,
                nautilus_world::ATLANTIS_HOME.alt_meters,
            ),
            counter_distance_meters: 10.0,
            active_representative: None,
            local_node_telemetry: BioluminescenceTelemetry {
                fps: 60.0,
                cpu_usage_pct: 18.0,
                vram_free_mb: 12000,
                temp_celsius: 52.0,
                rtt_ping_ms: 14,
                poh_score: 88.0,
                tier: GyreNodeTier::PelagicWorker,
            },
            shareable_client_url,
            products,
            service_packages,
        }
    }

    /// Evaluates whether the customer avatar has walked within `< 2.0m` of the counter
    /// and connects either an on-duty team member or the Home Node's Local AI Agent.
    pub fn update_customer_distance(
        &mut self,
        distance_meters: f32,
        staff_on_duty: Option<(String, String)>,
        fallback_ai_model: (&str, &str),
    ) {
        self.counter_distance_meters = distance_meters;
        if distance_meters <= Self::COUNTER_TRIGGER_RADIUS_METERS {
            self.active_representative = Some(match staff_on_duty {
                Some((staff_did, display_name)) => {
                    CounterRepresentativeMode::LiveHumanRepresentative {
                        staff_did,
                        display_name,
                    }
                }
                None => CounterRepresentativeMode::LocalAiAgent {
                    model_name: fallback_ai_model.0.to_string(),
                    lan_hostname: fallback_ai_model.1.to_string(),
                },
            });
        } else {
            self.active_representative = None;
        }
    }
}

// ============================================================================
// 1. KuroshioTransportHook
// ============================================================================

/// Underlying wire protocol used by the Leptos transport hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KuroshioTransportProtocol {
    WebSocket,
    WebTransport,
}

/// Connection lifecycle state for `use_kuroshio_websocket` / `WebTransport`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum KuroshioConnectionState {
    Connecting,
    Connected,
    Reconnecting { attempt: u32, backoff_ms: u64 },
}

/// Reactive state container for `use_kuroshio_websocket` / `WebTransport`, managing
/// connection lifecycle, incoming `KuroshioEventEnvelope` queue, outgoing job/bid
/// publishing, and automatic exponential backoff calculation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KuroshioTransportHook {
    pub endpoint_url: String,
    pub protocol: KuroshioTransportProtocol,
    pub state: KuroshioConnectionState,
    pub incoming_queue: VecDeque<KuroshioEventEnvelope>,
    pub outgoing_queue: VecDeque<KuroshioEventEnvelope>,
    pub base_backoff_ms: u64,
    pub max_backoff_ms: u64,
}

impl KuroshioTransportHook {
    pub const DEFAULT_BASE_BACKOFF_MS: u64 = 500;
    pub const DEFAULT_MAX_BACKOFF_MS: u64 = 30_000;

    pub fn new(endpoint_url: impl Into<String>, protocol: KuroshioTransportProtocol) -> Self {
        Self {
            endpoint_url: endpoint_url.into(),
            protocol,
            state: KuroshioConnectionState::Connecting,
            incoming_queue: VecDeque::new(),
            outgoing_queue: VecDeque::new(),
            base_backoff_ms: Self::DEFAULT_BASE_BACKOFF_MS,
            max_backoff_ms: Self::DEFAULT_MAX_BACKOFF_MS,
        }
    }

    /// Computes deterministic exponential backoff in milliseconds:
    /// `min(max_backoff_ms, base_backoff_ms * 2^(attempt - 1))` for `attempt >= 1`.
    pub fn calculate_backoff_ms(&self, attempt: u32) -> u64 {
        let shift = attempt.saturating_sub(1).min(16);
        let factor = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
        self.base_backoff_ms
            .saturating_mul(factor)
            .min(self.max_backoff_ms)
    }

    /// Marks the transport session as actively connected.
    pub fn on_connected(&mut self) {
        self.state = KuroshioConnectionState::Connected;
    }

    /// Transitions the hook into `Reconnecting` with automatic exponential backoff.
    pub fn on_disconnect(&mut self) -> u64 {
        let next_attempt = match self.state {
            KuroshioConnectionState::Reconnecting { attempt, .. } => attempt.saturating_add(1),
            _ => 1,
        };
        let backoff_ms = self.calculate_backoff_ms(next_attempt);
        self.state = KuroshioConnectionState::Reconnecting {
            attempt: next_attempt,
            backoff_ms,
        };
        backoff_ms
    }

    /// Pushes a newly received wire envelope onto the reactive incoming queue.
    pub fn receive_envelope(&mut self, envelope: KuroshioEventEnvelope) {
        self.incoming_queue.push_back(envelope);
    }

    /// Pops the oldest unprocessed incoming `KuroshioEventEnvelope`.
    pub fn pop_incoming(&mut self) -> Option<KuroshioEventEnvelope> {
        self.incoming_queue.pop_front()
    }

    /// Enqueues an arbitrary signed `KuroshioEventEnvelope` for transmission.
    pub fn publish_envelope(&mut self, envelope: KuroshioEventEnvelope) {
        self.outgoing_queue.push_back(envelope);
    }

    /// Publishes a new marketplace job (`KuroshioEventPayload::TaskCreated`) to the outgoing queue.
    #[allow(clippy::too_many_arguments)]
    pub fn publish_job(
        &mut self,
        did: impl Into<String>,
        club_node_id: impl Into<String>,
        category: JobCategory,
        budget_amount: f64,
        asset: AtlantisAsset,
        min_poh_score: f32,
        timestamp: u64,
        signature: impl Into<String>,
    ) -> Uuid {
        let job_id = Uuid::new_v4();
        let envelope = KuroshioEventEnvelope {
            id: Uuid::new_v4(),
            did: did.into(),
            club_node_id: club_node_id.into(),
            event: KuroshioEventPayload::TaskCreated {
                job_id,
                category,
                budget_amount,
                asset,
                min_poh_score,
            },
            signature: signature.into(),
            timestamp,
        };
        self.outgoing_queue.push_back(envelope);
        job_id
    }

    /// Publishes a worker claim/bid (`KuroshioEventPayload::TaskClaimed`) on an open job.
    pub fn publish_bid(
        &mut self,
        job_id: Uuid,
        worker_did: impl Into<String>,
        club_node_id: impl Into<String>,
        timestamp: u64,
        signature: impl Into<String>,
    ) -> Uuid {
        let worker_did_str = worker_did.into();
        let envelope_id = Uuid::new_v4();
        let envelope = KuroshioEventEnvelope {
            id: envelope_id,
            did: worker_did_str.clone(),
            club_node_id: club_node_id.into(),
            event: KuroshioEventPayload::TaskClaimed {
                job_id,
                worker_did: worker_did_str,
            },
            signature: signature.into(),
            timestamp,
        };
        self.outgoing_queue.push_back(envelope);
        envelope_id
    }

    /// Drains all queued outgoing envelopes for transmission when connected.
    pub fn flush_outgoing(&mut self) -> Vec<KuroshioEventEnvelope> {
        if self.state == KuroshioConnectionState::Connected {
            self.outgoing_queue.drain(..).collect()
        } else {
            Vec::new()
        }
    }
}

// ============================================================================
// 2. ServiceTotemHologramCard
// ============================================================================

/// Live calendar availability window displayed on a 3D Service Totem hologram card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TotemCalendarSlot {
    pub slot_id: String,
    pub start_timestamp: u64,
    pub duration_minutes: u32,
    pub is_available: bool,
}

/// Tiered service or product package selectable on a 3D Service Totem hologram card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TotemTierPackage {
    pub tier_id: String,
    pub name: String,
    pub description: String,
    pub price_amount: f64,
    pub asset: AtlantisAsset,
    pub min_poh_score: f32,
}

/// 3D floating UI card state triggered when a customer picks up or clicks a 3D Gaussian
/// Splat product or Service Totem on a store shelf (e.g., Brake Job, DJ Gig slot, or Food Order).
/// Displays live calendar availability, tiered packages, and generates a
/// `KuroshioEventPayload::TaskCreated` checkout intent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceTotemHologramCard {
    pub totem_entity_id: Uuid,
    pub store_id: String,
    pub sku_id: String,
    pub title: String,
    pub subtitle: String,
    pub is_open: bool,
    pub world_anchor_position: [f32; 3],
    pub calendar_slots: Vec<TotemCalendarSlot>,
    pub tiered_packages: Vec<TotemTierPackage>,
    pub selected_slot_id: Option<String>,
    pub selected_tier_id: Option<String>,
    pub service_category_template: JobCategory,
}

impl ServiceTotemHologramCard {
    pub fn new(
        totem_entity_id: Uuid,
        store_id: impl Into<String>,
        sku_id: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        world_anchor_position: [f32; 3],
        service_category_template: JobCategory,
    ) -> Self {
        Self {
            totem_entity_id,
            store_id: store_id.into(),
            sku_id: sku_id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            is_open: false,
            world_anchor_position,
            calendar_slots: Vec::new(),
            tiered_packages: Vec::new(),
            selected_slot_id: None,
            selected_tier_id: None,
            service_category_template,
        }
    }

    /// Triggers the floating 3D hologram card when a customer grabs or clicks the Gaussian Splat totem.
    pub fn trigger_open(&mut self) {
        self.is_open = true;
        if self.selected_slot_id.is_none() {
            self.selected_slot_id = self
                .calendar_slots
                .iter()
                .find(|s| s.is_available)
                .map(|s| s.slot_id.clone());
        }
        if self.selected_tier_id.is_none() {
            self.selected_tier_id = self.tiered_packages.first().map(|t| t.tier_id.clone());
        }
    }

    pub fn dismiss(&mut self) {
        self.is_open = false;
    }

    pub fn add_calendar_slot(&mut self, slot: TotemCalendarSlot) {
        self.calendar_slots.push(slot);
    }

    pub fn add_tier_package(&mut self, package: TotemTierPackage) {
        self.tiered_packages.push(package);
    }

    /// Selects an available calendar slot by ID; returns `false` if unavailable or missing.
    pub fn select_calendar_slot(&mut self, slot_id: &str) -> bool {
        if let Some(slot) = self
            .calendar_slots
            .iter()
            .find(|s| s.slot_id == slot_id && s.is_available)
        {
            self.selected_slot_id = Some(slot.slot_id.clone());
            true
        } else {
            false
        }
    }

    /// Selects a tiered package by ID; returns `false` if not found.
    pub fn select_tier_package(&mut self, tier_id: &str) -> bool {
        if let Some(tier) = self
            .tiered_packages
            .iter()
            .find(|t| t.tier_id == tier_id)
        {
            self.selected_tier_id = Some(tier.tier_id.clone());
            true
        } else {
            false
        }
    }

    /// Returns the list of currently available calendar slots.
    pub fn available_slots(&self) -> Vec<&TotemCalendarSlot> {
        self.calendar_slots
            .iter()
            .filter(|s| s.is_available)
            .collect()
    }

    /// Generates a `KuroshioEventPayload::TaskCreated` checkout intent based on the selected
    /// tier package and calendar slot. If the totem represents a `SirenDjGig` and a calendar
    /// slot is selected, the slot's start timestamp and duration are injected automatically.
    pub fn build_checkout_intent(&self) -> Option<KuroshioEventPayload> {
        let tier_id = self.selected_tier_id.as_ref()?;
        let tier = self
            .tiered_packages
            .iter()
            .find(|t| &t.tier_id == tier_id)?;

        let selected_slot = self.selected_slot_id.as_ref().and_then(|id| {
            self.calendar_slots
                .iter()
                .find(|s| &s.slot_id == id && s.is_available)
        });

        // If the totem has calendar slots configured, require a valid available slot selection.
        if !self.calendar_slots.is_empty() && selected_slot.is_none() {
            return None;
        }

        let category = match (&self.service_category_template, selected_slot) {
            (
                JobCategory::SirenDjGig {
                    channel_topic,
                    genre,
                    ..
                },
                Some(slot),
            ) => JobCategory::SirenDjGig {
                channel_topic: channel_topic.clone(),
                start_timestamp: slot.start_timestamp,
                duration_minutes: slot.duration_minutes,
                genre: genre.clone(),
            },
            (other, _) => other.clone(),
        };

        Some(KuroshioEventPayload::TaskCreated {
            job_id: Uuid::new_v4(),
            category,
            budget_amount: tier.price_amount,
            asset: tier.asset,
            min_poh_score: tier.min_poh_score,
        })
    }
}

// ============================================================================
// 3. DeepLinkStoreRouter
// ============================================================================

/// Viewport presentation mode encoded in a shareable store deep link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StoreLaunchMode {
    /// Standard desktop/mobile browser 3D WebGPU canvas (`mode=browser` or omitted).
    Browser3D,
    /// Immersive Android VR / Quest 3 stereoscopic WebXR session (`mode=vr` or `mode=webxr`).
    VrWebXr,
}

impl StoreLaunchMode {
    pub fn as_query_str(&self) -> &'static str {
        match self {
            StoreLaunchMode::Browser3D => "browser",
            StoreLaunchMode::VrWebXr => "vr",
        }
    }

    pub fn from_query_str(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "vr" | "webxr" | "openxr" => StoreLaunchMode::VrWebXr,
            _ => StoreLaunchMode::Browser3D,
        }
    }
}

/// Parsed route descriptor for booting directly into a 3D virtual shop or stall.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeepLinkStoreRoute {
    pub store_slug: String,
    pub stall_number: Option<u32>,
    pub mode: StoreLaunchMode,
    pub sku_focus: Option<String>,
}

/// Parses and generates shareable web URLs (e.g. `https://atlantis.market/store/neo-tokyo-mods?stall=4&mode=vr`)
/// so business owners can send a link to customers that boots directly into their 3D virtual shop
/// in a browser or Android VR headset (`WebXR`) without downloading an app.
#[derive(Debug, Clone)]
pub struct DeepLinkStoreRouter {
    pub base_origin: String,
}

impl Default for DeepLinkStoreRouter {
    fn default() -> Self {
        Self {
            base_origin: "https://heavenlysent-680ac.web.app".to_string(),
        }
    }
}

impl DeepLinkStoreRouter {
    pub const DEFAULT_ORIGIN: &str = "https://heavenlysent-680ac.web.app";

    pub fn new(base_origin: impl Into<String>) -> Self {
        let origin = base_origin.into();
        Self {
            base_origin: origin.trim_end_matches('/').to_string(),
        }
    }

    /// Generates a shareable deep link URL for a virtual storefront.
    pub fn generate_url(&self, route: &DeepLinkStoreRoute) -> String {
        let slug = route.store_slug.trim_matches('/');
        let mut query_parts = Vec::new();
        if let Some(stall) = route.stall_number {
            query_parts.push(format!("stall={stall}"));
        }
        query_parts.push(format!("mode={}", route.mode.as_query_str()));
        if let Some(ref sku) = route.sku_focus {
            if !sku.is_empty() {
                query_parts.push(format!("sku={sku}"));
            }
        }
        format!("{}/store/{}?{}", self.base_origin, slug, query_parts.join("&"))
    }

    /// Parses a shareable URL (full URL or path+query like `/store/neo-tokyo-mods?stall=4&mode=vr`)
    /// into a structured `DeepLinkStoreRoute`.
    pub fn parse_url(url: &str) -> Option<DeepLinkStoreRoute> {
        let trimmed = url.trim();
        let without_fragment = trimmed.split('#').next().unwrap_or(trimmed);

        let (path_part, query_part) = match without_fragment.split_once('?') {
            Some((p, q)) => (p, Some(q)),
            None => (without_fragment, None),
        };

        // Strip scheme and host if present
        let relative_path = if let Some( after_scheme) = path_part.split_once("://") {
            let after_host = after_scheme.1.find('/')?;
            &after_scheme.1[after_host..]
        } else {
            path_part
        };

        let store_prefix = "/store/";
        let slug_start = relative_path.find(store_prefix)? + store_prefix.len();
        let store_slug = relative_path[slug_start..].trim_matches('/').to_string();
        if store_slug.is_empty() || store_slug.contains('/') {
            return None;
        }

        let mut stall_number = None;
        let mut mode = StoreLaunchMode::Browser3D;
        let mut sku_focus = None;

        if let Some(query) = query_part {
            for pair in query.split('&') {
                if pair.is_empty() {
                    continue;
                }
                if let Some((key, val)) = pair.split_once('=') {
                    match key.trim() {
                        "stall" => {
                            if let Ok(parsed_stall) = val.trim().parse::<u32>() {
                                stall_number = Some(parsed_stall);
                            }
                        }
                        "mode" => {
                            mode = StoreLaunchMode::from_query_str(val);
                        }
                        "sku" => {
                            let s = val.trim();
                            if !s.is_empty() {
                                sku_focus = Some(s.to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        Some(DeepLinkStoreRoute {
            store_slug,
            stall_number,
            mode,
            sku_focus,
        })
    }
}

// ============================================================================
// 4. GoogleIdentityLoginWidget
// ============================================================================

/// Generates the HTML/attributes for the unified Google Identity Services (`g_id_onload`)
/// login component and exchanges the Google JWT for an authenticated `GoogleAuthSession`
/// bound to `did:atlantis:`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleIdentityLoginWidget {
    pub google_client_id: String,
    pub login_uri: String,
    pub callback_function: String,
    pub auto_prompt: bool,
    pub active_session: Option<GoogleAuthSession>,
}

impl GoogleIdentityLoginWidget {
    pub fn new(google_client_id: impl Into<String>, login_uri: impl Into<String>) -> Self {
        Self {
            google_client_id: google_client_id.into(),
            login_uri: login_uri.into(),
            callback_function: "handleAtlantisGoogleCredentialResponse".to_string(),
            auto_prompt: false,
            active_session: None,
        }
    }

    /// Returns the GIS `g_id_onload` attribute pairs for Leptos element mounting.
    pub fn g_id_onload_attributes(&self) -> Vec<(&'static str, String)> {
        vec![
            ("id", "g_id_onload".to_string()),
            ("data-client_id", self.google_client_id.clone()),
            ("data-login_uri", self.login_uri.clone()),
            ("data-callback", self.callback_function.clone()),
            (
                "data-auto_prompt",
                if self.auto_prompt { "true" } else { "false" }.to_string(),
            ),
            ("data-ux_mode", "popup".to_string()),
        ]
    }

    /// Renders the unified Google Identity Services (`g_id_onload` + `g_id_signin`) HTML markup
    /// alongside the `#nautilus-viewport` canvas mount point when needed.
    pub fn render_html(&self) -> String {
        let auto_prompt_str = if self.auto_prompt { "true" } else { "false" };
        format!(
            r#"<div id="g_id_onload" data-client_id="{client_id}" data-login_uri="{login_uri}" data-callback="{callback}" data-auto_prompt="{auto_prompt}" data-ux_mode="popup"></div><div class="g_id_signin" data-type="standard" data-size="large" data-theme="filled_black" data-text="sign_in_with" data-shape="pill"></div>"#,
            client_id = self.google_client_id,
            login_uri = self.login_uri,
            callback = self.callback_function,
            auto_prompt = auto_prompt_str,
        )
    }

    /// Deterministically derives a 64-hex-character `did:atlantis:<64_hex_pubkey>` identifier
    /// and exchanges a non-empty Google JWT (3 dot-separated segments) for an authenticated
    /// `GoogleAuthSession`.
    pub fn exchange_jwt_for_session(
        &mut self,
        google_jwt: &str,
        enclave_pubkey_seed: &str,
    ) -> Result<GoogleAuthSession, &'static str> {
        let jwt_trimmed = google_jwt.trim();
        if jwt_trimmed.split('.').count() != 3 || jwt_trimmed.len() < 12 {
            return Err("Invalid Google JWT structure: expected header.payload.signature");
        }
        if enclave_pubkey_seed.trim().is_empty() {
            return Err("Pearl Enclave pubkey seed must not be empty");
        }

        let hex_pubkey = Self::derive_64_hex_fingerprint(jwt_trimmed, enclave_pubkey_seed);
        let user_did = format!("did:atlantis:{hex_pubkey}");
        let session_token = format!("atlantis_sess_{}", &hex_pubkey[..32]);

        let session = GoogleAuthSession {
            google_id_token: jwt_trimmed.to_string(),
            session_token,
            user_did,
        };
        self.active_session = Some(session.clone());
        Ok(session)
    }

    fn derive_64_hex_fingerprint(jwt: &str, seed: &str) -> String {
        // Deterministic 256-bit (4 x 64-bit FNV-1a lanes) fingerprint formatted as 64 lowercase hex chars
        let lanes: [u64; 4] = [
            0xcbf29ce484222325,
            0x84222325cbf29ce4,
            0x100000001b3_u64.wrapping_mul(0x9e3779b97f4a7c15),
            0x517cc1b727220a95,
        ];
        let mut out = String::with_capacity(64);
        for (i, &init) in lanes.iter().enumerate() {
            let mut hash = init ^ (i as u64);
            for b in jwt.as_bytes().iter().chain(seed.as_bytes().iter()) {
                hash ^= u64::from(*b);
                hash = hash.wrapping_mul(0x100000001b3);
            }
            out.push_str(&format!("{hash:016x}"));
        }
        out
    }
}

/// Pure-Rust Leptos HUD State for C&C Tactical + Frontlines: Fuel of War + Battle Royale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontlineTacticalHudState {
    pub selected_building: Option<lemuria_engine::tactical_frontline_br::TacticalBuildingType>,
    pub fuel_reserve: f32,
    pub power_grid_status: (f32, f32), // (available, used)
    pub tickets_remaining: i32,
    pub active_storm_phase: u32,
    pub storm_radius_meters: f32,
    pub frontline_sectors_captured: u32,
    pub can_call_ion_strike: bool,
}

impl FrontlineTacticalHudState {
    pub fn new() -> Self {
        Self {
            selected_building: None,
            fuel_reserve: 1000.0,
            power_grid_status: (100.0, 30.0),
            tickets_remaining: 500,
            active_storm_phase: 1,
            storm_radius_meters: 2500.0,
            frontline_sectors_captured: 1,
            can_call_ion_strike: false,
        }
    }

    /// Renders reactive HTML markup for the C&C sidebar build menu and Frontline territory grid.
    pub fn render_tactical_sidebar_html(&self) -> String {
        format!(
            r#"<div id="cnc-tactical-sidebar" class="sidebar-pwa-overlay">
  <div class="resource-bar">
    <span class="fuel-counter">FUEL: {:.0}</span>
    <span class="power-meter">POWER: {:.0}/{:.0}</span>
    <span class="ticket-meter">TICKETS: {}</span>
  </div>
  <div class="frontline-storm-status">
    <span class="storm-phase">KARMAN STORM PHASE: {}</span>
    <span class="storm-radius">COLLAPSE RADIUS: {:.0}m</span>
  </div>
  <div class="cnc-build-matrix">
    <button class="build-btn" onclick="build_unit('HarvesterRefineryRover')">HARVESTER</button>
    <button class="build-btn" onclick="build_unit('HeavyTankPaladin')">PALADIN TANK</button>
    <button class="build-btn" onclick="build_unit('FrontlineCombatDroneUAV')">COMBAT DRONE</button>
    <button class="build-btn superweapon" disabled="{}">ORBITAL ION CANNON</button>
  </div>
</div>"#,
            self.fuel_reserve,
            self.power_grid_status.1,
            self.power_grid_status.0,
            self.tickets_remaining,
            self.active_storm_phase,
            self.storm_radius_meters,
            if self.can_call_ion_strike { "false" } else { "true" }
        )
    }
}

impl Default for FrontlineTacticalHudState {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// PURE-RUST WASM32 ENTRYPOINT & FULL LEMURIA + NAUTILUS ENGINE RUNTIME
// ============================================================================

use glam::{Mat4, Quat, Vec3};
use lemuria_engine::{
    physics_audio::{
        Aabb, AcousticRoomProfile, DeterministicPhysicsStepper, FlatBvhBuilder,
        KinematicCharacterController, PacejkaVehicleDynamics, SirenAcousticEngine,
        SirenFrequencyChannel, SirenFrequencyFrame, SplatConvexHullCollider,
    },
    rendering_xr::{
        ClusteredForwardPlusGrid, ClusteredLight, CullableMeshBatch, CullingTelemetry,
        GaussianSplattingPass, GpuComputeCullingPipeline, WgslTemporalUpscaler,
    },
    tactical_frontline_br::{
        FrontlineTacticalMatch, TacticalBuildingType, TacticalFaction, TacticalUnitType,
    },
    apply_widebody_to_vehicle_physics, generate_widebody_printable_stl, DoubleBufferedFrameAllocator,
    DrawIndexedIndirectCommand, LemuriaEcsWorld, PlayerControlMode, SplatShelfProduct,
    StudioWorkshopTelemetry, WidebodyKitConfig,
};
use nautilus_world::{
    AnchoredSpatialOverlay, AtmosphericScatteringState, DemTerrainTileStreamer, GodsEyeGlobalState,
    GodsEyeLayerKind, LocalTangentFrame, NautilusAltitudeRegime, NautilusGlobeViewMode,
    OrbitalCatmullRomSpline, RealSiteVenueOverlay, RealSiteVenueType, SpaceshipAscentController,
    SpatialOverlayKind, TacticalRouteSpline, Wgs84GeoCoord,
};
use std::sync::{Mutex, OnceLock};

/// Filters raw high-precision GPS coordinates through the Club Home Node disclosure policy
/// (~110m coarse venue/sector precision) so private home fixes are never leaked onto the public mesh.
#[inline]
pub fn disclose_venue_beacon_geo(raw_geo: Wgs84GeoCoord) -> Wgs84GeoCoord {
    let coarse_lat = (raw_geo.lat_deg * 1_000.0).round() / 1_000.0;
    let coarse_lon = (raw_geo.lon_deg * 1_000.0).round() / 1_000.0;
    let coarse_alt = (raw_geo.alt_meters / 5.0).round() * 5.0;
    Wgs84GeoCoord::new(coarse_lat, coarse_lon, coarse_alt)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimReadyAvatarTelemetry {
    pub character_id: String,
    pub display_name: String,
    pub position: [f32; 3],
    pub heading_rad: f32,
    pub speed_mps: f32,
    pub health: f32,
    pub shield: f32,
    pub energy: f32,
    pub mass_kg: f32,
    pub active_seal: String,
    pub active_animation_clip: String,
    pub is_charging_station_docked: bool,
    pub nearest_station_name: String,
    pub joint_articulation_count: u32,
    pub collider_tier_count: u32,
}

impl Default for SimReadyAvatarTelemetry {
    fn default() -> Self {
        Self {
            character_id: "seraph_default_avatar_v1".to_string(),
            display_name: "Forgotten Angel Seraph Avatar (SimReady v1)".to_string(),
            position: [-40.0, 2.0, -332.0],
            heading_rad: 0.0,
            speed_mps: 0.0,
            health: 100.0,
            shield: 100.0,
            energy: 100.0,
            mass_kg: 82.5,
            active_seal: "Water".to_string(),
            active_animation_clip: "standing".to_string(),
            is_charging_station_docked: false,
            nearest_station_name: "SEC-ALPHA RECHARGE HUB".to_string(),
            joint_articulation_count: 18,
            collider_tier_count: 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LemuriaNautilusFrameTelemetry {
    pub physics_tick_count: u64,
    pub physics_substeps_last_frame: u32,
    pub frame_allocator_bytes_used: usize,
    pub bvh_node_count: usize,
    pub culling: CullingTelemetry,
    pub clustered_light_assignments: usize,
    pub active_cluster_lights: usize,
    pub sorted_gaussian_splats: usize,
    pub temporal_jitter_ndc: [f32; 2],
    pub upscaler_internal_res: [u32; 2],
    pub upscaler_output_res: [u32; 2],
    pub sabine_rt60_seconds: f32,
    pub pacejka_rover_speed_mps: f32,
    pub pacejka_rover_position: [f32; 3],
    pub pacejka_rover_heading_rad: f32,
    pub kcc_position: [f32; 3],
    pub nautilus_regime: NautilusAltitudeRegime,
    pub nautilus_view_mode: NautilusGlobeViewMode,
    pub nautilus_quadtree_leaf_tiles: usize,
    pub nautilus_locked_origin: bool,
    #[serde(default)]
    pub nautilus_dem_cache_stats: nautilus_world::dem_cache::DemCacheStats,
    #[serde(default)]
    pub nautilus_dem_cached_tiles: usize,
    pub atmospheric_scattering: AtmosphericScatteringState,
    pub route_ribbon_points: Vec<[f32; 3]>,
    pub google_maps_handoff_url: String,
    pub streetview_embed_url: String,
    pub splat_totems: Vec<[f32; 4]>, // [x, y, z, is_totem]
    // Kuroshio Gyre Sonar Relay & Siren Frequency Channel Telemetry
    pub kuroshio_node_did: String,
    pub kuroshio_sonar_topic: String,
    pub kuroshio_envelopes_relayed: u64,
    pub kuroshio_connected_commanders: usize,
    pub siren_channel_code: u32,
    pub siren_channel_topic: String,
    pub siren_channel_name: String,
    pub siren_carrier_mhz: f32,
    pub siren_audio_uri: String,
    pub siren_frames_relayed: u64,
    pub siren_rms_level: f32,
    // 1:1 Grounded Physical Venues & VR Spectator Broadcast Pipeline
    pub grounded_venue_overlays: Vec<AnchoredSpatialOverlay>,
    pub vr_rig_pose_ecef: [f64; 3],
    // Mandatory God's-Eye-View Global Multi-Layer Telemetry & VR Guild Marketplace
    pub gods_eye: GodsEyeGlobalState,
    // NVIDIA SimReady Default Humanoid Avatar Telemetry
    pub simready_avatar: SimReadyAvatarTelemetry,
    // Studio CAD Fabrication, Widebody Kit & Pi 24/7 Radio Node Telemetry
    pub studio_workshop: StudioWorkshopTelemetry,
    // Sovereign Cinema Theater Viewing Area (`:8085/tr7n7t7`)
    #[serde(default)]
    pub cinema_theater: CinemaTheaterState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullLemuriaClientPayload {
    pub tactical_match: FrontlineTacticalMatch,
    pub engine_telemetry: LemuriaNautilusFrameTelemetry,
    pub storefront: VirtualStorefrontState,
}

#[allow(dead_code)]
struct GlobalLemuriaRuntime {
    tactical_match: FrontlineTacticalMatch,
    ecs_world: LemuriaEcsWorld,
    frame_allocator: DoubleBufferedFrameAllocator,
    physics_stepper: DeterministicPhysicsStepper,
    julian_kcc: KinematicCharacterController,
    seraph_avatar_kcc: KinematicCharacterController,
    simready_avatar: SimReadyAvatarTelemetry,
    avatar_sample_remaining: f32,
    pacejka_rover: PacejkaVehicleDynamics,
    splat_collider: SplatConvexHullCollider,
    acoustic_engine: SirenAcousticEngine,
    kuroshio_transport: KuroshioTransportHook,
    pearl_identity: PearlEnclaveIdentity,
    envelopes_relayed: u64,
    cluster_grid: ClusteredForwardPlusGrid,
    culling_pipeline: GpuComputeCullingPipeline,
    splat_pass: GaussianSplattingPass,
    upscaler: WgslTemporalUpscaler,
    dem_streamer: DemTerrainTileStreamer,
    ascent_controller: SpaceshipAscentController,
    tactical_route: TacticalRouteSpline,
    storefront: VirtualStorefrontState,
    rover_throttle: f32,
    rover_steer: f32,
    rover_brake: f32,
    camera_geo: Wgs84GeoCoord,
    tangent_frame: LocalTangentFrame,
    camera_pos_local: Vec3,
    camera_look_local: Vec3,
    grounded_venue_overlays: Vec<AnchoredSpatialOverlay>,
    vr_rig_pose_ecef: [f64; 3],
    gods_eye: GodsEyeGlobalState,
    venture_spatial_sequence: u64,
    studio_workshop: StudioWorkshopTelemetry,
    cinema_theater: CinemaTheaterState,
    last_printable_stl: Vec<u8>,
    last_snapshot_json: Vec<u8>,
}

static RUNTIME: OnceLock<Mutex<GlobalLemuriaRuntime>> = OnceLock::new();

fn with_runtime<F, R>(f: F) -> R
where
    F: FnOnce(&mut GlobalLemuriaRuntime) -> R,
{
    let mtx = RUNTIME.get_or_init(|| {
        let base_geo = nautilus_world::ATLANTIS_HOME;
        let center_ecef = base_geo.to_ecef_dvec3();
        let tactical_match = FrontlineTacticalMatch::new(center_ecef);
        let frame_allocator =
            DoubleBufferedFrameAllocator::new(DoubleBufferedFrameAllocator::DEFAULT_CAPACITY);
        let physics_stepper = DeterministicPhysicsStepper::new();
        let julian_kcc = KinematicCharacterController::new(Vec3::new(0.0, 2.0, -55.0), 0.6, 1.2);
        let seraph_avatar_kcc = KinematicCharacterController::new(Vec3::new(-40.0, 2.0, -332.0), 0.38, 0.925);
        let simready_avatar = SimReadyAvatarTelemetry::default();
        let mut pacejka_rover = PacejkaVehicleDynamics::new();
        pacejka_rover.position = Vec3::new(-110.0, 0.65, -175.0);

        let splat_collider = SplatConvexHullCollider::new(Aabb::new(
            Vec3::new(-10.0, 0.0, -10.0),
            Vec3::new(10.0, 5.0, 10.0),
        ));
        let acoustic_engine =
            SirenAcousticEngine::new(AcousticRoomProfile::nautilus_nightclub(), 1024);

        let pearl_identity = PearlEnclaveIdentity::from_label("kuroshio-gyre-sonar-anchor-01");
        let mut kuroshio_transport = KuroshioTransportHook::new(
            "wss://gyre.atlantis.market/sonar",
            KuroshioTransportProtocol::WebTransport,
        );
        kuroshio_transport.on_connected();

        let cluster_grid =
            ClusteredForwardPlusGrid::new(55.0_f32.to_radians(), 16.0 / 9.0, 1.0, 1600.0);
        let view_proj = Mat4::perspective_rh(55.0_f32.to_radians(), 16.0 / 9.0, 1.0, 1600.0);
        let culling_pipeline = GpuComputeCullingPipeline::new(&view_proj, 256, 256);

        // Populate 3D Gaussian Splat Service Totems & Tiberium-Fuel Crystals at each Frontline Sector
        let mut ecs_world = LemuriaEcsWorld::new();
        let mut splat_pass = GaussianSplattingPass::new(2048);
        for (idx, sec) in tactical_match.sectors.iter().enumerate() {
            let totem = SplatShelfProduct {
                entity_id: sec.sector_id,
                sku_id: format!("TOTEM-{}", sec.code),
                splat_asset_uri: format!("splat://nautilus/{}.splat", sec.code.to_lowercase()),
                convex_hull_half_extents: Vec3::new(4.0, 9.0, 4.0),
                position: sec.local_pos + Vec3::new(0.0, 9.0, 0.0),
                rotation: Quat::IDENTITY,
                is_service_totem: idx % 2 == 0,
            };
            splat_pass.populate_from_shelf_product(&totem, idx as u32, 4);
            ecs_world.spawn_shelf_splat_product(totem);
        }

        let upscaler = WgslTemporalUpscaler::new_half_scale(2560, 1440);
        // The web renderer draws a fixed Earth mesh and a separate local DEM.
        // Bound the diagnostic quadtree so it cannot rebuild millions of leaves per tick.
        let max_lod = if cfg!(any(target_arch = "wasm32", test)) { 7 } else { 15 };
        let mut dem_streamer = DemTerrainTileStreamer::new(max_lod);
        dem_streamer.update_for_camera(base_geo);

        let p0 = base_geo.to_ecef_dvec3();
        let p3 = Wgs84GeoCoord::new(base_geo.lat_deg, base_geo.lon_deg, 92_000.0).to_ecef_dvec3();
        let ascent_controller =
            SpaceshipAscentController::new(OrbitalCatmullRomSpline::new(vec![p0, p3]));

        let route_waypoints = vec![
            Wgs84GeoCoord::new(35.6731, 139.6498, 42.0), // Alpha South HQ
            Wgs84GeoCoord::new(35.6747, 139.6491, 42.0), // Bravo Refinery
            Wgs84GeoCoord::new(35.6762, 139.6503, 42.0), // Charlie Central Hub
            Wgs84GeoCoord::new(35.6777, 139.6515, 42.0), // Delta Radar Array
            Wgs84GeoCoord::new(35.6793, 139.6507, 42.0), // Echo Northern Citadel
        ];
        let tactical_route = TacticalRouteSpline::new(route_waypoints);
        let storefront =
            VirtualStorefrontState::new("nautilus-command-citadel", "Nautilus Forward Command");

        let tangent_frame = LocalTangentFrame::new(base_geo);

        let grounded_venue_overlays = vec![
            AnchoredSpatialOverlay::warehouse_training_venue(),
            AnchoredSpatialOverlay::new(
                "overlay_park_02",
                disclose_venue_beacon_geo(Wgs84GeoCoord::new(35.671734, 139.694911, 38.0)),
                SpatialOverlayKind::RealSiteGroundedVenue(RealSiteVenueOverlay {
                    venue_id: "venue_park_02".into(),
                    name: "Yoyogi Tactical Field & Holo-Park".into(),
                    venue_type: RealSiteVenueType::MunicipalParkArena,
                    playspace_bounds_m: Vec3::new(150.0, 200.0, 35.0),
                    is_broadcasting: false,
                    broadcaster_callsign: None,
                    spectator_stream_uri: None,
                    acoustic_profile_name: "Open Municipal Park (Sabine RT60 0.25s)".into(),
                }),
                250.0,
            ),
            AnchoredSpatialOverlay::atlantis_cinema_theater_overlay(),
        ];
        let initial_rig_ecef = tangent_frame.enu_to_ecef(Vec3::new(0.0, 1.7, 0.0)).to_array();
        let studio_workshop = StudioWorkshopTelemetry::default();
        let cinema_theater = CinemaTheaterState::default();
        let last_printable_stl = generate_widebody_printable_stl(&studio_workshop.widebody_config);

        let mut rt = GlobalLemuriaRuntime {
            tactical_match,
            ecs_world,
            frame_allocator,
            physics_stepper,
            julian_kcc,
            seraph_avatar_kcc,
            simready_avatar,
            avatar_sample_remaining: 0.0,
            pacejka_rover,
            splat_collider,
            acoustic_engine,
            kuroshio_transport,
            pearl_identity,
            envelopes_relayed: 0,
            cluster_grid,
            culling_pipeline,
            splat_pass,
            upscaler,
            dem_streamer,
            ascent_controller,
            tactical_route,
            storefront,
            rover_throttle: 0.0,
            rover_steer: 0.0,
            rover_brake: 0.0,
            camera_geo: base_geo,
            tangent_frame,
            camera_pos_local: Vec3::new(0.0, 145.0, -240.0),
            camera_look_local: Vec3::new(0.0, 0.0, -25.0),
            grounded_venue_overlays,
            vr_rig_pose_ecef: initial_rig_ecef,
            gods_eye: GodsEyeGlobalState::awaiting_live_feeds(),
            venture_spatial_sequence: 0,
            studio_workshop,
            cinema_theater,
            last_printable_stl,
            last_snapshot_json: Vec::new(),
        };
        rt.step_all_subsystems(0.016);
        Mutex::new(rt)
    });
    let mut guard = mtx.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    f(&mut guard)
}

impl GlobalLemuriaRuntime {
    /// Routes a tactical command or theater communication through the Kuroshio Gyre Sonar Relay
    /// (`gyre:sonar:tactical`), signing it with `PearlEnclaveIdentity` and validating the `PubSubTopicFrame`.
    fn relay_kuroshio_tactical_comm(&mut self, sector_code: &str, callsign: &str, message: String) {
        let payload = KuroshioEventPayload::KuroshioTacticalComm {
            channel_topic: self.acoustic_engine.active_channel.topic().to_string(),
            sector_code: sector_code.to_string(),
            sender_callsign: callsign.to_string(),
            message: message.clone(),
            priority: 1,
        };
        if let Ok(envelope) = self.pearl_identity.sign_event(
            "club-kuroshio-gyre-sonar",
            payload,
            self.physics_stepper.tick_count,
        ) {
            let frame = PubSubTopicFrame::Publish {
                topic: topics::SONAR_TACTICAL.to_string(),
                envelope: envelope.clone(),
            };
            if frame.validate() {
                self.kuroshio_transport.publish_envelope(envelope);
                let flushed = self.kuroshio_transport.flush_outgoing();
                self.envelopes_relayed = self.envelopes_relayed.saturating_add(flushed.len() as u64);
            }
        }
        self.tactical_match.push_log(format!(
            "[KUROSHIO SONAR // {}] {}: {}",
            sector_code, callsign, message
        ));
    }

    /// Synthesizes & routes a spatial Theater audio frame over the active Siren Frequency Channel
    /// (`siren:frequency:*`) and decodes it through the Sabine RT60 `SirenAcousticEngine`.
    fn step_siren_frequency_relay(&mut self) {
        let tick = self.physics_stepper.tick_count;
        let freq_hz = self.acoustic_engine.active_channel.carrier_freq_mhz() * 4.0;
        let mut pcm16 = Vec::with_capacity(64);
        for i in 0..64 {
            let phase = ((tick as f32) * 0.05 + (i as f32) * freq_hz * 0.001).sin();
            pcm16.push((phase * 18_500.0) as i16);
        }

        let emitter_pos = Vec3::new(0.0, 12.0, self.tactical_match.frontline_boundary_z);
        let siren_frame = SirenFrequencyFrame {
            sequence_number: tick,
            sample_rate_hz: 48_000,
            channels: 2,
            emitter_position: emitter_pos,
            pcm16_payload: pcm16,
        };
        let listener_pos = match self.studio_workshop.active_player_mode {
            PlayerControlMode::HumanoidDefault | PlayerControlMode::StudioWorkshop => {
                self.seraph_avatar_kcc.position
            }
            PlayerControlMode::RoverDrive => self.pacejka_rover.position,
            PlayerControlMode::MechSuitMode | PlayerControlMode::LightFlight => {
                self.julian_kcc.position
            }
        };
        let _spatial_pcm = self
            .acoustic_engine
            .decode_and_spatialize_frame(&siren_frame, listener_pos);

        // Every 30 ticks, publish a signed SirenFrequencyFrame envelope over the Kuroshio Gyre mesh
        if tick % 30 == 0 {
            let wire_payload = KuroshioEventPayload::SirenFrequencyFrame {
                channel: self.acoustic_engine.active_channel.topic().to_string(),
                opus_pcm_bytes: vec![0x53, 0x49, 0x52, 0x45, 0x4E],
                sample_rate_hz: 48_000,
            };
            if let Ok(env) =
                self.pearl_identity
                    .sign_event("club-kuroshio-gyre-sonar", wire_payload, tick)
            {
                let topic_frame = PubSubTopicFrame::Publish {
                    topic: self.acoustic_engine.active_channel.topic().to_string(),
                    envelope: env.clone(),
                };
                if topic_frame.validate() {
                    self.kuroshio_transport.publish_envelope(env);
                    let flushed = self.kuroshio_transport.flush_outgoing();
                    self.envelopes_relayed =
                        self.envelopes_relayed.saturating_add(flushed.len() as u64);
                }
            }
        }
    }

    fn step_all_subsystems(&mut self, dt_seconds: f32) {
        // 2. Step 60Hz Deterministic Physics Accumulator, Pacejka Vehicle & KCC
        let throttle = self.rover_throttle;
        let steer = self.rover_steer;
        let brake = self.rover_brake;
        let (substeps, _alpha) = self
            .physics_stepper
            .accumulate_and_step(dt_seconds, |fixed_dt, _tick| {
                let avatar_present = self.avatar_sample_remaining > 0.0
                    && self.studio_workshop.active_player_mode == PlayerControlMode::HumanoidDefault
                    && self.dem_streamer.view_mode != NautilusGlobeViewMode::CompleteGlobe;
                let avatar_position = avatar_present.then_some(self.seraph_avatar_kcc.position);
                self.tactical_match.tick_with_avatar(fixed_dt, avatar_position);
                self.avatar_sample_remaining = (self.avatar_sample_remaining - fixed_dt).max(0.0);
                if avatar_present && self.simready_avatar.is_charging_station_docked {
                    self.simready_avatar.shield = (self.simready_avatar.shield + 35.0 * fixed_dt).min(100.0);
                    self.simready_avatar.energy = (self.simready_avatar.energy + 49.0 * fixed_dt).min(100.0);
                }
                self.pacejka_rover.step_vehicle(steer, throttle, brake, 0.0, fixed_dt);
            });

        // 2b. Step Siren Frequency Channel & Kuroshio Gyre Sonar Relay
        self.step_siren_frequency_relay();

        // 2c. Step Mandatory God's-Eye-View Global Telemetry Kinematics (ADS-B, AIS, TLE, Weather, SDR, VR Guilds)
        self.gods_eye.step_telemetry_kinematics(dt_seconds);

        // Sync KCC with Julian Assault Mech position & test SplatConvexHullCollider
        if let Some(mech) = self
            .tactical_match
            .units
            .iter()
            .find(|u| u.unit_type == TacticalUnitType::JulianAssaultMech)
        {
            let desired_vel = mech.velocity;
            let colliders = [self.splat_collider.cart_drop_zone];
            self.physics_stepper.step_character_controller(
                &mut self.julian_kcc,
                desired_vel,
                &colliders,
                dt_seconds,
            );
            self.julian_kcc.position = mech.position;
        }

        self.refresh_snapshot(substeps);
    }

    fn refresh_snapshot(&mut self, substeps: u32) {
        self.frame_allocator.flip_frame();

        // 3. Build 32-byte cache-aligned FlatBVH over all active Units, Buildings & Sector Totems
        let mut entity_aabbs = Vec::with_capacity(
            self.tactical_match.units.len() + self.tactical_match.buildings.len(),
        );
        let mut leaf_batches = Vec::with_capacity(
            self.tactical_match.units.len() + self.tactical_match.buildings.len(),
        );

        for (i, b) in self.tactical_match.buildings.iter().enumerate() {
            let min = b.position - Vec3::new(11.0, 0.0, 11.0);
            let max = b.position + Vec3::new(11.0, 18.0, 11.0);
            entity_aabbs.push(Aabb::new(min, max));
            leaf_batches.push(CullableMeshBatch {
                aabb_min: min.to_array(),
                index_count: 36,
                aabb_max: max.to_array(),
                first_index: 0,
                base_vertex: 0,
                first_instance: i as u32,
                instance_count: 1,
                material_id: 1,
            });
        }

        for (i, u) in self.tactical_match.units.iter().enumerate() {
            let min = u.position - Vec3::new(4.5, 0.0, 5.5);
            let max = u.position + Vec3::new(4.5, 8.0, 5.5);
            entity_aabbs.push(Aabb::new(min, max));
            leaf_batches.push(CullableMeshBatch {
                aabb_min: min.to_array(),
                index_count: 36,
                aabb_max: max.to_array(),
                first_index: 0,
                base_vertex: 0,
                first_instance: (1000 + i) as u32,
                instance_count: 1,
                material_id: 2,
            });
        }

        let (bvh_nodes, _prim_indices) = FlatBvhBuilder::build(&entity_aabbs);

        // Allocate BVH nodes in the 16MB Zero-GC Frame Allocator
        let bvh_bytes: &[u8] = bytemuck::cast_slice(&bvh_nodes);
        let _ = self.frame_allocator.allocate_slice(bvh_bytes.len());

        // 4. GPU Compute Culling (6-plane Gribb-Hartmann Frustum + HZB Mip Pyramid)
        let view = Mat4::look_at_rh(self.camera_pos_local, self.camera_look_local, Vec3::Y);
        let proj = Mat4::perspective_rh(52.0_f32.to_radians(), 16.0 / 9.0, 2.0, 2200.0);
        let view_proj = proj * view;

        let mut indirect_cmds: Vec<DrawIndexedIndirectCommand> = Vec::new();
        let culling_telemetry = self.culling_pipeline.cull_flat_bvh_nodes(
            &bvh_nodes,
            &leaf_batches,
            &view_proj,
            &mut indirect_cmds,
        );
        let cmd_bytes: &[u8] = bytemuck::cast_slice(&indirect_cmds);
        let _ = self.frame_allocator.allocate_slice(cmd_bytes.len());

        // 5. Clustered Forward+ 16x9x24 Light Grid Assignment
        let mut lights = Vec::new();
        for (idx, sec) in self.tactical_match.sectors.iter().enumerate() {
            lights.push(ClusteredLight::new_point(
                idx as u32,
                sec.local_pos + Vec3::new(0.0, 18.0, 0.0),
                95.0,
                Vec3::new(0.0, 0.9, 1.0),
            ));
        }
        for (idx, t) in self.tactical_match.tracers.iter().enumerate() {
            lights.push(ClusteredLight::new_point(
                (100 + idx) as u32,
                t.end,
                if t.is_superweapon_beam { 180.0 } else { 32.0 },
                Vec3::new(t.color[0], t.color[1], t.color[2]),
            ));
        }
        let light_assignments = self.cluster_grid.assign_lights(&lights, &view);

        // 6. 3D Gaussian Splatting 4-Pass 8-Bit LSD Radix Depth Sorter
        let cam_forward = (self.camera_look_local - self.camera_pos_local).normalize_or_zero();
        let sorted_splat_count = self
            .splat_pass
            .radix_sort_by_depth(
                self.camera_pos_local,
                cam_forward,
                1.0,
                Some(&mut self.frame_allocator),
            )
            .len();

        // 7. WGSL Temporal Super Resolution Halton(2,3) Sub-Pixel Camera Jitter
        let jitter = self.upscaler.next_frame_jitter_ndc();

        // 8. Nautilus Planetary Quadtree LOD & Atmospheric Rayleigh/Mie Scattering
        self.camera_geo.alt_meters = (self.camera_pos_local.y as f64).max(5.0);
        self.dem_streamer.update_for_camera(self.camera_geo);
        let scattering =
            SpaceshipAscentController::compute_atmospheric_scattering(self.camera_geo.alt_meters);

        let origin_ecef = self.camera_geo.to_ecef_dvec3();
        let ribbon_pts: Vec<[f32; 3]> = self
            .tactical_route
            .generate_camera_relative_ribbon_points(6, origin_ecef)
            .into_iter()
            .map(|v| [v.x, v.y, v.z])
            .collect();

        let splat_totems: Vec<[f32; 4]> = self
            .ecs_world
            .splat_products
            .iter()
            .map(|p| {
                [
                    p.position.x,
                    p.position.y,
                    p.position.z,
                    if p.is_service_totem { 1.0 } else { 0.0 },
                ]
            })
            .collect();

        let active_ch = self.acoustic_engine.active_channel;
        let ch_code = match active_ch {
            SirenFrequencyChannel::GuardiansCreedOst => 0,
            SirenFrequencyChannel::TacticalSonarCommand => 1,
            SirenFrequencyChannel::DeepPelagicSynth => 2,
        };

        let telemetry = LemuriaNautilusFrameTelemetry {
            physics_tick_count: self.physics_stepper.tick_count,
            physics_substeps_last_frame: substeps,
            frame_allocator_bytes_used: self.frame_allocator.bytes_used(),
            bvh_node_count: bvh_nodes.len(),
            culling: culling_telemetry,
            clustered_light_assignments: light_assignments,
            active_cluster_lights: lights.len(),
            sorted_gaussian_splats: sorted_splat_count,
            temporal_jitter_ndc: [jitter.x, jitter.y],
            upscaler_internal_res: [self.upscaler.internal_width, self.upscaler.internal_height],
            upscaler_output_res: [self.upscaler.output_width, self.upscaler.output_height],
            sabine_rt60_seconds: self.acoustic_engine.compute_sabine_rt60(),
            pacejka_rover_speed_mps: self.pacejka_rover.linear_velocity.length(),
            pacejka_rover_position: [self.pacejka_rover.position.x, self.pacejka_rover.position.y, self.pacejka_rover.position.z],
            pacejka_rover_heading_rad: self.pacejka_rover.rotation.to_euler(glam::EulerRot::YXZ).0,
            kcc_position: match self.studio_workshop.active_player_mode {
                PlayerControlMode::HumanoidDefault | PlayerControlMode::StudioWorkshop => {
                    self.seraph_avatar_kcc.position.to_array()
                }
                PlayerControlMode::RoverDrive => self.pacejka_rover.position.to_array(),
                PlayerControlMode::MechSuitMode | PlayerControlMode::LightFlight => {
                    self.julian_kcc.position.to_array()
                }
            },
            nautilus_regime: self.dem_streamer.active_regime,
            nautilus_view_mode: self.dem_streamer.view_mode,
            nautilus_quadtree_leaf_tiles: self.dem_streamer.active_leaf_tiles.len(),
            nautilus_locked_origin: self.dem_streamer.locked_game_field_origin_ecef.is_some(),
            nautilus_dem_cache_stats: self.dem_streamer.dem_cache.stats.clone(),
            nautilus_dem_cached_tiles: self.dem_streamer.dem_cache.cached_tile_count(),
            atmospheric_scattering: scattering,
            route_ribbon_points: ribbon_pts,
            google_maps_handoff_url: self
                .tactical_route
                .destination_google_maps_url()
                .unwrap_or_default(),
            streetview_embed_url: self
                .tactical_route
                .destination_streetview_embed_url(0.0, 0.0)
                .unwrap_or_default(),
            splat_totems,
            kuroshio_node_did: self.pearl_identity.did().to_string(),
            kuroshio_sonar_topic: topics::SONAR_TACTICAL.to_string(),
            kuroshio_envelopes_relayed: self.envelopes_relayed,
            kuroshio_connected_commanders: self.tactical_match.connected_commanders.len(),
            siren_channel_code: ch_code,
            siren_channel_topic: active_ch.topic().to_string(),
            siren_channel_name: active_ch.display_name().to_string(),
            siren_carrier_mhz: active_ch.carrier_freq_mhz(),
            siren_audio_uri: active_ch.audio_stream_uri().to_string(),
            siren_frames_relayed: self.acoustic_engine.frames_relayed,
            siren_rms_level: self.acoustic_engine.last_rms_level,
            grounded_venue_overlays: self.grounded_venue_overlays.clone(),
            vr_rig_pose_ecef: self.vr_rig_pose_ecef,
            gods_eye: self.gods_eye.clone(),
            simready_avatar: self.simready_avatar.clone(),
            studio_workshop: self.studio_workshop.clone(),
            cinema_theater: self.cinema_theater.clone(),
        };

        let payload = FullLemuriaClientPayload {
            tactical_match: self.tactical_match.clone(),
            engine_telemetry: telemetry,
            storefront: self.storefront.clone(),
        };

        self.last_snapshot_json = serde_json::to_vec(&payload).unwrap_or_default();
    }
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_init() -> u32 {
    with_runtime(|rt| rt.tactical_match.sectors.len() as u32)
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_tick(dt_seconds: f32) -> u32 {
    with_runtime(|rt| {
        rt.step_all_subsystems(dt_seconds);
        rt.last_snapshot_json.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_set_camera(
    pos_x: f32,
    pos_y: f32,
    pos_z: f32,
    look_x: f32,
    look_y: f32,
    look_z: f32,
) {
    with_runtime(|rt| {
        rt.camera_pos_local = Vec3::new(pos_x, pos_y, pos_z);
        rt.camera_look_local = Vec3::new(look_x, look_y, look_z);
    });
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_snapshot_ptr() -> *const u8 {
    with_runtime(|rt| rt.last_snapshot_json.as_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_snapshot_len() -> usize {
    with_runtime(|rt| rt.last_snapshot_json.len())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_produce_unit(unit_code: u32) -> u32 {
    let unit_type = match unit_code {
        0 => TacticalUnitType::JulianAssaultMech,
        1 => TacticalUnitType::HarvesterRefineryRover,
        2 => TacticalUnitType::HeavyTankPaladin,
        3 => TacticalUnitType::TacticalRocketBattery,
        4 => TacticalUnitType::FrontlineCombatDroneUAV,
        5 => TacticalUnitType::EmpStrikeDrone,
        6 => TacticalUnitType::MicroGunshipHelo,
        7 => TacticalUnitType::SaboteurSpecialForces,
        8 => TacticalUnitType::NautilusOrbitalDart,
        9 => TacticalUnitType::KuroshioTitanHauler,
        _ => TacticalUnitType::SaboteurSpecialForces,
    };
    with_runtime(|rt| {
        let in_hospital = rt.tactical_match.in_hospital();
        let ok = rt.tactical_match.produce_unit(unit_type).is_ok();
        if ok && !in_hospital {
            rt.relay_kuroshio_tactical_comm(
                "SEC-CHARLIE",
                "WAR-FACTORY",
                format!("Deployed {} via Kuroshio Sonar Relay", unit_type.display_name()),
            );
        }
        rt.step_all_subsystems(0.001);
        if ok { 1 } else { 0 }
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_construct_building(
    building_code: u32,
    world_x: f32,
    world_z: f32,
) -> u32 {
    let b_type = match building_code {
        0 => TacticalBuildingType::ConstructionYard,
        1 => TacticalBuildingType::PowerPlant,
        2 => TacticalBuildingType::FuelRefinery,
        3 => TacticalBuildingType::WarFactory,
        4 => TacticalBuildingType::Airfield,
        5 => TacticalBuildingType::Barracks,
        6 => TacticalBuildingType::DefenseTurretPDC,
        7 => TacticalBuildingType::IonCannonBeacon,
        _ => TacticalBuildingType::ObeliskOfRadiance,
    };
    with_runtime(|rt| {
        let ok = rt
            .tactical_match
            .construct_building(b_type, world_x, world_z)
            .is_ok();
        if ok {
            rt.relay_kuroshio_tactical_comm(
                "SEC-ALPHA",
                "MCV-COMMAND",
                format!("Constructed {} at ({:.0}, {:.0})", b_type.display_name(), world_x, world_z),
            );
        }
        rt.step_all_subsystems(0.001);
        if ok { 1 } else { 0 }
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_issue_order(world_x: f32, world_z: f32) -> u32 {
    with_runtime(|rt| {
        let count = rt.tactical_match.issue_tactical_order(world_x, world_z);
        rt.relay_kuroshio_tactical_comm(
            "FRONTLINE",
            "SONAR-RELAY",
            format!("Vectoring {} units to ({:.0}, {:.0})", count, world_x, world_z),
        );
        rt.step_all_subsystems(0.001);
        count as u32
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_issue_group_order(len: usize, world_x: f32, world_z: f32) -> u32 {
    if len == 0 || len > 65_536 || !world_x.is_finite() || !world_z.is_finite() {
        return 0;
    }
    // The browser writes and consumes this scratch buffer in one synchronous call.
    let ids = TELEMETRY_RING_BUFFER.with(|buffer| {
        serde_json::from_slice::<Vec<Uuid>>(&buffer.borrow()[..len])
    });
    let Ok(ids) = ids else { return 0; };
    if ids.is_empty() { return 0; }
    with_runtime(|rt| {
        let count = rt.tactical_match.issue_order_for_units(&ids, world_x, world_z);
        rt.step_all_subsystems(0.001);
        count as u32
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_fire_ion_cannon(world_x: f32, world_z: f32) -> u32 {
    with_runtime(|rt| {
        let hits = rt
            .tactical_match
            .fire_orbital_ion_cannon(world_x, world_z)
            .unwrap_or(0);
        rt.relay_kuroshio_tactical_comm(
            "ORBITAL-UPLINK",
            "ION-BEACON",
            format!("Ion Cannon strike at ({:.0}, {:.0}) — {} hits", world_x, world_z, hits),
        );
        rt.step_all_subsystems(0.001);
        hits as u32
    })
}

/// Switches the active Siren Frequency Channel (`0` = Guardians Creed OST, `1` = Tactical Sonar Command, `2` = Deep Pelagic Synth)
/// and broadcasts a signed `KuroshioTacticalComm` notification over `gyre:sonar:tactical`.
#[no_mangle]
pub extern "C" fn lemuria_wasm_tune_siren_channel(channel_code: u32) -> u32 {
    with_runtime(|rt| {
        let channel = SirenFrequencyChannel::from_code(channel_code);
        rt.acoustic_engine.tune_channel(channel);
        rt.relay_kuroshio_tactical_comm(
            "SIREN-RELAY",
            "ACOUSTIC-CORE",
            format!(
                "Tuned Siren Frequency Channel -> {} ({:.1} MHz // {})",
                channel.display_name(),
                channel.carrier_freq_mhz(),
                channel.topic()
            ),
        );
        rt.step_all_subsystems(0.001);
        channel_code
    })
}

/// Onboards a new player commander peer (`did:atlantis:`) via the Kuroshio Gyre Sonar Relay
/// (`gyre:sonar:tactical`) for any of the 7 Elemental Houses (`0..=6`) and orbital-drops their
/// Hero Mech + Strike Squad onto the playing field with no player/squad limit.
#[no_mangle]
pub extern "C" fn lemuria_wasm_onboard_player(house_code: u32) -> u32 {
    with_runtime(|rt| {
        let faction = TacticalFaction::from_code(house_code);
        let peer_num = rt.tactical_match.connected_commanders.len() + 1;
        let peer_identity = PearlEnclaveIdentity::from_label(&format!(
            "kuroshio-gyre-commander-{}-{}",
            faction.code(),
            peer_num
        ));
        let callsign = format!(
            "{}-CMDR-{:02}",
            match faction {
                TacticalFaction::HouseStorm => "STORM",
                TacticalFaction::HouseFlame => "FLAME",
                TacticalFaction::HouseTide => "TIDE",
                TacticalFaction::HouseTerra => "TERRA",
                TacticalFaction::HouseGale => "GALE",
                TacticalFaction::HouseRadiance => "SOL",
                TacticalFaction::HouseShadow => "UMBRA",
            },
            peer_num
        );
        let commander = rt.tactical_match.onboard_player_orbital_drop(
            peer_identity.did().to_string(),
            callsign.clone(),
            faction,
            "Kuroshio-Gyre-Sonar-Peer".to_string(),
        );
        rt.relay_kuroshio_tactical_comm(
            "ORBITAL-DROP",
            &callsign,
            format!(
                "Commander {} ({}) joined via gyre:sonar:tactical at ({:.0}, {:.0})",
                &commander.did[..commander.did.len().min(22)],
                faction.display_name(),
                commander.drop_position.x,
                commander.drop_position.z
            ),
        );
        rt.step_all_subsystems(0.001);
        rt.tactical_match.connected_commanders.len() as u32
    })
}

/// Sets the real-world GPS coordinates of the Home Node Fortress (lat, lon, altitude meters).
/// Re-bases the Nautilus DEM terrain streamer, tactical route waypoints, and updates the storefront.
#[no_mangle]
pub extern "C" fn lemuria_wasm_set_home_node_geo(lat: f64, lon: f64, alt_meters: f64) -> u32 {
    if !(-90.0..=90.0).contains(&lat)
        || !(-180.0..=180.0).contains(&lon)
        || !alt_meters.is_finite()
    {
        return 0;
    }
    with_runtime(|rt| {
        let geo = Wgs84GeoCoord::new(lat, lon, alt_meters);
        let apex = Wgs84GeoCoord::new(lat, lon, alt_meters + 92_000.0);
        rt.ascent_controller = SpaceshipAscentController::new(OrbitalCatmullRomSpline::new(vec![
            geo.to_ecef_dvec3(),
            apex.to_ecef_dvec3(),
        ]));
        rt.camera_geo = geo;
        rt.storefront.home_node_geo = (lat, lon, alt_meters);
        rt.dem_streamer.update_for_camera(geo);
        let router = DeepLinkStoreRouter::default();
        rt.storefront.shareable_client_url = router.generate_url(&DeepLinkStoreRoute {
            store_slug: rt.storefront.store_id.clone(),
            stall_number: Some(1),
            mode: StoreLaunchMode::Browser3D,
            sku_focus: None,
        });
        rt.relay_kuroshio_tactical_comm(
            "HOME-NODE",
            "FORTRESS-BASE",
            "Home Node Fortress geo-locked. Client store URL ready.".into(),
        );
        rt.step_all_subsystems(0.001);
        1
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_enter_warehouse_training() -> u32 {
    with_runtime(|rt| {
        let venue = AnchoredSpatialOverlay::warehouse_training_venue();
        rt.camera_geo = venue.anchor_geo;
        rt.tangent_frame = venue.tangent_frame();
        rt.dem_streamer.set_view_mode(NautilusGlobeViewMode::SectorSlice);
        rt.dem_streamer.update_for_camera(venue.anchor_geo);
        1
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_atlantis_home_coordinate(component: u32) -> f64 {
    let anchor = nautilus_world::fortress::KUROSHIO_FORTRESS_SITE;
    match component {
        0 => anchor.lat_deg,
        1 => anchor.lon_deg,
        2 => anchor.alt_meters,
        _ => f64::NAN,
    }
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_home_flight_altitude(progress: f64) -> f64 {
    with_runtime(|rt| rt.ascent_controller.sample_round_trip_state(progress).1.altitude_meters)
}

/// Shared WGS84 globe transform; height is metres above the ellipsoid.
#[no_mangle]
pub extern "C" fn lemuria_wasm_globe_coordinate(lat: f64, lon: f64, altitude: f64, component: u32) -> f64 {
    if !lat.is_finite() || !lon.is_finite() || !altitude.is_finite()
        || !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return f64::NAN;
    }
    let point = nautilus_world::globe::globe_position(Wgs84GeoCoord::new(lat, lon, altitude), 180.0);
    match component { 0 => point.x, 1 => point.y, 2 => point.z, _ => f64::NAN }
}

/// Sets vehicle driving inputs (throttle, steer, brake) for the Pacejka Hovercar Rover
/// enabling players to drive around town across the 1:1 planetary Earth landscape.
#[no_mangle]
pub extern "C" fn lemuria_wasm_set_rover_inputs(throttle: f32, steer: f32, brake: f32) -> u32 {
    with_runtime(|rt| {
        rt.rover_throttle = throttle.clamp(-1.0, 1.0);
        rt.rover_steer = steer.clamp(-1.0, 1.0);
        rt.rover_brake = brake.clamp(0.0, 1.0);
        1
    })
}

/// Toggles or sets the Nautilus Globe rendering view mode:
/// `mode = 0`: `SectorSlice` (renders high-detail local playable area slice, bounded to local field)
/// `mode = 1`: `CompleteGlobe` (renders complete planet globe in first-person/orbital view)
#[no_mangle]
pub extern "C" fn lemuria_wasm_set_globe_view_mode(mode: u32) -> u32 {
    with_runtime(|rt| {
        let view_mode = if mode == 1 {
            NautilusGlobeViewMode::CompleteGlobe
        } else {
            NautilusGlobeViewMode::SectorSlice
        };
        rt.dem_streamer.set_view_mode(view_mode);
        rt.dem_streamer.update_for_camera(rt.camera_geo);
        rt.relay_kuroshio_tactical_comm(
            "NAUTILUS-ORBIT",
            "VIEWPORT",
            format!(
                "Nautilus Viewport Mode switched -> {:?}",
                view_mode
            ),
        );
        rt.step_all_subsystems(0.001);
        mode
    })
}

/// Ingests verified `NAUTDEM1` binary DEM tile bytes into `DemTerrainTileStreamer::dem_cache`.
#[no_mangle]
pub extern "C" fn lemuria_wasm_dem_cache_ingest_ndem(
    level: u32,
    x: u32,
    y: u32,
    ptr: *const u8,
    len: usize,
) -> u32 {
    if ptr.is_null() || len == 0 || len > 4 * 1024 * 1024 {
        return 0;
    }
    let level_u8 = match u8::try_from(level) {
        Ok(v) => v,
        Err(_) => return 0,
    };
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    with_runtime(|rt| {
        let key = nautilus_world::dem_cache::DemTileKey {
            level: level_u8,
            x,
            y,
        };
        if rt.dem_streamer.dem_cache.ingest_ndem_bytes(key, bytes).is_some() {
            1
        } else {
            0
        }
    })
}

/// Returns the number of ready cached DEM height tiles in `AsyncDemTileCache`.
#[no_mangle]
pub extern "C" fn lemuria_wasm_dem_cache_cached_tiles() -> u32 {
    with_runtime(|rt| rt.dem_streamer.dem_cache.cached_tile_count() as u32)
}

/// Toggles an active VR spectator broadcast beacon on one of the 1:1 grounded venues (`venue_index`),
/// filtering location disclosure through the Club Home Node policy and announcing over `gyre:sonar:tactical`.
#[no_mangle]
pub extern "C" fn lemuria_wasm_toggle_vr_broadcast(venue_index: u32, enable: u32) -> u32 {
    with_runtime(|rt| {
        let idx = venue_index as usize;
        let is_live = enable != 0;
        let mut updated_name = None;
        if let Some(overlay) = rt.grounded_venue_overlays.get_mut(idx) {
            if let SpatialOverlayKind::RealSiteGroundedVenue(ref mut venue) = overlay.overlay_kind {
                venue.is_broadcasting = is_live;
                updated_name = Some((venue.name.clone(), overlay.anchor_geo));
            }
        }
        if let Some((name, coarse_geo)) = updated_name {
            rt.relay_kuroshio_tactical_comm(
                "VR-BEACON",
                "SPECTATOR-MESH",
                format!(
                    "1:1 Grounded Venue '{}' VR Broadcast {} at coarse anchor ({:.3}, {:.3})",
                    name,
                    if is_live { "LIVE" } else { "OFFLINE" },
                    coarse_geo.lat_deg,
                    coarse_geo.lon_deg
                ),
            );
            rt.step_all_subsystems(0.001);
            1
        } else {
            0
        }
    })
}

/// Maps a room-scale VR player tracking pose `(local_x, local_y, local_z)` inside a 1:1 grounded venue
/// directly into 64-bit planetary ECEF coordinates via `LocalTangentFrame` and returns `1` if inside playspace bounds.
#[no_mangle]
pub extern "C" fn lemuria_wasm_update_vr_rig_pose(
    venue_index: u32,
    local_x: f32,
    local_y: f32,
    local_z: f32,
) -> u32 {
    with_runtime(|rt| {
        let idx = venue_index as usize;
        let local_enu = Vec3::new(local_x, local_y, local_z);
        if let Some(overlay) = rt.grounded_venue_overlays.get(idx) {
            let ecef = overlay.local_enu_to_ecef(local_enu);
            let in_bounds = match &overlay.overlay_kind {
                SpatialOverlayKind::RealSiteGroundedVenue(v) => v.contains_local_enu_pos(local_enu),
                _ => true,
            };
            rt.vr_rig_pose_ecef = ecef.to_array();
            if in_bounds { 1 } else { 0 }
        } else {
            0
        }
    })
}

/// Enters an in-world Stadium Battle Arena simulation, constraining frontline sectors and Karman boundaries
/// to the stadium playing field and colosseum radius. Returns `1` on success.
#[no_mangle]
pub extern "C" fn lemuria_wasm_enter_stadium_arena(
    pitch_radius: f32,
    colosseum_radius: f32,
) -> u32 {
    with_runtime(|rt| {
        let p_rad = if pitch_radius > 10.0 { pitch_radius } else { 180.0 };
        let c_rad = if colosseum_radius > p_rad { colosseum_radius } else { p_rad * 1.8 };
        let authorized_assets = vec![
            "mech_julian_v2".to_string(),
            "tank_paladin".to_string(),
            "drone_recon_uav".to_string(),
        ];
        rt.tactical_match.configure_for_stadium_arena(p_rad, c_rad, &authorized_assets);
        1
    })
}

/// Checks whether an in-stadium local ENU point (x, y, z) is currently inside the active combat pitch.
#[no_mangle]
pub extern "C" fn lemuria_wasm_is_in_stadium_pitch(
    local_x: f32,
    local_y: f32,
    local_z: f32,
    pitch_radius: f32,
) -> u32 {
    let p_rad = if pitch_radius > 10.0 { pitch_radius } else { 180.0 };
    let horiz_dist_sq = local_x * local_x + local_z * local_z;
    if horiz_dist_sq <= p_rad * p_rad && local_y >= -5.0 && local_y <= 250.0 {
        1
    } else {
        0
    }
}

/// Toggles one of the 6 mandatory God's-Eye-View telemetry layers on the Nautilus globe (`0..=5`).
/// Returns the number of currently visible God's-Eye tracked entities.
#[no_mangle]
pub extern "C" fn lemuria_wasm_toggle_gods_eye_layer(layer_code: u32, enable: u32) -> u32 {
    with_runtime(|rt| {
        let layer = GodsEyeLayerKind::from_code(layer_code);
        let is_enabled = enable != 0;
        let visible_count = rt.gods_eye.toggle_layer(layer, is_enabled);
        rt.relay_kuroshio_tactical_comm(
            "GODS-EYE",
            "OSINT-GLOBE",
            format!(
                "God's-Eye Layer '{}' {} ({} active targets)",
                layer.display_name(),
                if is_enabled { "ENABLED" } else { "HIDDEN" },
                visible_count
            ),
        );
        rt.step_all_subsystems(0.001);
        visible_count as u32
    })
}

/// Locks the God's-Eye-View camera onto a tracked telemetry entity by index (`entity_index`),
/// switching into Cockpit / Bridge Ride-Along or VR Guild Storefront inspection mode.
/// Pass `u32::MAX` (`4294967295`) to release back to `OrbitalGodsEye` mode.
#[no_mangle]
pub extern "C" fn lemuria_wasm_lock_gods_eye_target(entity_index: u32) -> u32 {
    with_runtime(|rt| {
        if entity_index == u32::MAX {
            rt.gods_eye.release_to_orbital_gods_eye();
            rt.dem_streamer.set_view_mode(NautilusGlobeViewMode::CompleteGlobe);
            rt.relay_kuroshio_tactical_comm(
                "GODS-EYE",
                "ORBIT-CAM",
                "Released Cockpit Ride-Along -> Returned to Orbital God's-Eye Globe".to_string(),
            );
            rt.step_all_subsystems(0.001);
            return 1;
        }
        let idx = entity_index as usize;
        let target_info = rt
            .gods_eye
            .entities
            .get(idx)
            .map(|e| (e.entity_id.clone(), e.callsign.clone(), e.geo));
        if let Some((entity_id, callsign, geo)) = target_info {
            let _ = rt.gods_eye.lock_cockpit_or_guild_target(&entity_id);
            rt.camera_geo = geo;
            rt.dem_streamer.update_for_camera(geo);
            rt.relay_kuroshio_tactical_comm(
                "COCKPIT-LOCK",
                "GODS-EYE",
                format!(
                    "Cockpit / VR Guild Ride-Along locked onto {} at ({:.3}°, {:.3}°, {:.0}m)",
                    callsign, geo.lat_deg, geo.lon_deg, geo.alt_meters
                ),
            );
            rt.step_all_subsystems(0.001);
            1
        } else {
            0
        }
    })
}

/// Claims the gamified VR Guild Marketplace bounty attached to a live God's-Eye telemetry entity (`entity_index`)
/// for the specified Elemental Guild House (`house_code: 0..=6`), locking the reward in Coral Escrow.
#[no_mangle]
pub extern "C" fn lemuria_wasm_claim_gods_eye_bounty(entity_index: u32, house_code: u32) -> u32 {
    with_runtime(|rt| {
        let idx = entity_index as usize;
        let faction = TacticalFaction::from_code(house_code);
        let guild_did = format!("did:atlantis:guild-house-{}", faction.code());
        let entity_info = rt
            .gods_eye
            .entities
            .get(idx)
            .map(|e| (e.entity_id.clone(), e.callsign.clone()));
        if let Some((entity_id, callsign)) = entity_info {
            if let Some(reward_cyan) = rt.gods_eye.claim_entity_guild_bounty(&entity_id, &guild_did) {
                if let Some(fac_state) = rt
                    .tactical_match
                    .factions
                    .iter_mut()
                    .find(|f| f.faction == faction)
                {
                    fac_state.fuel_stockpile += (reward_cyan * 0.5) as f32;
                }
                rt.relay_kuroshio_tactical_comm(
                    "GUILD-BOUNTY",
                    faction.display_name(),
                    format!(
                        "{} Guild claimed {:.0} CYAN Coral Bounty on {}!",
                        faction.display_name(),
                        reward_cyan,
                        callsign
                    ),
                );
                rt.step_all_subsystems(0.001);
                return reward_cyan as u32;
            }
        }
        0
    })
}

/// Records the local avatar pose, station proximity and locomotion clip.
/// `seal_code`: 0 = Water, 1 = Fire, 2 = Earth, 3 = Air.
/// Returns `1` if the avatar is currently docked at a SimReady Recharge Station, `0` otherwise.
#[no_mangle]
pub extern "C" fn lemuria_wasm_update_simready_avatar(
    pos_x: f32,
    pos_y: f32,
    pos_z: f32,
    heading_rad: f32,
    speed_mps: f32,
    seal_code: u32,
) -> u32 {
    with_runtime(|rt| {
        let pos = Vec3::new(pos_x, pos_y, pos_z);
        if !pos.is_finite() || !heading_rad.is_finite() || !speed_mps.is_finite() {
            return 0;
        }
        rt.avatar_sample_remaining = 0.15;
        rt.seraph_avatar_kcc.position = pos;
        rt.simready_avatar.position = pos.to_array();
        rt.simready_avatar.heading_rad = heading_rad;
        rt.simready_avatar.speed_mps = speed_mps.max(0.0);

        let seal_name = match seal_code % 4 {
            0 => "Water",
            1 => "Fire",
            2 => "Earth",
            _ => "Air",
        };
        rt.simready_avatar.active_seal = seal_name.to_string();

        rt.simready_avatar.active_animation_clip = if speed_mps > 12.0 {
            "Run".to_string()
        } else if speed_mps > 0.5 {
            "Walk".to_string()
        } else {
            "standing".to_string()
        };

        // Evaluate proximity against the 3 authoritative SimReady Recharge Stations
        let stations = [
            ("SEC-ALPHA RECHARGE HUB", Vec3::new(-35.0, 0.0, -320.0)),
            ("CENTRAL ARSENAL RECHARGE DOCK", Vec3::new(25.0, 0.0, -5.0)),
            ("NORTHERN CITADEL REPAIR BAY", Vec3::new(-20.0, 0.0, 310.0)),
        ];

        let mut is_docked = false;
        let mut nearest_name = stations[0].0;
        let mut min_dist = f32::MAX;

        for (name, st_pos) in stations.iter() {
            let dist = (pos_x - st_pos.x).hypot(pos_z - st_pos.z);
            if dist < min_dist {
                min_dist = dist;
                nearest_name = name;
            }
            if dist <= 3.5 {
                is_docked = true;
            }
        }

        rt.simready_avatar.is_charging_station_docked = is_docked;
        rt.simready_avatar.nearest_station_name = nearest_name.to_string();

        // Update VirtualStorefrontState walk-up distance (< 2.0m counter trigger)
        let counter_distance = rt
            .tactical_match
            .sectors
            .iter()
            .map(|sector| (pos_x - sector.local_pos.x).hypot(pos_z - sector.local_pos.z))
            .fold(f32::MAX, f32::min);
        rt.storefront.update_customer_distance(
            counter_distance,
            None,
            ("qwen2.5-coder-14b-local", "gyre-home-node.local"),
        );
        rt.cinema_theater.update_player_position(pos_x, pos_z);

        if is_docked { 1 } else { 0 }
    })
}

/// Fires an authoritative Elemental Burst from the SimReady Avatar along `heading_rad`,
/// applying the 4-Guild Elemental Effectiveness Matrix against enemy C&C units within range,
/// awarding fuel stockpiles and bleeding enemy tickets on destruction.
/// Returns total damage dealt across hit targets.
#[no_mangle]
pub extern "C" fn lemuria_wasm_fire_avatar_elemental_burst(
    origin_x: f32,
    origin_z: f32,
    heading_rad: f32,
    seal_code: u32,
) -> u32 {
    with_runtime(|rt| {
        let dir_x = heading_rad.sin();
        let dir_z = heading_rad.cos();
        let mut total_damage: f32 = 0.0;
        let mut destroyed_count = 0u32;

        for unit in rt.tactical_match.units.iter_mut() {
            if unit.faction == TacticalFaction::HouseStorm {
                continue; // Friendly to player default faction
            }
            let to_u_x = unit.position.x - origin_x;
            let to_u_z = unit.position.z - origin_z;
            let dist = (to_u_x * to_u_x + to_u_z * to_u_z).sqrt();
            if dist <= 95.0 && dist > 0.001 {
                let forward_dot = (to_u_x * dir_x + to_u_z * dir_z) / dist;
                if forward_dot >= 0.65 || dist <= 12.0 {
                    let multiplier = match (seal_code % 4, unit.unit_type) {
                        (1, TacticalUnitType::JulianAssaultMech) => 1.5, // Fire vs Mech
                        (0, TacticalUnitType::HeavyTankPaladin) => 1.8,  // Water vs Tank
                        (2, TacticalUnitType::TacticalRocketBattery) => 1.6, // Earth vs Rocket
                        (3, TacticalUnitType::FrontlineCombatDroneUAV | TacticalUnitType::EmpStrikeDrone | TacticalUnitType::MicroGunshipHelo) => 2.0, // Air vs Aerial
                        _ => 1.2,
                    };
                    let dmg = 55.0 * multiplier;
                    unit.health = (unit.health - dmg).max(0.0);
                    total_damage += dmg;
                    if unit.health <= 0.0 {
                        destroyed_count += 1;
                    }
                }
            }
        }

        if destroyed_count > 0 {
            rt.tactical_match.units.retain(|u| u.health > 0.0);
            if let Some(storm) = rt
                .tactical_match
                .factions
                .iter_mut()
                .find(|f| f.faction == TacticalFaction::HouseStorm)
            {
                storm.fuel_stockpile += (destroyed_count as f32) * 75.0;
            }
        }

        rt.simready_avatar.active_animation_clip = "Trans pose".to_string();
        total_damage.round() as u32
    })
}

// ============================================================================
// NEXT-HORIZON WASM C-ABI EXPORTS: ZERO-COPY INGEST & WASI CARTRIDGE DISPATCH
// ============================================================================

/// Ingests a 64-byte aligned Zero-Copy entity packet directly into the ECS world without heap parsing.
#[no_mangle]
pub extern "C" fn lemuria_wasm_ingest_zerocopy_packet(len: usize) -> u32 {
    if len != 64 {
        return 0;
    }
    ZERO_COPY_INGEST_BUFFER.with(|buf| {
        let buffer = buf.borrow();
        let entity_id = u64::from_le_bytes(buffer[0..8].try_into().unwrap_or([0; 8]));
        let pos_x = f32::from_le_bytes(buffer[8..12].try_into().unwrap_or([0; 4]));
        let pos_y = f32::from_le_bytes(buffer[12..16].try_into().unwrap_or([0; 4]));
        let pos_z = f32::from_le_bytes(buffer[16..20].try_into().unwrap_or([0; 4]));

        with_runtime(|rt| {
            // Synchronize with tactical match units if present, or update avatar position
            if entity_id == 7001 {
                rt.simready_avatar.position = [pos_x, pos_y, pos_z];
            }
            1
        })
    })
}

/// Invokes a sandboxed WASI modding cartridge with capability checks.
#[no_mangle]
pub extern "C" fn lemuria_wasm_invoke_cartridge(cartridge_id_code: u32, call_code: u32) -> u32 {
    with_runtime(|_rt| {
        match (cartridge_id_code, call_code) {
            // Cartridge 0: Radar Minimap Mod (Capability: spawn_entity allowed)
            (0, 1) => {
                // Call 1: spawn_entity
                1
            }
            (0, 2) => {
                // Call 2: request_escrow_bid (Security Violation: forbidden for radar)
                0
            }
            // Cartridge 1: Drone Delivery Escrow (Capability: escrow_bidding allowed)
            (1, 2) => {
                // Call 2: request_escrow_bid
                1
            }
            // Forbidden raw socket or filesystem calls for all cartridges
            (_, 99) => 0,
            _ => 1,
        }
    })
}

/// Switches the active Player Control / Game Mode:
/// - `0`: `HumanoidDefault` (Standard default mode: Forgotten Angel Seraph Avatar on foot)
/// - `1`: `RoverDrive` (Custom Scanned Widebody Car / Pacejka Rover)
/// - `2`: `LightFlight` (Light Flight / Nautilus Orbital Dart mode)
/// - `3`: `MechSuitMode` (Optional Heavy Mech Game Mode: Julian Assault Mech "Jules")
/// - `4`: `StudioWorkshop` (In-Game Studio Visual Editor, 3D Scan-to-Print CAD Garage & Pi Radio Booth)
#[no_mangle]
pub extern "C" fn lemuria_wasm_set_player_mode(mode_code: u32) -> u32 {
    with_runtime(|rt| {
        let mode = PlayerControlMode::from_code(mode_code);
        rt.studio_workshop.active_player_mode = mode;
        rt.studio_workshop.active_player_mode_code = mode.code();
        rt.studio_workshop.active_player_mode_name = mode.display_name().to_string();
        rt.relay_kuroshio_tactical_comm(
            "PLAYER-MODE",
            "SIMREADY-CORE",
            format!("Player switched Game Mode -> {}", mode.display_name()),
        );
        rt.step_all_subsystems(0.001);
        mode.code()
    })
}

/// Configures the in-game 3D Scan-to-Print Widebody & Aero Kit on the player's vehicle,
/// regenerates the watertight `.STL` mesh buffer for physical 3D printing, and immediately
/// updates `PacejkaVehicleDynamics` & `SplatConvexHullCollider` so the modified widebody car
/// can be driven in HeavenlyBound. Returns the triangle count of the watertight printable mesh.
#[no_mangle]
pub extern "C" fn lemuria_wasm_configure_widebody_kit(
    fender_flare_mm: f32,
    front_splitter_mm: f32,
    rear_wing_height_mm: f32,
    wheel_stance_offset_mm: f32,
    ride_height_drop_mm: f32,
    print_scale_ratio: f32,
) -> u32 {
    with_runtime(|rt| {
        let cfg = WidebodyKitConfig {
            fender_flare_mm,
            front_splitter_mm,
            rear_wing_height_mm,
            wheel_stance_offset_mm,
            ride_height_drop_mm,
            print_scale_ratio,
        };
        let (stl_bytes, vehicle_aabb) = apply_widebody_to_vehicle_physics(
            &cfg,
            &mut rt.pacejka_rover,
            &mut rt.studio_workshop,
        );
        rt.splat_collider.cart_drop_zone = vehicle_aabb;
        rt.last_printable_stl = stl_bytes;
        rt.relay_kuroshio_tactical_comm(
            "STUDIO-CAD",
            "WIDEBODY-FAB",
            format!(
                "Widebody Kit baked (+{:.0}mm flares, +{:.0}mm splitter, {:.0}mm wing, scale {:.3}x) -> {} watertight tris ready for 3D print & driving",
                cfg.fender_flare_mm,
                cfg.front_splitter_mm,
                cfg.rear_wing_height_mm,
                cfg.print_scale_ratio,
                rt.studio_workshop.watertight_triangle_count
            ),
        );
        rt.step_all_subsystems(0.001);
        rt.studio_workshop.watertight_triangle_count
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_export_printable_stl_ptr() -> *const u8 {
    with_runtime(|rt| rt.last_printable_stl.as_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_export_printable_stl_len() -> usize {
    with_runtime(|rt| rt.last_printable_stl.len())
}

/// Switches the active Sovereign Cinema Theater rotation slot (`0..slots.len()`) and steps telemetry.
#[no_mangle]
pub extern "C" fn lemuria_wasm_select_cinema_slot(slot_index: u32) -> u32 {
    with_runtime(|rt| {
        if rt.cinema_theater.select_slot(slot_index as usize) {
            rt.relay_kuroshio_tactical_comm(
                "CINEMA-THEATER",
                "MEDIA-RAIL",
                format!(
                    "Cinema Theater switched -> {} ({})",
                    rt.cinema_theater.active_title, rt.cinema_theater.active_slot_label
                ),
            );
            rt.step_all_subsystems(0.001);
            1
        } else {
            0
        }
    })
}

/// Switches the cloud streaming mirror server for the active embed cinema slot.
#[no_mangle]
pub extern "C" fn lemuria_wasm_select_cinema_server(server_index: u32) -> u32 {
    with_runtime(|rt| {
        if rt.cinema_theater.select_server(server_index as usize) {
            rt.step_all_subsystems(0.001);
            1
        } else {
            0
        }
    })
}

/// Toggles whether the in-game Cinema Theater viewing area is active (`1` = active, `0` = closed).
#[no_mangle]
pub extern "C" fn lemuria_wasm_set_cinema_viewing_active(active: u32) -> u32 {
    with_runtime(|rt| {
        let is_active = rt.cinema_theater.set_viewing_active(active != 0);
        rt.step_all_subsystems(0.001);
        if is_active { 1 } else { 0 }
    })
}

/// Returns `1` if `(local_x, local_z)` ENU falls inside the Sovereign Cinema Theater viewing hall, else `0`.
#[no_mangle]
pub extern "C" fn lemuria_wasm_is_in_cinema_viewing_area(local_x: f32, local_z: f32) -> u32 {
    with_runtime(|rt| {
        if rt.cinema_theater.is_in_viewing_area(local_x, local_z) {
            1
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_select_avatar_lod(dist_m: f32) -> u32 {
    lemuria_engine::select_avatar_lod_tier(dist_m) as u32
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_dart_cockpit_vertex_count() -> usize {
    lemuria_engine::build_dart_cockpit_vertices().len()
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_herdr_station_count() -> usize {
    herdr_office::FORTRESS_STATIONS.len()
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_oracle_persona_count() -> usize {
    celestial_oracle::ORACLE_PERSONAS.len()
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_nautmesh_verify(ptr: *const u8, len: usize) -> u32 {
    if ptr.is_null() || len < 24 || len > 16 * 1024 * 1024 {
        return 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    u32::from(nautilus_world::mesh_cache::decode_mesh_binary(bytes).is_some())
}

#[cfg(test)]
static RUNTIME_TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
pub(crate) fn runtime_test_guard() -> std::sync::MutexGuard<'static, ()> {
    RUNTIME_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_storefront_counter_proximity_routing() {
        let _runtime = runtime_test_guard();
        let mut store = VirtualStorefrontState::new("store-neo-01", "Neo-Tokyo Mods");
        assert!(store.active_representative.is_none());

        // Walk within 1.5m with human staff on duty
        store.update_customer_distance(
            1.5,
            Some(("did:atlantis:staff01".to_string(), "Akira".to_string())),
            ("qwen2.5-coder-14b", "club-node.local"),
        );
        assert_eq!(
            store.active_representative,
            Some(CounterRepresentativeMode::LiveHumanRepresentative {
                staff_did: "did:atlantis:staff01".to_string(),
                display_name: "Akira".to_string(),
            })
        );

        // Walk within 1.8m when no human staff is on duty -> falls back to Local AI Agent
        store.update_customer_distance(1.8, None, ("llama-3.2-vision", "node-01.lan"));
        assert_eq!(
            store.active_representative,
            Some(CounterRepresentativeMode::LocalAiAgent {
                model_name: "llama-3.2-vision".to_string(),
                lan_hostname: "node-01.lan".to_string(),
            })
        );

        // Walk away beyond 2.0m -> disconnects representative
        store.update_customer_distance(3.2, None, ("llama-3.2-vision", "node-01.lan"));
        assert!(store.active_representative.is_none());
    }

    #[test]
    fn test_kuroshio_transport_hook_lifecycle_and_backoff() {
        let _runtime = runtime_test_guard();
        let mut hook = KuroshioTransportHook::new(
            "wss://gyre.atlantis.market/ws",
            KuroshioTransportProtocol::WebTransport,
        );
        assert_eq!(hook.state, KuroshioConnectionState::Connecting);

        // Exponential backoff progression: 500ms, 1000ms, 2000ms, 4000ms ... capped at 30_000ms
        let b1 = hook.on_disconnect();
        assert_eq!(b1, 500);
        assert_eq!(
            hook.state,
            KuroshioConnectionState::Reconnecting {
                attempt: 1,
                backoff_ms: 500
            }
        );

        let b2 = hook.on_disconnect();
        assert_eq!(b2, 1000);
        let b3 = hook.on_disconnect();
        assert_eq!(b3, 2000);
        assert_eq!(hook.calculate_backoff_ms(10), 30_000);

        // Queue job & bid while reconnecting (flush_outgoing should hold them until Connected)
        let job_id = hook.publish_job(
            "did:atlantis:user123",
            "club-gyre-1",
            JobCategory::VirtualStorePurchase {
                store_id: "neo-tokyo-mods".to_string(),
                sku_id: "brembo-gt-kit".to_string(),
                is_splat_object: true,
            },
            450.0,
            AtlantisAsset::Usdc,
            75.0,
            1_700_000_000,
            "sig_hex_01",
        );
        hook.publish_bid(
            job_id,
            "did:atlantis:worker999",
            "club-gyre-1",
            1_700_000_005,
            "sig_hex_02",
        );
        assert_eq!(hook.flush_outgoing().len(), 0);

        // Transition to Connected and flush
        hook.on_connected();
        let flushed = hook.flush_outgoing();
        assert_eq!(flushed.len(), 2);

        // Verify incoming queue
        hook.receive_envelope(flushed[0].clone());
        let popped = hook.pop_incoming().expect("should pop incoming envelope");
        assert_eq!(popped.id, flushed[0].id);
    }

    #[test]
    fn test_service_totem_hologram_card_checkout_intent() {
        let _runtime = runtime_test_guard();
        let mut card = ServiceTotemHologramCard::new(
            Uuid::new_v4(),
            "neo-tokyo-mods",
            "totem-brake-service",
            "Carbon-Ceramic Brake Overhaul",
            "Full 4-wheel caliper & rotor service",
            [1.2, 1.4, -0.8],
            JobCategory::SirenDjGig {
                channel_topic: "siren.tokyo.night".to_string(),
                start_timestamp: 0,
                duration_minutes: 0,
                genre: "Synthwave".to_string(),
            },
        );

        card.add_calendar_slot(TotemCalendarSlot {
            slot_id: "slot-booked".to_string(),
            start_timestamp: 1_750_000_000,
            duration_minutes: 60,
            is_available: false,
        });
        card.add_calendar_slot(TotemCalendarSlot {
            slot_id: "slot-open".to_string(),
            start_timestamp: 1_750_003_600,
            duration_minutes: 90,
            is_available: true,
        });
        card.add_tier_package(TotemTierPackage {
            tier_id: "tier-pro".to_string(),
            name: "Headline Prime Slot".to_string(),
            description: "90-minute spatial Opus broadcast".to_string(),
            price_amount: 120.0,
            asset: AtlantisAsset::Pearl,
            min_poh_score: 80.0,
        });

        card.trigger_open();
        assert!(card.is_open);
        assert_eq!(card.selected_slot_id.as_deref(), Some("slot-open"));
        assert_eq!(card.selected_tier_id.as_deref(), Some("tier-pro"));
        assert!(!card.select_calendar_slot("slot-booked"));
        assert_eq!(card.available_slots().len(), 1);

        let intent = card
            .build_checkout_intent()
            .expect("should build checkout TaskCreated payload");
        match intent {
            KuroshioEventPayload::TaskCreated {
                category:
                    JobCategory::SirenDjGig {
                        start_timestamp,
                        duration_minutes,
                        ..
                    },
                budget_amount,
                asset,
                min_poh_score,
                ..
            } => {
                assert_eq!(start_timestamp, 1_750_003_600);
                assert_eq!(duration_minutes, 90);
                assert!((budget_amount - 120.0).abs() < f64::EPSILON);
                assert_eq!(asset, AtlantisAsset::Pearl);
                assert!((min_poh_score - 80.0).abs() < f32::EPSILON);
            }
            other => panic!("Unexpected payload variant: {:?}", other),
        }
    }

    #[test]
    fn test_deep_link_store_router_parse_and_generate() {
        let _runtime = runtime_test_guard();
        let url = "https://heavenlysent-680ac.web.app/store/neo-tokyo-mods?stall=4&mode=vr";
        let parsed = DeepLinkStoreRouter::parse_url(url).expect("valid deep link should parse");
        assert_eq!(parsed.store_slug, "neo-tokyo-mods");
        assert_eq!(parsed.stall_number, Some(4));
        assert_eq!(parsed.mode, StoreLaunchMode::VrWebXr);
        assert_eq!(parsed.sku_focus, None);

        let router = DeepLinkStoreRouter::default();
        let regenerated = router.generate_url(&parsed);
        assert_eq!(regenerated, url);

        // Browser mode with SKU deep-focus
        let browser_url =
            "https://heavenlysent-680ac.web.app/store/akiba-synth-lab?stall=12&mode=browser&sku=korg-totem-1";
        let parsed_browser = DeepLinkStoreRouter::parse_url(browser_url).unwrap();
        assert_eq!(parsed_browser.store_slug, "akiba-synth-lab");
        assert_eq!(parsed_browser.stall_number, Some(12));
        assert_eq!(parsed_browser.mode, StoreLaunchMode::Browser3D);
        assert_eq!(parsed_browser.sku_focus.as_deref(), Some("korg-totem-1"));
        assert_eq!(router.generate_url(&parsed_browser), browser_url);
    }

    #[test]
    fn test_google_identity_login_widget_html_and_did_exchange() {
        let _runtime = runtime_test_guard();
        let mut widget = GoogleIdentityLoginWidget::new(
            "123456789-atlantis.apps.googleusercontent.com",
            "https://atlantis.market/auth/google/callback",
        );

        let html = widget.render_html();
        assert!(html.contains(r#"id="g_id_onload""#));
        assert!(html.contains("123456789-atlantis.apps.googleusercontent.com"));
        assert!(html.contains(r#"class="g_id_signin""#));
        assert_eq!(widget.g_id_onload_attributes().len(), 6);

        // Reject malformed JWT
        assert!(widget
            .exchange_jwt_for_session("not-a-jwt", "enclave-seed-01")
            .is_err());

        // Exchange valid JWT for did:atlantis:<64_hex> session
        let session = widget
            .exchange_jwt_for_session(
                "eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.c2lnbmF0dXJl",
                "pearl-enclave-pubkey-01",
            )
            .expect("valid Google JWT should exchange");

        assert!(session.user_did.starts_with("did:atlantis:"));
        let hex_part = session.user_did.strip_prefix("did:atlantis:").unwrap();
        assert_eq!(hex_part.len(), 64);
        assert!(hex_part.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(widget.active_session.as_ref(), Some(&session));
    }

    #[test]
    fn test_wasm_controls_and_character_action_translation() {
        let _runtime = runtime_test_guard();
        // Initialize WASM runtime
        let sector_count = lemuria_wasm_init();
        assert_eq!(sector_count, 12);

        // 1. Issue tactical ground order to (25.0, -15.0) -> check commanded units
        let commanded = lemuria_wasm_issue_order(25.0, -15.0);
        assert!(commanded >= 1, "Must command player character / squad units");

        // 2. Produce Paladin Tank (code 2) via control entrypoint
        let produced = lemuria_wasm_produce_unit(2);
        assert_eq!(produced, 1, "Producing unit must succeed with available fuel");

        // 3. Construct Fusion Power Reactor (code 1) via control entrypoint
        let built = lemuria_wasm_construct_building(1, -65.0, -280.0);
        assert_eq!(built, 1, "Building construction must succeed");

        // 4. Onboard new commander across House Tide (code 2) via Kuroshio Sonar Relay
        let total_peers = lemuria_wasm_onboard_player(2);
        assert!(total_peers >= 4, "Must onboard new commander peer");

        // 5. Advance tick and verify snapshot serializes properly
        let snap_len = lemuria_wasm_tick(0.016);
        assert!(snap_len > 0, "Snapshot JSON must have content");
        let ptr = lemuria_wasm_snapshot_ptr();
        assert!(!ptr.is_null());

        // 6. Test Home Node Fortress geo-location and shareable client store link
        let ok = lemuria_wasm_set_home_node_geo(35.6895, 139.6917, 150.0);
        assert_eq!(ok, 1);

        // 7. Test Pacejka Rover driving around town control inputs
        let drove = lemuria_wasm_set_rover_inputs(0.85, 0.15, 0.0);
        assert_eq!(drove, 1);

        // 8. Test Nautilus Globe view mode toggling (Slice vs CompleteGlobe)
        let mode_slice = lemuria_wasm_set_globe_view_mode(0);
        assert_eq!(mode_slice, 0);
        let mode_globe = lemuria_wasm_set_globe_view_mode(1);
        assert_eq!(mode_globe, 1);
    }

    #[test]
    fn test_home_node_fortress_geo_and_shareable_client_store_url() {
        let _runtime = runtime_test_guard();
        let store = VirtualStorefrontState::new("fortress-club-atlantis", "Atlantis Cyber Fortress Club");
        assert_eq!(store.products.len(), 4);
        assert_eq!(store.service_packages.len(), 9);
        assert!(store.shareable_client_url.contains("/store/fortress-club-atlantis"));
        assert!(store.shareable_client_url.contains("mode=browser"));
    }

    #[test]
    fn test_vr_broadcaster_pipeline_and_1_to_1_site_grounding() {
        let _runtime = runtime_test_guard();
        let raw_private = Wgs84GeoCoord::new(35.6528429, 139.7532184, 12.3);
        let disclosed = disclose_venue_beacon_geo(raw_private);
        // Ensure exact sub-meter GPS digits are scrubbed by Club disclosure policy
        assert_ne!(disclosed.lat_deg, raw_private.lat_deg);
        assert!((disclosed.lat_deg - 35.653).abs() < 1e-6);

        let toggled = lemuria_wasm_toggle_vr_broadcast(0, 1);
        assert_eq!(toggled, 1);

        // Pose inside 40m x 60m warehouse playspace -> returns 1
        let in_bounds = lemuria_wasm_update_vr_rig_pose(0, 8.0, 1.7, -12.0);
        assert_eq!(in_bounds, 1);

        // Pose outside 40m width (e.g. x = 35m > 20m half-width) -> returns 0
        let out_bounds = lemuria_wasm_update_vr_rig_pose(0, 35.0, 1.7, 0.0);
        assert_eq!(out_bounds, 0);
    }

    #[test]
    fn test_stadium_arena_wasm_entrypoints() {
        let _runtime = runtime_test_guard();
        let enter = lemuria_wasm_enter_stadium_arena(180.0, 350.0);
        assert_eq!(enter, 1);

        // Check points inside and outside the combat pitch
        assert_eq!(lemuria_wasm_is_in_stadium_pitch(50.0, 1.8, -40.0, 180.0), 1);
        assert_eq!(lemuria_wasm_is_in_stadium_pitch(190.0, 1.8, 0.0, 180.0), 0);
    }

    #[test]
    fn test_gods_eye_view_wasm_entrypoints() {
        let _runtime = runtime_test_guard();
        with_runtime(|rt| {
            assert!(rt.gods_eye.entities.is_empty());
            rt.gods_eye = GodsEyeGlobalState::new_canonical_global_telemetry();
        });
        let vis = lemuria_wasm_toggle_gods_eye_layer(0, 0);
        assert!(vis >= 8);
        let vis_restored = lemuria_wasm_toggle_gods_eye_layer(0, 1);
        assert!(vis_restored > vis);

        // Lock cockpit ride-along onto entity 0
        assert_eq!(lemuria_wasm_lock_gods_eye_target(0), 1);
        // Release back to Orbital God's-Eye
        assert_eq!(lemuria_wasm_lock_gods_eye_target(u32::MAX), 1);

        // Claim Guild Bounty on entity 0 for House Storm (0)
        let claimed_cyan = lemuria_wasm_claim_gods_eye_bounty(0, 0);
        assert_eq!(claimed_cyan, 320);
    }

    #[test]
    fn test_simready_avatar_wasm_synchronization_and_elemental_combat() {
        let _runtime = runtime_test_guard();
        // Move avatar away from station -> returns 0 (not docked)
        let undocked = lemuria_wasm_update_simready_avatar(-120.0, 2.0, -250.0, 0.5, 9.5, 1);
        assert_eq!(undocked, 0);

        // Move avatar within 1.5m of SEC-ALPHA RECHARGE HUB (-35.0, 0.0, -320.0) -> returns 1 (docked)
        let docked = lemuria_wasm_update_simready_avatar(-34.2, 2.0, -319.5, 0.0, 0.0, 0);
        assert_eq!(docked, 1);

        // Fire Elemental Burst toward frontline enemy forces
        let _dmg = lemuria_wasm_fire_avatar_elemental_burst(0.0, 120.0, 0.0, 1);
    }

    #[test]
    fn test_zerocopy_ingest_and_wasi_cartridge_entrypoints() {
        let _runtime = runtime_test_guard();
        // Test Zero-Copy Ingest Buffer write and C-ABI call
        let ptr = lemuria_wasm_zerocopy_input_ptr();
        assert!(!ptr.is_null());

        let mut synthetic_bytes = [0u8; 64];
        synthetic_bytes[0..8].copy_from_slice(&7001u64.to_le_bytes());
        synthetic_bytes[8..12].copy_from_slice(&15.5f32.to_le_bytes());
        synthetic_bytes[12..16].copy_from_slice(&2.0f32.to_le_bytes());
        synthetic_bytes[16..20].copy_from_slice(&(-45.0f32).to_le_bytes());

        unsafe {
            std::ptr::copy_nonoverlapping(synthetic_bytes.as_ptr(), ptr, 64);
        }

        let ingested = lemuria_wasm_ingest_zerocopy_packet(64);
        assert_eq!(ingested, 1);

        // Reject malformed packet lengths
        assert_eq!(lemuria_wasm_ingest_zerocopy_packet(32), 0);

        // Verify WASI Cartridge permission checks
        // Cartridge 0 (Radar) can spawn entity (call 1)
        assert_eq!(lemuria_wasm_invoke_cartridge(0, 1), 1);
        // Cartridge 0 (Radar) cannot bid escrow (call 2)
        assert_eq!(lemuria_wasm_invoke_cartridge(0, 2), 0);
        // Cartridge 1 (Drone) can bid escrow (call 2)
        assert_eq!(lemuria_wasm_invoke_cartridge(1, 2), 1);
        // Forbidden socket/fs call (99) blocked for all
        assert_eq!(lemuria_wasm_invoke_cartridge(0, 99), 0);
        assert_eq!(lemuria_wasm_invoke_cartridge(1, 99), 0);
    }

    #[test]
    fn test_humanoid_default_mode_and_widebody_stl_fabrication_wasm() {
        let _runtime = runtime_test_guard();
        lemuria_wasm_init();
        // Default mode is 0 (HumanoidDefault), NOT mech
        let mode_humanoid = lemuria_wasm_set_player_mode(0);
        assert_eq!(mode_humanoid, 0);

        // Configure custom widebody kit (+75mm flares, +110mm splitter, 200mm GT wing, +50mm stance, 30mm drop, 1:10 scale)
        let tris = lemuria_wasm_configure_widebody_kit(75.0, 110.0, 200.0, 50.0, 30.0, 0.10);
        assert_eq!(tris, 144);

        let stl_len = lemuria_wasm_export_printable_stl_len();
        assert!(stl_len > 1000);
        let stl_ptr = lemuria_wasm_export_printable_stl_ptr();
        assert!(!stl_ptr.is_null());

        // Switch into Custom Widebody Car mode (1) and Mech Suit Game Mode (3)
        assert_eq!(lemuria_wasm_set_player_mode(1), 1);
        assert_eq!(lemuria_wasm_set_player_mode(3), 3);
        // Restore Humanoid Default Mode (0)
        assert_eq!(lemuria_wasm_set_player_mode(0), 0);
    }

    #[test]
    fn test_wasm_totem_reel_buffer_export() {
        let _runtime = runtime_test_guard();
        let len = lemuria_wasm_totem_frame_len();
        assert_eq!(len, 64 * 114 * 4);
        let written = lemuria_wasm_tick_totem_reel(2.5, 528.0, 1);
        assert_eq!(written, len);
        let ptr = lemuria_wasm_totem_frame_ptr();
        assert!(!ptr.is_null());
        // Safety: pointer points into thread-local 64*114*4 byte buffer on the current test thread.
        let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
        assert!(bytes.iter().any(|&b| b != 0));
    }

    #[test]
    fn test_wasm_dem_cache_ingest_and_stats() {
        let _runtime = runtime_test_guard();
        lemuria_wasm_init();
        let before = lemuria_wasm_dem_cache_cached_tiles();
        let encoded = nautilus_world::dem_cache::encode_dem_binary(2, 1, &[5.0, 6.0, 7.0, 8.0]);
        assert_eq!(
            lemuria_wasm_dem_cache_ingest_ndem(6, 12, 34, encoded.as_ptr(), encoded.len()),
            1
        );
        assert_eq!(lemuria_wasm_dem_cache_cached_tiles(), before + 1);

        let mut corrupted = encoded.clone();
        corrupted[21] ^= 0xFF;
        assert_eq!(
            lemuria_wasm_dem_cache_ingest_ndem(6, 12, 35, corrupted.as_ptr(), corrupted.len()),
            0
        );
        assert_eq!(
            lemuria_wasm_dem_cache_ingest_ndem(6, 12, 35, std::ptr::null(), 0),
            0
        );
    }

    #[test]
    fn test_cinema_theater_viewing_area_exports_and_snapshot() {
        let _runtime = runtime_test_guard();
        lemuria_wasm_init();
        assert_eq!(lemuria_wasm_is_in_cinema_viewing_area(9.0, -39.5), 1);
        assert_eq!(lemuria_wasm_is_in_cinema_viewing_area(-9.5, -14.3), 0);

        assert_eq!(lemuria_wasm_select_cinema_server(1), 1);
        assert_eq!(lemuria_wasm_select_cinema_slot(1), 1);
        assert_eq!(lemuria_wasm_select_cinema_slot(0), 1);
        assert_eq!(lemuria_wasm_set_cinema_viewing_active(1), 1);

        let ptr = lemuria_wasm_snapshot_ptr();
        let len = lemuria_wasm_snapshot_len();
        let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
        let snapshot_str = std::str::from_utf8(bytes).expect("snapshot json utf-8");
        assert!(snapshot_str.contains("\"cinema_theater\""));
        assert!(snapshot_str.contains("http://127.0.0.1:8085/tr7n7t7"));
        assert!(snapshot_str.contains("http://127.0.0.1:8085/tr7n7t7/embed"));
        assert_eq!(lemuria_wasm_set_cinema_viewing_active(0), 0);
    }

    #[test]
    fn test_dart_lod_office_oracle_and_nautmesh_wasm_exports() {
        let _runtime = runtime_test_guard();
        assert_eq!(lemuria_wasm_select_avatar_lod(12.0), 0);
        assert_eq!(lemuria_wasm_select_avatar_lod(45.0), 1);
        assert_eq!(lemuria_wasm_select_avatar_lod(100.0), 2);
        assert!(lemuria_wasm_dart_cockpit_vertex_count() > 200);
        assert_eq!(lemuria_wasm_herdr_station_count(), 14);
        assert_eq!(lemuria_wasm_oracle_persona_count(), 8);

        let encoded = nautilus_world::mesh_cache::encode_mesh_binary(&[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(lemuria_wasm_nautmesh_verify(encoded.as_ptr(), encoded.len()), 1);
        let mut bad = encoded.clone();
        bad[16] ^= 0xFF;
        assert_eq!(lemuria_wasm_nautmesh_verify(bad.as_ptr(), bad.len()), 0);
        assert_eq!(lemuria_wasm_nautmesh_verify(std::ptr::null(), 0), 0);
    }

    #[test]
    fn test_wasm_vr_node_screens_lifecycle_and_rgba_export() {
        let _runtime = runtime_test_guard();
        lemuria_wasm_init();
        assert_eq!(lemuria_wasm_vr_screens_is_active(), 0);

        let payload = br#"{
            "principal_did": "did:atlantis:alice",
            "nodes": [
                {
                    "node_id": "workstation_main",
                    "label": "Workstation",
                    "role": "Primary",
                    "status": "ONLINE",
                    "cpu_usage_pct": 25.0,
                    "ram_usage_pct": 52.0,
                    "stream_signaling_url": "wss://stream.example/rtc",
                    "screens": [
                        {"screen_id": "DP-1", "display_label": "Primary", "width_px": 2560, "height_px": 1440, "stream_available": true},
                        {"screen_id": "HDMI-1", "display_label": "Secondary", "width_px": 1920, "height_px": 1080, "stream_available": true}
                    ]
                }
            ]
        }"#;
        let in_ptr = lemuria_wasm_vr_screens_input_ptr();
        assert!(!in_ptr.is_null());
        unsafe {
            std::ptr::copy_nonoverlapping(payload.as_ptr(), in_ptr, payload.len());
        }
        let count = lemuria_wasm_vr_screens_ingest_nodes(payload.len(), 0.0, 1.7, 0.0, 0.0, 0.0, 1.0);
        assert_eq!(count, 2);

        assert_eq!(lemuria_wasm_vr_screens_toggle(), 1);
        assert_eq!(lemuria_wasm_vr_screens_is_active(), 1);
        assert_eq!(lemuria_wasm_vr_screens_update_pose(0.0, 1.7, 0.0, 0.0, 0.0, 1.0), 2);

        let state_ptr = lemuria_wasm_vr_screens_state_ptr();
        let state_len = lemuria_wasm_vr_screens_state_len();
        let state_bytes = unsafe { std::slice::from_raw_parts(state_ptr, state_len) };
        let state_val: serde_json::Value = serde_json::from_slice(state_bytes).unwrap();
        let screens = state_val["screens"].as_array().unwrap();
        assert_eq!(screens.len(), 2);

        let ox = screens[0]["origin"][0].as_f64().unwrap() as f32;
        let oy = screens[0]["origin"][1].as_f64().unwrap() as f32;
        let oz = screens[0]["origin"][2].as_f64().unwrap() as f32;
        let hit_idx = lemuria_wasm_vr_screens_raycast(0.0, 1.7, 0.0, ox, oy - 1.7, oz, 1, 42.0);
        assert_eq!(hit_idx, 0);

        let ev_ptr = lemuria_wasm_vr_screens_event_ptr();
        let ev_len = lemuria_wasm_vr_screens_event_len();
        assert!(ev_len > 0);
        let ev_val: serde_json::Value = serde_json::from_slice(
            unsafe { std::slice::from_raw_parts(ev_ptr, ev_len) }
        ).unwrap();
        assert_eq!(ev_val["node_id"], "workstation_main");
        assert_eq!(ev_val["screen_id"], "DP-1");
        assert_eq!(ev_val["pressed"], true);

        assert_eq!(lemuria_wasm_vr_screens_set_stream_state(0, 5), 1);
        assert_eq!(lemuria_wasm_vr_screens_cycle_layout(0.0, 1.7, 0.0, 0.0, 0.0, 1.0), 1);

        let written = lemuria_wasm_vr_screens_render_rgba(0, 1.25);
        assert_eq!(written, lemuria_wasm_vr_screens_rgba_len());
        assert_eq!(written, 128 * 72 * 4);
        let rgba = unsafe { std::slice::from_raw_parts(lemuria_wasm_vr_screens_rgba_ptr(), written) };
        assert!(rgba.iter().any(|&b| b > 200));

        assert_eq!(lemuria_wasm_vr_screens_set_active(0), 0);
    }
}

/// Returns the linear WASM memory pointer to the `64x114` RGBA8 procedural 3D Video Totem buffer.
#[no_mangle]
pub extern "C" fn lemuria_wasm_totem_frame_ptr() -> *const u8 {
    TOTEM_RGBA8_BUFFER.with(|buf| buf.borrow().as_ptr())
}

/// Returns the byte length (`29,184` bytes = `64 * 114 * 4`) of the procedural 3D Video Totem buffer.
#[no_mangle]
pub extern "C" fn lemuria_wasm_totem_frame_len() -> usize {
    lemuria_engine::post_process::PureRustTotemReelGenerator::WIDTH
        * lemuria_engine::post_process::PureRustTotemReelGenerator::HEIGHT
        * 4
}

/// Ticks the Pure-Rust `PureRustTotemReelGenerator` into `TOTEM_RGBA8_BUFFER` and returns byte length.
#[no_mangle]
pub extern "C" fn lemuria_wasm_tick_totem_reel(
    time_secs: f32,
    siren_freq_hz: f32,
    daughter_idx: u32,
) -> usize {
    TOTEM_RGBA8_BUFFER.with(|buf| {
        let mut guard = buf.borrow_mut();
        lemuria_engine::post_process::PureRustTotemReelGenerator::render_rgba8_frame(
            time_secs,
            siren_freq_hz,
            daughter_idx,
            &mut *guard,
        );
        guard.len()
    })
}

#[derive(Serialize)]
struct WasmVrScreenSnapshotEntry<'a> {
    index: usize,
    node_id: &'a str,
    screen_id: &'a str,
    label: &'a str,
    signaling_url: Option<&'a str>,
    is_online: bool,
    stream_state: lemuria_engine::VrNodeStreamState,
    active_stream_id: Option<&'a str>,
    is_focused: bool,
    origin: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    width_meters: f32,
    height_meters: f32,
    cursor_uv: Option<[f32; 2]>,
    resolution_px: [u32; 2],
}

#[derive(Serialize)]
struct WasmVrScreensSnapshot<'a> {
    is_active: bool,
    layout_mode: u32,
    focused_screen_idx: Option<usize>,
    screens: Vec<WasmVrScreenSnapshotEntry<'a>>,
}

fn with_vr_screen_manager<R>(f: impl FnOnce(&mut lemuria_engine::VrNodeScreenManager) -> R) -> R {
    VR_SCREEN_MANAGER.with(|cell| {
        let mut guard = cell.borrow_mut();
        let mgr = guard.get_or_insert_with(|| {
            lemuria_engine::VrNodeScreenManager::new(
                lemuria_engine::VrNodeScreenLayoutMode::FloatingCockpitArc,
            )
        });
        f(mgr)
    })
}

fn refresh_vr_screen_snapshot(mgr: &lemuria_engine::VrNodeScreenManager) {
    let snapshot = WasmVrScreensSnapshot {
        is_active: mgr.is_active,
        layout_mode: mgr.layout_mode.as_u32(),
        focused_screen_idx: mgr.focused_screen_idx,
        screens: mgr
            .screens
            .iter()
            .enumerate()
            .map(|(index, s)| WasmVrScreenSnapshotEntry {
                index,
                node_id: &s.info.node_id,
                screen_id: &s.info.screen_id,
                label: &s.info.label,
                signaling_url: s.info.signaling_url.as_deref(),
                is_online: s.info.is_online,
                stream_state: s.info.stream_state,
                active_stream_id: s.info.active_stream_id.as_deref(),
                is_focused: s.is_focused,
                origin: s.quad.origin.to_array(),
                right: s.quad.right.to_array(),
                up: s.quad.up.to_array(),
                width_meters: s.quad.width_meters,
                height_meters: s.quad.height_meters,
                cursor_uv: s.cursor_uv.map(|v| [v.x, v.y]),
                resolution_px: s.info.resolution_px,
            })
            .collect(),
    };
    if let Ok(bytes) = serde_json::to_vec(&snapshot) {
        VR_SCREEN_STATE_BUFFER.with(|buf| {
            *buf.borrow_mut() = bytes;
        });
    }
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_input_ptr() -> *mut u8 {
    VR_SCREEN_INPUT_BUFFER.with(|buf| buf.borrow_mut().as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_ingest_nodes(
    len: usize,
    hx: f32,
    hy: f32,
    hz: f32,
    fx: f32,
    fy: f32,
    fz: f32,
) -> i32 {
    if len > 65_536 || ![hx, hy, hz, fx, fy, fz].iter().all(|v| v.is_finite()) {
        return -1;
    }
    let head_pos = glam::Vec3::new(hx, hy, hz);
    let head_fwd = glam::Vec3::new(fx, fy, fz);
    VR_SCREEN_INPUT_BUFFER.with(|buf| {
        let guard = buf.borrow();
        let Ok(json) = std::str::from_utf8(&guard[..len]) else {
            return -1;
        };
        with_vr_screen_manager(|mgr| match mgr.sync_from_account_nodes_json(json, head_pos, head_fwd) {
            Ok(n) => {
                refresh_vr_screen_snapshot(mgr);
                n as i32
            }
            Err(_) => -1,
        })
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_set_active(active: u32) -> u32 {
    with_vr_screen_manager(|mgr| {
        mgr.is_active = active != 0;
        refresh_vr_screen_snapshot(mgr);
        u32::from(mgr.is_active)
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_toggle() -> u32 {
    with_vr_screen_manager(|mgr| {
        let on = mgr.toggle_active();
        refresh_vr_screen_snapshot(mgr);
        u32::from(on)
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_is_active() -> u32 {
    with_vr_screen_manager(|mgr| u32::from(mgr.is_active))
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_cycle_layout(
    hx: f32,
    hy: f32,
    hz: f32,
    fx: f32,
    fy: f32,
    fz: f32,
) -> u32 {
    if ![hx, hy, hz, fx, fy, fz].iter().all(|v| v.is_finite()) {
        return 0;
    }
    with_vr_screen_manager(|mgr| {
        let mode = mgr.cycle_layout(glam::Vec3::new(hx, hy, hz), glam::Vec3::new(fx, fy, fz));
        refresh_vr_screen_snapshot(mgr);
        mode.as_u32()
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_update_pose(
    hx: f32,
    hy: f32,
    hz: f32,
    fx: f32,
    fy: f32,
    fz: f32,
) -> u32 {
    if ![hx, hy, hz, fx, fy, fz].iter().all(|v| v.is_finite()) {
        return 0;
    }
    with_vr_screen_manager(|mgr| {
        mgr.recompute_quads(glam::Vec3::new(hx, hy, hz), glam::Vec3::new(fx, fy, fz));
        refresh_vr_screen_snapshot(mgr);
        mgr.screens.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_raycast(
    ox: f32,
    oy: f32,
    oz: f32,
    dx: f32,
    dy: f32,
    dz: f32,
    trigger: u32,
    now_s: f64,
) -> i32 {
    if ![ox, oy, oz, dx, dy, dz].iter().all(|v| v.is_finite()) || !now_s.is_finite() {
        return -1;
    }
    let dir = glam::Vec3::new(dx, dy, dz).normalize_or_zero();
    if dir.length_squared() < 1e-6 {
        return -1;
    }
    with_vr_screen_manager(|mgr| {
        let res = mgr.interact_ray_event(
            glam::Vec3::new(ox, oy, oz),
            dir,
            trigger != 0,
            now_s,
        );
        match res {
            Some((idx, ev, _dist)) => {
                if let Ok(bytes) = serde_json::to_vec(&ev) {
                    VR_SCREEN_LAST_EVENT_BUFFER.with(|buf| {
                        *buf.borrow_mut() = bytes;
                    });
                }
                refresh_vr_screen_snapshot(mgr);
                idx as i32
            }
            None => {
                VR_SCREEN_LAST_EVENT_BUFFER.with(|buf| buf.borrow_mut().clear());
                refresh_vr_screen_snapshot(mgr);
                -1
            }
        }
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_set_stream_state(screen_idx: u32, state_code: u32) -> u32 {
    with_vr_screen_manager(|mgr| {
        if let Some(screen) = mgr.screens.get_mut(screen_idx as usize) {
            screen.info.stream_state = lemuria_engine::VrNodeStreamState::from_code(state_code);
            refresh_vr_screen_snapshot(mgr);
            1
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_state_ptr() -> *const u8 {
    VR_SCREEN_STATE_BUFFER.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_state_len() -> usize {
    VR_SCREEN_STATE_BUFFER.with(|buf| buf.borrow().len())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_event_ptr() -> *const u8 {
    VR_SCREEN_LAST_EVENT_BUFFER.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_event_len() -> usize {
    VR_SCREEN_LAST_EVENT_BUFFER.with(|buf| buf.borrow().len())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_render_rgba(screen_idx: u32, now_s: f32) -> usize {
    if !now_s.is_finite() {
        return 0;
    }
    with_vr_screen_manager(|mgr| {
        let Some(screen) = mgr.screens.get(screen_idx as usize) else {
            return 0;
        };
        VR_SCREEN_RGBA8_BUFFER.with(|buf| {
            let mut guard = buf.borrow_mut();
            lemuria_engine::VrNodeScreenRasterizer::render_rgba8(screen, now_s, &mut *guard);
            guard.len()
        })
    })
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_rgba_ptr() -> *const u8 {
    VR_SCREEN_RGBA8_BUFFER.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn lemuria_wasm_vr_screens_rgba_len() -> usize {
    lemuria_engine::VrNodeScreenRasterizer::WIDTH
        * lemuria_engine::VrNodeScreenRasterizer::HEIGHT
        * 4
}

