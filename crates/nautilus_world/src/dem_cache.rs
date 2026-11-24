//! Pure-Rust Non-Blocking DEM Tile Cache (`AsyncDemTileCache`, `NAUTDEM1` + FNV-1a-64)
//!
//! Designed for `wasm32-unknown-unknown` and native targets with zero extra crate dependencies.
//! On native targets when `with_disk_cache(dir)` is configured, tiles persist as `.ndem` binary
//! files (`NAUTDEM1` magic + FNV-1a-64 checksum) indexed by `dem_cache_manifest.json` under an LRU
//! byte budget. On `wasm32`, the browser hosts OPFS/IndexedDB persistence and feeds verified bytes
//! via `ingest_ndem_bytes`.

use crate::ElevationSampler;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

pub const NDEM_MAGIC: [u8; 8] = *b"NAUTDEM1";
#[cfg(not(target_arch = "wasm32"))]
const DEM_MANIFEST_FILE: &str = "dem_cache_manifest.json";

#[inline]
pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Encodes a DEM height grid (`grid_dim x grid_dim` meters) into `NAUTDEM1` with trailing FNV-1a-64.
pub fn encode_dem_binary(grid_dim: usize, revision: u64, heights_m: &[f32]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(8 + 4 + 8 + heights_m.len() * 4 + 8);
    buf.extend_from_slice(&NDEM_MAGIC);
    buf.extend_from_slice(&(grid_dim as u32).to_le_bytes());
    buf.extend_from_slice(&revision.to_le_bytes());
    for &h in heights_m {
        buf.extend_from_slice(&h.to_le_bytes());
    }
    let checksum = fnv1a_64(&buf);
    buf.extend_from_slice(&checksum.to_le_bytes());
    buf
}

