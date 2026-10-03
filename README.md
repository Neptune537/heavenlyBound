# Command & Conquer: Fluoridian Core (My Fluorescent Game)

An authentic real-time strategy and tactical combat simulation featuring a **3D spherical planetary battlefield**, **First-Person cockpit combat**, the **Cyan Planetary Network**, and real-time atmospheric aircraft operations.

---

## 🌟 Key Features

### 🌍 3D Spherical Fluoridian Globe Battlefield
- **Spherical Surface Combat**: Command tanks, mechs, infantry, and defense batteries across the curved crust of the planet Fluoridian.
- **Continuous 360° Planetary Rotation**: Click and drag across the planet surface to spin the globe in any direction; scroll the mouse wheel to zoom down onto terrain.
- **Zero-Glitch 60 FPS Engine**: Built on a high-performance Three.js WebGL rendering pipeline inspired by Vulkan SPIR-V hardware acceleration. Features zero-allocation mesh pooling and seamless persistent context lifecycles.

### 🌐 The Cyan Network Tactical Grid
- **Global Quantum Mesh**: Links 48 planetary tactical nodes (Command Center Nexus, Fortified Bunkers, Field Commander Transponder, and the Vanguard-1 Recon Jet) with live glowing holographic data streams.
- **Cyan Network Monitor Console**: Click **`CYAN NET: 48 NODES`** in the top ribbon or on the globe HUD to view live bandwidth metrics (**10.4 Tb/s**), node signal quality, and trigger the **`[OVERCLOCK CYAN NETWORK]`** power boost.

### ✈️ Real-Time Atmospheric Aircraft (Vanguard-1)
- **Real-Time Supersonic Patrol**: A 3D swept delta-wing interceptor (`Vanguard-1`) patrols the planetary skies in real time with banking roll, dual fluorescent cyan afterburners, luminous contrail ribbons, and a dynamic shadow projected onto the planetary crust below.
- **Interactive Directives**:
  - **`[JET FLYBY]`**: Orders Vanguard-1 to execute a low-altitude supersonic pass over your position with jet engine roar.
  - **`[AIRSTRIKE]`**: Directs the jet to dive on enemy coordinates and drop precision kinetic bombs.
- **Cross-Perspective Visibility**: Look up in 3D Cockpit View or peek through Bunker embrasure slits to see Vanguard-1 soaring across the sky overhead.

### 📻 Tactical Team Comms Transceiver
- **Live Radio Chatter**: Real-time broadcasts from **Vanguard-1 (Flight Lead)**, **Base Overwatch (Fluoridian HQ)**, and **Ironclad Bunker Platoon**.
- **18-Bar Audio Spectrum Visualizer**: Animated military frequency meter.
- **Channels**: `CH-1 COMMAND (142.8 MHz)`, `CH-2 AIR WING (156.4 MHz)`, and `CH-3 DEFENSE (174.2 MHz)`.
- **Transmitter Controls**: Broadcast sitrep status pings, airstrikes, or send custom text orders directly over the military radio net with squelch beeps.

### 🧭 3D Holographic Globe Radar
- **360° Rotatable Mini Globe**: Located on the bottom command bar. Drag in any direction to inspect the reverse side of the planet with full pointer capture.
- **Tactical Blips**: Real-time blips for friendly units, enemy armor, base structures, the Commander's beacon, and Vanguard-1.
- **Tap-to-Jump**: Tap or click any sector on the radar to immediately pivot the main camera to those coordinates.

### 🎯 First-Person Cockpit & Bunker Modes
- **Boots on the Ground**: Press **`[E]`** near any vehicle or building to step out on foot with a plasma rifle, board heavy tanks, or garrison fortress casemates.
- **3D Cockpit Combat**: Press **`[V]`** to switch between the Globe RTS field and 3D First-Person View.
- **Standard & Inverted Aiming**: True screen-center reticle with standard FPS pitch (mouse down looks down, mouse up looks up). Press **`[I]`** to toggle between Standard and Inverted Y-axis controls.

---

## 🕹️ Controls & Shortcuts

| Action | Control |
| :--- | :--- |
| **Rotate Main Globe** | Click & Drag with Left Mouse Button on Planet |
| **Rotate Globe Radar** | Click & Drag with Left Mouse Button on Bottom-Left Radar |
| **Zoom Globe Surface** | Mouse Wheel Up / Down |
| **Center on Commander** | `[SPACE]` or `[C]` |
| **Toggle 3D Cockpit / RTS View** | `[V]` |
| **Step Out on Foot / Board / Enter Building** | `[E]` |
| **First-Person Aiming** | Mouse Look (Standard FPS, Pitch reached to ground) |
| **Toggle Inverted Y-Axis** | `[I]` (while in 3D Cockpit View) |
| **Open Cyan Network Console** | Click `CYAN NET: 48 NODES` Button |
| **Open Comms Transceiver** | Click `CYAN NET COMMS` in bottom right |
| **Issue Move / Attack Order** | Right-Click Ground or Enemy Unit |

---

## 🏗️ Architecture & Development

- **Framework**: React 18 SPA + Vite + Tailwind CSS v4
- **3D Rendering**: Three.js r186 (WebGL 2.0 with Vulkan-inspired SPIR-V styling)
- **Audio Synthesis**: Procedural Web Audio API sound generator (no external audio assets required)
- **Icons**: Lucide React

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
