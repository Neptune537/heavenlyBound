// src/lighting/sss.rs
//! Burley Normalized Diffusion Subsurface Scattering (SSS) Profiles.

#[derive(Clone, Copy, Debug)]
pub struct BurleySssProfile {
    pub surface_albedo: [f32; 3],
    pub mean_free_path_mm: [f32; 3], // Average scattering distance in mm per RGB
}

impl Default for BurleySssProfile {
    fn default() -> Self {
        // Human skin preset
        Self {
            surface_albedo: [0.84, 0.55, 0.45],
            mean_free_path_mm: [3.67, 1.37, 0.68],
        }
    }
}

impl BurleySssProfile {
    /// Evaluates Burley normalized diffusion profile R(r) for distance r in mm:
    /// R(r) = (s / 8*pi*r) * (exp(-s*r) + exp(-s*r / 3))
    pub fn evaluate_diffuse_profile(&self, distance_mm: f32) -> [f32; 3] {
        let mut out = [0.0; 3];
        let r = distance_mm.max(0.001);

        for c in 0..3 {
            let l = self.mean_free_path_mm[c].max(0.001);
            let s = 1.0 / l;
            let term1 = (-s * r).exp();
            let term2 = (-s * r / 3.0).exp();
            out[c] = self.surface_albedo[c] * (s / (8.0 * std::f32::consts::PI * r)) * (term1 + term2);
        }
        out
    }
}
