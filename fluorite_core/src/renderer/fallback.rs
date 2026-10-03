// src/renderer/fallback.rs
//! Deterministic software fallback rasterizer for 3D model, sky gradient, ground grid, and precipitation.
//! Provides guaranteed, reproducible frame rendering even in virtual/headless GPU environments.

use glam::{Mat4, Vec3, Vec4};
use crate::camera::Camera3D;
use crate::geometry::Mesh3D;
use crate::weather_manager::WeatherType;

#[derive(Default)]
pub struct SoftwareRasterizer {
    frame_counter: u32,
}

impl SoftwareRasterizer {
    pub fn new() -> Self {
        Self { frame_counter: 0 }
    }

    pub fn frame_counter(&self) -> u32 {
        self.frame_counter
    }

    /// Renders sky gradient, ground terrain grid, projected glTF mesh, and precipitation into out_rgba
    pub fn render_frame(
        &mut self,
        out_rgba: &mut [u8],
        width: u32,
        height: u32,
        camera: &Camera3D,
        mesh_opt: Option<&Mesh3D>,
        weather_type: WeatherType,
        weather_intensity: f32,
        weather_wind_speed: f32,
    ) {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 {
            return;
        }
        let required_bytes = match w.checked_mul(h).and_then(|wh| wh.checked_mul(4)) {
            Some(bytes) => bytes,
            None => return,
        };
        if out_rgba.len() < required_bytes {
            return;
        }

        self.frame_counter = self.frame_counter.wrapping_add(1);

        // 1. Render Dynamic Sky Gradient & Ground Grid
        let (sky_top, sky_bottom, ground_color) = match weather_type {
            WeatherType::Clear => (
                [18u8, 28, 64],    // Deep space navy
                [64, 120, 210],    // Bright cyan-blue horizon
                [24, 38, 28],      // Lush terrain green
            ),
            WeatherType::Rain => (
                [35u8, 42, 52],    // Storm cloud dark grey
                [80, 95, 110],     // Misty horizon
                [20, 24, 28],      // Wet asphalt dark
            ),
            WeatherType::IonStorm => (
                [48u8, 12, 58],    // Electric violet
                [140, 30, 160],    // Ionized magenta horizon
                [18, 10, 25],      // Cyber metallic ground
            ),
            WeatherType::Snow => (
                [80u8, 90, 115],   // Overcast cold grey
                [160, 175, 200],   // Frosty haze
                [210, 220, 235],   // Snow-covered ground
            ),
        };

        // Pitch shifts the horizon up/down
        let pitch_rad = camera.pitch;
        let horizon_y = ((h as f32) * (0.5 + pitch_rad * 0.4)).clamp(0.0, h as f32) as usize;

        // Depth buffer for 3D triangle rasterization
        let mut depth_buffer = vec![f32::NEG_INFINITY; w * h];

        // Draw Sky (rows above horizon)
        for y in 0..horizon_y.min(h) {
            let t = if horizon_y > 0 { y as f32 / horizon_y as f32 } else { 0.0 };
            let r = ((1.0 - t) * (sky_top[0] as f32) + t * (sky_bottom[0] as f32)) as u8;
            let g = ((1.0 - t) * (sky_top[1] as f32) + t * (sky_bottom[1] as f32)) as u8;
            let b = ((1.0 - t) * (sky_top[2] as f32) + t * (sky_bottom[2] as f32)) as u8;

            for x in 0..w {
                let idx = (y * w + x) * 4;
                out_rgba[idx] = r;
                out_rgba[idx + 1] = g;
                out_rgba[idx + 2] = b;
                out_rgba[idx + 3] = 255;
            }
        }

        // Draw Ground (rows at or below horizon)
        for y in horizon_y.min(h)..h {
            let dy = (y - horizon_y) as f32;
            let depth_factor = (dy / (h - horizon_y).max(1) as f32).powf(0.8);
            let is_grid_line_y = (y % 24) == 0;

            for x in 0..w {
                let is_grid_line_x = ((x + (self.frame_counter as usize / 2)) % 32) == 0;
                let is_grid = is_grid_line_y || is_grid_line_x;

                let (r, g, b) = if is_grid {
                    match weather_type {
                        WeatherType::IonStorm => (255u8, 50u8, 220u8), // Neon magenta grid
                        WeatherType::Snow => (240u8, 245u8, 255u8),
                        _ => (70u8, 140u8, 90u8),                      // Tactical green grid
                    }
                } else {
                    let r = ((ground_color[0] as f32) * depth_factor) as u8;
                    let g = ((ground_color[1] as f32) * depth_factor) as u8;
                    let b = ((ground_color[2] as f32) * depth_factor) as u8;
                    (r, g, b)
                };

                let idx = (y * w + x) * 4;
                out_rgba[idx] = r;
                out_rgba[idx + 1] = g;
                out_rgba[idx + 2] = b;
                out_rgba[idx + 3] = 255;
            }
        }

        // 2. Render 3D glTF Mesh Wireframe / Shading
        if let Some(mesh) = mesh_opt {
            if !mesh.vertices.is_empty() {
                // Compute model bounds to normalize model placement in front of camera
                let mut min_bound = Vec3::splat(f32::INFINITY);
                let mut max_bound = Vec3::splat(f32::NEG_INFINITY);
                for v in &mesh.vertices {
                    let p = Vec3::from_slice(&v.position);
                    min_bound = min_bound.min(p);
                    max_bound = max_bound.max(p);
                }
                let center = (min_bound + max_bound) * 0.5;
                let extent = (max_bound - min_bound).max_element();
                let scale = if extent > 0.0001 { 2.5 / extent } else { 1.0 };

                // Model sits centered 3.5 units in front of the origin
                let model_mat = Mat4::from_translation(Vec3::new(0.0, 0.0, -3.5))
                    * Mat4::from_rotation_y((self.frame_counter as f32 * 0.02) + camera.yaw)
                    * Mat4::from_scale(Vec3::splat(scale))
                    * Mat4::from_translation(-center);

                let view_mat = camera.view_matrix();
                let proj_mat = camera.infinite_reverse_z_proj();
                let mvp = proj_mat * view_mat * model_mat;
                let light_dir = Vec3::new(0.5, 1.0, 0.8).normalize();

                // Draw triangles (capped for real-time software rasterization performance)
                let indices = if mesh.indices.is_empty() {
                    (0..mesh.vertices.len() as u32).collect::<Vec<_>>()
                } else {
                    mesh.indices.clone()
                };

                let step_stride = (indices.len() / (3 * 800)).max(1);
                for chunk in indices.chunks(3).step_by(step_stride) {
                    if chunk.len() < 3 {
                        continue;
                    }
                    let (Some(v0), Some(v1), Some(v2)) = (
                        mesh.vertices.get(chunk[0] as usize),
                        mesh.vertices.get(chunk[1] as usize),
                        mesh.vertices.get(chunk[2] as usize),
                    ) else {
                        continue;
                    };

                    let p0 = Vec3::from_slice(&v0.position);
                    let p1 = Vec3::from_slice(&v1.position);
                    let p2 = Vec3::from_slice(&v2.position);

                    let c0 = mvp * Vec4::new(p0.x, p0.y, p0.z, 1.0);
                    let c1 = mvp * Vec4::new(p1.x, p1.y, p1.z, 1.0);
                    let c2 = mvp * Vec4::new(p2.x, p2.y, p2.z, 1.0);

                    // Frustum near-plane clipping
                    if c0.w <= 0.01 || c1.w <= 0.01 || c2.w <= 0.01 {
                        continue;
                    }

                    let ndc0 = c0.truncate() / c0.w;
                    let ndc1 = c1.truncate() / c1.w;
                    let ndc2 = c2.truncate() / c2.w;

                    // Project to screen pixels
                    let to_screen = |ndc: Vec3| -> (i32, i32, f32) {
                        let sx = ((ndc.x * 0.5 + 0.5) * (w as f32)) as i32;
                        let sy = (((1.0 - (ndc.y * 0.5 + 0.5))) * (h as f32)) as i32;
                        (sx, sy, ndc.z)
                    };

                    let (x0, y0, z0) = to_screen(ndc0);
                    let (x1, y1, z1) = to_screen(ndc1);
                    let (x2, y2, z2) = to_screen(ndc2);

                    // Compute simple lighting from normal
                    let norm = (Vec3::from_slice(&v0.normal)
                        + Vec3::from_slice(&v1.normal)
                        + Vec3::from_slice(&v2.normal))
                        .normalize_or_zero();
                    let diff = norm.dot(light_dir).max(0.2);

                    let mesh_color = [
                        (200.0 * diff).clamp(40.0, 255.0) as u8,
                        (210.0 * diff).clamp(50.0, 255.0) as u8,
                        (230.0 * diff).clamp(60.0, 255.0) as u8,
                    ];

                    // Draw wireframe edges of the 3D model
                    draw_line(out_rgba, &mut depth_buffer, w, h, x0, y0, z0, x1, y1, z1, mesh_color);
                    draw_line(out_rgba, &mut depth_buffer, w, h, x1, y1, z1, x2, y2, z2, mesh_color);
                    draw_line(out_rgba, &mut depth_buffer, w, h, x2, y2, z2, x0, y0, z0, mesh_color);
                }
            }
        }

        // 3. Render Precipitation Particles
        if weather_intensity > 0.01 {
            let particle_count = ((weather_intensity * 600.0) as usize).min(1000);
            let wind_offset = (weather_wind_speed * 0.05) as i32;

            for i in 0..particle_count {
                // Pseudo-random deterministic hash
                let seed = (self.frame_counter as usize * 17) ^ (i * 2654435761);
                let px = (seed % w) as i32;
                let speed = 4 + (seed % 8);
                let py = ((self.frame_counter as usize * speed + i * 29) % h) as i32;

                match weather_type {
                    WeatherType::Rain => {
                        // Rain streaks
                        let end_x = px + wind_offset;
                        let end_y = py + 6;
                        draw_streak(out_rgba, w, h, px, py, end_x, end_y, [180, 210, 255]);
                    }
                    WeatherType::IonStorm => {
                        // Ion sparks
                        let spark_color = if (i % 2) == 0 {
                            [255, 60, 220] // Magenta
                        } else {
                            [60, 240, 255] // Cyan
                        };
                        draw_pixel(out_rgba, w, h, px, py, spark_color);
                        draw_pixel(out_rgba, w, h, px + 1, py, spark_color);
                    }
                    WeatherType::Snow => {
                        // Snow flakes
                        let flake_color = [240, 245, 255];
                        draw_pixel(out_rgba, w, h, px, py, flake_color);
                    }
                    _ => {}
                }
            }
        }
    }
}

