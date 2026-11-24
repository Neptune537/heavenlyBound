//! # XR Spatial Pointer, Multi-Node Screen Rig & Quest 3 Inspection Bridge (`xr_pointer`)
//!
//! Pure-Rust (WASM-friendly, zero JS/Python) 6DOF Touch Plus controller and hand-tracking spatial
//! raycast picking plus diegetic multi-node, multi-screen VR display management:
//! - Tracks controller pointer pose (origin, direction, target ray) in world space.
//! - Intersects against `SplatConvexHullCollider`, `FlatBvhNode`, and `DiegeticUiQuad` surfaces.
//! - Organizes all screens across all account-bound nodes in `VrNodeScreenManager`.
//! - Rasterizes pure-Rust RGBA8 fallback node/screen HUD frames via `VrNodeScreenRasterizer`.

use crate::physics_audio::SplatConvexHullCollider;
use crate::LemuriaEcsWorld;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Handedness of the XR controller or hand pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XrHandSide {
    Left,
    Right,
}

/// A spatial raycast hit target returned from Quest 3 pointer interaction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialTargetPacket {
    pub target_id: Uuid,
    pub target_label: String,
    pub hit_position_ws: [f32; 3],
    pub hit_normal_ws: [f32; 3],
    pub distance_meters: f32,
    pub is_service_totem: bool,
    pub geodetic_coords: Option<[f64; 3]>, // [lat_deg, lon_deg, alt_meters]
    pub user_action_intent: String,
}

/// Diegetic 3D In-World Quad Surface for projecting UI textures (HUD, Node Screens, or Gauges).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiegeticUiQuad {
    pub origin: Vec3,
    pub right: Vec3, // Local +X tangent vector
    pub up: Vec3,    // Local +Y bitangent vector
    pub width_meters: f32,
    pub height_meters: f32,
}

impl DiegeticUiQuad {
    pub fn new(origin: Vec3, right: Vec3, up: Vec3, width_meters: f32, height_meters: f32) -> Self {
        Self {
            origin,
            right: right.normalize_or_zero(),
            up: up.normalize_or_zero(),
            width_meters,
            height_meters,
        }
    }

    /// Intersects a 3D ray with this quad, returning normalized UV coordinates (0.0 to 1.0) and distance.
    pub fn intersect_ray(&self, ray_origin: Vec3, ray_dir: Vec3) -> Option<(glam::Vec2, f32)> {
        let normal = self.right.cross(self.up).normalize_or_zero();
        let denom = normal.dot(ray_dir);
        if denom.abs() < 1e-5 {
            return None; // Ray is parallel to plane
        }

        let t = (self.origin - ray_origin).dot(normal) / denom;
        if t < 0.0 {
            return None; // Quad is behind the ray
        }

        let hit_point = ray_origin + ray_dir * t;
        let delta = hit_point - self.origin;

        let proj_x = delta.dot(self.right);
        let proj_y = delta.dot(self.up);

        let half_w = self.width_meters * 0.5;
        let half_h = self.height_meters * 0.5;

        if proj_x.abs() <= half_w && proj_y.abs() <= half_h {
            let u = (proj_x + half_w) / self.width_meters;
            let v = 1.0 - ((proj_y + half_h) / self.height_meters); // Top-left UV origin
            Some((glam::Vec2::new(u, v), t))
        } else {
            None
        }
    }
}

/// Truthful connection / stream state for an in-game VR node display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VrNodeStreamState {
    SignInRequired,
    NoNodesBound,
    Offline,
    StreamUnavailable,
    Connecting,
    LiveWebRtc,
}

impl VrNodeStreamState {
    pub fn badge_text(&self) -> &'static str {
        match self {
            Self::SignInRequired => "SIGN IN",
            Self::NoNodesBound => "NO NODES",
            Self::Offline => "OFFLINE",
            Self::StreamUnavailable => "NO STREAM",
            Self::Connecting => "CONNECTING",
            Self::LiveWebRtc => "LIVE WEBRTC",
        }
    }

    pub fn from_code(code: u32) -> Self {
        match code {
            0 => Self::SignInRequired,
            1 => Self::NoNodesBound,
            2 => Self::Offline,
            3 => Self::StreamUnavailable,
            4 => Self::Connecting,
            5 => Self::LiveWebRtc,
            _ => Self::StreamUnavailable,
        }
    }
}

fn default_screen_id() -> String {
    "display-0".to_string()
}

fn default_stream_state() -> VrNodeStreamState {
    VrNodeStreamState::StreamUnavailable
}

/// Operational state of a single physical/virtual screen on a node tied to the user's account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoundNodeScreenInfo {
    pub node_id: String,
    #[serde(default = "default_screen_id")]
    pub screen_id: String,
    pub principal_did: String,
    pub label: String,
    #[serde(default)]
    pub node_role: String,
    #[serde(default)]
    pub host_endpoint: String,
    #[serde(default)]
    pub signaling_url: Option<String>,
    pub is_online: bool,
    pub cpu_usage_pct: f32,
    pub ram_usage_pct: f32,
    pub resolution_px: [u32; 2],
    pub active_stream_id: Option<String>,
    #[serde(default)]
    pub ecef_anchor: Option<[f64; 3]>,
    #[serde(default = "default_stream_state")]
    pub stream_state: VrNodeStreamState,
}

