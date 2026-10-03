// src/ecs/archetype.rs
//! Cache-Coherent Archetypal ECS with Structure-of-Arrays (SOA) chunks.

pub const CHUNK_SIZE_BYTES: usize = 16384;

#[repr(C, align(64))]
pub struct SimdTransformChunk {
    pub pos_x: [f32; 1024],
    pub pos_y: [f32; 1024],
    pub pos_z: [f32; 1024],
    pub rot_x: [f32; 1024],
    pub rot_y: [f32; 1024],
    pub rot_z: [f32; 1024],
    pub rot_w: [f32; 1024],
    pub entity_count: usize,
}

impl Default for SimdTransformChunk {
    fn default() -> Self {
        Self::new()
    }
}

impl SimdTransformChunk {
    pub fn new() -> Self {
        Self {
            pos_x: [0.0; 1024],
            pos_y: [0.0; 1024],
            pos_z: [0.0; 1024],
            rot_x: [0.0; 1024],
            rot_y: [0.0; 1024],
            rot_z: [0.0; 1024],
            rot_w: [1.0; 1024],
            entity_count: 0,
        }
    }

    #[inline(always)]
    pub fn translate_simd(&mut self, dx: f32, dy: f32, dz: f32) {
        // Automatically vectorized into AVX-512 / NEON registers
        for i in 0..self.entity_count {
            self.pos_x[i] += dx;
            self.pos_y[i] += dy;
            self.pos_z[i] += dz;
        }
    }
}
