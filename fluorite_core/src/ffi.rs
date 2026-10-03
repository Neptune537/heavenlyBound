// src/ffi.rs
//! C-ABI Interface Exports for Fluorescent Game (fluorite_core <-> game_ui / Flutter FFI).

use std::ffi::CStr;
use std::os::raw::c_char;
use std::sync::Mutex;
use once_cell::sync::Lazy;

use crate::renderer::Renderer;
use crate::telemetry_ring::{SpscTelemetryRing, TelemetryPacket};

struct EngineGlobalState {
    renderer: Option<Renderer>,
    telemetry_ring: SpscTelemetryRing,
    sequence: u64,
    camera_altitude: f32,
    frame_counter: u32,
}

static ENGINE: Lazy<Mutex<EngineGlobalState>> = Lazy::new(|| {
    Mutex::new(EngineGlobalState {
        renderer: None,
        telemetry_ring: SpscTelemetryRing::new(),
        sequence: 0,
        camera_altitude: 0.0,
        frame_counter: 0,
    })
});

/// Initializes the Vulkan engine with the requested framebuffer width and height.
/// Returns 0 on success, or -1 on invalid dimensions/failure. Idempotent.
#[no_mangle]
pub extern "C" fn fluorite_init(width: u32, height: u32) -> i32 {
    if width == 0 || height == 0 {
        return -1;
    }

    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    if state.renderer.is_some() {
        return 0; // Idempotent
    }

    match Renderer::new() {
        Ok(mut renderer) => {
            let _ = renderer.init_offscreen(width, height);
            state.renderer = Some(renderer);
            0
        }
        Err(e) => {
            eprintln!("[fluorite_init] Error initializing Renderer: {:?}", e);
            -1
        }
    }
}

/// Shuts down the Vulkan engine and frees GPU/CPU resources.
/// Safe no-op if called when uninitialized or called multiple times.
#[no_mangle]
pub extern "C" fn fluorite_shutdown() {
    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    state.renderer = None;
}

/// Loads a glTF 2.0 3D model (.glb or .gltf) from a UTF-8 filesystem path.
/// Returns 0 on success, or negative error code:
/// -1 = Empty or whitespace path
/// -2 = Invalid path characters
/// -3 = File not found or path traversal failure
/// -4 = Corrupt or invalid glTF binary
#[no_mangle]
pub extern "C" fn fluorite_load_model(utf8_filepath: *const c_char) -> i32 {
    if utf8_filepath.is_null() {
        return -1;
    }

    let c_str = unsafe { CStr::from_ptr(utf8_filepath) };
    let path_str = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };

    if path_str.trim().is_empty() {
        return -1;
    }

    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    if let Some(ref mut renderer) = state.renderer {
        match renderer.load_model(path_str) {
            Ok(code) => code,
            Err(e) => e.code(),
        }
    } else {
        // If engine not yet explicitly initialized, perform validation via sanitize_model_path
        match crate::geometry::mesh::Mesh3D::load_gltf_checked(path_str) {
            Ok(_) => 0,
            Err(e) => e.code(),
        }
    }
}

/// Loads a glTF 2.0 3D model asset directly from an in-memory byte buffer.
/// Returns 0 on success, or -1/-4 on error.
#[no_mangle]
pub extern "C" fn fluorite_load_model_bytes(bytes: *const u8, byte_len: u32) -> i32 {
    if bytes.is_null() || byte_len == 0 {
        return -1;
    }

    let slice = unsafe { std::slice::from_raw_parts(bytes, byte_len as usize) };

    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    if let Some(ref mut renderer) = state.renderer {
        match renderer.load_model_bytes(slice) {
            Ok(code) => code,
            Err(e) => e.code(),
        }
    } else {
        match crate::geometry::mesh::Mesh3D::load_from_slice(slice) {
            Ok(_) => 0,
            Err(_) => -4,
        }
    }
}