/// Event emitted when a VR controller or pointer interacts with a bound node screen quad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VrScreenInputEvent {
    pub node_id: String,
    pub screen_id: String,
    pub session_id: Option<String>,
    pub uv: [f32; 2],
    pub pressed: bool,
    pub timestamp_s: f64,
}

/// Layout mode for presenting all bound node screens inside VR gameplay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VrNodeScreenLayoutMode {
    /// Circular panoramic arc orbiting around the player's head pose (supports multi-row > 4 screens).
    FloatingCockpitArc,
    /// Diegetic multi-monitor wall bank pinned ahead of the player / office station.
    WorldAnchoredStation,
    /// Compact wrist-mounted preview matrix.
    WristHudMatrix,
}

impl VrNodeScreenLayoutMode {
    pub fn next(self) -> Self {
        match self {
            Self::FloatingCockpitArc => Self::WorldAnchoredStation,
            Self::WorldAnchoredStation => Self::WristHudMatrix,
            Self::WristHudMatrix => Self::FloatingCockpitArc,
        }
    }

    pub fn as_u32(self) -> u32 {
        match self {
            Self::FloatingCockpitArc => 0,
            Self::WorldAnchoredStation => 1,
            Self::WristHudMatrix => 2,
        }
    }
}

/// A diegetic VR interactive node display screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VrNodeScreenDisplay {
    pub screen_id: Uuid,
    pub info: BoundNodeScreenInfo,
    pub quad: DiegeticUiQuad,
    pub is_focused: bool,
    pub cursor_uv: Option<glam::Vec2>,
    pub last_interaction_time_s: f64,
}

#[derive(Debug, Deserialize)]
struct RawApiScreen {
    screen_id: String,
    #[serde(default)]
    display_label: String,
    #[serde(default = "default_width")]
    width_px: u32,
    #[serde(default = "default_height")]
    height_px: u32,
    #[serde(default)]
    stream_available: bool,
}

fn default_width() -> u32 {
    1920
}
fn default_height() -> u32 {
    1080
}

#[derive(Debug, Deserialize)]
struct RawApiNode {
    node_id: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    role: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    cpu_usage_pct: f32,
    #[serde(default)]
    ram_usage_pct: f32,
    #[serde(default)]
    stream_signaling_url: Option<String>,
    #[serde(default)]
    ecef_anchor: Option<[f64; 3]>,
    #[serde(default)]
    screens: Vec<RawApiScreen>,
}

#[derive(Debug, Deserialize)]
struct RawAccountNodesEnvelope {
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    principal_did: Option<String>,
    #[serde(default)]
    nodes: Vec<RawApiNode>,
}

/// In-Game VR Virtual Screen Manager that manifests and organizes displays for all screens
/// across all nodes tied to the authenticated player's account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VrNodeScreenManager {
    pub screens: Vec<VrNodeScreenDisplay>,
    pub layout_mode: VrNodeScreenLayoutMode,
    pub arc_radius_meters: f32,
    pub screen_width_meters: f32,
    pub screen_height_meters: f32,
    pub is_active: bool,
    pub focused_screen_idx: Option<usize>,
}

impl VrNodeScreenManager {
    /// Creates a new VR node screen manager with default arc geometry.
    pub fn new(layout_mode: VrNodeScreenLayoutMode) -> Self {
        Self {
            screens: Vec::new(),
            layout_mode,
            arc_radius_meters: 2.2,
            screen_width_meters: 0.96,
            screen_height_meters: 0.54, // 16:9 aspect ratio
            is_active: false,
            focused_screen_idx: None,
        }
    }

    /// Toggles whether the in-game VR node screen rig is visible.
    pub fn toggle_active(&mut self) -> bool {
        self.is_active = !self.is_active;
        self.is_active
    }

    /// Cycles the spatial layout mode and recomputes quad transforms immediately.
    pub fn cycle_layout(&mut self, head_pos: Vec3, head_forward: Vec3) -> VrNodeScreenLayoutMode {
        self.layout_mode = self.layout_mode.next();
        self.recompute_quads(head_pos, head_forward);
        self.layout_mode
    }

