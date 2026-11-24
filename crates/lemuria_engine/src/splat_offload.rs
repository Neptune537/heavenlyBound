//! # Remote Ash Vulkan Splat-Sort Offload (`ash_compute_daemon`, port 8087)
//!
//! Dependency-free (std-only) blocking HTTP/1.1 client that ships large Gaussian-splat depth
//! sorts to the Atlantis `ash_compute_daemon` (`POST /api/v1/compute/splat-sort`) and falls back
//! to the local 4-pass radix sorter on any failure. Native targets only.
//!
//! Note: the daemon orders splats by camera *distance*; the local sorter orders by depth along
//! the camera forward axis. Both are valid back-to-front compositing approximations.

use crate::rendering_xr::{GaussianSplattingPass, SplatRadixSortEntry};
use glam::Vec3;
use serde::Deserialize;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

pub const DEFAULT_ASH_ENDPOINT: &str = "127.0.0.1:8087";
/// Below this visible-splat count the local CPU radix sort wins over a network round trip.
pub const DEFAULT_OFFLOAD_MIN_SPLATS: usize = 16_384;

#[derive(Debug, Deserialize)]
struct RemoteSortResult {
    sorted_indices: Vec<u32>,
    #[serde(default)]
    device_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplatSortSource {
    Local,
    Remote { device_name: String },
    LocalFallback { reason: String },
}

fn http_post_json(addr: &str, path: &str, body: &[u8], timeout: Duration) -> Result<Vec<u8>, String> {
    let sock = addr
        .to_socket_addrs()
        .map_err(|e| format!("resolve {addr}: {e}"))?
        .next()
        .ok_or_else(|| format!("no address for {addr}"))?;
    let mut s = TcpStream::connect_timeout(&sock, timeout).map_err(|e| format!("connect: {e}"))?;
    s.set_read_timeout(Some(timeout)).ok();
    s.set_write_timeout(Some(timeout)).ok();
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes()).map_err(|e| format!("write: {e}"))?;
    s.write_all(body).map_err(|e| format!("write: {e}"))?;
    s.flush().ok();
    let mut resp = Vec::new();
    s.read_to_end(&mut resp).map_err(|e| format!("read: {e}"))?;
    let split = resp
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("malformed HTTP response")?;
    let status_line =
        String::from_utf8_lossy(&resp[..resp.iter().position(|&b| b == b'\r').unwrap_or(0)])
            .to_string();
    if !status_line.contains(" 200") {
        return Err(format!("daemon replied: {status_line}"));
    }
    let head_txt = String::from_utf8_lossy(&resp[..split]).to_ascii_lowercase();
    let body = resp[split + 4..].to_vec();
    if head_txt.contains("transfer-encoding: chunked") {
        return dechunk(&body);
    }
    Ok(body)
}

fn dechunk(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let eol = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("bad chunk header")?;
        let size = usize::from_str_radix(String::from_utf8_lossy(&data[..eol]).trim(), 16)
            .map_err(|e| format!("bad chunk size: {e}"))?;
        data = &data[eol + 2..];
        if size == 0 {
            return Ok(out);
        }
        if data.len() < size + 2 {
            return Err("truncated chunk".into());
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}

impl GaussianSplattingPass {
    /// Sorts visible splats back-to-front, offloading to the Ash Vulkan daemon at `endpoint`
    /// (e.g. `"127.0.0.1:8087"`) when at least `min_splats` splats are visible; otherwise, or on
    /// any error, uses the local radix sorter. Results land in `self.sorted_entries`.
    pub fn sort_with_remote_offload(
        &mut self,
        endpoint: &str,
        min_splats: usize,
        camera_pos: Vec3,
        camera_forward: Vec3,
        near_clip: f32,
    ) -> SplatSortSource {
        let visible: Vec<u32> = (0..self.splats.len() as u32)
            .filter(|&i| self.splats[i as usize].opacity >= self.alpha_cull_threshold)
            .collect();
        if visible.len() < min_splats {
            self.radix_sort_by_depth(camera_pos, camera_forward, near_clip, None);
            return SplatSortSource::Local;
        }
        match self.try_remote(endpoint, &visible, camera_pos) {
            Ok((entries, device_name)) => {
                self.sorted_entries = entries;
                SplatSortSource::Remote { device_name }
            }
            Err(reason) => {
                self.radix_sort_by_depth(camera_pos, camera_forward, near_clip, None);
                SplatSortSource::LocalFallback { reason }
            }
        }
    }

    fn try_remote(
        &self,
        endpoint: &str,
        visible: &[u32],
        camera_pos: Vec3,
    ) -> Result<(Vec<SplatRadixSortEntry>, String), String> {
        let positions: Vec<[f32; 3]> = visible
            .iter()
            .map(|&i| self.splats[i as usize].position)
            .collect();
        let task = serde_json::json!({
            "task_id": "lemuria-splat-offload",
            "camera_position_ecef": [camera_pos.x as f64, camera_pos.y as f64, camera_pos.z as f64],
            "splat_positions": positions,
            "sort_back_to_front": true,
        });
        let body = serde_json::to_vec(&task).map_err(|e| e.to_string())?;
        let raw = http_post_json(
            endpoint,
            "/api/v1/compute/splat-sort",
            &body,
            Duration::from_secs(2),
        )?;
        let res: RemoteSortResult =
            serde_json::from_slice(&raw).map_err(|e| format!("decode: {e}"))?;
        if res.sorted_indices.len() != visible.len() {
            return Err(format!(
                "daemon returned {} indices for {} splats",
                res.sorted_indices.len(),
                visible.len()
            ));
        }
        let mut entries = Vec::with_capacity(visible.len());
        for (rank, &local_idx) in res.sorted_indices.iter().enumerate() {
            let orig = *visible
                .get(local_idx as usize)
                .ok_or_else(|| format!("index {local_idx} out of range"))?;
            entries.push(SplatRadixSortEntry {
                depth_key: rank as u32,
                splat_index: orig,
            });
        }
        Ok((entries, res.device_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rendering_xr::GaussianSplat3D;
    use glam::Quat;

    fn pass(n: usize) -> GaussianSplattingPass {
        let mut p = GaussianSplattingPass::new(n);
        for i in 0..n {
            p.splats.push(GaussianSplat3D::new(
                Vec3::new(0.0, 0.0, -(i as f32) - 1.0),
                Vec3::splat(0.05),
                Quat::IDENTITY,
                0.9,
                Vec3::ONE,
                0,
            ));
        }
        p
    }

    #[test]
    fn small_batches_stay_local() {
        let mut p = pass(8);
        let src = p.sort_with_remote_offload("127.0.0.1:1", 16, Vec3::ZERO, -Vec3::Z, 0.1);
        assert_eq!(src, SplatSortSource::Local);
        assert_eq!(p.sorted_entries.len(), 8);
    }

    #[test]
    fn unreachable_daemon_falls_back_locally() {
        let mut p = pass(32);
        let src = p.sort_with_remote_offload("127.0.0.1:1", 16, Vec3::ZERO, -Vec3::Z, 0.1);
        assert!(matches!(src, SplatSortSource::LocalFallback { .. }), "{src:?}");
        assert_eq!(p.sorted_entries.len(), 32);
    }

    #[test]
    fn dechunk_roundtrip() {
        assert_eq!(
            dechunk(b"3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n").unwrap(),
            b"abcde"
        );
    }
}
