//! Flying Atlantis Dart flight dynamics, geodesic circumnavigation, and bubble-canopy 3D cockpit.
//!
//! 100% pure-Rust (`wasm32-unknown-unknown` clean) replacement for the legacy inline JS
//! Dart simulation and cockpit geometry generator.

use serde::{Deserialize, Serialize};

pub const DART_EARTH_RADIUS_M: f64 = 6_371_008.8;
pub const ATLANTIS_FLIGHT_CEILING_M: f64 = 100_000.0;
pub const DART_EYE_LOCAL: [f32; 3] = [0.0, 1.35, -1.55];
pub const DART_MODEL_SCALE: f64 = 0.8;

const FINDING_STANDOFF_M: f64 = 25.0;

/// A saved finding guides the Dart horizontally. Its logged altitude or depth is
/// descriptive and never overrides the flight ceiling or landing clearance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "DartFindingCoordinate")]
pub struct DartFinding {
    latitude: f64,
    longitude: f64,
}

#[derive(Deserialize)]
struct DartFindingCoordinate {
    latitude: f64,
    longitude: f64,
}

impl TryFrom<DartFindingCoordinate> for DartFinding {
    type Error = &'static str;

    fn try_from(coordinate: DartFindingCoordinate) -> Result<Self, Self::Error> {
        Self::new(coordinate.latitude, coordinate.longitude).ok_or("invalid finding coordinates")
    }
}

impl DartFinding {
    pub fn new(latitude: f64, longitude: f64) -> Option<Self> {
        ((-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude))
            .then_some(Self { latitude, longitude })
    }

