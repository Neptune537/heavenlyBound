//! # Nautilus 3D Planetary Open-World Engine (`nautilus_world`)
//!
//! Manages the dual-coordinate precision pipeline:
//! - **64-bit (`f64`) Earth-Centered, Earth-Fixed (ECEF)** coordinates for orbital mechanics & global tiles.
//! - **32-bit (`f32`) Camera-Relative** coordinates for sub-millimeter street-level rendering without vertex jitter.
//! - **500m Altitude Game Field Threshold** & free unlimited Google Maps Directions URL generation.

use glam::{DVec3, Vec3};
use serde::{Deserialize, Serialize};
pub mod dem_cache;
pub mod live_telemetry;
pub mod globe;
pub mod fortress;
pub mod mesh_cache;

pub const GAME_FIELD_ALTITUDE_THRESHOLD_METERS: f64 = 500.0;
pub const GAME_FIELD_TRANSITION_LOW_METERS: f64 = 450.0;
pub const GAME_FIELD_TRANSITION_HIGH_METERS: f64 = 550.0;
pub const KARMAN_LINE_ORBIT_METERS: f64 = 80_000.0;

/// WGS84 Ellipsoid Constants
pub const WGS84_SEMI_MAJOR_AXIS_A: f64 = 6_378_137.0;
pub const WGS84_FLATTENING_F: f64 = 1.0 / 298.257_223_563;
/// Census Gazetteer 2025 representative point for ZCTA 77034.
/// Zero is the ellipsoid reference height. A landing elevation needs terrain data.
pub const ATLANTIS_HOME: Wgs84GeoCoord = Wgs84GeoCoord::new(29.614699, -95.19318, 0.0);
pub const ATLANTIS_FOUNDING_CLUBS: [&str; 4] = ["Water", "Earth", "Air", "Fire"];
pub const WGS84_ECCENTRICITY_SQ_E2: f64 = WGS84_FLATTENING_F * (2.0 - WGS84_FLATTENING_F);

/// Default target screen-space error pixel threshold for Continuous LOD (CLOD) subdivision.
pub const DEFAULT_SSE_THRESHOLD_PIXELS: f32 = 3.5;

/// Morph band factor relative to SSE threshold for smooth geomorphing (starts at 65% of split SSE).
pub const DEFAULT_MORPH_START_RATIO: f32 = 0.65;

/// 4x4 Bayer Matrix for screen-space / screen-door ordered dithering
pub const BAYER_MATRIX_4X4: [[f32; 4]; 4] = [
    [0.0 / 16.0, 8.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0],
    [12.0 / 16.0, 4.0 / 16.0, 14.0 / 16.0, 6.0 / 16.0],
    [3.0 / 16.0, 11.0 / 16.0, 1.0 / 16.0, 9.0 / 16.0],
    [15.0 / 16.0, 7.0 / 16.0, 13.0 / 16.0, 5.0 / 16.0],
];

/// Returns the Bayer dither threshold for a given pixel coordinate `(x, y)` in screen space.
#[inline]
pub fn bayer_dither_sample_4x4(x: u32, y: u32) -> f32 {
    let col = (x % 4) as usize;
    let row = (y % 4) as usize;
    BAYER_MATRIX_4X4[row][col]
}

#[cfg(test)]
mod tile_anchor_validation_tests {
    use super::*;

    #[test]
    fn tile_center_is_stable_at_geodetic_edges() {
        for (min_lat, max_lat, min_lon, max_lon) in [
            (-90.0, -89.9, -180.0, -179.9),
            (89.9, 90.0, 179.9, 180.0),
            (29.6, 29.7, -95.2, -95.1),
        ] {
            let tile = SphericalQuadtreeTile::try_new(8, 12, 24,
                min_lat, max_lat, min_lon, max_lon).unwrap();
            assert_eq!(tile.verify_anchor(), Ok(()));
            let mut shifted = tile.clone();
            shifted.center_ecef.x += 0.002;
            assert_eq!(shifted.verify_anchor(), Err(TileAnchorError::InvalidCenter));
        }
    }

    #[test]
    fn rejects_invalid_bounds_and_indices_before_indexing() {
        let make = |level, x, min_lat, max_lat, min_lon, max_lon| {
            SphericalQuadtreeTile::try_new(level, x, 0, min_lat, max_lat, min_lon, max_lon)
        };
        assert_eq!(make(2, 4, 0.0, 1.0, 0.0, 1.0).unwrap_err(),
            TileAnchorError::InvalidLevelOrIndex);
        assert_eq!(make(64, 0, 0.0, 1.0, 0.0, 1.0).unwrap_err(),
            TileAnchorError::InvalidLevelOrIndex);
        for bounds in [
            (f64::NAN, 1.0, 0.0, 1.0),
            (2.0, 1.0, 0.0, 1.0),
            (-91.0, 1.0, 0.0, 1.0),
            (0.0, 1.0, 179.0, 181.0),
            (0.0, 1.0, 1.0, 1.0),
        ] {
            assert_eq!(make(2, 0, bounds.0, bounds.1, bounds.2, bounds.3).unwrap_err(),
                TileAnchorError::InvalidBounds);
        }
    }

    #[test]
    fn ecef_round_trip_error_is_measured_in_meters() {
        for lat in [-90.0, -89.999, -45.0, 0.0, 29.614699, 89.999, 90.0] {
            for lon in [-180.0, -95.19318, 0.0, 179.999] {
                for alt in [-100.0, 0.0, 100_000.0] {
                    let original = Wgs84GeoCoord::new(lat, lon, alt);
                    let restored = Wgs84GeoCoord::from_ecef(original.to_ecef_dvec3());
                    let error = original.to_ecef_dvec3().distance(restored.to_ecef_dvec3());
                    assert!(error <= 0.001, "round-trip error {error} m at {lat}, {lon}, {alt}");
                }
            }
        }
    }

    #[test]
    fn streamer_covers_both_sides_of_antimeridian_and_fails_closed() {
        let mut streamer = DemTerrainTileStreamer::new(1);
        streamer.view_mode = NautilusGlobeViewMode::CompleteGlobe;
        streamer.update_for_camera(Wgs84GeoCoord::new(0.0, 179.9, 0.0));
        assert_eq!(streamer.active_leaf_tiles.len(), 2);
        assert!(streamer.active_leaf_tiles.iter().any(|tile| tile.max_lon_deg == 180.0));
        assert!(streamer.active_leaf_tiles.iter().any(|tile| tile.min_lon_deg == -180.0));
        assert!(streamer.active_leaf_tiles.iter().all(|tile| tile.verify_anchor().is_ok()));
        streamer.update_for_camera(Wgs84GeoCoord::new(0.0, f64::NAN, 0.0));
        assert!(streamer.active_leaf_tiles.is_empty());
        assert!(streamer.locked_game_field_origin_ecef.is_none());
    }

    #[test]
    fn invalid_3d_tile_bounds_never_enter_draw_set() {
        let center = ATLANTIS_HOME.to_ecef_dvec3();
        let mut root = Tile3dNode {
            id: "atlantis".into(),
            bounding_volume: Tile3dBoundingVolume::Sphere([center.x, center.y, center.z, 100.0]),
            geometric_error: 0.0,
            refine: Tile3dRefineStrategy::Replace,
            content_uri: Some("atlantis.glb".into()),
            children: Vec::new(),
        };
        let mut streamer = RealEarthAssetTileStreamer::new(1024, 1000.0);
        streamer.update(ATLANTIS_HOME, 0.0, 1080.0, 1.0, Some(&root));
        assert_eq!(streamer.selected_tile_uris, ["atlantis.glb"]);
        streamer.update(Wgs84GeoCoord::new(f64::NAN, 0.0, 0.0), 0.0, 1080.0, 1.0, Some(&root));
        assert!(streamer.selected_tile_uris.is_empty());
        streamer.update(ATLANTIS_HOME, 0.0, 1080.0, 1.0, Some(&root));
        root.bounding_volume = Tile3dBoundingVolume::Sphere([f64::NAN, center.y, center.z, 100.0]);
        streamer.update(ATLANTIS_HOME, 0.0, 1080.0, 1.0, Some(&root));
        assert!(streamer.selected_tile_uris.is_empty());
        root.bounding_volume = Tile3dBoundingVolume::Region([0.0, 1.0, 0.1, 0.9, 0.0, 10.0]);
        assert!(!root.bounding_volume.is_valid());
    }
}

/// Evaluates whether a pixel should be dither-discarded based on continuous opacity progress `[0.0, 1.0]`.
#[inline]
pub fn should_dither_discard(progress: f32, x: u32, y: u32) -> bool {
    progress.clamp(0.0, 1.0) < bayer_dither_sample_4x4(x, y)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NautilusAltitudeRegime {
    /// < 500m: Local origin locked to active DEM tile center; static Rapier3D physics colliders active.
    LocalGameField,
    /// 500m - 80km: Camera-relative ECEF; Rayleigh & Mie atmospheric scattering transition.
    StratosphericClimb,
    /// >= 80km: Orbital Keplerian/TLE Catmull-Rom spline trajectory.
    OrbitalFlight,
}

/// Transition state for the 450m -> 550m boundary, avoiding abrupt origin and physics swaps.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GroundLockTransitionState {
    pub altitude_meters: f64,
    /// 0.0 = completely in StratosphericClimb (free camera-relative origin),
    /// 1.0 = completely in LocalGameField (locked local DEM center origin),
    /// (0.0..1.0) = smooth continuous blending zone across 450m -> 550m.
    pub ground_lock_blend_weight: f32,
    /// Blended atmospheric ground-level irradiance scale factor.
    pub ground_irradiance_blend: f32,
    pub regime: NautilusAltitudeRegime,
}

/// Computes the smooth transition blend state across the 450m -> 550m ground boundary.
pub fn compute_ground_lock_transition(altitude_meters: f64) -> GroundLockTransitionState {
    let weight = if altitude_meters <= GAME_FIELD_TRANSITION_LOW_METERS {
        1.0
    } else if altitude_meters >= GAME_FIELD_TRANSITION_HIGH_METERS {
        0.0
    } else {
        let t = (altitude_meters - GAME_FIELD_TRANSITION_LOW_METERS)
            / (GAME_FIELD_TRANSITION_HIGH_METERS - GAME_FIELD_TRANSITION_LOW_METERS);
        // Hermite smoothstep for C1-continuous gradient
        let s = (t * t * (3.0 - 2.0 * t)) as f32;
        1.0 - s
    };

    let regime = if altitude_meters < GAME_FIELD_ALTITUDE_THRESHOLD_METERS {
        NautilusAltitudeRegime::LocalGameField
    } else if altitude_meters < KARMAN_LINE_ORBIT_METERS {
        NautilusAltitudeRegime::StratosphericClimb
    } else {
        NautilusAltitudeRegime::OrbitalFlight
    };

    GroundLockTransitionState {
        altitude_meters,
        ground_lock_blend_weight: weight,
        ground_irradiance_blend: weight,
        regime,
    }
}

/// Converts a 64-bit ECEF world coordinate (`DVec3`) into a jitter-free 32-bit camera-relative shader coordinate (`Vec3`).
#[inline]
pub fn ecef_to_camera_relative_f32(object_ecef_f64: DVec3, camera_ecef_f64: DVec3) -> Vec3 {
    let delta: DVec3 = object_ecef_f64 - camera_ecef_f64;
    Vec3::new(delta.x as f32, delta.y as f32, delta.z as f32)
}

/// Classifies the active simulation regime based on altitude above the WGS84 ellipsoid.
pub fn classify_altitude_regime(altitude_meters: f64) -> NautilusAltitudeRegime {
    if altitude_meters < GAME_FIELD_ALTITUDE_THRESHOLD_METERS {
        NautilusAltitudeRegime::LocalGameField
    } else if altitude_meters < KARMAN_LINE_ORBIT_METERS {
        NautilusAltitudeRegime::StratosphericClimb
    } else {
        NautilusAltitudeRegime::OrbitalFlight
    }
}

/// Generates a free, unlimited Google Maps Turn-by-Turn Directions URL for couriers, mechanics, and drivers.
pub fn build_google_maps_turn_by_turn_url(dest_lat: f64, dest_lon: f64) -> String {
    format!(
        "https://www.google.com/maps/dir/?api=1&destination={:.6},{:.6}&travelmode=driving",
        dest_lat, dest_lon
    )
}

/// Generates a free Google Maps Street View Embed iframe URL for localized real-world courier and mechanic inspection.
pub fn build_google_maps_streetview_embed_url(
    lat: f64,
    lon: f64,
    heading_deg: f32,
    pitch_deg: f32,
) -> String {
    format!(
        "https://www.google.com/maps/embed?pb=!1m0!3m2!1sen!2sus!4v1!6m8!1m7!1s!2m2!1d{:.6}!2d{:.6}!3f{:.1}!4f{:.1}!5f0.7820865974627469",
        lat, lon, heading_deg, pitch_deg
    )
}

// ============================================================================
// 1. WGS84 Geodetic Coordinate & ECEF Conversion
// ============================================================================

/// Geodetic coordinate on the WGS84 reference ellipsoid.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Wgs84GeoCoord {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub alt_meters: f64,
}

impl Wgs84GeoCoord {
    #[inline]
    pub const fn new(lat_deg: f64, lon_deg: f64, alt_meters: f64) -> Self {
        Self {
            lat_deg,
            lon_deg,
            alt_meters,
        }
    }

    // Backwards-compatible field accessors for desktop HUD integration
    #[inline]
    pub fn latitude_deg(&self) -> f64 { self.lat_deg }
    #[inline]
    pub fn longitude_deg(&self) -> f64 { self.lon_deg }
    #[inline]
    pub fn altitude_meters(&self) -> f64 { self.alt_meters }

    /// Converts geodetic `(lat_deg, lon_deg, alt_meters)` into 64-bit Earth-Centered, Earth-Fixed (`DVec3`) meters.
    pub fn to_ecef_dvec3(&self) -> DVec3 {
        let lat_rad = self.lat_deg.to_radians();
        let lon_rad = self.lon_deg.to_radians();
        let sin_lat = lat_rad.sin();
        let cos_lat = lat_rad.cos();
        let sin_lon = lon_rad.sin();
        let cos_lon = lon_rad.cos();

        let n = WGS84_SEMI_MAJOR_AXIS_A / (1.0 - WGS84_ECCENTRICITY_SQ_E2 * sin_lat * sin_lat).sqrt();

        let x = (n + self.alt_meters) * cos_lat * cos_lon;
        let y = (n + self.alt_meters) * cos_lat * sin_lon;
        let z = (n * (1.0 - WGS84_ECCENTRICITY_SQ_E2) + self.alt_meters) * sin_lat;

        DVec3::new(x, y, z)
    }

    /// Calculates the surface great-circle Haversine distance in meters between two geodetic coordinates.
    pub fn haversine_distance_meters(&self, other: &Self) -> f64 {
        let d_lat = (other.lat_deg - self.lat_deg).to_radians();
        let d_lon = (other.lon_deg - self.lon_deg).to_radians();
        let lat1 = self.lat_deg.to_radians();
        let lat2 = other.lat_deg.to_radians();

        let a = (d_lat * 0.5).sin().powi(2)
            + lat1.cos() * lat2.cos() * (d_lon * 0.5).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).max(0.0).sqrt());
        WGS84_SEMI_MAJOR_AXIS_A * c
    }

    /// Calculates the exact 3D Euclidean chord distance in ECEF space (meters).
    pub fn chord_distance_meters(&self, other: &Self) -> f64 {
        self.to_ecef_dvec3().distance(other.to_ecef_dvec3())
    }

    /// Converts an ECEF coordinate (`DVec3` in meters) back to `Wgs84GeoCoord` (Bowring's method).
    pub fn from_ecef(ecef: DVec3) -> Self {
        let x = ecef.x;
        let y = ecef.y;
        let z = ecef.z;

        let a = WGS84_SEMI_MAJOR_AXIS_A;
        let b = a * (1.0 - WGS84_FLATTENING_F);
        let e2 = WGS84_ECCENTRICITY_SQ_E2;
        let e_prime2 = (a * a - b * b) / (b * b);

        let p = (x * x + y * y).sqrt();
        if p < 1e-6 {
            let lat = if z >= 0.0 { 90.0 } else { -90.0 };
            let alt = z.abs() - b;
            return Self::new(lat, 0.0, alt);
        }

        let theta = (z * a).atan2(p * b);
        let sin_theta = theta.sin();
        let cos_theta = theta.cos();

        let lat_rad = (z + e_prime2 * b * sin_theta * sin_theta * sin_theta)
            .atan2(p - e2 * a * cos_theta * cos_theta * cos_theta);
        let lon_rad = y.atan2(x);

        let sin_lat = lat_rad.sin();
        let n = a / (1.0 - e2 * sin_lat * sin_lat).sqrt();
        let alt = p / lat_rad.cos() - n;

        Self::new(lat_rad.to_degrees(), lon_rad.to_degrees(), alt)
    }
}

