# AGENTS.md — HeavenlyBound: Seraphim Unbound Unified Architecture Guide

## 1. Project Mission & Merged Foundations
**HeavenlyBound: Seraphim Unbound** is a high-performance open-world celestialpunk simulation that merges:
1. **`heavenlyBound` Core**:
   - Celestialpunk Angelic Warrior RPG & Strategic Universe.
   - Protagonist: **Julian "Jules" Vance** ("The Caring Asshole", Aquarius Sun / Pisces Moon).
   - Paladin progression: *Initiate → Squire → Knight → High Knight → Paladin → Celestial Paladin → Archon → Ascendant*.
   - 7 Elemental Houses: *Flame, Storm, Tide, Terra, Gale, Radiance, Shadow*.
   - Wings evolution & Celestial Ascension Overdrive.
   - Stage 1 Tabletop Core ($d20$ Innie Ascent & tactical card deck).
   - Triton's 7 Daughters diplomatic accords and council transmissions.
2. **`fluoderpod`** (`https://github.com/tritonSama/fluoderpod.git`):
   - QKD BB84 quantum rekeying, optical wavelengths (`green532nm`, `infrared1550nm`).
   - ML-KEM-1024 and ML-DSA-87 post-quantum packet tunnels.
   - Phosphor CRT display themes (`cyanP43`, `greenP31`, `amberP20`, `dualP7`, `whiteP4`).
   - Reactive providers for telemetry and mesh networks.
3. **`tithX`** (`https://github.com/tritonSama/tithX.git`):
   - TitheX Economic Engine: $10 (100 TITHE) minimum stake, $1/mo subscription, 10% monthly tithe to planetary defense treasury.
   - Double-entry internal reconciliation ledger (`TitheLedger`).
   - Solana SPL $TITHE (Token-2022) with PDA Staking Vault.
   - Decentralized Autonomous Organization (DAO): 33.33% Staking / 33.33% Platform Activity / 33.34% Community weight with anti-whale quadratic voting ($V = \sqrt{\text{Stake}}$).
   - Nexus Core: DID identity (`did:nexus:`), Ed25519 signatures, Proof-of-History (PoH) slot counter.
4. **`Fluorescent`** (`https://github.com/tritonSama/Fluorescent.git`):
   - GPU-Driven Render Pipeline (`fluoderpod_render`): Nanite-style virtual geometry cluster evaluation & streaming, compute frustum & Hierarchical Z-Buffer (HZB) occlusion culling.
   - Mobile thermal & power profiles (60fps performance, 30fps eco, 15fps power saver).
   - Sabine RT60 ray-traced acoustics reverberation calculation ($RT_{60} = \frac{0.161 \cdot V}{A}$).
   - Rapier3D / aerohydrodynamic wing kinematics.
   - Reticulum mesh bridge P2P packet routing.

---

### 2. Directory Structure & Key Components

```
/
├─ README.md                          # Public user documentation & game manual
├─ AGENTS.md                          # Internal developer architecture guide
├─ Cargo.toml                         # Root Rust workspace (fluorite_core, fluoderpod_render, third_party/tithX/*)
├─ flutter_rust_bridge.yaml           # Flutter Rust Bridge (FRB v2) configuration
├─ fluorite_core/                     # Rust Native Engine (Sparse-Set ECS, Rapier3D, Sabine RT60, Large World Coords)
├─ fluoderpod_render/                 # Rust GPU-Driven Rendering (wgpu/Vulkan HZB occlusion culling, Nanite clusters)
├─ fluoderpod/                        # Dart Package (Riverpod telemetry providers, CRT phosphor themes, QKD)
├─ fluorescent/                       # Fluorescent Flutter Packages
│   └─ packages/
│       ├─ fluorescent_core/          # Engine bridge and shared rendering data
│       ├─ fluorescent_ecs/           # Dart-side ECS mirror and component access
│       ├─ fluorescent_flame/         # Flame game engine bridge
│       ├─ fluorescent_fluorite/      # Native bindings to fluorite_core
│       ├─ fluorescent_metal/         # Apple Metal rendering bridge
│       ├─ fluorescent_vulkan/        # Vulkan rendering bridge
│       └─ fluorescent_webgpu/        # WebGPU canvas and rendering bindings
├─ stage2_flutter_pwa/                # Seraphim Unbound Unified Main Game Client (Flutter PWA, Desktop, Mobile)
│   ├─ lib/                           # Game canvas, martial combat engine, cyber controls, economy
│   └─ pubspec.yaml                   # Flutter dependencies pointing to local packages
├─ third_party/tithX/                 # TitheX Rust Engine (Anchor Solana SPL Token-2022, Nexus execution rail, PoH daemon)
└─ docs/                              # Project documentation & lore
```

---

## 3. Core Architectural Rules for AI Agents

1. **Native Dart & Rust Stack**:
   - The frontend is strictly **Dart / Flutter** (`stage2_flutter_pwa`).
   - The backend and rendering engine are strictly **Rust** (`fluorite_core`, `fluoderpod_render`, `third_party/tithX`).
   - Communication between Dart and Rust is bridged via **`flutter_rust_bridge`** (FRB v2) and direct FFI.
   - Zero TypeScript, React, Blazor, or extraneous prototype clutter.
2. **Unified Game Loop & Simulation**:
   - Simulation state resides in `fluorite_core` (ECS) and is synchronized to the Flutter UI layer using Riverpod providers from `fluoderpod`.
3. **Double-Entry Economic Accounting**:
   - Staking, subscriptions, and planetary treasury calculations adhere to the TitheX protocol ($10 min stake, 10% monthly tithe, quadratic DAO governance $V = \sqrt{\text{Stake}}$).
4. **Celestialpunk Lore Parity**:
   - Adhere strictly to the established lore: Julian "Jules" Vance ("The Caring Asshole", Aquarius Sun / Pisces Moon), Triton's 7 Daughters, 7 Elemental Houses, and the Paladin ascension ladder.
5. **Static Verification**:
   - Verify changes using `dart analyze` in `stage2_flutter_pwa` and `cargo check --workspace` at the root.
6. **Exclusive Engine & Rendering Architecture (Fluoder Standard)**:
   - Only use `fluoder` / `fluoderpod` (Dart state/telemetry) and `fluoderpod_render` (GPU-driven virtual geometry/rendering pipeline) across this project. Do not introduce competing rendering engines, external graphics frameworks, or redundant abstractions.
