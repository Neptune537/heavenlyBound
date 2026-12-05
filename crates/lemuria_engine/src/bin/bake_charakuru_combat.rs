//! Pure-Rust Charakuru VRM 1.0 -> Combat GLB Baker (`charakuru_triton_lod0.glb` &
//! `charakuru_valkyrie_lod0.glb`).
//!
//! Reads the unified single-skin VRM 1.0 rig (`dist/assets/models/charakuru_roundtrip.vrm`),
//! preserves VRM 1.0 (`VRMC_vrm`) native +Z forward orientation (applying `PlusZWrapper` 180° Y
//! rotation only for legacy VRM 0.x `-Z` exports), applies distinct Triton & Valkyrie PBR tints,
//! and bakes 6 full skeletal animation clips (`standing`, `Walk`, `Run`, `Cast`, `TurnLeft`,
//! `TurnRight`) using rest-quaternion deltas on `J_Bip_*` humanoid bones.

use glam::{Quat, Vec3};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
struct VariantTint {
    filename: &'static str,
    tops: [f64; 4],
    bottoms: [f64; 4],
    shoes: [f64; 4],
    hair: Option<[f64; 4]>,
    emissive: [f64; 3],
}

struct AnimTrack {
    node_idx: usize,
    path: &'static str,
    times: Vec<f32>,
    values: Vec<f32>,
}

struct AnimClip {
    name: &'static str,
    tracks: Vec<AnimTrack>,
}

fn delta_zxy(rx: f32, ry: f32, rz: f32) -> Quat {
    Quat::from_rotation_z(rz) * Quat::from_rotation_x(rx) * Quat::from_rotation_y(ry)
}

fn delta_xyz(rx: f32, ry: f32, rz: f32) -> Quat {
    Quat::from_rotation_x(rx) * Quat::from_rotation_y(ry) * Quat::from_rotation_z(rz)
}

fn read_node_rest_quat(nodes: &[Value], idx: usize) -> Quat {
    if let Some(arr) = nodes[idx].get("rotation").and_then(|v| v.as_array()) {
        if arr.len() == 4 {
            let q = Quat::from_xyzw(
                arr[0].as_f64().unwrap_or(0.0) as f32,
                arr[1].as_f64().unwrap_or(0.0) as f32,
                arr[2].as_f64().unwrap_or(0.0) as f32,
                arr[3].as_f64().unwrap_or(1.0) as f32,
            );
            return q.normalize();
        }
    }
    Quat::IDENTITY
}

fn read_node_rest_trans(nodes: &[Value], idx: usize) -> Vec3 {
    if let Some(arr) = nodes[idx].get("translation").and_then(|v| v.as_array()) {
        if arr.len() == 3 {
            return Vec3::new(
                arr[0].as_f64().unwrap_or(0.0) as f32,
                arr[1].as_f64().unwrap_or(0.0) as f32,
                arr[2].as_f64().unwrap_or(0.0) as f32,
            );
        }
    }
    Vec3::ZERO
}

fn push_rot_track(
    tracks: &mut Vec<AnimTrack>,
    name_map: &HashMap<String, usize>,
    rest_quats: &HashMap<usize, Quat>,
    bone_name: &str,
    times: &[f32],
    delta_fn: impl Fn(f32) -> Quat,
) {
    let Some(&node_idx) = name_map.get(bone_name) else {
        return;
    };
    let rest = *rest_quats.get(&node_idx).unwrap_or(&Quat::IDENTITY);
    let mut values = Vec::with_capacity(times.len() * 4);
    for &t in times {
        let q = (rest * delta_fn(t)).normalize();
        values.extend_from_slice(&[q.x, q.y, q.z, q.w]);
    }
    tracks.push(AnimTrack {
        node_idx,
        path: "rotation",
        times: times.to_vec(),
        values,
    });
}

fn push_trans_track(
    tracks: &mut Vec<AnimTrack>,
    name_map: &HashMap<String, usize>,
    rest_trans: &HashMap<usize, Vec3>,
    bone_name: &str,
    times: &[f32],
    offset_fn: impl Fn(f32) -> Vec3,
) {
    let Some(&node_idx) = name_map.get(bone_name) else {
        return;
    };
    let rest = *rest_trans.get(&node_idx).unwrap_or(&Vec3::ZERO);
    let mut values = Vec::with_capacity(times.len() * 3);
    for &t in times {
        let p = rest + offset_fn(t);
        values.extend_from_slice(&[p.x, p.y, p.z]);
    }
    tracks.push(AnimTrack {
        node_idx,
        path: "translation",
        times: times.to_vec(),
        values,
    });
}