/// Decodes and verifies a `NAUTDEM1` binary tile payload, returning `(grid_dim, revision, heights_m)`.
pub fn decode_dem_binary(bytes: &[u8]) -> Option<(usize, u64, Vec<f32>)> {
    if bytes.len() < 28 || bytes[..8] != NDEM_MAGIC {
        return None;
    }
    let expected_sum = u64::from_le_bytes(bytes[bytes.len() - 8..].try_into().ok()?);
    let actual_sum = fnv1a_64(&bytes[..bytes.len() - 8]);
    if expected_sum != actual_sum {
        return None;
    }
    let grid_dim = u32::from_le_bytes(bytes[8..12].try_into().ok()?) as usize;
    let revision = u64::from_le_bytes(bytes[12..20].try_into().ok()?);
    if grid_dim < 2 {
        return None;
    }
    let expected_floats = grid_dim.checked_mul(grid_dim)?;
    let expected_bytes = expected_floats.checked_mul(4)?;
    let data_slice = &bytes[20..bytes.len() - 8];
    if data_slice.len() != expected_bytes {
        return None;
    }
    let mut heights = Vec::with_capacity(expected_floats);
    for chunk in data_slice.chunks_exact(4) {
        let h = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        if !h.is_finite() {
            return None;
        }
        heights.push(h);
    }
    Some((grid_dim, revision, heights))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DemTileKey {
    pub level: u8,
    pub x: u32,
    pub y: u32,
}

impl DemTileKey {
    pub fn file_name(&self) -> String {
        format!("L{}_X{}_Y{}.ndem", self.level, self.x, self.y)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DemTileState {
    Pending,
    Ready { grid_dim: usize, heights_m: Vec<f32> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DemTileCacheEntry {
    pub state: DemTileState,
    pub last_accessed_tick: u64,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskTileIndexEntry {
    pub key: DemTileKey,
    pub file_name: String,
    pub byte_size: u64,
    pub last_accessed_tick: u64,
    pub revision: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemCacheStats {
    pub ram_hits: u64,
    pub disk_hits: u64,
    pub procedural_fallbacks: u64,
    pub evictions: u64,
    pub ingests: u64,
    pub bytes_on_disk: u64,
}

/// Non-blocking DEM tile cache that queues missing tiles without stalling render/physics frames.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncDemTileCache {
    pub tiles: HashMap<DemTileKey, DemTileCacheEntry>,
    pub pending_fetch_queue: VecDeque<DemTileKey>,
    pub max_cached_tiles: usize,
    pub max_disk_bytes: u64,
    pub current_tick: u64,
    pub global_revision: u64,
    pub disk_cache_dir: Option<String>,
    pub disk_index: HashMap<String, DiskTileIndexEntry>,
    pub stats: DemCacheStats,
}

impl Default for AsyncDemTileCache {
    fn default() -> Self {
        Self::new(512)
    }
}

impl AsyncDemTileCache {
    pub fn new(max_cached_tiles: usize) -> Self {
        Self {
            tiles: HashMap::new(),
            pending_fetch_queue: VecDeque::new(),
            max_cached_tiles: max_cached_tiles.max(16),
            max_disk_bytes: 128 * 1024 * 1024,
            current_tick: 0,
            global_revision: 0,
            disk_cache_dir: None,
            disk_index: HashMap::new(),
            stats: DemCacheStats::default(),
        }
    }

    pub fn with_disk_cache(mut self, path: impl Into<String>) -> Self {
        self.disk_cache_dir = Some(path.into());
        #[cfg(not(target_arch = "wasm32"))]
        self.load_disk_manifest();
        self
    }

    pub fn with_disk_budget(mut self, max_disk_bytes: u64) -> Self {
        self.max_disk_bytes = max_disk_bytes.max(1024);
        self
    }

    #[inline]
    pub fn advance_tick(&mut self) {
        self.current_tick = self.current_tick.wrapping_add(1);
    }

    pub fn tile_revision(&self, key: &DemTileKey) -> u64 {
        self.tiles.get(key).map(|e| e.revision).unwrap_or(0)
    }

    pub fn is_ready(&self, key: &DemTileKey) -> bool {
        matches!(
            self.tiles.get(key),
            Some(DemTileCacheEntry {
                state: DemTileState::Ready { .. },
                ..
            })
        )
    }

    pub fn cached_tile_count(&self) -> usize {
        self.tiles
            .values()
            .filter(|e| matches!(e.state, DemTileState::Ready { .. }))
            .count()
    }

    /// Touches a tile in RAM or queues it for non-blocking background fetch. Returns `true` if ready.
    pub fn touch_or_queue(&mut self, key: DemTileKey) -> bool {
        let tick = self.current_tick;
        if let Some(entry) = self.tiles.get_mut(&key) {
            entry.last_accessed_tick = tick;
            if matches!(entry.state, DemTileState::Ready { .. }) {
                self.stats.ram_hits = self.stats.ram_hits.saturating_add(1);
                return true;
            }
            return false;
        }

        if self.tiles.len() >= self.max_cached_tiles {
            self.evict_lru(self.max_cached_tiles / 8 + 1);
        }

        self.tiles.insert(
            key,
            DemTileCacheEntry {
                state: DemTileState::Pending,
                last_accessed_tick: tick,
                revision: 0,
            },
        );
        if self.pending_fetch_queue.len() < self.max_cached_tiles {
            self.pending_fetch_queue.push_back(key);
        }
        false
    }

    /// Samples bilinearly interpolated height if ready, or queues fetch and falls back to `sampler`.
    pub fn request_or_sample_height(
        &mut self,
        key: &DemTileKey,
        lat_deg: f64,
        lon_deg: f64,
        u_frac: f64,
        v_frac: f64,
        sampler: &ElevationSampler,
    ) -> f64 {
        let tick = self.current_tick;
        if let Some(entry) = self.tiles.get_mut(key) {
            entry.last_accessed_tick = tick;
            if let DemTileState::Ready {
                grid_dim,
                ref heights_m,
            } = entry.state
            {
                self.stats.ram_hits = self.stats.ram_hits.saturating_add(1);
                if grid_dim >= 2 && heights_m.len() == grid_dim * grid_dim {
                    let gx = u_frac.clamp(0.0, 1.0) * (grid_dim - 1) as f64;
                    let gy = v_frac.clamp(0.0, 1.0) * (grid_dim - 1) as f64;
                    let x0 = (gx.floor() as usize).min(grid_dim - 2);
                    let y0 = (gy.floor() as usize).min(grid_dim - 2);
                    let tx = gx - x0 as f64;
                    let ty = gy - y0 as f64;

                    let h00 = heights_m[y0 * grid_dim + x0] as f64;
                    let h10 = heights_m[y0 * grid_dim + (x0 + 1)] as f64;
                    let h01 = heights_m[(y0 + 1) * grid_dim + x0] as f64;
                    let h11 = heights_m[(y0 + 1) * grid_dim + (x0 + 1)] as f64;

                    let h0 = h00 + (h10 - h00) * tx;
                    let h1 = h01 + (h11 - h01) * tx;
                    return h0 + (h1 - h0) * ty;
                }
            }
            self.stats.procedural_fallbacks = self.stats.procedural_fallbacks.saturating_add(1);
            return sampler.sample_elevation_meters(lat_deg, lon_deg);
        }

        if self.tiles.len() >= self.max_cached_tiles {
            self.evict_lru(self.max_cached_tiles / 8 + 1);
        }
        self.tiles.insert(
            *key,
            DemTileCacheEntry {
                state: DemTileState::Pending,
                last_accessed_tick: tick,
                revision: 0,
            },
        );
        self.pending_fetch_queue.push_back(*key);
        self.stats.procedural_fallbacks = self.stats.procedural_fallbacks.saturating_add(1);
        sampler.sample_elevation_meters(lat_deg, lon_deg)
    }

    pub fn ingest_tile(
        &mut self,
        key: DemTileKey,
        grid_dim: usize,
        heights_m: Vec<f32>,
    ) -> Option<u64> {
        let expected = grid_dim.checked_mul(grid_dim)?;
        if grid_dim < 2 || heights_m.len() != expected || !heights_m.iter().all(|h| h.is_finite()) {
            return None;
        }
        if !self.tiles.contains_key(&key) && self.tiles.len() >= self.max_cached_tiles {
            self.evict_lru(self.max_cached_tiles / 8 + 1);
        }

        self.global_revision = self.global_revision.wrapping_add(1);
        let rev = self.global_revision;
        let tick = self.current_tick;
        self.stats.ingests = self.stats.ingests.saturating_add(1);

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref dir) = self.disk_cache_dir {
            let file_name = key.file_name();
            let full_path = std::path::Path::new(dir).join(&file_name);
            let encoded = encode_dem_binary(grid_dim, rev, &heights_m);
            if std::fs::create_dir_all(dir).is_ok() && std::fs::write(&full_path, &encoded).is_ok()
            {
                let byte_size = encoded.len() as u64;
                if let Some(prev) = self.disk_index.insert(
                    file_name.clone(),
                    DiskTileIndexEntry {
                        key,
                        file_name: file_name.clone(),
                        byte_size,
                        last_accessed_tick: tick,
                        revision: rev,
                    },
                ) {
                    self.stats.bytes_on_disk =
                        self.stats.bytes_on_disk.saturating_sub(prev.byte_size);
                }
                self.stats.bytes_on_disk = self.stats.bytes_on_disk.saturating_add(byte_size);
                self.prune_disk_budget(Some(&file_name));
                self.save_disk_manifest();
            }
        }

        self.tiles.insert(
            key,
            DemTileCacheEntry {
                state: DemTileState::Ready {
                    grid_dim,
                    heights_m,
                },
                last_accessed_tick: tick,
                revision: rev,
            },
        );
        Some(rev)
    }

    pub fn ingest_ndem_bytes(&mut self, key: DemTileKey, bytes: &[u8]) -> Option<u64> {
        let (grid_dim, _rev, heights_m) = decode_dem_binary(bytes)?;
        self.ingest_tile(key, grid_dim, heights_m)
    }

    pub fn drain_pending_fetches(&mut self, max_count: usize) -> Vec<DemTileKey> {
        let n = max_count.min(self.pending_fetch_queue.len());
        self.pending_fetch_queue.drain(..n).collect()
    }

    pub fn evict_lru(&mut self, count: usize) {
        let mut candidates: Vec<(DemTileKey, u64)> = self
            .tiles
            .iter()
            .map(|(k, v)| (*k, v.last_accessed_tick))
            .collect();
        candidates.sort_by_key(|&(_, tick)| tick);
        for (key, _) in candidates.into_iter().take(count) {
            self.tiles.remove(&key);
            self.stats.evictions = self.stats.evictions.saturating_add(1);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn try_load_from_disk(&mut self, key: &DemTileKey) -> bool {
        let Some(ref dir) = self.disk_cache_dir else {
            return false;
        };
        let file_name = key.file_name();
        let full_path = std::path::Path::new(dir).join(&file_name);
        let Ok(bytes) = std::fs::read(&full_path) else {
            return false;
        };
        let Some((grid_dim, rev, heights_m)) = decode_dem_binary(&bytes) else {
            return false;
        };

        if !self.tiles.contains_key(key) && self.tiles.len() >= self.max_cached_tiles {
            self.evict_lru(self.max_cached_tiles / 8 + 1);
        }

        let tick = self.current_tick;
        self.stats.disk_hits = self.stats.disk_hits.saturating_add(1);
        self.global_revision = self.global_revision.max(rev);

        let entry = self
            .disk_index
            .entry(file_name.clone())
            .or_insert_with(|| DiskTileIndexEntry {
                key: *key,
                file_name,
                byte_size: bytes.len() as u64,
                last_accessed_tick: tick,
                revision: rev,
            });
        entry.last_accessed_tick = tick;

        self.tiles.insert(
            *key,
            DemTileCacheEntry {
                state: DemTileState::Ready {
                    grid_dim,
                    heights_m,
                },
                last_accessed_tick: tick,
                revision: rev,
            },
        );
        true
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn load_disk_manifest(&mut self) {
        let Some(ref dir) = self.disk_cache_dir else {
            return;
        };
        let manifest_path = std::path::Path::new(dir).join(DEM_MANIFEST_FILE);
        let Ok(raw) = std::fs::read_to_string(manifest_path) else {
            return;
        };
        self.disk_index.clear();
        self.stats.bytes_on_disk = 0;
        for entry in parse_manifest_json(&raw) {
            self.stats.bytes_on_disk = self.stats.bytes_on_disk.saturating_add(entry.byte_size);
            self.disk_index.insert(entry.file_name.clone(), entry);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_disk_manifest(&self) {
        let Some(ref dir) = self.disk_cache_dir else {
            return;
        };
        if std::fs::create_dir_all(dir).is_err() {
            return;
        }
        let manifest_path = std::path::Path::new(dir).join(DEM_MANIFEST_FILE);
        let tmp_path = std::path::Path::new(dir).join(format!("{DEM_MANIFEST_FILE}.tmp"));
        let mut entries: Vec<&DiskTileIndexEntry> = self.disk_index.values().collect();
        entries.sort_by(|a, b| a.file_name.cmp(&b.file_name));

        let mut json = String::from("{\"entries\":[");
        for (idx, e) in entries.iter().enumerate() {
            if idx > 0 {
                json.push(',');
            }
            json.push_str(&format!(
                "{{\"level\":{},\"x\":{},\"y\":{},\"file_name\":\"{}\",\"byte_size\":{},\"last_accessed_tick\":{},\"revision\":{}}}",
                e.key.level, e.key.x, e.key.y, e.file_name, e.byte_size, e.last_accessed_tick, e.revision
            ));
        }
        json.push_str("]}\n");

        if std::fs::write(&tmp_path, json).is_ok() {
            let _ = std::fs::rename(&tmp_path, &manifest_path);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn prune_disk_budget(&mut self, protected_file: Option<&str>) {
        let Some(ref dir) = self.disk_cache_dir else {
            return;
        };
        if self.stats.bytes_on_disk <= self.max_disk_bytes {
            return;
        }
        let mut entries: Vec<DiskTileIndexEntry> = self.disk_index.values().cloned().collect();
        entries.sort_by_key(|e| e.last_accessed_tick);
        for item in entries {
            if self.stats.bytes_on_disk <= self.max_disk_bytes {
                break;
            }
            if protected_file == Some(item.file_name.as_str()) {
                continue;
            }
            let _ = std::fs::remove_file(std::path::Path::new(dir).join(&item.file_name));
            self.disk_index.remove(&item.file_name);
            self.stats.bytes_on_disk = self.stats.bytes_on_disk.saturating_sub(item.byte_size);
            self.stats.evictions = self.stats.evictions.saturating_add(1);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_manifest_json(raw: &str) -> Vec<DiskTileIndexEntry> {
    let mut out = Vec::new();
    let mut cursor = raw;
    while let Some(start) = cursor.find("{\"level\"") {
        let rest = &cursor[start..];
        let Some(end) = rest.find('}') else { break };
        let obj = &rest[1..end];
        let mut level = None;
        let mut x = None;
        let mut y = None;
        let mut file_name = None;
        let mut byte_size = None;
        let mut tick = None;
        let mut rev = None;
        for pair in obj.split(',') {
            let Some((k, v)) = pair.split_once(':') else {
                continue;
            };
            let k = k.trim().trim_matches('"');
            let v = v.trim().trim_matches('"');
            match k {
                "level" => level = v.parse::<u8>().ok(),
                "x" => x = v.parse::<u32>().ok(),
                "y" => y = v.parse::<u32>().ok(),
                "file_name" => file_name = Some(v.to_string()),
                "byte_size" => byte_size = v.parse::<u64>().ok(),
                "last_accessed_tick" => tick = v.parse::<u64>().ok(),
                "revision" => rev = v.parse::<u64>().ok(),
                _ => {}
            }
        }
        if let (Some(level), Some(x), Some(y), Some(byte_size), Some(tick), Some(rev)) =
            (level, x, y, byte_size, tick, rev)
        {
            let key = DemTileKey { level, x, y };
            out.push(DiskTileIndexEntry {
                file_name: file_name.unwrap_or_else(|| key.file_name()),
                key,
                byte_size,
                last_accessed_tick: tick,
                revision: rev,
            });
        }
        cursor = &rest[end + 1..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ElevationProviderSource;

    #[test]
    fn ndem_binary_roundtrip_and_corruption_rejection() {
        let heights = vec![10.5f32, 12.0, 14.25, 16.0];
        let mut encoded = encode_dem_binary(2, 7, &heights);
        let (dim, rev, decoded) = decode_dem_binary(&encoded).expect("valid ndem");
        assert_eq!(dim, 2);
        assert_eq!(rev, 7);
        assert_eq!(decoded, heights);

        // Corrupt a single payload byte
        encoded[22] ^= 0x01;
        assert!(decode_dem_binary(&encoded).is_none());

        // Reject wrong magic
        let mut bad_magic = encode_dem_binary(2, 1, &heights);
        bad_magic[0] = b'X';
        assert!(decode_dem_binary(&bad_magic).is_none());

        // Reject truncated buffer
        assert!(decode_dem_binary(&encoded[..10]).is_none());
    }

    #[test]
    fn non_blocking_request_ingest_and_ram_lru_eviction() {
        let mut cache = AsyncDemTileCache::new(16);
        let sampler = ElevationSampler::new(ElevationProviderSource::SyntheticTestSurface);
        let first_key = DemTileKey {
            level: 4,
            x: 1,
            y: 2,
        };

        let h_fallback = cache.request_or_sample_height(&first_key, 29.61, -95.19, 0.5, 0.5, &sampler);
        assert!((h_fallback - sampler.sample_elevation_meters(29.61, -95.19)).abs() < 1e-6);
        assert_eq!(cache.stats.procedural_fallbacks, 1);
        assert_eq!(cache.drain_pending_fetches(8), vec![first_key]);

        let rev = cache
            .ingest_tile(first_key, 2, vec![10.0, 20.0, 30.0, 40.0])
            .expect("ingest valid");
        assert_eq!(rev, 1);
        let h_ready = cache.request_or_sample_height(&first_key, 29.61, -95.19, 0.5, 0.5, &sampler);
        assert!((h_ready - 25.0).abs() < 1e-6);
        assert_eq!(cache.stats.ram_hits, 1);

        // Exceed max_cached_tiles (16) and verify LRU eviction fires cleanly
        for i in 1..=20u32 {
            cache.advance_tick();
            let k = DemTileKey {
                level: 5,
                x: i,
                y: i,
            };
            cache.ingest_tile(k, 2, vec![i as f32; 4]).unwrap();
        }
        assert!(cache.stats.evictions > 0);
        assert!(cache.tiles.len() <= 16);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn disk_persistence_manifest_reload_and_byte_budget_pruning() {
        let temp_dir = std::env::temp_dir().join(format!(
            "nautilus_dem_cache_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);

        let dir_str = temp_dir.to_string_lossy().to_string();
        let encoded_bytes = encode_dem_binary(2, 1, &[1.0, 2.0, 3.0, 4.0]).len() as u64;
        // Budget enough for 2 tiles (44 bytes each = 88) plus margin under 1024 minimum?
        // with_disk_budget enforces min 1024 bytes, so ingest 25 tiles (~1100 bytes > 1024) to trigger pruning
        let mut cache = AsyncDemTileCache::new(64)
            .with_disk_cache(&dir_str)
            .with_disk_budget(1024);

        for i in 0..30u32 {
            cache.advance_tick();
            let k = DemTileKey {
                level: 3,
                x: i,
                y: 0,
            };
            let _ = encoded_bytes;
            cache.ingest_tile(k, 2, vec![i as f32; 4]).unwrap();
        }
        assert!(cache.stats.bytes_on_disk <= 1024);
        assert!(cache.stats.evictions > 0);

        let latest_key = DemTileKey {
            level: 3,
            x: 29,
            y: 0,
        };
        let mut reloaded = AsyncDemTileCache::new(64)
            .with_disk_cache(&dir_str)
            .with_disk_budget(1024);
        assert!(!reloaded.disk_index.is_empty());
        assert!(reloaded.try_load_from_disk(&latest_key));
        assert!(reloaded.is_ready(&latest_key));
        assert_eq!(reloaded.stats.disk_hits, 1);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
