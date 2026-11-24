//! Pure-Rust `NAUTMESH` v1 Binary Mesh Cache Codec & Byte-Budget LRU Store.
//!
//! Byte-for-byte compatible with the browser client OPFS/IndexedDB `NAUTMESH` header,
//! `u32` version + float count, little-endian `f32` vertex payload, and trailing FNV-1a-64 checksum.

use crate::dem_cache::fnv1a_64;
use std::collections::{HashMap, VecDeque};

pub const NAUTMESH_MAGIC: [u8; 8] = *b"NAUTMESH";
pub const NAUTMESH_VERSION: u32 = 1;

/// Encodes a vertex float slice into a `NAUTMESH` v1 container with trailing FNV-1a-64 checksum.
pub fn encode_mesh_binary(floats: &[f32]) -> Vec<u8> {
    let payload_bytes = floats.len() * 4;
    let mut buf = Vec::with_capacity(16 + payload_bytes + 8);
    buf.extend_from_slice(&NAUTMESH_MAGIC);
    buf.extend_from_slice(&NAUTMESH_VERSION.to_le_bytes());
    buf.extend_from_slice(&(floats.len() as u32).to_le_bytes());
    for &f in floats {
        buf.extend_from_slice(&f.to_le_bytes());
    }
    let checksum = fnv1a_64(&buf);
    buf.extend_from_slice(&checksum.to_le_bytes());
    buf
}

/// Decodes and verifies a `NAUTMESH` v1 container, returning `None` if corrupt or malformed.
pub fn decode_mesh_binary(bytes: &[u8]) -> Option<Vec<f32>> {
    if bytes.len() < 24 || bytes[..8] != NAUTMESH_MAGIC {
        return None;
    }
    let version = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
    if version != NAUTMESH_VERSION {
        return None;
    }
    let float_count = u32::from_le_bytes(bytes[12..16].try_into().ok()?) as usize;
    let payload_bytes = float_count.checked_mul(4)?;
    if bytes.len() != 24 + payload_bytes {
        return None;
    }
    let expected = u64::from_le_bytes(bytes[16 + payload_bytes..].try_into().ok()?);
    if fnv1a_64(&bytes[..16 + payload_bytes]) != expected {
        return None;
    }
    let mut out = Vec::with_capacity(float_count);
    for chunk in bytes[16..16 + payload_bytes].chunks_exact(4) {
        out.push(f32::from_le_bytes(chunk.try_into().ok()?));
    }
    Some(out)
}

/// Deterministic LRU cache of verified `NAUTMESH` binary blobs bounded by `max_bytes`.
pub struct NautilusMeshLruCache {
    max_bytes: usize,
    used_bytes: usize,
    entries: HashMap<String, Vec<u8>>,
    lru: VecDeque<String>,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}

impl NautilusMeshLruCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes: max_bytes.max(1024),
            used_bytes: 0,
            entries: HashMap::new(),
            lru: VecDeque::new(),
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    pub fn insert_floats(&mut self, key: impl Into<String>, floats: &[f32]) -> bool {
        let blob = encode_mesh_binary(floats);
        self.insert_encoded(key, blob)
    }

    pub fn insert_encoded(&mut self, key: impl Into<String>, blob: Vec<u8>) -> bool {
        if decode_mesh_binary(&blob).is_none() || blob.len() > self.max_bytes {
            return false;
        }
        let key = key.into();
        if let Some(prev) = self.entries.remove(&key) {
            self.used_bytes -= prev.len();
            self.lru.retain(|k| k != &key);
        }
        while self.used_bytes + blob.len() > self.max_bytes {
            let Some(oldest) = self.lru.pop_front() else {
                break;
            };
            if let Some(removed) = self.entries.remove(&oldest) {
                self.used_bytes -= removed.len();
                self.evictions += 1;
            }
        }
        self.used_bytes += blob.len();
        self.lru.push_back(key.clone());
        self.entries.insert(key, blob);
        true
    }

    pub fn get_floats(&mut self, key: &str) -> Option<Vec<f32>> {
        let decoded = self.entries.get(key).and_then(|b| decode_mesh_binary(b));
        if decoded.is_some() {
            self.hits += 1;
            self.lru.retain(|k| k != key);
            self.lru.push_back(key.to_string());
        } else {
            self.misses += 1;
        }
        decoded
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nautmesh_roundtrip_corruption_and_lru_eviction() {
        let sample = vec![1.0_f32, -2.5, 3.25, 0.0, 42.125];
        let encoded = encode_mesh_binary(&sample);
        assert_eq!(decode_mesh_binary(&encoded).as_deref(), Some(sample.as_slice()));

        let mut corrupt = encoded.clone();
        corrupt[17] ^= 0x80;
        assert!(decode_mesh_binary(&corrupt).is_none());
        let mut bad_magic = encoded.clone();
        bad_magic[0] = b'X';
        assert!(decode_mesh_binary(&bad_magic).is_none());

        let mut cache = NautilusMeshLruCache::new(1024);
        let chunk = vec![7.0_f32; 120]; // 480 + 24 = 504 bytes each
        assert!(cache.insert_floats("mesh_a", &chunk));
        assert!(cache.insert_floats("mesh_b", &chunk));
        assert!(cache.get_floats("mesh_a").is_some()); // touch mesh_a so mesh_b is LRU
        assert!(cache.insert_floats("mesh_c", &chunk));
        assert!(cache.get_floats("mesh_a").is_some());
        assert!(cache.get_floats("mesh_b").is_none());
        assert!(cache.get_floats("mesh_c").is_some());
        assert_eq!(cache.evictions, 1);
    }
}
