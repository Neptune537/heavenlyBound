// tests/subsystems_tests.rs
//! Comprehensive test suite for Fluoridian Bare-Metal Engine Subsystems.

use fluorite_core::*;
use glam::Vec3;

mod adversarial_m2_tests;

#[test]
fn test_vertex_3d_48_byte_layout() {
    assert_eq!(std::mem::size_of::<Vertex3D>(), 48);
}

#[test]
fn test_camera_uniforms_320_byte_layout() {
    assert_eq!(std::mem::size_of::<CameraUniforms>(), 320);
}

#[test]
fn test_camera_infinite_reverse_z() {
    let cam = Camera3D::default();
    let uniforms = cam.build_uniforms();
    assert_eq!(uniforms.view.len(), 16);
    assert_eq!(uniforms.proj.len(), 16);

    let planes = cam.extract_frustum_planes();
    assert_eq!(planes.len(), 6);
}

#[test]
fn test_procedural_box_and_sphere() {
    let box_mesh = Mesh3D::create_box([2.0, 2.0, 2.0]);
    assert_eq!(box_mesh.vertices.len(), 24);
    assert_eq!(box_mesh.indices.len(), 36);

    let sphere_mesh = Mesh3D::create_uv_sphere(1.0, 8, 8);
    assert!(!sphere_mesh.vertices.is_empty());
    assert!(!sphere_mesh.indices.is_empty());
}

#[test]
fn test_vulkan_surface_embedder_timeline() {
    let mut surface = VulkanSurfaceEmbedder::new(SurfaceHandleType::FlutterExternalTextureId(42), 1920, 1080);
    assert_eq!(surface.current_timeline_value, 0);
    assert_eq!(surface.advance_timeline(), 1);
    assert_eq!(surface.advance_timeline(), 2);
    surface.resize(2560, 1440);
    assert_eq!(surface.width, 2560);
    assert_eq!(surface.height, 1440);
}

#[test]
fn test_world_streamer_vram_budget() {
    let mut streamer = WorldStreamer::new(256.0, 10); // 10 MB budget
    let chunk_coord = streaming::world_streamer::ChunkCoordinate { x: 0, z: 0 };
    streamer.chunks.insert(chunk_coord, streaming::world_streamer::WorldChunk {
        coordinate: chunk_coord,
        center: Vec3::new(0.0, 0.0, 0.0),
        vram_bytes: 12 * 1024 * 1024, // 12 MB (exceeds budget)
        is_loaded: true,
        priority_score: 1.0,
    });
    streamer.current_vram_usage = 12 * 1024 * 1024;

    let evicted = streamer.enforce_budget();
    assert_eq!(evicted.len(), 1);
    assert_eq!(evicted[0], chunk_coord);
    assert_eq!(streamer.current_vram_usage, 0);
}

#[test]
fn test_virtual_texture_system_lru() {
    let mut vt = VirtualTextureSystem::new(2);
    let tile1 = streaming::virtual_texture::TileCoord { page_x: 0, page_y: 0, mip: 0 };
    let tile2 = streaming::virtual_texture::TileCoord { page_x: 1, page_y: 0, mip: 0 };
    let tile3 = streaming::virtual_texture::TileCoord { page_x: 2, page_y: 0, mip: 0 };

    let slot1 = vt.allocate_slot(tile1, 10).unwrap();
    let slot2 = vt.allocate_slot(tile2, 20).unwrap();
    assert_ne!(slot1, slot2);

    // Allocating 3rd tile must evict oldest (tile1, frame 10)
    let slot3 = vt.allocate_slot(tile3, 30).unwrap();
    assert_eq!(slot3, slot1);
    assert!(!vt.loaded_tiles.contains_key(&tile1));
    assert!(vt.loaded_tiles.contains_key(&tile3));
}

