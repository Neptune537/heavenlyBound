# Command & Conquer: Fluoridian Core (Powered by Fluoderpod)

An authentic real-time strategy and tactical combat simulation featuring a **3D spherical planetary battlefield**, **First-Person cockpit combat**, the **Cyan Planetary Network**, **Continuous Idle & Incremental Base Management**, and real-time atmospheric aircraft operations — built upon the **Fluoderpod** architectural foundation.

---

## 🌟 Key Features

### ⚡ Powered by Fluoderpod (`src/fluoderpod/`)
- Built upon the [Fluoderpod](https://github.com/tritonSama/fluoderpod.git) foundation architecture:
  - **`Fluoridian`**: QKD (Quantum Key Distribution) state monitoring, BB84 protocol rekeying, and post-quantum multi-hop packet tunneling (`ML-KEM-1024` and `ML-DSA-87` tokens).
  - **`Fluorescent`**: Authentic CRT phosphor display palettes (`cyanP43`, `greenP31`, `amberP20`, `dualP7`, `whiteP4`), decay curves (hyperbolic and exponential), and CRT scanlines.
  - **`Providers`**: Reactive state management containers for tactical mesh routing, GNSS telemetry streams, and quantum communications.

### 🏭 Continuous Idle Game & Incremental Management
- **Continuous Resource Ticks**: Generates Credits/sec, Aether Cores/sec, Nanite Alloy/sec, and Generals XP/sec passively in the background.
- **8 Incremental Tech Upgrades**:
  - *Resonance Crystal Siphon*, *Nanite Treasury Synthesizer*, *Molecular Alloy Foundry*, *Orbital Quantum Supercomputer*, *Autonomous Patrol Assembly*, *Vulkan Kinetic Accelerator*, *Regenerative Nanite Mesh*, and *Cyan Network Quantum Overclock*.
- **Continuous Automation Matrix**:
  - Toggle automated crystal harvesting, autonomous reactor construction, continuous unit assembly, regenerative hull repair, and automated Vanguard-1 kinetic airstrike sweeps.
- **Planetary Core Ascension (Prestige)**:
  - Overclock the core to reset sector threat waves and claim permanent exponential income multipliers (`x1.75`, `x2.50`, `x3.25`...) with instant credit and core grants.

### 🗂️ Space-Saving Screen Layout
- **Default Closed to Save Space**: All tabs, command consoles, comms panels, and management decks default to **closed/collapsed**, leaving the entire screen open for the 3D globe.
- Expand the Tactical Console, Idle Deck, or Comms Transceiver with a single tap whenever needed.

### 🎯 Multi-Perspective Weapon Firing
- **Always Armed**: Vehicle cannons, garrisoned bunker lasers, and foot commander plasma rifles can be fired at any moment using:
  - The dedicated on-screen **`[FIRE WEAPONS]`** action button
  - `[SPACE]` key or Left Mouse Button
  - First-person crosshair aiming with standard and inverted pitch controls

### 🌍 3D Spherical Fluoridian Globe Battlefield
- **360° Planetary Rotation**: Click and drag across the planet surface to spin the globe in any direction; scroll the mouse wheel to zoom down onto terrain.
- **Zero-Glitch 60 FPS Engine**: Persistent WebGL contexts with zero per-frame allocations, smooth banking supersonic aircraft flight, and dynamic holographic data lines.

### 🧭 3D Holographic Globe Radar
- Drag in any direction to inspect the reverse side of the planet with full pointer capture. Tap to jump the camera immediately to clicked coordinates.

---

## 🕹️ Controls & Shortcuts

| Action | Control |
| :--- | :--- |
| **Rotate Main Globe** | Click & Drag with Left Mouse Button on Planet |
| **Rotate Globe Radar** | Click & Drag with Left Mouse Button on Mini Globe Radar |
| **Zoom Globe Surface** | Mouse Wheel Up / Down |
| **Fire Weapons** | Click `[FIRE WEAPONS]`, `[SPACE]`, or Left-Click |
| **Center on Commander** | `[SPACE]` or `[C]` |
| **Toggle 3D Cockpit / RTS View** | `[V]` |
| **Step Out on Foot / Board / Enter Building** | `[E]` |
| **First-Person Aiming** | Mouse Look (Standard FPS, Pitch reached to ground) |
| **Toggle Inverted Y-Axis** | `[I]` (while in 3D Cockpit View) |
| **Open Idle / Incremental Deck** | Click `IDLE DECK` Button |
| **Open Cyan Network Console** | Click `CYAN NET: 48 NODES` Button |
| **Open Comms Transceiver** | Click `CYAN NET COMMS` in bottom right |

---

## 🏗️ Development & Verification

```bash
# Install dependencies
npm install

# Start local development server
npm run dev

# Build production bundle
npm run build

# Run TypeScript lint check
npm run lint
```
