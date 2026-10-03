# AGENTS.md — Command & Conquer: Fluoridian Core Architecture Guide

## 1. Project Overview & Mission
**Command & Conquer: Fluoridian Core** (formerly *My Fluorescent Game*) is a high-performance web simulation that combines classic RTS base-building (*Command & Conquer: Generals* & *Beyond All Reason* / Armada) with real-time 3D planetary rendering on a spherical Fluoridian globe, first-person cockpit combat, and real-time military communications.

---

## 2. Core Architectural Pillars

### A. Fluorite Onscreen Layout
- **Design Philosophy**: High-tech sci-fi military command deck. Translucent frosted glassmorphism, crystalline angled cut-corner bevels, and CRT tactical scanlines.
- **Color Palette**: Fluorescent Cyan (`#00E5FF`), Military Emerald (`#00FF9D`), Warning Amber (`#F59E0B`), and Hostile Crimson (`#EF4444`).
- **Telemetry Display**: Live framerate profiler and Vulkan-inspired SPIR-V pipeline status badge (`VULKAN SPIR-V // 60 FPS`).

### B. Fluorescent 3D Planetary Engine (Three.js WebGL / Vulkan-Inspired)
- **Geometry & Sphere Coordinate System**:
  - Global radius: `100.0` units (`GLOBE_RADIUS`), atmospheric ceiling: `124.0` units.
  - World coordinate space (1600 x 1000) converts to 3D spherical coordinates using `worldXYToSphere` and inverse `sphereToWorldXY` via latitude (`phi`) and longitude (`theta`).
  - Unit and structure orientation on the sphere is calculated using surface normal, tangent, and bitangent vectors via `orientOnSphere`.
- **Single-Mount Lifecycle & Zero-Allocation Pooling**:
  - The WebGL renderer and scene mount **once** inside `useEffect(..., [])` and are never destroyed or re-created during state updates.
  - Shared static geometries and materials (`hullGeo`, `turretGeo`, `barrelGeo`, `pGeo`, `fxGeo`) are pre-allocated on initialization.
  - Projectiles (24 meshes) and Visual Effects (16 meshes) utilize persistent object pools, completely preventing garbage-collection pauses and WebGL context loss.

### C. The Cyan Network Planetary Grid
- **Function**: Connects 48 tactical planetary nodes across the Fluoridian theater.
- **Visual Representation**:
  - Real-time holographic data lines rendered with `THREE.LineSegments` and additive blending on the globe, linking the **Command Center**, **Fortified Bunker Network**, **Field Commander**, and **Vanguard-1 Atmospheric Aircraft**.
  - Dynamic buffer management using `setDrawRange` to avoid central vertex artifacts.
- **Telemetry Console (`CyanNetworkMonitor`)**:
  - Displays live node connections, 10.4 Tb/s quantum throughput, 0.18ms latency, and includes the `[OVERCLOCK CYAN NETWORK]` control.

### D. Real-Time Atmospheric Supersonic Aircraft (Vanguard-1)
- **Flight Mechanics**:
  - Delta-wing supersonic jet with fuselage, swept wings, canted twin tail fins, dual glowing fluorescent cyan afterburners, and twin luminous contrail ribbons.
  - Ground silhouette shadow projected on the planetary crust (`GLOBE_RADIUS + 0.3`) inside a dedicated orientation group to eliminate z-fighting and vertical disc slicing.
  - Real-time flight loop updates heading, banking angle (`jet.bank`), speed, and altitude in `gameState.ts`.
- **Directives & Combat**:
  - `triggerJetFlyby()`: Executes low-altitude supersonic flyby over the Commander beacon with sound effects.
  - `triggerAirstrike(targetX, targetY)`: Dives from orbit and executes precision kinetic bomb runs.
  - Visible across all camera modes: Globe RTS, 3D First-Person Cockpit, and internal Bunker View.

### E. 3D Holographic Globe Radar (`HolographicRadarGlobe`)
- **Independent WebGL Context**:
  - Mounts once with `pointerdown`, `pointermove`, `pointerup` pointer capture for smooth 360° orbital rotation by dragging in any direction.
  - Pre-allocated radar blip pools for units, buildings, Commander, and Vanguard-1 plane.
  - Tap-to-jump camera raycasting to immediately transition main viewport to clicked coordinate.

### F. Tactical Team Comms Transceiver (`TeamCommsTransceiver`)
- **Radio Channels**: `CH-1 COMMAND (142.8 MHz)`, `CH-2 AIR WING (156.4 MHz)`, and `CH-3 DEFENSE (174.2 MHz)`.
- **Waveform Visualizer**: Live 18-bar audio frequency visualizer animated via HTML5 Canvas.
- **Team Chatter Feed**: Real-time broadcasts from Vanguard-1, Base Overwatch, and Ironclad Bunker Platoon.

---

## 3. Directory & File Reference

```
/
├─ README.md                          # Public user documentation & game manual
├─ AGENTS.md                          # Internal developer architecture guide
├─ src/
│   ├─ App.tsx                        # Master app orchestrator, simulation loop, keybinds
│   ├─ components/
│   │   ├─ CncGlobeBattlefield.tsx    # Primary 3D WebGL Fluoridian globe playing field
│   │   ├─ HolographicRadarGlobe.tsx  # 3D rotatable mini globe radar console
│   │   ├─ TeamCommsTransceiver.tsx   # Military radio transceiver HUD with audio waveform
│   │   ├─ CyanNetworkMonitor.tsx     # 48-node Cyan Network planetary telemetry console
│   │   ├─ FirstPersonCombatView.tsx  # 3D cockpit & boots-on-the-ground FPS combat mode
│   │   ├─ BunkerInternalView.tsx     # Fortified garrison casemate internal view
│   │   ├─ CncCommandBar.tsx          # Authentic C&C Generals command bar & build queue
│   │   ├─ TopResourceRibbon.tsx      # Resource ribbon, weather, and Cyan Net indicators
│   │   ├─ TacticalCombatLog.tsx      # Combat casualty and structure alert feed
│   │   └─ NarrativeDeckPanel.tsx     # Mission objectives and intel codex
│   ├─ services/
│   │   ├─ gameState.ts               # Core game state engine, AI, ballistics, aircraft loop
│   │   ├─ cncDatabase.ts             # Units & buildings definitions (USA, China, GLA, Armada)
│   │   ├─ globeUtils.ts              # Mathematical 2D-to-3D spherical coordinate conversions
│   │   └─ sound.ts                   # Web Audio API procedural sound synthesizer
│   └─ types/
│       └─ game.ts                    # TypeScript types for entities, powers, and telemetry
```

---

## 4. Key Rules for Future Modifications
1. **Never allocate geometries or materials inside `requestAnimationFrame`**: Always use static shared objects or pre-allocated mesh pools.
2. **Never place mutable state objects directly in `useEffect` dependency arrays of 3D components**: Decouple using mutable `useRef` to maintain uninterrupted 60 FPS rendering.
3. **Always call `setDrawRange` when writing dynamic buffer lines** to prevent lines drawing to origin `(0, 0, 0)`.
4. **Ensure pointer capture is released** in `pointerup`/`pointercancel` handlers on draggable 3D controls.
