//! Pure-Rust generator for the Seraphim Guild Wayfarer player character (`owned_humanoid_lod0.glb`
//! and LOD1 `wayfarer_civilian_v1.glb`). Produces watertight multi-material glTF 2.0 binary assets
//! anchored at boot-sole y = 0.0, facing +Z (+X = character left, -X = character right), skinned to
//! the canonical 22-joint Mixamo/VRM hierarchy with procedural keyframes for standing/Walk/Run/Cast/
//! TurnLeft/TurnRight.

use glam::{Mat4, Quat, Vec2, Vec3};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const JOINT_NAMES: [&str; 22] = [
    "Hips",
    "Spine",
    "Spine1",
    "Spine2",
    "Neck",
    "Head",
    "LeftShoulder",
    "LeftArm",
    "LeftForeArm",
    "LeftHand",
    "RightShoulder",
    "RightArm",
    "RightForeArm",
    "RightHand",
    "LeftUpLeg",
    "LeftLeg",
    "LeftFoot",
    "LeftToeBase",
    "RightUpLeg",
    "RightLeg",
    "RightFoot",
    "RightToeBase",
];

// Joint indices into `JOINT_NAMES` (0..22).
const J_HIPS: u8 = 0;
const J_SPINE: u8 = 1;
const J_SPINE1: u8 = 2;
const J_SPINE2: u8 = 3;
const J_NECK: u8 = 4;
const J_HEAD: u8 = 5;
const J_L_SHOULDER: u8 = 6;
const J_L_ARM: u8 = 7;
const J_L_FOREARM: u8 = 8;
const J_L_HAND: u8 = 9;
const J_R_SHOULDER: u8 = 10;
const J_R_ARM: u8 = 11;
const J_R_FOREARM: u8 = 12;
const J_R_HAND: u8 = 13;
const J_L_UPLEG: u8 = 14;
const J_L_LEG: u8 = 15;
const J_L_FOOT: u8 = 16;
const J_L_TOE: u8 = 17;
const J_R_UPLEG: u8 = 18;
const J_R_LEG: u8 = 19;
const J_R_FOOT: u8 = 20;
const J_R_TOE: u8 = 21;

#[derive(Clone, Copy)]
struct JointSpec {
    name: &'static str,
    parent: Option<usize>,
    world_pos: [f32; 3],
}

const SKELETON: [JointSpec; 22] = [
    JointSpec { name: "Hips", parent: None, world_pos: [0.0, 0.96, 0.0] },
    JointSpec { name: "Spine", parent: Some(0), world_pos: [0.0, 1.07, 0.0] },
    JointSpec { name: "Spine1", parent: Some(1), world_pos: [0.0, 1.21, 0.0] },
    JointSpec { name: "Spine2", parent: Some(2), world_pos: [0.0, 1.36, 0.0] },
    JointSpec { name: "Neck", parent: Some(3), world_pos: [0.0, 1.50, 0.0] },
    JointSpec { name: "Head", parent: Some(4), world_pos: [0.0, 1.61, 0.01] },
    JointSpec { name: "LeftShoulder", parent: Some(3), world_pos: [0.075, 1.43, 0.0] },
    JointSpec { name: "LeftArm", parent: Some(6), world_pos: [0.205, 1.425, 0.0] },
    JointSpec { name: "LeftForeArm", parent: Some(7), world_pos: [0.245, 1.175, -0.01] },
    JointSpec { name: "LeftHand", parent: Some(8), world_pos: [0.265, 0.945, 0.025] },
    JointSpec { name: "RightShoulder", parent: Some(3), world_pos: [-0.075, 1.43, 0.0] },
    JointSpec { name: "RightArm", parent: Some(10), world_pos: [-0.205, 1.425, 0.0] },
    JointSpec { name: "RightForeArm", parent: Some(11), world_pos: [-0.245, 1.175, -0.01] },
    JointSpec { name: "RightHand", parent: Some(12), world_pos: [-0.265, 0.945, 0.025] },
    JointSpec { name: "LeftUpLeg", parent: Some(0), world_pos: [0.105, 0.92, 0.0] },
    JointSpec { name: "LeftLeg", parent: Some(14), world_pos: [0.11, 0.50, 0.01] },
    JointSpec { name: "LeftFoot", parent: Some(15), world_pos: [0.11, 0.09, -0.015] },
    JointSpec { name: "LeftToeBase", parent: Some(16), world_pos: [0.11, 0.025, 0.11] },
    JointSpec { name: "RightUpLeg", parent: Some(0), world_pos: [-0.105, 0.92, 0.0] },
    JointSpec { name: "RightLeg", parent: Some(18), world_pos: [-0.11, 0.50, 0.01] },
    JointSpec { name: "RightFoot", parent: Some(19), world_pos: [-0.11, 0.09, -0.015] },
    JointSpec { name: "RightToeBase", parent: Some(20), world_pos: [-0.11, 0.025, 0.11] },
];

#[derive(Clone, Copy)]
struct SkinWeight {
    joints: [u8; 4],
    weights: [f32; 4],
}

impl SkinWeight {
    fn rigid(j: u8) -> Self {
        Self {
            joints: [j, 0, 0, 0],
            weights: [1.0, 0.0, 0.0, 0.0],
        }
    }

    fn blend2(j0: u8, w0: f32, j1: u8, w1: f32) -> Self {
        let sum = (w0 + w1).max(1e-6);
        Self {
            joints: [j0, j1, 0, 0],
            weights: [w0 / sum, w1 / sum, 0.0, 0.0],
        }
    }

    fn blend3(j0: u8, w0: f32, j1: u8, w1: f32, j2: u8, w2: f32) -> Self {
        let sum = (w0 + w1 + w2).max(1e-6);
        Self {
            joints: [j0, j1, j2, 0],
            weights: [w0 / sum, w1 / sum, w2 / sum, 0.0],
        }
    }
}

