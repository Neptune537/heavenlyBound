// tests/adversarial_m2_tests.rs
//! Adversarial stress test suite for Milestone 2: glTF pipeline & Vulkan/Software offscreen renderer.

use fluorite_core::geometry::mesh::{Mesh3D, ModelLoadError, sanitize_model_path};
use fluorite_core::renderer::Renderer;
use fluorite_core::weather_manager::WeatherType;

/// Helper to create a minimal valid .glb with custom indices
fn create_custom_glb(indices: [u32; 3]) -> Vec<u8> {
    let json_text = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":48}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36,"target":34962}},{{"buffer":0,"byteOffset":36,"byteLength":12,"target":34963}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3","max":[1.0,1.0,0.0],"min":[0.0,0.0,0.0]}},{{"bufferView":1,"byteOffset":0,"componentType":5125,"count":3,"type":"SCALAR","max":[{}],"min":[0]}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"indices":1}}]}}],"nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}],"scene":0}}"#,
        indices.iter().max().unwrap_or(&0)
    );

    let mut json_bytes = json_text.into_bytes();
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }

    let mut bin_bytes = Vec::with_capacity(48);
    // 3 vertices: (0,0,0), (1,0,0), (0,1,0)
    let positions: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for pos in &positions {
        for f in pos {
            bin_bytes.extend_from_slice(&f.to_le_bytes());
        }
    }
    // 3 indices
    for idx in &indices {
        bin_bytes.extend_from_slice(&idx.to_le_bytes());
    }
    while bin_bytes.len() % 4 != 0 {
        bin_bytes.push(0);
    }

    let total_len = 12 + (8 + json_bytes.len()) + (8 + bin_bytes.len());
    let mut glb = Vec::with_capacity(total_len);

    // GLB Header
    glb.extend_from_slice(b"glTF");
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&(total_len as u32).to_le_bytes());

    // JSON Chunk
    glb.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"JSON");
    glb.extend_from_slice(&json_bytes);

    // BIN Chunk
    glb.extend_from_slice(&(bin_bytes.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"BIN\0");
    glb.extend_from_slice(&bin_bytes);

    glb
}

#[test]
fn test_corrupt_gltf_slices_resilience() {
    let mut renderer = Renderer::new().expect("Init renderer");

    // 1. Zero-byte empty slice
    assert!(Mesh3D::load_from_slice(&[]).is_err());
    assert_eq!(renderer.load_model_bytes(&[]), Err(ModelLoadError::EmptyPath));

    // 2. Truncated glTF magic
    let bad_magic = b"glT";
    assert!(Mesh3D::load_from_slice(bad_magic).is_err());
    assert_eq!(renderer.load_model_bytes(bad_magic), Err(ModelLoadError::InvalidGltf));

    // 3. Valid magic, truncated header (< 12 bytes)
    let trunc_hdr = b"glTF\x02\x00\x00\x00";
    assert!(Mesh3D::load_from_slice(trunc_hdr).is_err());
    assert_eq!(renderer.load_model_bytes(trunc_hdr), Err(ModelLoadError::InvalidGltf));

    // 4. Header declaring enormous length (e.g. 2GB) with no data
    let mut fake_hdr = Vec::new();
    fake_hdr.extend_from_slice(b"glTF");
    fake_hdr.extend_from_slice(&2u32.to_le_bytes()); // version 2
    fake_hdr.extend_from_slice(&0x7FFFFFFF_u32.to_le_bytes()); // 2GB length
    assert!(Mesh3D::load_from_slice(&fake_hdr).is_err());
    assert_eq!(renderer.load_model_bytes(&fake_hdr), Err(ModelLoadError::InvalidGltf));

    // 5. Corrupt JSON chunk
    let mut bad_json = Vec::new();
    bad_json.extend_from_slice(b"glTF");
    bad_json.extend_from_slice(&2u32.to_le_bytes());
    let json_bytes = b"{\"asset\": {corrupt json without closing";
    let total_len = 12 + 8 + json_bytes.len() as u32;
    bad_json.extend_from_slice(&total_len.to_le_bytes());
    bad_json.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    bad_json.extend_from_slice(b"JSON");
    bad_json.extend_from_slice(json_bytes);
    assert!(Mesh3D::load_from_slice(&bad_json).is_err());
    assert_eq!(renderer.load_model_bytes(&bad_json), Err(ModelLoadError::InvalidGltf));

    // 6. Random garbage fuzzing (64B, 1KB, 16KB, 64KB)
    for size in [64, 1024, 16384, 65536] {
        let garbage = vec![0xEEu8; size];
        assert!(Mesh3D::load_from_slice(&garbage).is_err());
        assert_eq!(renderer.load_model_bytes(&garbage), Err(ModelLoadError::InvalidGltf));
    }
}