// ============================================================================
// Local Tangent Plane (ENU: East-North-Up) Coordinate Frame
// ============================================================================

/// Represents a local tangent plane (East, North, Up) anchored at an exact WGS84 geodetic location.
/// This acts as the bridge connecting high-fidelity local physics and gameplay calculations
/// directly with the planetary WGS84/ECEF coordinate system.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocalTangentFrame {
    pub origin_geo: Wgs84GeoCoord,
    pub origin_ecef: DVec3,
    pub east_axis: DVec3,
    pub north_axis: DVec3,
    pub up_axis: DVec3,
}

impl LocalTangentFrame {
    /// Creates a new local tangent frame anchored at the specified `origin_geo`.
    pub fn new(origin_geo: Wgs84GeoCoord) -> Self {
        let origin_ecef = origin_geo.to_ecef_dvec3();
        let lat_rad = origin_geo.lat_deg.to_radians();
        let lon_rad = origin_geo.lon_deg.to_radians();

        let sin_lat = lat_rad.sin();
        let cos_lat = lat_rad.cos();
        let sin_lon = lon_rad.sin();
        let cos_lon = lon_rad.cos();

        // East unit vector in ECEF: (-sin(lon), cos(lon), 0)
        let east_axis = DVec3::new(-sin_lon, cos_lon, 0.0).normalize();

        // Up unit vector (ellipsoid surface normal): (cos(lat)*cos(lon), cos(lat)*sin(lon), sin(lat))
        let up_axis = DVec3::new(cos_lat * cos_lon, cos_lat * sin_lon, sin_lat).normalize();

        // North unit vector: Up x East
        let north_axis = up_axis.cross(east_axis).normalize();

        Self {
            origin_geo,
            origin_ecef,
            east_axis,
            north_axis,
            up_axis,
        }
    }

    /// Transforms an ECEF coordinate (64-bit meters) to local ENU coordinate (`Vec3` in meters).
    /// X = East, Y = Up, Z = North (or X = East, Y = Up, Z = -North depending on standard conventions).
    /// Here we adopt:
    /// - `local.x` = East
    /// - `local.y` = Up (local altitude above tangent origin)
    /// - `local.z` = North (or forward tactical axis)
    #[inline]
    pub fn ecef_to_enu(&self, ecef: DVec3) -> Vec3 {
        let delta = ecef - self.origin_ecef;
        let e = delta.dot(self.east_axis);
        let n = delta.dot(self.north_axis);
        let u = delta.dot(self.up_axis);
        Vec3::new(e as f32, u as f32, n as f32)
    }

    /// Transforms local ENU coordinates (`Vec3` in meters) back to 64-bit ECEF.
    /// where `enu.x` = East, `enu.y` = Up, `enu.z` = North.
    #[inline]
    pub fn enu_to_ecef(&self, enu: Vec3) -> DVec3 {
        self.origin_ecef
            + self.east_axis * (enu.x as f64)
            + self.north_axis * (enu.z as f64)
            + self.up_axis * (enu.y as f64)
    }

    /// Converts local ENU coordinates directly into a WGS84 Geodetic coordinate.
    #[inline]
    pub fn enu_to_geo(&self, enu: Vec3) -> Wgs84GeoCoord {
        let ecef = self.enu_to_ecef(enu);
        Wgs84GeoCoord::from_ecef(ecef)
    }

    /// Converts a WGS84 Geodetic coordinate directly into local ENU coordinates.
    #[inline]
    pub fn geo_to_enu(&self, geo: Wgs84GeoCoord) -> Vec3 {
        self.ecef_to_enu(geo.to_ecef_dvec3())
    }

    /// Evaluates local gravity vector aligned with the planetary sphere down-normal.
    #[inline]
    pub fn local_gravity_dir(&self, local_pos: Vec3) -> Vec3 {
        let world_ecef = self.enu_to_ecef(local_pos);
        // Normalized down towards Earth center in ECEF
        let down_ecef = -world_ecef.normalize();
        let e = down_ecef.dot(self.east_axis);
        let n = down_ecef.dot(self.north_axis);
        let u = down_ecef.dot(self.up_axis);
        Vec3::new(e as f32, u as f32, n as f32).normalize()
    }
}

// ============================================================================
// 2. Spherical Quadtree Tile & DEM Terrain Tile Streamer
// ============================================================================

/// Represents a planetary quadtree tile with geodetic bounds and an ECEF center anchor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SphericalQuadtreeTile {
    pub level: u8,
    pub x: u32,
    pub y: u32,
    pub min_lat_deg: f64,
    pub max_lat_deg: f64,
    pub min_lon_deg: f64,
    pub max_lon_deg: f64,
    pub center_ecef: DVec3,
}

/// Numerical validation of a tile's WGS84 bounds and stored ECEF center.
/// This does not attest the source or accuracy of terrain imagery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileAnchorError {
    InvalidLevelOrIndex,
    InvalidBounds,
    InvalidCenter,
}

impl SphericalQuadtreeTile {
    /// Constructs a tile from external metadata without accepting non-finite,
    /// out-of-range or inverted geodetic bounds.
    pub fn try_new(
        level: u8, x: u32, y: u32,
        min_lat_deg: f64, max_lat_deg: f64,
        min_lon_deg: f64, max_lon_deg: f64,
    ) -> Result<Self, TileAnchorError> {
        let count = 1_u64.checked_shl(level as u32).ok_or(TileAnchorError::InvalidLevelOrIndex)?;
        if u64::from(x) >= count || u64::from(y) >= count {
            return Err(TileAnchorError::InvalidLevelOrIndex);
        }
        if ![min_lat_deg, max_lat_deg, min_lon_deg, max_lon_deg]
            .iter().all(|value| value.is_finite())
            || !(-90.0..=90.0).contains(&min_lat_deg)
            || !(-90.0..=90.0).contains(&max_lat_deg)
            || !(-180.0..=180.0).contains(&min_lon_deg)
            || !(-180.0..=180.0).contains(&max_lon_deg)
            || min_lat_deg >= max_lat_deg || min_lon_deg >= max_lon_deg
        {
            return Err(TileAnchorError::InvalidBounds);
        }
        Ok(Self::new(level, x, y, min_lat_deg, max_lat_deg, min_lon_deg, max_lon_deg))
    }

    /// Rejects a tile whose stored center no longer matches its WGS84 bounds.
    /// The 1 mm threshold concerns numeric representation, not source survey accuracy.
    pub fn verify_anchor(&self) -> Result<(), TileAnchorError> {
        Self::try_new(self.level, self.x, self.y, self.min_lat_deg, self.max_lat_deg,
            self.min_lon_deg, self.max_lon_deg)?;
        let expected = Wgs84GeoCoord::new(
            0.5 * (self.min_lat_deg + self.max_lat_deg),
            0.5 * (self.min_lon_deg + self.max_lon_deg), 0.0,
        ).to_ecef_dvec3();
        if !self.center_ecef.is_finite() || self.center_ecef.distance(expected) > 0.001 {
            return Err(TileAnchorError::InvalidCenter);
        }
        Ok(())
    }

    pub fn new(
        level: u8,
        x: u32,
        y: u32,
        min_lat_deg: f64,
        max_lat_deg: f64,
        min_lon_deg: f64,
        max_lon_deg: f64,
    ) -> Self {
        let center_lat = 0.5 * (min_lat_deg + max_lat_deg);
        let center_lon = 0.5 * (min_lon_deg + max_lon_deg);
        let center_ecef = Wgs84GeoCoord::new(center_lat, center_lon, 0.0).to_ecef_dvec3();
        Self {
            level,
            x,
            y,
            min_lat_deg,
            max_lat_deg,
            min_lon_deg,
            max_lon_deg,
            center_ecef,
        }
    }

    ///Approximate geometric edge length of the tile in meters at the equator/latitude.
    pub fn approximate_geometric_size_meters(&self) -> f64 {
        let c1 = Wgs84GeoCoord::new(self.min_lat_deg, self.min_lon_deg, 0.0);
        let c2 = Wgs84GeoCoord::new(self.max_lat_deg, self.max_lon_deg, 0.0);
        c1.haversine_distance_meters(&c2).max(1.0)
    }

    /// Screen-Space Geometric Error (SSE) in pixels for Continuous LOD (CLOD).
    ///
    /// Formula:
    /// $$\text{SSE} = \frac{\delta \cdot H}{2 \cdot D \cdot \tan(\text{FOV} / 2)}$$
    /// where $\delta$ is geometric size / variance in meters, $H$ is vertical screen pixels,
    /// and $D$ is distance from camera to tile center.
    pub fn compute_screen_space_error_pixels(
        &self,
        camera_ecef: DVec3,
        screen_height_px: f32,
        fov_y_rad: f32,
    ) -> f32 {
        let dist = self.center_ecef.distance(camera_ecef).max(1.0);
        let geom_size = self.approximate_geometric_size_meters();
        let fov_factor = 2.0 * (fov_y_rad * 0.5).tan().max(1e-4);
        ((geom_size * screen_height_px as f64) / (dist * fov_factor as f64)) as f32
    }

    /// Computes the geomorph factor $\alpha \in [0.0, 1.0]$ for smooth vertex interpolation.
    ///
    /// - $\alpha = 0.0$: fine mesh vertices sit exactly at coarse parent interpolated positions.
    /// - $\alpha = 1.0$: fine mesh vertices are fully deployed at high-resolution true positions.
    /// - $\alpha \in (0.0, 1.0)$: vertex shader dynamically blends coarse to fine without pops.
    pub fn compute_geomorph_factor(
        &self,
        camera_ecef: DVec3,
        screen_height_px: f32,
        fov_y_rad: f32,
        split_sse_threshold: f32,
    ) -> f32 {
        let sse = self.compute_screen_space_error_pixels(camera_ecef, screen_height_px, fov_y_rad);
        let start_sse = split_sse_threshold * DEFAULT_MORPH_START_RATIO;
        if sse <= start_sse {
            0.0
        } else if sse >= split_sse_threshold {
            1.0
        } else {
            (sse - start_sse) / (split_sse_threshold - start_sse)
        }
    }

    /// Determines whether this tile should subdivide into 4 children using continuous screen-space error (SSE).
    pub fn should_subdivide_sse(
        &self,
        camera_ecef: DVec3,
        max_level: u8,
        screen_height_px: f32,
        fov_y_rad: f32,
        split_sse_threshold: f32,
    ) -> bool {
        if self.level >= max_level {
            return false;
        }
        let sse = self.compute_screen_space_error_pixels(camera_ecef, screen_height_px, fov_y_rad);
        sse >= split_sse_threshold
    }

    /// Determines whether this tile should subdivide into 4 children based on the camera's ECEF position.
    pub fn should_subdivide(&self, camera_ecef: DVec3, max_level: u8) -> bool {
        if self.level >= max_level {
            return false;
        }
        let dist = self.center_ecef.distance(camera_ecef).max(1.0);
        let tile_size = self.approximate_geometric_size_meters();
        // Subdivide when camera distance is less than 2.2x the tile diagonal size
        dist < tile_size * 2.2
    }

    /// Subdivides this tile into 4 child quadrant tiles (SW, SE, NW, NE).
    pub fn subdivide(&self) -> [SphericalQuadtreeTile; 4] {
        let next_level = self.level + 1;
        let mid_lat = 0.5 * (self.min_lat_deg + self.max_lat_deg);
        let mid_lon = 0.5 * (self.min_lon_deg + self.max_lon_deg);
        let bx = self.x * 2;
        let by = self.y * 2;

        [
            SphericalQuadtreeTile::new(
                next_level,
                bx,
                by,
                self.min_lat_deg,
                mid_lat,
                self.min_lon_deg,
                mid_lon,
            ),
            SphericalQuadtreeTile::new(
                next_level,
                bx + 1,
                by,
                self.min_lat_deg,
                mid_lat,
                mid_lon,
                self.max_lon_deg,
            ),
            SphericalQuadtreeTile::new(
                next_level,
                bx,
                by + 1,
                mid_lat,
                self.max_lat_deg,
                self.min_lon_deg,
                mid_lon,
            ),
            SphericalQuadtreeTile::new(
                next_level,
                bx + 1,
                by + 1,
                mid_lat,
                self.max_lat_deg,
                mid_lon,
                self.max_lon_deg,
            ),
        ]
    }

    /// Generates local camera-relative or origin-locked 3D heightmap collider vertices (`Vec3`)
    /// for street-level Rapier3D physics when inside `LocalGameField`.
    pub fn generate_heightmap_collider_vertices(
        &self,
        grid_resolution: usize,
        origin_ecef: DVec3,
        elevation_fn: impl Fn(f64, f64) -> f64,
    ) -> Vec<Vec3> {
        let res = grid_resolution.max(2);
        let mut vertices = Vec::with_capacity(res * res);

        for row in 0..res {
            let v = row as f64 / (res - 1) as f64;
            let lat = self.min_lat_deg + v * (self.max_lat_deg - self.min_lat_deg);
            for col in 0..res {
                let u = col as f64 / (res - 1) as f64;
                let lon = self.min_lon_deg + u * (self.max_lon_deg - self.min_lon_deg);
                let elev = elevation_fn(lat, lon);
                let point_ecef = Wgs84GeoCoord::new(lat, lon, elev).to_ecef_dvec3();
                vertices.push(ecef_to_camera_relative_f32(point_ecef, origin_ecef));
            }
        }

        vertices
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NautilusGlobeViewMode {
    /// Renders the localized slice / sector field surrounding the player/camera (sub-millimeter precision).
    SectorSlice,
    /// Renders the complete planetary globe in first-person / orbital overview perspective.
    CompleteGlobe,
}

/// Planetary quadtree LOD manager that selects visible tiles, locks the local `(0,0,0)` game field
/// origin when descending below 500m (`LocalGameField`), and generates street-level collider meshes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemTerrainTileStreamer {
    pub max_lod_level: u8,
    pub active_regime: NautilusAltitudeRegime,
    /// When `active_regime == LocalGameField`, this stores the locked 64-bit ECEF origin `(0,0,0)`
    /// of the active DEM tile center so physics colliders remain completely static and jitter-free.
    pub locked_game_field_origin_ecef: Option<DVec3>,
    pub active_leaf_tiles: Vec<SphericalQuadtreeTile>,
    /// Continuous screen-space error threshold for quadtree subdivision.
    pub sse_threshold_pixels: f32,
    /// Viewport vertical height in pixels for SSE evaluation.
    pub viewport_height_px: f32,
    /// Vertical Field-of-View in radians.
    pub fov_y_rad: f32,
    /// Smooth transition state between local game field and stratospheric regime across 450m -> 550m.
    pub ground_transition: GroundLockTransitionState,
    /// Active globe presentation mode: SectorSlice (local playable area) vs CompleteGlobe (whole planet view).
    pub view_mode: NautilusGlobeViewMode,
    /// Sector slice radius in meters when in SectorSlice mode (default 3,000m / 3km).
    pub sector_slice_radius_meters: f64,
    /// Non-blocking DEM height tile cache (`NAUTDEM1` + LRU).
    #[serde(skip)]
    pub dem_cache: dem_cache::AsyncDemTileCache,
}

impl DemTerrainTileStreamer {
    pub fn new(max_lod_level: u8) -> Self {
        Self {
            max_lod_level,
            active_regime: NautilusAltitudeRegime::OrbitalFlight,
            locked_game_field_origin_ecef: None,
            active_leaf_tiles: Vec::new(),
            sse_threshold_pixels: DEFAULT_SSE_THRESHOLD_PIXELS,
            viewport_height_px: 1080.0,
            fov_y_rad: 60.0_f32.to_radians(),
            ground_transition: compute_ground_lock_transition(KARMAN_LINE_ORBIT_METERS),
            view_mode: NautilusGlobeViewMode::SectorSlice,
            sector_slice_radius_meters: 3_500.0,
            dem_cache: dem_cache::AsyncDemTileCache::new(512),
        }
    }