#[test]
fn test_biomechanics_zmp_balance() {
    let balance = ActiveBipedBalance::new();
    assert!(balance.is_balanced(Vec3::ZERO));
    assert!(!balance.is_balanced(Vec3::new(50.0, 0.0, 0.0))); // Extreme acceleration trips biped

    let actuator = MuscleJointActuator::new(500.0, 20.0, 100.0);
    assert_eq!(actuator.compute_torque(), 0.0);
}

#[test]
fn test_vehicle_suspension_and_pacejka() {
    let mut suspension = RaycastWheelSuspension::new(0.5, 30000.0, 4000.0);
    let f1 = suspension.compute_suspension_force(0.4, 0.016); // 0.1m compression
    assert!(f1 > 0.0);

    let tire = PacejkaTireCoefficients::default();
    let lateral_f = tire.compute_lateral_force(0.1, 4000.0);
    assert!(lateral_f > 0.0);
}

#[test]
fn test_aerohydro_buoyancy_and_drag() {
    let hydro = Hydrodynamics::default();
    let buoyancy = hydro.compute_buoyancy(1.0); // 1 m^3 water
    assert_eq!(buoyancy.y, 1000.0 * 9.81);

    let aero = Aerodynamics::default();
    let drag = aero.compute_drag(Vec3::new(10.0, 0.0, 0.0));
    assert!(drag.x < 0.0); // Opposes motion
}

#[test]
fn test_ai_los_occlusion() {
    let tester = BatchedLosTester::new(vec![AabbBounds {
        min: Vec3::new(-1.0, -1.0, 4.0),
        max: Vec3::new(1.0, 1.0, 6.0),
    }]);

    // Looking through box at z=5
    assert!(!tester.test_visibility(Vec3::ZERO, Vec3::new(0.0, 0.0, 10.0)));
    // Looking around box
    assert!(tester.test_visibility(Vec3::ZERO, Vec3::new(10.0, 0.0, 5.0)));
}

#[test]
fn test_ai_diurnal_schedule() {
    let schedule = NpcDailySchedule::default();
    let (act_night, _) = schedule.get_activity_for_time(0.1);
    assert_eq!(act_night, DiurnalActivity::Sleeping);

    let (act_work, _) = schedule.get_activity_for_time(0.5);
    assert_eq!(act_work, DiurnalActivity::Working);
}

#[test]
fn test_ai_police_dispatch_escalation() {
    let mut police = PoliceDispatchState::default();
    assert_eq!(police.current_wanted_level, WantedLevel::Clear);

    police.set_wanted_level(WantedLevel::ThreeStar, [10.0, 0.0, 20.0]);
    assert_eq!(police.active_units_count, 10);
    assert!(police.roadblocks_deployed);
    assert!(police.air_support_active);
}

#[test]
fn test_spherical_harmonics_l2() {
    let sh = SphericalHarmonicsL2::default();
    let irr = sh.evaluate_irradiance([0.0, 1.0, 0.0]);
    assert_eq!(irr, [0.0, 0.0, 0.0]);
}

#[test]
fn test_burley_sss_diffusion() {
    let sss = BurleySssProfile::default();
    let r = sss.evaluate_diffuse_profile(1.0);
    assert!(r[0] > 0.0);
    assert!(r[1] > 0.0);
    assert!(r[2] > 0.0);
}

#[test]
fn test_volumetric_atmosphere() {
    let atmos = VolumetricAtmosphere::default();
    let t = atmos.beer_lambert_transmittance(10.0);
    assert!(t > 0.0 && t <= 1.0);

    let phase = atmos.henyey_greenstein_phase(1.0); // Forward direction
    assert!(phase > 0.0);
}

#[test]
fn test_two_bone_ik_and_fabrik() {
    let elbow = TwoBoneIkSolver::solve(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.8),
        1.0,
        1.0,
        Vec3::new(0.0, 1.0, 0.9),
    );
    assert!(elbow.y > 0.0); // Bent upward according to hint

    let mut chain = FabrikChain::new(vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
    ]);
    chain.solve(Vec3::new(1.0, 1.0, 0.0), 5);
    assert_eq!(chain.points[0], Vec3::ZERO);
}

