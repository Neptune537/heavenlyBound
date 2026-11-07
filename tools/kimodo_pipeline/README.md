# Kimodo Motion Diffusion Pipeline for HeavenlyBound (Lemuria V2)

This tooling bridges **NVIDIA Research's Kimodo** (a 282M-parameter kinematic motion diffusion model) into HeavenlyBound's pure-Rust WebAssembly / WebGL2 simulation architecture.

---

## 1. Role in HeavenlyBound Architecture
Per `AGENTS.md`, HeavenlyBound strictly mandates **Zero-Chromium, Zero-Electron, Zero-Flutter, and a 16MB Zero-GC Frame Allocator** in Rust/Wasm.

- **Kimodo is an Offline Authoring Asset Generator**: Kimodo (PyTorch) runs during asset baking / content creation.
- **Runtime Playback is Pure Rust / Wasm**: Output is baked into dual-quaternion animation tracks (`.lemanim.json` or `.glb`), requiring zero neural network inference overhead at runtime (0ms GC pauses, sub-millimeter vertex skinning).

---

## 2. Pipeline Architecture

```
[ Natural Language Motion Prompt ]
         │ (e.g. "Julian Mech heavy assault advance with suppressive fire")
         ▼
[ NVIDIA Kimodo Diffusion Denoiser ]  <-- 282M Transformer (Trajectory + Body)
         │ (SMPL-X / Unitree G1 Kinematic Joint Quaternions)
         ▼
[ tools/kimodo_pipeline/kimodo_to_lemuria.py ]
         │ (Retargets to Lemuria Skeleton Rig, converts to Dual Quaternions)
         ▼
[ Baked Asset: assets/models/julian_mech_kimodo_walk.json ]
         │ (Ingested by Lemuria Arena / dist/index.html)
         ▼
[ WebGL2 / WebGPU Cook-Torrance GGX Viewport ]
```

---

## 3. Running the Converter

Using Python 3.14 (`~/.local/bin/python3.14.exe`):

```powershell
& "C:\Users\blue-\.local\bin\python3.14.exe" tools/kimodo_pipeline/kimodo_to_lemuria.py `
    --prompt "Julian Mech heavy assault advance" `
    --duration 2.5 `
    --target-rig julian_mech `
    --output assets/models/julian_mech_kimodo_walk.json
```

### Supported Target Rigs:
- `julian_mech`: Jules "Seraph" Vance Assault Mech hero unit.
- `store_rep`: 3D Virtual Storefront NPC / Pearl Enclave representative.
- `infantry_hero`: Foot soldiers, tactical harvesters, and pilot models.

---

## 4. Rendering 3D Articulated Character Videos & YouTube Shorts (`render_character_video.py`)

To generate ready-to-upload `.mp4` videos and 9:16 YouTube Shorts with articulated 13-bone moving characters, `edge-tts` neural voiceover, and Siren Radio 432Hz audio:

### Widescreen 16:9 Broadcast Video (`1280x720 @ 30fps`)
```powershell
python tools/kimodo_pipeline/render_character_video.py `
    --prompt "Seraph Vanguard sprinting across Houston Sector 77034 and unleashing an Ignis Katana slash" `
    --title "HEAVENLYBOUND // ARTICULATED SERAPH SQUAD & MECH ASSAULT" `
    --subtitle "Sector 77034 Vanguard advancing toward Downtown Houston!" `
    --duration 6.0 `
    --aspect 16:9 `
    --out dist/assets/seraph_character_showcase.mp4
```

### Vertical 9:16 YouTube Short (`1080x1920 @ 30fps`)
```powershell
python tools/kimodo_pipeline/render_character_video.py `
    --prompt "Julian Assault Mech and Seraph Squad charging with Ignis Katana slash" `
    --aspect 9:16 `
    --duration 6.0 `
    --out dist/assets/seraph_character_short.mp4
```

