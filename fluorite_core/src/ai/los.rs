// src/ai/los.rs
//! Batched Line-Of-Sight (LOS) visibility queries.

use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Ray3D {
    pub origin: Vec3,
    pub direction: Vec3,
    pub max_distance: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct AabbBounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl AabbBounds {
    /// Slab method for fast Ray-AABB intersection test
    pub fn intersects_ray(&self, ray: &Ray3D) -> bool {
        let inv_dir = Vec3::new(1.0 / ray.direction.x, 1.0 / ray.direction.y, 1.0 / ray.direction.z);
        let t1 = (self.min - ray.origin) * inv_dir;
        let t2 = (self.max - ray.origin) * inv_dir;

        let tmin = t1.min(t2).max_element();
        let tmax = t1.max(t2).min_element();

        tmax >= tmin.max(0.0) && tmin <= ray.max_distance
    }
}

pub struct BatchedLosTester {
    pub occlusion_boxes: Vec<AabbBounds>,
}

impl BatchedLosTester {
    pub fn new(boxes: Vec<AabbBounds>) -> Self {
        Self { occlusion_boxes: boxes }
    }

    /// Evaluates visibility between observer and target: returns true if unobstructed
    pub fn test_visibility(&self, observer: Vec3, target: Vec3) -> bool {
        let diff = target - observer;
        let dist = diff.length();
        if dist <= 0.001 {
            return true;
        }

        let ray = Ray3D {
            origin: observer,
            direction: diff / dist,
            max_distance: dist,
        };

        for b in &self.occlusion_boxes {
            if b.intersects_ray(&ray) {
                return false; // Occluded
            }
        }
        true
    }
}