    /// Sets the view mode (SectorSlice vs CompleteGlobe).
    pub fn set_view_mode(&mut self, mode: NautilusGlobeViewMode) {
        self.view_mode = mode;
    }

    /// Configures the viewport screen dimensions and FOV for continuous screen-space error calculations.
    pub fn set_viewport(&mut self, height_px: f32, fov_y_rad: f32) {
        self.viewport_height_px = height_px.max(240.0);
        self.fov_y_rad = fov_y_rad.clamp(0.1, std::f32::consts::PI - 0.1);
    }

    /// Updates the quadtree LOD hierarchy based on the camera's geodetic coordinate and locks/unlocks
    /// the local `(0,0,0)` game field origin using the continuous 450m -> 550m transition zone.
    pub fn update_for_camera(&mut self, camera_geo: Wgs84GeoCoord) {
        if !camera_geo.lat_deg.is_finite() || !(-90.0..=90.0).contains(&camera_geo.lat_deg)
            || !camera_geo.lon_deg.is_finite() || !(-180.0..=180.0).contains(&camera_geo.lon_deg)
            || !camera_geo.alt_meters.is_finite()
        {
            self.active_leaf_tiles.clear();
            self.locked_game_field_origin_ecef = None;
            return;
        }
        let camera_ecef = camera_geo.to_ecef_dvec3();
        let transition = compute_ground_lock_transition(camera_geo.alt_meters);
        let new_regime = transition.regime;

        let root_span = match self.view_mode {
            NautilusGlobeViewMode::SectorSlice => {
                // Focus on local slice around camera (e.g. 1.5 degrees ~ 160km wide region max)
                1.5
            }
            NautilusGlobeViewMode::CompleteGlobe => {
                // Cover full hemisphere / world quadrant for complete globe overview
                80.0
            }
        };

        let min_lat = (camera_geo.lat_deg - root_span).clamp(-89.9, 89.9);
        let max_lat = (camera_geo.lat_deg + root_span).clamp(-89.9, 89.9);
        let min_lon = camera_geo.lon_deg - root_span;
        let max_lon = camera_geo.lon_deg + root_span;
        let lon_spans = if min_lon < -180.0 {
            vec![(-180.0, max_lon), (min_lon + 360.0, 180.0)]
        } else if max_lon > 180.0 {
            vec![(min_lon, 180.0), (-180.0, max_lon - 360.0)]
        } else {
            vec![(min_lon, max_lon)]
        };
        let mut leaves = Vec::new();
        for (index, (west, east)) in lon_spans.into_iter().enumerate() {
            let level = if self.view_mode == NautilusGlobeViewMode::CompleteGlobe { 1 } else { 4 };
            let Ok(root_tile) = SphericalQuadtreeTile::try_new(
                level, index as u32, 0, min_lat, max_lat, west, east,
            ) else { continue };
            Self::collect_leaves_recursive_sse(
                root_tile, camera_ecef, self.max_lod_level, self.viewport_height_px,
                self.fov_y_rad, self.sse_threshold_pixels, &mut leaves,
            );
        }

        // If in SectorSlice mode, filter active tiles to only the slice within sector_slice_radius_meters
        if self.view_mode == NautilusGlobeViewMode::SectorSlice {
            let max_r = self.sector_slice_radius_meters;
            leaves.retain(|tile| {
                let dist = tile.center_ecef.distance(camera_ecef);
                dist <= max_r + tile.approximate_geometric_size_meters() * 0.75
            });
        }

        // Lock or unlock the local (0,0,0) origin using the continuous 450m-550m transition boundary
        if new_regime == NautilusAltitudeRegime::LocalGameField {
            if self.locked_game_field_origin_ecef.is_none() {
                // Find the closest leaf tile center to lock as the static local origin
                let closest_center = leaves
                    .iter()
                    .min_by(|a, b| {
                        let da = a.center_ecef.distance_squared(camera_ecef);
                        let db = b.center_ecef.distance_squared(camera_ecef);
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|t| t.center_ecef)
                    .unwrap_or(camera_ecef);
                self.locked_game_field_origin_ecef = Some(closest_center);
            }
        } else if camera_geo.alt_meters >= GAME_FIELD_TRANSITION_HIGH_METERS {
            // Only completely release the locked origin once past the high threshold (550m)
            self.locked_game_field_origin_ecef = None;
        }

        self.active_regime = new_regime;
        self.ground_transition = transition;
        self.active_leaf_tiles = leaves;
        self.dem_cache.advance_tick();
        let cache_budget = self.dem_cache.max_cached_tiles;
        for tile in self.active_leaf_tiles.iter().take(cache_budget) {
            self.dem_cache.touch_or_queue(dem_cache::DemTileKey {
                level: tile.level,
                x: tile.x,
                y: tile.y,
            });
        }
    }

    fn collect_leaves_recursive_sse(
        tile: SphericalQuadtreeTile,
        camera_ecef: DVec3,
        max_level: u8,
        viewport_height_px: f32,
        fov_y_rad: f32,
        split_sse_threshold: f32,
        out_leaves: &mut Vec<SphericalQuadtreeTile>,
    ) {
        if tile.should_subdivide_sse(camera_ecef, max_level, viewport_height_px, fov_y_rad, split_sse_threshold) {
            for child in tile.subdivide() {
                Self::collect_leaves_recursive_sse(
                    child,
                    camera_ecef,
                    max_level,
                    viewport_height_px,
                    fov_y_rad,
                    split_sse_threshold,
                    out_leaves,
                );
            }
        } else {
            out_leaves.push(tile);
        }
    }
}

// ============================================================================
// 3. Orbital Catmull-Rom Spline & Spaceship Ascent Controller
// ============================================================================

/// Evaluates smooth C1-continuous 64-bit ECEF Catmull-Rom trajectories for spacecraft
/// ascending to orbit or tracking SpaceX TLE orbital state vectors.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrbitalCatmullRomSpline {
    pub control_points_ecef: Vec<DVec3>,
}

impl OrbitalCatmullRomSpline {
    pub fn new(control_points_ecef: Vec<DVec3>) -> Self {
        Self {
            control_points_ecef,
        }
    }

    /// Evaluates the 64-bit ECEF position along the spline for normalized parameter `t` in `[0.0, 1.0]`.
    pub fn evaluate_ecef(&self, t: f64) -> DVec3 {
        let n = self.control_points_ecef.len();
        if n == 0 {
            return DVec3::ZERO;
        }
        if n == 1 {
            return self.control_points_ecef[0];
        }

        let t_clamped = t.clamp(0.0, 1.0);
        let segments = (n - 1) as f64;
        let scaled = t_clamped * segments;
        let idx = (scaled.floor() as usize).min(n - 2);
        let local_t = scaled - idx as f64;

        let p0 = if idx == 0 {
            self.control_points_ecef[0]
        } else {
            self.control_points_ecef[idx - 1]
        };
        let p1 = self.control_points_ecef[idx];
        let p2 = self.control_points_ecef[idx + 1];
        let p3 = if idx + 2 < n {
            self.control_points_ecef[idx + 2]
        } else {
            self.control_points_ecef[n - 1]
        };

        let t2 = local_t * local_t;
        let t3 = t2 * local_t;

        0.5 * ((2.0 * p1)
            + (-p0 + p2) * local_t
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
    }
}

/// Atmospheric optical depth and scattering factors from sea level (0m) to the 80km+ Karman line.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AtmosphericScatteringState {
    pub altitude_meters: f64,
    /// Rayleigh molecular scattering optical depth factor (`1.0` at sea level -> `0.0` at Karman line).
    pub rayleigh_optical_depth: f32,
    /// Mie aerosol scattering optical depth factor (`1.0` at sea level -> `0.0` in upper troposphere/stratosphere).
    pub mie_optical_depth: f32,
    /// Normalized space blackness blend factor (`0.0` at surface -> `1.0` at >= 80km Karman line).
    pub space_transmittance_blend: f32,
}

/// Controls spacecraft ascent from a terrestrial launchpad through the stratosphere into orbital flight.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceshipAscentController {
    pub trajectory_spline: OrbitalCatmullRomSpline,
}

impl SpaceshipAscentController {
    pub const RAYLEIGH_SCALE_HEIGHT_METERS: f64 = 8_500.0;
    pub const MIE_SCALE_HEIGHT_METERS: f64 = 1_200.0;

    pub fn new(trajectory_spline: OrbitalCatmullRomSpline) -> Self {
        Self { trajectory_spline }
    }

    /// Computes Rayleigh and Mie atmospheric optical depth attenuation from 0m to 80km+ Karman line.
    pub fn compute_atmospheric_scattering(altitude_meters: f64) -> AtmosphericScatteringState {
        let clamped_alt = altitude_meters.max(0.0);

        if clamped_alt >= KARMAN_LINE_ORBIT_METERS {
            return AtmosphericScatteringState {
                altitude_meters: clamped_alt,
                rayleigh_optical_depth: 0.0,
                mie_optical_depth: 0.0,
                space_transmittance_blend: 1.0,
            };
        }

        // Exponential barometric scale-height attenuation with smooth cutoff at Karman line
        let karman_fade = (1.0 - (clamped_alt / KARMAN_LINE_ORBIT_METERS)).clamp(0.0, 1.0);
        let rayleigh = ((-clamped_alt / Self::RAYLEIGH_SCALE_HEIGHT_METERS).exp() * karman_fade) as f32;
        let mie = ((-clamped_alt / Self::MIE_SCALE_HEIGHT_METERS).exp() * karman_fade) as f32;
        let space_blend = (1.0 - rayleigh).clamp(0.0, 1.0);

        AtmosphericScatteringState {
            altitude_meters: clamped_alt,
            rayleigh_optical_depth: rayleigh,
            mie_optical_depth: mie,
            space_transmittance_blend: space_blend,
        }
    }

    /// Samples the spacecraft's 64-bit ECEF position and atmospheric state at normalized ascent progress `t` in `[0.0, 1.0]`.
    pub fn sample_ascent_state(&self, t: f64) -> (DVec3, AtmosphericScatteringState, NautilusAltitudeRegime) {
        let pos_ecef = self.trajectory_spline.evaluate_ecef(t);
        let altitude = Wgs84GeoCoord::from_ecef(pos_ecef).alt_meters;
        let scattering = Self::compute_atmospheric_scattering(altitude);
        let regime = classify_altitude_regime(altitude);
        (pos_ecef, scattering, regime)
    }

    /// Samples an out-and-back preview along the same Earth-anchored trajectory.
    /// Progress 0 and 1 are the home pad. At 0.5 the preview eases through its turnaround.
    pub fn sample_round_trip_state(
        &self,
        progress: f64,
    ) -> (DVec3, AtmosphericScatteringState, NautilusAltitudeRegime) {
        let phase = progress.clamp(0.0, 1.0) * std::f64::consts::TAU;
        self.sample_ascent_state((1.0 - phase.cos()) * 0.5)
    }
}

// ============================================================================
// 4. Tactical Route Spline & Real-World Navigation Hand-Off
// ============================================================================

/// Generates 3D in-engine spline waypoints across DEM terrain for in-game vehicles,
/// paired with Google Maps Turn-by-Turn and Street View Embed URLs for real-world couriers & mobile mechanics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacticalRouteSpline {
    pub waypoints_geo: Vec<Wgs84GeoCoord>,
}

impl TacticalRouteSpline {
    pub fn new(waypoints_geo: Vec<Wgs84GeoCoord>) -> Self {
        Self { waypoints_geo }
    }

    /// Generates smooth 3D camera-relative (`f32`) Catmull-Rom waypoints across the DEM terrain
    /// for rendering A-to-B tactical navigation ribbons in the 3D viewport.
    pub fn generate_camera_relative_ribbon_points(
        &self,
        subdivisions_per_segment: usize,
        camera_origin_ecef: DVec3,
    ) -> Vec<Vec3> {
        if self.waypoints_geo.is_empty() {
            return Vec::new();
        }
        let ecef_points: Vec<DVec3> = self
            .waypoints_geo
            .iter()
            .map(|w| w.to_ecef_dvec3())
            .collect();
        let spline = OrbitalCatmullRomSpline::new(ecef_points);

        let total_samples = (self.waypoints_geo.len().saturating_sub(1)
            * subdivisions_per_segment.max(1))
        .max(1);
        let mut out = Vec::with_capacity(total_samples + 1);

        for i in 0..=total_samples {
            let t = i as f64 / total_samples as f64;
            let pt_ecef = spline.evaluate_ecef(t);
            out.push(ecef_to_camera_relative_f32(pt_ecef, camera_origin_ecef));
        }

        out
    }

    /// Returns the Google Maps Turn-by-Turn URL for the final destination of this tactical route.
    pub fn destination_google_maps_url(&self) -> Option<String> {
        self.waypoints_geo
            .last()
            .map(|dest| build_google_maps_turn_by_turn_url(dest.lat_deg, dest.lon_deg))
    }

    /// Returns the Google Maps Street View Embed iframe URL for the final destination.
    pub fn destination_streetview_embed_url(&self, heading_deg: f32, pitch_deg: f32) -> Option<String> {
        self.waypoints_geo.last().map(|dest| {
            build_google_maps_streetview_embed_url(dest.lat_deg, dest.lon_deg, heading_deg, pitch_deg)
        })
    }
}

// ============================================================================
// 5. 3D Tiles & Real-Earth Asset Streaming Pipeline (OGC 3D Tiles / GTA-style on-demand)
// ============================================================================

/// Refine strategy for OGC 3D Tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile3dRefineStrategy {
    /// Replaces parent tile geometry with children when subdivided.
    Replace,
    /// Adds child tile geometry on top of parent geometry.
    Add,
}

/// Bounding volume type for 3D Tiles hierarchy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Tile3dBoundingVolume {
    /// Bounding box defined by 12 floats: center [0..3], x-half-axis [3..6], y-half-axis [6..9], z-half-axis [9..12] in ECEF meters.
    Box([f64; 12]),
    /// Bounding sphere: center [0..3] in ECEF meters, radius [3] in meters.
    Sphere([f64; 4]),
    /// Bounding region in WGS84: [west_rad, south_rad, east_rad, north_rad, min_height_m, max_height_m].
    Region([f64; 6]),
}

impl Tile3dBoundingVolume {
    /// Checks finite WGS84/ECEF metadata before a tile enters the draw set.
    /// This is numerical validation, not a source signature or terrain survey.
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Box(values) => values.iter().all(|value| value.is_finite()),
            Self::Sphere(values) => values.iter().all(|value| value.is_finite()) && values[3] > 0.0,
            Self::Region(values) => values.iter().all(|value| value.is_finite())
                && values[0].abs() <= std::f64::consts::PI
                && values[2].abs() <= std::f64::consts::PI
                && values[1] >= -std::f64::consts::FRAC_PI_2
                && values[3] <= std::f64::consts::FRAC_PI_2
                && values[1] <= values[3]
                && values[4] <= values[5],
        }
    }

    /// Returns the center coordinate in 64-bit ECEF space.
    pub fn center_ecef(&self) -> DVec3 {
        match self {
            Self::Box(b) => DVec3::new(b[0], b[1], b[2]),
            Self::Sphere(s) => DVec3::new(s[0], s[1], s[2]),
            Self::Region(r) => {
                let mid_lon = (r[0] + r[2]) * 0.5;
                let mid_lat = (r[1] + r[3]) * 0.5;
                let mid_alt = (r[4] + r[5]) * 0.5;
                Wgs84GeoCoord::new(mid_lat.to_degrees(), mid_lon.to_degrees(), mid_alt).to_ecef_dvec3()
            }
        }
    }

    /// Computes the approximate radius/bounding extent in meters.
    pub fn bounding_radius_meters(&self) -> f64 {
        match self {
            Self::Box(b) => {
                let ax = DVec3::new(b[3], b[4], b[5]).length();
                let ay = DVec3::new(b[6], b[7], b[8]).length();
                let az = DVec3::new(b[9], b[10], b[11]).length();
                (ax * ax + ay * ay + az * az).sqrt()
            }
            Self::Sphere(s) => s[3].max(1.0),
            Self::Region(r) => {
                let p_min = Wgs84GeoCoord::new(r[1].to_degrees(), r[0].to_degrees(), r[4]).to_ecef_dvec3();
                let p_max = Wgs84GeoCoord::new(r[3].to_degrees(), r[2].to_degrees(), r[5]).to_ecef_dvec3();
                0.5 * p_min.distance(p_max).max(1.0)
            }
        }
    }
}

