// src/weather_manager.rs
//! Weather management subsystem supporting Clear, Rain, Ion Storm, and Snow environments.
//! Aligned with PROJECT.md §Architecture and TEST_READY.md T1.F5.5 / T2.WX.01-13.

use std::time::Duration;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeatherType {
    #[default]
    Clear = 0,
    Rain = 1,
    IonStorm = 2,
    Snow = 3,
}

impl WeatherType {
    pub fn from_i32(val: i32) -> Self {
        match val {
            0 => WeatherType::Clear,
            1 => WeatherType::Rain,
            2 => WeatherType::IonStorm,
            3 => WeatherType::Snow,
            _ => WeatherType::Clear,
        }
    }
}

impl From<i32> for WeatherType {
    fn from(val: i32) -> Self {
        Self::from_i32(val)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct WeatherUBO {
    // 0‑1 where 0 = midnight, 0.5 = noon
    pub time_of_day: f32,
    // Sun direction (world space) – normalized
    pub sun_dir: [f32; 3],
    // Sun intensity (luminance)
    pub sun_intensity: f32,
    // Precipitation strength 0‑1
    pub precip_strength: f32,
    // Wind direction (XZ plane)
    pub wind_dir: [f32; 2],
    // Wind speed (m/s)
    pub wind_speed: f32,
    // Fog density (exponential factor)
    pub fog_density: f32,
    // Padding for alignment (8 bytes)
    pub _pad: [f32; 2],
}

#[derive(Debug, Clone)]
pub struct WeatherSystem {
    pub weather_type: WeatherType,
    pub intensity: f32,
    pub wind_speed: f32,
    pub ubo: WeatherUBO,
}

impl Default for WeatherSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl WeatherSystem {
    pub fn new() -> Self {
        Self {
            weather_type: WeatherType::Clear,
            intensity: 0.0,
            wind_speed: 0.0,
            ubo: WeatherUBO::default(),
        }
    }

    /// Sanitizes weather parameters per T2.WX.01-13 boundary rules
    pub fn sanitize(weather_type: i32, intensity: f32, wind_speed: f32) -> (WeatherType, f32, f32) {
        let wt = WeatherType::from_i32(weather_type);
        let clamped_intensity = intensity.clamp(0.0, 1.0);
        let clamped_wind = wind_speed.clamp(-1000.0, 1000.0);
        (wt, clamped_intensity, clamped_wind)
    }

    /// Update weather state with bounds validation
    pub fn set_weather(&mut self, weather_type: i32, intensity: f32, wind_speed: f32) {
        let (wt, i, w) = Self::sanitize(weather_type, intensity, wind_speed);
        self.weather_type = wt;
        self.intensity = i;
        self.wind_speed = w;
        self.ubo.precip_strength = i;
        self.ubo.wind_speed = w;
    }
}

pub struct WeatherManager {
    pub state: WeatherUBO,
    pub system: WeatherSystem,
    elapsed: Duration,
}

impl WeatherManager {
    pub fn new() -> Self {
        Self {
            state: WeatherUBO::default(),
            system: WeatherSystem::new(),
            elapsed: Duration::ZERO,
        }
    }

    /// Update weather simulation – `delta_seconds` is the frame time.
    pub fn update(&mut self, delta_seconds: f32) {
        self.elapsed += Duration::from_secs_f32(delta_seconds);

        // Advance time of day (wrap at 24 h -> 0-1 range)
        self.state.time_of_day = ((self.state.time_of_day + delta_seconds / 86_400.0) % 1.0) as f32;

        // Simple sun model: sun rises at 0.25 (6 am) and sets at 0.75 (6 pm).
        let angle = self.state.time_of_day * std::f32::consts::TAU;
        self.state.sun_dir = [angle.sin(), angle.cos(), 0.0];
        self.state.sun_intensity = (self.state.sun_dir[1] * 1.5).max(0.0);

        // Very simple precipitation schedule – rain peaks at dusk.
        let precip = (self.state.time_of_day - 0.75).abs() * 2.0; // 0 at 0.75, 1 at 0.5/1.0
        self.state.precip_strength = precip.clamp(0.0, 0.3);

        // Wind varies with time of day as an example.
        self.state.wind_dir = [self.state.time_of_day.sin(), self.state.time_of_day.cos()];
        self.state.wind_speed = 5.0 + 3.0 * self.state.time_of_day;

        // Fog grows when it rains.
        self.state.fog_density = 0.0001 + self.state.precip_strength * 0.0005;
    }

    pub fn set_weather(&mut self, weather_type: i32, intensity: f32, wind_speed: f32) {
        self.system.set_weather(weather_type, intensity, wind_speed);
        self.state.precip_strength = self.system.intensity;
        self.state.wind_speed = self.system.wind_speed;
    }

    pub fn ubo(&self) -> WeatherUBO {
        self.state
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }
}