fn add_sword_grip_fingers(
    tracks: &mut Vec<AnimTrack>,
    name_map: &HashMap<String, usize>,
    rest_quats: &HashMap<usize, Quat>,
    times: &[f32],
) {
    for (prefix, rz) in [("J_Bip_R_", 0.72f32), ("J_Bip_L_", -0.58f32)] {
        for digit in ["Index", "Middle", "Ring", "Little"] {
            for seg in ["1", "2", "3"] {
                let bone = format!("{}{}{}", prefix, digit, seg);
                push_rot_track(tracks, name_map, rest_quats, &bone, times, |_| {
                    delta_xyz(0.0, 0.0, rz)
                });
            }
        }
    }
}

fn build_combat_clips(
    name_map: &HashMap<String, usize>,
    rest_quats: &HashMap<usize, Quat>,
    rest_trans: &HashMap<usize, Vec3>,
) -> Vec<AnimClip> {
    let tau = std::f32::consts::TAU;

    // 1. standing: Grounded athletic Kenjutsu ready guard (2.4s breathing loop, >2 keys)
    let t_stand: Vec<f32> = (0..=8).map(|i| i as f32 * 0.3).collect();
    let mut tr_stand = Vec::new();
    push_trans_track(&mut tr_stand, name_map, rest_trans, "J_Bip_C_Hips", &t_stand, |t| {
        Vec3::new(0.0, -0.05 + (tau * t / 2.4).sin() * 0.008, 0.0)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_C_Hips", &t_stand, |_| {
        delta_xyz(0.06, -0.18, 0.0)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_C_Spine", &t_stand, |t| {
        delta_xyz(0.12 + (tau * t / 2.4).sin() * 0.02, 0.0, 0.0)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_C_Chest", &t_stand, |t| {
        delta_xyz(0.06 + (tau * t / 2.4).sin() * 0.02, 0.14, 0.0)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_C_Neck", &t_stand, |_| {
        delta_xyz(-0.08, 0.04, 0.0)
    });
    // Left arm in relaxed guard (down from VRM T-pose: Z = -1.10)
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_L_UpperArm", &t_stand, |t| {
        delta_zxy(0.18, -0.68, -1.08 + (tau * t / 2.4).sin() * 0.025)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_L_LowerArm", &t_stand, |_| {
        delta_zxy(0.0, -0.82, 0.0)
    });
    // Right arm holding katana ready (down from VRM T-pose: Z = +1.05)
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_R_UpperArm", &t_stand, |t| {
        delta_zxy(0.24, 0.85, 1.02 - (tau * t / 2.4).sin() * 0.025)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_R_LowerArm", &t_stand, |_| {
        delta_zxy(0.0, 0.92, 0.0)
    });
    // Athletic wide stance legs (front leg flexed, rear brace)
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_L_UpperLeg", &t_stand, |_| {
        delta_xyz(-0.34, 0.10, 0.08)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_L_LowerLeg", &t_stand, |_| {
        delta_xyz(0.52, 0.0, 0.0)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_L_Foot", &t_stand, |_| {
        delta_xyz(-0.18, 0.0, 0.0)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_R_UpperLeg", &t_stand, |_| {
        delta_xyz(0.14, -0.10, -0.08)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_R_LowerLeg", &t_stand, |_| {
        delta_xyz(0.28, 0.0, 0.0)
    });
    push_rot_track(&mut tr_stand, name_map, rest_quats, "J_Bip_R_Foot", &t_stand, |_| {
        delta_xyz(-0.22, 0.0, 0.0)
    });
    add_sword_grip_fingers(&mut tr_stand, name_map, rest_quats, &t_stand);

    // 2. Walk: 1.0s natural combat-patrol stride (13 keys so Walk plays directly)
    let t_walk: Vec<f32> = (0..=12).map(|i| i as f32 / 12.0).collect();
    let mut tr_walk = Vec::new();
    push_trans_track(&mut tr_walk, name_map, rest_trans, "J_Bip_C_Hips", &t_walk, |t| {
        Vec3::new(0.0, -0.04 + (tau * 2.0 * t).sin().abs() * 0.025, 0.0)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_C_Hips", &t_walk, |t| {
        delta_xyz(0.06, (tau * t).sin() * 0.06, 0.0)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_C_Spine", &t_walk, |t| {
        delta_xyz(0.10, -(tau * t).sin() * 0.06, 0.0)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_L_UpperLeg", &t_walk, |t| {
        delta_xyz((tau * t).sin() * 0.44 - 0.12, 0.0, 0.05)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_L_LowerLeg", &t_walk, |t| {
        let lift = (-(tau * t).cos()).max(0.0);
        delta_xyz(0.18 + lift * 0.65, 0.0, 0.0)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_R_UpperLeg", &t_walk, |t| {
        delta_xyz(-(tau * t).sin() * 0.44 - 0.12, 0.0, -0.05)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_R_LowerLeg", &t_walk, |t| {
        let lift = (tau * t).cos().max(0.0);
        delta_xyz(0.18 + lift * 0.65, 0.0, 0.0)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_L_UpperArm", &t_walk, |t| {
        delta_zxy(0.10, -0.35 - (tau * t).sin() * 0.35, -1.15)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_L_LowerArm", &t_walk, |_| {
        delta_zxy(0.0, -0.45, 0.0)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_R_UpperArm", &t_walk, |t| {
        delta_zxy(0.12, 0.35 + (tau * t).sin() * 0.25, 1.15)
    });
    push_rot_track(&mut tr_walk, name_map, rest_quats, "J_Bip_R_LowerArm", &t_walk, |_| {
        delta_zxy(0.0, 0.55, 0.0)
    });
    add_sword_grip_fingers(&mut tr_walk, name_map, rest_quats, &t_walk);

    // 3. Run: 0.64s high-velocity shinobi dash with trailing katana
    let t_run: Vec<f32> = (0..=12).map(|i| (i as f32 / 12.0) * 0.64).collect();
    let mut tr_run = Vec::new();
    push_trans_track(&mut tr_run, name_map, rest_trans, "J_Bip_C_Hips", &t_run, |t| {
        let p = t / 0.64;
        Vec3::new(0.0, -0.10 + (tau * 2.0 * p).sin().abs() * 0.05, 0.0)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_C_Spine", &t_run, |t| {
        let p = t / 0.64;
        delta_xyz(0.32, (tau * p).sin() * 0.12, 0.0)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_C_Neck", &t_run, |_| {
        delta_xyz(-0.24, 0.0, 0.0)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_L_UpperLeg", &t_run, |t| {
        let p = t / 0.64;
        delta_xyz((tau * p).sin() * 0.72 - 0.18, 0.0, 0.06)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_L_LowerLeg", &t_run, |t| {
        let p = t / 0.64;
        let lift = (-(tau * p).cos()).max(0.0);
        delta_xyz(0.25 + lift * 0.95, 0.0, 0.0)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_R_UpperLeg", &t_run, |t| {
        let p = t / 0.64;
        delta_xyz(-(tau * p).sin() * 0.72 - 0.18, 0.0, -0.06)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_R_LowerLeg", &t_run, |t| {
        let p = t / 0.64;
        let lift = (tau * p).cos().max(0.0);
        delta_xyz(0.25 + lift * 0.95, 0.0, 0.0)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_L_UpperArm", &t_run, |t| {
        let p = t / 0.64;
        delta_zxy(0.18, -0.55 - (tau * p).sin() * 0.55, -1.10)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_L_LowerArm", &t_run, |_| {
        delta_zxy(0.0, -1.15, 0.0)
    });
    // Right sword arm sweeps tightly back & forth ready for IAIDO draw
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_R_UpperArm", &t_run, |t| {
        let p = t / 0.64;
        delta_zxy(-0.12, -0.35 + (tau * p).sin() * 0.25, 1.05)
    });
    push_rot_track(&mut tr_run, name_map, rest_quats, "J_Bip_R_LowerArm", &t_run, |_| {
        delta_zxy(0.0, 0.75, 0.0)
    });
    add_sword_grip_fingers(&mut tr_run, name_map, rest_quats, &t_run);

    // 4. Cast: 0.48s Explosive Two-Handed Diagonal Kenjutsu Cleave (kesa-giri)
    let t_cast: Vec<f32> = (0..=12).map(|i| (i as f32 / 12.0) * 0.48).collect();
    let strike_weight = |t: f32| -> f32 {
        let p = t / 0.48;
        if p < 0.22 {
            // Fast coil back (0 -> -1)
            -(p / 0.22)
        } else if p < 0.58 {
            // Explosive snap through (-1 -> +1)
            let s = (p - 0.22) / 0.36;
            -1.0 + 2.0 * (1.0 - (1.0 - s).powi(3))
        } else {
            // Recover (+1 -> 0)
            let r = (p - 0.58) / 0.42;
            1.0 - r
        }
    };
    let mut tr_cast = Vec::new();
    push_trans_track(&mut tr_cast, name_map, rest_trans, "J_Bip_C_Hips", &t_cast, |t| {
        let k = (strike_weight(t) * 0.5 + 0.5).clamp(0.0, 1.0);
        Vec3::new(0.0, -0.11 - k * 0.04, 0.0)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_C_Hips", &t_cast, |t| {
        delta_xyz(0.10, strike_weight(t) * 0.28, 0.0)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_C_Spine", &t_cast, |t| {
        delta_xyz(0.24, strike_weight(t) * 0.32, 0.0)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_C_Chest", &t_cast, |t| {
        delta_xyz(0.12, strike_weight(t) * 0.38, 0.0)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_R_UpperArm", &t_cast, |t| {
        let s = (strike_weight(t) + 1.0) * 0.5; // 0 = high right windup, 1 = low left follow-through
        delta_zxy(0.55 - s * 0.95, 0.40 + s * 0.95, 0.28 + s * 0.88)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_R_LowerArm", &t_cast, |t| {
        let s = (strike_weight(t) + 1.0) * 0.5;
        delta_zxy(0.0, 0.95 - s * 0.50, 0.0)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_L_UpperArm", &t_cast, |t| {
        let s = (strike_weight(t) + 1.0) * 0.5;
        delta_zxy(0.45 - s * 0.70, -0.65 - s * 0.55, -0.45 - s * 0.65)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_L_LowerArm", &t_cast, |_| {
        delta_zxy(0.0, -0.85, 0.0)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_L_UpperLeg", &t_cast, |_| {
        delta_xyz(-0.56, 0.14, 0.10)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_L_LowerLeg", &t_cast, |_| {
        delta_xyz(0.86, 0.0, 0.0)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_R_UpperLeg", &t_cast, |_| {
        delta_xyz(0.28, -0.14, -0.10)
    });
    push_rot_track(&mut tr_cast, name_map, rest_quats, "J_Bip_R_LowerLeg", &t_cast, |_| {
        delta_xyz(0.42, 0.0, 0.0)
    });
    add_sword_grip_fingers(&mut tr_cast, name_map, rest_quats, &t_cast);

    // 5. TurnLeft & TurnRight: Quick combat pivot steps (0.4s)
    let build_turn = |name: &'static str, dir: f32| -> AnimClip {
        let times: Vec<f32> = (0..=4).map(|i| i as f32 * 0.1).collect();
        let mut tracks = Vec::new();
        push_rot_track(&mut tracks, name_map, rest_quats, "J_Bip_C_Spine", &times, |t| {
            let p = (std::f32::consts::PI * t / 0.4).sin();
            delta_xyz(0.10, dir * 0.24 * p, 0.0)
        });
        push_rot_track(&mut tracks, name_map, rest_quats, "J_Bip_C_Head", &times, |t| {
            let p = (std::f32::consts::PI * t / 0.4).sin();
            delta_xyz(0.0, dir * 0.28 * p, 0.0)
        });
        push_rot_track(&mut tracks, name_map, rest_quats, "J_Bip_L_UpperArm", &times, |_| {
            delta_zxy(0.15, -0.55, -1.12)
        });
        push_rot_track(&mut tracks, name_map, rest_quats, "J_Bip_R_UpperArm", &times, |_| {
            delta_zxy(0.20, 0.70, 1.06)
        });
        push_rot_track(&mut tracks, name_map, rest_quats, "J_Bip_L_UpperLeg", &times, |t| {
            let p = (std::f32::consts::PI * t / 0.4).sin();
            delta_xyz(-0.28 - p * 0.16, 0.08, 0.08)
        });
        push_rot_track(&mut tracks, name_map, rest_quats, "J_Bip_R_UpperLeg", &times, |t| {
            let p = (std::f32::consts::PI * t / 0.4).sin();
            delta_xyz(0.18 - p * 0.14, -0.08, -0.08)
        });
        add_sword_grip_fingers(&mut tracks, name_map, rest_quats, &times);
        AnimClip { name, tracks }
    };

    vec![
        AnimClip {
            name: "standing",
            tracks: tr_stand,
        },
        AnimClip {
            name: "Walk",
            tracks: tr_walk,
        },
        AnimClip {
            name: "Run",
            tracks: tr_run,
        },
        AnimClip {
            name: "Cast",
            tracks: tr_cast,
        },
        build_turn("TurnLeft", 1.0),
        build_turn("TurnRight", -1.0),
    ]
}