/// A node in the OGC 3D Tiles / Google Photorealistic 3D Tiles spatial tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tile3dNode {
    pub id: String,
    pub bounding_volume: Tile3dBoundingVolume,
    /// Geometric error in meters at this hierarchical level.
    pub geometric_error: f64,
    pub refine: Tile3dRefineStrategy,
    /// URI of the tile payload (e.g. glTF/GLB or b3dm), relative or absolute.
    pub content_uri: Option<String>,
    /// Children nodes in the spatial tree.
    pub children: Vec<Tile3dNode>,
}

impl Tile3dNode {
    /// Computes continuous screen space error in pixels for this 3D tile node.
    pub fn compute_screen_space_error_pixels(
        &self,
        camera_ecef: DVec3,
        viewport_height_px: f32,
        fov_y_rad: f32,
    ) -> f32 {
        let center = self.bounding_volume.center_ecef();
        let dist = center.distance(camera_ecef).max(1.0);
        let sse = (self.geometric_error * viewport_height_px as f64)
            / (dist * 2.0 * (0.5 * fov_y_rad as f64).tan());
        sse as f32
    }
}

/// GTA-style on-demand streamable asset placement anchor on real Earth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamableAssetPlacement {
    pub asset_id: String,
    pub geo_location: Wgs84GeoCoord,
    pub heading_deg: f32,
    pub scale: f32,
    /// Bounding radius in meters for streaming distance checks.
    pub bounding_radius_m: f32,
    /// glTF/GLB binary content URI.
    pub glb_uri: String,
    /// Optional 3D Gaussian Splat URI for totems, fuel crystals, and high-fidelity props.
    pub splat_uri: Option<String>,
    /// Memory footprint estimate in bytes for cache eviction budgeting.
    pub byte_size: usize,
}

impl StreamableAssetPlacement {
    pub fn ecef_position(&self) -> DVec3 {
        self.geo_location.to_ecef_dvec3()
    }
}

/// Spatial database & tile streamer for Google 3D Tiles and GTA-style on-demand asset loading.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealEarthAssetTileStreamer {
    /// Maximum memory budget in bytes for streamed 3D assets (e.g. 128 MB).
    pub memory_budget_bytes: usize,
    /// Current approximate memory consumption.
    pub current_memory_bytes: usize,
    /// Streaming radius around camera in meters (expands dynamically with camera speed).
    pub streaming_radius_meters: f64,
    /// Screen-space error threshold for 3D Tiles subdivision.
    pub sse_threshold_pixels: f32,
    /// Registered static/dynamic asset placements indexed across the globe.
    pub asset_database: Vec<StreamableAssetPlacement>,
    /// Set of asset IDs currently loaded in active streaming memory.
    pub loaded_asset_ids: Vec<String>,
    /// Selected 3D Tile content URIs for rendering this frame.
    pub selected_tile_uris: Vec<String>,
}

impl RealEarthAssetTileStreamer {
    pub fn new(memory_budget_bytes: usize, base_streaming_radius_m: f64) -> Self {
        Self {
            memory_budget_bytes,
            current_memory_bytes: 0,
            streaming_radius_meters: base_streaming_radius_m,
            sse_threshold_pixels: DEFAULT_SSE_THRESHOLD_PIXELS,
            asset_database: Vec::new(),
            loaded_asset_ids: Vec::new(),
            selected_tile_uris: Vec::new(),
        }
    }

    /// Registers a real-world streamable asset into the spatial catalog.
    pub fn register_asset(&mut self, asset: StreamableAssetPlacement) {
        self.asset_database.push(asset);
    }

    /// Evaluates 3D Tiles hierarchy and on-demand assets against camera state,
    /// updating the loaded working set within the specified memory budget.
    pub fn update(
        &mut self,
        camera_geo: Wgs84GeoCoord,
        camera_speed_mps: f64,
        viewport_height_px: f32,
        fov_y_rad: f32,
        tileset_root: Option<&Tile3dNode>,
    ) {
        if !camera_geo.lat_deg.is_finite() || !(-90.0..=90.0).contains(&camera_geo.lat_deg)
            || !camera_geo.lon_deg.is_finite() || !(-180.0..=180.0).contains(&camera_geo.lon_deg)
            || !camera_geo.alt_meters.is_finite() || !camera_speed_mps.is_finite()
            || !viewport_height_px.is_finite() || viewport_height_px <= 0.0
            || !fov_y_rad.is_finite() || fov_y_rad <= 0.0
        {
            self.selected_tile_uris.clear();
            self.loaded_asset_ids.clear();
            self.current_memory_bytes = 0;
            return;
        }
        let camera_ecef = camera_geo.to_ecef_dvec3();
        // Dynamic streaming radius: expands with camera speed (e.g. mach jet vs walking avatar)
        let dynamic_radius = (self.streaming_radius_meters + camera_speed_mps * 3.0).max(100.0);

        // 1. Traverse 3D Tiles tree if provided
        self.selected_tile_uris.clear();
        if let Some(root) = tileset_root {
            Self::traverse_3d_tile(
                root,
                camera_ecef,
                viewport_height_px,
                fov_y_rad,
                self.sse_threshold_pixels,
                &mut self.selected_tile_uris,
            );
        }

        // 2. Stream GTA-style on-demand assets by distance and priority
        let mut candidates: Vec<(f64, &StreamableAssetPlacement)> = self
            .asset_database
            .iter()
            .map(|a| {
                let dist = a.ecef_position().distance(camera_ecef);
                (dist, a)
            })
            .filter(|(dist, a)| *dist <= dynamic_radius + a.bounding_radius_m as f64)
            .collect();

        // Sort closest first (GTA-style priority streaming)
        candidates.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        let mut next_loaded = Vec::new();
        let mut allocated_bytes = 0;

        for (_dist, asset) in candidates {
            if allocated_bytes + asset.byte_size <= self.memory_budget_bytes {
                allocated_bytes += asset.byte_size;
                next_loaded.push(asset.asset_id.clone());
            } else {
                // Reached memory budget ceiling, evict farther assets
                break;
            }
        }

        self.current_memory_bytes = allocated_bytes;
        self.loaded_asset_ids = next_loaded;
    }

    fn traverse_3d_tile(
        node: &Tile3dNode,
        camera_ecef: DVec3,
        viewport_height_px: f32,
        fov_y_rad: f32,
        sse_threshold: f32,
        out_uris: &mut Vec<String>,
    ) {
        if !node.bounding_volume.is_valid()
            || !node.geometric_error.is_finite() || node.geometric_error < 0.0
        {
            return;
        }
        let sse = node.compute_screen_space_error_pixels(camera_ecef, viewport_height_px, fov_y_rad);
        if sse > sse_threshold && !node.children.is_empty() {
            // Subdivide to higher LOD children
            for child in &node.children {
                Self::traverse_3d_tile(
                    child,
                    camera_ecef,
                    viewport_height_px,
                    fov_y_rad,
                    sse_threshold,
                    out_uris,
                );
            }
        } else {
            // Leaf or sufficient LOD level reached
            if let Some(ref uri) = node.content_uri {
                out_uris.push(uri.clone());
            }
        }
    }
}

// ============================================================================
// 5b. Google Photorealistic 3D Tiles, Elevation Sampling & Spatial Overlays
// ============================================================================

/// Google Photorealistic 3D Tiles (Map Tiles API) session and endpoint provider.
///
/// OGC 3D Tiles natively represent planetary geometry and bounding volumes in
/// WGS84 ECEF (EPSG:4978), aligning directly with Nautilus's camera-relative coordinate pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photorealistic3DTilesEndpoint {
    pub session_key: String,
    pub root_tileset_url: String,
}

impl Photorealistic3DTilesEndpoint {
    /// Creates a 3D Tiles endpoint for Google Map Tiles API.
    pub fn new_google_maps_api(api_key: &str) -> Self {
        Self {
            session_key: api_key.to_string(),
            root_tileset_url: format!(
                "https://tile.googleapis.com/v1/3dtiles/root.json?key={}",
                api_key
            ),
        }
    }

    /// Appends the session key to a child tile or glTF content URI.
    pub fn format_tile_content_url(&self, content_uri: &str) -> String {
        if content_uri.contains("key=") {
            content_uri.to_string()
        } else if content_uri.contains('?') {
            format!("{}&key={}", content_uri, self.session_key)
        } else {
            format!("{}?key={}", content_uri, self.session_key)
        }
    }
}

/// Elevation sampling provider configuration (e.g. Copernicus DEM, SRTM, or Google Elevation API).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ElevationProviderSource {
    /// Local or self-hosted raster DEM (e.g. GeoTIFF / Copernicus GLO-30).
    LocalRasterDem { dataset_path: String },
    /// Remote Google Maps Elevation API.
    GoogleElevationApi { api_key: String },
    /// Analytical / procedural fallback function (e.g. for testing or synthetic terrain).
    SyntheticTestSurface,
}

/// Elevation query helper that constructs API URLs or samples elevation points.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElevationSampler {
    pub source: ElevationProviderSource,
}

impl ElevationSampler {
    pub fn new(source: ElevationProviderSource) -> Self {
        Self { source }
    }

    /// Constructs the Google Maps Elevation API URL for a batch of coordinates.
    pub fn build_google_elevation_batch_url(&self, coords: &[Wgs84GeoCoord]) -> Option<String> {
        match &self.source {
            ElevationProviderSource::GoogleElevationApi { api_key } => {
                if coords.is_empty() {
                    return None;
                }
                let locations = coords
                    .iter()
                    .map(|c| format!("{:.6},{:.6}", c.lat_deg, c.lon_deg))
                    .collect::<Vec<_>>()
                    .join("|");
                Some(format!(
                    "https://maps.googleapis.com/maps/api/elevation/json?locations={}&key={}",
                    locations, api_key
                ))
            }
            _ => None,
        }
    }

    /// Evaluates sample elevation in meters.
    pub fn sample_elevation_meters(&self, lat_deg: f64, lon_deg: f64) -> f64 {
        match &self.source {
            ElevationProviderSource::SyntheticTestSurface => {
                // Gentle deterministic undulation around sea level
                (lat_deg * 0.1).sin() * 20.0 + (lon_deg * 0.1).cos() * 15.0
            }
            _ => 0.0,
        }
    }
}

/// Kind of spatial overlay hosted on the Nautilus digital twin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpatialOverlayKind {
    /// 3D Gaussian Splat scan (.ply / .splat) representing a real-world storefront or artifact.
    GaussianSplat { asset_uri: String },
    /// Imagined / synthetic interactive space (e.g., game arena, cyberpunk overlay, or Genie 3 world zone).
    ImaginedWorldModelZone {
        zone_name: String,
        prompt_seed: u64,
        simulation_tags: Vec<String>,
    },
    /// Custom 3D mesh (glTF / GLB).
    GltfMesh { mesh_uri: String },
    /// Physical Club / Business Node Building with modular rooms and exterior video billboards.
    ClubBuildingNode(ClubBuildingOverlay),
    /// 1-to-1 Real Site Grounded Digital Twin (e.g. warehouse virtual arcade, park arena).
    RealSiteGroundedVenue(RealSiteVenueOverlay),
    /// Ported or user-created Stadium Battle Arena using network assets for in-world combat simulations.
    StadiumBattleArena(StadiumArenaOverlay),
}

/// Physical-to-virtual 1-to-1 grounded venue (warehouse, municipal park, sports arena)
/// supporting live VR player gameplay and public globe spectator broadcasting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealSiteVenueOverlay {
    pub venue_id: String,
    pub name: String,
    pub venue_type: RealSiteVenueType,
    /// Bounding box dimensions (width_x, depth_y, height_z) in meters along local ENU axes.
    pub playspace_bounds_m: Vec3,
    /// Whether an active VR session in HeavenlyBound is currently broadcasting from this site.
    pub is_broadcasting: bool,
    /// Callsign of the active broadcaster (e.g. "Jules Vance").
    pub broadcaster_callsign: Option<String>,
    /// Live 3D WebTransport / LL-HLS stream URI for spectators.
    pub spectator_stream_uri: Option<String>,
    /// Sabine RT60 acoustic profile tagged for the physical environment.
    pub acoustic_profile_name: String,
}

impl RealSiteVenueOverlay {
    /// Returns true if a local ENU player position `(x_east, y_up, z_north)` is within the physical playspace bounds.
    pub fn contains_local_enu_pos(&self, local_enu: Vec3) -> bool {
        let half_x = self.playspace_bounds_m.x * 0.5;
        let half_z = self.playspace_bounds_m.y * 0.5;
        let max_y = self.playspace_bounds_m.z.max(1.0);
        local_enu.x.abs() <= half_x
            && local_enu.z.abs() <= half_z
            && local_enu.y >= -0.5
            && local_enu.y <= max_y
    }
}

/// Type of 1-to-1 physical venue mapped into the digital twin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RealSiteVenueType {
    /// Warehouse converted into a 1:1 room-scale virtual arcade.
    WarehouseArcade,
    /// Public municipal park or open field converted into a tactical outdoor arena.
    MunicipalParkArena,
    /// Indoor sports arena or stadium.
    SportsStadium,
    /// Physical commercial storefront or showroom.
    RetailShowroom,
}

/// Battle game mode rules simulated inside an anchored Stadium Arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StadiumBattleMode {
    /// Command & Conquer Base Construction + dynamic frontline sector push.
    TacticalFrontlinePush,
    /// 5-Phase collapsing Karman Vortex ring battle royale and supply extraction.
    KarmanBattleRoyale,
    /// Armored vehicle & combat drone vehicular warfare.
    VehicularArmoredCombat,
    /// Asymmetric Boss raid against Primordial Elemental Titans.
    ElementalTitanRaid,
}

/// An authorized network asset descriptor ingested into the stadium simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StadiumNetworkAsset {
    pub asset_id: String,
    pub name: String,
    /// ChaCha20-Poly1305 encrypted `.nautpak` container URI or GPU meshlet bundle.
    pub nautpak_uri: String,
    /// Unit category: Mech, HeavyTank, CombatDrone, ObeliskTurret, etc.
    pub unit_class: String,
    /// Creator or Club DID owning/signing the asset.
    pub creator_did: String,
    /// Required Proof-of-Health / hardware capability score (0.0 to 1.0) to simulate/render.
    pub min_poh_score: f32,
}

/// Ported or user-created Stadium Battle Arena anchored onto the Nautilus planetary digital twin.
///
/// Players outside see the grand colosseum facade and exterior jumbotrons. When stepping
/// into the `inner_pitch_radius_m`, the stadium instance runs competitive tactical battles
/// using verified network assets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StadiumArenaOverlay {
    pub stadium_id: String,
    pub name: String,
    pub creator_club_did: String,
    pub battle_mode: StadiumBattleMode,
    /// Radius of the active combat pitch (meters) where game simulation ticks.
    pub inner_pitch_radius_m: f32,
    /// Outer colosseum boundary radius (meters) including grandstands and concourse.
    pub outer_colosseum_radius_m: f32,
    /// Exterior colosseum architectural shell (.glb / meshlet DAG URI).
    pub stadium_mesh_uri: String,
    /// Jumbotrons and exterior billboards showing match scores and live video feeds.
    pub jumbotrons: Vec<ExteriorVideoBillboard>,
    /// Authorized network assets (mechs, tanks, turrets, weapons) usable inside this stadium.
    pub allowed_network_assets: Vec<StadiumNetworkAsset>,
    /// Live match spectator broadcast URI (WebTransport / LL-HLS) if a game is currently running.
    pub spectator_stream_uri: Option<String>,
    /// Number of active combatants currently inside the arena.
    pub active_combatant_count: u32,
    /// Maximum simultaneous players/drones supported by this stadium's tick budget.
    pub max_capacity: u32,
}

impl StadiumArenaOverlay {
    /// Checks whether an ENU offset position (meters) is inside the combat pitch.
    pub fn is_in_combat_pitch(&self, local_enu: Vec3) -> bool {
        let horizontal_dist_sq = local_enu.x * local_enu.x + local_enu.z * local_enu.z;
        horizontal_dist_sq <= (self.inner_pitch_radius_m * self.inner_pitch_radius_m)
            && local_enu.y >= -5.0
            && local_enu.y <= 250.0
    }

    /// Checks whether an ENU offset position is within the overall stadium perimeter.
    pub fn is_in_colosseum_perimeter(&self, local_enu: Vec3) -> bool {
        let horizontal_dist_sq = local_enu.x * local_enu.x + local_enu.z * local_enu.z;
        horizontal_dist_sq <= (self.outer_colosseum_radius_m * self.outer_colosseum_radius_m)
            && local_enu.y >= -10.0
            && local_enu.y <= 350.0
    }
}

