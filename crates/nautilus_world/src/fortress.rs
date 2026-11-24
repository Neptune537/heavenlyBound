//! Canonical geography for the Kuroshio estate in the Atlantis play sector.

use crate::Wgs84GeoCoord;

/// Play-sector origin. The building's existing 30 × 32 m footprint is centered
/// 28 m north of this point. The land is used as an in-game site.
pub const KUROSHIO_FORTRESS_SITE: Wgs84GeoCoord = Wgs84GeoCoord::new(29.62450, -95.19096, 0.0);
pub const KUROSHIO_FORTRESS_NAME: &str = "Kuroshio Fortress";

pub fn building_center() -> Wgs84GeoCoord {
    let frame = crate::LocalTangentFrame::new(KUROSHIO_FORTRESS_SITE);
    Wgs84GeoCoord::from_ecef(frame.enu_to_ecef(glam::Vec3::new(0.0, 0.0, 28.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AnchoredSpatialOverlay;

    #[test]
    fn regional_elevation_grid_covers_the_translated_playfield() {
        let dem: serde_json::Value = serde_json::from_str(include_str!(
            "../../../dist/assets/kuroshio-fortress-terrain-v1.json"
        ))
        .unwrap();
        let bounds = dem["bounds"].as_array().unwrap();
        let frame = crate::LocalTangentFrame::new(KUROSHIO_FORTRESS_SITE);
        assert_eq!(dem["heights"].as_array().unwrap().len(), 128 * 128);
        for (x, z) in [
            (-700.0, -700.0),
            (700.0, -700.0),
            (-700.0, 700.0),
            (700.0, 700.0),
        ] {
            let geo = Wgs84GeoCoord::from_ecef(frame.enu_to_ecef(glam::Vec3::new(x, 0.0, z)));
            assert!(geo.lon_deg > bounds[0].as_f64().unwrap());
            assert!(geo.lat_deg > bounds[1].as_f64().unwrap());
            assert!(geo.lon_deg < bounds[2].as_f64().unwrap());
            assert!(geo.lat_deg < bounds[3].as_f64().unwrap());
        }
        assert_eq!(
            AnchoredSpatialOverlay::team7_headquarters_office().anchor_geo,
            building_center()
        );
    }
}
