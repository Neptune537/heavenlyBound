// src/geometry/mesh.rs
//! glTF 2.0 & Procedural 3D Mesh Loader with GPU-aligned 48-byte Vertex3D.

use bytemuck::{Pod, Zeroable};
use std::path::{Path, PathBuf};

/// 48-byte GPU-aligned vertex matching Vulkan and WGSL VertexInput
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex3D {
    pub position: [f32; 3],  // 12 bytes, offset 0
    pub normal: [f32; 3],    // 12 bytes, offset 12
    pub tangent: [f32; 4],   // 16 bytes, offset 24 (xyz = tangent, w = sign)
    pub uv: [f32; 2],        // 8 bytes, offset 40
}

const _: () = {
    assert!(std::mem::size_of::<Vertex3D>() == 48);
    assert!(std::mem::offset_of!(Vertex3D, position) == 0);
    assert!(std::mem::offset_of!(Vertex3D, normal) == 12);
    assert!(std::mem::offset_of!(Vertex3D, tangent) == 24);
    assert!(std::mem::offset_of!(Vertex3D, uv) == 40);
};

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelLoadError {
    EmptyPath = -1,
    InvalidCharacters = -2,
    FileNotFound = -3,
    InvalidGltf = -4,
}

impl ModelLoadError {
    pub fn code(&self) -> i32 {
        *self as i32
    }
}

impl std::fmt::Display for ModelLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPath => write!(f, "Empty or whitespace model path"),
            Self::InvalidCharacters => write!(f, "Model path contains invalid characters"),
            Self::FileNotFound => write!(f, "Model file not found or path traversal failure"),
            Self::InvalidGltf => write!(f, "Invalid or corrupt glTF binary"),
        }
    }
}

impl std::error::Error for ModelLoadError {}

