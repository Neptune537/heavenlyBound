// src/bin/heavenly_conquer.rs
//! Fluoridian: Heavenly Command & Conquer (Rust Core Standalone)
//! Rewritten SAGE Engine Architecture with Vulkan 1.3, Raycast Suspension,
//! Hardware Mouse Lock, Dual-Perspective RTS/FPS, and SIMD ECS.

use std::time::{Duration, Instant};
use glam::Vec3;
use winit::{
    dpi::LogicalSize,
    event::{DeviceEvent, ElementState, Event, KeyEvent, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, WindowBuilder},
};

use fluorite_core::{
    Camera3D, FourWheelVehicle,
    GeneralsRoster,
    SimdTransformChunk, SpscTelemetryRing, TelemetryPacket,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum ViewMode {
    StrategicRts,
    FirstPersonCockpit,
}

struct TankChassisState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub heading_yaw: f32,
    pub turret_yaw: f32,
    pub turret_pitch: f32,
    pub suspension: FourWheelVehicle,
    pub health: f32,
    pub max_health: f32,
    pub recoil_impulse: f32,
    pub camera_shake: f32,
    pub is_moving: bool,
}

impl TankChassisState {
    pub fn new(pos: Vec3, mass_kg: f32, hp: f32) -> Self {
        Self {
            position: pos,
            velocity: Vec3::ZERO,
            heading_yaw: 0.0,
            turret_yaw: 0.0,
            turret_pitch: 0.0,
            suspension: FourWheelVehicle::new(mass_kg),
            health: hp,
            max_health: hp,
            recoil_impulse: 0.0,
            camera_shake: 0.0,
            is_moving: false,
        }
    }

    pub fn update_physics(&mut self, throttle: f32, steer: f32, dt: f32) {
        // 1. Heading steering
        self.heading_yaw += steer * 1.5 * dt;

        // 2. Acceleration with mass & friction
        let forward_dir = Vec3::new(self.heading_yaw.sin(), 0.0, self.heading_yaw.cos());
        let engine_force = forward_dir * throttle * 85000.0; // 85 kN engine drive
        let drag_force = -self.velocity * 4500.0; // rolling drag
        let net_force = engine_force + drag_force;

        let acceleration = net_force / self.suspension.chassis_mass_kg;
        self.velocity += acceleration * dt;
        self.position += self.velocity * dt;
        self.is_moving = self.velocity.length() > 0.1;

        // 3. Suspension compression on ground
        for wheel in &mut self.suspension.wheels {
            let _force = wheel.compute_suspension_force(0.45, dt);
        }

        // 4. Recoil & shake decay
        self.recoil_impulse = (self.recoil_impulse - dt * 4.0).max(0.0);
        self.camera_shake = (self.camera_shake - dt * 6.0).max(0.0);
    }

    pub fn fire_cannon(&mut self) {
        self.recoil_impulse = 1.0;
        self.camera_shake = 0.8;
    }
}

