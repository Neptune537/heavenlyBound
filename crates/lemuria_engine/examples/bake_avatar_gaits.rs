//! Bake in-place locomotion clips for the owned humanoid used by the web client.
//! cargo run -p lemuria_engine --example bake_avatar_gaits -- input.glb output.glb

use glam::{Quat, Vec3};
use serde_json::{json, Value};
use std::error::Error;
use std::path::Path;

mod common;
use common::Glb;

const KEY_INTERVALS: usize = 32;

impl Glb {
    fn add_keys<const N: usize>(&mut self, kind: &str, keys: &[[f32; N]]) -> usize {
        let offset = self.binary.len();
        for value in keys.iter().flatten() {
            self.binary.extend(value.to_le_bytes());
        }
        let views = self.document["bufferViews"].as_array_mut().unwrap();
        let view = views.len();
        views.push(json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": self.binary.len() - offset,
        }));
        let accessors = self.document["accessors"].as_array_mut().unwrap();
        let index = accessors.len();
        let mut accessor = json!({
            "bufferView": view, "componentType": 5126, "count": keys.len(), "type": kind,
        });
        if N == 1 {
            accessor["min"] = json!([keys[0][0]]);
            accessor["max"] = json!([keys[keys.len() - 1][0]]);
        }
        accessors.push(accessor);
        index
    }
}

#[derive(Clone, Copy)]
struct Bone {
    index: usize,
    translation: Vec3,
    rotation: Quat,
}

impl Bone {
    fn find(document: &Value, name: &str) -> Result<Self, Box<dyn Error>> {
        let nodes = document["nodes"].as_array().ok_or("GLB has no rig nodes")?;
        let (index, node) = nodes
            .iter()
            .enumerate()
            .find(|(_, node)| node["name"] == name)
            .ok_or_else(|| format!("Rig is missing {name}"))?;
        let translation: [f32; 3] = serde_json::from_value(node["translation"].clone())?;
        let rotation: [f32; 4] = serde_json::from_value(node["rotation"].clone())?;
        Ok(Self {
            index,
            translation: Vec3::from_array(translation),
            rotation: Quat::from_array(rotation).normalize(),
        })
    }
}

struct Leg {
    thigh: Bone,
    shin: Bone,
    foot: Bone,
    thigh_rotation: Quat,
    shin_rotation: Quat,
    foot_rotation: Quat,
    ankle: Vec3,
    toes: Vec3,
}

impl Leg {
    fn find(document: &Value, side: &str, hips: Bone) -> Result<Self, Box<dyn Error>> {
        let thigh = Bone::find(document, &format!("{side}UpLeg"))?;
        let shin = Bone::find(document, &format!("{side}Leg"))?;
        let foot = Bone::find(document, &format!("{side}Foot"))?;
        let toe = Bone::find(document, &format!("{side}ToeBase"))?;
        let thigh_rotation = hips.rotation * thigh.rotation;
        let shin_rotation = thigh_rotation * shin.rotation;
        let foot_rotation = shin_rotation * foot.rotation;
        let ankle = hips.translation
            + hips.rotation * thigh.translation
            + thigh_rotation * shin.translation
            + shin_rotation * foot.translation;
        Ok(Self {
            thigh,
            shin,
            foot,
            thigh_rotation,
            shin_rotation,
            foot_rotation,
            ankle,
            toes: foot_rotation * toe.translation,
        })
    }

    fn solve(
        &self,
        hip_position: Vec3,
        hip_rotation: Quat,
        ankle: Vec3,
        forward: Vec3,
        foot_pitch: f32,
    ) -> [Quat; 3] {
        let roll = Quat::from_rotation_x(-foot_pitch * forward.z);
        // Raise the ankle by the amount the rolling heel/toes would penetrate
        // the floor, using the modeled toe as the front of the contact area.
        let mut pivot = self.toes;
        if foot_pitch > 0.0 {
            pivot.z *= -0.45;
        }
        let floor_correction = pivot.y - (roll * pivot).y;
        let ankle = ankle + Vec3::Y * floor_correction;
        let hip = hip_position + hip_rotation * self.thigh.translation;
        let thigh_bind = self.thigh_rotation * self.shin.translation;
        let shin_bind = self.shin_rotation * self.foot.translation;
        let first = thigh_bind.length();
        let second = shin_bind.length();
        let shift = ankle - hip;
        let direction = shift.normalize();
        let distance = shift
            .length()
            .clamp((first - second).abs() + 0.0001, first + second - 0.0001);
        let forward_in_plane = (forward - direction * forward.dot(direction)).normalize();
        let along = (first * first - second * second + distance * distance) / (2.0 * distance);
        let knee =
            direction * along + forward_in_plane * (first * first - along * along).max(0.0).sqrt();
        let thigh_world =
            Quat::from_rotation_arc(thigh_bind / first, knee.normalize()) * self.thigh_rotation;
        let shin_world = Quat::from_rotation_arc(
            shin_bind / second,
            (direction * distance - knee).normalize(),
        ) * self.shin_rotation;
        let foot_world = roll * self.foot_rotation;
        [
            (hip_rotation.inverse() * thigh_world).normalize(),
            (thigh_world.inverse() * shin_world).normalize(),
            (shin_world.inverse() * foot_world).normalize(),
        ]
    }
}

