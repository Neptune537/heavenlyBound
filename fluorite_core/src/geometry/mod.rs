// src/geometry/mod.rs
pub mod mesh;
pub mod meshlet;

pub use mesh::{MaterialProperties, Mesh3D, SubMesh, Vertex3D};
pub use meshlet::{Meshlet, MicroTriangle};