/// Feature room type inside a Club / Business Node Building.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BuildingRoomType {
    /// Radio broadcast studio & DJ booth (with Sabine RT60 studio acoustics & live mic booth).
    RadioBroadcastBooth {
        frequency_hz: f32,
        active_daughter: String,
        operator_did: Option<String>,
        is_operator_live: bool,
    },
    /// Sovereign Cinema Theater viewing hall & linear screening room (`:8085/tr7n7t7`).
    CinemaTheaterHall {
        cinema_endpoint_url: String,
        embed_endpoint_url: String,
        active_title: String,
        active_slot: String,
        screen_size_m: [f32; 2],
        seating_capacity: u32,
        is_screening_live: bool,
    },
    /// Interactive 3D storefront & task marketplace.
    StorefrontMarketplace {
        catalog_id: String,
        totem_asset_uri: String,
        interaction_radius_m: f32,
    },
    /// Club Home Node private vault & Proof-of-Health Canary enclave.
    HomeNodeVault {
        node_did: String,
        encrypted_vault_id: String,
        disclosure_policy_sector: String,
    },
    /// Social member lounge & Spatial audio gathering hall.
    MemberLounge {
        max_occupants: u32,
        requires_graduation: bool,
    },
}

/// A distinct interior room positioned relative to the building's local origin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildingInteriorRoom {
    pub room_id: String,
    pub name: String,
    pub room_type: BuildingRoomType,
    /// Local East-North-Up offset (meters) relative to the building's geodetic anchor.
    pub local_offset_enu: Vec3,
    /// Room volume (width, depth, height) in meters for Sabine RT60 acoustic simulation.
    pub dimensions_m: Vec3,
    /// Sabine material absorption coefficient.
    pub acoustic_absorption_alpha: f32,
}

/// Exterior urban video billboard / jumbotron mounted on the building facade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExteriorVideoBillboard {
    pub billboard_id: String,
    /// Local ENU offset (meters) where the billboard quad is mounted on the exterior facade.
    pub local_offset_enu: Vec3,
    /// Surface normal direction pointing away from the wall.
    pub normal_dir: Vec3,
    /// Screen dimensions in meters (width, height).
    pub screen_size_m: [f32; 2],
    /// Current video feed stream URI (HLS / WebRTC / RTMP / MP4 texture stream).
    pub video_stream_uri: String,
    /// Active headline ticker text displayed below the billboard feed.
    pub news_ticker_headline: String,
    /// Emissive brightness multiplier for cyberpunk night-time glow.
    pub emissive_lumens: f32,
}

/// High-level spatial architecture for a Club / Business Node Building in Nautilus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClubBuildingOverlay {
    pub club_did: String,
    pub club_name: String,
    pub exterior_mesh_uri: String,
    pub interior_rooms: Vec<BuildingInteriorRoom>,
    pub exterior_billboards: Vec<ExteriorVideoBillboard>,
}

/// A spatial overlay anchored to an authoritative real-world WGS84 / ECEF position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnchoredSpatialOverlay {
    pub overlay_id: String,
    pub anchor_geo: Wgs84GeoCoord,
    pub anchor_ecef: DVec3,
    pub overlay_kind: SpatialOverlayKind,
    /// Bounding radius in meters where this overlay is active/interactable.
    pub active_radius_m: f32,
}

impl AnchoredSpatialOverlay {
    /// Public staging anchor for the first shared Lite and HeavenlyBound venue.
    pub fn warehouse_training_venue() -> Self {
        Self::new(
            "overlay_wh_01",
            Wgs84GeoCoord::new(35.653, 139.753, 12.0),
            SpatialOverlayKind::RealSiteGroundedVenue(RealSiteVenueOverlay {
                venue_id: "venue_wh_01".into(),
                name: "Sector-7 Old Iron Warehouse Arcade".into(),
                venue_type: RealSiteVenueType::WarehouseArcade,
                playspace_bounds_m: Vec3::new(40.0, 60.0, 12.0),
                is_broadcasting: false,
                broadcaster_callsign: None,
                spectator_stream_uri: None,
                acoustic_profile_name: "Industrial Warehouse (Sabine RT60 1.45s)".into(),
            }),
            120.0,
        )
    }

    /// Atlantis Home Node Fortress Club overlay housing both the 24/7 Radio Booth and Sovereign Cinema Theater Hall.
    pub fn atlantis_cinema_theater_overlay() -> Self {
        Self::new(
            "overlay_atlantis_cinema_01",
            ATLANTIS_HOME,
            SpatialOverlayKind::ClubBuildingNode(ClubBuildingOverlay {
                club_did: "did:atlantis:tr7n7t7-fortress".into(),
                club_name: "Atlantis Home Node Fortress (Radio & Cinema)".into(),
                exterior_mesh_uri: "nautpak://atlantis/fortress_sanctum.nautpak".into(),
                interior_rooms: vec![
                    BuildingInteriorRoom {
                        room_id: "room_radio_booth".into(),
                        name: "Seven Daughters 24/7 Siren Radio Booth".into(),
                        room_type: BuildingRoomType::RadioBroadcastBooth {
                            frequency_hz: 432.0,
                            active_daughter: "Maia".into(),
                            operator_did: None,
                            is_operator_live: true,
                        },
                        local_offset_enu: Vec3::new(-9.5, 0.0, -14.3),
                        dimensions_m: Vec3::new(5.2, 4.0, 3.6),
                        acoustic_absorption_alpha: 0.28,
                    },
                    BuildingInteriorRoom {
                        room_id: "room_cinema_theater".into(),
                        name: "tr7n7t7 Sovereign Cinema Viewing Area".into(),
                        room_type: BuildingRoomType::CinemaTheaterHall {
                            cinema_endpoint_url: "http://127.0.0.1:8085/tr7n7t7".into(),
                            embed_endpoint_url: "http://127.0.0.1:8085/tr7n7t7/embed".into(),
                            active_title: "Flubber (1997)".into(),
                            active_slot: "NOW PLAYING".into(),
                            screen_size_m: [6.4, 3.6],
                            seating_capacity: 24,
                            is_screening_live: true,
                        },
                        local_offset_enu: Vec3::new(9.0, 0.0, -39.5),
                        dimensions_m: Vec3::new(9.5, 8.0, 4.4),
                        acoustic_absorption_alpha: 0.34,
                    },
                ],
                exterior_billboards: vec![ExteriorVideoBillboard {
                    billboard_id: "cinema_theater_marquee".into(),
                    local_offset_enu: Vec3::new(9.0, 2.25, -43.35),
                    normal_dir: Vec3::new(0.0, 0.0, 1.0),
                    screen_size_m: [6.4, 3.6],
                    video_stream_uri: "http://127.0.0.1:8085/tr7n7t7/embed".into(),
                    news_ticker_headline: "TR7N7T7 SOVEREIGN CINEMA • NOW PLAYING: FLUBBER (1997)".into(),
                    emissive_lumens: 1200.0,
                }],
            }),
            150.0,
        )
    }

    pub fn new(
        overlay_id: impl Into<String>,
        anchor_geo: Wgs84GeoCoord,
        overlay_kind: SpatialOverlayKind,
        active_radius_m: f32,
    ) -> Self {
        let anchor_ecef = anchor_geo.to_ecef_dvec3();
        Self {
            overlay_id: overlay_id.into(),
            anchor_geo,
            anchor_ecef,
            overlay_kind,
            active_radius_m,
        }
    }

    /// Computes the camera-relative position vector (`Vec3`) in local rendering coordinates.
    pub fn camera_relative_offset(&self, camera_ecef: DVec3) -> Vec3 {
        ecef_to_camera_relative_f32(self.anchor_ecef, camera_ecef)
    }

    /// Checks if a camera or player at `camera_ecef` is within this overlay's active zone.
    pub fn is_camera_in_range(&self, camera_ecef: DVec3) -> bool {
        let dist = self.anchor_ecef.distance(camera_ecef);
        dist <= self.active_radius_m as f64
    }

    /// Returns the `LocalTangentFrame` (ENU) anchored at this overlay's geodetic origin.
    pub fn tangent_frame(&self) -> LocalTangentFrame {
        LocalTangentFrame::new(self.anchor_geo)
    }

    /// Maps a local metric ENU coordinate `(x_east, y_up, z_north)` inside the venue/overlay directly to 64-bit ECEF.
    pub fn local_enu_to_ecef(&self, local_enu: Vec3) -> DVec3 {
        self.tangent_frame().enu_to_ecef(local_enu)
    }

    /// Team 7 office at the center of the playable fortress footprint.
    pub fn team7_headquarters_office() -> Self {
        let office_geo = fortress::building_center();
        let venue = RealSiteVenueOverlay {
            venue_id: "office_team7_01".into(),
            name: fortress::KUROSHIO_FORTRESS_NAME.into(),
            venue_type: RealSiteVenueType::RetailShowroom,
            playspace_bounds_m: Vec3::new(30.0, 32.0, 4.4),
            is_broadcasting: true,
            broadcaster_callsign: Some("Team 7 Triad [Triton • Ursula • Sebastian]".into()),
            spectator_stream_uri: Some("webtransport://relay.kuroshio.mesh:4433/broadcast/team7_office".into()),
            acoustic_profile_name: "Executive Suite (Sabine RT60 0.45s)".into(),
        };
        Self::new("overlay_office_team7", office_geo, SpatialOverlayKind::RealSiteGroundedVenue(venue), 60.0)
    }

    /// Canonical standard world venue overlays registered across the Nautilus planetary digital twin.
    /// Guarantees that every instance of the globe across all applications (HeavenlyBound, Lite, Arena)
    /// receives identical, unmutated world anchors matching the finished Lemuria Earth model.
    pub fn canonical_planetary_venues() -> Vec<Self> {
        vec![
            Self::team7_headquarters_office(),
            Self::new(
                "overlay_wh_01",
                Wgs84GeoCoord::new(35.6528, 139.7532, 12.0),
                SpatialOverlayKind::RealSiteGroundedVenue(RealSiteVenueOverlay {
                    venue_id: "venue_wh_01".into(),
                    name: "Sector-7 Old Iron Warehouse Arcade".into(),
                    venue_type: RealSiteVenueType::WarehouseArcade,
                    playspace_bounds_m: Vec3::new(40.0, 60.0, 12.0),
                    is_broadcasting: true,
                    broadcaster_callsign: Some("Jules Vance (VR)".into()),
                    spectator_stream_uri: Some("webtransport://relay.kuroshio.mesh:4433/broadcast/wh_01".into()),
                    acoustic_profile_name: "Industrial Warehouse (Sabine RT60 1.45s)".into(),
                }),
                120.0,
            ),
            Self::new(
                "overlay_park_02",
                Wgs84GeoCoord::new(35.6717, 139.6949, 38.0),
                SpatialOverlayKind::RealSiteGroundedVenue(RealSiteVenueOverlay {
                    venue_id: "venue_park_02".into(),
                    name: "Yoyogi Tactical Field & Holo-Park".into(),
                    venue_type: RealSiteVenueType::MunicipalParkArena,
                    playspace_bounds_m: Vec3::new(150.0, 200.0, 35.0),
                    is_broadcasting: true,
                    broadcaster_callsign: Some("Seraph-9 [Mech Pilot]".into()),
                    spectator_stream_uri: Some("webtransport://relay.kuroshio.mesh:4433/broadcast/park_02".into()),
                    acoustic_profile_name: "Open Municipal Park (Sabine RT60 0.25s)".into(),
                }),
                250.0,
            ),
            Self::new(
                "overlay_stadium_sf_01",
                Wgs84GeoCoord::new(37.7749, -122.4194, 15.0),
                SpatialOverlayKind::StadiumBattleArena(StadiumArenaOverlay {
                    stadium_id: "stadium_oracle_01".into(),
                    name: "Oracle Park Seraphim Battle Colosseum".into(),
                    creator_club_did: "did:atlantis:club-ignis-prime".into(),
                    battle_mode: StadiumBattleMode::TacticalFrontlinePush,
                    inner_pitch_radius_m: 180.0,
                    outer_colosseum_radius_m: 350.0,
                    stadium_mesh_uri: "nautpak://assets.kuroshio.network/stadiums/oracle_colosseum.meshlet".into(),
                    jumbotrons: vec![],
                    allowed_network_assets: vec![
                        StadiumNetworkAsset {
                            asset_id: "mech_julian_v2".into(),
                            name: "Julian Assault Mech".into(),
                            nautpak_uri: "nautpak://assets.kuroshio.network/units/julian.nautpak".into(),
                            unit_class: "AssaultMech".into(),
                            creator_did: "did:atlantis:vance-industries".into(),
                            min_poh_score: 0.65,
                        },
                    ],
                    spectator_stream_uri: Some("webtransport://relay.kuroshio.mesh:4433/stadium/01".into()),
                    active_combatant_count: 24,
                    max_capacity: 64,
                }),
                500.0,
            ),
        ]
    }
}

// ============================================================================
// 5c. Gamified God's-Eye-View Telemetry & VR-First Web3D Guild Marketplace
//     (Inspired by bilawalsidhu/gods-eye-view fused into the mandatory single globe)
// ============================================================================

/// Multi-layer OSINT & game telemetry layer kinds mandatory on the Nautilus single globe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GodsEyeLayerKind {
    /// Live ADS-B / OpenSky commercial, military & guild tactical aircraft.
    AviationAdsB,
    /// Live Maritime AIS ships, cargo tankers & Kuroshio guild vessels.
    MaritimeAis,
    /// Orbital TLE satellites, SpaceX constellations & Ion Cannon platforms.
    OrbitalSatellites,
    /// Real-time seismic earthquakes, NASA FIRMS wildfire thermal hotspots & cyclone cones.
    SeismicWildfireWeather,
    /// Software Defined Radio (SDR) & Siren 24/7 7-Daughters frequency transceivers.
    SdrSirenRadio,
    /// VR-First Web3D Guild Marketplace contracts, Coral Escrow bounties & 3D Splat storefronts.
    VrGuildMarketplace,
}

impl GodsEyeLayerKind {
    pub const ALL: [GodsEyeLayerKind; 6] = [
        Self::AviationAdsB,
        Self::MaritimeAis,
        Self::OrbitalSatellites,
        Self::SeismicWildfireWeather,
        Self::SdrSirenRadio,
        Self::VrGuildMarketplace,
    ];

    pub fn from_code(code: u32) -> Self {
        match code {
            0 => Self::AviationAdsB,
            1 => Self::MaritimeAis,
            2 => Self::OrbitalSatellites,
            3 => Self::SeismicWildfireWeather,
            4 => Self::SdrSirenRadio,
            _ => Self::VrGuildMarketplace,
        }
    }

    pub fn code(&self) -> u32 {
        match self {
            Self::AviationAdsB => 0,
            Self::MaritimeAis => 1,
            Self::OrbitalSatellites => 2,
            Self::SeismicWildfireWeather => 3,
            Self::SdrSirenRadio => 4,
            Self::VrGuildMarketplace => 5,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::AviationAdsB => "✈️ Aviation ADS-B / Flights",
            Self::MaritimeAis => "🚢 Maritime AIS / Vessels",
            Self::OrbitalSatellites => "🛰️ Orbital TLE / Satellites",
            Self::SeismicWildfireWeather => "🌋 Seismic / Wildfire / Weather",
            Self::SdrSirenRadio => "📻 SDR / Siren 7-Daughters",
            Self::VrGuildMarketplace => "🥽 VR Guild Marketplace & Bounties",
        }
    }
}

