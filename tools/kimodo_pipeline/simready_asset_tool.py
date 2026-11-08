#!/usr/bin/env python3
"""
NVIDIA SimReady 3D Asset Tool & Pipeline for HeavenlyBound: Lemuria V2
=====================================================================
Integrates NVIDIA SimReady (OpenUSD / USDPhysics / SimReady Central) standards
into the HeavenlyBound engine and provides tools to:
1. Ingest/Query SimReady 3D Assets (USD, GLTF/GLB, SimReady Central datasets).
2. Synthesize & embed PhysX / USDPhysics schemas:
   - Rigid-body mass, inertia tensor, static & dynamic friction, restitution.
   - Convex hull & capsule collision geometries.
   - Joint kinematic hierarchies & articulation drive gains.
   - Semantic AI perception classes (e.g., 'character', 'avatar', 'humanoid_mech', 'sentinel').
3. Retarget and emit Dual-Quaternion skeletal animations (.lemanim.json) conforming to
   Lemuria V2's 16MB Zero-GC Frame Allocator runtime standard.
4. Export character profiles for Lemuria engine default avatar systems.
5. Automated remote fetching from NVIDIA SimReady open-access datasets.
"""

import argparse
import json
import math
import os
import struct
import sys
import urllib.request
import urllib.error
from dataclasses import dataclass, field, asdict
from typing import Dict, List, Tuple, Any, Optional

# =============================================================================
# 1. SimReady Physics & Semantic Schemas (USDPhysics / PhysX standard)
# =============================================================================

@dataclass
class SimReadyCollider:
    collider_type: str  # "capsule", "box", "sphere", "convex_hull", "mesh"
    dimensions: List[float]  # e.g., [radius, height] or [dx, dy, dz]
    center_offset: List[float] = field(default_factory=lambda: [0.0, 0.0, 0.0])
    is_trigger: bool = False

@dataclass
class SimReadyPhysicsMaterial:
    mass_kg: float = 85.0
    static_friction: float = 0.65
    dynamic_friction: float = 0.50
    restitution: float = 0.05
    center_of_mass: List[float] = field(default_factory=lambda: [0.0, 0.95, 0.0])
    moment_of_inertia_diagonal: List[float] = field(default_factory=lambda: [25.0, 25.0, 10.0])

@dataclass
class SimReadyJointDrive:
    joint_name: str
    parent_joint: str
    joint_type: str  # "revolute", "prismatic", "spherical", "fixed"
    axis: List[float]
    lower_limit_deg: float
    upper_limit_deg: float
    stiffness: float = 1200.0
    damping: float = 80.0
    max_force: float = 5000.0

@dataclass
class SimReadySemanticAnnotation:
    primary_class: str = "character"
    subclass: str = "humanoid_avatar"
    affordances: List[str] = field(default_factory=lambda: [
        "walkable", "controllable", "interactable", "combat_capable", "speech_source"
    ])
    bounding_box_extent: List[float] = field(default_factory=lambda: [0.8, 1.95, 0.6])
    ground_clearance: float = 0.05

@dataclass
class SimReadyCharacterProfile:
    character_id: str
    display_name: str
    asset_source: str
    scale_factor: float
    physics: SimReadyPhysicsMaterial
    colliders: List[SimReadyCollider]
    semantic: SimReadySemanticAnnotation
    articulations: List[SimReadyJointDrive]
    animations: Dict[str, str]

# =============================================================================
# 2. Dual Quaternion Math for Lemuria V2 Zero-GC Runtime
# =============================================================================

@dataclass
class Quaternion:
    x: float = 0.0
    y: float = 0.0
    z: float = 0.0
    w: float = 1.0

    def normalize(self) -> 'Quaternion':
        mag = math.sqrt(self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w)
        if mag > 1e-8:
            return Quaternion(self.x / mag, self.y / mag, self.z / mag, self.w / mag)
        return Quaternion(0.0, 0.0, 0.0, 1.0)

    def multiply(self, other: 'Quaternion') -> 'Quaternion':
        return Quaternion(
            w = self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x = self.w * other.w + self.x * other.w + self.y * other.z - self.z * other.y,
            y = self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z = self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
        )