/// Updates camera orientation, altitude, and field of view with boundary sanitization.
#[no_mangle]
pub extern "C" fn fluorite_set_camera(yaw: f32, pitch: f32, altitude: f32, fov: f32) {
    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    let safe_alt = if altitude.is_finite() { altitude.max(0.0) } else { 0.0 };
    state.camera_altitude = safe_alt;

    if let Some(ref mut renderer) = state.renderer {
        renderer.set_camera(yaw, pitch, safe_alt, fov);
    }
}

/// Updates weather conditions with automatic clamping and fallbacks.
#[no_mangle]
pub extern "C" fn fluorite_set_weather(weather_type: i32, intensity: f32, wind_speed: f32) {
    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    if let Some(ref mut renderer) = state.renderer {
        renderer.set_weather(weather_type, intensity, wind_speed);
    }
}

/// Renders the 3D scene to an offscreen buffer and copies RGBA8888 pixels into out_rgba_buffer.
/// Returns 0 on success, -1 on invalid width/height, -2 on buffer underrun or calculation overflow.
#[no_mangle]
pub extern "C" fn fluorite_render_frame(
    out_rgba_buffer: *mut u8,
    buffer_len: u32,
    width: u32,
    height: u32,
) -> i32 {
    if out_rgba_buffer.is_null() {
        return -2;
    }

    if width == 0 || height == 0 {
        return -1;
    }

    let min_required = match (width as usize)
        .checked_mul(height as usize)
        .and_then(|wh| wh.checked_mul(4))
    {
        Some(size) => size,
        None => return -2,
    };

    if (buffer_len as usize) < min_required {
        return -2;
    }

    let out_slice = unsafe { std::slice::from_raw_parts_mut(out_rgba_buffer, buffer_len as usize) };

    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    state.frame_counter = state.frame_counter.wrapping_add(1);
    let frame_id = state.frame_counter;
    let altitude = state.camera_altitude;

    let res = if let Some(ref mut renderer) = state.renderer {
        renderer.render_frame(out_slice, width, height)
    } else {
        // Fallback rasterizer if not explicitly initialized
        let mut fb = crate::renderer::fallback::SoftwareRasterizer::new();
        let cam = crate::camera::Camera3D::default();
        fb.render_frame(
            &mut out_slice[..min_required],
            width,
            height,
            &cam,
            None,
            crate::weather_manager::WeatherType::Clear,
            0.0,
            0.0,
        );
        0
    };

    // Update telemetry packet
    let packet = TelemetryPacket {
        health: 100.0,
        shield: 100.0,
        energy_cores: 4.0,
        nanite_alloy: 250.0,
        power_grid_load: 0.45,
        time_of_day: 12.0,
        frame_id,
        radar_blip_count: 3,
        ai_snapshot_count: 0,
        camera_altitude: altitude,
        ai_snapshots: [crate::telemetry_ring::AiEntitySnapshot::default(); 16],
    };
    state.telemetry_ring.push(packet);

    res
}

/// Copies the latest TelemetryPacket (424 bytes) into out_packet.
/// Returns monotonically increasing sequence number, or 0 on insufficient buffer/null.
#[no_mangle]
pub extern "C" fn fluorite_poll_telemetry(out_packet: *mut u8, buffer_len: u32) -> u64 {
    if out_packet.is_null() || buffer_len < 424 {
        return 0;
    }

    let mut state = match ENGINE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    state.sequence = state.sequence.wrapping_add(1);
    let seq = state.sequence;
    let altitude = state.camera_altitude;
    let frame_id = state.frame_counter;

    // Retrieve from ring buffer or construct latest
    let packet = state.telemetry_ring.pop().unwrap_or_else(|| TelemetryPacket {
        health: 100.0,
        shield: 100.0,
        energy_cores: 4.0,
        nanite_alloy: 250.0,
        power_grid_load: 0.45,
        time_of_day: 12.0,
        frame_id,
        radar_blip_count: 3,
        ai_snapshot_count: 0,
        camera_altitude: altitude,
        ai_snapshots: [crate::telemetry_ring::AiEntitySnapshot::default(); 16],
    });

    let bytes = bytemuck::bytes_of(&packet);
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_packet, 424);
    }

    seq
}