    /// Unit ellipsoid normal in globe axes, used for the existing spherical
    /// great-circle flight approximation.
    pub fn normal(self) -> [f64; 3] {
        let (sin_lat, cos_lat) = self.latitude.to_radians().sin_cos();
        let (sin_lon, cos_lon) = self.longitude.to_radians().sin_cos();
        [cos_lat * cos_lon, sin_lat, -cos_lat * sin_lon]
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct DartInput {
    pub lift: f64,
    pub turn: f64,
    pub throttle: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DartGlobalNav {
    pub normal: [f64; 3],
    pub forward: [f64; 3],
    pub speed: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CockpitPose {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AtlantisDartState {
    pub x: f64,
    pub z: f64,
    pub altitude: f64,
    pub vx: f64,
    pub vz: f64,
    pub vy: f64,
    pub heading: f64,
    pub home_normal: Option<[f64; 3]>,
    pub global: Option<DartGlobalNav>,
    pub distance_flown: f64,
    pub returning: bool,
    #[serde(default)]
    pub return_finding: Option<DartFinding>,
    pub reached_space: bool,
    pub terrain_limited: bool,
    pub crossing_terrain_edge: bool,
    pub landing_blocked: bool,
    #[serde(default = "default_true")]
    pub grounded: bool,
    #[serde(default)]
    pub agl: f64,
    pub cockpit_view: bool,
    pub cockpit_pitch: f64,
    pub cockpit_roll: f64,
    pub cockpit_look_yaw: f64,
    pub cockpit_look_pitch: f64,
    pub cockpit_up: [f64; 3],
}

fn default_true() -> bool {
    true
}

impl AtlantisDartState {
    pub fn boarded_at(heading: f64, home_normal: Option<[f64; 3]>) -> Self {
        Self {
            x: 0.0,
            z: 0.0,
            altitude: 0.0,
            vx: 0.0,
            vz: 0.0,
            vy: 0.0,
            heading,
            home_normal,
            global: None,
            distance_flown: 0.0,
            returning: false,
            return_finding: None,
            reached_space: false,
            terrain_limited: false,
            crossing_terrain_edge: false,
            landing_blocked: false,
            grounded: true,
            agl: 0.0,
            cockpit_view: false,
            cockpit_pitch: 0.0,
            cockpit_roll: 0.0,
            cockpit_look_yaw: 0.0,
            cockpit_look_pitch: 0.0,
            cockpit_up: [0.0, 1.0, 0.0],
        }
    }

    pub fn horizontal_speed(&self) -> f64 {
        if let Some(ref g) = self.global {
            g.speed.abs()
        } else {
            self.vx.hypot(self.vz)
        }
    }

    pub fn toggle_cockpit_view(&mut self) -> bool {
        self.cockpit_view = !self.cockpit_view;
        self.cockpit_look_yaw = 0.0;
        self.cockpit_look_pitch = 0.0;
        self.cockpit_up = [0.0, 1.0, 0.0];
        self.cockpit_view
    }

    pub fn apply_freelook_drag(&mut self, dx: f64, dy: f64, invert: bool) {
        let dir = if invert { -1.0 } else { 1.0 };
        self.cockpit_look_yaw =
            (self.cockpit_look_yaw - dx * 0.005 * dir).clamp(-1.15, 1.15);
        self.cockpit_look_pitch =
            (self.cockpit_look_pitch - dy * 0.004 * dir).clamp(-0.55, 0.65);
    }

    /// Keeps the current flight state and return-assist toggle intact.
    pub fn select_return_finding(&mut self, finding: Option<DartFinding>) {
        self.return_finding = finding;
    }
}

#[inline]
fn dart_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn dart_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn dart_len(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

#[inline]
fn dart_unit(v: [f64; 3]) -> [f64; 3] {
    let l = dart_len(v).max(1e-12);
    [v[0] / l, v[1] / l, v[2] / l]
}

#[inline]
fn dart_combine(a: [f64; 3], as_: f64, b: [f64; 3], bs: f64) -> [f64; 3] {
    [
        a[0] * as_ + b[0] * bs,
        a[1] * as_ + b[1] * bs,
        a[2] * as_ + b[2] * bs,
    ]
}

fn dart_basis(normal: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let east = if normal[0].hypot(normal[2]) > 1e-10 {
        dart_unit([normal[2], 0.0, -normal[0]])
    } else {
        [0.0, 0.0, -1.0]
    };
    (east, dart_cross(normal, east))
}

fn dart_forward(normal: [f64; 3], heading: f64) -> [f64; 3] {
    let (east, north) = dart_basis(normal);
    dart_combine(east, heading.sin(), north, heading.cos())
}

fn dart_heading(normal: [f64; 3], forward: [f64; 3]) -> f64 {
    let (east, north) = dart_basis(normal);
    dart_dot(forward, east).atan2(dart_dot(forward, north))
}

pub fn dart_surface_distance(from: [f64; 3], to: [f64; 3]) -> f64 {
    let cross_len = dart_len(dart_cross(from, to));
    DART_EARTH_RADIUS_M * cross_len.atan2(dart_dot(from, to))
}

fn dart_advance(normal: [f64; 3], forward: [f64; 3], arc: f64) -> ([f64; 3], [f64; 3]) {
    let c = arc.cos();
    let s = arc.sin();
    (
        dart_unit(dart_combine(normal, c, forward, s)),
        dart_unit(dart_combine(forward, c, normal, -s)),
    )
}

fn step_dart_altitude(ship: &mut AtlantisDartState, lift: f64, manual_lift: f64, dt: f64, descent_floor: f64, can_land: bool) {
    let vertical_speed = (6.0 + ship.altitude.max(0.0) * 0.55).min(18_000.0);
    ship.vy += (lift * vertical_speed - ship.vy) * (1.0 - (-dt * 5.0).exp());
    let next_altitude = ship.altitude + ship.vy * dt;
    ship.landing_blocked = (!ship.returning || ship.return_finding.is_some())
        && manual_lift < 0.0 && !can_land && next_altitude <= descent_floor;
    if ship.vy < 0.0 && next_altitude <= descent_floor {
        ship.altitude = descent_floor;
        ship.vy = 0.0;
    } else {
        ship.altitude = ATLANTIS_FLIGHT_CEILING_M.min(next_altitude);
        if (ship.altitude - ATLANTIS_FLIGHT_CEILING_M).abs() <= f64::EPSILON {
            ship.vy = 0.0;
            ship.reached_space = true;
        }
    }
}

fn enter_dart_global_flight(ship: &mut AtlantisDartState) {
    let Some(home) = ship.home_normal else { return };
    let distance = ship.x.hypot(ship.z);
    let course = dart_forward(home, ship.x.atan2(-ship.z));
    let (normal, _) = dart_advance(home, course, distance / DART_EARTH_RADIUS_M);
    ship.global = Some(DartGlobalNav {
        normal,
        forward: dart_forward(normal, ship.heading),
        speed: ship.vx * ship.heading.sin() - ship.vz * ship.heading.cos(),
    });
}

fn step_dart_global_flight(ship: &mut AtlantisDartState, input: DartInput, dt: f64) {
    let (Some(home), Some(mut nav)) = (ship.home_normal, ship.global.clone()) else {
        return;
    };
    let finding = ship.return_finding;
    let target = finding.map(DartFinding::normal).unwrap_or(home);
    let distance = dart_surface_distance(nav.normal, target);
    let standoff = if finding.is_some() { FINDING_STANDOFF_M } else { 500.0 };
    let response = 1.0 - (-dt * 5.0).exp();
    let cruise = 12.0 + (ship.altitude * 0.12).min(3_500.0);
    let mut lift = input.lift;
    let mut desired_speed = input.throttle * cruise;
    if ship.returning {
        let tangent = dart_combine(target, 1.0, nav.normal, -dart_dot(target, nav.normal));
        if dart_len(tangent) > 1e-10 {
            nav.forward = dart_unit(tangent);
        }
        desired_speed = ((distance - standoff).max(0.0) * 1.8).min(cruise);
        if finding.is_none() {
            lift = if ship.altitude < (distance * 0.45).min(30_000.0) { 1.0 } else { 0.0 };
        }
    } else if input.turn != 0.0 {
        let angle = input.turn * 1.35 * dt;
        nav.forward = dart_unit(dart_combine(
            nav.forward,
            angle.cos(),
            dart_cross(nav.forward, nav.normal),
            angle.sin(),
        ));
    }
    nav.speed += (desired_speed - nav.speed) * response;
    let mut travel = nav.speed * dt;
    if ship.returning {
        let cap = (distance - standoff).max(0.0) * (1.0 + ship.altitude / DART_EARTH_RADIUS_M);
        travel = travel.min(cap).max(0.0);
    }
    let arc = travel / (DART_EARTH_RADIUS_M + ship.altitude);
    let (next_n, next_f) = dart_advance(nav.normal, nav.forward, arc);
    nav.normal = next_n;
    nav.forward = next_f;
    ship.distance_flown += travel.abs();
    ship.heading = dart_heading(nav.normal, nav.forward);
    ship.crossing_terrain_edge = false;
    ship.terrain_limited = false;
    ship.grounded = false;
    ship.agl = ship.altitude;
    step_dart_altitude(ship, lift, input.lift, dt, 120.0, false);

    let remaining = dart_surface_distance(nav.normal, home);
    if remaining <= 510.0 {
        let bearing = dart_heading(home, nav.normal);
        ship.x = bearing.sin() * remaining;
        ship.z = -bearing.cos() * remaining;
        ship.vx = ship.heading.sin() * nav.speed;
        ship.vz = -ship.heading.cos() * nav.speed;
        ship.global = None;
    } else {
        ship.global = Some(nav);
    }
}

fn finding_local_offset(ship: &AtlantisDartState) -> Option<[f64; 2]> {
    let home = ship.home_normal?;
    let target = ship.return_finding?.normal();
    let distance = dart_surface_distance(home, target);
    let tangent = dart_combine(target, 1.0, home, -dart_dot(home, target));
    // At the antipode, retain the current course until globe guidance has a
    // unique shortest route. Close to home the tiny distance is harmless.
    let bearing = if dart_len(tangent) > 1e-10 {
        dart_heading(home, tangent)
    } else {
        ship.heading
    };
    Some([bearing.sin() * distance - ship.x, -bearing.cos() * distance - ship.z])
}

/// Advances Atlantis Dart kinematics by `dt` seconds with terrain clearance and globe handoff.
pub fn step_atlantis_dart(
    ship: &mut AtlantisDartState,
    input: DartInput,
    dt: f64,
    terrain_clearance: impl Fn(f64, f64) -> f64,
) {
    if ship.global.is_some() {
        step_dart_global_flight(ship, input, dt);
        return;
    }
    let distance = ship.x.hypot(ship.z);
    let local_range = 620.0;
    let regional_altitude = 120.0;
    let horizontal_speed = 12.0 + (ship.altitude * 0.12).min(3_500.0);
    let response = 1.0 - (-dt * 5.0).exp();
    let max_turn = 1.35 * dt;
    let finding_offset = finding_local_offset(ship);
    let [target_x, target_z] = finding_offset.unwrap_or([-ship.x, -ship.z]);
    let target_distance = target_x.hypot(target_z);
    let standoff = if finding_offset.is_some() { FINDING_STANDOFF_M } else { 1.2 };
    let returning_to_pad = ship.returning && finding_offset.is_none();
    let current_surface_alt = if distance <= 1.2 { 0.0 } else { terrain_clearance(ship.x, ship.z) - 4.0 };
    let is_grounded = ship.grounded && ship.altitude <= current_surface_alt + 0.05;
    if ship.returning && target_distance > standoff {
        let turn_heading = target_x.atan2(-target_z);
        let diff = turn_heading - ship.heading;
        let shortest = diff.sin().atan2(diff.cos());
        ship.heading += shortest.clamp(-max_turn, max_turn);
    } else if !ship.returning && !is_grounded && (ship.altitude - current_surface_alt) > 0.1 {
        ship.heading += input.turn * max_turn;
    }
    ship.heading = ship.heading.sin().atan2(ship.heading.cos());
    let mut vx = ship.heading.sin() * input.throttle * horizontal_speed;
    let mut vz = -ship.heading.cos() * input.throttle * horizontal_speed;
    let mut lift = input.lift;
    if ship.returning {
        if returning_to_pad {
            let gain = 1.8_f64.min(horizontal_speed / distance.max(1.0));
            vx = target_x * gain;
            vz = target_z * gain;
            let aligned = distance <= 1.2 && ship.vx.hypot(ship.vz) < 1.0;
            let cruise_height = if distance > 500.0 {
                (distance * 0.45).min(30_000.0)
            } else if distance > 1.2 {
                12.0_f64.max(terrain_clearance(ship.x, ship.z))
            } else {
                0.0
            };
            lift = if aligned {
                -1.0
            } else if ship.altitude < cruise_height {
                1.0
            } else {
                0.0
            };
        } else {
            let speed = ((target_distance - standoff).max(0.0) * 1.8).min(horizontal_speed);
            vx = target_x * speed / target_distance.max(1.0);
            vz = target_z * speed / target_distance.max(1.0);
        }
    }
    let outward = if distance > 0.0 {
        (vx * ship.x + vz * ship.z) / distance
    } else {
        0.0
    };
    ship.crossing_terrain_edge =
        !returning_to_pad && outward > 0.0 && distance > local_range - 100.0 && ship.altitude < regional_altitude;
    if ship.crossing_terrain_edge && lift >= 0.0 {
        lift = 1.0;
    }
    if is_grounded && lift <= 0.0 && !ship.returning {
        vx = 0.0;
        vz = 0.0;
    }
    ship.vx += (vx - ship.vx) * response;
    ship.vz += (vz - ship.vz) * response;

    let next_x = ship.x + ship.vx * dt;
    let next_z = ship.z + ship.vz * dt;
    let next_distance = next_x.hypot(next_z);
    let surface_next = terrain_clearance(next_x, next_z) - 4.0;
    let req_alt = if returning_to_pad { terrain_clearance(next_x, next_z) } else { surface_next };
    let clear =
        ship.altitude >= 200.0 || next_distance <= 1.2 || ship.altitude >= req_alt;
    ship.terrain_limited =
        !returning_to_pad && !clear && (input.throttle != 0.0 || ship.returning);
    let regional_clear =
        ship.altitude >= regional_altitude || next_distance <= local_range || next_distance < distance;
    if regional_clear && clear {
        ship.distance_flown += (next_x - ship.x).hypot(next_z - ship.z);
        ship.x = next_x;
        ship.z = next_z;
    } else {
        ship.vx = 0.0;
        ship.vz = 0.0;
        if !clear && ((returning_to_pad && next_distance < distance)
            || (ship.returning && !returning_to_pad && lift >= 0.0))
        {
            lift = 1.0;
        }
    }
    let pad_distance = ship.x.hypot(ship.z);
    let can_land = pad_distance <= local_range;
    let ground_alt = if pad_distance <= 1.2 {
        0.0
    } else {
        terrain_clearance(ship.x, ship.z) - 4.0
    };
    let descent_floor = if !can_land {
        regional_altitude
    } else {
        ground_alt
    };
    step_dart_altitude(ship, lift, input.lift, dt, descent_floor, can_land);
    ship.agl = (ship.altitude - ground_alt).max(0.0);
    ship.grounded = can_land && ship.altitude <= ground_alt + 0.05 && ship.vy <= 0.0 && lift <= 0.0;
    if ship.home_normal.is_some() && pad_distance >= 640.0 && ship.altitude >= regional_altitude {
        enter_dart_global_flight(ship);
        ship.grounded = false;
        ship.agl = ship.altitude;
    }
    if ship.grounded {
        ship.altitude = ground_alt;
        ship.agl = 0.0;
        if pad_distance <= 1.2 {
            ship.x = 0.0;
            ship.z = 0.0;
        }
        ship.vx = 0.0;
        ship.vz = 0.0;
        ship.vy = 0.0;
        ship.returning = false;
        ship.reached_space = false;
    }
}

/// Blends pitch/roll cockpit attitude and computes the pilot eye/target/rolled-up basis.
pub fn compute_cockpit_pose(
    ship: &mut AtlantisDartState,
    input: DartInput,
    dt: f64,
    pad_x: f64,
    pad_deck: f64,
    pad_z: f64,
) -> CockpitPose {
    let h_speed = ship.horizontal_speed();
    let target_pitch = if ship.grounded {
        0.0
    } else {
        ship.vy.atan2((h_speed + 14.0).max(18.0)).clamp(-0.52, 0.52)
    };
    let target_roll = if !ship.grounded && ship.agl > 0.2 {
        (-input.turn * 0.28).clamp(-0.34, 0.34)
    } else {
        0.0
    };
    let blend = 1.0 - (-dt * 8.0).exp();
    ship.cockpit_pitch += (target_pitch - ship.cockpit_pitch) * blend;
    ship.cockpit_roll += (target_roll - ship.cockpit_roll) * blend;

    let origin_x = if ship.global.is_some() { 0.0 } else { pad_x + ship.x };
    let origin_y = pad_deck + 0.85 + ship.altitude;
    let origin_z = if ship.global.is_some() { 0.0 } else { pad_z + ship.z };

    let yaw = -ship.heading;
    let (cy, sy) = (yaw.cos(), yaw.sin());
    let (cp, sp) = (ship.cockpit_pitch.cos(), ship.cockpit_pitch.sin());
    let (cr, sr) = (ship.cockpit_roll.cos(), ship.cockpit_roll.sin());

    let r = [cy * cr + sy * sp * sr, sr * cp, -sy * cr + cy * sp * sr];
    let u = [-cy * sr + sy * sp * cr, cr * cp, sr * sy + cy * sp * cr];
    let b = [sy * cp, -sp, cy * cp];

    let eye_y = DART_EYE_LOCAL[1] as f64 * DART_MODEL_SCALE; // 1.08
    let eye_z_back = -(DART_EYE_LOCAL[2] as f64) * DART_MODEL_SCALE; // 1.24 forward => -b
    let eye = [
        origin_x + u[0] * eye_y - b[0] * eye_z_back,
        origin_y + u[1] * eye_y - b[1] * eye_z_back,
        origin_z + u[2] * eye_y - b[2] * eye_z_back,
    ];
    ship.cockpit_up = u;

    let ly = -ship.cockpit_look_yaw;
    let lp = ship.cockpit_look_pitch.clamp(-0.55, 0.65);
    let lx = ly.sin() * lp.cos();
    let ly_v = lp.sin();
    let lz = -ly.cos() * lp.cos();
    let look_dist = 40.0;
    let target = [
        eye[0] + (r[0] * lx + u[0] * ly_v + b[0] * lz) * look_dist,
        eye[1] + (r[1] * lx + u[1] * ly_v + b[1] * lz) * look_dist,
        eye[2] + (r[2] * lx + u[2] * ly_v + b[2] * lz) * look_dist,
    ];
    CockpitPose { eye, target, up: u }
}

/// Computes the 3rd-person Chase Camera pose using the exact same pitched/rolled aircraft basis
/// `(r, u, b)` as [`compute_cockpit_pose`], so turning, climbing, and rolling share cockpit feel.
pub fn compute_dart_chase_pose(
    ship: &mut AtlantisDartState,
    input: DartInput,
    dt: f64,
    pad_x: f64,
    pad_deck: f64,
    pad_z: f64,
    camera_yaw: f64,
    camera_pitch: f64,
    camera_zoom: f64,
) -> CockpitPose {
    let h_speed = ship.horizontal_speed();
    let target_pitch = if ship.grounded {
        0.0
    } else {
        ship.vy.atan2((h_speed + 14.0).max(18.0)).clamp(-0.52, 0.52)
    };
    let target_roll = if !ship.grounded && ship.agl > 0.2 {
        (-input.turn * 0.28).clamp(-0.34, 0.34)
    } else {
        0.0
    };
    let blend = 1.0 - (-dt * 8.0).exp();
    ship.cockpit_pitch += (target_pitch - ship.cockpit_pitch) * blend;
    ship.cockpit_roll += (target_roll - ship.cockpit_roll) * blend;

    let origin_x = if ship.global.is_some() { 0.0 } else { pad_x + ship.x };
    let origin_y = pad_deck + 0.85 + ship.altitude;
    let origin_z = if ship.global.is_some() { 0.0 } else { pad_z + ship.z };

    let yaw = -ship.heading;
    let (cy, sy) = (yaw.cos(), yaw.sin());
    let (cp, sp) = (ship.cockpit_pitch.cos(), ship.cockpit_pitch.sin());
    let (cr, sr) = (ship.cockpit_roll.cos(), ship.cockpit_roll.sin());

    let r = [cy * cr + sy * sp * sr, sr * cp, -sy * cr + cy * sp * sr];
    let u = [-cy * sr + sy * sp * cr, cr * cp, sr * sy + cy * sp * cr];
    let b = [sy * cp, -sp, cy * cp];
    ship.cockpit_up = u;

    let (cyo, syo) = (camera_yaw.cos(), camera_yaw.sin());
    let (cpo, spo) = (camera_pitch.cos(), camera_pitch.sin());
    let cam_back = [
        b[0] * cyo + r[0] * syo,
        b[1] * cyo + r[1] * syo,
        b[2] * cyo + r[2] * syo,
    ];
    let dist = 22.0 * camera_zoom.clamp(0.78, 2.4);
    let horiz = dist * cpo;
    let vert = dist * spo + 1.8;

    let eye = [
        origin_x + cam_back[0] * horiz + u[0] * vert,
        origin_y + cam_back[1] * horiz + u[1] * vert,
        origin_z + cam_back[2] * horiz + u[2] * vert,
    ];
    let target = [
        origin_x - cam_back[0] * 24.0 + u[0] * 1.4,
        origin_y - cam_back[1] * 24.0 + u[1] * 1.4,
        origin_z - cam_back[2] * 24.0 + u[2] * 1.4,
    ];
    CockpitPose { eye, target, up: u }
}

/// 10-float WebGL2 vertex format matching `dist/index.html` (`x,y,z, nx,ny,nz, r,g,b,a`).
pub type CockpitVertex = [f32; 10];

fn push_box(
    out: &mut Vec<CockpitVertex>,
    cx: f32,
    cy: f32,
    cz: f32,
    sx: f32,
    sy: f32,
    sz: f32,
    color: [f32; 3],
    alpha: f32,
) {
    let (x0, x1) = (cx - sx * 0.5, cx + sx * 0.5);
    let (y0, y1) = (cy - sy * 0.5, cy + sy * 0.5);
    let (z0, z1) = (cz - sz * 0.5, cz + sz * 0.5);
    let faces = [
        ([x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [0.0, 1.0, 0.0]),
        ([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [0.0, -1.0, 0.0]),
        ([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0.0, 0.0, 1.0]),
        ([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [0.0, 0.0, -1.0]),
        ([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [1.0, 0.0, 0.0]),
        ([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [-1.0, 0.0, 0.0]),
    ];
    for (p0, p1, p2, p3, n) in faces {
        for p in [p0, p1, p2, p0, p2, p3] {
            out.push([
                p[0], p[1], p[2], n[0], n[1], n[2], color[0], color[1], color[2], alpha,
            ]);
        }
    }
}

fn loft_shell(
    out: &mut Vec<CockpitVertex>,
    stations: &[[f32; 4]],
    x: f32,
    color: [f32; 3],
    material: f32,
    start: f32,
    arc: f32,
) {
    let sides = 20usize;
    let point = |station: [f32; 4], angle: f32| -> ([f32; 3], [f32; 3]) {
        let [z, width, height, y] = station;
        let (c, s) = (angle.cos(), angle.sin());
        let n = (c / width).hypot(s / height).max(1e-6);
        ([x + width * c, y + height * s, z], [c / width / n, s / height / n, 0.0])
    };
    for row in 1..stations.len() {
        for i in 0..sides {
            let a = start + arc * (i as f32) / (sides as f32);
            let b = start + arc * ((i + 1) as f32) / (sides as f32);
            let (p_pos, p_n) = point(stations[row - 1], a);
            let (q_pos, q_n) = point(stations[row - 1], b);
            let (r_pos, r_n) = point(stations[row], a);
            let (s_pos, s_n) = point(stations[row], b);
            for (pos, nrm) in [
                (p_pos, p_n),
                (r_pos, r_n),
                (q_pos, q_n),
                (q_pos, q_n),
                (r_pos, r_n),
                (s_pos, s_n),
            ] {
                out.push([
                    pos[0], pos[1], pos[2], nrm[0], nrm[1], nrm[2], color[0], color[1], color[2], material,
                ]);
            }
        }
    }
}

/// Builds the bubble-canopy Flying Dart cockpit geometry keeping the central forward sightline open.
pub fn build_dart_cockpit_vertices() -> Vec<CockpitVertex> {
    let mut cockpit = Vec::new();
    let metal = [0.49, 0.57, 0.65];
    let underside = [0.21, 0.27, 0.33];
    let carbon = [0.075, 0.10, 0.13];
    let gold = [0.88, 0.55, 0.20];
    let cyan = [0.04, 0.88, 0.96];

    // Upper-shell-only external tapered nose deck (strictly y <= 0.76 below horizon sightline)
    loft_shell(
        &mut cockpit,
        &[
            [-8.9, 0.04, 0.04, 0.14],
            [-6.4, 0.72, 0.24, 0.28],
            [-3.8, 1.24, 0.30, 0.42],
            [-2.45, 1.36, 0.28, 0.48],
        ],
        0.0,
        metal,
        0.30,
        0.0,
        std::f32::consts::PI,
    );
    for side in [-1.0_f32, 1.0_f32] {
        push_box(&mut cockpit, side * 0.48, 0.56, -4.5, 0.05, 0.03, 2.6, cyan, 0.23);
        push_box(&mut cockpit, side * 5.2, 0.55, 1.2, 5.8, 0.12, 2.8, metal, 0.30);
        push_box(&mut cockpit, side * 7.85, 0.93, 4.18, 0.24, 0.12, 0.52, gold, 0.23);
        // Slim A-pillar struts and lower sills
        push_box(&mut cockpit, side * 0.72, 1.44, -2.35, 0.048, 0.68, 0.06, carbon, 0.30);
        push_box(&mut cockpit, side * 0.70, 1.44, -2.33, 0.014, 0.60, 0.02, cyan, 0.23);
        push_box(&mut cockpit, side * 0.80, 1.04, -1.85, 0.08, 0.09, 1.40, carbon, 0.30);
    }
    push_box(&mut cockpit, 0.0, 1.78, -2.32, 1.48, 0.05, 0.07, carbon, 0.30);
    push_box(&mut cockpit, 0.0, 1.84, -1.62, 0.06, 0.045, 1.42, carbon, 0.30);
    // Glare-shield & 3-Screen MFD Dashboard
    push_box(&mut cockpit, 0.0, 1.09, -2.57, 1.40, 0.045, 0.30, carbon, 0.30);
    push_box(&mut cockpit, 0.0, 0.95, -2.58, 1.36, 0.26, 0.24, [0.10, 0.14, 0.20], 0.30);
    push_box(&mut cockpit, -0.40, 1.01, -2.48, 0.30, 0.15, 0.025, carbon, 0.30);
    push_box(&mut cockpit, -0.40, 1.01, -2.465, 0.26, 0.12, 0.012, [0.04, 0.78, 0.62], 0.23);
    push_box(&mut cockpit, 0.0, 1.01, -2.49, 0.38, 0.16, 0.025, carbon, 0.30);
    push_box(&mut cockpit, 0.0, 1.01, -2.475, 0.34, 0.125, 0.012, [0.05, 0.58, 0.92], 0.23);
    push_box(&mut cockpit, 0.0, 1.01, -2.465, 0.24, 0.014, 0.008, [0.20, 0.98, 1.0], 0.23);
    push_box(&mut cockpit, 0.40, 1.01, -2.48, 0.30, 0.15, 0.025, carbon, 0.30);
    push_box(&mut cockpit, 0.40, 1.01, -2.465, 0.26, 0.12, 0.012, [0.92, 0.58, 0.16], 0.23);
    // Side Consoles, HOTAS Throttle & Sidestick
    push_box(&mut cockpit, -0.60, 0.88, -1.98, 0.18, 0.14, 0.54, underside, 0.30);
    push_box(&mut cockpit, -0.58, 1.00, -2.01, 0.09, 0.12, 0.07, gold, 0.23);
    push_box(&mut cockpit, 0.60, 0.88, -1.98, 0.18, 0.14, 0.54, underside, 0.30);
    push_box(&mut cockpit, 0.58, 1.02, -1.99, 0.055, 0.16, 0.055, carbon, 0.30);
    push_box(&mut cockpit, 0.58, 1.11, -2.00, 0.075, 0.045, 0.085, cyan, 0.23);

    cockpit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn advance(ship: &mut AtlantisDartState, input: DartInput, frames: usize, clearance: impl Fn(f64, f64) -> f64) {
        for _ in 0..frames {
            step_atlantis_dart(ship, input, 1.0 / 60.0, &clearance);
            let _ = compute_cockpit_pose(ship, input, 1.0 / 60.0, 20.0, 10.0, 12.0);
        }
    }

    #[test]
    fn dart_flight_circumnavigation_polar_and_antipodal_return() {
        let mut ship = AtlantisDartState::boarded_at(0.0, Some([0.0, 0.0, -1.0]));
        advance(&mut ship, DartInput { throttle: 1.0, lift: 1.0, turn: 0.0 }, 180, |_, _| 4.0);
        assert!(ship.z < -5.0 && ship.altitude >= 12.0);

        let forward_z = ship.z;
        advance(&mut ship, DartInput { throttle: -1.0, lift: 0.0, turn: 0.0 }, 120, |_, _| 4.0);
        assert!(ship.z > forward_z);

        advance(&mut ship, DartInput { throttle: 0.0, lift: 1.0, turn: 0.0 }, 2400, |_, _| 4.0);
        assert_eq!(ship.altitude, ATLANTIS_FLIGHT_CEILING_M);

        // Terrain ridge auto-return clearance
        let mut ridge = AtlantisDartState::boarded_at(0.0, None);
        ridge.x = 30.0;
        ridge.altitude = 12.0;
        ridge.returning = true;
        let mut peak = ridge.altitude;
        for _ in 0..3600 {
            step_atlantis_dart(&mut ridge, DartInput::default(), 1.0 / 60.0, |x, _| {
                if (15.0..=28.0).contains(&x) { 28.0 } else { 4.0 }
            });
            peak = peak.max(ridge.altitude);
        }
        assert!(peak >= 28.0 && ridge.altitude == 0.0 && ridge.x == 0.0);

        // Circumnavigation + polar crossing over spherical Earth
        let equator = [1.0, 0.0, 0.0];
        let mut path_n = equator;
        let mut path_f = dart_forward(equator, std::f64::consts::FRAC_PI_2);
        let mut max_dist = 0.0_f64;
        for _ in 0..1440 {
            (path_n, path_f) = dart_advance(path_n, path_f, std::f64::consts::PI / 720.0);
            max_dist = max_dist.max(dart_surface_distance(equator, path_n));
        }
        assert!(max_dist > 20_000_000.0 && max_dist < 20_020_000.0);
        assert!(dart_surface_distance(equator, path_n) < 0.01);

        let (north_n, north_f) = dart_advance(equator, dart_forward(equator, 0.0), std::f64::consts::FRAC_PI_2 + 0.01);
        assert!(north_n[0] < 0.0 && north_f.iter().all(|v| v.is_finite()));

        // Local-to-global handoff when crossing 640m pad range at >=120m
        let mut handoff = AtlantisDartState::boarded_at(0.0, Some(equator));
        handoff.altitude = 200.0;
        for _ in 0..600 {
            step_atlantis_dart(&mut handoff, DartInput { throttle: 1.0, lift: 0.0, turn: 0.0 }, 0.1, |_, _| 4.0);
            if handoff.global.is_some() { break; }
        }
        assert!(handoff.global.is_some());

        // Antipodal auto-return rejoins Atlantis pad
        let mut long_ret = AtlantisDartState::boarded_at(0.0, Some(equator));
        long_ret.altitude = 30_000.0;
        long_ret.global = Some(DartGlobalNav {
            normal: [-1.0, 0.0, 0.0],
            forward: [0.0, 0.0, 1.0],
            speed: 0.0,
        });
        long_ret.returning = true;
        for _ in 0..35_000 {
            if long_ret.altitude <= 0.0 { break; }
            let dt = if long_ret.global.is_some() { 0.25 } else { 1.0 / 60.0 };
            step_atlantis_dart(&mut long_ret, DartInput::default(), dt, |_, _| 4.0);
        }
        assert_eq!(long_ret.altitude, 0.0);
        assert!(long_ret.global.is_none());
        assert!(long_ret.distance_flown > 20_000_000.0);
    }

    #[test]
    fn cockpit_pose_tracks_roll_pitch_freelook_and_clear_windshield() {
        let mut ship = AtlantisDartState::boarded_at(0.0, None);
        assert!(ship.toggle_cockpit_view());
        let mut pose = CockpitPose { eye: [0.0; 3], target: [0.0; 3], up: [0.0, 1.0, 0.0] };
        let input = DartInput { throttle: 1.0, lift: 1.0, turn: 1.0 };
        for _ in 0..45 {
            step_atlantis_dart(&mut ship, input, 1.0 / 60.0, |_, _| 4.0);
            pose = compute_cockpit_pose(&mut ship, input, 1.0 / 60.0, 20.0, 10.0, 12.0);
        }
        assert!(ship.cockpit_pitch > 0.05);
        assert!(ship.cockpit_roll < -0.05);
        assert!(ship.cockpit_up[0].hypot(ship.cockpit_up[2]) > 0.05);
        assert!((pose.eye[0] - (20.0 + ship.x)).hypot(pose.eye[2] - (12.0 + ship.z)) < 3.0);

        ship.apply_freelook_drag(80.0, -40.0, false);
        assert!(ship.cockpit_look_yaw < -0.1);
        assert!(ship.cockpit_look_pitch > 0.05);
        assert!(!ship.toggle_cockpit_view());

        let verts = build_dart_cockpit_vertices();
        assert!(verts.len() > 200);
        for v in &verts {
            let blocked = v[2] < -1.70 && v[0].abs() < 0.55 && v[1] > 1.15 && v[1] < 1.70;
            assert!(!blocked, "cockpit vertex intruded into forward windshield: {:?}", v);
            let clearance = ((v[0] - DART_EYE_LOCAL[0]).powi(2)
                + (v[1] - DART_EYE_LOCAL[1]).powi(2)
                + (v[2] - DART_EYE_LOCAL[2]).powi(2))
            .sqrt();
            assert!(clearance >= 0.40, "cockpit vertex too close to eye: d={clearance}");
        }
    }

    #[test]
    fn chase_pose_matches_cockpit_pitch_roll_heading_and_forward_axis() {
        let mut ship_cockpit = AtlantisDartState::boarded_at(0.35, None);
        ship_cockpit.toggle_cockpit_view();
        let mut ship_chase = AtlantisDartState::boarded_at(0.35, None);

        let input = DartInput { throttle: 1.0, lift: 1.0, turn: 1.0 };
        let mut p_cockpit = CockpitPose { eye: [0.0; 3], target: [0.0; 3], up: [0.0, 1.0, 0.0] };
        let mut p_chase = CockpitPose { eye: [0.0; 3], target: [0.0; 3], up: [0.0, 1.0, 0.0] };
        for _ in 0..45 {
            step_atlantis_dart(&mut ship_cockpit, input, 1.0 / 60.0, |_, _| 4.0);
            step_atlantis_dart(&mut ship_chase, input, 1.0 / 60.0, |_, _| 4.0);
            p_cockpit = compute_cockpit_pose(&mut ship_cockpit, input, 1.0 / 60.0, 20.0, 10.0, 12.0);
            p_chase = compute_dart_chase_pose(&mut ship_chase, input, 1.0 / 60.0, 20.0, 10.0, 12.0, 0.0, 0.16, 1.0);
        }
        assert!(ship_chase.cockpit_pitch > 0.05);
        assert!(ship_chase.cockpit_roll < -0.05);
        for k in 0..3 {
            assert!((p_chase.up[k] - p_cockpit.up[k]).abs() < 1e-6);
        }
        let f_cockpit = dart_unit([
            p_cockpit.target[0] - p_cockpit.eye[0],
            p_cockpit.target[1] - p_cockpit.eye[1],
            p_cockpit.target[2] - p_cockpit.eye[2],
        ]);
        let f_chase = dart_unit([
            p_chase.target[0] - p_chase.eye[0],
            p_chase.target[1] - p_chase.eye[1],
            p_chase.target[2] - p_chase.eye[2],
        ]);
        // Same horizontal course (pitch difference only from chase 0.16 camera angle)
        assert!((f_cockpit[0].hypot(f_cockpit[2])).max(1e-5) > 0.1);
        let h_dot = (f_cockpit[0] * f_chase[0] + f_cockpit[2] * f_chase[2])
            / (f_cockpit[0].hypot(f_cockpit[2]) * f_chase[0].hypot(f_chase[2]));
        assert!(h_dot > 0.99, "chase look heading must align with cockpit forward axis, got {h_dot}");
    }

    #[test]
    fn manual_descent_touches_down_anywhere_within_local_terrain_and_relaunches() {
        // 1. Flat terrain (~95m north of pad, inside 620m local range)
        let mut ship = AtlantisDartState::boarded_at(0.0, None);
        advance(&mut ship, DartInput { throttle: 1.0, lift: 1.0, turn: 0.0 }, 480, |_, _| 4.0);
        assert!(ship.z < -70.0 && !ship.grounded && ship.agl > 10.0);

        advance(&mut ship, DartInput { throttle: 0.0, lift: -1.0, turn: 0.0 }, 1200, |_, _| 4.0);
        assert!(ship.grounded, "ship should touch down on flat local terrain");
        assert_eq!(ship.agl, 0.0);
        assert_eq!(ship.altitude, 0.0);
        assert!(!ship.landing_blocked, "off-pad local landing should not block descent");
        assert!(ship.z < -70.0, "off-pad touchdown must preserve landing position");

        // Relaunch from off-pad spot
        let landed_z = ship.z;
        advance(&mut ship, DartInput { throttle: 1.0, lift: 1.0, turn: 0.0 }, 120, |_, _| 4.0);
        assert!(!ship.grounded && ship.agl > 5.0 && ship.z < landed_z);

        // 2. Elevated terrain (~3.5m above pad deck => clearance 7.5, ground_alt 3.5) & depressed terrain (-2.0)
        advance(&mut ship, DartInput { throttle: 0.0, lift: -1.0, turn: 0.0 }, 1200, |_, z| if z < -50.0 { 7.5 } else { 4.0 });
        assert!(ship.grounded && ship.agl == 0.0);
        assert!((ship.altitude - 3.5).abs() < 1e-6);

        // Trigger autopilot return from grounded off-pad spot back to (0, 0, 0)
        ship.returning = true;
        advance(&mut ship, DartInput::default(), 3600, |_, z| if z < -50.0 { 7.5 } else { 4.0 });
        assert!(ship.grounded && ship.altitude == 0.0 && ship.agl == 0.0 && ship.x == 0.0 && ship.z == 0.0);

        // Depressed terrain below pad deck (clearance 2.0 => ground_alt -2.0)
        let mut valley = AtlantisDartState::boarded_at(0.0, None);
        advance(&mut valley, DartInput { throttle: 1.0, lift: 1.0, turn: 0.0 }, 240, |_, _| 2.0);
        advance(&mut valley, DartInput { throttle: 0.0, lift: -1.0, turn: 0.0 }, 1200, |_, _| 2.0);
        assert!(valley.grounded && valley.agl == 0.0 && (valley.altitude - (-2.0)).abs() < 1e-6);
    }
}
