#!/usr/bin/env python3
"""
HeavenlyBound & Kuroshio Media Pipeline:
3D Articulated Character Video & YouTube Shorts Renderer (`render_character_video.py`)
=====================================================================================
Bridges `tools/kimodo_pipeline/kimodo_to_lemuria.py` (NVIDIA Kimodo 282M Dual-Quaternion
kinematic motion synthesis) and `vrm_to_lemuria.py` (VRM/GLB character ingestion) directly
into an automated 3D video generator for:
  1. 16:9 Widescreen Episodic Broadcasts (`1280x720 @ 30fps`)
  2. 9:16 Vertical YouTube Shorts (`1080x1920 @ 30fps`)

Adheres strictly to `kuroshio-media-pipeline` guardrails:
  - Renders typography & HUD cards via Pillow (`PIL.ImageDraw`) — zero ffmpeg `drawtext` fontconfig issues.
  - Encodes via `ffmpeg -c:v libx264 -preset ultrafast -crf 24 -pix_fmt yuv420p -r 30`.
  - Synthesizes neural character voiceover via `edge-tts` (or procedural Siren 432Hz harmonic synth fallback).
"""

import argparse
import asyncio
import json
import math
import os
import subprocess
import sys
import tempfile
import wave
import struct
from pathlib import Path
from typing import Dict, List, Tuple, Optional

try:
    from PIL import Image, ImageDraw, ImageFont
except ImportError:
    print("[ERROR] Pillow (PIL) is required. Run: pip install pillow", file=sys.stderr)
    sys.exit(1)

# Import sibling Kimodo Dual-Quaternion adapter
SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))
from kimodo_to_lemuria import KimodoHeavenlyBoundAdapter


# =============================================================================
# 3D SOFT-RASTER & SHADED CAPSULE / BOX ARTICULATED CHARACTER RENDERER
# =============================================================================

def rotate_y(v: Tuple[float, float, float], yaw: float) -> Tuple[float, float, float]:
    c, s = math.cos(yaw), math.sin(yaw)
    return (v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c)


def rotate_x(v: Tuple[float, float, float], pitch: float) -> Tuple[float, float, float]:
    c, s = math.cos(pitch), math.sin(pitch)
    return (v[0], v[1] * c - v[2] * s, v[1] * s + v[2] * c)


def rotate_z(v: Tuple[float, float, float], roll: float) -> Tuple[float, float, float]:
    c, s = math.cos(roll), math.sin(roll)
    return (v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2])


def add_vec(a: Tuple[float, float, float], b: Tuple[float, float, float]) -> Tuple[float, float, float]:
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def project_point(
    pt: Tuple[float, float, float],
    cam_pos: Tuple[float, float, float],
    cam_yaw: float,
    cam_pitch: float,
    width: int,
    height: int,
    fov_scale: float,
) -> Optional[Tuple[float, float, float]]:
    # Translate relative to camera
    dx = pt[0] - cam_pos[0]
    dy = pt[1] - cam_pos[1]
    dz = pt[2] - cam_pos[2]

    # Rotate by inverse camera yaw & pitch
    cy, sy = math.cos(-cam_yaw), math.sin(-cam_yaw)
    rx = dx * cy + dz * sy
    rz = -dx * sy + dz * cy
    ry = dy

    cp, sp = math.cos(-cam_pitch), math.sin(-cam_pitch)
    fy = ry * cp - rz * sp
    fz = ry * sp + rz * cp
    fx = rx

    if fz <= 0.25:
        return None

    sx = (width * 0.5) + (fx / fz) * fov_scale
    sy_scr = (height * 0.5) - (fy / fz) * fov_scale
    return (sx, sy_scr, fz)


