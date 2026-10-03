// src/lighting/acoustics.rs
//! Acoustic Ray-Tracing, Sabine RT60 Reverberation, and Sound Occlusion.

pub struct AcousticRoom {
    pub volume_m3: f32,
    pub total_surface_area_m2: f32,
    pub average_absorption_coeff: f32,
}

impl AcousticRoom {
    pub fn new(volume_m3: f32, surface_area_m2: f32, absorption: f32) -> Self {
        Self {
            volume_m3,
            total_surface_area_m2: surface_area_m2,
            average_absorption_coeff: absorption.clamp(0.01, 0.99),
        }
    }

    /// Sabine formula for room reverberation time RT60 (seconds to drop by 60 dB):
    /// RT60 = 0.161 * V / (A * alpha)
    pub fn compute_rt60(&self) -> f32 {
        let total_absorption = self.total_surface_area_m2 * self.average_absorption_coeff;
        0.161 * self.volume_m3 / total_absorption.max(0.001)
    }

    /// Computes low-pass filter cutoff frequency for occluded sound:
    /// High-frequency attenuation through solid barriers
    pub fn compute_occlusion_cutoff(&self, is_occluded: bool, distance: f32) -> f32 {
        if is_occluded {
            (500.0 / (1.0 + distance * 0.05)).clamp(150.0, 1200.0)
        } else {
            20000.0 // Full human hearing range (20 kHz)
        }
    }
}
