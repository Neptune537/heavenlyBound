//! Mesh Collider Generator: Converts raw 3D meshes (such as parsed Westwood W3D geometry)
//! into optimized Rapier3D TriangleMesh or ConvexHull colliders for static terrain,
//! dynamic obstacles, and tactical cover hitboxes in HeavenlyBound.

use rapier3d::na::Point3;
use rapier3d::prelude::{Collider, ColliderBuilder, ColliderHandle, RigidBodyBuilder, SharedShape};
use crate::physics::world::PhysicsWorld;

pub struct MeshColliderGenerator;

impl MeshColliderGenerator {
    /// Builds a static triangle mesh collider from raw vertex and index buffers.
    /// Ideal for large environmental geometry, C&C 4 terrain tiles, and structures.
    pub fn build_trimesh_collider(
        vertices: &[[f32; 3]],
        indices: &[u32],
    ) -> Result<Collider, String> {
        if vertices.is_empty() || indices.len() < 3 {
            return Err("Cannot build trimesh: insufficient vertices or indices".to_string());
        }

        let rapier_vertices: Vec<Point3<f32>> = vertices
            .iter()
            .map(|v| Point3::new(v[0], v[1], v[2]))
            .collect();

        let rapier_indices: Vec<[u32; 3]> = indices
            .chunks_exact(3)
            .map(|c| [c[0], c[1], c[2]])
            .collect();

        if rapier_indices.is_empty() {
            return Err("Cannot build trimesh: index buffer does not contain whole triangles".to_string());
        }

        let shape = SharedShape::trimesh(rapier_vertices, rapier_indices);
        Ok(ColliderBuilder::new(shape)
            .friction(0.8)
            .restitution(0.1)
            .build())
    }

    /// Builds a convex hull collider from a vertex set.
    /// Ideal for dynamic physics props, debris, and smaller tactical obstacles.
    pub fn build_convex_hull_collider(vertices: &[[f32; 3]]) -> Result<Collider, String> {
        if vertices.len() < 4 {
            return Err("Cannot build convex hull: requires at least 4 vertices".to_string());
        }

        let rapier_vertices: Vec<Point3<f32>> = vertices
            .iter()
            .map(|v| Point3::new(v[0], v[1], v[2]))
            .collect();

        let shape = SharedShape::convex_hull(&rapier_vertices)
            .ok_or_else(|| "Failed to compute convex hull for provided vertices".to_string())?;

        Ok(ColliderBuilder::new(shape)
            .friction(0.7)
            .restitution(0.2)
            .build())
    }

    /// Spawns a static mesh into the Rapier3D physics world, returning the collider handle.
    pub fn spawn_static_trimesh(
        world: &mut PhysicsWorld,
        position: [f32; 3],
        vertices: &[[f32; 3]],
        indices: &[u32],
    ) -> Result<ColliderHandle, String> {
        let collider = Self::build_trimesh_collider(vertices, indices)?;
        let rigid_body = RigidBodyBuilder::fixed()
            .translation(rapier3d::na::Vector3::new(position[0], position[1], position[2]))
            .build();

        let body_handle = world.rigid_body_set.insert(rigid_body);
        let collider_handle = world.collider_set.insert_with_parent(
            collider,
            body_handle,
            &mut world.rigid_body_set,
        );

        Ok(collider_handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_trimesh_collider() {
        let vertices = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let indices = vec![0, 1, 2];

        let collider = MeshColliderGenerator::build_trimesh_collider(&vertices, &indices)
            .expect("Should generate trimesh collider");

        assert!(collider.shape().as_trimesh().is_some());
    }

    #[test]
    fn test_spawn_static_trimesh_in_world() {
        let mut world = PhysicsWorld::new();
        let vertices = vec![
            [-10.0, 0.0, -10.0],
            [10.0, 0.0, -10.0],
            [0.0, 0.0, 10.0],
        ];
        let indices = vec![0, 1, 2];

        let handle = MeshColliderGenerator::spawn_static_trimesh(
            &mut world,
            [0.0, 0.0, 0.0],
            &vertices,
            &indices,
        ).expect("Should spawn static trimesh");

        assert!(world.collider_set.get(handle).is_some());
    }
}