#[derive(Clone, Copy)]
struct Gait {
    name: &'static str,
    seconds: f32,
    stride: f32,
    stance: f32,
    clearance: f32,
    arm_swing: f32,
    forward_lean: f32,
}

const GAITS: [Gait; 3] = [
    Gait {
        name: "standing",
        seconds: 3.0,
        stride: 0.0,
        stance: 1.0,
        clearance: 0.0,
        arm_swing: 0.0,
        forward_lean: 0.0,
    },
    Gait {
        name: "Walk",
        seconds: 0.87,
        stride: 0.43,
        stance: 0.62,
        clearance: 0.055,
        arm_swing: 0.25,
        forward_lean: 0.042,
    },
    Gait {
        name: "Run",
        seconds: 0.63,
        stride: 0.45,
        stance: 0.44,
        clearance: 0.145,
        arm_swing: 0.52,
        forward_lean: 0.17,
    },
];

impl Gait {
    // Sweep backward at a constant speed during contact, then return above the
    // ground. Hermite tangents match the stance speed at both contact edges.
    fn foot(self, phase: f32) -> (f32, f32, f32) {
        if phase < self.stance {
            let contact = phase / self.stance;
            let pitch = 0.13 * (1.0 - contact).powi(6) - 0.27 * contact.powi(6);
            return (
                self.stride * (0.5 - contact),
                0.0,
                if self.stride > 0.0 { pitch } else { 0.0 },
            );
        }
        let u = (phase - self.stance) / (1.0 - self.stance);
        let eased = u * u * (3.0 - 2.0 * u);
        let tangent = -self.stride * (1.0 - self.stance) / self.stance;
        let z = self.stride * (eased - 0.5) + tangent * u * (u - 1.0) * (2.0 * u - 1.0);
        let lift = (std::f32::consts::PI * u).sin().powi(2) * self.clearance;
        let pitch = -0.27 + 0.40 * eased;
        (z, lift, pitch)
    }
}

struct Track<const N: usize> {
    bone: Bone,
    keys: Vec<[f32; N]>,
}