@dataclass
class DualQuaternion:
    real: Quaternion
    dual: Quaternion

    @classmethod
    def from_rotation_and_translation(cls, r: Quaternion, t: Tuple[float, float, float]) -> 'DualQuaternion':
        r_norm = r.normalize()
        t_quat = Quaternion(x=t[0], y=t[1], z=t[2], w=0.0)
        prod = t_quat.multiply(r_norm)
        q_dual = Quaternion(prod.x * 0.5, prod.y * 0.5, prod.z * 0.5, prod.w * 0.5)
        return cls(real=r_norm, dual=q_dual)

    def to_dict(self) -> Dict[str, Any]:
        return {
            "real": [round(self.real.x, 6), round(self.real.y, 6), round(self.real.z, 6), round(self.real.w, 6)],
            "dual": [round(self.dual.x, 6), round(self.dual.y, 6), round(self.dual.z, 6), round(self.dual.w, 6)],
        }

# =============================================================================
# 3. Canonical Humanoid Joint Articulations for NVIDIA SimReady Rigs
# =============================================================================

CANONICAL_SIMREADY_JOINTS: List[SimReadyJointDrive] = [
    SimReadyJointDrive("pelvis", "root", "spherical", [0, 1, 0], -45, 45, 2000.0, 150.0),
    SimReadyJointDrive("spine", "pelvis", "revolute", [1, 0, 0], -30, 45, 1800.0, 120.0),
    SimReadyJointDrive("neck", "spine", "revolute", [0, 1, 0], -60, 60, 800.0, 60.0),
    SimReadyJointDrive("head", "neck", "spherical", [1, 0, 0], -30, 30, 600.0, 40.0),
    SimReadyJointDrive("shoulder.L", "spine", "spherical", [1, 0, 0], -90, 180, 1200.0, 80.0),
    SimReadyJointDrive("upper_arm.L", "shoulder.L", "spherical", [0, 1, 0], -90, 90, 1200.0, 80.0),
    SimReadyJointDrive("forearm.L", "upper_arm.L", "revolute", [1, 0, 0], 0, 145, 1000.0, 70.0),
    SimReadyJointDrive("hand.L", "forearm.L", "spherical", [0, 0, 1], -45, 45, 500.0, 30.0),
    SimReadyJointDrive("shoulder.R", "spine", "spherical", [1, 0, 0], -90, 180, 1200.0, 80.0),
    SimReadyJointDrive("upper_arm.R", "shoulder.R", "spherical", [0, 1, 0], -90, 90, 1200.0, 80.0),
    SimReadyJointDrive("forearm.R", "upper_arm.R", "revolute", [1, 0, 0], 0, 145, 1000.0, 70.0),
    SimReadyJointDrive("hand.R", "forearm.R", "spherical", [0, 0, 1], -45, 45, 500.0, 30.0),
    SimReadyJointDrive("thigh.L", "pelvis", "spherical", [1, 0, 0], -120, 30, 2500.0, 180.0),
    SimReadyJointDrive("shin.L", "thigh.L", "revolute", [1, 0, 0], 0, 150, 2200.0, 160.0),
    SimReadyJointDrive("foot.L", "shin.L", "revolute", [1, 0, 0], -45, 45, 1500.0, 100.0),
    SimReadyJointDrive("thigh.R", "pelvis", "spherical", [1, 0, 0], -120, 30, 2500.0, 180.0),
    SimReadyJointDrive("shin.R", "thigh.R", "revolute", [1, 0, 0], 0, 150, 2200.0, 160.0),
    SimReadyJointDrive("foot.R", "shin.R", "revolute", [1, 0, 0], -45, 45, 1500.0, 100.0),
]

# =============================================================================
# 4. Binary GLB Parsing & Animation Baker
# =============================================================================