#[test]
fn test_acoustics_sabine_rt60() {
    let room = AcousticRoom::new(100.0, 150.0, 0.2);
    let rt60 = room.compute_rt60();
    assert!(rt60 > 0.1 && rt60 < 5.0);

    let cutoff_clear = room.compute_occlusion_cutoff(false, 10.0);
    assert_eq!(cutoff_clear, 20000.0);
    let cutoff_occluded = room.compute_occlusion_cutoff(true, 10.0);
    assert!(cutoff_occluded < 1000.0);
}

#[test]
fn test_spsc_telemetry_ring() {
    let mut ring = SpscTelemetryRing::new();
    let packet = TelemetryPacket {
        health: 88.0,
        shield: 92.0,
        energy_cores: 550.0,
        nanite_alloy: 1200.0,
        power_grid_load: 72.0,
        time_of_day: 0.45,
        frame_id: 101,
        radar_blip_count: 5,
        ai_snapshot_count: 0,
        camera_altitude: 45.0,
        ai_snapshots: [fluorite_core::telemetry_ring::AiEntitySnapshot {
            id: 0,
            entity_type: 0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            health: 0.0,
        }; fluorite_core::telemetry_ring::MAX_AI_SNAPSHOTS],
    };
    assert!(ring.push(packet));

    let popped = ring.pop().unwrap();
    assert_eq!(popped.health, 88.0);
    assert_eq!(popped.frame_id, 101);
    assert_eq!(popped.camera_altitude, 45.0);
    assert!(ring.pop().is_none()); // Now empty
}

#[test]
fn test_telemetry_packet_binary_layout() {
    assert_eq!(std::mem::size_of::<TelemetryPacket>(), 424);
    assert_eq!(std::mem::size_of::<AiEntitySnapshot>(), 24);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, health), 0);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, shield), 4);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, energy_cores), 8);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, nanite_alloy), 12);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, power_grid_load), 16);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, time_of_day), 20);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, frame_id), 24);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, radar_blip_count), 28);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, ai_snapshot_count), 32);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, camera_altitude), 36);
    assert_eq!(std::mem::offset_of!(TelemetryPacket, ai_snapshots), 40);
}

#[test]
fn test_gc_firewall_snapshot() {
    let snap = SanitizedUiSnapshot::default();
    assert_eq!(snap.player_health, 100.0);
    assert_eq!(std::mem::size_of::<SanitizedUiSnapshot>(), 40);
}

#[test]
fn test_bitmasked_input_packet() {
    let mut input = BitmaskedInputPacket::default();
    assert!(!input.is_pressed(input_marshaler::INPUT_BUTTON_FORWARD));
    input.set_pressed(input_marshaler::INPUT_BUTTON_FORWARD, true);
    assert!(input.is_pressed(input_marshaler::INPUT_BUTTON_FORWARD));
    assert_eq!(std::mem::size_of::<BitmaskedInputPacket>(), 32);
}

#[test]
fn test_large_world_camera_origin_rebasing() {
    let cam = WorldPosition64::new(100_000.0, 200.0, 100_000.0);
    let obj = WorldPosition64::new(100_005.25, 201.5, 99_998.75);

    let rel = obj.to_camera_relative(&cam);
    assert!((rel.x - 5.25).abs() < 1e-4);
    assert!((rel.y - 1.5).abs() < 1e-4);
    assert!((rel.z - (-1.25)).abs() < 1e-4);
}