#[test]
fn test_renderer_framebuffer_boundaries_and_zero_dimensions() {
    let mut renderer = Renderer::new().expect("Init renderer");

    let mut buf = vec![0u8; 1920 * 1080 * 4];

    // Zero dimensions
    assert_eq!(renderer.render_frame(&mut buf, 0, 0), -1);
    assert_eq!(renderer.render_frame(&mut buf, 0, 1080), -1);
    assert_eq!(renderer.render_frame(&mut buf, 1920, 0), -1);

    // Buffer underrun
    let mut small_buf = vec![0u8; 100];
    assert_eq!(renderer.render_frame(&mut small_buf, 1920, 1080), -2);
    assert_eq!(renderer.render_frame(&mut [], 1920, 1080), -2);

    // Exact 1x1 minimal render target
    let mut one_pixel = vec![0u8; 4];
    assert_eq!(renderer.render_frame(&mut one_pixel, 1, 1), 0);
    assert_eq!(one_pixel[3], 255); // Alpha must be 255

    // Exact 1920x1080 buffer
    assert_eq!(renderer.render_frame(&mut buf, 1920, 1080), 0);
}

#[test]
fn test_path_sanitization_and_traversal_boundaries() {
    // 1. Empty & whitespace
    assert_eq!(sanitize_model_path(""), Err(ModelLoadError::EmptyPath));
    assert_eq!(sanitize_model_path("   "), Err(ModelLoadError::EmptyPath));
    assert_eq!(sanitize_model_path("\t\n"), Err(ModelLoadError::EmptyPath));

    // 2. Windows invalid characters: < > " | ? *
    assert_eq!(sanitize_model_path("assets/<test>.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("assets/>test<.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("assets/\"test\".glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("assets/test|pipe.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("assets/test?query.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("assets/test*.glb"), Err(ModelLoadError::InvalidCharacters));

    // 3. Colon placement: valid only at index 1 for drive letters (e.g. C:)
    assert_eq!(sanitize_model_path(":bad.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("bad:colon.glb"), Err(ModelLoadError::InvalidCharacters));
    assert_eq!(sanitize_model_path("C::double.glb"), Err(ModelLoadError::InvalidCharacters));

    // 4. Non-existent path traversal
    assert_eq!(sanitize_model_path("../../../../non_existent_ghost.glb"), Err(ModelLoadError::FileNotFound));
    assert_eq!(sanitize_model_path("assets/models/../../../../dummy.glb"), Err(ModelLoadError::FileNotFound));

    // 5. MAX_PATH (> 260 characters)
    let long_path = format!("assets/models/{}.glb", "a".repeat(300));
    assert_eq!(sanitize_model_path(&long_path), Err(ModelLoadError::FileNotFound));
}

#[test]
fn test_camera_and_weather_extreme_boundaries() {
    let mut renderer = Renderer::new().expect("Init renderer");

    // Extreme camera angles and floats
    renderer.set_camera(f32::NAN, f32::NAN, f32::NAN, f32::NAN);
    assert_eq!(renderer.camera.yaw, 0.0);
    assert_eq!(renderer.camera.pitch, 0.0);
    assert_eq!(renderer.camera.position.y, 0.0);
    assert!((renderer.camera.fov_y - 60.0_f32.to_radians()).abs() < 1e-4);

    renderer.set_camera(f32::INFINITY, -f32::INFINITY, -100.0, 0.0);
    assert_eq!(renderer.camera.yaw, 0.0);
    assert_eq!(renderer.camera.pitch, 0.0);
    assert_eq!(renderer.camera.position.y, 0.0);
    assert!((renderer.camera.fov_y - 1.0_f32.to_radians()).abs() < 1e-4); // FOV 0 clamped to 1.0

    renderer.set_camera(720.0, 180.0, 100_000.0, 300.0);
    assert!((renderer.camera.yaw - 0.0).abs() < 1e-4); // 720 wrapped to 0
    assert!((renderer.camera.pitch - 89.0_f32.to_radians()).abs() < 1e-4); // clamped to 89
    assert_eq!(renderer.camera.position.y, 100_000.0);
    assert!((renderer.camera.fov_y - 179.0_f32.to_radians()).abs() < 1e-4); // clamped to 179

    // Extreme weather parameters
    renderer.set_weather(-1, -10.0, -5000.0);
    assert_eq!(renderer.weather_type, WeatherType::Clear);
    assert_eq!(renderer.weather_intensity, 0.0);
    assert_eq!(renderer.weather_wind_speed, -1000.0);

    renderer.set_weather(999, 50.0, 5000.0);
    assert_eq!(renderer.weather_type, WeatherType::Clear);
    assert_eq!(renderer.weather_intensity, 1.0);
    assert_eq!(renderer.weather_wind_speed, 1000.0);
}

#[test]
fn test_rapid_model_switching_stress() {
    let mut renderer = Renderer::new().expect("Init renderer");
    let mut frame_buf = vec![0u8; 128 * 128 * 4];

    let corprince_path = if std::path::Path::new("../assets/models/CorPrince.glb").exists() {
        "../assets/models/CorPrince.glb"
    } else {
        "assets/models/CorPrince.glb"
    };

    let box_mesh = Mesh3D::create_box([1.0, 1.0, 1.0]);
    let sphere_mesh = Mesh3D::create_uv_sphere(1.0, 12, 12);

    // Rapid switching loop (50 iterations)
    for i in 0..50 {
        match i % 5 {
            0 => {
                if std::path::Path::new(corprince_path).exists() {
                    let _ = renderer.load_model(corprince_path);
                }
            }
            1 => {
                renderer.current_mesh = Some(box_mesh.clone());
            }
            2 => {
                renderer.current_mesh = Some(sphere_mesh.clone());
            }
            3 => {
                renderer.current_mesh = None;
            }
            4 => {
                let _ = renderer.load_model_bytes(&[]);
            }
            _ => unreachable!(),
        }

        let ret = renderer.render_frame(&mut frame_buf, 128, 128);
        assert_eq!(ret, 0, "render_frame must succeed on iteration {}", i);
    }
}

#[test]
fn test_adversarial_crafted_glb_out_of_bounds_indices() {
    let mut renderer = Renderer::new().expect("Init renderer");

    // 1. Valid triangle glb with normal indices [0, 1, 2]
    let valid_glb = create_custom_glb([0, 1, 2]);
    let load_res = renderer.load_model_bytes(&valid_glb);
    assert!(load_res.is_ok(), "Valid handcrafted GLB must load successfully");

    let mut frame_buf = vec![0u8; 64 * 64 * 4];
    let render_res = renderer.render_frame(&mut frame_buf, 64, 64);
    assert_eq!(render_res, 0, "Rendering valid GLB must succeed");

    // 2. Malicious/corrupt glb with out-of-bounds index [0, 1, 999999]
    let bad_glb = create_custom_glb([0, 1, 999999]);
    let load_bad = renderer.load_model_bytes(&bad_glb);
    println!("Loading GLB with out-of-bounds index result: {:?}", load_bad);

    if load_bad.is_ok() {
        // If the loader accepted the mesh, rendering it must NOT panic!
        let render_bad = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut r = renderer;
            r.render_frame(&mut frame_buf, 64, 64)
        }));

        assert!(
            render_bad.is_ok(),
            "CRITICAL: Offscreen rasterizer panicked on out-of-bounds indices from loaded glTF model!"
        );
    }
}