fn bake(glb: &mut Glb, gait: Gait) -> Result<(), Box<dyn Error>> {
    let hips = Bone::find(&glb.document, "Hips")?;
    let spine = Bone::find(&glb.document, "Spine")?;
    let spine_middle = Bone::find(&glb.document, "Spine1")?;
    let chest = Bone::find(&glb.document, "Spine2")?;
    let neck = Bone::find(&glb.document, "Neck")?;
    let legs = [
        Leg::find(&glb.document, "Left", hips)?,
        Leg::find(&glb.document, "Right", hips)?,
    ];
    let arms = [
        (
            Bone::find(&glb.document, "LeftShoulder")?,
            Bone::find(&glb.document, "LeftArm")?,
            Bone::find(&glb.document, "LeftForeArm")?,
        ),
        (
            Bone::find(&glb.document, "RightShoulder")?,
            Bone::find(&glb.document, "RightArm")?,
            Bone::find(&glb.document, "RightForeArm")?,
        ),
    ];
    let forward = Vec3::Z * legs[0].toes.z.signum();
    let mut rotations: Vec<_> = [hips, spine, neck]
        .into_iter()
        .chain(legs.iter().flat_map(|leg| [leg.thigh, leg.shin, leg.foot]))
        .chain(arms.iter().flat_map(|&(_, arm, forearm)| [arm, forearm]))
        .map(|bone| Track {
            bone,
            keys: Vec::new(),
        })
        .collect();
    let mut hip_positions = Vec::new();
    let mut times = Vec::new();

    for index in 0..=KEY_INTERVALS {
        let phase = (index % KEY_INTERVALS) as f32 / KEY_INTERVALS as f32;
        let angle = phase * std::f32::consts::TAU;
        let sway = angle.sin();
        let moving = gait.stride > 0.0;
        let mut hip_pos = hips.translation;
        let pelvis_turn = sway * gait.stride * 0.18;
        hip_pos.y += if moving {
            -0.022 - gait.clearance * 0.55 + (2.0 * angle).sin() * gait.stride * 0.034
        } else {
            -0.014 + sway * 0.004
        };
        hip_pos.x += sway * if moving { 0.016 } else { 0.003 };
        let hip_rot = Quat::from_rotation_y(pelvis_turn)
            * Quat::from_rotation_z(sway * if moving { 0.035 } else { 0.006 })
            * hips.rotation;
        let spine_rot = spine.rotation
            * Quat::from_rotation_x(forward.z * (gait.forward_lean + sway * 0.014))
            * Quat::from_rotation_y(-pelvis_turn * 1.75);
        let neck_rot = neck.rotation * Quat::from_rotation_x(forward.z * -gait.forward_lean * 0.60);
        let mut frame = vec![hip_rot, spine_rot, neck_rot];

        for (side, leg) in legs.iter().enumerate() {
            let foot_phase = (phase + side as f32 * 0.5).fract();
            let (reach, lift, pitch) = gait.foot(foot_phase);
            let ankle = leg.ankle + forward * reach + Vec3::Y * lift;
            frame.extend(leg.solve(hip_pos, hip_rot, ankle, forward, pitch));
        }
        let chest_world = hip_rot * spine_rot * spine_middle.rotation * chest.rotation;
        for (side, (shoulder, arm, elbow)) in arms.iter().enumerate() {
            let foot_phase = (phase + side as f32 * 0.5).fract();
            let reach = gait.foot(foot_phase).0;
            let swing = reach / gait.stride.max(0.001) * 2.0 * gait.arm_swing;
            let shoulder_world = chest_world * shoulder.rotation;
            let arm_axis = shoulder_world.inverse() * Vec3::X * forward.z;
            let arm_rot = Quat::from_axis_angle(arm_axis, swing) * arm.rotation;
            let elbow_axis = (shoulder_world * arm_rot).inverse() * Vec3::X * forward.z;
            let elbow_flex = gait.arm_swing * 0.37 + swing.abs() * 0.42;
            frame.push(arm_rot);
            frame.push(Quat::from_axis_angle(elbow_axis, -elbow_flex) * elbow.rotation);
        }
        for (track, rotation) in rotations.iter_mut().zip(frame) {
            let mut key = rotation.normalize();
            if let Some(previous) = track.keys.last() {
                if Quat::from_array(*previous).dot(key) < 0.0 {
                    key = -key;
                }
            }
            track.keys.push(key.to_array());
        }
        hip_positions.push(hip_pos.to_array());
        times.push([index as f32 * gait.seconds / KEY_INTERVALS as f32]);
    }

    let clip_index = glb.document["animations"]
        .as_array()
        .ok_or("GLB has no animation clips")?
        .iter()
        .position(|clip| clip["name"] == gait.name)
        .ok_or_else(|| format!("GLB is missing {} clip", gait.name))?;
    let time = glb.add_keys("SCALAR", &times);
    let mut samplers = Vec::new();
    let mut channels = Vec::new();
    let mut track = |bone: Bone, path: &str, output: usize| {
        channels.push(json!({
            "sampler": samplers.len(),
            "target": {"node": bone.index, "path": path},
        }));
        samplers.push(json!({ "input": time, "output": output, "interpolation": "LINEAR" }));
    };
    track(hips, "translation", glb.add_keys("VEC3", &hip_positions));
    for rotation in rotations {
        track(
            rotation.bone,
            "rotation",
            glb.add_keys("VEC4", &rotation.keys),
        );
    }
    // Channels absent from a clip use the bind transform in the game renderer.
    // Replace only the three locomotion clips, preserving gestures and skinning.
    glb.document["animations"][clip_index] = json!({
        "name": gait.name, "samplers": samplers, "channels": channels,
    });
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 || args[0] == args[1] {
        return Err("Usage: bake_avatar_gaits input.glb output.glb (use distinct paths)".into());
    }
    let mut glb = Glb::read(Path::new(&args[0]))?;
    for gait in GAITS {
        bake(&mut glb, gait)?;
    }
    glb.write(Path::new(&args[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planted_stride_and_swing_join_without_position_jumps() {
        for gait in [GAITS[1], GAITS[2]] {
            let (start, ground, _) = gait.foot(0.0);
            let (contact_end, contact_height, _) = gait.foot(gait.stance - 0.00001);
            let (swing_start, swing_height, _) = gait.foot(gait.stance);
            let (end, end_height, _) = gait.foot(1.0);
            let (_, midair, _) = gait.foot((gait.stance + 1.0) * 0.5);

            assert_eq!(ground, 0.0);
            assert_eq!(contact_height, 0.0);
            assert_eq!(swing_height, 0.0);
            assert!((contact_end - swing_start).abs() < 0.0001);
            assert!((start - end).abs() < 0.0001);
            assert!(end_height < 0.0001);
            assert!(midair > 0.05);
            assert!((start - contact_end - gait.stride).abs() < 0.0001);
        }
    }

    #[test]
    fn walk_has_continuous_contact_and_run_has_aerial_phase() {
        let contacts = |gait: Gait| {
            (0..100)
                .map(|step| step as f32 / 100.0)
                .map(|phase| {
                    usize::from(phase < gait.stance)
                        + usize::from((phase + 0.5).fract() < gait.stance)
                })
                .min()
                .unwrap()
        };
        assert_eq!(contacts(GAITS[1]), 1);
        assert_eq!(contacts(GAITS[2]), 0);
    }
}