    /// Recomputes 3D quad transforms for all active screens from the player's current head pose,
    /// preserving focus zoom and active WebRTC stream state.
    pub fn recompute_quads(&mut self, head_pos: Vec3, head_forward: Vec3) {
        let count = self.screens.len();
        if count == 0 {
            self.focused_screen_idx = None;
            return;
        }

        let fwd = Vec3::new(head_forward.x, 0.0, head_forward.z).normalize_or_zero();
        let forward = if fwd.length_squared() < 1e-4 { Vec3::Z } else { fwd };
        let right = Vec3::Y.cross(forward).normalize();
        let up = Vec3::Y;

        let cols_per_row = match self.layout_mode {
            VrNodeScreenLayoutMode::WristHudMatrix => 3,
            _ => 4,
        };
        let total_rows = count.div_ceil(cols_per_row);
        let row_center_offset = (total_rows as f32 - 1.0) * 0.5;

        for (i, screen) in self.screens.iter_mut().enumerate() {
            let row = i / cols_per_row;
            let col = i % cols_per_row;
            let remaining = count - row * cols_per_row;
            let row_cols = remaining.min(cols_per_row);

            let is_focused = self.focused_screen_idx == Some(i);
            screen.is_focused = is_focused;
            let focus_scale = if is_focused { 1.22 } else { 1.0 };
            let focus_pull = if is_focused { 0.24 } else { 0.0 };

            let (center, screen_right, w, h) = match self.layout_mode {
                VrNodeScreenLayoutMode::FloatingCockpitArc => {
                    let row_fov = 0.52 * row_cols as f32;
                    let start_angle = -row_fov * 0.5 + (row_fov / (row_cols as f32 * 2.0));
                    let angle_step = row_fov / row_cols as f32;
                    let angle = if row_cols == 1 {
                        0.0
                    } else {
                        start_angle + col as f32 * angle_step
                    };
                    let cos_a = angle.cos();
                    let sin_a = angle.sin();
                    let screen_normal = -(forward * cos_a + right * sin_a).normalize();
                    let row_y = (row_center_offset - row as f32) * (self.screen_height_meters + 0.10) + 0.05;
                    let center = head_pos
                        - screen_normal * (self.arc_radius_meters - focus_pull)
                        + up * row_y;
                    let screen_right = up.cross(-screen_normal).normalize();
                    (
                        center,
                        screen_right,
                        self.screen_width_meters * focus_scale,
                        self.screen_height_meters * focus_scale,
                    )
                }
                VrNodeScreenLayoutMode::WorldAnchoredStation => {
                    let spacing_x = self.screen_width_meters + 0.12;
                    let spacing_y = self.screen_height_meters + 0.10;
                    let start_x = -((row_cols as f32 - 1.0) * 0.5) * spacing_x;
                    let offset_x = start_x + (col as f32 * spacing_x);
                    let row_y = (row_center_offset - row as f32) * spacing_y;
                    let center = head_pos
                        + forward * (self.arc_radius_meters - focus_pull)
                        + right * offset_x
                        + up * row_y;
                    (
                        center,
                        right,
                        self.screen_width_meters * focus_scale,
                        self.screen_height_meters * focus_scale,
                    )
                }
                VrNodeScreenLayoutMode::WristHudMatrix => {
                    let scale = 0.4 * focus_scale;
                    let w = self.screen_width_meters * scale;
                    let h = self.screen_height_meters * scale;
                    let spacing_x = w + 0.05;
                    let spacing_y = h + 0.04;
                    let start_x = -((row_cols as f32 - 1.0) * 0.5) * spacing_x;
                    let offset_x = start_x + (col as f32 * spacing_x);
                    let row_y = (row_center_offset - row as f32) * spacing_y - 0.15;
                    let center = head_pos + forward * (0.65 - focus_pull * 0.35) + right * offset_x + up * row_y;
                    (center, right, w, h)
                }
            };

            screen.quad = DiegeticUiQuad::new(center, screen_right, up, w, h);
        }
    }

    /// Synchronizes the list of account screens and arranges their diegetic 3D quads.
    pub fn sync_account_nodes(
        &mut self,
        nodes: Vec<BoundNodeScreenInfo>,
        head_pos: Vec3,
        head_forward: Vec3,
    ) {
        self.screens = nodes
            .into_iter()
            .map(|info| VrNodeScreenDisplay {
                screen_id: Uuid::new_v4(),
                info,
                quad: DiegeticUiQuad::new(
                    head_pos + Vec3::Z * self.arc_radius_meters,
                    Vec3::X,
                    Vec3::Y,
                    self.screen_width_meters,
                    self.screen_height_meters,
                ),
                is_focused: false,
                cursor_uv: None,
                last_interaction_time_s: 0.0,
            })
            .collect();
        self.focused_screen_idx = None;
        self.recompute_quads(head_pos, head_forward);
    }