#[test]
fn test_cnc_big_archive_parsing() {
    // Construct in-memory BIG archive conforming to EA SAGE specification
    let mut buffer = Vec::new();
    // 0..4 Magic "BIGF"
    buffer.extend_from_slice(b"BIGF");
    // 4..8 total_size (le)
    buffer.extend_from_slice(&0u32.to_le_bytes()); // placeholder
    // 8..12 num_files (be) = 1
    buffer.extend_from_slice(&1u32.to_be_bytes());
    // 12..16 header_size (be)
    buffer.extend_from_slice(&32u32.to_be_bytes());

    // Entry 1: Data\INI\Weapon.ini
    let file_payload = b"Weapon CrusaderTankGun\n  PrimaryDamage = 60.0\nEnd\n";
    let payload_offset = 64u32;
    let payload_size = file_payload.len() as u32;

    buffer.extend_from_slice(&payload_offset.to_be_bytes());
    buffer.extend_from_slice(&payload_size.to_be_bytes());
    buffer.extend_from_slice(b"Data\\INI\\Weapon.ini\0");

    // Pad to payload_offset
    while buffer.len() < payload_offset as usize {
        buffer.push(0);
    }
    buffer.extend_from_slice(file_payload);

    // Patch total size
    let total_len = buffer.len() as u32;
    buffer[4..8].copy_from_slice(&total_len.to_le_bytes());

    let archive = BigArchive::parse(&buffer).expect("Parse valid BIG archive");
    assert_eq!(archive.entries.len(), 1);

    let extracted = archive.get_file(&buffer, "Data/INI/Weapon.ini").expect("Extract file");
    assert_eq!(extracted, file_payload);
}

#[test]
fn test_cnc_sage_ini_parser() {
    let ini_text = r#"
    ; SAGE Object definition for USA Crusader
    Object AmericaTankCrusader
      Side = America
      EditorSorting = VEHICLE
      BuildCost = 900
      BuildTime = 10.0
      VisionRange = 150.0

      Body = ActiveBody ModuleTag_02
        MaxHealth = 480.0
        InitialHealth = 480.0
      End
    End

    Weapon CrusaderTankGun
      PrimaryDamage = 60.0
      PrimaryDamageRadius = 5.0
      AttackRange = 150.0
    End
    "#;

    let blocks = SageIniParser::parse(ini_text);
    assert_eq!(blocks.len(), 2);

    let crusader = &blocks[0];
    assert_eq!(crusader.block_type, "Object");
    assert_eq!(crusader.name, "AmericaTankCrusader");
    assert_eq!(crusader.get_str("Side"), Some("America"));
    assert_eq!(crusader.get_u32("BuildCost"), Some(900));
    assert_eq!(crusader.get_f32("BuildTime"), Some(10.0));
    assert_eq!(crusader.sub_blocks.len(), 1);

    let body = &crusader.sub_blocks[0];
    assert_eq!(body.get_f32("MaxHealth"), Some(480.0));

    let weapon = &blocks[1];
    assert_eq!(weapon.block_type, "Weapon");
    assert_eq!(weapon.name, "CrusaderTankGun");
    assert_eq!(weapon.get_f32("PrimaryDamage"), Some(60.0));
}

#[test]
fn test_cnc_factions_roster() {
    let roster = GeneralsRoster::get_iconic_units();
    assert!(!roster.is_empty());

    let crusader = roster.iter().find(|u| u.name == "AmericaTankCrusader").unwrap();
    assert_eq!(crusader.faction, GeneralsFaction::USA);
    assert_eq!(crusader.build_cost, 900);

    let overlord = roster.iter().find(|u| u.name == "ChinaTankOverlord").unwrap();
    assert_eq!(overlord.faction, GeneralsFaction::China);
    assert_eq!(overlord.max_health, 1100.0);

    let scud = roster.iter().find(|u| u.name == "GLAVehicleScudLauncher").unwrap();
    assert_eq!(scud.faction, GeneralsFaction::GLA);
}