/// Specific telemetry payload for an entity tracked by the God's-Eye-View globe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GodsEyeTelemetryKind {
    /// Real venture footprint projected from the authoritative venture journal.
    VentureTerritory { territory_id: String, digital: bool },
    /// Live aircraft (ADS-B / OpenSky / Tactical Flight) with Cockpit Ride-Along support.
    AircraftFlight {
        icao24_hex: String,
        origin_airport: String,
        dest_airport: String,
        mach_or_knots: f32,
        vertical_rate_fpm: f32,
        squawk: String,
    },
    /// Maritime vessel (AIS transponder) in the Kuroshio Gyre or global shipping lanes.
    MaritimeVessel {
        mmsi: String,
        vessel_class: String,
        speed_knots: f32,
        course_deg: f32,
        destination_port: String,
    },
    /// Orbital satellite or orbital weapons platform tracked via NORAD TLE.
    OrbitalSatellite {
        norad_id: u32,
        inclination_deg: f32,
        orbital_period_min: f32,
        apogee_km: f32,
        perigee_km: f32,
    },
    /// Seismic earthquake, NASA FIRMS wildfire detection, or cyclone radar cell.
    GeophysicalAnomaly {
        event_category: String,
        magnitude_or_frp_mw: f32,
        severity_tag: String,
        radius_km: f32,
    },
    /// Software Defined Radio (SDR) node or 7 Daughters Siren Radio transmitter.
    SdrRadioStation {
        frequency_mhz: f32,
        modulation: String,
        active_daughter_or_op: String,
        sabine_rt60_sec: f32,
    },
    /// VR-First Web3D Guild Marketplace Contract, Escort Bounty, or 3D Splat Storefront.
    VrGuildContract {
        guild_did: String,
        guild_house: String,
        contract_type: String,
        reward_cyan: f64,
        coral_escrow_locked: bool,
        min_poh_score: f32,
        webxr_store_url: String,
    },
}

/// A live spatial entity rendered on the mandatory Nautilus God's-Eye-View globe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GodsEyeTrackedEntity {
    #[serde(default)]
    pub observed_at_unix_ms: Option<u64>,
    pub entity_id: String,
    pub callsign: String,
    pub layer: GodsEyeLayerKind,
    pub geo: Wgs84GeoCoord,
    pub ecef: DVec3,
    pub heading_deg: f32,
    pub pitch_deg: f32,
    pub speed_mps: f32,
    pub telemetry: GodsEyeTelemetryKind,
    /// Optional gamified guild bounty attached directly to this real-time telemetry target.
    pub attached_bounty_cyan: f64,
    /// DID of the guild or commander that has claimed/locked this target.
    pub claimed_by_guild_did: Option<String>,
}

impl GodsEyeTrackedEntity {
    pub fn new(
        entity_id: impl Into<String>,
        callsign: impl Into<String>,
        layer: GodsEyeLayerKind,
        geo: Wgs84GeoCoord,
        heading_deg: f32,
        pitch_deg: f32,
        speed_mps: f32,
        telemetry: GodsEyeTelemetryKind,
        attached_bounty_cyan: f64,
    ) -> Self {
        let ecef = geo.to_ecef_dvec3();
        Self {
            entity_id: entity_id.into(),
            observed_at_unix_ms: None,
            callsign: callsign.into(),
            layer,
            geo,
            ecef,
            heading_deg,
            pitch_deg,
            speed_mps,
            telemetry,
            attached_bounty_cyan,
            claimed_by_guild_did: None,
        }
    }

    /// Computes the camera-relative `f32` position vector for jitter-free WebGL2/WebGPU shader rendering.
    pub fn camera_relative_pos(&self, camera_ecef: DVec3) -> Vec3 {
        ecef_to_camera_relative_f32(self.ecef, camera_ecef)
    }

    /// Computes a first-person Cockpit / Bridge / Orbital Ride-Along camera pose (`eye_ecef`, `look_target_ecef`, `up_vec`)
    /// anchored in the entity's `LocalTangentFrame` (ENU).
    pub fn compute_cockpit_ride_along_pose(&self) -> (DVec3, DVec3, Vec3) {
        let frame = LocalTangentFrame::new(self.geo);
        let heading_rad = self.heading_deg.to_radians();
        let pitch_rad = self.pitch_deg.to_radians();

        // Forward vector in East-North-Up (X = East, Y = Up, Z = North)
        let cos_p = pitch_rad.cos();
        let forward_enu = Vec3::new(
            heading_rad.sin() * cos_p,
            pitch_rad.sin(),
            heading_rad.cos() * cos_p,
        )
        .normalize_or_zero();

        // Place cockpit eye slightly above center and look 250m ahead along velocity vector
        let eye_enu = Vec3::new(0.0, 2.5, 0.0);
        let target_enu = eye_enu + forward_enu * 250.0;

        let eye_ecef = frame.enu_to_ecef(eye_enu);
        let look_ecef = frame.enu_to_ecef(target_enu);
        let up_dir = -frame.local_gravity_dir(eye_enu);
        (eye_ecef, look_ecef, up_dir)
    }
}

/// Camera tracking mode for the God's-Eye-View Command Center.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GodsEyeCameraMode {
    /// Orbital spy-satellite overview of the entire Nautilus globe.
    OrbitalGodsEye,
    /// First-person Cockpit / Bridge / Satellite Ride-Along locked to a tracked entity ID.
    CockpitRideAlong { entity_id: String },
    /// Immersive VR-First Web3D Guild Storefront / Street-Level inspection.
    VrGuildStorefront { entity_id: String },
}

/// Authoritative God's-Eye-View Global Telemetry & VR-First Web3D Guild Marketplace State
/// embedded into every Nautilus world instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GodsEyeGlobalState {
    pub active_layers: Vec<GodsEyeLayerKind>,
    pub entities: Vec<GodsEyeTrackedEntity>,
    pub camera_mode: GodsEyeCameraMode,
    pub selected_entity_id: Option<String>,
    pub last_voice_or_ai_query: String,
    pub total_guild_bounty_pool_cyan: f64,
}

impl Default for GodsEyeGlobalState {
    fn default() -> Self {
        Self::new_canonical_global_telemetry()
    }
}

impl GodsEyeGlobalState {
    pub fn awaiting_live_feeds() -> Self {
        Self {
            active_layers: GodsEyeLayerKind::ALL.to_vec(),
            entities: Vec::new(),
            camera_mode: GodsEyeCameraMode::OrbitalGodsEye,
            selected_entity_id: None,
            last_voice_or_ai_query: String::new(),
            total_guild_bounty_pool_cyan: 0.0,
        }
    }

    /// Initializes the canonical multi-layer God's-Eye-View telemetry feed & VR Guild Marketplace
    /// spanning the Kuroshio Gyre and global theaters.
    pub fn new_canonical_global_telemetry() -> Self {
        let entities = vec![
            // 1. Aviation ADS-B / OpenSky Flights
            GodsEyeTrackedEntity::new(
                "adsb_nh106_hnd_lax",
                "ANA-106 [B777-300ER // HND→LAX]",
                GodsEyeLayerKind::AviationAdsB,
                Wgs84GeoCoord::new(35.8500, 140.9500, 10_668.0), // 35,000 ft over Kuroshio Pacific
                72.0,
                1.5,
                252.0,
                GodsEyeTelemetryKind::AircraftFlight {
                    icao24_hex: "86D1A2".into(),
                    origin_airport: "RJTT (Haneda)".into(),
                    dest_airport: "KLAX (Los Angeles)".into(),
                    mach_or_knots: 490.0,
                    vertical_rate_fpm: 0.0,
                    squawk: "7000".into(),
                },
                320.0,
            ),
            GodsEyeTrackedEntity::new(
                "adsb_seraph_recon_01",
                "SERAPH-AWACS-01 [Stratospheric Recon]",
                GodsEyeLayerKind::AviationAdsB,
                Wgs84GeoCoord::new(35.6200, 139.7800, 14_500.0), // Tokyo Bay High Patrol
                185.0,
                0.0,
                310.0,
                GodsEyeTelemetryKind::AircraftFlight {
                    icao24_hex: "AE0777".into(),
                    origin_airport: "RJTY (Yokota)".into(),
                    dest_airport: "PATROL-GYRE".into(),
                    mach_or_knots: 602.0,
                    vertical_rate_fpm: 450.0,
                    squawk: "4321".into(),
                },
                850.0,
            ),
            // 2. Maritime AIS Vessels
            GodsEyeTrackedEntity::new(
                "ais_kuroshio_vanguard",
                "MV KUROSHIO VANGUARD [Guild Escort Carrier]",
                GodsEyeLayerKind::MaritimeAis,
                Wgs84GeoCoord::new(34.9500, 139.8200, 0.0), // Uraga Channel / Kuroshio Current
                42.0,
                0.0,
                11.5,
                GodsEyeTelemetryKind::MaritimeVessel {
                    mmsi: "431099881".into(),
                    vessel_class: "Abyssal Drone Carrier & GPU Relay".into(),
                    speed_knots: 22.4,
                    course_deg: 42.0,
                    destination_port: "YOKOHAMA GUILD PIER".into(),
                },
                1_250.0,
            ),
            GodsEyeTrackedEntity::new(
                "ais_pacific_emerald",
                "LNG PACIFIC EMERALD [Cryo-Fuel Tanker]",
                GodsEyeLayerKind::MaritimeAis,
                Wgs84GeoCoord::new(37.7950, -122.4650, 0.0), // Golden Gate Strait SF
                95.0,
                0.0,
                8.2,
                GodsEyeTelemetryKind::MaritimeVessel {
                    mmsi: "367554120".into(),
                    vessel_class: "Tiberium & LNG Super-Tanker".into(),
                    speed_knots: 16.0,
                    course_deg: 95.0,
                    destination_port: "OAKLAND REFINERY".into(),
                },
                640.0,
            ),
            // 3. Orbital TLE Satellites
            GodsEyeTrackedEntity::new(
                "tle_nautilus_eye_01",
                "NAUTILUS-KH11-EYE [Orbital Optical & Ion Relay]",
                GodsEyeLayerKind::OrbitalSatellites,
                Wgs84GeoCoord::new(35.6762, 139.6503, 415_000.0), // 415km LEO over Tokyo
                128.0,
                -4.0,
                7_660.0,
                GodsEyeTelemetryKind::OrbitalSatellite {
                    norad_id: 99432,
                    inclination_deg: 51.6,
                    orbital_period_min: 92.8,
                    apogee_km: 422.0,
                    perigee_km: 408.0,
                },
                1_500.0,
            ),
            GodsEyeTrackedEntity::new(
                "tle_starlink_gyre_77",
                "STARLINK-GYRE-77 [WebTransport Mesh Laser]",
                GodsEyeLayerKind::OrbitalSatellites,
                Wgs84GeoCoord::new(40.7128, -74.0060, 550_000.0), // 550km LEO over New York
                53.0,
                0.0,
                7_585.0,
                GodsEyeTelemetryKind::OrbitalSatellite {
                    norad_id: 58112,
                    inclination_deg: 53.0,
                    orbital_period_min: 95.6,
                    apogee_km: 552.0,
                    perigee_km: 548.0,
                },
                450.0,
            ),
            // 4. Seismic / Wildfire / Weather Anomalies
            GodsEyeTrackedEntity::new(
                "wx_karman_vortex_alpha",
                "SUPER-CELL KARMAN VORTEX [Cyclone & Lightning Radar]",
                GodsEyeLayerKind::SeismicWildfireWeather,
                Wgs84GeoCoord::new(32.1000, 138.5000, 4_200.0), // Kuroshio Trench Storm
                15.0,
                0.0,
                18.0,
                GodsEyeTelemetryKind::GeophysicalAnomaly {
                    event_category: "Mesocyclone + Sub-Trench Seismic M5.4".into(),
                    magnitude_or_frp_mw: 5.4,
                    severity_tag: "CRITICAL".into(),
                    radius_km: 85.0,
                },
                920.0,
            ),
            GodsEyeTrackedEntity::new(
                "firms_thermal_anomaly_04",
                "FIRMS-THERMAL-04 [NASA VIIRS 375m Wildfire Hotspot]",
                GodsEyeLayerKind::SeismicWildfireWeather,
                Wgs84GeoCoord::new(34.1500, -118.1500, 450.0), // Angeles Crest
                0.0,
                0.0,
                2.0,
                GodsEyeTelemetryKind::GeophysicalAnomaly {
                    event_category: "VIIRS Thermal Anomaly (Drone Firebreak Bounty)".into(),
                    magnitude_or_frp_mw: 145.0,
                    severity_tag: "WARNING".into(),
                    radius_km: 12.0,
                },
                780.0,
            ),
            // 5. SDR & 7 Daughters Siren Radio Transceivers
            GodsEyeTrackedEntity::new(
                "sdr_atlantis_pi_home_1",
                "SDR-ATLANTIS-PI-01 [7 Daughters 432Hz Global Stage]",
                GodsEyeLayerKind::SdrSirenRadio,
                Wgs84GeoCoord::new(35.6586, 139.7454, 48.0), // HQ Suite 700 Tower
                0.0,
                0.0,
                0.0,
                GodsEyeTelemetryKind::SdrRadioStation {
                    frequency_mhz: 432.0,
                    modulation: "Wideband Opus / 48kHz Sabine Spatial".into(),
                    active_daughter_or_op: "Alcyone (528 Hz Cyberpunk D&B)".into(),
                    sabine_rt60_sec: 1.09,
                },
                200.0,
            ),
            // 6. VR-First Web3D Guild Marketplace Contracts & Storefronts
            GodsEyeTrackedEntity::new(
                "guild_shibuya_vr_bazaar",
                "HOUSE STORM VR GUILD BAZAAR [3D Splat Storefront]",
                GodsEyeLayerKind::VrGuildMarketplace,
                Wgs84GeoCoord::new(35.6595, 139.7005, 32.0), // Shibuya Crossing
                0.0,
                0.0,
                0.0,
                GodsEyeTelemetryKind::VrGuildContract {
                    guild_did: "did:atlantis:guild-house-storm".into(),
                    guild_house: "House Storm".into(),
                    contract_type: "VR Mech Loadout & Telemetry Escort Contract".into(),
                    reward_cyan: 1_800.0,
                    coral_escrow_locked: true,
                    min_poh_score: 0.65,
                    webxr_store_url: "https://heavenlysent-680ac.web.app/store/house-storm-bazaar?stall=1&mode=vr".into(),
                },
                1_800.0,
            ),
            GodsEyeTrackedEntity::new(
                "guild_sf_colosseum_bounty",
                "HOUSE FLAME COLOSSEUM GUILD BOUNTY [VR Raid & Trade]",
                GodsEyeLayerKind::VrGuildMarketplace,
                Wgs84GeoCoord::new(37.7749, -122.4194, 18.0), // San Francisco Oracle Colosseum
                0.0,
                0.0,
                0.0,
                GodsEyeTelemetryKind::VrGuildContract {
                    guild_did: "did:atlantis:guild-house-flame".into(),
                    guild_house: "House Flame".into(),
                    contract_type: "Orbital Drop & Paladin Chobham Splat Delivery".into(),
                    reward_cyan: 2_400.0,
                    coral_escrow_locked: true,
                    min_poh_score: 0.70,
                    webxr_store_url: "https://heavenlysent-680ac.web.app/store/flame-colosseum-guild?stall=4&mode=vr".into(),
                },
                2_400.0,
            ),
        ];

        let total_guild_bounty_pool_cyan = entities.iter().map(|e| e.attached_bounty_cyan).sum();

        Self {
            active_layers: GodsEyeLayerKind::ALL.to_vec(),
            entities,
            camera_mode: GodsEyeCameraMode::OrbitalGodsEye,
            selected_entity_id: Some("adsb_nh106_hnd_lax".into()),
            last_voice_or_ai_query: "GOD'S EYE ACTIVE // ALL 6 TELEMETRY & VR GUILD LAYERS ONLINE".into(),
            total_guild_bounty_pool_cyan,
        }
    }

    /// Toggles visibility of a specific God's-Eye-View telemetry layer on the globe.
    pub fn toggle_layer(&mut self, layer: GodsEyeLayerKind, enable: bool) -> usize {
        if enable {
            if !self.active_layers.contains(&layer) {
                self.active_layers.push(layer);
            }
        } else {
            self.active_layers.retain(|l| *l != layer);
        }
        self.visible_entities().len()
    }

    /// Returns all tracked entities belonging to currently active layers.
    pub fn visible_entities(&self) -> Vec<&GodsEyeTrackedEntity> {
        self.entities
            .iter()
            .filter(|e| self.active_layers.contains(&e.layer))
            .collect()
    }