    /// Parses the authoritative `GET /api/auth/nodes` (or auth status) JSON payload and flattens
    /// every screen across every bound node into the VR display manager.
    pub fn sync_from_account_nodes_json(
        &mut self,
        json: &str,
        head_pos: Vec3,
        head_forward: Vec3,
    ) -> Result<usize, String> {
        let env: RawAccountNodesEnvelope =
            serde_json::from_str(json).map_err(|e| format!("Invalid account nodes JSON: {e}"))?;

        if env.status.as_deref() == Some("sign_in_required") {
            self.sync_account_nodes(
                vec![BoundNodeScreenInfo {
                    node_id: "auth_required".into(),
                    screen_id: "status".into(),
                    principal_did: String::new(),
                    label: "SIGN IN FOR NODE SCREENS".into(),
                    node_role: "OPEN DASHBOARD OR PAUSE MENU TO SIGN IN".into(),
                    host_endpoint: String::new(),
                    signaling_url: None,
                    is_online: false,
                    cpu_usage_pct: 0.0,
                    ram_usage_pct: 0.0,
                    resolution_px: [1280, 720],
                    active_stream_id: None,
                    ecef_anchor: None,
                    stream_state: VrNodeStreamState::SignInRequired,
                }],
                head_pos,
                head_forward,
            );
            return Ok(self.screens.len());
        }

        let principal = env.principal_did.unwrap_or_default();
        let mut flattened = Vec::new();
        for node in env.nodes {
            let is_online = node.status.eq_ignore_ascii_case("ONLINE");
            let sig_url = node.stream_signaling_url.clone();
            if node.screens.is_empty() {
                let state = if !is_online {
                    VrNodeStreamState::Offline
                } else if sig_url.is_some() {
                    VrNodeStreamState::Connecting
                } else {
                    VrNodeStreamState::StreamUnavailable
                };
                flattened.push(BoundNodeScreenInfo {
                    node_id: node.node_id,
                    screen_id: "display-0".into(),
                    principal_did: principal.clone(),
                    label: node.label,
                    node_role: node.role,
                    host_endpoint: String::new(),
                    signaling_url: sig_url,
                    is_online,
                    cpu_usage_pct: node.cpu_usage_pct,
                    ram_usage_pct: node.ram_usage_pct,
                    resolution_px: [1920, 1080],
                    active_stream_id: None,
                    ecef_anchor: node.ecef_anchor,
                    stream_state: state,
                });
            } else {
                for scr in node.screens {
                    let state = if !is_online {
                        VrNodeStreamState::Offline
                    } else if scr.stream_available && sig_url.is_some() {
                        VrNodeStreamState::Connecting
                    } else {
                        VrNodeStreamState::StreamUnavailable
                    };
                    let display_label = if scr.display_label.trim().is_empty() {
                        format!("{} · {}", node.label, scr.screen_id)
                    } else {
                        format!("{} · {}", node.label, scr.display_label)
                    };
                    flattened.push(BoundNodeScreenInfo {
                        node_id: node.node_id.clone(),
                        screen_id: scr.screen_id,
                        principal_did: principal.clone(),
                        label: display_label,
                        node_role: node.role.clone(),
                        host_endpoint: String::new(),
                        signaling_url: sig_url.clone(),
                        is_online,
                        cpu_usage_pct: node.cpu_usage_pct,
                        ram_usage_pct: node.ram_usage_pct,
                        resolution_px: [scr.width_px, scr.height_px],
                        active_stream_id: None,
                        ecef_anchor: node.ecef_anchor,
                        stream_state: state,
                    });
                }
            }
        }

        if flattened.is_empty() {
            flattened.push(BoundNodeScreenInfo {
                node_id: "no_nodes_bound".into(),
                screen_id: "status".into(),
                principal_did: principal,
                label: "NO NODES BOUND TO ACCOUNT".into(),
                node_role: "REGISTER A HOME NODE VIA /API/AUTH/NODES".into(),
                host_endpoint: String::new(),
                signaling_url: None,
                is_online: false,
                cpu_usage_pct: 0.0,
                ram_usage_pct: 0.0,
                resolution_px: [1280, 720],
                active_stream_id: None,
                ecef_anchor: None,
                stream_state: VrNodeStreamState::NoNodesBound,
            });
        }

        self.sync_account_nodes(flattened, head_pos, head_forward);
        Ok(self.screens.len())
    }

    /// Updates a specific bound screen's WebRTC stream state and session ticket ID.
    pub fn update_screen_stream_state(
        &mut self,
        node_id: &str,
        screen_id: &str,
        state: VrNodeStreamState,
        session_id: Option<String>,
    ) -> bool {
        if let Some(screen) = self
            .screens
            .iter_mut()
            .find(|s| s.info.node_id == node_id && s.info.screen_id == screen_id)
        {
            screen.info.stream_state = state;
            screen.info.active_stream_id = session_id;
            true
        } else {
            false
        }
    }

    /// Performs a raycast against all visible VR node screens using the VR pointer ray.
    /// Updates hovering cursor UV and focus state.
    pub fn interact_ray(
        &mut self,
        ray_origin: Vec3,
        ray_dir: Vec3,
        trigger_clicked: bool,
        current_time_s: f64,
    ) -> Option<(usize, glam::Vec2, f32)> {
        if !self.is_active {
            return None;
        }

        let mut closest_hit: Option<(usize, glam::Vec2, f32)> = None;

        for (idx, screen) in self.screens.iter().enumerate() {
            if let Some((uv, dist)) = screen.quad.intersect_ray(ray_origin, ray_dir) {
                if closest_hit.is_none() || dist < closest_hit.unwrap().2 {
                    closest_hit = Some((idx, uv, dist));
                }
            }
        }

        for (idx, screen) in self.screens.iter_mut().enumerate() {
            if let Some((hit_idx, uv, _)) = closest_hit {
                if idx == hit_idx {
                    screen.cursor_uv = Some(uv);
                    if trigger_clicked {
                        screen.is_focused = true;
                        screen.last_interaction_time_s = current_time_s;
                    }
                } else if trigger_clicked {
                    screen.is_focused = false;
                }
            } else {
                screen.cursor_uv = None;
            }
        }

        if let Some((hit_idx, _, _)) = closest_hit {
            if trigger_clicked {
                self.focused_screen_idx = Some(hit_idx);
            }
        }

        closest_hit
    }

