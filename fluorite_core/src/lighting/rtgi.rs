// src/lighting/rtgi.rs
//! Hardware RTGI and Spherical Harmonics Irradiance Probes.

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SphericalHarmonicsL2 {
    pub coeffs: [[f32; 3]; 9], // 9 bands * RGB
}

impl Default for SphericalHarmonicsL2 {
    fn default() -> Self {
        Self { coeffs: [[0.0; 3]; 9] }
    }
}

impl SphericalHarmonicsL2 {
    /// Evaluates irradiance for a surface normal vector (nx, ny, nz)
    pub fn evaluate_irradiance(&self, normal: [f32; 3]) -> [f32; 3] {
        let (x, y, z) = (normal[0], normal[1], normal[2]);
        let mut color = [0.0; 3];

        let c1 = 0.429043;
        let c2 = 0.511664;
        let c3 = 0.743125;
        let c4 = 0.886227;
        let c5 = 0.247708;

        for c in 0..3 {
            color[c] = c4 * self.coeffs[0][c]
                - c2 * y * self.coeffs[1][c]
                + c2 * z * self.coeffs[2][c]
                - c2 * x * self.coeffs[3][c]
                + c1 * x * y * self.coeffs[4][c]
                - c1 * y * z * self.coeffs[5][c]
                + c3 * (3.0 * z * z - 1.0) * self.coeffs[6][c]
                - c1 * x * z * self.coeffs[7][c]
                + c5 * (x * x - y * y) * self.coeffs[8][c];
        }

        [color[0].max(0.0), color[1].max(0.0), color[2].max(0.0)]
    }
}
