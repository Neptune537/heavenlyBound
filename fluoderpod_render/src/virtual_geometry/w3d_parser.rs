//! Native mesh parser for Westwood 3D / SAGE engine geometry format (.w3d)
//! Integrated directly into the `fluoderpod_render` virtual geometry cluster pipeline.

use crate::virtual_geometry::{ClusterData, GltfMeshLoader};
use std::io::{Cursor, Read, Seek, SeekFrom};

pub const W3D_CHUNK_MESH: u32 = 0x00000000;
pub const W3D_CHUNK_VERTICES: u32 = 0x00000002;
pub const W3D_CHUNK_VERTEX_NORMALS: u32 = 0x00000003;
pub const W3D_CHUNK_TRIANGLES: u32 = 0x00000020;

#[derive(Clone, Debug, Default)]
pub struct W3dParsedMesh {
    pub name: String,
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

pub struct W3dMeshParser;

impl W3dMeshParser {
    /// Parses a raw .w3d binary buffer and returns all parsed sub-meshes.
    pub fn parse_bytes(data: &[u8]) -> Result<Vec<W3dParsedMesh>, String> {
        let mut cursor = Cursor::new(data);
        let mut meshes = Vec::new();

        while (cursor.position() as usize + 8) <= data.len() {
            let mut header = [0u8; 8];
            if cursor.read_exact(&mut header).is_err() {
                break;
            }

            let chunk_type = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
            let chunk_size_raw = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
            let has_subchunks = (chunk_size_raw & 0x8000_0000) != 0;
            let chunk_size = (chunk_size_raw & 0x7FFF_FFFF) as usize;

            let start_pos = cursor.position();

            if chunk_type == W3D_CHUNK_MESH || has_subchunks {
                if let Ok(sub_mesh) = Self::parse_mesh_chunk(&mut cursor, start_pos + chunk_size as u64) {
                    if !sub_mesh.vertices.is_empty() {
                        meshes.push(sub_mesh);
                    }
                }
            } else {
                let _ = cursor.seek(SeekFrom::Start(start_pos + chunk_size as u64));
            }
        }

        Ok(meshes)
    }

    fn parse_mesh_chunk(cursor: &mut Cursor<&[u8]>, end_pos: u64) -> Result<W3dParsedMesh, String> {
        let mut mesh = W3dParsedMesh::default();

        while cursor.position() + 8 <= end_pos {
            let mut header = [0u8; 8];
            if cursor.read_exact(&mut header).is_err() {
                break;
            }

            let chunk_type = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
            let chunk_size_raw = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
            let chunk_size = (chunk_size_raw & 0x7FFF_FFFF) as usize;
            let current_pos = cursor.position();

            match chunk_type {
                W3D_CHUNK_VERTICES => {
                    let vertex_count = chunk_size / 12; // 3 x 4-byte f32
                    for _ in 0..vertex_count {
                        let mut vb = [0u8; 12];
                        if cursor.read_exact(&mut vb).is_ok() {
                            let x = f32::from_le_bytes([vb[0], vb[1], vb[2], vb[3]]);
                            let y = f32::from_le_bytes([vb[4], vb[5], vb[6], vb[7]]);
                            let z = f32::from_le_bytes([vb[8], vb[9], vb[10], vb[11]]);
                            mesh.vertices.push([x, y, z]);
                        }
                    }
                }
                W3D_CHUNK_VERTEX_NORMALS => {
                    let normal_count = chunk_size / 12;
                    for _ in 0..normal_count {
                        let mut nb = [0u8; 12];
                        if cursor.read_exact(&mut nb).is_ok() {
                            let nx = f32::from_le_bytes([nb[0], nb[1], nb[2], nb[3]]);
                            let ny = f32::from_le_bytes([nb[4], nb[5], nb[6], nb[7]]);
                            let nz = f32::from_le_bytes([nb[8], nb[9], nb[10], nb[11]]);
                            mesh.normals.push([nx, ny, nz]);
                        }
                    }
                }
                W3D_CHUNK_TRIANGLES => {
                    // W3D triangle structure: 3 * u32 vertex indices + attributes (typically 32 bytes total)
                    // Or standard 3 * u32 (12 bytes)
                    let tri_stride = if chunk_size % 32 == 0 { 32 } else { 12 };
                    let tri_count = chunk_size / tri_stride;

                    for _ in 0..tri_count {
                        let mut tb = vec![0u8; tri_stride];
                        if cursor.read_exact(&mut tb).is_ok() {
                            let i0 = u32::from_le_bytes([tb[0], tb[1], tb[2], tb[3]]);
                            let i1 = u32::from_le_bytes([tb[4], tb[5], tb[6], tb[7]]);
                            let i2 = u32::from_le_bytes([tb[8], tb[9], tb[10], tb[11]]);
                            mesh.indices.extend_from_slice(&[i0, i1, i2]);
                        }
                    }
                }
                _ => {
                    // Skip unhandled subchunk
                    let _ = cursor.seek(SeekFrom::Start(current_pos + chunk_size as u64));
                }
            }
        }

        Ok(mesh)
    }

    /// Converts parsed W3D geometry directly into Nanite-style GPU virtual geometry clusters
    pub fn to_virtual_geometry_clusters(
        mesh: &W3dParsedMesh,
        max_triangles_per_cluster: u32,
    ) -> Vec<ClusterData> {
        GltfMeshLoader::partition_mesh(
            &mesh.vertices,
            &mesh.indices,
            max_triangles_per_cluster,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_w3d_synthetic_mesh_parsing() {
        let mut buffer = Vec::new();

        // Synthetic W3D MESH chunk (0x00000000 | 0x80000000 subchunks flag)
        let total_subchunk_size = 8 + 36 + 8 + 36; // Header + 3 vertices + Header + 3 indices (1 tri)
        buffer.extend_from_slice(&W3D_CHUNK_MESH.to_le_bytes());
        buffer.extend_from_slice(&(0x8000_0000u32 | total_subchunk_size).to_le_bytes());

        // Vertex chunk
        buffer.extend_from_slice(&W3D_CHUNK_VERTICES.to_le_bytes());
        buffer.extend_from_slice(&36u32.to_le_bytes()); // 3 vertices * 12 bytes
        for i in 0..3 {
            buffer.extend_from_slice(&(i as f32).to_le_bytes());
            buffer.extend_from_slice(&0.0f32.to_le_bytes());
            buffer.extend_from_slice(&1.0f32.to_le_bytes());
        }

        // Triangle chunk
        buffer.extend_from_slice(&W3D_CHUNK_TRIANGLES.to_le_bytes());
        buffer.extend_from_slice(&32u32.to_le_bytes()); // 1 tri (32-byte stride)
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&1u32.to_le_bytes());
        buffer.extend_from_slice(&2u32.to_le_bytes());
        buffer.extend_from_slice(&[0u8; 20]); // remaining attribute bytes

        let parsed = W3dMeshParser::parse_bytes(&buffer).expect("Should parse synthetic W3D");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].vertices.len(), 3);
        assert_eq!(parsed[0].indices.len(), 3);

        let clusters = W3dMeshParser::to_virtual_geometry_clusters(&parsed[0], 64);
        assert_eq!(clusters.len(), 1);
        assert_eq!(clusters[0].header.index_count, 3);
    }
}