/// Validates model path according to TEST_READY.md T2.MOD.* boundary rules
pub fn sanitize_model_path<P: AsRef<Path>>(path: P) -> Result<PathBuf, ModelLoadError> {
    let path_ref = path.as_ref();
    let path_str = match path_ref.to_str() {
        Some(s) if !s.trim().is_empty() => s.trim(),
        _ => return Err(ModelLoadError::EmptyPath),
    };

    // Check Windows invalid path characters: < > " | ? *
    for c in path_str.chars() {
        if matches!(c, '<' | '>' | '"' | '|' | '?' | '*') {
            return Err(ModelLoadError::InvalidCharacters);
        }
    }

    // Check drive colon placement: only valid at index 1 for drive letters (e.g. C:)
    let colons: Vec<usize> = path_str.char_indices().filter(|&(_, c)| c == ':').map(|(i, _)| i).collect();
    if colons.len() > 1 || (colons.len() == 1 && colons[0] != 1) {
        return Err(ModelLoadError::InvalidCharacters);
    }

    let path_buf = PathBuf::from(path_str);
    if !path_buf.exists() {
        return Err(ModelLoadError::FileNotFound);
    }

    Ok(path_buf)
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct MaterialProperties {
    pub base_color_factor: [f32; 4],
    pub emissive_factor: [f32; 3],
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub alpha_cutoff: f32,
    pub flags: u32,
    pub _pad: u32,
}

impl Default for MaterialProperties {
    fn default() -> Self {
        Self {
            base_color_factor: [1.0, 1.0, 1.0, 1.0],
            emissive_factor: [0.0, 0.0, 0.0],
            metallic_factor: 0.0,
            roughness_factor: 0.5,
            alpha_cutoff: 0.5,
            flags: 0,
            _pad: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SubMesh {
    pub name: String,
    pub first_index: u32,
    pub index_count: u32,
    pub first_vertex: u32,
    pub vertex_count: u32,
    pub material_index: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh3D {
    pub vertices: Vec<Vertex3D>,
    pub indices: Vec<u32>,
    pub submeshes: Vec<SubMesh>,
    pub materials: Vec<MaterialProperties>,
}

impl Mesh3D {
    /// Loads a glTF 2.0 asset (.gltf or .glb) from a file path
    pub fn load_gltf<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let (document, buffers, _) = gltf::import(path).map_err(|e| e.to_string())?;
        Self::from_gltf_document(&document, &buffers)
    }

    /// Loads a glTF 2.0 asset directly from an in-memory byte slice (.glb)
    pub fn load_from_slice(slice: &[u8]) -> Result<Self, String> {
        let (document, buffers, _) = gltf::import_slice(slice).map_err(|e| e.to_string())?;
        Self::from_gltf_document(&document, &buffers)
    }

    /// Loads a glTF 2.0 asset from a path with boundary sanitization and exact error code mapping
    pub fn load_gltf_checked<P: AsRef<Path>>(path: P) -> Result<Self, ModelLoadError> {
        let sanitized = sanitize_model_path(path)?;
        Self::load_gltf(sanitized).map_err(|_| ModelLoadError::InvalidGltf)
    }

    fn from_gltf_document(document: &gltf::Document, buffers: &[gltf::buffer::Data]) -> Result<Self, String> {
        let mut mesh = Mesh3D::default();

        // Extract materials
        for mat in document.materials() {
            let pbr = mat.pbr_metallic_roughness();
            mesh.materials.push(MaterialProperties {
                base_color_factor: pbr.base_color_factor(),
                emissive_factor: mat.emissive_factor(),
                metallic_factor: pbr.metallic_factor(),
                roughness_factor: pbr.roughness_factor(),
                alpha_cutoff: mat.alpha_cutoff().unwrap_or(0.5),
                flags: 0,
                _pad: 0,
            });
        }
        if mesh.materials.is_empty() {
            mesh.materials.push(MaterialProperties::default());
        }

        for gltf_mesh in document.meshes() {
            for primitive in gltf_mesh.primitives() {
                let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|v| &**v));
                let first_vertex = mesh.vertices.len() as u32;

                let positions: Vec<[f32; 3]> = match reader.read_positions() {
                    Some(iter) => iter.collect(),
                    None => continue,
                };

                let normals: Vec<[f32; 3]> = reader.read_normals()
                    .map(|n| n.collect())
                    .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);

                let tangents: Vec<[f32; 4]> = reader.read_tangents()
                    .map(|t| t.collect())
                    .unwrap_or_else(|| vec![[1.0, 0.0, 0.0, 1.0]; positions.len()]);

                let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0)
                    .map(|uv| uv.into_f32().collect())
                    .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);

                let vertex_count = positions.len() as u32;
                for i in 0..positions.len() {
                    mesh.vertices.push(Vertex3D {
                        position: positions[i],
                        normal: normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]),
                        tangent: tangents.get(i).copied().unwrap_or([1.0, 0.0, 0.0, 1.0]),
                        uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
                    });
                }

                let first_index = mesh.indices.len() as u32;
                let mut index_count = 0;
                if let Some(iter) = reader.read_indices() {
                    for idx in iter.into_u32() {
                        if idx >= vertex_count {
                            return Err(format!(
                                "glTF accessor index {} out of bounds for primitive vertex count {}",
                                idx, vertex_count
                            ));
                        }
                        mesh.indices.push(idx + first_vertex);
                        index_count += 1;
                    }
                } else {
                    // Generate sequential indices for unindexed primitives
                    for idx in 0..vertex_count {
                        mesh.indices.push(idx + first_vertex);
                        index_count += 1;
                    }
                }

                mesh.submeshes.push(SubMesh {
                    name: gltf_mesh.name().unwrap_or("unnamed").to_string(),
                    first_index,
                    index_count,
                    first_vertex,
                    vertex_count,
                    material_index: primitive.material().index().unwrap_or(0) as u32,
                });
            }
        }

        Ok(mesh)
    }

    /// Procedural UV Sphere generator
    pub fn create_uv_sphere(radius: f32, rings: u32, sectors: u32) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let r_step = 1.0 / (rings as f32);
        let s_step = 1.0 / (sectors as f32);

        for r in 0..=rings {
            for s in 0..=sectors {
                let y = (-(std::f32::consts::PI * 0.5) + std::f32::consts::PI * (r as f32) * r_step).sin();
                let x = (std::f32::consts::TAU * (s as f32) * s_step).cos()
                    * (std::f32::consts::PI * 0.5 - std::f32::consts::PI * (r as f32) * r_step).cos();
                let z = (std::f32::consts::TAU * (s as f32) * s_step).sin()
                    * (std::f32::consts::PI * 0.5 - std::f32::consts::PI * (r as f32) * r_step).cos();

                vertices.push(Vertex3D {
                    position: [x * radius, y * radius, z * radius],
                    normal: [x, y, z],
                    tangent: [-z, 0.0, x, 1.0],
                    uv: [(s as f32) * s_step, (r as f32) * r_step],
                });
            }
        }

        for r in 0..rings {
            for s in 0..sectors {
                let cur = r * (sectors + 1) + s;
                let next = (r + 1) * (sectors + 1) + s;
                indices.push(cur);
                indices.push(next);
                indices.push(cur + 1);

                indices.push(cur + 1);
                indices.push(next);
                indices.push(next + 1);
            }
        }

        let index_count = indices.len() as u32;
        let vertex_count = vertices.len() as u32;

        Mesh3D {
            vertices,
            indices,
            submeshes: vec![SubMesh {
                name: "ProceduralSphere".into(),
                first_index: 0,
                index_count,
                first_vertex: 0,
                vertex_count,
                material_index: 0,
            }],
            materials: vec![MaterialProperties::default()],
        }
    }

    /// Procedural Box generator
    pub fn create_box(extent_xyz: [f32; 3]) -> Self {
        let (hx, hy, hz) = (extent_xyz[0] * 0.5, extent_xyz[1] * 0.5, extent_xyz[2] * 0.5);
        let mut mesh = Mesh3D::default();

        // 6 faces * 4 vertices = 24 vertices
        let faces = [
            // front (+Z)
            ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], [[-hx, -hy, hz], [hx, -hy, hz], [hx, hy, hz], [-hx, hy, hz]]),
            // back (-Z)
            ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0, 1.0], [[hx, -hy, -hz], [-hx, -hy, -hz], [-hx, hy, -hz], [hx, hy, -hz]]),
            // top (+Y)
            ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0, 1.0], [[-hx, hy, hz], [hx, hy, hz], [hx, hy, -hz], [-hx, hy, -hz]]),
            // bottom (-Y)
            ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0, 1.0], [[-hx, -hy, -hz], [hx, -hy, -hz], [hx, -hy, hz], [-hx, -hy, hz]]),
            // right (+X)
            ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 1.0], [[hx, -hy, hz], [hx, -hy, -hz], [hx, hy, -hz], [hx, hy, hz]]),
            // left (-X)
            ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 1.0], [[-hx, -hy, -hz], [-hx, -hy, hz], [-hx, hy, hz], [-hx, hy, -hz]]),
        ];

        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

        for (normal, tangent, corners) in faces {
            let base = mesh.vertices.len() as u32;
            for (i, pos) in corners.iter().enumerate() {
                mesh.vertices.push(Vertex3D {
                    position: *pos,
                    normal,
                    tangent,
                    uv: uvs[i],
                });
            }
            mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        let index_count = mesh.indices.len() as u32;
        let vertex_count = mesh.vertices.len() as u32;

        mesh.submeshes.push(SubMesh {
            name: "ProceduralBox".into(),
            first_index: 0,
            index_count,
            first_vertex: 0,
            vertex_count,
            material_index: 0,
        });
        mesh.materials.push(MaterialProperties::default());
        mesh
    }
}
