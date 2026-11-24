//! Pure-Rust Atlantis regional USGS NAIP imagery & 3DEP Float32 DEM utility.
//! Replaces legacy `scripts/prepare_atlantis_region.py`.
//! Supports `--verify-local` to validate existing regional DEM/JPG/manifest assets offline
//! as well as live USGS ArcGIS REST export download & Float32 baseline TIFF decoding.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const ANCHOR_LAT: f64 = 29.614699;
const ANCHOR_LON: f64 = -95.19318;
const DEM_SIZE: usize = 257;
const HALF_SIZES_M: [u32; 3] = [2000, 8000, 32000];
const IMAGERY_SERVICE: &str =
    "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer";
const ELEVATION_SERVICE: &str =
    "https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Anchor {
    lat: f64,
    lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RegionLayer {
    half_size_m: u32,
    bounds: [f64; 4],
    image: String,
    dem: String,
    imagery_request: String,
    elevation_request: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RegionManifest {
    anchor: Anchor,
    layers: Vec<RegionLayer>,
    #[serde(default)]
    prepared_utc: String,
    imagery_credit: String,
    imagery_service: String,
    elevation_service: String,
    note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DemGrid {
    bounds: [f64; 4],
    width: usize,
    height: usize,
    heights: Vec<f64>,
    #[serde(default)]
    source: String,
}

fn bounds_for_half_size(lat: f64, lon: f64, half_size_m: f64) -> [f64; 4] {
    let meters_per_deg_lat = 111_132.0;
    let meters_per_deg_lon = 111_320.0 * lat.to_radians().cos();
    let d_lon = half_size_m / meters_per_deg_lon;
    let d_lat = half_size_m / meters_per_deg_lat;
    [lon - d_lon, lat - d_lat, lon + d_lon, lat + d_lat]
}

fn pct_encode_bbox(bounds: [f64; 4]) -> String {
    format!(
        "{}%2C{}%2C{}%2C{}",
        bounds[0], bounds[1], bounds[2], bounds[3]
    )
}

fn imagery_url(bounds: [f64; 4]) -> String {
    format!(
        "{}/exportImage?f=image&bbox={}&bboxSR=4326&imageSR=4326&size=2048%2C2048&format=jpg&adjustAspectRatio=false&interpolation=RSP_BilinearInterpolation&bandIds=0%2C1%2C2&compressionQuality=92",
        IMAGERY_SERVICE,
        pct_encode_bbox(bounds)
    )
}

fn elevation_url(bounds: [f64; 4]) -> String {
    format!(
        "{}/exportImage?f=image&bbox={}&bboxSR=4326&imageSR=4326&size={}%2C{}&format=tiff&adjustAspectRatio=false&interpolation=RSP_BilinearInterpolation&pixelType=F32&renderingRule=%7B%22rasterFunction%22%3A+%22None%22%7D",
        ELEVATION_SERVICE,
        pct_encode_bbox(bounds),
        DEM_SIZE,
        DEM_SIZE
    )
}

fn verify_local_region(region_dir: &Path) -> Result<String, String> {
    let manifest_path = region_dir.join("manifest.json");
    let raw_manifest = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("failed reading {}: {e}", manifest_path.display()))?;
    let manifest: RegionManifest = serde_json::from_str(&raw_manifest)
        .map_err(|e| format!("invalid manifest JSON: {e}"))?;

    if (manifest.anchor.lat - ANCHOR_LAT).abs() > 0.01
        || (manifest.anchor.lon - ANCHOR_LON).abs() > 0.01
    {
        return Err(format!(
            "unexpected anchor ({}, {})",
            manifest.anchor.lat, manifest.anchor.lon
        ));
    }

    let expected_sizes: Vec<u32> = HALF_SIZES_M.to_vec();
    let got_sizes: Vec<u32> = manifest.layers.iter().map(|l| l.half_size_m).collect();
    if got_sizes != expected_sizes {
        return Err(format!(
            "layer half_size_m mismatch: expected {:?}, got {:?}",
            expected_sizes, got_sizes
        ));
    }

    for layer in &manifest.layers {
        let [w, s, e, n] = layer.bounds;
        if !(w.is_finite() && s.is_finite() && e.is_finite() && n.is_finite() && w < e && s < n) {
            return Err(format!("invalid bounds {:?} for layer {}", layer.bounds, layer.half_size_m));
        }

        let jpg_path = region_dir.join(&layer.image);
        let jpg_bytes = fs::read(&jpg_path)
            .map_err(|err| format!("missing imagery {}: {err}", jpg_path.display()))?;
        if jpg_bytes.len() < 10_000 || jpg_bytes[0] != 0xFF || jpg_bytes[1] != 0xD8 {
            return Err(format!("invalid JPEG file {}", jpg_path.display()));
        }

        let dem_path = region_dir.join(&layer.dem);
        let dem_raw = fs::read_to_string(&dem_path)
            .map_err(|err| format!("missing DEM {}: {err}", dem_path.display()))?;
        let dem: DemGrid = serde_json::from_str(&dem_raw)
            .map_err(|err| format!("invalid DEM JSON {}: {err}", dem_path.display()))?;

        if dem.width != DEM_SIZE || dem.height != DEM_SIZE {
            return Err(format!(
                "unexpected DEM dimensions {}x{} in {}",
                dem.width,
                dem.height,
                dem_path.display()
            ));
        }
        if dem.heights.len() != DEM_SIZE * DEM_SIZE {
            return Err(format!(
                "expected {} samples, got {} in {}",
                DEM_SIZE * DEM_SIZE,
                dem.heights.len(),
                dem_path.display()
            ));
        }
        if !dem
            .heights
            .iter()
            .all(|&h| h.is_finite() && h > -100.0 && h < 1000.0)
        {
            return Err(format!("out-of-range DEM sample in {}", dem_path.display()));
        }
    }

    Ok(format!(
        "Verified Atlantis region at {} ({} layers, {}x{} DEM grids, JPEG imagery valid)",
        region_dir.display(),
        manifest.layers.len(),
        DEM_SIZE,
        DEM_SIZE
    ))
}

#[derive(Clone, Copy)]
enum Endian {
    Little,
    Big,
}

fn read_u16(bytes: &[u8], off: usize, end: Endian) -> Result<u16, String> {
    let slice: [u8; 2] = bytes
        .get(off..off + 2)
        .ok_or("TIFF out of bounds u16")?
        .try_into()
        .unwrap();
    Ok(match end {
        Endian::Little => u16::from_le_bytes(slice),
        Endian::Big => u16::from_be_bytes(slice),
    })
}

fn read_u32(bytes: &[u8], off: usize, end: Endian) -> Result<u32, String> {
    let slice: [u8; 4] = bytes
        .get(off..off + 4)
        .ok_or("TIFF out of bounds u32")?
        .try_into()
        .unwrap();
    Ok(match end {
        Endian::Little => u32::from_le_bytes(slice),
        Endian::Big => u32::from_be_bytes(slice),
    })
}

fn read_f32(bytes: &[u8], off: usize, end: Endian) -> Result<f32, String> {
    let slice: [u8; 4] = bytes
        .get(off..off + 4)
        .ok_or("TIFF out of bounds f32")?
        .try_into()
        .unwrap();
    Ok(match end {
        Endian::Little => f32::from_le_bytes(slice),
        Endian::Big => f32::from_be_bytes(slice),
    })
}

fn tiff_tag_u32_vec(
    bytes: &[u8],
    field_type: u16,
    count: usize,
    val_off: usize,
    end: Endian,
) -> Result<Vec<u32>, String> {
    let elem_size = match field_type {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 => 4,
        _ => return Err(format!("unsupported TIFF integer tag type {field_type}")),
    };
    let total_bytes = count * elem_size;
    let start = if total_bytes <= 4 {
        val_off
    } else {
        read_u32(bytes, val_off, end)? as usize
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let off = start + i * elem_size;
        let v = match elem_size {
            1 => *bytes.get(off).ok_or("TIFF out of bounds u8")? as u32,
            2 => read_u16(bytes, off, end)? as u32,
            4 => read_u32(bytes, off, end)?,
            _ => unreachable!(),
        };
        out.push(v);
    }
    Ok(out)
}

/// Decodes an uncompressed baseline IEEE-754 Float32 strip TIFF (`Compression = 1`, `SampleFormat = 3`).
fn decode_uncompressed_f32_tiff(bytes: &[u8]) -> Result<(usize, usize, Vec<f64>), String> {
    if bytes.len() < 8 {
        return Err("TIFF file too short".to_string());
    }
    let end = match &bytes[0..2] {
        b"II" => Endian::Little,
        b"MM" => Endian::Big,
        _ => return Err("invalid TIFF byte order header".to_string()),
    };
    if read_u16(bytes, 2, end)? != 42 {
        return Err("invalid TIFF magic 42".to_string());
    }
    let ifd_off = read_u32(bytes, 4, end)? as usize;
    let num_entries = read_u16(bytes, ifd_off, end)? as usize;
    let mut tags: HashMap<u16, Vec<u32>> = HashMap::new();
    for i in 0..num_entries {
        let entry_off = ifd_off + 2 + i * 12;
        let tag = read_u16(bytes, entry_off, end)?;
        let ftype = read_u16(bytes, entry_off + 2, end)?;
        let count = read_u32(bytes, entry_off + 4, end)? as usize;
        if let Ok(vals) = tiff_tag_u32_vec(bytes, ftype, count, entry_off + 8, end) {
            tags.insert(tag, vals);
        }
    }

    let width = *tags.get(&256).and_then(|v| v.first()).ok_or("missing TIFF ImageWidth")? as usize;
    let height = *tags.get(&257).and_then(|v| v.first()).ok_or("missing TIFF ImageLength")? as usize;
    let bits = *tags.get(&258).and_then(|v| v.first()).unwrap_or(&32);
    let compression = *tags.get(&259).and_then(|v| v.first()).unwrap_or(&1);
    let sample_format = *tags.get(&339).and_then(|v| v.first()).unwrap_or(&3);
    if bits != 32 || compression != 1 || sample_format != 3 {
        return Err(format!(
            "unsupported TIFF format (bits={bits}, compression={compression}, sample_format={sample_format})"
        ));
    }

    let strip_offsets = tags.get(&273).ok_or("missing TIFF StripOffsets")?;
    let strip_byte_counts = tags.get(&279).ok_or("missing TIFF StripByteCounts")?;
    let mut raw_floats = Vec::with_capacity(width * height);
    for (so, sc) in strip_offsets.iter().zip(strip_byte_counts.iter()) {
        let mut off = *so as usize;
        let end_off = off + (*sc as usize);
        while off + 4 <= end_off && raw_floats.len() < width * height {
            let val = read_f32(bytes, off, end)?;
            let rounded = if val.is_finite() {
                (val as f64 * 1000.0).round() / 1000.0
            } else {
                0.0
            };
            raw_floats.push(rounded);
            off += 4;
        }
    }
    if raw_floats.len() != width * height {
        return Err(format!(
            "expected {} floats, decoded {}",
            width * height,
            raw_floats.len()
        ));
    }
    Ok((width, height, raw_floats))
}

async fn download_atlantis_region(region_dir: &Path) -> Result<String, String> {
    fs::create_dir_all(region_dir)
        .map_err(|e| format!("failed creating {}: {e}", region_dir.display()))?;
    let client = reqwest::Client::builder()
        .user_agent("heavenlyBound-atlantis-region-rust/1.0")
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;

    let mut layers = Vec::with_capacity(HALF_SIZES_M.len());
    for half_m in HALF_SIZES_M {
        let km_tag = format!("{}km", half_m / 1000);
        let bounds = bounds_for_half_size(ANCHOR_LAT, ANCHOR_LON, half_m as f64);
        let img_url = imagery_url(bounds);
        let dem_url = elevation_url(bounds);

        let img_bytes = client
            .get(&img_url)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| format!("imagery fetch failed ({km_tag}): {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("imagery read failed ({km_tag}): {e}"))?;
        let img_name = format!("{km_tag}.jpg");
        fs::write(region_dir.join(&img_name), &img_bytes)
            .map_err(|e| format!("write {img_name}: {e}"))?;

        let tiff_bytes = client
            .get(&dem_url)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| format!("DEM fetch failed ({km_tag}): {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("DEM read failed ({km_tag}): {e}"))?;
        let (width, height, heights) = decode_uncompressed_f32_tiff(&tiff_bytes)?;
        let dem_name = format!("{km_tag}-dem.json");
        let grid = DemGrid {
            bounds,
            width,
            height,
            heights,
            source: "USGS 3DEP Elevation ImageServer (F32 GeoTIFF)".to_string(),
        };
        let dem_json = serde_json::to_vec(&grid).map_err(|e| e.to_string())?;
        fs::write(region_dir.join(&dem_name), dem_json)
            .map_err(|e| format!("write {dem_name}: {e}"))?;

        layers.push(RegionLayer {
            half_size_m: half_m,
            bounds,
            image: img_name,
            dem: dem_name,
            imagery_request: img_url,
            elevation_request: dem_url,
        });
    }

    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let manifest = RegionManifest {
        anchor: Anchor {
            lat: ANCHOR_LAT,
            lon: ANCHOR_LON,
        },
        layers,
        prepared_utc: format!("epoch:{now_secs}"),
        imagery_credit: "USGS, USDA, The National Map: Orthoimagery.".to_string(),
        imagery_service: IMAGERY_SERVICE.to_string(),
        elevation_service: ELEVATION_SERVICE.to_string(),
        note: "Aerial imagery and elevation snapshots prepared by pure-Rust lemuria_server::prepare_atlantis_region."
            .to_string(),
    };
    let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(region_dir.join("manifest.json"), manifest_json)
        .map_err(|e| format!("write manifest.json: {e}"))?;

    verify_local_region(region_dir)
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let verify_only = args.iter().any(|a| a == "--verify-local");
    let region_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist/assets/atlantis-region");

    let result = if verify_only {
        verify_local_region(&region_dir)
    } else {
        download_atlantis_region(&region_dir).await
    };
    match result {
        Ok(msg) => println!("{msg}"),
        Err(err) => {
            eprintln!("prepare_atlantis_region failed: {err}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_local_atlantis_region_succeeds() {
        let region_dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist/assets/atlantis-region");
        let summary = verify_local_region(&region_dir).expect("local atlantis-region must verify");
        assert!(summary.contains("3 layers"));
        assert!(summary.contains("257x257"));
    }

    #[test]
    fn decodes_minimal_uncompressed_f32_tiff() {
        // Minimal valid LE baseline TIFF: 2x2 Float32 strip at offset 8 + 4 + 2 + 8*12 + 4 = 110
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II");
        tiff.extend_from_slice(&42u16.to_le_bytes());
        tiff.extend_from_slice(&8u32.to_le_bytes()); // IFD at 8
        let entries: [(u16, u16, u32, u32); 7] = [
            (256, 4, 1, 2),   // ImageWidth = 2
            (257, 4, 1, 2),   // ImageLength = 2
            (258, 3, 1, 32),  // BitsPerSample = 32
            (259, 3, 1, 1),   // Compression = 1 (none)
            (273, 4, 1, 98),  // StripOffsets = 98
            (279, 4, 1, 16),  // StripByteCounts = 16
            (339, 3, 1, 3),   // SampleFormat = 3 (IEEE float)
        ];
        tiff.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        for (tag, ft, cnt, val) in entries {
            tiff.extend_from_slice(&tag.to_le_bytes());
            tiff.extend_from_slice(&ft.to_le_bytes());
            tiff.extend_from_slice(&cnt.to_le_bytes());
            tiff.extend_from_slice(&val.to_le_bytes());
        }
        tiff.extend_from_slice(&0u32.to_le_bytes()); // next IFD = 0
        assert_eq!(tiff.len(), 98);
        for v in [11.25f32, 12.5, -1.25, 0.0] {
            tiff.extend_from_slice(&v.to_le_bytes());
        }
        let (w, h, vals) = decode_uncompressed_f32_tiff(&tiff).unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(vals, vec![11.25, 12.5, -1.25, 0.0]);
    }
}