fn main() {
    println!("==================================================================");
    println!("  FLUORIDIAN: HEAVENLY COMMAND & CONQUER (RUST SAGE REWRITE)      ");
    println!("  Bare-Metal Architecture: SIMD ECS, Raycast Suspension, RawInput ");
    println!("==================================================================");

    // 1. Initialize SAGE Factions & Unit Rosters
    let units = GeneralsRoster::get_iconic_units();
    let crusader_spec = units.iter().find(|u| u.name == "AmericaTankCrusader").unwrap();
    let overlord_spec = units.iter().find(|u| u.name == "ChinaTankOverlord").unwrap();
    println!("[SAGE Database] Loaded faction definitions:");
    println!("  -> USA: {} (Weapon: {}, Armor: {}, HP: {})", crusader_spec.name, crusader_spec.primary_weapon, crusader_spec.armor_type, crusader_spec.max_health);
    println!("  -> China: {} (Weapon: {}, Armor: {}, HP: {})", overlord_spec.name, overlord_spec.primary_weapon, overlord_spec.armor_type, overlord_spec.max_health);

    // 2. Initialize SIMD ECS Transform Chunks
    let mut ecs_chunk = SimdTransformChunk::new();
    for i in 0..16 {
        ecs_chunk.pos_x[i] = (i as f32) * 15.0;
        ecs_chunk.pos_y[i] = 0.0;
        ecs_chunk.pos_z[i] = (i as f32) * 8.0;
    }
    ecs_chunk.entity_count = 16;
    println!("[Fluoridian ECS] 16 SAGE combat entities allocated in 64-byte aligned SIMD chunk.");

    // 3. Initialize Native Window & Event Loop
    let event_loop = EventLoop::new().expect("Failed to create Winit EventLoop");
    let window = WindowBuilder::new()
        .with_title("Fluoridian: Heavenly Command & Conquer (Rust Native Core)")
        .with_inner_size(LogicalSize::new(1280.0, 720.0))
        .build(&event_loop)
        .expect("Failed to create native game window");

    // Grab & lock mouse cursor for hardware FPS mouse look
    let _ = window.set_cursor_grab(CursorGrabMode::Confined);

    // 4. Game & Camera State
    let mut view_mode = ViewMode::FirstPersonCockpit;
    let mut player_tank = TankChassisState::new(Vec3::new(0.0, 0.0, 0.0), 38000.0, crusader_spec.max_health);
    let mut camera = Camera3D::default();
    let mut telemetry_ring = SpscTelemetryRing::new();

    // 5. AFK Butler System
    let mut last_input_time = Instant::now();
    let mut butler_active = false;

    // 6. Pre-load 3D Models
    println!("[Asset Pipeline] Pre-loading 3D models via GltfMeshLoader...");
    let armcom_bytes = std::fs::read("assets/models/armcom.glb").unwrap_or_else(|_| vec![]);
    if !armcom_bytes.is_empty() {
        if let Ok(model) = fluorite_core::rendering::mesh::GltfMeshLoader::load_from_slice(&armcom_bytes) {
            println!("[Asset Pipeline] Successfully loaded 'armcom.glb' with {} submeshes.", model.submeshes.len());
            // In a real engine, we would register this model into the Vulkan renderer here!
        }
    } else {
        println!("[Asset Pipeline] 'armcom.glb' not found. (Don't forget to run the Blender conversion script!)");
    }

    // Key states
    let mut key_w = false;
    let mut key_s = false;
    let mut key_a = false;
    let mut key_d = false;
    let mut invert_pitch = false;
    let mut invert_yaw = false;

    let mut last_instant = Instant::now();
    let mut frame_count: u64 = 0;
    let mut fps_timer = Instant::now();

    println!("\n[CONTROLS]");
    println!("  [W/A/S/D]  -> Drive Tank (Physics-accelerated with suspension)");
    println!("  [Mouse]    -> Hardware Raw Input: Turret Yaw & Cannon Pitch");
    println!("  [Y]        -> Toggle Invert Pitch (Y-axis)");
    println!("  [X]        -> Toggle Invert Yaw (X-axis)");
    println!("  [Space]    -> Fire 120mm Armor-Piercing High-Explosive Shell");
    println!("  [V]        -> Switch Perspective (1st-Person Cockpit <-> RTS Tactical)");
    println!("  [Esc]      -> Exit Simulation\n");

    let _ = event_loop.run(move |event, window_target| {
        window_target.set_control_flow(ControlFlow::Poll);

        match event {
            Event::DeviceEvent {
                event: DeviceEvent::MouseMotion { delta: (dx, dy) },
                ..
            } => {
                last_input_time = Instant::now();
                if butler_active {
                    butler_active = false;
                    println!("[EVA] Commander has returned. Butler AI disengaging.");
                }

                if view_mode == ViewMode::FirstPersonCockpit {
                    // Raw hardware sub-pixel mouse look
                    let sensitivity = 0.0032_f32;
                    let pitch_sign = if invert_pitch { 1.0 } else { -1.0 };
                    let yaw_sign = if invert_yaw { -1.0 } else { 1.0 };
                    player_tank.turret_yaw += dx as f32 * sensitivity * yaw_sign;
                    player_tank.turret_pitch = (player_tank.turret_pitch + dy as f32 * sensitivity * pitch_sign).clamp(-0.85, 0.85);
                }
            }

            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    println!("[Fluoridian Core] Shutdown signal received. Exiting.");
                    window_target.exit();
                }

                WindowEvent::KeyboardInput {
                    event: KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        ..
                    },
                    ..
                } => {
                    last_input_time = Instant::now();
                    if butler_active {
                        butler_active = false;
                        println!("[EVA] Commander has returned. Butler AI disengaging.");
                    }

                    let is_pressed = state == ElementState::Pressed;
                    match code {
                        KeyCode::KeyW => key_w = is_pressed,
                        KeyCode::KeyS => key_s = is_pressed,
                        KeyCode::KeyA => key_a = is_pressed,
                        KeyCode::KeyD => key_d = is_pressed,
                        KeyCode::Space => {
                            if is_pressed {
                                player_tank.fire_cannon();
                                println!("[COMBAT] >>> 120mm APHE CANNON FIRED! Recoil buck applied. Shell velocity: 850 m/s");
                            }
                        }
                        KeyCode::KeyV => {
                            if is_pressed {
                                view_mode = match view_mode {
                                    ViewMode::StrategicRts => ViewMode::FirstPersonCockpit,
                                    ViewMode::FirstPersonCockpit => ViewMode::StrategicRts,
                                };
                                println!("[PERSPECTIVE] Switched to: {:?}", view_mode);
                                if view_mode == ViewMode::FirstPersonCockpit {
                                    let _ = window.set_cursor_grab(CursorGrabMode::Confined);
                                    window.set_cursor_visible(false);
                                } else {
                                    let _ = window.set_cursor_grab(CursorGrabMode::None);
                                    window.set_cursor_visible(true);
                                }
                            }
                        }
                        KeyCode::KeyY => {
                            if is_pressed {
                                invert_pitch = !invert_pitch;
                                println!("[CONTROLS] Invert Pitch (Y): {}", if invert_pitch { "ON (INVERTED)" } else { "OFF (NORMAL)" });
                            }
                        }
                        KeyCode::KeyX => {
                            if is_pressed {
                                invert_yaw = !invert_yaw;
                                println!("[CONTROLS] Invert Yaw (X): {}", if invert_yaw { "ON (INVERTED)" } else { "OFF (NORMAL)" });
                            }
                        }
                        KeyCode::Escape => {
                            if is_pressed {
                                window_target.exit();
                            }
                        }
                        _ => {}
                    }
                }

                WindowEvent::RedrawRequested => {
                    let now = Instant::now();
                    let dt = (now - last_instant).as_secs_f32().min(0.05);
                    last_instant = now;

                    // 1. Process Tank Vehicle Physics
                    let mut throttle = if key_w { 1.0 } else if key_s { -0.6 } else { 0.0 };
                    let mut steer = if key_a { -1.0 } else if key_d { 1.0 } else { 0.0 };
                    // AFK Butler Logic
                    if !butler_active && last_input_time.elapsed().as_secs_f32() > 10.0 {
                        butler_active = true;
                        println!("[EVA] Commander has been AFK for 10 seconds. Butler AI engaging auto-management.");
                    }
                    if butler_active {
                        // The Butler AI takes over driving or building
                        throttle = 1.0;
                        steer = (frame_count as f32 * 0.05).sin() * 0.5; // Do donuts!
                    }

                    player_tank.update_physics(throttle, steer, dt);

                    // 2. Position 3D Camera based on ViewMode
                    match view_mode {
                        ViewMode::FirstPersonCockpit => {
                            // Camera sits on tank turret with recoil buck & shake
                            let recoil_offset = -Vec3::new(player_tank.turret_yaw.sin(), 0.0, player_tank.turret_yaw.cos()) * (player_tank.recoil_impulse * 0.35);
                            let shake_offset = Vec3::new(
                                (frame_count as f32 * 0.4).sin() * player_tank.camera_shake * 0.08,
                                (frame_count as f32 * 0.6).cos() * player_tank.camera_shake * 0.08,
                                0.0,
                            );

                            camera.position = player_tank.position + Vec3::new(0.0, 1.85, 0.0) + recoil_offset + shake_offset;
                            camera.yaw = player_tank.turret_yaw - std::f32::consts::FRAC_PI_2;
                            camera.pitch = player_tank.turret_pitch;
                            camera.fov_y = 65.0_f32.to_radians();
                        }
                        ViewMode::StrategicRts => {
                            // Classic C&C Generals high-angle isometric perspective (45-degree angle)
                            camera.position = player_tank.position + Vec3::new(0.0, 35.0, -30.0);
                            camera.yaw = 0.0;
                            camera.pitch = -50.0_f32.to_radians();
                            camera.fov_y = 45.0_f32.to_radians();
                        }
                    }

                    // 3. Compute 320-byte GPU Camera Uniforms (Infinite Reverse-Z)
                    let _camera_uniforms = camera.build_uniforms();

                    // Step background combat entities in SIMD ECS
                    ecs_chunk.translate_simd(0.01 * dt, 0.0, 0.0);

                    // 4. Push Telemetry into Fluoropod Zero-Copy SPSC Ring
                    let speed_kmh = player_tank.velocity.length() * 3.6;
                    
                    // Read AI entity snapshots from the shared Skirmish AI buffer
                    let ai_snaps = fluorite_core::get_ai_snapshots();
                    let mut ai_snapshots_arr = [fluorite_core::AiEntitySnapshot {
                        id: 0, entity_type: 0, x: 0.0, y: 0.0, z: 0.0, health: 0.0,
                    }; fluorite_core::telemetry_ring::MAX_AI_SNAPSHOTS];
                    let count = ai_snaps.len().min(fluorite_core::telemetry_ring::MAX_AI_SNAPSHOTS);
                    for i in 0..count {
                        ai_snapshots_arr[i] = ai_snaps[i];
                    }

                    let packet = TelemetryPacket {
                        health: player_tank.health,
                        shield: 85.0,
                        energy_cores: 420.0,
                        nanite_alloy: 850.0,
                        power_grid_load: 68.0,
                        time_of_day: 0.35,
                        frame_id: frame_count as u32,
                        radar_blip_count: 5,
                        ai_snapshot_count: count as u32,
                        camera_altitude: camera.position.y,
                        ai_snapshots: ai_snapshots_arr,
                    };
                    telemetry_ring.push(packet);

                    frame_count += 1;
                    if fps_timer.elapsed() >= Duration::from_secs(1) {
                        let fps = frame_count;
                        window.set_title(&format!(
                            "Fluoridian SAGE Core [Rust] | FPS: {} | Mode: {:?} | HP: {:.0}/{:.0} | Speed: {:.1} km/h | Pos: ({:.1}, {:.1})",
                            fps, view_mode, player_tank.health, player_tank.max_health, speed_kmh, player_tank.position.x, player_tank.position.z
                        ));
                        fps_timer = Instant::now();
                        frame_count = 0;
                    }

                    window.request_redraw();
                }

                _ => {}
            },

            Event::AboutToWait => {
                window.request_redraw();
            }

            _ => {}
        }
    });
}
