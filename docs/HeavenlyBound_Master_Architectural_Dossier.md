# HeavenlyBound: Lemuria V2 + Nautilus 3D Master Architectural Synthesis & Strategic Execution Dossier

*Generated & Refined by Ursula (DID: `did:atlantis:ursula-node-manager`)*
*Timestamp: 2026-10-21T01:21:00Z*

---

## 1. Executive Summary & Core Mission
**HeavenlyBound: Seraphim Unbound (Lemuria V2 + Nautilus 3D Edition)** is an uncompromised, pure-Rust WebAssembly (`wasm32-unknown-unknown`) 3D planetary simulation running over WebGL2/WebGPU. 

### Architecture Invariants
- **ZERO FLUTTER / ZERO DART**: All legacy Flutter UI, bridge layers, and Dart runtimes have been completely and permanently removed.
- **Pure-Rust Full-Stack Wasm**: The client compiles directly to `dist/lemuria_leptos_client.wasm` driven by Leptos and raw WebAssembly C-ABI runtime entrypoints (`lemuria_wasm_init`, `lemuria_wasm_tick`, `lemuria_wasm_snapshot_ptr`, `lemuria_wasm_snapshot_len`, `lemuria_wasm_construct_building`, `lemuria_wasm_produce_unit`, `lemuria_wasm_issue_order`, `lemuria_wasm_fire_ion_cannon`, `lemuria_wasm_tune_siren_channel`, `lemuria_wasm_onboard_player`).
- **Live Deployment**: Hosted live on Firebase Hosting at `https://heavenlysent-680ac.web.app`.

---

## 2. Core Engine Pillars & Technical Specifications

### Pillar I: `lemuria_engine` (Core ECS, Simulation & Acoustics)
1. **Zero-GC Frame Allocator (`DoubleBufferedFrameAllocator`)**:
   - 16MB double-buffered linear frame memory buffer with 64-byte CPU cache alignment.
   - O(1) buffer flip (`flip_frame`) synchronized with V-Sync (`xrEndFrame` / `wgpu::Surface::present`), eliminating mid-match GC pauses and runtime heap fragmentation.
2. **5-Sector Dynamic Frontline Chain (`tactical_frontline_br.rs`)**:
   - Frontline pushes across 5 sequentially linked territorial hubs:
     `SEC-ALPHA` (South HQ) <-> `SEC-BRAVO` (Fuel Refinery) <-> `SEC-CHARLIE` (Central Hub) <-> `SEC-DELTA` (Radar Array) <-> `SEC-ECHO` (Northern Citadel).
   - Real-time `frontline_boundary_z` calculations, contested capture radius gauges, and progressive reinforcement ticket bleed.
3. **Command & Conquer Tactical Base Construction**:
   - Mobile Construction Vehicle (MCV) deploy, Fusion Power Plants (live grid MW surplus/deficit monitoring), Refineries, War Factories, Point Defense Cannons (PDC), Obelisks of Radiance, and Orbital Ion Cannon Uplink Beacons.
   - Autonomous Refinery Rovers path between active Fuel Refineries and sector crystal deposits.
4. **Frontlines Armored Warfare & Drone Units**:
   - Deployable Julian Assault Mech (`JulianAssaultMech` "Jules" Vance), Heavy Paladin Tanks, Tactical Rocket Batteries, Frontline Combat Drone UAVs, EMP Strike Drones, and Micro-Gunship Helos.
   - Collapsing 5-phase Karman Vortex Battle Royale storm perimeter forcing high-stakes central engagements.
5. **Physics & Acoustics (`physics_audio.rs`)**:
   - 60Hz fixed deterministic accumulator (`DeterministicPhysicsStepper`) with Kinematic Character Controller (`KinematicCharacterController`).
   - 4-wheel Pacejka Magic Formula tire dynamics (`PacejkaVehicleDynamics`).
   - 32-byte cache-aligned `FlatBvhNode` spatial hierarchy with top-down SAH partitioning.
   - Sabine RT60 reverberation acoustic modeling ($RT_{60} = \frac{0.161 \cdot V}{A + 4mV}$) and spatial binaural HRTF decoding.
6. **Rendering & 3D Gaussian Splats (`rendering_xr.rs`)**:
   - Clustered Forward+ Froxel Grid ($16 \times 9 \times 24 = 3,456$ froxels).
   - Hierarchical Z-Buffer (HZB) occlusion mip-pyramid with indirect GPU compute draw calls.
   - 4-pass 8-bit LSD radix depth sorting for interactive 3D Gaussian Splat product totems and fuel crystals.

### Pillar II: `nautilus_world` (64-bit Planetary Geodesic Engine)
1. **Dual-Precision Coordinate Pipeline**:
   - Converts WGS84 Geodetic coordinates (lat/lon/alt) to 64-bit `DVec3` Earth-Centered, Earth-Fixed (ECEF) coordinates.
   - Injects camera-relative 32-bit (`f32`) local origins directly at the GPU uniform buffer boundary, eliminating vertex jitter across planetary scales.
2. **Planetary DEM Terrain Streamer**:
   - Quadtree LOD levels 0 through 18 with automatic 500m ground altitude locking (`LockedLocalOrigin`) transitioning to floating orbital camera origins.
3. **Atmospheric Physics & Transitions**:
   - Rayleigh ($\lambda^{-4}$) and Mie optical depth scattering smoothly transitioning from sea level up to 100km Karman orbit.
4. **Geospatial Route Splines**:
   - 3D Catmull-Rom tactical corridor ribbons with automatic generation of free Google Maps Turn-by-Turn Directions and Street View inspection embeds.

### Pillar III: `lemuria_leptos_client` (Full-Stack WebAssembly UI)
- Powers `<canvas id="nautilus-viewport">` with WebGPU / WebGL2 rendering.
- Integrates Google Identity Services and Apple ID ("Sign in with Apple") OIDC alignment bound deterministically to Pearl Enclave DIDs (`did:atlantis:`) and optional self-custody Solana wallets.
- Virtual Storefront counter proximity routing (< 2.0m) with handoff to LAN AI workers or live human staff via WebRTC.

---

## 3. Operational Integration with Ursula & Kuroshio Gyre
- **Tier 2 Node Manager Coordination**: Ursula monitors Proof-of-Health (PoH) hardware metrics and LAN AI worker status.
- **Coral Escrow Settlement**: Marketplace tasks and computing shaders are locked via Coral Escrow and committed to the OpenRaft consensus log.
- **Continuous Knowledge Ingestion**: This synthesized architectural dossier serves as the grounded master source for NotebookLM, ensuring all AI agents within the Kuroshio ecosystem operate from identical technical foundations.

---
### 🔏 Cryptographic Provenance
- **Envelope ID**: `550e8400-e29b-41d4-a716-446655440000`
- **Signed By**: `did:atlantis:ursula-node-manager`
- **Status**: Verified Authentic