fn append_f32s(bin: &mut Vec<u8>, vals: &[f32]) -> (usize, usize) {
    while bin.len() % 4 != 0 {
        bin.push(0);
    }
    let offset = bin.len();
    for v in vals {
        bin.extend_from_slice(&v.to_le_bytes());
    }
    (offset, vals.len() * 4)
}

fn bake_variant_bytes(base_json: &Value, base_bin: &[u8], tint: VariantTint) -> (Vec<u8>, usize, usize, usize) {
    let mut gltf = base_json.clone();
    let mut bin = base_bin.to_vec();
    while bin.len() % 4 != 0 {
        bin.push(0);
    }

    // 1. VRM 1.0 (`VRMC_vrm`) already exports +Z forward; only legacy VRM 0.x (`extensions.VRM`)
    // exports -Z forward and needs a 180° Y wrapper node around the scene root.
    let is_vrm0 = gltf
        .get("extensions")
        .and_then(|ext| ext.get("VRM"))
        .is_some();
    if is_vrm0 {
        let orig_scene_nodes = gltf["scenes"][0]["nodes"]
            .as_array()
            .expect("scene0 nodes")
            .clone();
        let wrapper_idx = {
            let nodes = gltf["nodes"].as_array_mut().expect("nodes array");
            let idx = nodes.len();
            nodes.push(json!({
                "name": "PlusZWrapper",
                "rotation": [0.0, 1.0, 0.0, 0.0],
                "children": orig_scene_nodes
            }));
            idx
        };
        gltf["scenes"][0]["nodes"] = json!([wrapper_idx]);
    }

    // 2. Build node lookup & extract rest transforms BEFORE baking animations
    let mut name_map = HashMap::new();
    let mut rest_quats = HashMap::new();
    let mut rest_trans = HashMap::new();
    if let Some(nodes) = gltf["nodes"].as_array() {
        for (idx, n) in nodes.iter().enumerate() {
            if let Some(name) = n.get("name").and_then(|v| v.as_str()) {
                name_map.insert(name.to_string(), idx);
            }
            rest_quats.insert(idx, read_node_rest_quat(nodes, idx));
            rest_trans.insert(idx, read_node_rest_trans(nodes, idx));
        }
    }

    // 3. Normalize PBR material factors & apply variant outfit tints
    if let Some(mats) = gltf["materials"].as_array_mut() {
        for mat in mats.iter_mut() {
            let name = mat["name"].as_str().unwrap_or("").to_uppercase();
            if let Some(pbr) = mat.get_mut("pbrMetallicRoughness").and_then(|v| v.as_object_mut()) {
                pbr.insert("metallicFactor".to_string(), json!(0.05));
                pbr.insert("roughnessFactor".to_string(), json!(0.65));
                if name.contains("TOPS") {
                    pbr.insert("baseColorFactor".to_string(), json!(tint.tops));
                    mat["emissiveFactor"] = json!(tint.emissive);
                } else if name.contains("BOTTOMS") {
                    pbr.insert("baseColorFactor".to_string(), json!(tint.bottoms));
                } else if name.contains("SHOES") {
                    pbr.insert("baseColorFactor".to_string(), json!(tint.shoes));
                } else if name.contains("HAIR") {
                    if let Some(hair_col) = tint.hair {
                        pbr.insert("baseColorFactor".to_string(), json!(hair_col));
                    }
                }
            }
        }
    }

    // Strip VRM-specific extension tags while preserving glTF 2.0 + meshes + skin + textures
    if let Some(obj) = gltf.as_object_mut() {
        obj.remove("extensionsUsed");
        obj.remove("extensionsRequired");
        obj.remove("extensions");
    }

    // 4. Append baked combat/locomotion animations into BIN chunk
    let clips = build_combat_clips(&name_map, &rest_quats, &rest_trans);
    let mut gltf_anims = Vec::with_capacity(clips.len());
    for clip in &clips {
        let mut samplers = Vec::new();
        let mut channels = Vec::new();
        for track in &clip.tracks {
            let t_min = track.times.iter().copied().fold(f32::INFINITY, f32::min);
            let t_max = track.times.iter().copied().fold(f32::NEG_INFINITY, f32::max);

            let (t_off, t_len) = append_f32s(&mut bin, &track.times);
            let t_bv = gltf["bufferViews"].as_array().unwrap().len();
            gltf["bufferViews"].as_array_mut().unwrap().push(json!({
                "buffer": 0,
                "byteOffset": t_off,
                "byteLength": t_len
            }));
            let t_acc = gltf["accessors"].as_array().unwrap().len();
            gltf["accessors"].as_array_mut().unwrap().push(json!({
                "bufferView": t_bv,
                "componentType": 5126,
                "count": track.times.len(),
                "type": "SCALAR",
                "min": [t_min],
                "max": [t_max]
            }));

            let (v_off, v_len) = append_f32s(&mut bin, &track.values);
            let v_bv = gltf["bufferViews"].as_array().unwrap().len();
            gltf["bufferViews"].as_array_mut().unwrap().push(json!({
                "buffer": 0,
                "byteOffset": v_off,
                "byteLength": v_len
            }));
            let v_acc = gltf["accessors"].as_array().unwrap().len();
            let v_type = if track.path == "rotation" { "VEC4" } else { "VEC3" };
            let v_count = if track.path == "rotation" {
                track.values.len() / 4
            } else {
                track.values.len() / 3
            };
            gltf["accessors"].as_array_mut().unwrap().push(json!({
                "bufferView": v_bv,
                "componentType": 5126,
                "count": v_count,
                "type": v_type
            }));

            let samp_idx = samplers.len();
            samplers.push(json!({
                "input": t_acc,
                "interpolation": "LINEAR",
                "output": v_acc
            }));
            channels.push(json!({
                "sampler": samp_idx,
                "target": {
                    "node": track.node_idx,
                    "path": track.path
                }
            }));
        }
        gltf_anims.push(json!({
            "name": clip.name,
            "samplers": samplers,
            "channels": channels
        }));
    }

    while bin.len() % 4 != 0 {
        bin.push(0);
    }
    gltf["animations"] = json!(gltf_anims);
    gltf["buffers"][0]["byteLength"] = json!(bin.len());
    gltf["asset"]["generator"] = json!("lemuria_engine::bake_charakuru_combat (pure Rust)");

    let mut json_bytes = serde_json::to_vec(&gltf).expect("serialize glTF JSON");
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total_len as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes());
    out.extend_from_slice(&bin);

    let nodes_len = gltf["nodes"].as_array().unwrap().len();
    let joints_len = gltf["skins"]
        .as_array()
        .and_then(|s| s.first())
        .and_then(|s| s["joints"].as_array())
        .map(|j| j.len())
        .unwrap_or(0);
    (out, nodes_len, joints_len, clips.len())
}