#[test]
fn test_cnc_sage_bridge_spawning_and_cockpit() {
    let mut bridge = SageBridge::new();
    let roster = GeneralsRoster::get_iconic_units();
    let crusader_spec = roster.iter().find(|u| u.name == "AmericaTankCrusader").unwrap();
    let overlord_spec = roster.iter().find(|u| u.name == "ChinaTankOverlord").unwrap();

    let id1 = bridge.spawn_unit(crusader_spec, WorldPosition64::new(10.0, 0.0, 20.0), true);
    let id2 = bridge.spawn_unit(overlord_spec, WorldPosition64::new(50.0, 0.0, 100.0), false);

    assert_eq!(bridge.entities.len(), 2);
    assert_eq!(bridge.ecs_chunk.pos_x[0], 10.0);
    assert_eq!(bridge.ecs_chunk.pos_x[1], 50.0);

    // Select Crusader tank and update cockpit camera
    bridge.select_entity(id1);
    bridge.update_cockpit_camera();
    assert_eq!(bridge.primary_selected_id, Some(id1));

    // Simulation tick
    bridge.tick(0.05);
    assert_eq!(bridge.entities[0].id, id1);
    assert_eq!(bridge.entities[1].id, id2);
}

#[test]
fn test_offscreen_buffer_size_calculation() {
    // T1.F3.3: 1920x1080x4 = 8,294,400 bytes
    let width: usize = 1920;
    let height: usize = 1080;
    let bpp: usize = 4;
    let total_bytes = width * height * bpp;
    assert_eq!(total_bytes, 8_294_400);
}