#[derive(Default)]
struct PrimitiveBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    joints: Vec<[u8; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl PrimitiveBuilder {
    fn push_vertex(&mut self, pos: Vec3, norm: Vec3, uv: Vec2, sw: SkinWeight) -> u32 {
        let idx = self.positions.len() as u32;
        let n = if norm.length_squared() > 1e-8 {
            norm.normalize()
        } else {
            Vec3::Y
        };
        self.positions.push(pos.to_array());
        self.normals.push(n.to_array());
        self.uvs.push(uv.to_array());
        self.joints.push(sw.joints);
        self.weights.push(sw.weights);
        idx
    }

    fn push_tri(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend_from_slice(&[a, b, c]);
    }

    /// Adds a smooth watertight quad-mesh ring loft along `rings`:
    /// `(center, rx, rz, roll_offset_y_for_profile, skin_weight)`.
    /// Rings MUST progress smoothly; ends are closed with pole caps.
    fn add_loft(&mut self, rings: &[(Vec3, f32, f32, SkinWeight)], radial_segs: usize, cap_bottom: bool, cap_top: bool) {
        if rings.len() < 2 || radial_segs < 3 {
            return;
        }
        let mut ring_verts: Vec<Vec<u32>> = Vec::with_capacity(rings.len());
        let ring_count = rings.len();
        for (ri, &(center, rx, rz, sw)) in rings.iter().enumerate() {
            // Compute vertical tangent along loft to tilt normals faithfully.
            let prev = if ri > 0 { rings[ri - 1].0 } else { center };
            let next = if ri + 1 < ring_count { rings[ri + 1].0 } else { center };
            let d_axis = (next - prev).normalize_or(Vec3::Y);
            let prev_r = if ri > 0 { (rings[ri - 1].1 + rings[ri - 1].2) * 0.5 } else { (rx + rz) * 0.5 };
            let next_r = if ri + 1 < ring_count { (rings[ri + 1].1 + rings[ri + 1].2) * 0.5 } else { (rx + rz) * 0.5 };
            let span = (next - prev).length().max(1e-4);
            let dr_ds = (next_r - prev_r) / span;

            let v_uv = ri as f32 / (ring_count - 1) as f32;
            let mut row = Vec::with_capacity(radial_segs + 1);
            for si in 0..=radial_segs {
                let u_uv = si as f32 / radial_segs as f32;
                let theta = u_uv * std::f32::consts::TAU;
                let cos_t = theta.cos();
                let sin_t = theta.sin();
                let pos = center + Vec3::new(rx * cos_t, 0.0, rz * sin_t);
                let out_xz = Vec3::new(cos_t / rx.max(1e-4), 0.0, sin_t / rz.max(1e-4)).normalize_or(Vec3::X);
                let normal = (out_xz - d_axis * dr_ds).normalize_or(out_xz);
                row.push(self.push_vertex(pos, normal, Vec2::new(u_uv, v_uv), sw));
            }
            ring_verts.push(row);
        }

        for ri in 0..(ring_count - 1) {
            for si in 0..radial_segs {
                let a = ring_verts[ri][si];
                let b = ring_verts[ri][si + 1];
                let c = ring_verts[ri + 1][si + 1];
                let d = ring_verts[ri + 1][si];
                self.push_tri(a, c, b);
                self.push_tri(a, d, c);
            }
        }

        if cap_bottom {
            let (c, _, _, sw) = rings[0];
            let pole = self.push_vertex(c, -Vec3::Y, Vec2::new(0.5, 0.0), sw);
            for si in 0..radial_segs {
                self.push_tri(pole, ring_verts[0][si], ring_verts[0][si + 1]);
            }
        }
        if cap_top {
            let (c, _, _, sw) = rings[ring_count - 1];
            let pole = self.push_vertex(c, Vec3::Y, Vec2::new(0.5, 1.0), sw);
            for si in 0..radial_segs {
                self.push_tri(pole, ring_verts[ring_count - 1][si + 1], ring_verts[ring_count - 1][si]);
            }
        }
    }

    /// Adds a smooth ellipsoid / sculpted ovoid (e.g. cranium, pauldrons, joints).
    fn add_ellipsoid(&mut self, center: Vec3, radii: Vec3, yaw: f32, pitch: f32, segs: usize, sw: SkinWeight) {
        let stacks = (segs / 2).max(5);
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
        let mut grid: Vec<Vec<u32>> = Vec::with_capacity(stacks + 1);
        for i in 0..=stacks {
            let phi = (i as f32 / stacks as f32) * std::f32::consts::PI;
            let sp = phi.sin();
            let cp = -phi.cos();
            let mut row = Vec::with_capacity(segs + 1);
            for j in 0..=segs {
                let theta = (j as f32 / segs as f32) * std::f32::consts::TAU;
                let local = Vec3::new(radii.x * sp * theta.cos(), radii.y * cp, radii.z * sp * theta.sin());
                let nlocal = Vec3::new(
                    sp * theta.cos() / radii.x.max(1e-4),
                    cp / radii.y.max(1e-4),
                    sp * theta.sin() / radii.z.max(1e-4),
                );
                let pos = center + rot * local;
                let norm = (rot * nlocal).normalize_or(Vec3::Y);
                row.push(self.push_vertex(
                    pos,
                    norm,
                    Vec2::new(j as f32 / segs as f32, i as f32 / stacks as f32),
                    sw,
                ));
            }
            grid.push(row);
        }
        for i in 0..stacks {
            for j in 0..segs {
                let a = grid[i][j];
                let b = grid[i][j + 1];
                let c = grid[i + 1][j + 1];
                let d = grid[i + 1][j];
                self.push_tri(a, c, b);
                self.push_tri(a, d, c);
            }
        }
    }

    /// Adds an oriented beveled hexagonal/tactical prism plate with flat-shaded crisp face normals.
    fn add_tactical_plate(&mut self, center: Vec3, half: Vec3, rot: Quat, bevel: f32, sw: SkinWeight) {
        let bx = (half.x - bevel).max(half.x * 0.45);
        let by = (half.y - bevel).max(half.y * 0.45);
        let bz = (half.z - bevel).max(half.z * 0.45);
        // Inner core box corners transformed by rot + 6 slightly beveled outer faces:
        // Simple 8-corner hex-bevel extruded box with sharp per-face normals.
        let corners = [
            Vec3::new(-half.x, -by, -bz),
            Vec3::new(half.x, -by, -bz),
            Vec3::new(half.x, by, -bz),
            Vec3::new(-half.x, by, -bz),
            Vec3::new(-bx, -half.y, half.z),
            Vec3::new(bx, -half.y, half.z),
            Vec3::new(bx, half.y, half.z),
            Vec3::new(-bx, half.y, half.z),
        ];
        let faces: [[usize; 4]; 6] = [
            [0, 3, 2, 1], // -Z back
            [4, 5, 6, 7], // +Z front
            [0, 4, 7, 3], // -X right
            [1, 2, 6, 5], // +X left
            [3, 7, 6, 2], // +Y top
            [0, 1, 5, 4], // -Y bottom
        ];
        for f in faces {
            let p0 = center + rot * corners[f[0]];
            let p1 = center + rot * corners[f[1]];
            let p2 = center + rot * corners[f[2]];
            let p3 = center + rot * corners[f[3]];
            let n = (p1 - p0).cross(p2 - p0).normalize_or(Vec3::Z);
            let i0 = self.push_vertex(p0, n, Vec2::new(0.0, 0.0), sw);
            let i1 = self.push_vertex(p1, n, Vec2::new(1.0, 0.0), sw);
            let i2 = self.push_vertex(p2, n, Vec2::new(1.0, 1.0), sw);
            let i3 = self.push_vertex(p3, n, Vec2::new(0.0, 1.0), sw);
            self.push_tri(i0, i1, i2);
            self.push_tri(i0, i2, i3);
        }
    }

    /// Adds a swept dual-sided diamond blade / Seraphic wing-fin along root -> tip.
    fn add_wing_blade(&mut self, root: Vec3, tip: Vec3, chord: Vec3, thickness: Vec3, sw: SkinWeight) {
        let mid_l = root.lerp(tip, 0.35) + chord * 0.5 + thickness;
        let mid_r = root.lerp(tip, 0.35) + chord * 0.5 - thickness;
        let rear_l = root.lerp(tip, 0.25) - chord * 0.5 + thickness * 0.6;
        let rear_r = root.lerp(tip, 0.25) - chord * 0.5 - thickness * 0.6;
        let root_l = root + thickness * 0.8;
        let root_r = root - thickness * 0.8;

        let mid = (root + tip + mid_l + mid_r + rear_l + rear_r) / 6.0;
        let tris = [
            (root_l, mid_l, tip),
            (root_l, tip, rear_l),
            (root_r, tip, mid_r),
            (root_r, rear_r, tip),
            (root_l, root_r, mid_r),
            (root_l, mid_r, mid_l),
            (rear_l, mid_l, tip),
            (rear_r, tip, mid_r),
            (rear_l, rear_r, root_r),
            (rear_l, root_r, root_l),
        ];
        for (a, b, c) in tris {
            let tri_center = (a + b + c) / 3.0;
            let out = tri_center - mid;
            let raw_n = (b - a).cross(c - a);
            let (va, vb, vc, n) = if raw_n.dot(out) < 0.0 {
                (a, c, b, (-raw_n).normalize_or(Vec3::Z))
            } else {
                (a, b, c, raw_n.normalize_or(Vec3::Z))
            };
            let ia = self.push_vertex(va, n, Vec2::new(0.0, 0.0), sw);
            let ib = self.push_vertex(vb, n, Vec2::new(0.5, 1.0), sw);
            let ic = self.push_vertex(vc, n, Vec2::new(1.0, 0.5), sw);
            self.push_tri(ia, ib, ic);
        }
    }
}

struct AvatarMaterials {
    coat: PrimitiveBuilder,       // 0: obsidian-navy trenchcoat & cloak
    armor: PrimitiveBuilder,      // 1: pearl-titanium armor & wing spars
    cyan: PrimitiveBuilder,       // 2: electric cyan glowing visor, core, wing-fins, trim
    gold: PrimitiveBuilder,       // 3: seraphic gold buckle, collar clasps, gauntlet accents
    stealth: PrimitiveBuilder,    // 4: dark graphite under-suit & combat boot treads
    skin: PrimitiveBuilder,       // 5: warm natural skin
    hair: PrimitiveBuilder,       // 6: midnight-indigo swept hair crest
}

impl AvatarMaterials {
    fn new() -> Self {
        Self {
            coat: PrimitiveBuilder::default(),
            armor: PrimitiveBuilder::default(),
            cyan: PrimitiveBuilder::default(),
            gold: PrimitiveBuilder::default(),
            stealth: PrimitiveBuilder::default(),
            skin: PrimitiveBuilder::default(),
            hair: PrimitiveBuilder::default(),
        }
    }

    fn into_vec(self) -> Vec<(usize, &'static str, PrimitiveBuilder)> {
        vec![
            (0, "seraph_coat", self.coat),
            (1, "pearl_armor", self.armor),
            (2, "seraph_cyan", self.cyan),
            (3, "seraph_gold", self.gold),
            (4, "stealth_suit", self.stealth),
            (5, "warm_skin", self.skin),
            (6, "indigo_hair", self.hair),
        ]
    }
}

fn build_seraph_wayfarer_mesh(lod0: bool) -> AvatarMaterials {
    let seg_body = if lod0 { 16 } else { 8 };
    let seg_limb = if lod0 { 12 } else { 7 };
    let mut m = AvatarMaterials::new();

    // 1. Stealth bodysuit torso under-layer + soft spine blend
    m.stealth.add_loft(
        &[
            (Vec3::new(0.0, 0.90, 0.0), 0.145, 0.105, SkinWeight::rigid(J_HIPS)),
            (Vec3::new(0.0, 1.05, 0.0), 0.135, 0.100, SkinWeight::blend2(J_HIPS, 0.5, J_SPINE, 0.5)),
            (Vec3::new(0.0, 1.21, 0.005), 0.155, 0.112, SkinWeight::blend2(J_SPINE, 0.4, J_SPINE1, 0.6)),
            (Vec3::new(0.0, 1.38, 0.008), 0.175, 0.118, SkinWeight::blend2(J_SPINE1, 0.3, J_SPINE2, 0.7)),
            (Vec3::new(0.0, 1.48, 0.0), 0.075, 0.070, SkinWeight::blend2(J_SPINE2, 0.6, J_NECK, 0.4)),
        ],
        seg_body,
        true,
        true,
    );

    // 2. Sculpted Obsidian-Navy Guild Coat upper + open-front split coat-tails
    m.coat.add_loft(
        &[
            (Vec3::new(0.0, 0.94, -0.01), 0.172, 0.125, SkinWeight::blend2(J_HIPS, 0.8, J_SPINE, 0.2)),
            (Vec3::new(0.0, 1.11, -0.01), 0.155, 0.118, SkinWeight::blend2(J_SPINE, 0.7, J_SPINE1, 0.3)),
            (Vec3::new(0.0, 1.29, -0.005), 0.182, 0.126, SkinWeight::blend2(J_SPINE1, 0.4, J_SPINE2, 0.6)),
            (Vec3::new(0.0, 1.44, -0.015), 0.195, 0.128, SkinWeight::rigid(J_SPINE2)),
        ],
        seg_body,
        true,
        true,
    );
    // High wind-breaker tactical collar around Neck/Spine2 (back & sides open at front chin)
    m.coat.add_loft(
        &[
            (Vec3::new(0.0, 1.43, -0.03), 0.118, 0.105, SkinWeight::blend2(J_SPINE2, 0.7, J_NECK, 0.3)),
            (Vec3::new(0.0, 1.54, -0.035), 0.112, 0.100, SkinWeight::blend2(J_SPINE2, 0.4, J_NECK, 0.6)),
            (Vec3::new(0.0, 1.57, -0.040), 0.120, 0.106, SkinWeight::blend2(J_SPINE2, 0.3, J_NECK, 0.7)),
        ],
        seg_limb,
        false,
        true,
    );
    // Split Flowing Coat Tails (left, right, and rear cape tail blended smoothly with hips & thighs!)
    for (sign, leg_j) in [(1.0f32, J_L_UPLEG), (-1.0f32, J_R_UPLEG)] {
        let panel_sw_top = SkinWeight::blend2(J_HIPS, 0.85, leg_j, 0.15);
        let panel_sw_mid = SkinWeight::blend2(J_HIPS, 0.60, leg_j, 0.40);
        let panel_sw_tip = SkinWeight::blend2(J_HIPS, 0.38, leg_j, 0.62);
        // Side-front coat flap
        m.coat.add_tactical_plate(
            Vec3::new(sign * 0.14, 0.76, -0.03),
            Vec3::new(0.055, 0.19, 0.045),
            Quat::from_rotation_z(sign * 0.14) * Quat::from_rotation_x(-0.08),
            0.015,
            panel_sw_mid,
        );
        // Swept rear wing-tail of trenchcoat
        m.coat.add_wing_blade(
            Vec3::new(sign * 0.09, 0.94, -0.10),
            Vec3::new(sign * 0.21, 0.38, -0.26),
            Vec3::new(sign * 0.08, 0.0, 0.03),
            Vec3::new(0.0, 0.0, 0.014),
            panel_sw_tip,
        );
        // Glowing cyan hem pipe tracing coat tail edge
        if lod0 {
            m.cyan.add_wing_blade(
                Vec3::new(sign * 0.095, 0.93, -0.11),
                Vec3::new(sign * 0.215, 0.38, -0.265),
                Vec3::new(sign * 0.014, 0.0, 0.006),
                Vec3::new(0.0, 0.0, 0.008),
                panel_sw_top,
            );
        }
    }

    // 3. Pearl-Titanium Chest Cuirass + Dorsal Hardpoint Pack + Seraphic Gold Trim & Cyan Core
    m.armor.add_tactical_plate(
        Vec3::new(0.0, 1.32, 0.092),
        Vec3::new(0.155, 0.115, 0.048),
        Quat::from_rotation_x(0.08),
        0.025,
        SkinWeight::rigid(J_SPINE2),
    );
    // Abdominal segmented sternum armor plate
    m.armor.add_tactical_plate(
        Vec3::new(0.0, 1.15, 0.082),
        Vec3::new(0.110, 0.075, 0.035),
        Quat::IDENTITY,
        0.018,
        SkinWeight::rigid(J_SPINE1),
    );
    // Belt & Seraphic Gold Utility Clasp
    m.stealth.add_loft(
        &[
            (Vec3::new(0.0, 0.94, 0.0), 0.174, 0.128, SkinWeight::rigid(J_HIPS)),
            (Vec3::new(0.0, 1.00, 0.0), 0.174, 0.128, SkinWeight::rigid(J_HIPS)),
        ],
        seg_body,
        true,
        true,
    );
    m.gold.add_tactical_plate(
        Vec3::new(0.0, 0.97, 0.125),
        Vec3::new(0.052, 0.036, 0.020),
        Quat::IDENTITY,
        0.008,
        SkinWeight::rigid(J_HIPS),
    );
    // Glowing Electric-Cyan Chest Core Reactor
    m.cyan.add_ellipsoid(
        Vec3::new(0.0, 1.33, 0.135),
        Vec3::new(0.036, 0.036, 0.018),
        0.0,
        0.0,
        if lod0 { 12 } else { 8 },
        SkinWeight::rigid(J_SPINE2),
    );
    m.gold.add_tactical_plate(
        Vec3::new(0.0, 1.435, 0.112),
        Vec3::new(0.085, 0.018, 0.018),
        Quat::IDENTITY,
        0.004,
        SkinWeight::rigid(J_SPINE2),
    );

    // 4. Dorsal Pack & Twin Seraphic Hard-Light Wing-Fins (Iconic from behind camera!)
    m.armor.add_tactical_plate(
        Vec3::new(0.0, 1.32, -0.135),
        Vec3::new(0.095, 0.125, 0.042),
        Quat::from_rotation_x(-0.08),
        0.020,
        SkinWeight::rigid(J_SPINE2),
    );
    m.cyan.add_ellipsoid(
        Vec3::new(0.0, 1.33, -0.176),
        Vec3::new(0.026, 0.065, 0.014),
        0.0,
        0.0,
        8,
        SkinWeight::rigid(J_SPINE2),
    );
    for sign in [1.0f32, -1.0f32] {
        // Upper swept pearl wing spar
        m.armor.add_wing_blade(
            Vec3::new(sign * 0.08, 1.38, -0.15),
            Vec3::new(sign * 0.50, 1.66, -0.34),
            Vec3::new(sign * 0.035, 0.055, 0.01),
            Vec3::new(0.0, 0.0, 0.012),
            SkinWeight::rigid(J_SPINE2),
        );
        // Glowing electric-cyan primary hard-light feather-vane
        m.cyan.add_wing_blade(
            Vec3::new(sign * 0.11, 1.37, -0.16),
            Vec3::new(sign * 0.58, 1.62, -0.37),
            Vec3::new(sign * 0.02, 0.075, -0.02),
            Vec3::new(0.0, 0.0, 0.008),
            SkinWeight::rigid(J_SPINE2),
        );
        // Secondary lower swept feather-vane
        m.cyan.add_wing_blade(
            Vec3::new(sign * 0.09, 1.29, -0.155),
            Vec3::new(sign * 0.42, 1.38, -0.32),
            Vec3::new(sign * 0.015, 0.048, -0.015),
            Vec3::new(0.0, 0.0, 0.007),
            SkinWeight::rigid(J_SPINE2),
        );
        if lod0 {
            m.gold.add_tactical_plate(
                Vec3::new(sign * 0.07, 1.37, -0.155),
                Vec3::new(0.022, 0.040, 0.018),
                Quat::from_rotation_z(-sign * 0.35),
                0.004,
                SkinWeight::rigid(J_SPINE2),
            );
        }
    }

    // 5. Head, Warm Face, Glowing Cyan Tactical Visor, & Midnight-Indigo Swept Hair Crest
    m.skin.add_loft(
        &[
            (Vec3::new(0.0, 1.46, 0.0), 0.056, 0.056, SkinWeight::blend2(J_SPINE2, 0.3, J_NECK, 0.7)),
            (Vec3::new(0.0, 1.56, 0.005), 0.050, 0.052, SkinWeight::blend2(J_NECK, 0.6, J_HEAD, 0.4)),
            (Vec3::new(0.0, 1.62, 0.010), 0.054, 0.056, SkinWeight::rigid(J_HEAD)),
        ],
        seg_limb,
        true,
        true,
    );
    // Cranium + tapered jaw facing +Z
    m.skin.add_ellipsoid(
        Vec3::new(0.0, 1.675, 0.015),
        Vec3::new(0.092, 0.112, 0.104),
        0.0,
        -0.06,
        seg_body,
        SkinWeight::rigid(J_HEAD),
    );
    // Chin sculpt
    m.skin.add_ellipsoid(
        Vec3::new(0.0, 1.595, 0.036),
        Vec3::new(0.052, 0.042, 0.068),
        0.0,
        0.15,
        seg_limb,
        SkinWeight::rigid(J_HEAD),
    );
    // Sleek futuristic cyan visor spanning across the brow/eyes (glowing forward +Z)
    m.cyan.add_tactical_plate(
        Vec3::new(0.0, 1.675, 0.108),
        Vec3::new(0.072, 0.018, 0.018),
        Quat::from_rotation_x(-0.08),
        0.005,
        SkinWeight::rigid(J_HEAD),
    );
    // Visor temple side ear-pods (pearl armor + gold accent)
    for sign in [1.0f32, -1.0f32] {
        m.armor.add_tactical_plate(
            Vec3::new(sign * 0.092, 1.675, 0.022),
            Vec3::new(0.016, 0.026, 0.036),
            Quat::IDENTITY,
            0.004,
            SkinWeight::rigid(J_HEAD),
        );
        m.cyan.add_ellipsoid(
            Vec3::new(sign * 0.108, 1.675, 0.022),
            Vec3::new(0.006, 0.014, 0.014),
            0.0,
            0.0,
            8,
            SkinWeight::rigid(J_HEAD),
        );
    }
    // Midnight-indigo stylized hair crown & wind-swept bangs/crest
    m.hair.add_ellipsoid(
        Vec3::new(0.0, 1.715, -0.006),
        Vec3::new(0.104, 0.096, 0.115),
        0.0,
        -0.12,
        seg_body,
        SkinWeight::rigid(J_HEAD),
    );
    let hair_spikes: [(Vec3, Vec3, Vec3); 6] = [
        (Vec3::new(0.0, 1.78, 0.01), Vec3::new(0.0, 1.85, -0.10), Vec3::new(0.065, 0.0, 0.0)),
        (Vec3::new(0.045, 1.76, 0.03), Vec3::new(0.11, 1.80, -0.09), Vec3::new(0.045, 0.015, 0.0)),
        (Vec3::new(-0.045, 1.76, 0.03), Vec3::new(-0.11, 1.80, -0.09), Vec3::new(-0.045, 0.015, 0.0)),
        (Vec3::new(0.0, 1.71, -0.09), Vec3::new(0.0, 1.62, -0.17), Vec3::new(0.075, 0.0, 0.0)),
        (Vec3::new(0.07, 1.72, 0.04), Vec3::new(0.095, 1.64, 0.095), Vec3::new(0.025, 0.0, 0.025)),
        (Vec3::new(-0.07, 1.72, 0.04), Vec3::new(-0.095, 1.64, 0.095), Vec3::new(-0.025, 0.0, 0.025)),
    ];
    for (root, tip, chord) in hair_spikes {
        m.hair.add_wing_blade(root, tip, chord, Vec3::new(0.0, 0.016, 0.012), SkinWeight::rigid(J_HEAD));
    }

    // 6. Symmetrical Left (+X) and Right (-X) Arms, Pauldrons, Gauntlets & Hands
    let arm_sides = [
        (1.0f32, J_L_SHOULDER, J_L_ARM, J_L_FOREARM, J_L_HAND),
        (-1.0f32, J_R_SHOULDER, J_R_ARM, J_R_FOREARM, J_R_HAND),
    ];
    for (sign, j_sh, j_arm, j_fore, j_hand) in arm_sides {
        // Clavicle bridge / shoulder pad
        m.armor.add_tactical_plate(
            Vec3::new(sign * 0.215, 1.455, 0.0),
            Vec3::new(0.078, 0.046, 0.072),
            Quat::from_rotation_z(-sign * 0.28),
            0.014,
            SkinWeight::blend2(j_sh, 0.35, j_arm, 0.65),
        );
        if lod0 {
            m.cyan.add_tactical_plate(
                Vec3::new(sign * 0.25, 1.475, 0.0),
                Vec3::new(0.048, 0.010, 0.024),
                Quat::from_rotation_z(-sign * 0.28),
                0.002,
                SkinWeight::blend2(j_sh, 0.35, j_arm, 0.65),
            );
        }
        // Arm coat sleeve -> forearm cuff
        m.coat.add_loft(
            &[
                (Vec3::new(sign * 0.205, 1.42, 0.0), 0.060, 0.060, SkinWeight::rigid(j_arm)),
                (Vec3::new(sign * 0.228, 1.29, -0.005), 0.052, 0.052, SkinWeight::blend2(j_arm, 0.75, j_fore, 0.25)),
                (Vec3::new(sign * 0.245, 1.175, -0.01), 0.046, 0.046, SkinWeight::blend2(j_arm, 0.35, j_fore, 0.65)),
                (Vec3::new(sign * 0.258, 1.04, 0.01), 0.044, 0.044, SkinWeight::rigid(j_fore)),
            ],
            seg_limb,
            true,
            true,
        );
        // Sculpted Pearl-Titanium Forearm Gauntlet + Cyan Energy Strip + Gold Trim
        m.armor.add_tactical_plate(
            Vec3::new(sign * 0.264, 1.055, 0.012),
            Vec3::new(0.046, 0.095, 0.048),
            Quat::from_rotation_z(-sign * 0.06),
            0.012,
            SkinWeight::blend2(j_fore, 0.85, j_hand, 0.15),
        );
        m.cyan.add_tactical_plate(
            Vec3::new(sign * 0.305, 1.055, 0.012),
            Vec3::new(0.009, 0.065, 0.014),
            Quat::from_rotation_z(-sign * 0.06),
            0.002,
            SkinWeight::blend2(j_fore, 0.85, j_hand, 0.15),
        );
        if lod0 {
            m.gold.add_tactical_plate(
                Vec3::new(sign * 0.264, 0.975, 0.018),
                Vec3::new(0.048, 0.012, 0.048),
                Quat::from_rotation_z(-sign * 0.06),
                0.003,
                SkinWeight::blend2(j_fore, 0.5, j_hand, 0.5),
            );
        }
        // Tactile armored glove & fingers
        m.stealth.add_ellipsoid(
            Vec3::new(sign * 0.266, 0.915, 0.030),
            Vec3::new(0.038, 0.056, 0.046),
            0.0,
            0.12,
            seg_limb,
            SkinWeight::rigid(j_hand),
        );
        m.armor.add_tactical_plate(
            Vec3::new(sign * 0.292, 0.915, 0.030),
            Vec3::new(0.012, 0.032, 0.034),
            Quat::IDENTITY,
            0.003,
            SkinWeight::rigid(j_hand),
        );
    }

    // 7. Symmetrical Left (+X) and Right (-X) Legs, Knee/Shin Greaves & Grounded Boots (minY = 0.0)
    let leg_sides = [
        (1.0f32, J_L_UPLEG, J_L_LEG, J_L_FOOT, J_L_TOE),
        (-1.0f32, J_R_UPLEG, J_R_LEG, J_R_FOOT, J_R_TOE),
    ];
    for (sign, j_upleg, j_leg, j_foot, j_toe) in leg_sides {
        // Thigh + Knee + Shin trousers
        m.stealth.add_loft(
            &[
                (Vec3::new(sign * 0.105, 0.93, 0.0), 0.092, 0.092, SkinWeight::blend2(J_HIPS, 0.3, j_upleg, 0.7)),
                (Vec3::new(sign * 0.108, 0.72, 0.005), 0.078, 0.078, SkinWeight::rigid(j_upleg)),
                (Vec3::new(sign * 0.110, 0.50, 0.010), 0.062, 0.062, SkinWeight::blend2(j_upleg, 0.35, j_leg, 0.65)),
                (Vec3::new(sign * 0.110, 0.30, 0.00), 0.058, 0.062, SkinWeight::rigid(j_leg)),
                (Vec3::new(sign * 0.110, 0.11, -0.010), 0.048, 0.052, SkinWeight::blend2(j_leg, 0.4, j_foot, 0.6)),
            ],
            seg_limb,
            true,
            true,
        );
        // Sculpted thigh holster / pearl armor strap
        if lod0 {
            m.armor.add_tactical_plate(
                Vec3::new(sign * 0.165, 0.74, 0.005),
                Vec3::new(0.022, 0.068, 0.052),
                Quat::IDENTITY,
                0.006,
                SkinWeight::rigid(j_upleg),
            );
        }
        // Articulated Knee Guard (pearl + cyan line)
        m.armor.add_tactical_plate(
            Vec3::new(sign * 0.110, 0.51, 0.055),
            Vec3::new(0.052, 0.058, 0.028),
            Quat::from_rotation_x(-0.08),
            0.010,
            SkinWeight::blend2(j_upleg, 0.25, j_leg, 0.75),
        );
        // Shin Greave
        m.armor.add_tactical_plate(
            Vec3::new(sign * 0.110, 0.29, 0.048),
            Vec3::new(0.054, 0.125, 0.036),
            Quat::from_rotation_x(0.05),
            0.012,
            SkinWeight::rigid(j_leg),
        );
        if lod0 {
            m.cyan.add_tactical_plate(
                Vec3::new(sign * 0.155, 0.29, 0.015),
                Vec3::new(0.009, 0.095, 0.015),
                Quat::IDENTITY,
                0.002,
                SkinWeight::rigid(j_leg),
            );
        }
        // Tactical Combat Boot (exact bottom plane at y = 0.000!)
        // Upper boot shaft + heel
        m.stealth.add_loft(
            &[
                (Vec3::new(sign * 0.110, 0.000, 0.010), 0.060, 0.086, SkinWeight::blend2(j_foot, 0.7, j_toe, 0.3)),
                (Vec3::new(sign * 0.110, 0.042, 0.008), 0.058, 0.084, SkinWeight::blend2(j_foot, 0.75, j_toe, 0.25)),
                (Vec3::new(sign * 0.110, 0.105, -0.010), 0.054, 0.058, SkinWeight::rigid(j_foot)),
                (Vec3::new(sign * 0.110, 0.185, -0.010), 0.058, 0.062, SkinWeight::blend2(j_leg, 0.5, j_foot, 0.5)),
            ],
            seg_limb,
            true,
            true,
        );
        // Boot toe box extending forward to +Z, flat bottom at y = 0.000
        m.stealth.add_tactical_plate(
            Vec3::new(sign * 0.110, 0.036, 0.095),
            Vec3::new(0.056, 0.036, 0.065),
            Quat::IDENTITY,
            0.012,
            SkinWeight::blend2(j_foot, 0.3, j_toe, 0.7),
        );
        // Pearl armored toe-cap & cyan sole trim
        m.armor.add_tactical_plate(
            Vec3::new(sign * 0.110, 0.055, 0.125),
            Vec3::new(0.050, 0.024, 0.038),
            Quat::from_rotation_x(0.18),
            0.008,
            SkinWeight::rigid(j_toe),
        );
        m.cyan.add_tactical_plate(
            Vec3::new(sign * 0.110, 0.012, 0.065),
            Vec3::new(0.061, 0.008, 0.088),
            Quat::IDENTITY,
            0.002,
            SkinWeight::blend2(j_foot, 0.5, j_toe, 0.5),
        );
    }

    // Subtle hip-to-torso armor bridging ribbon so fast dives never reveal any waist gap.
    m.coat.add_ellipsoid(
        Vec3::new(0.0, 0.96, -0.01),
        Vec3::new(0.168, 0.085, 0.122),
        0.0,
        0.0,
        seg_body,
        SkinWeight::blend3(J_HIPS, 0.7, J_L_UPLEG, 0.15, J_R_UPLEG, 0.15),
    );

    m
}

struct ChannelTrack {
    joint_idx: u8,
    path: &'static str, // "rotation" | "translation"
    times: Vec<f32>,
    values: Vec<f32>, // flat f32: VEC4 for rotation, VEC3 for translation
}

struct AnimClip {
    name: &'static str,
    tracks: Vec<ChannelTrack>,
}

fn push_rot(tracks: &mut Vec<ChannelTrack>, joint_idx: u8, times: &[f32], rots: impl Fn(f32) -> Quat) {
    let mut vals = Vec::with_capacity(times.len() * 4);
    for &t in times {
        let q = rots(t).normalize();
        vals.extend_from_slice(&q.to_array());
    }
    tracks.push(ChannelTrack {
        joint_idx,
        path: "rotation",
        times: times.to_vec(),
        values: vals,
    });
}

fn push_trans(tracks: &mut Vec<ChannelTrack>, joint_idx: u8, times: &[f32], trans: impl Fn(f32) -> Vec3) {
    let mut vals = Vec::with_capacity(times.len() * 3);
    for &t in times {
        vals.extend_from_slice(&trans(t).to_array());
    }
    tracks.push(ChannelTrack {
        joint_idx,
        path: "translation",
        times: times.to_vec(),
        values: vals,
    });
}

fn build_animations(include_combat: bool) -> Vec<AnimClip> {
    let tau = std::f32::consts::TAU;
    let hips_bind = Vec3::from_array(SKELETON[0].world_pos);

    // 1. standing (heroic combat-ready breath, 2.4s loop)
    let stand_times: Vec<f32> = (0..=8).map(|i| i as f32 * 0.3).collect();
    let mut stand_tracks = Vec::new();
    push_trans(&mut stand_tracks, J_HIPS, &stand_times, |t| {
        let s = (tau * t / 2.4).sin();
        hips_bind + Vec3::new(0.0, s * 0.012, 0.0)
    });
    push_rot(&mut stand_tracks, J_HIPS, &stand_times, |t| {
        let s = (tau * t / 2.4).sin();
        Quat::from_rotation_y(0.04 + s * 0.02)
    });
    push_rot(&mut stand_tracks, J_SPINE1, &stand_times, |t| {
        let s = (tau * t / 2.4).sin();
        Quat::from_rotation_x(0.03 + s * 0.025)
    });
    push_rot(&mut stand_tracks, J_SPINE2, &stand_times, |t| {
        let s = (tau * t / 2.4).sin();
        Quat::from_rotation_x(-0.02 + s * 0.02)
    });
    push_rot(&mut stand_tracks, J_HEAD, &stand_times, |t| {
        let s = (tau * t / 2.4).sin();
        Quat::from_rotation_y(-0.03 * s) * Quat::from_rotation_x(-0.02)
    });
    push_rot(&mut stand_tracks, J_L_ARM, &stand_times, |t| {
        let s = (tau * t / 2.4).sin();
        Quat::from_rotation_z(0.14 + s * 0.02) * Quat::from_rotation_x(-0.08)
    });
    push_rot(&mut stand_tracks, J_L_FOREARM, &stand_times, |_| Quat::from_rotation_x(-0.24));
    push_rot(&mut stand_tracks, J_R_ARM, &stand_times, |t| {
        let s = (tau * t / 2.4).sin();
        Quat::from_rotation_z(-0.14 - s * 0.02) * Quat::from_rotation_x(-0.08)
    });
    push_rot(&mut stand_tracks, J_R_FOREARM, &stand_times, |_| Quat::from_rotation_x(-0.24));
    push_rot(&mut stand_tracks, J_L_UPLEG, &stand_times, |_| Quat::from_rotation_x(-0.04));
    push_rot(&mut stand_tracks, J_L_LEG, &stand_times, |_| Quat::from_rotation_x(0.06));
    push_rot(&mut stand_tracks, J_R_UPLEG, &stand_times, |_| Quat::from_rotation_x(0.04));
    push_rot(&mut stand_tracks, J_R_LEG, &stand_times, |_| Quat::from_rotation_x(0.06));

    // 2. Walk (period 1.0s -> cos phase guarantees strong leg rotation delta between t=0.1 and t=0.3)
    let walk_times: Vec<f32> = (0..=16).map(|i| i as f32 * (1.0 / 16.0)).collect();
    let mut walk_tracks = Vec::new();
    push_trans(&mut walk_tracks, J_HIPS, &walk_times, |t| {
        let p = tau * t;
        hips_bind + Vec3::new(0.0, (p * 2.0).cos() * 0.028, 0.0)
    });
    push_rot(&mut walk_tracks, J_HIPS, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_y(p.cos() * 0.06)
    });
    push_rot(&mut walk_tracks, J_SPINE, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_x(0.06) * Quat::from_rotation_y(-p.cos() * 0.05)
    });
    push_rot(&mut walk_tracks, J_SPINE2, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_y(-p.cos() * 0.05)
    });
    // Left leg (-X rotates -Y leg forward toward +Z)
    push_rot(&mut walk_tracks, J_L_UPLEG, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_x(-0.46 * p.cos())
    });
    push_rot(&mut walk_tracks, J_L_LEG, &walk_times, |t| {
        let p = tau * t;
        let knee = (0.34 - 0.30 * p.sin()).max(0.04);
        Quat::from_rotation_x(knee)
    });
    push_rot(&mut walk_tracks, J_L_FOOT, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_x(0.14 * p.sin())
    });
    // Right leg opposite phase
    push_rot(&mut walk_tracks, J_R_UPLEG, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_x(0.46 * p.cos())
    });
    push_rot(&mut walk_tracks, J_R_LEG, &walk_times, |t| {
        let p = tau * t;
        let knee = (0.34 + 0.30 * p.sin()).max(0.04);
        Quat::from_rotation_x(knee)
    });
    push_rot(&mut walk_tracks, J_R_FOOT, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_x(-0.14 * p.sin())
    });
    // Opposite arms counter-swing
    push_rot(&mut walk_tracks, J_L_ARM, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_z(0.10) * Quat::from_rotation_x(0.36 * p.cos())
    });
    push_rot(&mut walk_tracks, J_L_FOREARM, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_x(-0.32 - 0.16 * p.cos())
    });
    push_rot(&mut walk_tracks, J_R_ARM, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_z(-0.10) * Quat::from_rotation_x(-0.36 * p.cos())
    });
    push_rot(&mut walk_tracks, J_R_FOREARM, &walk_times, |t| {
        let p = tau * t;
        Quat::from_rotation_x(-0.32 + 0.16 * p.cos())
    });

    // 3. Run (period 0.68s, dynamic forward lean + high knee drive)
    let run_times: Vec<f32> = (0..=16).map(|i| i as f32 * (0.68 / 16.0)).collect();
    let mut run_tracks = Vec::new();
    push_trans(&mut run_tracks, J_HIPS, &run_times, |t| {
        let p = tau * t / 0.68;
        hips_bind + Vec3::new(0.0, (p * 2.0).cos() * 0.055 - 0.03, 0.0)
    });
    push_rot(&mut run_tracks, J_HIPS, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_x(0.14) * Quat::from_rotation_y(p.cos() * 0.09)
    });
    push_rot(&mut run_tracks, J_SPINE, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_x(0.16) * Quat::from_rotation_y(-p.cos() * 0.08)
    });
    push_rot(&mut run_tracks, J_SPINE2, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_x(0.08) * Quat::from_rotation_y(-p.cos() * 0.07)
    });
    push_rot(&mut run_tracks, J_HEAD, &run_times, |_| Quat::from_rotation_x(-0.22));
    push_rot(&mut run_tracks, J_L_UPLEG, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_x(-0.78 * p.cos() - 0.10)
    });
    push_rot(&mut run_tracks, J_L_LEG, &run_times, |t| {
        let p = tau * t / 0.68;
        let knee = (0.58 - 0.50 * p.sin()).max(0.08);
        Quat::from_rotation_x(knee)
    });
    push_rot(&mut run_tracks, J_R_UPLEG, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_x(0.78 * p.cos() - 0.10)
    });
    push_rot(&mut run_tracks, J_R_LEG, &run_times, |t| {
        let p = tau * t / 0.68;
        let knee = (0.58 + 0.50 * p.sin()).max(0.08);
        Quat::from_rotation_x(knee)
    });
    push_rot(&mut run_tracks, J_L_ARM, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_z(0.12) * Quat::from_rotation_x(0.75 * p.cos() - 0.05)
    });
    push_rot(&mut run_tracks, J_L_FOREARM, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_x(-1.05 - 0.20 * p.cos())
    });
    push_rot(&mut run_tracks, J_R_ARM, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_z(-0.12) * Quat::from_rotation_x(-0.75 * p.cos() - 0.05)
    });
    push_rot(&mut run_tracks, J_R_FOREARM, &run_times, |t| {
        let p = tau * t / 0.68;
        Quat::from_rotation_x(-1.05 + 0.20 * p.cos())
    });

    let mut clips = vec![
        AnimClip { name: "standing", tracks: stand_tracks },
        AnimClip { name: "Walk", tracks: walk_tracks },
        AnimClip { name: "Run", tracks: run_tracks },
    ];
    if !include_combat {
        return clips;
    }

    // 4. Cast (heroic spell burst surge, 0.80s, large RightArm sweep between 0.08s and 0.28s)
    let cast_times: Vec<f32> = (0..=10).map(|i| i as f32 * 0.08).collect();
    let mut cast_tracks = Vec::new();
    push_rot(&mut cast_tracks, J_SPINE1, &cast_times, |t| {
        let w = (tau * t / 0.80).sin();
        Quat::from_rotation_y(-0.35 * w) * Quat::from_rotation_x(-0.14 * w)
    });
    push_rot(&mut cast_tracks, J_SPINE2, &cast_times, |t| {
        let w = (tau * t / 0.80).sin();
        Quat::from_rotation_y(-0.25 * w)
    });
    push_rot(&mut cast_tracks, J_R_ARM, &cast_times, |t| {
        let s = (std::f32::consts::PI * t / 0.80).sin();
        Quat::from_rotation_z(-0.25)
            * Quat::from_rotation_x(-0.25 - 1.35 * s)
            * Quat::from_rotation_y(0.35 * (tau * t / 0.80).sin())
    });
    push_rot(&mut cast_tracks, J_R_FOREARM, &cast_times, |t| {
        let s = (std::f32::consts::PI * t / 0.80).sin();
        Quat::from_rotation_x(-0.55 + 0.35 * s)
    });
    push_rot(&mut cast_tracks, J_L_ARM, &cast_times, |t| {
        let s = (std::f32::consts::PI * t / 0.80).sin();
        Quat::from_rotation_z(0.28) * Quat::from_rotation_x(-0.35 * s)
    });
    push_rot(&mut cast_tracks, J_L_FOREARM, &cast_times, |_| Quat::from_rotation_x(-0.65));

    // 5. TurnLeft (0.60s pivot, RightArm sweeps clearly between 0.08s and 0.28s)
    let turn_times: Vec<f32> = (0..=8).map(|i| i as f32 * 0.075).collect();
    let mut turn_l_tracks = Vec::new();
    push_rot(&mut turn_l_tracks, J_HIPS, &turn_times, |t| {
        let s = (std::f32::consts::PI * t / 0.60).sin();
        Quat::from_rotation_y(0.22 * s)
    });
    push_rot(&mut turn_l_tracks, J_SPINE2, &turn_times, |t| {
        let s = (std::f32::consts::PI * t / 0.60).sin();
        Quat::from_rotation_y(0.18 * s)
    });
    push_rot(&mut turn_l_tracks, J_L_UPLEG, &turn_times, |t| {
        let s = (tau * t / 0.60).sin();
        Quat::from_rotation_x(-0.24 * s)
    });
    push_rot(&mut turn_l_tracks, J_R_UPLEG, &turn_times, |t| {
        let s = (tau * t / 0.60).sin();
        Quat::from_rotation_x(0.24 * s)
    });
    push_rot(&mut turn_l_tracks, J_R_ARM, &turn_times, |t| {
        let w = (tau * t / 0.60).cos();
        Quat::from_rotation_z(-0.18) * Quat::from_rotation_x(-0.15 + 0.32 * w)
    });
    push_rot(&mut turn_l_tracks, J_L_ARM, &turn_times, |t| {
        let w = (tau * t / 0.60).cos();
        Quat::from_rotation_z(0.18) * Quat::from_rotation_x(-0.15 - 0.28 * w)
    });

    // 6. TurnRight (0.60s mirror pivot)
    let mut turn_r_tracks = Vec::new();
    push_rot(&mut turn_r_tracks, J_HIPS, &turn_times, |t| {
        let s = (std::f32::consts::PI * t / 0.60).sin();
        Quat::from_rotation_y(-0.22 * s)
    });
    push_rot(&mut turn_r_tracks, J_SPINE2, &turn_times, |t| {
        let s = (std::f32::consts::PI * t / 0.60).sin();
        Quat::from_rotation_y(-0.18 * s)
    });
    push_rot(&mut turn_r_tracks, J_L_UPLEG, &turn_times, |t| {
        let s = (tau * t / 0.60).sin();
        Quat::from_rotation_x(0.24 * s)
    });
    push_rot(&mut turn_r_tracks, J_R_UPLEG, &turn_times, |t| {
        let s = (tau * t / 0.60).sin();
        Quat::from_rotation_x(-0.24 * s)
    });
    push_rot(&mut turn_r_tracks, J_R_ARM, &turn_times, |t| {
        let w = (tau * t / 0.60).cos();
        Quat::from_rotation_z(-0.18) * Quat::from_rotation_x(-0.15 - 0.34 * w)
    });
    push_rot(&mut turn_r_tracks, J_L_ARM, &turn_times, |t| {
        let w = (tau * t / 0.60).cos();
        Quat::from_rotation_z(0.18) * Quat::from_rotation_x(-0.15 + 0.28 * w)
    });

    clips.push(AnimClip { name: "Cast", tracks: cast_tracks });
    clips.push(AnimClip { name: "TurnLeft", tracks: turn_l_tracks });
    clips.push(AnimClip { name: "TurnRight", tracks: turn_r_tracks });
    clips
}