    /// Advances all mobile telemetry entities (flights, ships, orbital satellites, storms)
    /// deterministically along their WGS84 geodesic headings.
    pub fn step_telemetry_kinematics(&mut self, dt_seconds: f32) {
        let dt = (dt_seconds as f64).clamp(0.0, 1.0);
        if dt <= 0.0 {
            return;
        }
        for entity in &mut self.entities {
            if entity.observed_at_unix_ms.is_some() || entity.speed_mps <= 0.01 {
                continue;
            }
            let heading_rad = (entity.heading_deg as f64).to_radians();
            // Approximate meters to degrees on WGS84 sphere/ellipsoid at altitude
            let radius = WGS84_SEMI_MAJOR_AXIS_A + entity.geo.alt_meters;
            let dist_m = (entity.speed_mps as f64) * dt;
            let d_lat_deg = ((dist_m * heading_rad.cos()) / radius).to_degrees();
            let cos_lat = entity.geo.lat_deg.to_radians().cos().abs().max(0.1);
            let d_lon_deg = ((dist_m * heading_rad.sin()) / (radius * cos_lat)).to_degrees();

            entity.geo.lat_deg = (entity.geo.lat_deg + d_lat_deg).clamp(-85.0, 85.0);
            entity.geo.lon_deg = ((entity.geo.lon_deg + d_lon_deg + 180.0).rem_euclid(360.0)) - 180.0;
            entity.ecef = entity.geo.to_ecef_dvec3();
        }
    }

    /// Locks the camera onto a tracked entity in either `CockpitRideAlong` or `VrGuildStorefront` mode.
    pub fn lock_cockpit_or_guild_target(&mut self, entity_id: &str) -> Option<&GodsEyeTrackedEntity> {
        let found = self.entities.iter().find(|e| e.entity_id == entity_id)?;
        self.selected_entity_id = Some(found.entity_id.clone());
        self.camera_mode = match found.layer {
            GodsEyeLayerKind::VrGuildMarketplace => GodsEyeCameraMode::VrGuildStorefront {
                entity_id: found.entity_id.clone(),
            },
            _ => GodsEyeCameraMode::CockpitRideAlong {
                entity_id: found.entity_id.clone(),
            },
        };
        self.last_voice_or_ai_query = format!(
            "LOCKED COCKPIT / TARGET: {} ({:.4}°, {:.4}°, {:.0}m)",
            found.callsign, found.geo.lat_deg, found.geo.lon_deg, found.geo.alt_meters
        );
        self.entities.iter().find(|e| e.entity_id == entity_id)
    }

    /// Releases target lock and returns to full planetary `OrbitalGodsEye` view.
    pub fn release_to_orbital_gods_eye(&mut self) {
        self.camera_mode = GodsEyeCameraMode::OrbitalGodsEye;
        self.last_voice_or_ai_query = "RETURNED TO ORBITAL GOD'S-EYE-VIEW COMMAND CENTER".into();
    }

    /// Claims a gamified VR Guild Marketplace bounty on a live tracked telemetry entity.
    pub fn claim_entity_guild_bounty(
        &mut self,
        entity_id: &str,
        guild_did: impl Into<String>,
    ) -> Option<f64> {
        let did = guild_did.into();
        let entity = self.entities.iter_mut().find(|e| e.entity_id == entity_id)?;
        if entity.claimed_by_guild_did.is_none() && entity.attached_bounty_cyan > 0.0 {
            let reward = entity.attached_bounty_cyan;
            entity.claimed_by_guild_did = Some(did.clone());
            self.last_voice_or_ai_query = format!(
                "GUILD CONTRACT LOCKED IN CORAL ESCROW: {} claimed {} ({:.0} CYAN)",
                did, entity.callsign, reward
            );
            Some(reward)
        } else {
            None
        }
    }

    /// Natural-language / Voice Command Center query filter (inspired by `gods-eye-view` voice agent).
    pub fn execute_gods_eye_query(&mut self, query: &str) -> Option<String> {
        let q = query.trim().to_lowercase();
        self.last_voice_or_ai_query = format!("QUERY: \"{}\"", query.trim());

        if q.contains("all") || q.contains("reset") || q.contains("orbit") {
            self.active_layers = GodsEyeLayerKind::ALL.to_vec();
            self.camera_mode = GodsEyeCameraMode::OrbitalGodsEye;
            return self.selected_entity_id.clone();
        }

        // Match by callsign, id, or layer keywords
        if let Some(ent) = self.entities.iter().find(|e| {
            e.callsign.to_lowercase().contains(&q)
                || e.entity_id.to_lowercase().contains(&q)
                || (q.contains("flight") && e.layer == GodsEyeLayerKind::AviationAdsB)
                || (q.contains("ship") && e.layer == GodsEyeLayerKind::MaritimeAis)
                || (q.contains("sat") && e.layer == GodsEyeLayerKind::OrbitalSatellites)
                || (q.contains("storm") && e.layer == GodsEyeLayerKind::SeismicWildfireWeather)
                || (q.contains("radio") && e.layer == GodsEyeLayerKind::SdrSirenRadio)
                || (q.contains("guild") && e.layer == GodsEyeLayerKind::VrGuildMarketplace)
        }) {
            let id = ent.entity_id.clone();
            let _ = self.lock_cockpit_or_guild_target(&id);
            return Some(id);
        }
        None
    }
}

// ============================================================================
// 6. Comprehensive Unit Tests
// ============================================================================

// ============================================================================
// Solar Ephemeris (f64 ECEF & ENU Sun Direction)
// ============================================================================

/// IEEE-754 `f64` solar ephemeris shared between client renderers and authoritative servers
/// for deterministic planetary day/night lighting and atmospheric scattering angles.
#[derive(Debug, Clone, Copy, Default)]
pub struct SolarEphemeris;

impl SolarEphemeris {
    /// Computes the normalized sun direction unit vector in 64-bit WGS84 ECEF coordinates
    /// for a given Unix timestamp in seconds.
    pub fn compute_sun_direction_ecef(unix_timestamp_secs: i64) -> DVec3 {
        let days_since_j2000 = (unix_timestamp_secs as f64 - 946_728_000.0) / 86_400.0;
        let mean_lon_deg = (280.460 + 0.985_647_4 * days_since_j2000).rem_euclid(360.0);
        let mean_anom_rad = (357.528 + 0.985_600_3 * days_since_j2000)
            .rem_euclid(360.0)
            .to_radians();

        let ecliptic_lon_rad = (mean_lon_deg
            + 1.915 * mean_anom_rad.sin()
            + 0.020 * (2.0 * mean_anom_rad).sin())
        .to_radians();
        let obliquity_rad = (23.439 - 0.000_000_4 * days_since_j2000).to_radians();

        let sin_ecl = ecliptic_lon_rad.sin();
        let cos_ecl = ecliptic_lon_rad.cos();
        let ra_rad = (obliquity_rad.cos() * sin_ecl).atan2(cos_ecl);
        let dec_rad = (obliquity_rad.sin() * sin_ecl).asin();

        let gmst_deg = (280.460_618_37 + 360.985_647_366_29 * days_since_j2000).rem_euclid(360.0);
        let hour_angle_rad = ra_rad - gmst_deg.to_radians();

        let cos_dec = dec_rad.cos();
        DVec3::new(
            cos_dec * hour_angle_rad.cos(),
            cos_dec * hour_angle_rad.sin(),
            dec_rad.sin(),
        )
        .normalize()
    }