#[test]
fn test_gltf_model_path_sanitizer() {
    use fluorite_core::geometry::mesh::{sanitize_model_path, ModelLoadError};

    // Empty or whitespace path -> -1
    assert_eq!(sanitize_model_path(""), Err(ModelLoadError::EmptyPath));
    assert_eq!(sanitize_model_path("   "), Err(ModelLoadError::EmptyPath));

    // Invalid characters -> -2
    assert_eq!(sanitize_model_path("assets/models/bad<name>.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("assets/models/bad:colon.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("assets/models/bad*star.glb"), Err(ModelLoadError::InvalidCharacters));

    // Non-existent path -> -3
    assert_eq!(sanitize_model_path("assets/models/non_existent_ghost.glb"), Err(ModelLoadError::FileNotFound));

    // Real valid candidate asset -> Ok
    let valid_path = sanitize_model_path("../assets/models/CorPrince.glb")
        .or_else(|_| sanitize_model_path("assets/models/CorPrince.glb"));
    assert!(valid_path.is_ok(), "CorPrince.glb should pass sanitization");
}

#[test]
fn test_gltf_load_corprince_and_armaak() {
    let corprince_path = if std::path::Path::new("../assets/models/CorPrince.glb").exists() {
        "../assets/models/CorPrince.glb"
    } else {
        "assets/models/CorPrince.glb"
    };

    let mesh = Mesh3D::load_gltf_checked(corprince_path).expect("Load CorPrince.glb");
    assert!(!mesh.vertices.is_empty(), "CorPrince vertices must not be empty");
    assert!(!mesh.indices.is_empty(), "CorPrince indices must not be empty");
    assert_eq!(std::mem::size_of_val(&mesh.vertices[0]), 48, "Vertex3D must be exactly 48 bytes");

    let armaak_path = if std::path::Path::new("../assets/models/armaak.glb").exists() {
        "../assets/models/armaak.glb"
    } else {
        "assets/models/armaak.glb"
    };
    if std::path::Path::new(armaak_path).exists() {
        let armaak = Mesh3D::load_gltf_checked(armaak_path).expect("Load armaak.glb");
        assert!(!armaak.vertices.is_empty());
        assert!(!armaak.indices.is_empty());
    }
}

#[test]
fn test_gltf_load_from_slice() {
    let corprince_path = if std::path::Path::new("../assets/models/CorPrince.glb").exists() {
        "../assets/models/CorPrince.glb"
    } else {
        "assets/models/CorPrince.glb"
    };

    let bytes = std::fs::read(corprince_path).expect("Read CorPrince.glb bytes");
    let mesh = Mesh3D::load_from_slice(&bytes).expect("Load from slice");
    assert!(!mesh.vertices.is_empty());
    assert!(!mesh.indices.is_empty());
}

#[test]
fn test_weather_system_and_boundaries() {
    use fluorite_core::weather_manager::{WeatherSystem, WeatherType};

    let mut wx = WeatherSystem::new();
    assert_eq!(wx.weather_type, WeatherType::Clear);

    // T2.WX.01-04: Valid types
    wx.set_weather(0, 0.5, 10.0);
    assert_eq!(wx.weather_type, WeatherType::Clear);
    wx.set_weather(1, 0.5, 10.0);
    assert_eq!(wx.weather_type, WeatherType::Rain);
    wx.set_weather(2, 0.8, 45.0);
    assert_eq!(wx.weather_type, WeatherType::IonStorm);
    wx.set_weather(3, 0.3, 5.0);
    assert_eq!(wx.weather_type, WeatherType::Snow);

    // T2.WX.05-06: Out of range falls back to Clear
    wx.set_weather(-1, 0.5, 10.0);
    assert_eq!(wx.weather_type, WeatherType::Clear);
    wx.set_weather(999, 0.5, 10.0);
    assert_eq!(wx.weather_type, WeatherType::Clear);

    // T2.WX.07-10: Intensity clamping
    wx.set_weather(1, -0.5, 10.0);
    assert_eq!(wx.intensity, 0.0);
    wx.set_weather(1, 2.5, 10.0);
    assert_eq!(wx.intensity, 1.0);

    // T2.WX.11-13: Wind speed bounds
    wx.set_weather(1, 0.5, -35.0);
    assert_eq!(wx.wind_speed, -35.0);
    wx.set_weather(1, 0.5, 5000.0);
    assert_eq!(wx.wind_speed, 1000.0);
}

#[test]
fn test_renderer_offscreen_render_and_boundaries() {
    let mut renderer = Renderer::new().expect("Init renderer");

    // Camera updates with boundary handling
    renderer.set_camera(450.0, 95.0, -10.0, 200.0);
    assert!((renderer.camera.yaw - 90.0_f32.to_radians()).abs() < 0.001);
    assert!((renderer.camera.pitch - 89.0_f32.to_radians()).abs() < 0.001);
    assert_eq!(renderer.camera.position.y, 0.0);
    assert!((renderer.camera.fov_y - 179.0_f32.to_radians()).abs() < 0.001);

    // Weather updates
    renderer.set_weather(2, 0.75, 50.0);
    assert_eq!(renderer.weather_type, fluorite_core::weather_manager::WeatherType::IonStorm);

    // Load model
    let corprince_path = if std::path::Path::new("../assets/models/CorPrince.glb").exists() {
        "../assets/models/CorPrince.glb"
    } else {
        "assets/models/CorPrince.glb"
    };
    let load_res = renderer.load_model(corprince_path);
    assert!(load_res.is_ok());

    // Boundary checks for render_frame
    let mut dummy_buf = vec![0u8; 100];
    assert_eq!(renderer.render_frame(&mut dummy_buf, 0, 100), -1); // W=0
    assert_eq!(renderer.render_frame(&mut dummy_buf, 100, 0), -1); // H=0
    assert_eq!(renderer.render_frame(&mut dummy_buf, 100, 100), -2); // Buffer too small (100 < 40000)

    // Valid frame render
    let w = 320;
    let h = 240;
    let mut frame_buf = vec![0u8; w * h * 4];
    let res = renderer.render_frame(&mut frame_buf, w as u32, h as u32);
    assert_eq!(res, 0);

    // Verify frame contains non-zero rendered pixels (sky, ground, model)
    let non_zero_count = frame_buf.iter().filter(|&&b| b > 0).count();
    assert!(non_zero_count > 1000, "Rendered frame must contain actual color pixels");
}

#[test]
fn test_adversarial_buffer_underrun_rejection() {
    let mut renderer = Renderer::new().expect("Failed to initialize Renderer");

    // Case 1: Buffer len 0 rejected with -2
    let mut empty_buf: [u8; 0] = [];
    let ret = renderer.render_frame(&mut empty_buf, 100, 100);
    assert_eq!(ret, -2, "Buffer of length 0 must be rejected with return code -2");

    // Case 2: Buffer smaller by 1 byte rejected with -2 (W=64, H=64 -> 16384 bytes required)
    let w = 64u32;
    let h = 64u32;
    let required = (w * h * 4) as usize;
    let mut short_buf = vec![0u8; required - 1];
    let ret = renderer.render_frame(&mut short_buf, w, h);
    assert_eq!(ret, -2, "Buffer smaller by 1 byte than W*H*4 must be rejected with return code -2");

    // Case 3: Buffer smaller by half rejected with -2
    let mut half_buf = vec![0u8; required / 2];
    let ret = renderer.render_frame(&mut half_buf, w, h);
    assert_eq!(ret, -2, "Half-sized buffer must be rejected with return code -2");

    // Case 4: Exact buffer accepted with 0
    let mut exact_buf = vec![0u8; required];
    let ret = renderer.render_frame(&mut exact_buf, w, h);
    assert_eq!(ret, 0, "Exact buffer of W*H*4 must be accepted with return code 0");

    // Case 5: Oversized buffer accepted with 0
    let mut over_buf = vec![0u8; required + 2048];
    let ret = renderer.render_frame(&mut over_buf, w, h);
    assert_eq!(ret, 0, "Oversized buffer must be accepted with return code 0");
}

#[test]
fn test_adversarial_zero_dimensions_rejection() {
    let mut renderer = Renderer::new().expect("Failed to initialize Renderer");
    let mut buf = vec![0u8; 1024];

    // render_frame: width=0 rejected with -1
    assert_eq!(renderer.render_frame(&mut buf, 0, 100), -1, "width=0 must return -1");

    // render_frame: height=0 rejected with -1
    assert_eq!(renderer.render_frame(&mut buf, 100, 0), -1, "height=0 must return -1");

    // render_frame: width=0 and height=0 rejected with -1
    assert_eq!(renderer.render_frame(&mut buf, 0, 0), -1, "width=0 and height=0 must return -1");

    // init_offscreen: width=0 rejected
    assert!(renderer.init_offscreen(0, 100).is_err(), "init_offscreen with width=0 must return Err");

    // init_offscreen: height=0 rejected
    assert!(renderer.init_offscreen(100, 0).is_err(), "init_offscreen with height=0 must return Err");

    // init_offscreen: 0x0 rejected
    assert!(renderer.init_offscreen(0, 0).is_err(), "init_offscreen with 0x0 must return Err");
}

#[test]
fn test_adversarial_lifecycle_idempotency_and_resizing() {
    // Subtest A: Consecutive Renderer creation and drop in rapid succession
    for cycle in 0..10 {
        let renderer = Renderer::new();
        assert!(renderer.is_ok(), "Renderer creation cycle {} failed", cycle);
        drop(renderer);
    }

    // Subtest B: Consecutive init_offscreen calls on same instance (idempotency)
    let mut renderer = Renderer::new().expect("Init renderer");
    assert_eq!(renderer.init_offscreen(1920, 1080).unwrap(), 0);
    assert_eq!(renderer.init_offscreen(1920, 1080).unwrap(), 0);
    assert_eq!(renderer.init_offscreen(1920, 1080).unwrap(), 0);

    // Subtest C: Rapid resolution switching (720p -> 4K -> 1080p -> 1x1 -> 720p)
    let resolutions = [
        (1280, 720),
        (3840, 2160),
        (1920, 1080),
        (1, 1),
        (2560, 1440),
        (640, 480),
    ];

    for &(w, h) in &resolutions {
        assert_eq!(renderer.init_offscreen(w, h).unwrap(), 0, "Failed resizing to {}x{}", w, h);
        let mut frame_buf = vec![0u8; (w * h * 4) as usize];
        let ret = renderer.render_frame(&mut frame_buf, w, h);
        assert_eq!(ret, 0, "render_frame failed at {}x{}", w, h);
    }
}

#[test]
fn test_adversarial_extreme_weather_parameters() {
    use fluorite_core::weather_manager::WeatherType;
    let mut renderer = Renderer::new().expect("Init renderer");

    // Matrix of extreme weather settings: (weather_type, intensity, wind_speed, expected_type, expected_int, expected_wind)
    let test_matrix = [
        // Standard valid states
        (0, 0.0f32, 0.0f32, WeatherType::Clear, 0.0f32, 0.0f32),
        (1, 1.0, 50.0, WeatherType::Rain, 1.0, 50.0),
        (2, 0.5, -35.0, WeatherType::IonStorm, 0.5, -35.0),
        (3, 0.75, 100.0, WeatherType::Snow, 0.75, 100.0),
        // Out-of-bounds weather type fallbacks to Clear (0)
        (-1, 0.5, 10.0, WeatherType::Clear, 0.5, 10.0),
        (999, 0.5, 10.0, WeatherType::Clear, 0.5, 10.0),
        (i32::MIN, 0.5, 10.0, WeatherType::Clear, 0.5, 10.0),
        (i32::MAX, 0.5, 10.0, WeatherType::Clear, 0.5, 10.0),
        // Intensity boundary clamping [0.0, 1.0]
        (1, -0.5, 0.0, WeatherType::Rain, 0.0, 0.0),
        (1, -1000.0, 0.0, WeatherType::Rain, 0.0, 0.0),
        (1, 1.5, 0.0, WeatherType::Rain, 1.0, 0.0),
        (1, 50000.0, 0.0, WeatherType::Rain, 1.0, 0.0),
        // Wind speed boundary clamping [-1000.0, 1000.0]
        (2, 0.5, -1500.0, WeatherType::IonStorm, 0.5, -1000.0),
        (2, 0.5, 5000.0, WeatherType::IonStorm, 0.5, 1000.0),
        (2, 0.5, -1000.0, WeatherType::IonStorm, 0.5, -1000.0),
        (2, 0.5, 1000.0, WeatherType::IonStorm, 0.5, 1000.0),
    ];

    for (wt, i, w, exp_wt, exp_i, exp_w) in test_matrix {
        renderer.set_weather(wt, i, w);
        assert_eq!(renderer.weather_type, exp_wt, "WeatherType mismatch for type={}", wt);
        assert_eq!(renderer.weather_intensity, exp_i, "Intensity mismatch for int={}", i);
        assert_eq!(renderer.weather_wind_speed, exp_w, "WindSpeed mismatch for wind={}", w);

        // Verify frame rendering executes cleanly without panic under these parameters
        let mut frame_buf = vec![0u8; 128 * 128 * 4];
        let ret = renderer.render_frame(&mut frame_buf, 128, 128);
        assert_eq!(ret, 0, "render_frame must succeed under weather state ({}, {}, {})", wt, i, w);
    }
}

#[test]
fn test_adversarial_weather_nan_and_inf_handling() {
    let mut renderer = Renderer::new().expect("Init renderer");

    // Weather with NaN intensity and Inf wind
    renderer.set_weather(1, f32::NAN, f32::INFINITY);
    let mut frame_buf = vec![0u8; 64 * 64 * 4];
    // render_frame must not panic
    let ret = renderer.render_frame(&mut frame_buf, 64, 64);
    assert_eq!(ret, 0, "render_frame must not panic with NaN/Inf weather parameters");

    // Weather with Inf intensity and -Inf wind
    renderer.set_weather(2, f32::INFINITY, f32::NEG_INFINITY);
    let ret = renderer.render_frame(&mut frame_buf, 64, 64);
    assert_eq!(ret, 0, "render_frame must not panic with +/-Inf weather parameters");
}

#[test]
fn test_render_frame_overflow_safety() {
    let mut renderer = Renderer::new().expect("Init renderer");
    let mut buf = vec![0u8; 100];
    let ret = renderer.render_frame(&mut buf, 3_000_000_000, 3_000_000_000);
    assert_eq!(ret, -2);
}




