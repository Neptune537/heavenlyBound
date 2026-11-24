# Seed Node 01 Registration Desk & Programmable Elemental System Architecture

## 1. Overview & Vision
The **HeavenlyBound / tr7n7nt7.com** platform transitions from a traditional 2D web dashboard into a live, spatial **3D In-World Viewport**. Upon visiting the domain or launching the client, the user is rendered directly at the **Registration Desk of Seed Node 01** (`tr7n7nt7_seednode_01`), situated in the digital twin coordinates of the Lemuria / Nautilus Earth sphere.

---

## 2. Spatial World & Registration Desk Specifications

### Geodetic World Anchor
- **Identifier**: `tr7n7nt7_seednode_01` (Overlay: `overlay_tr7n7nt7_seednode_01`)
- **Planetary Body**: Earth (`earth`, WGS84 ECEF)
- **Geographic Coordinates**: `35.6905° N, 139.6995° E, 55.0m Altitude`
- **Venue Type**: `RetailShowroom` / Spire Sanctuary
- **Acoustic Profile**: `Seed Node Spire Sanctuary (Sabine RT60 0.85s)`
- **Network Shard**: `LocalClubNode (60 Hz)` with automatic pub/sub proximity audio and storefront activation.

### Diegetic Viewport Architecture
1. **3D High-Altitude Spire Canvas (`#seednode-world-canvas`)**:
   - High-altitude curved glass window revealing Earth's planetary horizon and procedural Rayleigh/Mie atmospheric glow.
   - Foreground obsidian & tungsten Registration Counter with `#00f0ff` neon bus conduits.
   - Central holographic emitter projecting a rotating Seraph Sigil (`☫`), energy rings, and live pilgrim telemetry.
2. **Camera Controls & Focus Modes**:
   - **Desk View**: Default 1st/3rd person perspective aligned across the holographic counter.
   - **Free Orbit**: Draggable rotation and pitch pivoting around the desk terminal.
   - **Holo-Slate Focus (`🪟 HOLO: SLATES / HOLO: MIN`)**: Collapses 2D UI panels into dockable floating holographic slates, granting full visual clarity into the 3D spire hall.

---

## 3. Autoplay Audio & Soundscape Engine

Modern web browsers enforce strict autoplay restrictions (`NotAllowedError`) blocking unsolicited audio playback. HeavenlyBound solves this via a dual-engine architecture:

1. **World Embark Gesture Unlock**:
   - Displays a lightweight, atmospheric entrance modal: `[ ✦ EMBARK AT REGISTRATION DESK ✦ ]`.
   - The very first user click/touch dismisses the overlay, marks session status, unlocks the Web Audio `AudioContext`, and begins music playback without audio glitching.
2. **Music Playback Engine**:
   - **Primary OST Stream**: Plays `assets/audio/seednode_ambient.mp3` (Guardians Creed Spiritual Rap OST, 6.9MB) via HTML5 `<audio id="seednode-bgm-track">`.
   - **Web Audio Cyber-Choir Synth Fallback**: If external audio streams are blocked or offline, `TacticalAudioEngine.startProceduralDrone()` generates an evolving 4-voice D-minor ambient chord (D2, A2, F3, C4) with active LFO detune modulation and low-pass resonant filtering ($420\text{ Hz}$).

---

## 4. Programmable Elemental Skills & Prompt Engine

Skills are programmable archetypes designed by players or synthesized through the Gemini Celestial Oracle.

### Elemental Matrix & Affinities
| Element | Visual Tint | Primary Role | In-Game Mechanics |
| :--- | :--- | :--- | :--- |
| **Fire (Solar)** | `#ff5500` | Burst / ICE Penetration | Thermal shockwaves; melts firewall ICE; high breach penetration. |
| **Water (Aether)** | `#00b4d8` | Aether / Resonance | Harmonic standing waves; restores pilgrim integrity; dampens shocks. |
| **Earth (Titan)** | `#10b981` | Anchor / Bastion | Solidifies bedrock regolith; kinetic tungsten armor; prevents decay. |
| **Air (Void)** | `#a855f7` | Phase / Evasion | Splits quantum state into superposition; slips past firewall ICE. |
| **Aether (Cosmic)** | `#facc15` | Miracle / Transmutation | Solfeggio $528\text{ Hz}$ tone; purges corruption; transmutes shards. |

### Natural Language Prompt Compiler
The compiler evaluates user/AI prompts dynamically:
```javascript
// Example Prompt:
"Synthesize an advanced solar flare named 'Solar Supernova Burst' that disintegrates barrier ICE, granting +30% critical breach penetration."
```
1. **Keyword Analysis**: Extracts names in quotes, checks for intensity words (`overclock`, `supernova`, `barrier`, `disintegrate`), and computes scaled numeric impacts (`impactNum: 45..100`).
2. **Rank Tier Calculation**: Ranks skills automatically from `RANK I` to `RANK VI` based on power yield.
3. **Gameplay Hooks**:
   - Active spells dynamically channel numeric bonuses into d20 breach rolls:
     $$\text{Breach Bonus} = \left\lfloor \frac{\text{impactNum}}{25} \right\rfloor$$
   - Generates real-time tactical shockwave particle VFX and element-specific synthesizers at the Registration Desk.
4. **Grimoire Persistence**: Compiled spells are saved to `localStorage` (`seraphim_saved_grimoire`) and survive reloads.
5. **AI Oracle Integration**: Connects to `http://127.0.0.1:8084/v1/chat/completions` (or uses an autonomous procedural generator fallback) to generate complete JSON-formatted skill archetypes.