def draw_3d_limb_capsule(
    draw: ImageDraw.ImageDraw,
    p0: Tuple[float, float, float],
    p1: Tuple[float, float, float],
    radius_m: float,
    color_rgb: Tuple[int, int, int],
    highlight_rgb: Tuple[int, int, int],
    cam_pos: Tuple[float, float, float],
    cam_yaw: float,
    cam_pitch: float,
    width: int,
    height: int,
    fov_scale: float,
) -> float:
    proj0 = project_point(p0, cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
    proj1 = project_point(p1, cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
    if not proj0 or not proj1:
        return 999.0

    avg_z = 0.5 * (proj0[2] + proj1[2])
    px_radius = max(3, int((radius_m / max(0.5, avg_z)) * fov_scale))

    x0, y0 = proj0[0], proj0[1]
    x1, y1 = proj1[0], proj1[1]

    # Outer dark armor rim
    rim_rgb = (max(0, color_rgb[0] // 3), max(0, color_rgb[1] // 3), max(0, color_rgb[2] // 3))
    draw.line([(x0, y0), (x1, y1)], fill=rim_rgb, width=px_radius * 2 + 4)
    for x, y in [(x0, y0), (x1, y1)]:
        r = px_radius + 2
        draw.ellipse([x - r, y - r, x + r, y + r], fill=rim_rgb)

    # Main PBR metallic body
    draw.line([(x0, y0), (x1, y1)], fill=color_rgb, width=px_radius * 2)
    for x, y in [(x0, y0), (x1, y1)]:
        r = px_radius
        draw.ellipse([x - r, y - r, x + r, y + r], fill=color_rgb)

    # Specular highlight ridge
    hl_w = max(2, px_radius // 2)
    draw.line([(x0 - px_radius * 0.25, y0 - px_radius * 0.25), (x1 - px_radius * 0.25, y1 - px_radius * 0.25)], fill=highlight_rgb, width=hl_w)
    return avg_z


def compute_articulated_character_joints(
    root_pos: Tuple[float, float, float],
    heading_yaw: float,
    speed_mps: float,
    time_sec: float,
    scale: float,
    is_attacking: bool,
    kimodo_dq_frame: Optional[Dict] = None,
) -> Dict[str, Tuple[float, float, float]]:
    """
    Computes the 3D world-space positions of all 13 articulated humanoid/mech joints,
    combining Kimodo Dual-Quaternion spine motion with kinematic limb swing & knee flexion.
    """
    is_moving = speed_mps > 0.25
    is_sprinting = speed_mps > 9.0
    freq_hz = 2.6 if is_attacking else (2.9 if is_sprinting else (1.85 if is_moving else 0.55))
    leg_amp = 0.95 if is_sprinting else (0.62 if is_moving else 0.05)
    arm_amp = 0.88 if is_sprinting else (0.52 if is_moving else 0.08)
    torso_lean = 0.20 if is_sprinting else (0.10 if is_moving else 0.03)
    bob_amp = 0.11 if is_sprinting else (0.06 if is_moving else 0.02)

    phase = time_sec * freq_hz * math.tau
    sin_p = math.sin(phase)
    cos_p = math.cos(phase)

    kimodo_pitch = 0.0
    if kimodo_dq_frame and "real" in kimodo_dq_frame:
        kimodo_pitch = float(kimodo_dq_frame["real"][0]) * 0.15

    pelvis_bob = abs(sin_p) * bob_amp if is_moving else sin_p * bob_amp
    torso_twist = -sin_p * (arm_amp * 0.28)

    def to_world(local_pt: Tuple[float, float, float]) -> Tuple[float, float, float]:
        scaled = (local_pt[0] * scale, local_pt[1] * scale, local_pt[2] * scale)
        rot = rotate_y(scaled, heading_yaw)
        return add_vec(root_pos, rot)

    pelvis = (0.0, 0.95 + pelvis_bob, 0.0)
    chest_offset = rotate_x((0.0, 0.56, 0.0), torso_lean + kimodo_pitch)
    chest = add_vec(pelvis, chest_offset)
    head = add_vec(chest, (0.0, 0.34, 0.03))
    visor_tip = add_vec(head, (0.0, 0.02, 0.16))

    # Shoulders rotated by torso twist
    l_sh_local = rotate_y((-0.34, 0.50, 0.0), torso_twist)
    r_sh_local = rotate_y((0.34, 0.50, 0.0), torso_twist)
    l_shoulder = add_vec(pelvis, rotate_x(l_sh_local, torso_lean))
    r_shoulder = add_vec(pelvis, rotate_x(r_sh_local, torso_lean))

    # Arm swing & combat slash
    l_sh_pitch = -sin_p * arm_amp
    r_sh_pitch = sin_p * arm_amp
    l_el_pitch = -0.35 - max(0.0, sin_p) * arm_amp * 0.55
    r_el_pitch = -0.35 - max(0.0, -sin_p) * arm_amp * 0.55
    weapon_pitch = 0.25

    if is_attacking:
        slash_wave = math.sin(time_sec * 9.5)
        r_sh_pitch = -1.05 + slash_wave * 1.15
        r_el_pitch = -0.30 + slash_wave * 0.45
        weapon_pitch = 0.45 + slash_wave * 0.85

    l_elbow = add_vec(l_shoulder, rotate_x((-0.04, -0.34, 0.0), l_sh_pitch))
    l_hand = add_vec(l_elbow, rotate_x((0.0, -0.32, 0.0), l_sh_pitch + l_el_pitch))

    r_elbow = add_vec(r_shoulder, rotate_x((0.04, -0.34, 0.0), r_sh_pitch))
    r_hand = add_vec(r_elbow, rotate_x((0.0, -0.32, 0.0), r_sh_pitch + r_el_pitch))
    weapon_tip = add_vec(r_hand, rotate_x((0.0, 0.15, 0.95), r_sh_pitch + r_el_pitch + weapon_pitch))

    # Hips, Knees & Ankles
    l_hip = add_vec(pelvis, (-0.16, -0.04, 0.0))
    r_hip = add_vec(pelvis, (0.16, -0.04, 0.0))

    l_hip_pitch = sin_p * leg_amp
    r_hip_pitch = -sin_p * leg_amp
    l_knee_pitch = (max(0.0, -cos_p) * leg_amp * 1.15 + 0.10) if is_moving else 0.04
    r_knee_pitch = (max(0.0, cos_p) * leg_amp * 1.15 + 0.10) if is_moving else 0.04

    l_knee = add_vec(l_hip, rotate_x((0.0, -0.45, 0.0), l_hip_pitch))
    l_ankle = add_vec(l_knee, rotate_x((0.0, -0.45, 0.0), l_hip_pitch + l_knee_pitch))
    l_toe = add_vec(l_ankle, rotate_x((0.0, -0.04, 0.18), l_hip_pitch))

    r_knee = add_vec(r_hip, rotate_x((0.0, -0.45, 0.0), r_hip_pitch))
    r_ankle = add_vec(r_knee, rotate_x((0.0, -0.45, 0.0), r_hip_pitch + r_knee_pitch))
    r_toe = add_vec(r_ankle, rotate_x((0.0, -0.04, 0.18), r_hip_pitch))

    # Seraphic Energy Wings
    l_wing_tip = add_vec(chest, (-0.65, 0.42 + math.sin(time_sec * 3.0) * 0.08, -0.38))
    r_wing_tip = add_vec(chest, (0.65, 0.42 + math.sin(time_sec * 3.0) * 0.08, -0.38))

    raw = {
        "pelvis": pelvis,
        "chest": chest,
        "head": head,
        "visor_tip": visor_tip,
        "l_shoulder": l_shoulder,
        "l_elbow": l_elbow,
        "l_hand": l_hand,
        "r_shoulder": r_shoulder,
        "r_elbow": r_elbow,
        "r_hand": r_hand,
        "weapon_tip": weapon_tip,
        "l_hip": l_hip,
        "l_knee": l_knee,
        "l_ankle": l_ankle,
        "l_toe": l_toe,
        "r_hip": r_hip,
        "r_knee": r_knee,
        "r_ankle": r_ankle,
        "r_toe": r_toe,
        "l_wing_tip": l_wing_tip,
        "r_wing_tip": r_wing_tip,
    }
    return {k: to_world(v) for k, v in raw.items()}


def render_character_in_scene(
    draw: ImageDraw.ImageDraw,
    joints: Dict[str, Tuple[float, float, float]],
    armor_rgb: Tuple[int, int, int],
    visor_rgb: Tuple[int, int, int],
    cam_pos: Tuple[float, float, float],
    cam_yaw: float,
    cam_pitch: float,
    width: int,
    height: int,
    fov_scale: float,
    scale: float = 1.0,
) -> None:
    dark_joint = (38, 48, 64)
    highlight = (
        min(255, armor_rgb[0] + 75),
        min(255, armor_rgb[1] + 75),
        min(255, armor_rgb[2] + 75),
    )
    visor_hi = (255, 255, 240)

    segments = [
        # Seraphic dorsal wing fins
        ("chest", "l_wing_tip", 0.055 * scale, visor_rgb, visor_hi),
        ("chest", "r_wing_tip", 0.055 * scale, visor_rgb, visor_hi),
        # Legs
        ("pelvis", "l_hip", 0.09 * scale, dark_joint, highlight),
        ("pelvis", "r_hip", 0.09 * scale, dark_joint, highlight),
        ("l_hip", "l_knee", 0.105 * scale, armor_rgb, highlight),
        ("l_knee", "l_ankle", 0.088 * scale, dark_joint, highlight),
        ("l_ankle", "l_toe", 0.075 * scale, armor_rgb, highlight),
        ("r_hip", "r_knee", 0.105 * scale, armor_rgb, highlight),
        ("r_knee", "r_ankle", 0.088 * scale, dark_joint, highlight),
        ("r_ankle", "r_toe", 0.075 * scale, armor_rgb, highlight),
        # Torso & Spine
        ("pelvis", "chest", 0.185 * scale, armor_rgb, highlight),
        ("chest", "l_shoulder", 0.11 * scale, armor_rgb, highlight),
        ("chest", "r_shoulder", 0.11 * scale, armor_rgb, highlight),
        # Arms
        ("l_shoulder", "l_elbow", 0.082 * scale, armor_rgb, highlight),
        ("l_elbow", "l_hand", 0.072 * scale, dark_joint, visor_rgb),
        ("r_shoulder", "r_elbow", 0.082 * scale, armor_rgb, highlight),
        ("r_elbow", "r_hand", 0.072 * scale, dark_joint, visor_rgb),
        # Glowing Ignis / Plasma Katana Blade
        ("r_hand", "weapon_tip", 0.042 * scale, visor_rgb, visor_hi),
        # Head & Visor
        ("chest", "head", 0.135 * scale, (225, 235, 248), (255, 255, 255)),
        ("head", "visor_tip", 0.065 * scale, visor_rgb, visor_hi),
    ]

    # Depth-sort segments back-to-front relative to camera
    scored = []
    for k0, k1, rad, col, hi in segments:
        p0, p1 = joints[k0], joints[k1]
        pr0 = project_point(p0, cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
        pr1 = project_point(p1, cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
        if pr0 and pr1:
            z = 0.5 * (pr0[2] + pr1[2])
            scored.append((z, k0, k1, rad, col, hi))

    scored.sort(key=lambda item: item[0], reverse=True)
    for _, k0, k1, rad, col, hi in scored:
        draw_3d_limb_capsule(
            draw,
            joints[k0],
            joints[k1],
            rad,
            col,
            hi,
            cam_pos,
            cam_yaw,
            cam_pitch,
            width,
            height,
            fov_scale,
        )


def generate_fallback_wav(wav_path: Path, duration_sec: float) -> None:
    """Synthesizes a 432Hz + 528Hz Siren Radio ambient harmonic chime soundtrack if edge-tts is offline."""
    sample_rate = 44100
    n_samples = int(duration_sec * sample_rate)
    with wave.open(str(wav_path), "w") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(sample_rate)
        frames = bytearray()
        for i in range(n_samples):
            t = i / sample_rate
            env = min(1.0, t / 0.25) * min(1.0, max(0.0, (duration_sec - t) / 0.4))
            pulse = 0.65 + 0.35 * math.sin(t * math.tau * 2.0)
            sig = (
                0.45 * math.sin(t * math.tau * 432.0)
                + 0.30 * math.sin(t * math.tau * 528.0)
                + 0.20 * math.sin(t * math.tau * 216.0)
            ) * env * pulse
            val = max(-32767, min(32767, int(sig * 12000)))
            frames.extend(struct.pack("<h", val))
        wf.writeframes(frames)


async def synthesize_voiceover_audio(text: str, voice: str, out_audio_path: Path, duration_sec: float) -> Path:
    try:
        import edge_tts
        communicate = edge_tts.Communicate(text, voice, rate="+6%")
        await communicate.save(str(out_audio_path))
        if out_audio_path.exists() and out_audio_path.stat().st_size > 512:
            return out_audio_path
    except Exception as exc:
        print(f"[Audio] edge-tts unavailable ({exc}); generating 432Hz Siren harmonic audio bed.")

    wav_fallback = out_audio_path.with_suffix(".wav")
    generate_fallback_wav(wav_fallback, duration_sec)
    return wav_fallback


def render_video(
    prompt: str,
    subtitle_line: str,
    title_banner: str,
    output_mp4: Path,
    duration_sec: float = 6.0,
    fps: int = 30,
    aspect: str = "16:9",
    voice: str = "en-US-ChristopherNeural",
) -> Path:
    if aspect == "9:16":
        width, height = 1080, 1920
        fov_scale = 1150.0
    else:
        width, height = 1280, 720
        fov_scale = 820.0

    # 1. Generate Kimodo Dual-Quaternion Animation Track
    adapter = KimodoHeavenlyBoundAdapter(target_rig="infantry_hero")
    lemuria_clip = adapter.generate_synthetic_kimodo_clip(prompt=prompt, duration_sec=duration_sec, fps=fps)

    anim_json_path = output_mp4.with_suffix(".lemanim.json")
    output_mp4.parent.mkdir(parents=True, exist_ok=True)
    with open(anim_json_path, "w", encoding="utf-8") as f:
        json.dump(lemuria_clip, f, indent=2)
    print(f"[Kimodo] Exported Dual-Quaternion clip: {anim_json_path}")

    keyframes = lemuria_clip.get("keyframes", [])
    total_frames = int(duration_sec * fps)

    try:
        font_title = ImageFont.truetype("arialbd.ttf", 34 if aspect == "16:9" else 44)
        font_sub = ImageFont.truetype("arialbd.ttf", 26 if aspect == "16:9" else 34)
        font_hud = ImageFont.truetype("consola.ttf", 18 if aspect == "16:9" else 22)
    except Exception:
        font_title = ImageFont.load_default()
        font_sub = ImageFont.load_default()
        font_hud = ImageFont.load_default()

    with tempfile.TemporaryDirectory(prefix="lemuria_vid_") as tmp_dir_str:
        tmp_dir = Path(tmp_dir_str)
        audio_path = tmp_dir / "voiceover.mp3"
        final_audio = asyncio.run(synthesize_voiceover_audio(subtitle_line, voice, audio_path, duration_sec))

        print(f"[Renderer] Rendering {total_frames} articulated 3D character frames ({width}x{height} @ {fps}fps)...")
        for f_idx in range(total_frames):
            t_sec = f_idx / float(fps)
            img = Image.new("RGB", (width, height), (4, 8, 20))
            draw = ImageDraw.Draw(img)

            # Sky & horizon atmospheric gradient bands
            horizon_y = int(height * 0.46)
            for band in range(12):
                y0 = int((band / 12) * horizon_y)
                y1 = int(((band + 1) / 12) * horizon_y)
                c_r = int(4 + band * 1.5)
                c_g = int(10 + band * 4.5)
                c_b = int(26 + band * 7.5)
                draw.rectangle([0, y0, width, y1], fill=(c_r, c_g, c_b))
            draw.rectangle([0, horizon_y, width, height], fill=(7, 15, 28))

            # Camera smoothly orbits the moving squad
            hero_z = t_sec * 4.2
            cam_orbit_angle = math.sin(t_sec * 0.55) * 0.48
            cam_dist = 5.4 if aspect == "16:9" else 6.2
            cam_pos = (
                math.sin(cam_orbit_angle) * cam_dist,
                2.25 + math.sin(t_sec * 1.1) * 0.15,
                hero_z + math.cos(cam_orbit_angle) * cam_dist,
            )
            # Point camera back toward hero (at z = hero_z, facing +Z toward camera)
            cam_yaw = cam_orbit_angle + math.pi
            cam_pitch = -0.14

            # Render 3D Nautilus WGS84 Geodetic Ground Grid (Sector 77034 -> Downtown Corridor)
            grid_min_z = int(hero_z) - 8
            grid_max_z = int(hero_z) + 22
            for gz in range(grid_min_z, grid_max_z, 2):
                p_left = project_point((-14.0, 0.0, float(gz)), cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
                p_right = project_point((14.0, 0.0, float(gz)), cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
                if p_left and p_right:
                    draw.line([(p_left[0], p_left[1]), (p_right[0], p_right[1])], fill=(14, 58, 86), width=2)
            for gx in range(-12, 14, 2):
                p_near = project_point((float(gx), 0.0, float(grid_min_z)), cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
                p_far = project_point((float(gx), 0.0, float(grid_max_z)), cam_pos, cam_yaw, cam_pitch, width, height, fov_scale)
                if p_near and p_far:
                    col = (0, 165, 210) if gx == 0 else (14, 58, 86)
                    draw.line([(p_near[0], p_near[1]), (p_far[0], p_far[1])], fill=col, width=2)

            dq_item = keyframes[f_idx % len(keyframes)].get("bones", {}).get("spine1") if keyframes else None

            # 1. Render Wingman B (Julian Assault Mech — Left Flank)
            mech_joints = compute_articulated_character_joints(
                root_pos=(-2.1, 0.0, hero_z - 1.6),
                heading_yaw=0.08,
                speed_mps=5.5,
                time_sec=t_sec + 0.35,
                scale=1.35,
                is_attacking=(f_idx % 90 > 55),
                kimodo_dq_frame=dq_item,
            )
            render_character_in_scene(
                draw,
                mech_joints,
                armor_rgb=(235, 82, 38),
                visor_rgb=(0, 242, 254),
                cam_pos=cam_pos,
                cam_yaw=cam_yaw,
                cam_pitch=cam_pitch,
                width=width,
                height=height,
                fov_scale=fov_scale,
                scale=1.35,
            )

            # 2. Render Wingman A (Co-Op Squadmate — Right Flank)
            coop_joints = compute_articulated_character_joints(
                root_pos=(2.0, 0.0, hero_z - 1.3),
                heading_yaw=-0.08,
                speed_mps=6.2,
                time_sec=t_sec + 0.7,
                scale=1.05,
                is_attacking=False,
                kimodo_dq_frame=dq_item,
            )
            render_character_in_scene(
                draw,
                coop_joints,
                armor_rgb=(38, 225, 165),
                visor_rgb=(255, 215, 55),
                cam_pos=cam_pos,
                cam_yaw=cam_yaw,
                cam_pitch=cam_pitch,
                width=width,
                height=height,
                fov_scale=fov_scale,
                scale=1.05,
            )

            # 3. Render Primary Hero (Seraph Avatar — Center Lead, Sprinting & Slashing)
            hero_attacking = (t_sec > duration_sec * 0.45 and t_sec < duration_sec * 0.82)
            hero_joints = compute_articulated_character_joints(
                root_pos=(0.0, 0.0, hero_z),
                heading_yaw=0.0,
                speed_mps=9.8,
                time_sec=t_sec,
                scale=1.18,
                is_attacking=hero_attacking,
                kimodo_dq_frame=dq_item,
            )
            render_character_in_scene(
                draw,
                hero_joints,
                armor_rgb=(18, 205, 255),
                visor_rgb=(255, 210, 45),
                cam_pos=cam_pos,
                cam_yaw=cam_yaw,
                cam_pitch=cam_pitch,
                width=width,
                height=height,
                fov_scale=fov_scale,
                scale=1.18,
            )

            # Top Tactical HUD Banner (Pillow pre-rendered typography)
            draw.rectangle([24, 20, width - 24, 108], fill=(6, 16, 34), outline=(0, 242, 254), width=2)
            draw.text((44, 30), title_banner, fill=(0, 242, 254), font=font_title)
            hud_line = (
                f"WGS84 SECTOR 77034 • KIMODO 282M DUAL-QUATERNION SKINNING • "
                f"FRAME {f_idx + 1:03d}/{total_frames:03d} • GAIT: {'SLASH_ATTACK' if hero_attacking else 'SPRINT'}"
            )
            draw.text((44, 74), hud_line, fill=(170, 230, 255), font=font_hud)

            # Bottom Subtitle & Siren Radio Bar
            sub_y0 = height - 120
            draw.rectangle([24, sub_y0, width - 24, height - 24], fill=(6, 14, 28), outline=(255, 195, 40), width=2)
            draw.text((44, sub_y0 + 18), subtitle_line, fill=(255, 245, 215), font=font_sub)
            draw.text(
                (44, sub_y0 + 62),
                "📻 SIREN 432Hz LIVE • KUROSHIO SDK v0.2 • 13-BONE ARTICULATED RIG",
                fill=(56, 255, 176),
                font=font_hud,
            )

            frame_file = tmp_dir / f"frame_{f_idx:04d}.png"
            img.save(frame_file)

        # 4. Encode MP4 via FFmpeg (ultrafast preset, 30fps, yuv420p)
        ffmpeg_cmd = [
            "ffmpeg",
            "-y",
            "-framerate",
            str(fps),
            "-i",
            str(tmp_dir / "frame_%04d.png"),
            "-i",
            str(final_audio),
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-crf",
            "23",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-shortest",
            str(output_mp4),
        ]
        print(f"[FFmpeg] Encoding video -> {output_mp4}")
        subprocess.run(ffmpeg_cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)

    print(f"[SUCCESS] Video rendered: {output_mp4} ({output_mp4.stat().st_size:,} bytes)")
    return output_mp4


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Render 3D Articulated Character Videos & YouTube Shorts using Kimodo Dual-Quaternions."
    )
    parser.add_argument(
        "--prompt",
        type=str,
        default="Seraph Vanguard sprinting across Houston Sector 77034 and unleashing an Ignis Katana slash",
        help="Natural language motion prompt for Kimodo 282M adapter",
    )
    parser.add_argument(
        "--title",
        type=str,
        default="HEAVENLYBOUND // ARTICULATED SERAPH SQUAD & MECH ASSAULT",
        help="Top HUD title banner",
    )
    parser.add_argument(
        "--subtitle",
        type=str,
        default="Sector 77034 Vanguard advancing toward Downtown Houston with real-time Dual-Quaternion skinning!",
        help="Spoken voiceover & bottom subtitle text",
    )
    parser.add_argument(
        "--duration",
        type=float,
        default=5.0,
        help="Video duration in seconds (default: 5.0)",
    )
    parser.add_argument(
        "--aspect",
        choices=["16:9", "9:16"],
        default="16:9",
        help="16:9 widescreen (1280x720) or 9:16 YouTube Short (1080x1920)",
    )
    parser.add_argument(
        "--out",
        type=str,
        default=str(SCRIPT_DIR.parent.parent / "dist" / "assets" / "seraph_character_showcase.mp4"),
        help="Output .mp4 file path",
    )
    args = parser.parse_args()

    render_video(
        prompt=args.prompt,
        subtitle_line=args.subtitle,
        title_banner=args.title,
        output_mp4=Path(args.out),
        duration_sec=args.duration,
        fps=30,
        aspect=args.aspect,
    )


if __name__ == "__main__":
    main()