    /// Raycasts against visible node screens and returns a serializable `VrScreenInputEvent`
    /// ready to dispatch over the active WebRTC pointer DataChannel.
    pub fn interact_ray_event(
        &mut self,
        ray_origin: Vec3,
        ray_dir: Vec3,
        trigger_clicked: bool,
        current_time_s: f64,
    ) -> Option<(usize, VrScreenInputEvent, f32)> {
        let (idx, uv, dist) = self.interact_ray(ray_origin, ray_dir, trigger_clicked, current_time_s)?;
        let screen = &self.screens[idx];
        let event = VrScreenInputEvent {
            node_id: screen.info.node_id.clone(),
            screen_id: screen.info.screen_id.clone(),
            session_id: screen.info.active_stream_id.clone(),
            uv: [uv.x, uv.y],
            pressed: trigger_clicked,
            timestamp_s: current_time_s,
        };
        Some((idx, event, dist))
    }
}

/// Pure-Rust zero-dependency RGBA8 bitmap rasterizer for VR node screen fallback/telemetry panels.
pub struct VrNodeScreenRasterizer;

impl VrNodeScreenRasterizer {
    pub const WIDTH: usize = 128;
    pub const HEIGHT: usize = 72;

    fn glyph_5x7(ch: char) -> [u8; 7] {
        match ch.to_ascii_uppercase() {
            'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
            'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
            'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
            'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
            'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
            'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
            'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
            'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
            'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
            'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
            'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
            'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
            'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
            'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
            'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
            'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
            'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
            'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
            'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
            'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
            'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
            'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
            'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
            'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
            'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
            'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
            '0' => [0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110],
            '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
            '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
            '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
            '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
            '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
            '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
            '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
            '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
            '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
            ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
            '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
            '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
            '_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
            '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
            '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
            '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
            '·' | '|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
            _ => [0; 7],
        }
    }

    fn set_px(out: &mut [u8], x: usize, y: usize, rgba: [u8; 4]) {
        if x < Self::WIDTH && y < Self::HEIGHT {
            let idx = (y * Self::WIDTH + x) * 4;
            if idx + 3 < out.len() {
                out[idx] = rgba[0];
                out[idx + 1] = rgba[1];
                out[idx + 2] = rgba[2];
                out[idx + 3] = rgba[3];
            }
        }
    }

    fn fill_rect(out: &mut [u8], x0: usize, y0: usize, w: usize, h: usize, rgba: [u8; 4]) {
        for y in y0..y0.saturating_add(h).min(Self::HEIGHT) {
            for x in x0..x0.saturating_add(w).min(Self::WIDTH) {
                Self::set_px(out, x, y, rgba);
            }
        }
    }

    fn draw_text(out: &mut [u8], mut x0: usize, y0: usize, text: &str, rgba: [u8; 4]) {
        for ch in text.chars() {
            if x0 + 5 > Self::WIDTH {
                break;
            }
            let rows = Self::glyph_5x7(ch);
            for (ry, bits) in rows.iter().enumerate() {
                for rx in 0..5 {
                    if (bits >> (4 - rx)) & 1 == 1 {
                        Self::set_px(out, x0 + rx, y0 + ry, rgba);
                    }
                }
            }
            x0 += 6;
        }
    }

