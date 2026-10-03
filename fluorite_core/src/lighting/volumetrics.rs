// src/lighting/volumetrics.rs
//! Volumetric Clouds (Beer-Lambert, Henyey-Greenstein) and Water Caustics.

pub struct VolumetricAtmosphere {
    pub absorption_coeff: f32,
    pub scattering_coeff: f32,
    pub asymmetry_g: f32, // Forward scattering factor (-1.0..1.0)
}

impl Default for VolumetricAtmosphere {
    fn default() -> Self {
        Self {
            absorption_coeff: 0.005,
            scattering_coeff: 0.04,
            asymmetry_g: 0.76, // Mie forward scattering
        }
    }
}

impl VolumetricAtmosphere {
    /// Beer-Lambert optical depth transmittance: T = exp(-extinction * distance)
    pub fn beer_lambert_transmittance(&self, optical_thickness: f32) -> f32 {
        (-optical_thickness * (self.absorption_coeff + self.scattering_coeff)).exp()
    }

    /// Henyey-Greenstein phase function:
    /// P(theta) = (1 - g^2) / (4*pi * (1 + g^2 - 2*g*cos(theta))^(3/2))
    pub fn henyey_greenstein_phase(&self, cos_theta: f32) -> f32 {
        let g = self.asymmetry_g;
        let g2 = g * g;
        let denom = (1.0 + g2 - 2.0 * g * cos_theta).powf(1.5);
        (1.0 - g2) / (4.0 * std::f32::consts::PI * denom.max(0.0001))
    }

    /// Analytic wave caustics intensity pattern
    pub fn compute_water_caustics(&self, world_xz: [f32; 2], time_seconds: f32) -> f32 {
        let (x, z) = (world_xz[0] * 0.5, world_xz[1] * 0.5);
        let t = time_seconds * 1.5;

        let wave1 = (x * 1.2 + t).sin() * (z * 0.8 + t).cos();
        let wave2 = (x * 0.7 - t * 0.8).cos() * (z * 1.3 - t * 0.7).sin();
        let wave3 = (x * 2.1 + z * 1.7 + t * 2.0).sin();

        ((wave1 + wave2 + wave3) * 0.33 + 0.5).powf(2.5).clamp(0.0, 3.0)
    }
}
