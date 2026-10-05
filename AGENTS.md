# AGENTS.md — Command & Conquer: Fluoridian Core Architecture Guide

## 1. Project Overview & Mission
**Command & Conquer: Fluoridian Core** (built with **Fluoderpod** as its architectural foundation) is a high-performance web simulation that combines classic RTS base-building (*Command & Conquer: Generals* & *Beyond All Reason* / Armada) with real-time 3D planetary rendering on a spherical Fluoridian globe, first-person cockpit combat, real-time military communications, and **Continuous Idle / Incremental Base Management**.

---

## 2. Core Architectural Pillars

### A. Fluoderpod Architectural Foundation (`src/fluoderpod/`)
- **Origin & Specification**: Based on [`https://github.com/tritonSama/fluoderpod.git`](https://github.com/tritonSama/fluoderpod.git).
- **Subsystems**:
  1. **`Fluoridian`**:
     - `OpticalWavelength`: `green532nm`, `infrared1550nm`.
     - `QkdState`: QBER, EPR fidelity, CHSH parameter (2.0–2.82), adaptive optics.
     - `PacketTunnel`: Multi-hop post-quantum encapsulation using `ML-KEM-1024` and `ML-DSA-87` tokens.
     - `FluoridianNotifier`: Manages real-time state and triggers `rekey()` for BB84 quantum key distribution.
  2. **`Fluorescent`**:
     - `PhosphorPalette`: `cyanP43`, `greenP31`, `amberP20`, `dualP7`, `whiteP4`.
     - `PhosphorTheme`: Dynamic color tokens and CSS styling.
     - `DecayCurve`: `exponential`, `hyperbolicP7`.
     - `FluorescentScopePainter`: CRT scanlines, phosphor decay conic gradients, and reticle sweeps.
  3. **`Providers`**:
     - Riverpod-inspired reactive providers: `fluoridianProvider`, `fluorescentProvider`, `tacticalMeshProvider`, `gnssTelemetryProvider`.

### B. Continuous Idle & Incremental Base Building Engine
- **Passive Income & Yield Rates**:
  - Automatically generates Credits/sec, Aether Cores/sec, Nanite Alloy/sec, and Generals XP/sec.
- **Incremental Upgrades Matrix**:
  - 8 upgradable technological tiers with exponential scaling:
    1. *Resonance Crystal Siphon* (+Aether/sec)
    2. *Nanite Treasury Synthesizer* (+$ Credits/sec)
    3. *Molecular Alloy Foundry* (+Nanite Alloy/sec)
    4. *Orbital Quantum Supercomputer* (+Generals XP/sec)
    5. *Autonomous Patrol Assembly* (Auto-manufactures combat armor)
    6. *Vulkan Kinetic Accelerator* (Vanguard-1 automated kinetic sweeps & +35% DMG)
    7. *Regenerative Nanite Mesh* (+Passive repair/sec to all structures and units)
    8. *Cyan Network Quantum Overclock* (+Permanent passive multiplier to all income)
- **Continuous Automation Toggles**:
  - `autoHarvest`: Drones continuously siphon crystal deposits.
  - `autoBuildBase`: Automatically constructs power reactors when deficits occur.
  - `autoProduceUnits`: War factories continuously build patrol units.
  - `autoRepair`: Regenerative nanites passively heal buildings and tanks.
  - `autoAirstrike`: Vanguard-1 automatically drops precision kinetic strikes on hostile waves.
- **Prestige / Core Ascension**:
  - Overclocking the core resets sector waves and rewards permanent exponential quantum multipliers (e.g. `x1.75`, `x2.50`, `x3.25`).

### C. Space-Saving UI Discipline
- **Closed by Default**:
  - All tabs, command consoles, team comms transceivers, and management decks default to **CLOSED** to maximize screen space for the 3D planetary battlefield.
  - Quick-toggle controls permit instant expansion when needed.

### D. Multi-Perspective Firing Engine
- **Direct Weapon Triggering**:
  - Vehicle cannon, garrisoned bunker defense laser, or foot commander plasma rifle can be fired at any moment via:
    - Dedicated on-screen `[FIRE WEAPONS]` button
    - Spacebar / Left-click
    - Standard / Inverted FPS crosshair controls
  - Robust auto-fallback targeting ensures firing never fails even if vehicles are unselected.

### E. Fluorescent 3D Planetary Engine (Three.js WebGL / Vulkan-Inspired)
- Global radius: `100.0` units (`GLOBE_RADIUS`), atmospheric ceiling: `124.0` units.
- Single-mount WebGL contexts (`useEffect(..., [])`) with zero garbage-collection allocations.
- Dynamic `setDrawRange` buffer management on the Cyan Network holographic grid.
- Dedicated `planeShadowGroup` with elevated crust offset (`+0.3`) preventing z-fighting.

---

## 3. Directory & File Reference

```
/
├─ README.md                          # Public user documentation & game manual
├─ AGENTS.md                          # Internal developer architecture guide
├─ src/
│   ├─ fluoderpod/                    # Fluoderpod Foundation (Fluoridian + Fluorescent + Providers)
│   │   ├─ fluoridian.ts              # QKD, BB84 rekey, ML-KEM-1024 / ML-DSA-87 packet tunnel
│   │   ├─ fluorescent.ts             # Phosphor palettes (cyanP43, greenP31...), CRT scanlines
│   │   ├─ providers.ts               # Riverpod-inspired reactive providers & telemetry stream
│   │   └─ index.ts                   # Unified package entry point
│   ├─ App.tsx                        # Master app orchestrator, simulation loop, keybinds
│   ├─ components/
│   │   ├─ IdleManagementDeck.tsx     # Continuous Idle & Incremental upgrades management console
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
│   │   ├─ gameState.ts               # Core game state engine, AI, ballistics, aircraft loop, idle economy
│   │   ├─ cncDatabase.ts             # Units & buildings definitions (USA, China, GLA, Armada)
│   │   ├─ globeUtils.ts              # Mathematical 2D-to-3D spherical coordinate conversions
│   │   └─ sound.ts                   # Web Audio API procedural sound synthesizer
│   └─ types/
│       └─ game.ts                    # TypeScript types for entities, powers, and telemetry
```
