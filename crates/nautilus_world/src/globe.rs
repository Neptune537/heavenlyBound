//! Orthographic tactical globe projection in units of Earth's equatorial radius.
//! Rotation is applied to longitude by the caller; altitude is always metres.
use crate::{Wgs84GeoCoord, WGS84_FLATTENING_F, WGS84_SEMI_MAJOR_AXIS_A};
use glam::DVec3;

/// Web globe axes: X at Greenwich, Y north, Z towards longitude -90 degrees.
pub fn globe_position(geo: Wgs84GeoCoord, equatorial_radius: f64) -> DVec3 {
    let ecef = geo.to_ecef_dvec3() * (equatorial_radius / WGS84_SEMI_MAJOR_AXIS_A);
    DVec3::new(ecef.x, ecef.z, -ecef.y)
}

#[derive(Debug, Clone, Copy)]
pub struct GlobeProjection {
    pub x: f64,
    pub y: f64,
    pub depth: f64,
    pub visible: bool,
}

pub fn project_globe(geo: Wgs84GeoCoord, tilt_radians: f64) -> GlobeProjection {
    let p = geo.to_ecef_dvec3() / WGS84_SEMI_MAJOR_AXIS_A;
    let (s, c) = tilt_radians.sin_cos();
    // View direction from the globe towards the orthographic observer.
    let direction = DVec3::new(c, 0.0, s);
    // Transform the WGS84 ellipsoid to a unit sphere for ray occlusion.
    let polar_ratio = 1.0 - WGS84_FLATTENING_F;
    let q = DVec3::new(p.x, p.y, p.z / polar_ratio);
    let d = DVec3::new(direction.x, direction.y, direction.z / polar_ratio);
    let a = d.length_squared();
    let b = q.dot(d);
    let discriminant = b * b - a * (q.length_squared() - 1.0);
    let occluded = discriminant > 0.0 && (-b + discriminant.sqrt()) / a > 1e-9;
    GlobeProjection {
        x: p.y,
        y: p.z * c - p.x * s,
        depth: geo.lat_deg.to_radians().sin() * s
            + geo.lat_deg.to_radians().cos() * geo.lon_deg.to_radians().cos() * c,
        visible: p.is_finite() && tilt_radians.is_finite() && !occluded,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tilted_home_pin_is_centered_and_antipode_hidden() {
        let home = Wgs84GeoCoord::new(29.614699, 0.0, 0.0);
        let front = project_globe(home, home.lat_deg.to_radians());
        assert!(front.visible);
        assert!(front.x.abs() < 1e-12);
        // Geodetic normals and geocentric radius differ on an ellipsoid.
        assert!(front.y.abs() < 0.004);
        assert!(!project_globe(Wgs84GeoCoord::new(-home.lat_deg, 180.0, 0.0),
            home.lat_deg.to_radians()).visible);
    }

    #[test]
    fn altitude_uses_metres_and_satellites_clear_the_limb() {
        let ground = project_globe(Wgs84GeoCoord::new(0.0, 90.0, 0.0), 0.0);
        let orbit = project_globe(Wgs84GeoCoord::new(0.0, 90.0, 400_000.0), 0.0);
        assert!((orbit.x - ground.x - 400_000.0 / WGS84_SEMI_MAJOR_AXIS_A).abs() < 1e-12);
        assert!(project_globe(Wgs84GeoCoord::new(0.0, 100.0, 400_000.0), 0.0).visible);
        assert!(!project_globe(Wgs84GeoCoord::new(0.0, 180.0, 400_000.0), 0.0).visible);
    }

    #[test]
    fn polar_radius_and_nonfinite_inputs() {
        let pole = project_globe(Wgs84GeoCoord::new(90.0, 0.0, 0.0), 0.0);
        assert!((pole.y - (1.0 - WGS84_FLATTENING_F)).abs() < 1e-12);
        assert!(!project_globe(Wgs84GeoCoord::new(f64::NAN, 0.0, 0.0), 0.0).visible);
    }

    #[test]
    fn web_and_tactical_globes_share_geometry() {
        for lat in [-90.0, -45.0, 0.0, 29.614699, 90.0] {
            for lon in [-180.0, -95.19318, 0.0, 90.0] {
                let geo = Wgs84GeoCoord::new(lat, lon, 92_000.0);
                let web = globe_position(geo, 180.0) / 180.0;
                let tactical = project_globe(geo, 0.0);
                assert!((web.z + tactical.x).abs() < 1e-12);
                assert!((web.y - tactical.y).abs() < 1e-12);
            }
        }
    }
}