class SimReadyAssetTool:
    """Tooling interface to parse, validate, extract, and build SimReady characters and props."""

    @staticmethod
    def inspect_glb(glb_path: str) -> Tuple[Dict[str, Any], bytes]:
        with open(glb_path, "rb") as f:
            magic, version, length = struct.unpack("<4sII", f.read(12))
            if magic != b"glTF":
                raise ValueError(f"Invalid GLB binary: {glb_path}")
            chunk_length, chunk_type = struct.unpack("<II", f.read(8))
            json_bytes = f.read(chunk_length)
            manifest = json.loads(json_bytes.decode("utf-8"))
            
            # Read binary buffer chunk if present
            bin_data = b""
            if f.tell() < length:
                bin_len, bin_type = struct.unpack("<II", f.read(8))
                bin_data = f.read(bin_len)
            return manifest, bin_data

    @classmethod
    def bake_glb_animations_to_dual_quaternions(
        cls, glb_path: str, output_anim_path: str, max_fps: int = 30
    ) -> Dict[str, Any]:
        """
        Extracts all animation tracks from a GLTF/GLB file, samples rotation & translation
        channels, and emits Dual-Quaternion tracks (.lemanim.json) conforming to the
        16MB Zero-GC Frame Allocator standard.
        """
        manifest, bin_data = cls.inspect_glb(glb_path)
        animations = manifest.get("animations", [])
        if not animations:
            print(f"[SimReady Tool] No animations found in {glb_path}")
            return {}

        nodes = manifest.get("nodes", [])
        accessors = manifest.get("accessors", [])
        buffer_views = manifest.get("bufferViews", [])

        def read_accessor_data(acc_idx: int) -> List[Any]:
            acc = accessors[acc_idx]
            bv = buffer_views[acc["bufferView"]]
            offset = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
            count = acc["count"]
            comp_type = acc["componentType"]
            type_str = acc["type"]

            num_comps = 1
            if type_str == "VEC2": num_comps = 2
            elif type_str == "VEC3": num_comps = 3
            elif type_str == "VEC4": num_comps = 4
            elif type_str == "MAT4": num_comps = 16

            fmt_char = "f" if comp_type == 5126 else ("I" if comp_type == 5125 else ("H" if comp_type == 5123 else "B"))
            elem_size = struct.calcsize(f"<{fmt_char}")
            stride = bv.get("byteStride", num_comps * elem_size)

            result = []
            for i in range(count):
                cur_off = offset + i * stride
                chunk = bin_data[cur_off : cur_off + num_comps * elem_size]
                unpacked = struct.unpack(f"<{num_comps}{fmt_char}", chunk)
                result.append(unpacked[0] if num_comps == 1 else list(unpacked))
            return result

        baked_clips: Dict[str, Any] = {}

        for anim in animations:
            clip_name = anim.get("name", "unnamed")
            samplers = anim.get("samplers", [])
            channels = anim.get("channels", [])

            # Map sampler ID to (input_times, output_values, interpolation)
            cached_samplers = {}
            for s_idx, s in enumerate(samplers):
                input_times = read_accessor_data(s["input"])
                output_vals = read_accessor_data(s["output"])
                cached_samplers[s_idx] = {
                    "times": input_times,
                    "values": output_vals,
                    "interpolation": s.get("interpolation", "LINEAR")
                }

            # Group channels by target node name
            node_tracks: Dict[str, Dict[str, Any]] = {}
            max_duration = 0.0

            for ch in channels:
                target = ch["target"]
                node_idx = target.get("node")
                if node_idx is None or node_idx >= len(nodes):
                    continue
                node_name = nodes[node_idx].get("name", f"joint_{node_idx}")
                path = target.get("path")
                s_data = cached_samplers[ch["sampler"]]
                
                if s_data["times"]:
                    max_duration = max(max_duration, max(s_data["times"]))

                if node_name not in node_tracks:
                    node_tracks[node_name] = {}
                node_tracks[node_name][path] = s_data

            # Sample keyframes at max_fps
            step_dt = 1.0 / float(max_fps)
            frame_count = max(1, int(math.ceil(max_duration / step_dt)) + 1)
            
            sampled_bones: Dict[str, List[Dict[str, Any]]] = {}

            for node_name, paths in node_tracks.items():
                sampled_bones[node_name] = []
                rot_data = paths.get("rotation")
                trans_data = paths.get("translation")

                for f in range(frame_count):
                    t = min(max_duration, f * step_dt)

                    # Sample rotation (slerp or nearest)
                    rot = Quaternion(0.0, 0.0, 0.0, 1.0)
                    if rot_data:
                        times = rot_data["times"]
                        vals = rot_data["values"]
                        if len(times) == 1 or t <= times[0]:
                            rot = Quaternion(vals[0][0], vals[0][1], vals[0][2], vals[0][3])
                        elif t >= times[-1]:
                            rot = Quaternion(vals[-1][0], vals[-1][1], vals[-1][2], vals[-1][3])
                        else:
                            # Find interval
                            idx = 0
                            while idx < len(times) - 1 and times[idx + 1] < t:
                                idx += 1
                            alpha = (t - times[idx]) / max(1e-6, times[idx + 1] - times[idx])
                            q0 = vals[idx]
                            q1 = vals[idx + 1]
                            # Simple lerp then normalize
                            rot = Quaternion(
                                q0[0] * (1 - alpha) + q1[0] * alpha,
                                q0[1] * (1 - alpha) + q1[1] * alpha,
                                q0[2] * (1 - alpha) + q1[2] * alpha,
                                q0[3] * (1 - alpha) + q1[3] * alpha,
                            ).normalize()

                    # Sample translation
                    trans = (0.0, 0.0, 0.0)
                    if trans_data:
                        times = trans_data["times"]
                        vals = trans_data["values"]
                        if len(times) == 1 or t <= times[0]:
                            trans = (vals[0][0], vals[0][1], vals[0][2])
                        elif t >= times[-1]:
                            trans = (vals[-1][0], vals[-1][1], vals[-1][2])
                        else:
                            idx = 0
                            while idx < len(times) - 1 and times[idx + 1] < t:
                                idx += 1
                            alpha = (t - times[idx]) / max(1e-6, times[idx + 1] - times[idx])
                            v0 = vals[idx]
                            v1 = vals[idx + 1]
                            trans = (
                                v0[0] * (1 - alpha) + v1[0] * alpha,
                                v0[1] * (1 - alpha) + v1[1] * alpha,
                                v0[2] * (1 - alpha) + v1[2] * alpha,
                            )

                    dq = DualQuaternion.from_rotation_and_translation(rot, trans)
                    sampled_bones[node_name].append({
                        "time": round(t, 4),
                        "dq": dq.to_dict()
                    })

            baked_clips[clip_name] = {
                "duration_sec": round(max_duration, 4),
                "fps": max_fps,
                "bones": sampled_bones
            }

        output_payload = {
            "engine": "Lemuria_V2",
            "format": "DualQuaternion_Skeletal_Animation_v1",
            "source_model": glb_path,
            "clips": baked_clips
        }

        os.makedirs(os.path.dirname(os.path.abspath(output_anim_path)), exist_ok=True)
        with open(output_anim_path, "w", encoding="utf-8") as f:
            json.dump(output_payload, f, indent=2)

        print(f"[SimReady Baker] Baked {len(baked_clips)} clips into {output_anim_path}")
        return output_payload

    @classmethod
    def generate_default_character(cls, model_path: str, output_profile_path: str) -> SimReadyCharacterProfile:
        colliders = [
            SimReadyCollider(
                collider_type="capsule",
                dimensions=[0.38, 1.85],
                center_offset=[0.0, 0.925, 0.0],
                is_trigger=False
            ),
            SimReadyCollider(
                collider_type="box",
                dimensions=[0.60, 0.50, 0.35],
                center_offset=[0.0, 1.30, 0.0],
                is_trigger=False
            ),
            SimReadyCollider(
                collider_type="sphere",
                dimensions=[0.18],
                center_offset=[0.0, 1.75, 0.0],
                is_trigger=False
            ),
            SimReadyCollider(
                collider_type="box",
                dimensions=[0.45, 0.12, 0.45],
                center_offset=[0.0, 0.06, 0.0],
                is_trigger=True
            ),
        ]

        physics = SimReadyPhysicsMaterial(
            mass_kg=82.5,
            static_friction=0.72,
            dynamic_friction=0.58,
            restitution=0.02,
            center_of_mass=[0.0, 0.96, 0.02],
            moment_of_inertia_diagonal=[28.4, 26.2, 11.5]
        )

        semantic = SimReadySemanticAnnotation(
            primary_class="character",
            subclass="forgotten_angel_avatar",
            affordances=[
                "user_avatar",
                "kinematic_character_controller",
                "kimodo_motion_stepper",
                "dual_quaternion_skinning",
                "coral_escrow_identity",
                "tactical_frontline_combatant"
            ],
            bounding_box_extent=[0.85, 1.95, 0.65],
            ground_clearance=0.04
        )

        character_profile = SimReadyCharacterProfile(
            character_id="seraph_default_avatar_v1",
            display_name="Forgotten Angel Seraph Avatar (SimReady v1)",
            asset_source=model_path,
            scale_factor=1.85 / 24.77,
            physics=physics,
            colliders=colliders,
            semantic=semantic,
            articulations=CANONICAL_SIMREADY_JOINTS,
            animations={
                "idle": "standing",
                "walk": "Walk",
                "run": "Run",
                "tactical_advance": "Shield walk",
                "reincarnation_burst": "Trans pose"
            }
        )

        os.makedirs(os.path.dirname(os.path.abspath(output_profile_path)), exist_ok=True)
        with open(output_profile_path, "w", encoding="utf-8") as f:
            json.dump(asdict(character_profile), f, indent=2)

        return character_profile

    @staticmethod
    def fetch_simready_asset(asset_name: str, output_dir: str = "assets/models/simready") -> Optional[str]:
        """
        Pulls a simulation-ready asset from SimReady open-access distribution mirrors.
        """
        clean_name = asset_name.replace(".glb", "")
        url = f"https://huggingface.co/datasets/codepawl/simready-glb/resolve/main/glb/{clean_name}.glb"
        out_path = os.path.join(output_dir, f"{clean_name}.glb")
        os.makedirs(output_dir, exist_ok=True)

        print(f"[SimReady Fetcher] Downloading {clean_name} from: {url}")
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "HeavenlyBound-Lemuria/2.0"})
            with urllib.request.urlopen(req) as resp, open(out_path, "wb") as out_f:
                out_f.write(resp.read())
            print(f"[SimReady Fetcher] Successfully saved asset to: {out_path} ({os.path.getsize(out_path)} bytes)")
            return out_path
        except Exception as e:
            print(f"[SimReady Fetcher] Warning: Failed to download {clean_name}: {e}")
            return None