fn bake_variant(base_json: &Value, base_bin: &[u8], tint: VariantTint, out_path: &Path) {
    let (out, nodes_len, joints_len, clips_len) = bake_variant_bytes(base_json, base_bin, tint);
    fs::write(out_path, &out).expect("write baked GLB");
    println!(
        "[bake_charakuru_combat] Wrote {} ({} bytes, nodes={}, joints={}, sum={}, clips={})",
        out_path.display(),
        out.len(),
        nodes_len,
        joints_len,
        nodes_len + joints_len,
        clips_len
    );
}

fn parse_out_dir(repo_root: &Path) -> PathBuf {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--out-dir" {
            if let Some(dir) = args.next() {
                return PathBuf::from(dir);
            }
        }
    }
    repo_root.join("dist/assets/models/originals")
}

fn main() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let src_vrm = repo_root.join("dist/assets/models/charakuru_roundtrip.vrm");
    let raw = fs::read(&src_vrm).expect("read charakuru_roundtrip.vrm");
    assert!(raw.len() > 28 && &raw[0..4] == b"glTF", "Invalid VRM GLB header");

    let json_len = u32::from_le_bytes(raw[12..16].try_into().unwrap()) as usize;
    let json_type = u32::from_le_bytes(raw[16..20].try_into().unwrap());
    assert_eq!(json_type, 0x4E4F534A, "Expected JSON chunk 0");
    let base_json: Value = serde_json::from_slice(&raw[20..20 + json_len]).expect("parse VRM JSON");

    let bin_hdr = 20 + json_len;
    let bin_len = u32::from_le_bytes(raw[bin_hdr..bin_hdr + 4].try_into().unwrap()) as usize;
    let bin_type = u32::from_le_bytes(raw[bin_hdr + 4..bin_hdr + 8].try_into().unwrap());
    assert_eq!(bin_type, 0x004E4942, "Expected BIN chunk 1");
    let base_bin = &raw[bin_hdr + 8..bin_hdr + 8 + bin_len];

    let out_dir = parse_out_dir(&repo_root);
    fs::create_dir_all(&out_dir).expect("create originals dir");

    let variants = [
        VariantTint {
            filename: "charakuru_triton_lod0.glb",
            tops: [0.12, 0.68, 0.95, 1.0],
            bottoms: [0.10, 0.14, 0.24, 1.0],
            shoes: [0.08, 0.52, 0.82, 1.0],
            hair: Some([0.38, 0.82, 1.0, 1.0]),
            emissive: [0.02, 0.14, 0.22],
        },
        VariantTint {
            filename: "charakuru_valkyrie_lod0.glb",
            tops: [0.92, 0.18, 0.36, 1.0],
            bottoms: [0.14, 0.11, 0.28, 1.0],
            shoes: [0.78, 0.12, 0.28, 1.0],
            hair: Some([1.0, 0.58, 0.72, 1.0]),
            emissive: [0.20, 0.03, 0.08],
        },
    ];

    for variant in variants {
        bake_variant(&base_json, base_bin, variant, &out_dir.join(variant.filename));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extract_glb_json(glb: &[u8]) -> Value {
        let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&glb[20..20 + json_len]).unwrap()
    }

    #[test]
    fn vrm1_does_not_add_backwards_plus_z_wrapper_while_vrm0_does() {
        let tint = VariantTint {
            filename: "test.glb",
            tops: [0.1, 0.6, 0.9, 1.0],
            bottoms: [0.1, 0.1, 0.2, 1.0],
            shoes: [0.1, 0.4, 0.8, 1.0],
            hair: None,
            emissive: [0.0, 0.1, 0.2],
        };
        let vrm1 = json!({
            "asset": { "version": "2.0" },
            "scenes": [{ "nodes": [0] }],
            "nodes": [{ "name": "Root" }, { "name": "J_Bip_C_Hips" }],
            "materials": [{ "name": "TOPS", "pbrMetallicRoughness": {} }],
            "skins": [{ "joints": [1] }],
            "buffers": [{ "byteLength": 4 }],
            "bufferViews": [],
            "accessors": [],
            "extensions": { "VRMC_vrm": { "specVersion": "1.0" } }
        });
        let (glb1, _, _, _) = bake_variant_bytes(&vrm1, &[0u8; 4], tint);
        let parsed1 = extract_glb_json(&glb1);
        assert!(
            !parsed1["nodes"].as_array().unwrap().iter().any(|n| n["name"] == "PlusZWrapper"),
            "VRM 1.0 must stay +Z forward without PlusZWrapper"
        );

        let mut vrm0 = vrm1.clone();
        vrm0["extensions"] = json!({ "VRM": { "specVersion": "0.0" } });
        let (glb0, _, _, _) = bake_variant_bytes(&vrm0, &[0u8; 4], tint);
        let parsed0 = extract_glb_json(&glb0);
        assert!(
            parsed0["nodes"].as_array().unwrap().iter().any(|n| n["name"] == "PlusZWrapper"),
            "Legacy VRM 0.x should still get PlusZWrapper"
        );
    }
}