fn pad4_bin(bin: &mut Vec<u8>) {
    while bin.len() % 4 != 0 {
        bin.push(0);
    }
}

fn append_bytes(bin: &mut Vec<u8>, bytes: &[u8]) -> (usize, usize) {
    pad4_bin(bin);
    let offset = bin.len();
    bin.extend_from_slice(bytes);
    (offset, bytes.len())
}

fn append_f32s(bin: &mut Vec<u8>, data: &[f32]) -> (usize, usize) {
    pad4_bin(bin);
    let offset = bin.len();
    for v in data {
        bin.extend_from_slice(&v.to_le_bytes());
    }
    (offset, data.len() * 4)
}

fn append_u32s(bin: &mut Vec<u8>, data: &[u32]) -> (usize, usize) {
    pad4_bin(bin);
    let offset = bin.len();
    for v in data {
        bin.extend_from_slice(&v.to_le_bytes());
    }
    (offset, data.len() * 4)
}

fn encode_glb(materials: AvatarMaterials, clips: &[AnimClip]) -> Vec<u8> {
    let mut bin: Vec<u8> = Vec::with_capacity(512 * 1024);
    let mut buffer_views: Vec<Value> = Vec::new();
    let mut accessors: Vec<Value> = Vec::new();

    let mut push_bv = |offset: usize, len: usize, target: Option<u32>| -> usize {
        let idx = buffer_views.len();
        let mut obj = json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": len,
        });
        if let Some(t) = target {
            obj["target"] = json!(t);
        }
        buffer_views.push(obj);
        idx
    };

    // 1. Inverse bind matrices for 22 skeleton joints (bind world transform = pure translation -> IBM = -world_pos)
    let mut ibm_floats: Vec<f32> = Vec::with_capacity(22 * 16);
    for spec in SKELETON {
        let wp = Vec3::from_array(spec.world_pos);
        let ibm = Mat4::from_translation(-wp);
        ibm_floats.extend_from_slice(&ibm.to_cols_array());
    }
    let (ibm_off, ibm_len) = append_f32s(&mut bin, &ibm_floats);
    let ibm_bv = push_bv(ibm_off, ibm_len, None);
    let ibm_acc = accessors.len();
    accessors.push(json!({
        "bufferView": ibm_bv,
        "componentType": 5126,
        "count": 22,
        "type": "MAT4"
    }));

    // 2. Mesh primitives (one per material)
    let mut gltf_prims: Vec<Value> = Vec::new();
    for (mat_idx, _mat_name, prim) in materials.into_vec() {
        if prim.indices.is_empty() || prim.positions.is_empty() {
            continue;
        }
        let v_count = prim.positions.len();
        let mut min_p = [f32::INFINITY; 3];
        let mut max_p = [f32::NEG_INFINITY; 3];
        let mut pos_flat = Vec::with_capacity(v_count * 3);
        let mut norm_flat = Vec::with_capacity(v_count * 3);
        let mut uv_flat = Vec::with_capacity(v_count * 2);
        let mut jnt_flat = Vec::with_capacity(v_count * 4);
        let mut wgt_flat = Vec::with_capacity(v_count * 4);

        for i in 0..v_count {
            let p = prim.positions[i];
            for a in 0..3 {
                min_p[a] = min_p[a].min(p[a]);
                max_p[a] = max_p[a].max(p[a]);
            }
            pos_flat.extend_from_slice(&p);
            norm_flat.extend_from_slice(&prim.normals[i]);
            uv_flat.extend_from_slice(&prim.uvs[i]);
            jnt_flat.extend_from_slice(&prim.joints[i]);
            wgt_flat.extend_from_slice(&prim.weights[i]);
        }

        let (po, pl) = append_f32s(&mut bin, &pos_flat);
        let pos_bv = push_bv(po, pl, Some(34962));
        let pos_acc = accessors.len();
        accessors.push(json!({
            "bufferView": pos_bv,
            "componentType": 5126,
            "count": v_count,
            "type": "VEC3",
            "min": min_p,
            "max": max_p
        }));

        let (no, nl) = append_f32s(&mut bin, &norm_flat);
        let norm_bv = push_bv(no, nl, Some(34962));
        let norm_acc = accessors.len();
        accessors.push(json!({
            "bufferView": norm_bv,
            "componentType": 5126,
            "count": v_count,
            "type": "VEC3"
        }));

        let (uo, ul) = append_f32s(&mut bin, &uv_flat);
        let uv_bv = push_bv(uo, ul, Some(34962));
        let uv_acc = accessors.len();
        accessors.push(json!({
            "bufferView": uv_bv,
            "componentType": 5126,
            "count": v_count,
            "type": "VEC2"
        }));

        let (jo, jl) = append_bytes(&mut bin, &jnt_flat);
        let jnt_bv = push_bv(jo, jl, Some(34962));
        let jnt_acc = accessors.len();
        accessors.push(json!({
            "bufferView": jnt_bv,
            "componentType": 5121,
            "count": v_count,
            "type": "VEC4"
        }));

        let (wo, wl) = append_f32s(&mut bin, &wgt_flat);
        let wgt_bv = push_bv(wo, wl, Some(34962));
        let wgt_acc = accessors.len();
        accessors.push(json!({
            "bufferView": wgt_bv,
            "componentType": 5126,
            "count": v_count,
            "type": "VEC4"
        }));

        let (io, il) = append_u32s(&mut bin, &prim.indices);
        let idx_bv = push_bv(io, il, Some(34963));
        let idx_acc = accessors.len();
        accessors.push(json!({
            "bufferView": idx_bv,
            "componentType": 5125,
            "count": prim.indices.len(),
            "type": "SCALAR"
        }));

        gltf_prims.push(json!({
            "attributes": {
                "POSITION": pos_acc,
                "NORMAL": norm_acc,
                "TEXCOORD_0": uv_acc,
                "JOINTS_0": jnt_acc,
                "WEIGHTS_0": wgt_acc
            },
            "indices": idx_acc,
            "material": mat_idx
        }));
    }

    // 3. Build 23 nodes: node 0 = SeraphWayfarer mesh, nodes 1..=22 = 22 skeleton joints
    let mut children_map: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (ji, spec) in SKELETON.iter().enumerate() {
        if let Some(p) = spec.parent {
            children_map.entry(p).or_default().push(ji + 1);
        }
    }
    let mut nodes: Vec<Value> = Vec::with_capacity(23);
    nodes.push(json!({
        "name": "SeraphWayfarer",
        "mesh": 0,
        "skin": 0
    }));
    for (ji, spec) in SKELETON.iter().enumerate() {
        let local_tr = if let Some(p) = spec.parent {
            let pw = SKELETON[p].world_pos;
            [
                spec.world_pos[0] - pw[0],
                spec.world_pos[1] - pw[1],
                spec.world_pos[2] - pw[2],
            ]
        } else {
            spec.world_pos
        };
        let mut node = json!({
            "name": spec.name,
            "translation": local_tr,
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "scale": [1.0, 1.0, 1.0],
        });
        if let Some(ch) = children_map.get(&ji) {
            node["children"] = json!(ch);
        }
        nodes.push(node);
    }

    // 4. Animations
    let mut gltf_anims: Vec<Value> = Vec::with_capacity(clips.len());
    for clip in clips {
        let mut samplers: Vec<Value> = Vec::with_capacity(clip.tracks.len());
        let mut channels: Vec<Value> = Vec::with_capacity(clip.tracks.len());
        for track in &clip.tracks {
            let t_min = track.times.iter().copied().fold(f32::INFINITY, f32::min);
            let t_max = track.times.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let (to, tl) = append_f32s(&mut bin, &track.times);
            let t_bv = push_bv(to, tl, None);
            let t_acc = accessors.len();
            accessors.push(json!({
                "bufferView": t_bv,
                "componentType": 5126,
                "count": track.times.len(),
                "type": "SCALAR",
                "min": [t_min],
                "max": [t_max]
            }));

            let (vo, vl) = append_f32s(&mut bin, &track.values);
            let v_bv = push_bv(vo, vl, None);
            let v_acc = accessors.len();
            let v_type = if track.path == "rotation" { "VEC4" } else { "VEC3" };
            let v_count = if track.path == "rotation" {
                track.values.len() / 4
            } else {
                track.values.len() / 3
            };
            accessors.push(json!({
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
                    "node": (track.joint_idx as usize) + 1,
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

    pad4_bin(&mut bin);
    let joint_node_indices: Vec<usize> = (1..=22).collect();
    let gltf_json = json!({
        "asset": {
            "version": "2.0",
            "generator": "lemuria_engine::build_seraphim_avatar (pure Rust)"
        },
        "scene": 0,
        "scenes": [{
            "name": "SeraphWayfarerScene",
            "nodes": [0, 1]
        }],
        "nodes": nodes,
        "meshes": [{
            "name": "SeraphWayfarerMesh",
            "primitives": gltf_prims
        }],
        "skins": [{
            "name": "SeraphWayfarerSkeleton",
            "inverseBindMatrices": ibm_acc,
            "skeleton": 1,
            "joints": joint_node_indices
        }],
        "materials": [
            {
                "name": "seraph_coat",
                "pbrMetallicRoughness": { "baseColorFactor": [0.065, 0.095, 0.19, 1.0], "metallicFactor": 0.15, "roughnessFactor": 0.62 }
            },
            {
                "name": "pearl_armor",
                "alphaMode": "OPAQUE",
                "pbrMetallicRoughness": { "baseColorFactor": [0.84, 0.90, 0.97, 1.0], "metallicFactor": 0.78, "roughnessFactor": 0.24 }
            },
            {
                "name": "seraph_cyan",
                "alphaMode": "OPAQUE",
                "emissiveFactor": [0.08, 0.92, 1.0],
                "pbrMetallicRoughness": { "baseColorFactor": [0.10, 0.95, 1.0, 1.0], "metallicFactor": 0.20, "roughnessFactor": 0.18 }
            },
            {
                "name": "seraph_gold",
                "alphaMode": "OPAQUE",
                "pbrMetallicRoughness": { "baseColorFactor": [0.95, 0.76, 0.28, 1.0], "metallicFactor": 0.90, "roughnessFactor": 0.22 }
            },
            {
                "name": "stealth_suit",
                "pbrMetallicRoughness": { "baseColorFactor": [0.14, 0.16, 0.21, 1.0], "metallicFactor": 0.10, "roughnessFactor": 0.78 }
            },
            {
                "name": "warm_skin",
                "pbrMetallicRoughness": { "baseColorFactor": [0.86, 0.67, 0.56, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.58 }
            },
            {
                "name": "indigo_hair",
                "pbrMetallicRoughness": { "baseColorFactor": [0.07, 0.09, 0.16, 1.0], "metallicFactor": 0.12, "roughnessFactor": 0.52 }
            }
        ],
        "animations": gltf_anims,
        "bufferViews": buffer_views,
        "accessors": accessors,
        "buffers": [{ "byteLength": bin.len() }]
    });

    let mut json_bytes = serde_json::to_vec(&gltf_json).expect("serialize glTF JSON");
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total_len as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes()); // JSON
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes()); // BIN\0
    out.extend_from_slice(&bin);
    out
}

fn main() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let originals_dir = repo_root.join("dist/assets/models/originals");
    fs::create_dir_all(&originals_dir).expect("create originals dir");

    let lod0_clips = build_animations(true);
    let lod0_glb = encode_glb(build_seraph_wayfarer_mesh(true), &lod0_clips);
    let lod0_path = originals_dir.join("owned_humanoid_lod0.glb");
    fs::write(&lod0_path, &lod0_glb).expect("write owned_humanoid_lod0.glb");

    let lod1_clips = build_animations(false);
    let lod1_glb = encode_glb(build_seraph_wayfarer_mesh(false), &lod1_clips);
    let lod1_path = originals_dir.join("wayfarer_civilian_v1.glb");
    fs::write(&lod1_path, &lod1_glb).expect("write wayfarer_civilian_v1.glb");

    println!(
        "Built Seraphim Wayfarer GLBs: owned_humanoid_lod0.glb ({} bytes, {} joints, {} clips), wayfarer_civilian_v1.glb ({} bytes, {} clips)",
        lod0_glb.len(),
        JOINT_NAMES.len(),
        lod0_clips.len(),
        lod1_glb.len(),
        lod1_clips.len(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_outward_ccw_winding(prim: &PrimitiveBuilder, label: &str) {
        assert!(!prim.indices.is_empty(), "{label} should have triangles");
        for (ti, tri) in prim.indices.chunks_exact(3).enumerate() {
            let p0 = Vec3::from_array(prim.positions[tri[0] as usize]);
            let p1 = Vec3::from_array(prim.positions[tri[1] as usize]);
            let p2 = Vec3::from_array(prim.positions[tri[2] as usize]);
            let n0 = Vec3::from_array(prim.normals[tri[0] as usize]);
            let n1 = Vec3::from_array(prim.normals[tri[1] as usize]);
            let n2 = Vec3::from_array(prim.normals[tri[2] as usize]);
            let geo_n = (p1 - p0).cross(p2 - p0);
            if geo_n.length_squared() < 1e-12 {
                continue;
            }
            let avg_n = (n0 + n1 + n2).normalize_or(Vec3::Y);
            assert!(
                geo_n.dot(avg_n) > 0.0,
                "{label} triangle {ti} has inward/CW winding: geo_n={geo_n:?} vs avg_n={avg_n:?}"
            );
        }
    }

    #[test]
    fn primitives_use_outward_ccw_winding() {
        let mut loft = PrimitiveBuilder::default();
        loft.add_loft(
            &[
                (Vec3::new(0.0, 0.0, 0.0), 0.2, 0.2, SkinWeight::rigid(J_HIPS)),
                (Vec3::new(0.0, 0.5, 0.0), 0.18, 0.18, SkinWeight::rigid(J_SPINE)),
            ],
            12,
            true,
            true,
        );
        assert_outward_ccw_winding(&loft, "add_loft");

        let mut sphere = PrimitiveBuilder::default();
        sphere.add_ellipsoid(Vec3::ZERO, Vec3::splat(0.15), 0.0, 0.0, 12, SkinWeight::rigid(J_HEAD));
        assert_outward_ccw_winding(&sphere, "add_ellipsoid");

        for sign in [1.0f32, -1.0f32] {
            let mut wing = PrimitiveBuilder::default();
            wing.add_wing_blade(
                Vec3::new(sign * 0.10, 1.37, -0.15),
                Vec3::new(sign * 0.55, 1.62, -0.36),
                Vec3::new(sign * 0.02, 0.07, -0.02),
                Vec3::new(0.0, 0.0, 0.01),
                SkinWeight::rigid(J_SPINE2),
            );
            assert_outward_ccw_winding(&wing, if sign > 0.0 { "wing +X" } else { "wing -X" });
        }
    }

    #[test]
    fn seraph_wayfarer_mesh_is_grounded_and_all_materials_populated() {
        let mats = build_seraph_wayfarer_mesh(true).into_vec();
        assert_eq!(mats.len(), 7);
        let mut min_y = f32::INFINITY;
        for (_idx, name, prim) in &mats {
            assert!(!prim.positions.is_empty(), "material {name} must not be empty");
            assert!(!prim.indices.is_empty(), "material {name} indices must not be empty");
            for p in &prim.positions {
                min_y = min_y.min(p[1]);
            }
        }
        assert!(
            (-0.001..=0.001).contains(&min_y),
            "avatar min_y must sit cleanly at ground y=0.0, got {min_y}"
        );
    }
}