def main():
    parser = argparse.ArgumentParser(description="NVIDIA SimReady 3D Asset Tool for HeavenlyBound")
    parser.add_argument("--create-default-character", action="store_true", help="Generate default character profile")
    parser.add_argument("--bake-animations", action="store_true", help="Bake Dual-Quaternion animation tracks from GLB")
    parser.add_argument("--fetch", type=str, help="Fetch a SimReady asset from Hugging Face dataset")
    parser.add_argument("--source-model", default="dist/assets/models/sentinel_robot.glb", help="Source 3D model asset")
    parser.add_argument("--output", default="assets/models/simready_default_character.json", help="Output file path")
    args = parser.parse_args()

    if args.create_default_character:
        print(f"[SimReady Tool] Synthesizing NVIDIA SimReady Character from: {args.source_model}")
        profile = SimReadyAssetTool.generate_default_character(args.source_model, args.output)
        print(f"[SimReady Tool] Generated SimReady profile at: {args.output}")

    if args.bake_animations:
        anim_output = "assets/models/seraph_avatar_dualquat_anims.json"
        print(f"[SimReady Tool] Baking animations from {args.source_model} to {anim_output}...")
        SimReadyAssetTool.bake_glb_animations_to_dual_quaternions(args.source_model, anim_output, max_fps=30)

    if args.fetch:
        SimReadyAssetTool.fetch_simready_asset(args.fetch)


if __name__ == "__main__":
    main()