    /// Renders a `128x72` RGBA8 cyber-HUD telemetry/status frame for a bound node screen.
    pub fn render_rgba8(display: &VrNodeScreenDisplay, now_s: f32, out: &mut [u8]) {
        let required = Self::WIDTH * Self::HEIGHT * 4;
        if out.len() < required {
            return;
        }
        Self::fill_rect(out, 0, 0, Self::WIDTH, Self::HEIGHT, [6, 13, 23, 255]);

        // Subtle telemetry grid
        for gx in (0..Self::WIDTH).step_by(16) {
            Self::fill_rect(out, gx, 12, 1, Self::HEIGHT - 12, [12, 30, 48, 255]);
        }
        for gy in (12..Self::HEIGHT).step_by(12) {
            Self::fill_rect(out, 0, gy, Self::WIDTH, 1, [12, 30, 48, 255]);
        }

        // Top header bar
        let header_bg = if display.is_focused {
            [0, 224, 240, 255]
        } else {
            [16, 42, 69, 255]
        };
        let header_fg = if display.is_focused {
            [3, 13, 26, 255]
        } else {
            [108, 233, 255, 255]
        };
        Self::fill_rect(out, 0, 0, Self::WIDTH, 11, header_bg);
        Self::draw_text(out, 3, 2, &display.info.label, header_fg);

        // Status badge
        let status_col = match display.info.stream_state {
            VrNodeStreamState::LiveWebRtc => [0, 255, 157, 255],
            VrNodeStreamState::Connecting => [56, 189, 248, 255],
            VrNodeStreamState::SignInRequired | VrNodeStreamState::NoNodesBound => [250, 204, 21, 255],
            VrNodeStreamState::StreamUnavailable => [255, 174, 0, 255],
            VrNodeStreamState::Offline => [244, 63, 94, 255],
        };
        Self::draw_text(out, 4, 15, display.info.stream_state.badge_text(), status_col);
        Self::draw_text(out, 4, 25, &display.info.screen_id, [196, 224, 242, 255]);

        let res_str = format!("{}X{}", display.info.resolution_px[0], display.info.resolution_px[1]);
        Self::draw_text(out, 72, 25, &res_str, [139, 164, 190, 255]);

        if display.info.is_online {
            // CPU gauge
            Self::draw_text(out, 4, 37, "CPU", [139, 164, 190, 255]);
            Self::fill_rect(out, 26, 38, 72, 5, [16, 34, 53, 255]);
            let cpu_w = ((display.info.cpu_usage_pct.clamp(0.0, 100.0) / 100.0) * 72.0) as usize;
            let cpu_col = if display.info.cpu_usage_pct > 75.0 {
                [255, 183, 3, 255]
            } else {
                [0, 242, 254, 255]
            };
            Self::fill_rect(out, 26, 38, cpu_w, 5, cpu_col);
            let cpu_txt = format!("{}%", display.info.cpu_usage_pct.round() as u32);
            Self::draw_text(out, 101, 37, &cpu_txt, [230, 248, 255, 255]);

            // RAM gauge
            Self::draw_text(out, 4, 47, "RAM", [139, 164, 190, 255]);
            Self::fill_rect(out, 26, 48, 72, 5, [16, 34, 53, 255]);
            let ram_w = ((display.info.ram_usage_pct.clamp(0.0, 100.0) / 100.0) * 72.0) as usize;
            Self::fill_rect(out, 26, 48, ram_w, 5, [56, 189, 248, 255]);
            let ram_txt = format!("{}%", display.info.ram_usage_pct.round() as u32);
            Self::draw_text(out, 101, 47, &ram_txt, [230, 248, 255, 255]);
        } else {
            Self::draw_text(out, 4, 41, &display.info.node_role, [186, 206, 224, 255]);
        }

        // Bottom heartbeat bar
        Self::fill_rect(out, 3, 59, Self::WIDTH - 6, 9, [10, 25, 47, 255]);
        let pulse = if ((now_s * 2.0) as u32).is_multiple_of(2) {
            "N:TOGGLE SHFT-N:LAYOUT"
        } else {
            "TRIGGER:FOCUS NODE SCR"
        };
        Self::draw_text(out, 5, 60, pulse, [0, 255, 157, 255]);

        // Outer neon bezel border
        let border = if display.is_focused {
            [0, 255, 157, 255]
        } else {
            [38, 115, 134, 255]
        };
        Self::fill_rect(out, 0, 0, Self::WIDTH, 1, border);
        Self::fill_rect(out, 0, Self::HEIGHT - 1, Self::WIDTH, 1, border);
        Self::fill_rect(out, 0, 0, 1, Self::HEIGHT, border);
        Self::fill_rect(out, Self::WIDTH - 1, 0, 1, Self::HEIGHT, border);

        // VR pointer hover crosshair
        if let Some(uv) = display.cursor_uv {
            let cx = ((uv.x.clamp(0.0, 0.999)) * (Self::WIDTH as f32)) as usize;
            let cy = ((uv.y.clamp(0.0, 0.999)) * (Self::HEIGHT as f32)) as usize;
            let x0 = cx.saturating_sub(2);
            let y0 = cy.saturating_sub(2);
            Self::fill_rect(out, x0, cy, 5, 1, [255, 255, 0, 255]);
            Self::fill_rect(out, cx, y0, 1, 5, [255, 255, 0, 255]);
            Self::set_px(out, cx, cy, [255, 64, 64, 255]);
        }
    }
}

/// Controller or hand-tracking pointer state in 6DOF world space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct XrSpatialPointer {
    pub hand: XrHandSide,
    pub ray_origin_ws: Vec3,
    pub ray_direction_ws: Vec3,
    pub trigger_pressed: bool,
    pub grip_pressed: bool,
    pub active_target: Option<SpatialTargetPacket>,
}

impl XrSpatialPointer {
    pub fn new(hand: XrHandSide) -> Self {
        Self {
            hand,
            ray_origin_ws: Vec3::ZERO,
            ray_direction_ws: Vec3::Z,
            trigger_pressed: false,
            grip_pressed: false,
            active_target: None,
        }
    }

    /// Updates the 6DOF pointer position and direction from OpenXR / WebXR input sources.
    pub fn update_pose(&mut self, origin: Vec3, direction: Vec3, trigger: bool, grip: bool) {
        self.ray_origin_ws = origin;
        self.ray_direction_ws = direction.normalize_or_zero();
        self.trigger_pressed = trigger;
        self.grip_pressed = grip;
    }

