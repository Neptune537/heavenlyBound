// src/camera.rs
//! 3D Camera Projection, Infinite Reverse-Z, and 320-byte CameraUniforms.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct CameraUniforms {
    pub view: [f32; 16],       // 64 bytes
    pub proj: [f32; 16],       // 64 bytes (infinite reverse-Z)
    pub view_proj: [f32; 16],  // 64 bytes
    pub inv_view: [f32; 16],   // 64 bytes
    pub inv_proj: [f32; 16],   // 64 bytes
}

#[derive(Clone, Debug)]
pub struct Camera3D {
    pub position: Vec3,
    pub yaw: f32,   // radians
    pub pitch: f32, // radians
    pub fov_y: f32, // radians
    pub aspect: f32,
    pub z_near: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 2.0, 5.0),
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: 0.0,
            fov_y: 60.0_f32.to_radians(),
            aspect: 16.0 / 9.0,
            z_near: 0.1,
        }
    }
}

impl Camera3D {
    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }

    pub fn right(&self) -> Vec3 {
        self.forward().cross(Vec3::Y).normalize()
    }

    pub fn up(&self) -> Vec3 {
        self.right().cross(self.forward()).normalize()
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_to_rh(self.position, self.forward(), Vec3::Y)
    }

    /// Infinite reverse-Z projection matrix (depth 1.0 at near plane, 0.0 at infinity)
    /// Eliminates Z-fighting across massive open-world draw distances.
    pub fn infinite_reverse_z_proj(&self) -> Mat4 {
        let f = 1.0 / (self.fov_y * 0.5).tan();
        Mat4::from_cols(
            Vec4::new(f / self.aspect, 0.0, 0.0, 0.0),
            Vec4::new(0.0, -f, 0.0, 0.0), // Vulkan Y-flip
            Vec4::new(0.0, 0.0, 0.0, -1.0),
            Vec4::new(0.0, 0.0, self.z_near, 0.0),
        )
    }

    /// Extracts the 320-byte GPU CameraUniforms buffer
    pub fn build_uniforms(&self) -> CameraUniforms {
        let view = self.view_matrix();
        let proj = self.infinite_reverse_z_proj();
        let view_proj = proj * view;
        let inv_view = view.inverse();
        let inv_proj = proj.inverse();

        CameraUniforms {
            view: view.to_cols_array(),
            proj: proj.to_cols_array(),
            view_proj: view_proj.to_cols_array(),
            inv_view: inv_view.to_cols_array(),
            inv_proj: inv_proj.to_cols_array(),
        }
    }

    /// Extracts 6 frustum planes (left, right, bottom, top, near, far) for culling
    pub fn extract_frustum_planes(&self) -> [Vec4; 6] {
        let vp = self.infinite_reverse_z_proj() * self.view_matrix();
        let r0 = vp.row(0);
        let r1 = vp.row(1);
        let r2 = vp.row(2);
        let r3 = vp.row(3);

        [
            r3 + r0, // Left
            r3 - r0, // Right
            r3 + r1, // Bottom
            r3 - r1, // Top
            r2,      // Near (reverse-Z)
            r3 - r2, // Far
        ]
    }
}