    /// Computes local `(elevation_deg, azimuth_deg)` relative to a WGS84 observer's `LocalTangentFrame`.
    pub fn compute_local_sun_elevation_azimuth(
        coord: Wgs84GeoCoord,
        unix_timestamp_secs: i64,
    ) -> (f64, f64) {
        let frame = LocalTangentFrame::new(coord);
        let sun_ecef = Self::compute_sun_direction_ecef(unix_timestamp_secs);
        let east = sun_ecef.dot(frame.east_axis);
        let north = sun_ecef.dot(frame.north_axis);
        let up = sun_ecef.dot(frame.up_axis);
        let elevation_deg = up.clamp(-1.0, 1.0).asin().to_degrees();
        let azimuth_deg = east.atan2(north).to_degrees().rem_euclid(360.0);
        (elevation_deg, azimuth_deg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wgs84_geo_to_ecef_and_distances() {
        let equator_prime = Wgs84GeoCoord::new(0.0, 0.0, 0.0);
        let ecef = equator_prime.to_ecef_dvec3();
        assert!((ecef.x - WGS84_SEMI_MAJOR_AXIS_A).abs() < 1e-3);
        assert!(ecef.y.abs() < 1e-6);
        assert!(ecef.z.abs() < 1e-6);

        let sf = Wgs84GeoCoord::new(37.7749, -122.4194, 15.0);
        let oakland = Wgs84GeoCoord::new(37.8044, -122.2712, 10.0);
        let haversine_m = sf.haversine_distance_meters(&oakland);
        let chord_m = sf.chord_distance_meters(&oakland);

        // SF to Oakland is roughly 13.4 km
        assert!(haversine_m > 12_000.0 && haversine_m < 15_000.0);
        assert!((haversine_m - chord_m).abs() < 50.0);
    }

    #[test]
    fn test_camera_relative_f32_zero_jitter_and_500m_origin_lock() {
        let mut streamer = DemTerrainTileStreamer::new(14);

        // 1. Descend below 500m (e.g. 120m street level)
        let street_cam = Wgs84GeoCoord::new(37.7749, -122.4194, 120.0);
        streamer.update_for_camera(street_cam);
        assert_eq!(streamer.active_regime, NautilusAltitudeRegime::LocalGameField);
        let locked_origin = streamer
            .locked_game_field_origin_ecef
            .expect("Origin must lock below 500m");

        // Verify vertices generated around the locked origin are within local f32 range
        let leaf = &streamer.active_leaf_tiles[0];
        let verts = leaf.generate_heightmap_collider_vertices(4, locked_origin, |_lat, _lon| 25.0);
        assert_eq!(verts.len(), 16);
        for v in verts {
            assert!(v.is_finite());
        }

        // 2. Climb above 500m (e.g. 1,500m stratospheric climb) -> origin lock releases
        let climb_cam = Wgs84GeoCoord::new(37.7749, -122.4194, 1_500.0);
        streamer.update_for_camera(climb_cam);
        assert_eq!(
            streamer.active_regime,
            NautilusAltitudeRegime::StratosphericClimb
        );
        assert!(streamer.locked_game_field_origin_ecef.is_none());
    }

    #[test]
    fn test_orbital_catmull_rom_and_karman_line_scattering() {
        let p0 = Wgs84GeoCoord::new(28.5721, -80.6480, 0.0).to_ecef_dvec3();
        let p1 = Wgs84GeoCoord::new(28.6000, -80.5000, 15_000.0).to_ecef_dvec3();
        let p2 = Wgs84GeoCoord::new(28.7500, -80.1000, 50_000.0).to_ecef_dvec3();
        let p3 = Wgs84GeoCoord::new(29.0000, -79.5000, 95_000.0).to_ecef_dvec3();

        let spline = OrbitalCatmullRomSpline::new(vec![p0, p1, p2, p3]);
        let controller = SpaceshipAscentController::new(spline);

        let (start_pos, start_atm, start_regime) = controller.sample_ascent_state(0.0);
        assert!(start_pos.distance(p0) < 1.0);
        assert_eq!(start_regime, NautilusAltitudeRegime::LocalGameField);
        assert!(start_atm.rayleigh_optical_depth > 0.95);

        let (end_pos, end_atm, end_regime) = controller.sample_ascent_state(1.0);
        assert!(end_pos.distance(p3) < 1.0);
        assert_eq!(end_regime, NautilusAltitudeRegime::OrbitalFlight);
        assert_eq!(end_atm.rayleigh_optical_depth, 0.0);
        assert_eq!(end_atm.mie_optical_depth, 0.0);
        assert_eq!(end_atm.space_transmittance_blend, 1.0);
    }

    #[test]
    fn test_high_latitude_flight_preview_returns_to_exact_pad() {
        let pad = Wgs84GeoCoord::new(80.0, 20.0, 120.0).to_ecef_dvec3();
        let apex = Wgs84GeoCoord::new(80.0, 20.0, 85_000.0).to_ecef_dvec3();
        let flight = SpaceshipAscentController::new(OrbitalCatmullRomSpline::new(vec![pad, apex]));
        let (start, atmosphere, _) = flight.sample_round_trip_state(0.0);
        assert_eq!(start, pad);
        assert!((atmosphere.altitude_meters - 120.0).abs() < 0.01);
        let (turn, atmosphere, regime) = flight.sample_round_trip_state(0.5);
        assert!(turn.distance(apex) < 0.01);
        assert_eq!(regime, NautilusAltitudeRegime::OrbitalFlight);
        assert_eq!(atmosphere.space_transmittance_blend, 1.0);
        assert!(flight.sample_round_trip_state(0.25).0
            .distance(flight.sample_round_trip_state(0.75).0) < 0.01);
        assert_eq!(flight.sample_round_trip_state(1.0).0, pad);
    }

    #[test]
    fn test_tactical_route_spline_and_google_maps_urls() {
        let start = Wgs84GeoCoord::new(34.0522, -118.2437, 85.0);
        let mid = Wgs84GeoCoord::new(34.0600, -118.2500, 92.0);
        let dest = Wgs84GeoCoord::new(34.0700, -118.2600, 105.0);

        let route = TacticalRouteSpline::new(vec![start, mid, dest]);
        let ribbon = route.generate_camera_relative_ribbon_points(8, start.to_ecef_dvec3());
        assert_eq!(ribbon.len(), 17);
        assert!(ribbon[0].length() < 1e-2);

        let dir_url = route.destination_google_maps_url().unwrap();
        assert_eq!(
            dir_url,
            "https://www.google.com/maps/dir/?api=1&destination=34.070000,-118.260000&travelmode=driving"
        );

        let embed_url = route.destination_streetview_embed_url(180.0, 0.0).unwrap();
        assert!(embed_url.starts_with("https://www.google.com/maps/embed?pb="));
        assert!(embed_url.contains("34.070000"));
        assert!(embed_url.contains("-118.260000"));
    }

    #[test]
    fn test_continuous_screen_space_error_and_geomorph_factor() {
        let tile = SphericalQuadtreeTile::new(8, 12, 24, 37.0, 37.1, -122.1, -122.0);
        // Place close camera at 1km and far camera at 50,000km
        let cam_close = tile.center_ecef + DVec3::new(1_000.0, 0.0, 0.0);
        let cam_far = tile.center_ecef + DVec3::new(50_000_000.0, 0.0, 0.0);

        let screen_h = 1080.0;
        let fov = 60.0_f32.to_radians();

        let sse_close = tile.compute_screen_space_error_pixels(cam_close, screen_h, fov);
        let sse_far = tile.compute_screen_space_error_pixels(cam_far, screen_h, fov);

        assert!(sse_close > sse_far);
        assert!(sse_close > 100.0);
        assert!(sse_far < 1.0);

        let morph_close = tile.compute_geomorph_factor(cam_close, screen_h, fov, 3.5);
        let morph_far = tile.compute_geomorph_factor(cam_far, screen_h, fov, 3.5);

        assert_eq!(morph_close, 1.0);
        assert_eq!(morph_far, 0.0);
    }

    #[test]
    fn test_bayer_ordered_dither_matrix() {
        assert_eq!(bayer_dither_sample_4x4(0, 0), 0.0);
        assert_eq!(bayer_dither_sample_4x4(2, 1), 14.0 / 16.0);
        // Under progress 0.5, threshold <= 0.5 remains, higher is discarded
        assert!(!should_dither_discard(0.5, 0, 0)); // 0.0 < 0.5 -> false (kept)
        assert!(should_dither_discard(0.5, 2, 1)); // 0.875 > 0.5 -> true (discarded)
    }

    #[test]
    fn test_continuous_450m_550m_ground_transition() {
        let low = compute_ground_lock_transition(400.0);
        assert_eq!(low.ground_lock_blend_weight, 1.0);
        assert_eq!(low.regime, NautilusAltitudeRegime::LocalGameField);

        let mid = compute_ground_lock_transition(500.0);
        assert!((mid.ground_lock_blend_weight - 0.5).abs() < 1e-2);

        let high = compute_ground_lock_transition(600.0);
        assert_eq!(high.ground_lock_blend_weight, 0.0);
        assert_eq!(high.regime, NautilusAltitudeRegime::StratosphericClimb);
    }

    #[test]
    fn test_local_tangent_frame_enu_roundtrip() {
        let origin = Wgs84GeoCoord::new(35.6762, 139.6503, 145.0);
        let frame = LocalTangentFrame::new(origin);

        // Origin in ENU should be (0, 0, 0)
        let enu_origin = frame.geo_to_enu(origin);
        assert!(enu_origin.length() < 1e-4);

        // A point 100m East, 50m Up, 200m North
        let local_pt = Vec3::new(100.0, 50.0, 200.0);
        let ecef_pt = frame.enu_to_ecef(local_pt);
        let back_to_enu = frame.ecef_to_enu(ecef_pt);
        assert!((back_to_enu - local_pt).length() < 1e-3);

        // Geodetic round-trip
        let geo_pt = frame.enu_to_geo(local_pt);
        let back_from_geo = frame.geo_to_enu(geo_pt);
        assert!((back_from_geo - local_pt).length() < 1e-2);

        // Downward gravity direction in tangent frame should point approximately downwards (-Y)
        let gravity = frame.local_gravity_dir(local_pt);
        assert!(gravity.y < -0.99);
    }

    #[test]
    fn test_real_earth_asset_tile_streamer_and_3d_tiles_lod() {
        // Setup 3D Tiles mock node hierarchy
        let child_node = Tile3dNode {
            id: "tokyo_shibuya_lod2".to_string(),
            bounding_volume: Tile3dBoundingVolume::Sphere([
                -3958000.0,
                3350000.0,
                3699000.0,
                200.0,
            ]),
            geometric_error: 5.0,
            refine: Tile3dRefineStrategy::Replace,
            content_uri: Some("https://tiles.example.com/tokyo/shibuya_lod2.glb".to_string()),
            children: vec![],
        };

        let root_node = Tile3dNode {
            id: "tokyo_shibuya_lod1".to_string(),
            bounding_volume: Tile3dBoundingVolume::Sphere([
                -3958000.0,
                3350000.0,
                3699000.0,
                2000.0,
            ]),
            geometric_error: 50.0,
            refine: Tile3dRefineStrategy::Replace,
            content_uri: Some("https://tiles.example.com/tokyo/shibuya_lod1.glb".to_string()),
            children: vec![child_node],
        };

        // Create streamer with 20 MB memory budget and 500m base streaming radius
        let mut streamer = RealEarthAssetTileStreamer::new(20 * 1024 * 1024, 500.0);

        // Register two real-world gameplay assets near Shibuya
        streamer.register_asset(StreamableAssetPlacement {
            asset_id: "shibuya_cross_totem".to_string(),
            geo_location: Wgs84GeoCoord::new(35.6595, 139.7005, 30.0),
            heading_deg: 45.0,
            scale: 1.0,
            bounding_radius_m: 15.0,
            glb_uri: "models/totems/shibuya_cross.glb".to_string(),
            splat_uri: Some("splats/totems/shibuya_cross.ply".to_string()),
            byte_size: 6 * 1024 * 1024, // 6 MB
        });

        streamer.register_asset(StreamableAssetPlacement {
            asset_id: "shinjuku_fuel_depot".to_string(),
            geo_location: Wgs84GeoCoord::new(35.6900, 139.7000, 35.0), // ~3.4 km away
            heading_deg: 90.0,
            scale: 1.0,
            bounding_radius_m: 40.0,
            glb_uri: "models/buildings/fuel_depot.glb".to_string(),
            splat_uri: None,
            byte_size: 10 * 1024 * 1024, // 10 MB
        });

        // 1. Camera close to Shibuya crossing at 50m altitude, standing still (0 m/s)
        let cam_close = Wgs84GeoCoord::new(35.6595, 139.7005, 50.0);
        streamer.update(cam_close, 0.0, 1080.0, 60.0_f32.to_radians(), Some(&root_node));

        // Shibuya totem is within 500m radius, so it should be loaded
        assert!(streamer.loaded_asset_ids.contains(&"shibuya_cross_totem".to_string()));
        // Shinjuku is 3.4km away, so it should NOT be loaded at 0 m/s
        assert!(!streamer.loaded_asset_ids.contains(&"shinjuku_fuel_depot".to_string()));
        assert_eq!(streamer.current_memory_bytes, 6 * 1024 * 1024);

        // 3D tile SSE should trigger subdivision to child lod2
        assert_eq!(streamer.selected_tile_uris.len(), 1);
        assert_eq!(
            streamer.selected_tile_uris[0],
            "https://tiles.example.com/tokyo/shibuya_lod2.glb"
        );

        // 2. High-speed jet travel (1200 m/s) expands dynamic radius -> loads farther assets
        streamer.update(cam_close, 1200.0, 1080.0, 60.0_f32.to_radians(), Some(&root_node));
        assert!(streamer.loaded_asset_ids.contains(&"shibuya_cross_totem".to_string()));
        assert!(streamer.loaded_asset_ids.contains(&"shinjuku_fuel_depot".to_string()));
        assert_eq!(streamer.current_memory_bytes, 16 * 1024 * 1024);
    }

    #[test]
    fn test_photorealistic_3d_tiles_endpoint() {
        let endpoint = Photorealistic3DTilesEndpoint::new_google_maps_api("TEST_API_KEY");
        assert_eq!(
            endpoint.root_tileset_url,
            "https://tile.googleapis.com/v1/3dtiles/root.json?key=TEST_API_KEY"
        );
        let content_url =
            endpoint.format_tile_content_url("https://tile.googleapis.com/v1/3dtiles/tile1.glb");
        assert_eq!(
            content_url,
            "https://tile.googleapis.com/v1/3dtiles/tile1.glb?key=TEST_API_KEY"
        );
    }

    #[test]
    fn test_elevation_sampler_and_overlay() {
        let sampler = ElevationSampler::new(ElevationProviderSource::GoogleElevationApi {
            api_key: "TEST_API_KEY".into(),
        });
        let coords = vec![
            Wgs84GeoCoord::new(37.7749, -122.4194, 0.0),
            Wgs84GeoCoord::new(37.7750, -122.4190, 0.0),
        ];
        let url = sampler.build_google_elevation_batch_url(&coords).unwrap();
        assert!(url.contains("locations=37.774900,-122.419400|37.775000,-122.419000"));
        assert!(url.contains("key=TEST_API_KEY"));

        // Test Spatial Overlay
        let anchor = Wgs84GeoCoord::new(37.7749, -122.4194, 15.0);
        let overlay = AnchoredSpatialOverlay::new(
            "cyberpunk_market",
            anchor,
            SpatialOverlayKind::ImaginedWorldModelZone {
                zone_name: "Neon Alley".into(),
                prompt_seed: 42,
                simulation_tags: vec!["game_zone".into(), "genie_interactive".into()],
            },
            100.0,
        );

        let anchor_ecef = anchor.to_ecef_dvec3();
        assert!(overlay.is_camera_in_range(anchor_ecef));
        let offset = overlay.camera_relative_offset(anchor_ecef);
        assert!(offset.length() < 1e-3);
    }

    #[test]
    fn test_real_site_grounded_venue_and_tangent_frame() {
        let anchor = Wgs84GeoCoord::new(35.6528, 139.7532, 12.0);
        let venue = RealSiteVenueOverlay {
            venue_id: "venue_wh_01".into(),
            name: "Sector-7 Old Iron Warehouse Arcade".into(),
            venue_type: RealSiteVenueType::WarehouseArcade,
            playspace_bounds_m: Vec3::new(40.0, 60.0, 12.0),
            is_broadcasting: true,
            broadcaster_callsign: Some("Jules Vance".into()),
            spectator_stream_uri: Some("webtransport://relay.kuroshio.mesh:4433/broadcast/wh_01".into()),
            acoustic_profile_name: "Industrial Warehouse (RT60 1.45s)".into(),
        };
        assert!(venue.contains_local_enu_pos(Vec3::new(10.0, 1.8, -15.0)));
        assert!(!venue.contains_local_enu_pos(Vec3::new(25.0, 1.8, 0.0)));

        let overlay = AnchoredSpatialOverlay::new(
            "overlay_wh_01",
            anchor,
            SpatialOverlayKind::RealSiteGroundedVenue(venue),
            120.0,
        );
        let player_local = Vec3::new(5.0, 1.7, 8.0);
        let player_ecef = overlay.local_enu_to_ecef(player_local);
        let roundtrip_local = overlay.tangent_frame().ecef_to_enu(player_ecef);
        assert!((roundtrip_local - player_local).length() < 1e-3);
    }

    #[test]
    fn test_stadium_battle_arena_overlay_and_network_assets() {
        let anchor = Wgs84GeoCoord::new(37.7749, -122.4194, 15.0); // San Francisco
        let stadium = StadiumArenaOverlay {
            stadium_id: "stadium_seraphim_colosseum_01".into(),
            name: "Oracle Park Seraphim Battle Colosseum".into(),
            creator_club_did: "did:atlantis:club-ignis-prime".into(),
            battle_mode: StadiumBattleMode::TacticalFrontlinePush,
            inner_pitch_radius_m: 180.0,
            outer_colosseum_radius_m: 350.0,
            stadium_mesh_uri: "nautpak://assets.kuroshio.network/stadiums/oracle_colosseum_v2.meshlet".into(),
            jumbotrons: vec![ExteriorVideoBillboard {
                billboard_id: "jumbo_north".into(),
                local_offset_enu: Vec3::new(0.0, 45.0, 160.0),
                normal_dir: Vec3::new(0.0, 0.0, -1.0),
                screen_size_m: [32.0, 18.0],
                video_stream_uri: "llhls://stream.kuroshio.network/stadium_01/live.m3u8".into(),
                news_ticker_headline: "SERAPHIM STADIUM BATTLE: HOUSE FLAME VS HOUSE STORM".into(),
                emissive_lumens: 8500.0,
            }],
            allowed_network_assets: vec![
                StadiumNetworkAsset {
                    asset_id: "mech_julian_v2".into(),
                    name: "Julian Assault Mech".into(),
                    nautpak_uri: "nautpak://assets.kuroshio.network/units/julian_assault_mech.nautpak".into(),
                    unit_class: "AssaultMech".into(),
                    creator_did: "did:atlantis:vance-industries".into(),
                    min_poh_score: 0.65,
                },
                StadiumNetworkAsset {
                    asset_id: "tank_paladin".into(),
                    name: "Heavy Tank Paladin".into(),
                    nautpak_uri: "nautpak://assets.kuroshio.network/units/heavy_tank_paladin.nautpak".into(),
                    unit_class: "HeavyArmor".into(),
                    creator_did: "did:atlantis:lithos-foundry".into(),
                    min_poh_score: 0.55,
                },
            ],
            spectator_stream_uri: Some("webtransport://relay.kuroshio.mesh:4433/stadium/01".into()),
            active_combatant_count: 16,
            max_capacity: 64,
        };

        // Check combat pitch and colosseum bounds
        assert!(stadium.is_in_combat_pitch(Vec3::new(100.0, 1.8, -50.0)));
        assert!(!stadium.is_in_combat_pitch(Vec3::new(220.0, 1.8, 0.0)));
        assert!(stadium.is_in_colosseum_perimeter(Vec3::new(220.0, 1.8, 0.0)));
        assert!(!stadium.is_in_colosseum_perimeter(Vec3::new(400.0, 1.8, 0.0)));

        // Anchor into Nautilus world overlay
        let overlay = AnchoredSpatialOverlay::new(
            "overlay_stadium_sf_01",
            anchor,
            SpatialOverlayKind::StadiumBattleArena(stadium),
            500.0,
        );
        let anchor_ecef = anchor.to_ecef_dvec3();
        assert!(overlay.is_camera_in_range(anchor_ecef));
        let pitch_point_enu = Vec3::new(50.0, 0.0, -30.0);
        let pitch_point_ecef = overlay.local_enu_to_ecef(pitch_point_enu);
        let roundtrip_enu = overlay.tangent_frame().ecef_to_enu(pitch_point_ecef);
        assert!((roundtrip_enu - pitch_point_enu).length() < 1e-3);
    }

    #[test]
    fn test_gods_eye_view_telemetry_layers_cockpit_and_vr_guild_marketplace() {
        let mut gods_eye = GodsEyeGlobalState::default();
        assert_eq!(gods_eye.active_layers.len(), 6);
        assert!(gods_eye.entities.len() >= 10);
        assert!(gods_eye.total_guild_bounty_pool_cyan > 5_000.0);

        // 1. Toggle Aviation ADS-B layer off and back on
        let count_without_adsb = gods_eye.toggle_layer(GodsEyeLayerKind::AviationAdsB, false);
        assert!(count_without_adsb < gods_eye.entities.len());
        let count_all = gods_eye.toggle_layer(GodsEyeLayerKind::AviationAdsB, true);
        assert_eq!(count_all, gods_eye.entities.len());

        // 2. Step kinematics and verify aircraft / satellite ECEF positions advance
        let initial_ecef = gods_eye.entities[0].ecef;
        gods_eye.step_telemetry_kinematics(2.0);
        assert!(gods_eye.entities[0].ecef.distance(initial_ecef) > 100.0);

        // 3. Lock Cockpit Ride-Along onto an aircraft
        let locked = gods_eye
            .lock_cockpit_or_guild_target("adsb_nh106_hnd_lax")
            .expect("Must lock aircraft");
        let (eye_ecef, look_ecef, up_vec) = locked.compute_cockpit_ride_along_pose();
        assert!(eye_ecef.distance(look_ecef) > 200.0);
        assert!((up_vec.length() - 1.0).abs() < 1e-2);
        assert_eq!(
            gods_eye.camera_mode,
            GodsEyeCameraMode::CockpitRideAlong {
                entity_id: "adsb_nh106_hnd_lax".into()
            }
        );

        // 4. Lock onto a VR Guild Marketplace Storefront
        gods_eye
            .lock_cockpit_or_guild_target("guild_shibuya_vr_bazaar")
            .expect("Must lock VR Guild Bazaar");
        assert_eq!(
            gods_eye.camera_mode,
            GodsEyeCameraMode::VrGuildStorefront {
                entity_id: "guild_shibuya_vr_bazaar".into()
            }
        );

        // 5. Claim a Guild Bounty on a tracked maritime vessel
        let reward = gods_eye
            .claim_entity_guild_bounty("ais_kuroshio_vanguard", "did:atlantis:guild-house-storm")
            .expect("Bounty claim must succeed");
        assert_eq!(reward, 1_250.0);
        // Second claim on same target should return None
        assert!(gods_eye
            .claim_entity_guild_bounty("ais_kuroshio_vanguard", "did:atlantis:guild-house-flame")
            .is_none());

        // 6. Voice / AI Query filter
        let matched = gods_eye.execute_gods_eye_query("starlink");
        assert_eq!(matched.as_deref(), Some("tle_starlink_gyre_77"));
    }

    #[test]
    fn test_solar_ephemeris_ecef_unit_vector() {
        let noon_equinox_ts = 1_710_936_000; // 2024-03-20T12:00:00Z
        let sun_ecef = SolarEphemeris::compute_sun_direction_ecef(noon_equinox_ts);
        assert!((sun_ecef.length() - 1.0).abs() < 1e-12);

        let tokyo = Wgs84GeoCoord::new(35.6762, 139.6503, 40.0);
        let (elev_deg, azim_deg) =
            SolarEphemeris::compute_local_sun_elevation_azimuth(tokyo, noon_equinox_ts);
        assert!(elev_deg >= -90.0 && elev_deg <= 90.0);
        assert!(azim_deg >= 0.0 && azim_deg < 360.0);

        let evening_ts = noon_equinox_ts + 21_600;
        let sun_evening = SolarEphemeris::compute_sun_direction_ecef(evening_ts);
        assert!((sun_evening.length() - 1.0).abs() < 1e-12);
        assert!(sun_ecef.dot(sun_evening).abs() < 0.2);
    }

    #[test]
    fn test_atlantis_cinema_theater_overlay_geodesy_and_rooms() {
        let overlay = AnchoredSpatialOverlay::atlantis_cinema_theater_overlay();
        assert_eq!(overlay.anchor_ecef, ATLANTIS_HOME.to_ecef_dvec3());
        match overlay.overlay_kind {
            SpatialOverlayKind::ClubBuildingNode(club) => {
                assert!(club.interior_rooms.iter().any(|r| matches!(
                    r.room_type,
                    BuildingRoomType::RadioBroadcastBooth { .. }
                )));
                assert!(club.interior_rooms.iter().any(|r| matches!(
                    &r.room_type,
                    BuildingRoomType::CinemaTheaterHall {
                        cinema_endpoint_url,
                        embed_endpoint_url,
                        is_screening_live,
                        ..
                    } if cinema_endpoint_url == "http://127.0.0.1:8085/tr7n7t7"
                        && embed_endpoint_url == "http://127.0.0.1:8085/tr7n7t7/embed"
                        && *is_screening_live
                )));
            }
            _ => panic!("Expected ClubBuildingNode overlay"),
        }
    }
}