    /// Performs a raycast against the active Lemuria ECS world (3D splats, totems, and crafts).
    pub fn cast_ray(&mut self, world: &LemuriaEcsWorld, max_distance: f32) -> Option<SpatialTargetPacket> {
        let hit = SplatConvexHullCollider::raycast_shelf_products(
            world,
            self.ray_origin_ws,
            self.ray_direction_ws,
            max_distance,
        )?;

        let is_totem = world.splat_products.iter()
            .find(|p| p.entity_id == hit.entity_id)
            .map(|p| p.is_service_totem)
            .unwrap_or(false);

        let packet = SpatialTargetPacket {
            target_id: hit.entity_id,
            target_label: hit.sku_id,
            hit_position_ws: hit.hit_point_world.to_array(),
            hit_normal_ws: hit.hit_normal_world.to_array(),
            distance_meters: hit.distance,
            is_service_totem: is_totem,
            geodetic_coords: None,
            user_action_intent: if self.trigger_pressed { "select_and_modify".to_string() } else { "hover_inspect".to_string() },
        };

        self.active_target = Some(packet.clone());
        Some(packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SplatShelfProduct;
    use glam::Quat;

    #[test]
    fn test_xr_spatial_pointer_raycast() {
        let mut world = LemuriaEcsWorld::new();
        let target_id = Uuid::new_v4();

        world.spawn_shelf_splat_product(SplatShelfProduct {
            entity_id: target_id,
            sku_id: "craft_nautilus_dart_v1".to_string(),
            splat_asset_uri: "gyre://assets/splats/nautilus_dart.splat".to_string(),
            convex_hull_half_extents: Vec3::new(1.5, 0.8, 4.0),
            position: Vec3::new(0.0, 1.2, 5.0),
            rotation: Quat::IDENTITY,
            is_service_totem: true,
        });

        let mut pointer = XrSpatialPointer::new(XrHandSide::Right);
        pointer.update_pose(Vec3::new(0.0, 1.2, 0.0), Vec3::Z, true, false);

        let hit = pointer.cast_ray(&world, 10.0);
        assert!(hit.is_some(), "Pointer raycast must hit target craft");
        let target = hit.unwrap();
        assert_eq!(target.target_id, target_id);
        assert_eq!(target.target_label, "craft_nautilus_dart_v1");
        assert_eq!(target.user_action_intent, "select_and_modify");
    }

    #[test]
    fn test_diegetic_ui_quad_ray_intersection() {
        let quad = DiegeticUiQuad::new(
            Vec3::new(0.0, 1.5, 3.0),
            Vec3::X,
            Vec3::Y,
            2.0,
            1.0,
        );

        let ray_origin = Vec3::new(0.0, 1.5, 0.0);
        let ray_dir = Vec3::Z;

        let hit = quad.intersect_ray(ray_origin, ray_dir);
        assert!(hit.is_some());
        let (uv, dist) = hit.unwrap();
        assert!((uv.x - 0.5).abs() < 1e-4);
        assert!((uv.y - 0.5).abs() < 1e-4);
        assert!((dist - 3.0).abs() < 1e-4);
    }

    #[test]
    fn test_vr_node_screen_manager_arc_and_ray_picking() {
        let mut manager = VrNodeScreenManager::new(VrNodeScreenLayoutMode::FloatingCockpitArc);
        assert!(!manager.is_active);
        assert!(manager.toggle_active());

        let test_nodes = vec![
            BoundNodeScreenInfo {
                node_id: "seed_pi_58".to_string(),
                screen_id: "HDMI-0".to_string(),
                principal_did: "did:atlantis:alice".to_string(),
                label: "Seed Pi (Triton Station)".to_string(),
                node_role: "Consensus Leader".to_string(),
                host_endpoint: String::new(),
                signaling_url: Some("wss://stream.example/rtc".to_string()),
                is_online: true,
                cpu_usage_pct: 14.5,
                ram_usage_pct: 38.2,
                resolution_px: [1920, 1080],
                active_stream_id: Some("stream_triton_01".to_string()),
                ecef_anchor: Some([-499_844.0, -5_519_000.0, 3_133_000.0]),
                stream_state: VrNodeStreamState::LiveWebRtc,
            },
            BoundNodeScreenInfo {
                node_id: "screen_pi_60".to_string(),
                screen_id: "HDMI-0".to_string(),
                principal_did: "did:atlantis:alice".to_string(),
                label: "Screen Pi (Sebastian Station)".to_string(),
                node_role: "Display & Siren DSP".to_string(),
                host_endpoint: String::new(),
                signaling_url: Some("wss://stream.example/rtc".to_string()),
                is_online: true,
                cpu_usage_pct: 22.0,
                ram_usage_pct: 45.0,
                resolution_px: [1920, 1080],
                active_stream_id: Some("stream_sebastian_01".to_string()),
                ecef_anchor: None,
                stream_state: VrNodeStreamState::LiveWebRtc,
            },
            BoundNodeScreenInfo {
                node_id: "host_ursula_237".to_string(),
                screen_id: "DP-1".to_string(),
                principal_did: "did:atlantis:alice".to_string(),
                label: "Workstation Host (Ursula AI Gateway)".to_string(),
                node_role: "AI Gateway".to_string(),
                host_endpoint: String::new(),
                signaling_url: Some("wss://stream.example/rtc".to_string()),
                is_online: true,
                cpu_usage_pct: 35.1,
                ram_usage_pct: 61.8,
                resolution_px: [2560, 1440],
                active_stream_id: Some("stream_ursula_01".to_string()),
                ecef_anchor: None,
                stream_state: VrNodeStreamState::LiveWebRtc,
            },
        ];

        let head_pos = Vec3::new(0.0, 1.7, 0.0);
        let head_forward = Vec3::Z;

        manager.sync_account_nodes(test_nodes, head_pos, head_forward);
        assert_eq!(manager.screens.len(), 3);

        let center_screen = &manager.screens[1];
        let ray_dir_center = (center_screen.quad.origin - head_pos).normalize();
        let hit = manager.interact_ray(head_pos, ray_dir_center, true, 100.5);

        assert!(hit.is_some());
        let (screen_idx, uv, dist) = hit.unwrap();
        assert_eq!(screen_idx, 1);
        assert!((dist - manager.arc_radius_meters).abs() < 0.1);
        assert!((uv.x - 0.5).abs() < 0.05);
        assert!((uv.y - 0.5).abs() < 0.05);

        assert_eq!(manager.focused_screen_idx, Some(1));
        assert!(manager.screens[1].is_focused);
        assert!(!manager.screens[0].is_focused);
        assert_eq!(manager.screens[1].last_interaction_time_s, 100.5);
    }

    #[test]
    fn test_multi_node_json_sync_rows_focus_and_rgba_rasterizer() {
        let mut manager = VrNodeScreenManager::new(VrNodeScreenLayoutMode::FloatingCockpitArc);
        let head_pos = Vec3::new(0.0, 1.7, 0.0);
        let head_forward = Vec3::Z;

        let sign_in_count = manager
            .sync_from_account_nodes_json(r#"{"status":"sign_in_required"}"#, head_pos, head_forward)
            .unwrap();
        assert_eq!(sign_in_count, 1);
        assert_eq!(manager.screens[0].info.stream_state, VrNodeStreamState::SignInRequired);

        let empty_count = manager
            .sync_from_account_nodes_json(
                r#"{"principal_did":"did:atlantis:alice","nodes":[]}"#,
                head_pos,
                head_forward,
            )
            .unwrap();
        assert_eq!(empty_count, 1);
        assert_eq!(manager.screens[0].info.stream_state, VrNodeStreamState::NoNodesBound);

        let multi_json = r#"{
            "principal_did": "did:atlantis:alice",
            "nodes": [
                {
                    "node_id": "workstation_main",
                    "label": "Workstation",
                    "role": "Primary",
                    "status": "ONLINE",
                    "cpu_usage_pct": 42.0,
                    "ram_usage_pct": 64.0,
                    "stream_signaling_url": "wss://stream.example/rtc",
                    "ecef_anchor": [-499844.0, -5519000.0, 3133000.0],
                    "screens": [
                        {"screen_id": "DP-1", "display_label": "Left", "width_px": 2560, "height_px": 1440, "stream_available": true},
                        {"screen_id": "DP-2", "display_label": "Center", "width_px": 2560, "height_px": 1440, "stream_available": true},
                        {"screen_id": "HDMI-1", "display_label": "Right", "width_px": 1920, "height_px": 1080, "stream_available": true}
                    ]
                },
                {
                    "node_id": "seed_pi_58",
                    "label": "Seed Pi",
                    "role": "Consensus",
                    "status": "ONLINE",
                    "cpu_usage_pct": 12.0,
                    "ram_usage_pct": 30.0,
                    "stream_signaling_url": null,
                    "screens": [
                        {"screen_id": "HDMI-0", "display_label": "Console", "width_px": 1920, "height_px": 1080, "stream_available": false},
                        {"screen_id": "DSI-1", "display_label": "Mini", "width_px": 800, "height_px": 480, "stream_available": false},
                        {"screen_id": "VNC-0", "display_label": "Headless", "width_px": 1280, "height_px": 720, "stream_available": false}
                    ]
                }
            ]
        }"#;

        let count = manager
            .sync_from_account_nodes_json(multi_json, head_pos, head_forward)
            .unwrap();
        assert_eq!(count, 6);
        assert_eq!(manager.screens[0].info.node_id, "workstation_main");
        assert_eq!(manager.screens[0].info.screen_id, "DP-1");
        assert_eq!(manager.screens[0].info.stream_state, VrNodeStreamState::Connecting);
        assert_eq!(manager.screens[0].info.ecef_anchor, Some([-499844.0, -5519000.0, 3133000.0]));
        assert_eq!(manager.screens[3].info.stream_state, VrNodeStreamState::StreamUnavailable);

        // Two rows should have distinct Y coordinates
        assert!(manager.screens[0].quad.origin.y > manager.screens[4].quad.origin.y);

        assert!(manager.toggle_active());
        assert!(manager.update_screen_stream_state(
            "workstation_main",
            "DP-1",
            VrNodeStreamState::LiveWebRtc,
            Some("sess-123".into()),
        ));

        let hit_dir = (manager.screens[0].quad.origin - head_pos).normalize();
        let (_idx, ev, _dist) = manager.interact_ray_event(head_pos, hit_dir, true, 12.5).unwrap();
        assert_eq!(ev.node_id, "workstation_main");
        assert_eq!(ev.screen_id, "DP-1");
        assert_eq!(ev.session_id.as_deref(), Some("sess-123"));
        assert!(ev.pressed);

        // Recomputing quads keeps focus and zooms screen 0 closer
        let before_dist = (manager.screens[0].quad.origin - head_pos).length();
        manager.recompute_quads(head_pos, head_forward);
        let after_dist = (manager.screens[0].quad.origin - head_pos).length();
        assert!(after_dist < before_dist);
        assert!((manager.screens[0].quad.width_meters - manager.screen_width_meters * 1.22).abs() < 1e-4);

        assert_eq!(
            manager.cycle_layout(head_pos, head_forward),
            VrNodeScreenLayoutMode::WorldAnchoredStation
        );

        let mut rgba = vec![0u8; VrNodeScreenRasterizer::WIDTH * VrNodeScreenRasterizer::HEIGHT * 4];
        VrNodeScreenRasterizer::render_rgba8(&manager.screens[0], 1.0, &mut rgba);
        // Header + cursor crosshair must produce visible bright pixels
        assert!(rgba.chunks_exact(4).any(|px| px[0] > 200 && px[1] > 200));
    }
}