#[inline]
fn draw_pixel(buffer: &mut [u8], w: usize, h: usize, x: i32, y: i32, color: [u8; 3]) {
    if x >= 0 && x < (w as i32) && y >= 0 && y < (h as i32) {
        let idx = ((y as usize) * w + (x as usize)) * 4;
        buffer[idx] = color[0];
        buffer[idx + 1] = color[1];
        buffer[idx + 2] = color[2];
        buffer[idx + 3] = 255;
    }
}

#[inline]
fn draw_streak(buffer: &mut [u8], w: usize, h: usize, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 3]) {
    draw_pixel(buffer, w, h, x0, y0, color);
    draw_pixel(buffer, w, h, (x0 + x1) / 2, (y0 + y1) / 2, color);
    draw_pixel(buffer, w, h, x1, y1, color);
}

/// Bresenham line drawing with depth buffer testing
fn draw_line(
    buffer: &mut [u8],
    depth_buf: &mut [f32],
    w: usize,
    h: usize,
    mut x0: i32,
    mut y0: i32,
    z0: f32,
    x1: i32,
    y1: i32,
    z1: f32,
    color: [u8; 3],
) {
    let w_i = w as i32;
    let h_i = h as i32;

    // Trivial rejection if line is completely off-screen
    if (x0 < 0 && x1 < 0) || (x0 >= w_i && x1 >= w_i) || (y0 < 0 && y1 < 0) || (y0 >= h_i && y1 >= h_i) {
        return;
    }

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    // Cap maximum steps to twice the screen perimeter to prevent excessive stepping
    let max_allowed_steps = 2 * (w_i + h_i);
    let total_steps = dx.max(-dy).max(1).min(max_allowed_steps);
    let mut step = 0;

    loop {
        if x0 >= 0 && x0 < w_i && y0 >= 0 && y0 < h_i {
            let px = x0 as usize;
            let py = y0 as usize;
            let p_idx = py * w + px;

            let t = step as f32 / total_steps as f32;
            let z = (1.0 - t) * z0 + t * z1;

            if z > depth_buf[p_idx] {
                depth_buf[p_idx] = z;
                let b_idx = p_idx * 4;
                buffer[b_idx] = color[0];
                buffer[b_idx + 1] = color[1];
                buffer[b_idx + 2] = color[2];
                buffer[b_idx + 3] = 255;
            }
        }

        if (x0 == x1 && y0 == y1) || step >= total_steps {
            break;
        }

        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
        step += 1;
    }
}
