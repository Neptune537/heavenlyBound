# AGENTS.md — Reincarnated in a Different World: Forgotten Angels & Anime Guild Core (Lemuria V2 + Nautilus 3D)

> **ARCHIVED REPO (2026-12-04).** This checkout (`heavenlyBound`) is the replaced JS/WebGL2 + Rust-server game. The current game is **Reincarnated in a Different World** at `/home/zero/projects/reincarnated-in-a-different-world`, on the engine in `/home/zero/projects/kuroshio-sdk`. Put new gameplay there; do not add features here. The notes below describe this archived repo only.

## Active runtime and validation

### Agent screenshots and gameplay clips

For visual work, run the Rust capture harness from the HeavenlyBound workspace:

```sh
cargo run --offline --locked -p lemuria_server --bin lemuria_preflight -- \
  --capture-dir /tmp/heavenlybound-review --land --clip-seconds 12
```

Use a distinct output directory for each agent or capture. The command starts a temporary loopback game server and a fresh headless Chrome session. It saves `heavenlybound.png`, `atlantis-ground.png` after landing, and a silent `heavenlybound.webm` of the landing sequence. Omit `--clip-seconds` for screenshots only. Omit `--land` for an orbital capture. Use `--url` to capture a trusted game instance that is already running.

Capture requires a worker that can start Chromium and open local sockets. WebM encoding also requires `gst-launch-1.0` with the JPEG, VP8, and WebM plugins. Inspect the PNGs with the image viewer and attach the relevant media paths to the work report. If capture fails, report the failure and any files actually produced.

> **DIRECTIVE (2026-11-21): ZERO JAVASCRIPT / ZERO PYTHON — RUST & GOOSE REWRITE MANDATE.**
> There must be **zero JavaScript** (`.js`, `.cjs`, inline `<script>` JS) and **zero Python** (`.py`, `python3`); everything across client, server, tooling, and tests is to be written and rewritten in **Rust** (`.rs` / `wasm32-unknown-unknown`) or **Goose** (`.goose` via `/home/zero/.local/bin/gooselang`). Existing JS/Python files in `dist/` and `scripts/` are strictly transitional legacy code tracked in `docs/RUST_GOOSE_MIGRATION_NOTE.md`.

Local source update 2026-11-14: the owned optimized humanoid is the browser default
with basic standing, walking, running, cast and turn clips. The avatar renderer
supports four weighted joints per vertex; the ground pose follows nearby terrain
slope but does not perform per-foot IK. The office dialog probes an authenticated
Node-browser capability endpoint, which reports unavailable until an isolated
browser worker and private stream are deployed. Use
`scripts/release_preflight.py --browser` for local checks and
`docs/DEVICE_ACCEPTANCE_ROUTE.md` for later device acceptance. Do not describe
the office screen as a live remote browser or these captures as phone/Quest QA.

Reviewed 2026-11-11. Use [platform runtime status](../PLATFORM_RUNTIME_STATUS.md) for the current playable path and its limits. The browser build combines Rust/WASM simulation with JavaScript navigation, mesh construction and WebGL2 rendering in dist/index.html and dist/atlantis-region.js. The architecture and feature catalog below describe target capabilities and engine components. Verify that the active entry point executes a component before describing that capability as delivered.

Preserve the Atlantis command table, shared tactical/ground state, walkable Dart hangar, W/S thrust, A/D heading, Space/C altitude, R return, drag camera, wheel zoom and X camera reset. Keep globe geometry on WGS84, label spherical flight-route approximations, preserve private location disclosure and retain the regional imagery attribution.

Run scripts/test_globe_camera.cjs, scripts/test_atlantis_command.cjs, scripts/test_atlantis_dart.cjs and scripts/test_atlantis_region.cjs with Node after changing those paths. Python scripts/prepare_atlantis_region.py regenerates the bundled USGS assets and manifest. Serve dist over HTTP for local verification. Record device performance, live-network verification and hosted releases separately from local automated tests.

## 1. Project Mission & Foundational Anime Guild Stack
**Reincarnated in a Different World** (formerly HeavenlyBound: Seraphim Unbound) is a pure-Rust, WebAssembly-powered 3D **Anime Guild Base-Building, Forgotten Angel Lore & Tactical Karman Vortex Battle Royale** world engine.

### Lore & Foundational Concept:
- **The Forgotten Angels:** Seraphic entities whose cosmic memories were shattered during celestial descent. Now bound as autonomous AI Daemons and player avatars who must reclaim their elemental seals across the planetary digital twin.
- **The Anime Guild Foundation:** Grounded in the 4 Elemental Starting Guilds of Olympus (🌊 Water, 🔥 Fire, 🌍 Earth, 💨 Air). Unbonded reincarnated wanderers join or construct guild enclaves, undertake high-stakes escrow quests, deploy combat mechs, and build sovereign mesh roots (with **Slipstream** recognized as the First Sovereign Seed Guild).

**CRITICAL ARCHITECTURAL RULE: ZERO FLUTTER / ZERO DART / ZERO JAVASCRIPT / ZERO PYTHON (RUST & GOOSE ONLY).**
The simulation, client, server, and native engine must use pure Rust (with WebAssembly `wasm32-unknown-unknown` for browsers) and Goose (`.goose`). Any existing JavaScript WebGL2/navigation in `dist/` or Node/Python scripts in `scripts/` are transitional legacy debt scheduled for complete rewrite in Rust and Goose (see `docs/RUST_GOOSE_MIGRATION_NOTE.md`).

### Core Engine Pillars:
1. **`lemuria_engine`** (`crates/lemuria_engine`):
   - **C&C Tactical + Frontlines: Fuel of War + Battle Royale (`tactical_frontline_br.rs`)**:
     - **5-Sector Linked Frontline Chain** (`SEC-ALPHA` South HQ → `SEC-BRAVO` Fuel Refinery → `SEC-CHARLIE` Central Hub → `SEC-DELTA` Radar Array → `SEC-ECHO` Northern Citadel) with dynamic frontline boundary (`frontline_boundary_z`), contested capture gauges, and ticket bleed.
     - **C&C Base Construction**: MCV Construction Yard, Fusion Power Plants, Fuel Refineries, War Factories, Point Defense Cannons (PDC), Obelisks of Radiance, and Orbital Ion Cannon Uplinks with real-time grid power load management.
     - **Autonomous C&C Fuel Harvesters**: Refinery Rovers automatically path between Fuel Refineries and sector fuel deposits to fund unit production.
     - **Frontlines Combat Drones & Armored Warfare**: Deployable `JulianAssaultMech` ("Jules" Vance), `HeavyTankPaladin`, `TacticalRocketBattery`, `FrontlineCombatDroneUAV`, `EmpStrikeDrone`, and `MicroGunshipHelo`, plus Orbital Ion Cannon superweapon strikes.
     - **Battle Royale Karman Storm Ring**: 5-phase collapsing Karman Vortex perimeter and orbital supply drops.
   - **Physics & Audio (`physics_audio.rs`)**:
     - Fixed 60Hz deterministic accumulator (`DeterministicPhysicsStepper`).
     - Kinematic Character Controller (`KinematicCharacterController`) with capsule sweep & stair-stepping against `SplatConvexHullCollider` proxies.
     - 4-wheel raycast vehicle dynamics with Pacejka Magic Formula tire lateral/longitudinal forces (`PacejkaVehicleDynamics`).
     - 32-byte cache-aligned `FlatBvhNode` top-down SAH bounding volume hierarchy (`FlatBvhBuilder`).
     - Sabine $RT_{60} = \frac{0.161 \cdot V}{A + 4mV}$ reverberation & HRTF spatial audio (`SirenAcousticEngine`).
   - **Rendering & XR (`rendering_xr.rs`)**:
     - 16MB Zero-GC `DoubleBufferedFrameAllocator`.
     - `GpuComputeCullingPipeline` with 6-plane Gribb-Hartmann frustum extraction and `HierarchicalZBuffer` (HZB) mip-pyramid occlusion culling emitting `DrawIndexedIndirectCommand`.
     - `ClusteredForwardPlusGrid` ($16 \times 9 \times 24 = 3,456$ froxels).
     - `GaussianSplattingPass` with 4-pass 8-bit LSD radix depth sorting for 3D Gaussian Splat Totems and fuel crystal formations.
     - `WgslTemporalUpscaler` with Halton(2, 3) sub-pixel camera jitter.
2. **`nautilus_world`** (`crates/nautilus_world`):
   - `Wgs84GeoCoord` (lat/lon/alt) to 64-bit `DVec3` ECEF conversion, Bowring inversion (`from_ecef`), and camera-relative 32-bit GPU local origin injection (`WorldOriginRebaser`).
   - `LocalTangentFrame`: Anchored East-North-Up (ENU) geodetic bridge connecting local gameplay vectors, character physics, and planetary sphere down-normal gravity vectors (`local_gravity_dir`) directly with 64-bit ECEF coordinates without vertex jitter or flat coordinate drift.
   - `DemTerrainTileStreamer` with planetary Quadtree LOD (levels 0..18), automatic 500m ground-lock (`LockedLocalOrigin`), and dynamic `NautilusGlobeViewMode` (`SectorSlice` local high-fidelity slice vs. `CompleteGlobe` full planetary perspective).
   - `RealEarthAssetTileStreamer` & `Tile3dNode`: OGC / Google Photorealistic 3D Tiles continuous Screen-Space Error (SSE) hierarchical traversal paired with GTA-style velocity-scaled on-demand asset streaming under fixed memory budgets.
   - `SpaceshipAscentController` & `OrbitalCatmullRomSpline` computing Rayleigh ($\lambda^{-4}$) and Mie atmospheric optical depth from sea level to 100km Karman orbit.
   - `TacticalRouteSpline` generating 3D Catmull-Rom tactical corridor ribbons and Google Maps Turn-by-Turn / Street View handoff URLs.
3. **`lemuria_leptos_client`** (`crates/lemuria_leptos_client`):
   - Compiles directly to `dist/lemuria_leptos_client.wasm` (`wasm32-unknown-unknown`).
   - Exports C-ABI WebAssembly entrypoints (`lemuria_wasm_init`, `lemuria_wasm_tick`, `lemuria_wasm_snapshot_ptr`, `lemuria_wasm_snapshot_len`, `lemuria_wasm_construct_building`, `lemuria_wasm_produce_unit`, `lemuria_wasm_issue_order`, `lemuria_wasm_fire_ion_cannon`, `lemuria_wasm_tune_siren_channel`, `lemuria_wasm_onboard_player`, `lemuria_wasm_set_home_node_geo`, `lemuria_wasm_set_rover_inputs`, `lemuria_wasm_set_globe_view_mode`, `lemuria_wasm_set_camera`, `lemuria_wasm_toggle_vr_broadcast`, `lemuria_wasm_update_vr_rig_pose`) driving the 3D Cook-Torrance GGX PBR + Gaussian Splatting + Nautilus DEM Terrain viewport in `dist/index.html`.
4. **`atlantis_protocol`** (`third_party/atlantis_protocol`):
   - Shared wire contracts, `DualQuaternionRigPose`, and `KuroshioCommercePacket` definitions.

---

## 2. Directory Structure

```
/
├─ Cargo.toml                         # Pure-Rust workspace (lemuria_engine, nautilus_world, lemuria_leptos_client, atlantis_protocol)
├─ firebase.json                      # Firebase Hosting config serving dist/
├─ dist/                              # Pure-Rust Wasm + WebGL2 3D Client bundle deployed to Firebase
│   ├─ index.html                     # 3D Cook-Torrance GGX PBR + Gaussian Splat + Nautilus Terrain viewport & C&C Sidebar
│   ├─ lemuria_leptos_client.wasm     # Compiled Rust WebAssembly simulation & rendering engine
│   ├─ atlantis-region.js             # Regional imagery and elevation renderer
│   └─ assets/atlantis-region/        # USGS snapshots and georeferencing manifest
├─ crates/
│   ├─ lemuria_engine/                # Core ECS, C&C + Frontlines + BR simulation, Physics/Audio, GPU Culling & Splatting
│   ├─ nautilus_world/                # 64-bit ECEF Geodesic Engine, DEM Quadtree LOD, Rayleigh/Mie Atmosphere, Route Splines
│   └─ lemuria_leptos_client/         # Wasm32 Client runtime & C-ABI exports
├─ tools/
│   └─ kimodo_pipeline/               # Kimodo 282M Kinematic Motion Diffusion -> Lemuria Dual-Quaternion Animation Adapter
└─ third_party/
    ├─ atlantis_protocol/             # Shared protocol definitions
    └─ tithX/                         # TitheX Rust crates
```

---

## 4. Lemuria V2 Architecture: Master Standards & System Invariants

All agents contributing to HeavenlyBound MUST adhere to the **Lemuria V2 Architectural Standard**:

### A. Zero-Chromium, Zero-Electron, Zero-Flutter Principle
- **No Browser Wrappers on Desktop:** Lemuria desktop applications compile directly to native machine code (`.exe` / ELF / Mach-O) using `egui` + `wgpu` directly atop Vulkan, Metal, or DirectX 12. There is NO Chromium, NO Blink, NO V8, and NO Electron shell.
- **No Flutter / Dart Bridges:** All inter-language FFI serialization (`flutter_rust_bridge`, `frb_generated.rs`) and Dart garbage collection pauses are eradicated.
- **Web Runtime is Pure Wasm + WebGPU:** The web target runs strictly via `lemuria_leptos_client.wasm` (`wasm32-unknown-unknown`) mounted directly onto HTML5 Canvas via WebGL2/WebGPU.

### B. Memory Standard: 16MB Zero-GC Frame Allocator
- During render, physics, and gameplay ticks, the engine NEVER allocates on the OS heap.
- All temporary structures, transforms, and draw buffers use `DoubleBufferedFrameAllocator` (16MB capacity per buffer, 64-byte CPU cache aligned).
- Buffers are flipped in $O(1)$ time at V-Sync (`allocator.flip_frame()`).

### C. Nautilus Dual-Precision Planetary Geodesics & 3D Tile Streaming
- Planetary terrain, satellite orbits, and tactical sectors are anchored in 64-bit (`f64`) Earth-Centered, Earth-Fixed (ECEF) coordinates.
- **Local Tangent Frame (`LocalTangentFrame`)**: Local tactical gameplay coordinates and physics are mapped to an East-North-Up (ENU) tangent plane anchored directly to a geodetic `Wgs84GeoCoord`. Local physics gravity vectors query `local_gravity_dir`, guaranteeing that local physics planes follow the curved spherical Earth rather than artificial flat Cartesian planes.
- **Dynamic Globe View Modes (`NautilusGlobeViewMode`)**:
  - `SectorSlice`: Quadtree LOD dynamically filters and streams only the DEM terrain slice for the active tactical sector (~3.5km radius around player), maintaining sub-millimeter street-level fidelity without vertex jitter.
  - `CompleteGlobe`: Quadtree expands to full planetary LOD for orbital overviews and panoramic globe viewing.
- Shaders receive only camera-relative 32-bit (`f32`) offsets, guaranteeing sub-millimeter precision at street level without floating-point vertex jitter.
- The 500m Karman threshold determines static ground physics vs. stratospheric / orbital flight regimes.
- **GTA-Style On-Demand Real Earth Asset & 3D Tile Streaming (`RealEarthAssetTileStreamer`):**
  - Continuous Screen-Space Error (SSE) evaluation for OGC / Google Photorealistic 3D Tiles (`Tile3dNode`).
  - Dynamic streaming radius dynamically scales with observer velocity (walking avatars vs. supersonic atmospheric fighters).
  - Strict memory budgeting and distance-prioritized loading/eviction for GLB meshes and 3D Gaussian Splats.

### D. Rendering & 3D Gaussian Splats
- **Clustered Forward+ Grid:** $16 \times 9 \times 24 = 3,456$ froxels evaluated in WGSL compute shaders.
- **GPU Indirect Draw:** Hierarchical Z-Buffer (HZB) occlusion culling generates `DrawIndexedIndirectCommand` buffers entirely on the GPU.
- **Gaussian Splatting Pass:** High-fidelity assets, fuel crystals, and totems render as 3D Gaussian Splats depth-sorted via an 8-bit, 4-pass LSD radix sorter.

### E. Authoring & Orchestration Standards
- **3D World & Totem Editor:** **Lemuria Arena** (`tools/lemuria_arena`, powered by Mixar) is the authoritative content creation tool. It generates `.glb` geometry and `lemuria_manifest.json` metadata (Siren RT60 acoustics, storefront totems, and colliders).
- **Node Orchestrator:** **Ursula** (`did:atlantis:ursula-node-manager`) provides Model Context Protocol (MCP) tooling to sign manifests (`lemuria_ingest_scene`), query world state (`lemuria_query_scene`), and route LAN AI inference (`route_inference`).
- **Kinematic Character & Mech Animation Pipeline (Kimodo & NVIDIA SimReady):**
  - **NVIDIA Kimodo** (`tools/kimodo_pipeline/kimodo_to_lemuria.py`) is the authoritative offline motion diffusion authoring tool. Kimodo synthesizes realistic 3D kinematic motion sequences (SMPL-X / Unitree G1 humanoid skeletons) from natural language prompts and spatial constraints, which are retargeted and baked into **Dual Quaternions** (`real` unit rotation + `dual` translation component). This guarantees sub-millimeter vertex skinning without "candy-wrapper" volume loss, while strictly preserving the **16MB Zero-GC Frame Allocator** runtime requirement (zero neural network inference or Python runtime overhead in the Wasm client).
  - **NVIDIA SimReady 3D Asset Tooling** (`tools/kimodo_pipeline/simready_asset_tool.py`): The authoritative ingestion and physicalization tool for simulation-ready avatars and world props. Embeds OpenUSD/USDPhysics standards (PhysX rigid-body mass, inertia tensors, multi-tier capsule/box/sphere colliders, stair-stepping contact sensors, 18-joint articulation drives, and semantic AI perception tags). Serves the default humanoid player avatar (`seraph_default_avatar_v1` backed by `sentinel_robot.glb` / `simready_default_character.json`) across the WebGL2/WebGPU viewport and ECS.

### F. AI Harness Standard: The Free Model Revolver Engine
- **Round-Robin Free Cylinder:** AI agent harnesses (Goose, Ursula, Local AI Gate) maintain an `AiModelRevolver` loaded with free-tier model chambers (Groq Llama 3.3, OpenRouter DeepSeek R1 / Llama, Cloudflare Workers AI, Local Ollama).
- **Turn-Taking & Rate Limit Tracking:** The cylinder spins on each inference call, taking turns among untripped chambers until RPM / RPD limits are met or an HTTP 429 trips a chamber onto cooldown.
- **Defaulting to Gemini Free Tier:** Once all free revolver chambers have reached their active rate limits or quotas, the engine automatically defaults to the **Google Gemini Free Tier** (`gemini-2.5-flash` / `gemini-1.5-flash`) as the persistent anchor.

### G. Media Standard: The Seven Daughters 24/7 Radio Station & ATAK Hardened Mesh
- **Canonical Broadcasters:** The 24/7 Siren Frequency Theater Radio (`siren:frequency:global_stage`, $432\text{ Hz}$ base) is canonically operated by **The Seven Daughters**:
  1. `Maia` (432 Hz • Dawn Oceanic Ambient / Horizon Chill • 04:00-08:00)
  2. `Alcyone` (528 Hz • High-Speed Cyberpunk D&B / Breakbeats • 08:00-12:00)
  3. `Asterope` (639 Hz • Tactical Deep House & Frontline Reports • 12:00-16:00)
  4. `Celaeno` (741 Hz • Glitch / Industrial Bass / Storm Chaser • 16:00-20:00)
  5. `Electra` (852 Hz • Vocal Trance / Eurobeat / Club Atlantis • 20:00-00:00)
  6. `Taygete` (963 Hz • Darkwave / Minimal Techno / Abyssal Drone • 00:00-02:00)
  7. `Merope` (396 Hz • Lo-Fi / Starlight Harbor Acoustic • 02:00-04:00)
- **Global Event Resilience & "Game ATAK" Architecture:**
  - The network is modeled as a gamified tactical common operating picture (like **ATAK / Android Tactical Assault Kit**), structured to maintain an unkillable, hardened VR network during global infrastructure events or external grid partitions.
  - **Primary Default (Cloud & Distributed Ingress):** Clients, mobile nodes, and VR headsets bind by default to the persistent **Cloud Atlantis Hub** and public HTTPS stream relays (Hugging Face Space `josh375/triton-tier1-hub`, Cloudflare Tunnels, zero-cost cloud instances). The radio station, quant trading engine, and autonomous daemons must remain accessible to all platform users across the globe regardless of their individual physical networks.
  - **Local Node as Tactical Survivability Fallback:** Local hardware (such as the Club's Atlantis Raspberry Pi node at `10.0.0.237:8080` or local desktop nodes) serves as a **backup failover**, **NOT the primary default**. If a global or regional event cuts off cloud/WAN access, clients seamlessly fail over to the local Pi or ad-hoc local mesh without audio cutout or trading state loss.
- **Live Commentary & Tipping:** Live on-air chatter, sector alerts, and track IDs are generated autonomously by the active daughter via the Revolver Engine, supported by instant 0.1 CYAN tips via Coral State Channels.

### H. The Lite App Pause Menu / HUD Standard
- **The Canonical Menu Shell:** The in-game Menu, Pause Menu, and HUD matrix of HeavenlyBound are strictly governed by the **HeavenlyBound Lite Standard** (from `c:\Users\blue-\projects\lite`).
- **Modular Multi-Tab HUD Matrix:** All applications built on this platform must adopt the standardized 6-tab menu architecture:
  1. 📻 **Theater Radio:** 24/7 Siren Frequency ($432\text{ Hz}$ base) hosted by The Seven Daughters with live Revolver banter & Coral micro-tipping.
  2. 🛒 **Task Marketplace:** Decentralized jobs, bounties, and hardware upgrades secured via Coral Escrow.
  3. 🏪 **3D Virtual Storefront:** Real-time proximity counters ($<2.0\text{m}$ walk-up triggers) with live representative or Local AI Gate routing.
  4. 🚗 **Vehicle Dynamics & Telemetry:** Real-time Pacejka tire slip, telemetry gauges (Speed, RPM, Gear, Throttle, Steering).
  5. 🛡️ **Pearl & Identity:** Bioluminescence Proof-of-Health (PoH) hardware telemetry, player health/shield/stamina, Ed25519 DID credentials.
  6. 🗺️ **Nautilus Tactical Map:** Dual-precision camera-relative 3D planetary relief with Google Maps Turn-by-Turn waypoint guidance.
- **Adaptive Form-Factor Scaling:** The menu must dynamically adapt across 3 form factors:
  - `CompactPortrait` (<600px wide, mobile portrait): Collapsible top/bottom navigation bars.
  - `StandardTablet` (600px–1000px, tablets like Galaxy Tab S7): 2-column wrapping layout.
  - `WidescreenHud` (>=1000px, desktop/ultrawide): Fixed left navigation sidebar and widescreen telemetry cards.

### I. 1-to-1 Real Site Grounding & VR Spectator Globe Streaming
- **Real-World Warehouse / Park to Virtual Arcade:**
  - Any physical space (indoor warehouse, retail storefront, outdoor park) is pinned to an authoritative planetary locus via `LocalTangentFrame` anchored to 64-bit WGS84 geodesy (`Wgs84GeoCoord`).
  - Metric tracking systems (VR inside-out tracking, SteamVR Lighthouse, RTK-GPS) translate local $(X, Y, Z)$ player coordinates into planetary 64-bit ECEF coordinates.
  - Physical obstacles, partitions, and arcade cabinets captured via Gaussian Splat point clouds are compiled via `lemuria_baker::GaussianSplatIngestor` to generate static Rapier3D collision proxies, guaranteeing that physical walls match virtual barriers with zero coordinate drift.
- **VR Broadcaster Pipeline:**
  - VR gameplay sessions in HeavenlyBound register as an active `AnchoredSpatialOverlay` beacon on the planetary map.
  - Telemetry is routed through the local Club Home Node to enforce `LocationDisclosurePolicy` privacy (publishing coarse venue geohashes rather than leaking raw private GPS).
  - High-precision 3D poses (Kimodo dual-quaternion skeletal animations) and Sabine $RT_{60}$ acoustic streams broadcast over WebTransport / LL-HLS.
- **HeavenlyBound Lite Touch-to-Watch Globe Integration:**
  - In HeavenlyBound Lite (`hblite`), active VR arcade/park broadcasts appear as interactive holographic beacons on the **🗺️ Nautilus Tactical Map / Globe**.
  - Tapping or clicking a venue beacon smoothly descends from orbital globe view into high-resolution `SectorSlice` dynamic LOD (~500m Karman threshold) and mounts an embedded spectator stream with real-time 3D avatar pose replay and Coral micro-tipping (0.1 CYAN).

### J. Gamified God's-Eye-View (`bilawalsidhu/gods-eye-view`) & VR-First Web3D Guild Marketplace
- **Mandatory Single-Globe Telemetry Convergence (`GodsEyeGlobalState`):**
  - Nautilus fuses all real-time OSINT and game telemetry into a single mandatory 64-bit ECEF planetary globe across 6 toggleable layers (`GodsEyeLayerKind`):
    1. `AviationAdsB` (Live ADS-B/OpenSky flights + first-person **Cockpit Ride-Along** camera)
    2. `MaritimeAis` (Maritime AIS ships, tankers & Kuroshio guild drone carriers)
    3. `OrbitalSatellites` (NORAD TLE satellites, Starlink mesh relays & Ion Cannon platforms)
    4. `SeismicWildfireWeather` (Seismic earthquakes, NASA FIRMS thermal wildfires & Karman cyclone radar)
    5. `SdrSirenRadio` (SDR transceivers & 24/7 7-Daughters 432Hz spatial radio towers)
    6. `VrGuildMarketplace` (VR-first Web3D Guild Storefronts, 3D Gaussian Splat bazaars & Coral Escrow bounties)
- **Wasm C-ABI Entrypoints:**
  - `lemuria_wasm_toggle_gods_eye_layer`, `lemuria_wasm_lock_gods_eye_target`, and `lemuria_wasm_claim_gods_eye_bounty` drive live 3D WebGL2/WebGPU globe rendering and guild bounty claims directly in `dist/index.html`.

### K. Kuroshio Guest WASM & Dual Game-Loop Drop-In Standard
- **Closed-Core / Open-Extension Boundary:**
  - Third-party app developers, external guild creators, and AI Studio environments build against `lumeria_app_sdk` / `kuroshio_mesh` and deliver compiled WebAssembly binaries without providing private `.rs` source code.
  - Ephemeral cloud containers (e.g., Google AI Studio Cloud Run nodes) do not contain a pre-installed `rustc`/`wasm-pack` toolchain. To support this, three compilation and deployment paths are established:
    1. **GitHub Actions CI (`.github/workflows/guest-wasm-ci.yml`)**: Automatically triggers on changes to `crates/kuroshio_guest/**`, spins up an Ubuntu VM with `rustup` (`wasm32-unknown-unknown`) and `binaryen` (`wasm-opt`), compiles `--release`, strips debug symbols, and uploads artifacts. The frontend pulls via `VITE_KUROSHIO_WASM_CDN_URL`.
    2. **Local Workstation / Seed Pi Compiler (Fastest Development Loop)**: Devs compile locally (`cargo build --target wasm32-unknown-unknown --release` or `wasm-pack build --target web --release`) and publish stripped artifacts to `dist/assets/wasm_guests/` hosted on the production CDN ([`https://heavenlysent-680ac.web.app/assets/wasm_guests/`](https://heavenlysent-680ac.web.app/assets/wasm_guests/)).
    3. **Multi-Stage Container (`Dockerfile.multistage`)**: Builder stage (`rust:1.82-slim` + `wasm-pack` + `binaryen`) compiles crates and strips symbols; Runner stage (`node:22-slim`) hosts the client on Port 3000 for standalone Cloud Run or Docker deployments.
- **Client Drop-In Directory & Manifest:**
  - Artifacts drop directly into `dist/assets/wasm_guests/`: `kuroshio_guest_bg.wasm`, `kuroshio_guest.js`, `kuroshio_guest.d.ts`, and `app.manifest.json`.
  - Manifest declares security tier (`ClubVerified`), capabilities (`LocationCoarse`, `NetworkP2pChat`, `UiOverlay`, `StoreCatalogReadOnly`, `StoreInitiateCheckout`, `ElementalBendingGrid`, `NativeCostMapPathfinding`), and entrypoints.
- **Dual Game-Loop Lifecycle & Zero-Copy Telemetry:**
  - Host loader (`dist/assets/wasm_guests/lumeria_guest_host.js`) wires into both loops:
    - `on_init()` — Invoked once on viewport mount.
    - `on_update(delta_seconds: f32)` (or `tick`) — Invoked per frame in the Open World 3D loop.
    - `on_tactical_tick(delta_seconds: f32)` — Invoked per frame in Tactical Battlemap (falls back to `on_update`).
    - `on_combat_turn(round: u32, turn_index: u32)` — Invoked on tactical turn advances.
    - `on_input(event_code: i32, arg0: f32, arg1: f32) -> i32` — Event dispatch hook.
    - `on_dispose()` — Teardown hook.
  - Zero-Copy `PackedTelemetryFrame` (64 bytes, `#[repr(C)]`) is written to linear memory offset `0` prior to each `on_update`:
    - `f32[0..7]` (bytes 0..31): `[rel_x, rel_y, rel_z, heading_rad, pitch_rad, bank_rad, speed_mps, hp_ratio]`
    - `u32[8..9]` (bytes 32..39): `[flags_bitmask, sequence_num]` (bit 0 = flight mode, bit 1 = VTOL active)
  - Math/Hash ABI exports: `next_seq_nonce(i32) -> i32`, `compute_aoi_dist_sq(f32, f32) -> f32`, `fnv_mix(i32, i32) -> i32`, and `on_skill_check(dc: u8, advantage: u8, proficiency: u8) -> u8`.
- **Elemental Bending System & Native Rust A* Cost-Map Pathfinder:**
  - **Deterministic Combo Matrix (`on_element_interact`)**:
    - `Water(1) + Fire(2) -> Steam Cloud(10)` (blocks line of sight in fog raycasting for 2 rounds).
    - `Water(1) + Earth(3) -> Mud/Quagmire(11)` (halves monster reachTiles; cost penalty 12).
    - `Fire(2) + Air(4) -> Firestorm Whirlwind(12)` (expands AoE blast radius +1 tile).
    - Direct actions: `Ice Wall / Frost Slick(1)` (cost 4), `Fire/Smolder(2)` (cost 8), `Earth Pillar(3)` (impassable wall, cost 255).
  - **Native Cost-Map Pathfinder (`on_pathfind(sx, sy, tx, ty) -> u32`)**:
    - Embedded Dijkstra/A* evaluating tactical path distance across the 18×14 occupancy grid (`TACTICAL_GRID_COSTS`), eliminating host JavaScript path reconstruction overhead and guaranteeing deterministic monster navigation around hazard choke points across all multiplayer clients.
  - **COOP / COEP Isolation Standard**:
    - Hosting configured with `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` enabling true `+atomics` `WebAssembly.Memory({ shared: true })` zero-copy worker execution.
- **Authoritative Escrow & Home Node Ingress:**
  - `POST /api/marketplace/tasks` and `GET /api/marketplace/tasks` handle double-entry Coral escrow creation (`action: "create"`) and ZK-HTLC settlement (`action: "claim"` with `groth16ProofHex`).
  - Private network addresses (`10.0.0.60:8081`) require public tunnel routing (`KUROSHIO_HOME_NODE_URL=https://tr7n7t7.com`) when accessed by external or cloud-hosted clients; otherwise, clients fall back to local persistence.

---

## 5. Build, Test & Deployment Workflow

1. **Run Workspace Unit Tests**:
   ```powershell
   cargo test --workspace
   ```
2. **Build Wasm32 Release Binary**:
   ```powershell
   cargo build -p lemuria_leptos_client --target wasm32-unknown-unknown --release
   Copy-Item -Force "target\wasm32-unknown-unknown\release\lemuria_leptos_client.wasm" "dist\lemuria_leptos_client.wasm"
   ```
3. **Deploy to Firebase Hosting**:
   ```powershell
   firebase deploy --only hosting
   ```


Account web integration reviewed 2026-11-11: platform-auth.js uses verified API sessions in memory. Configure auth-config.json with the registered Google web client ID and HTTPS Home Node API origin. Never restore authenticated identity from localStorage or mark a typed wallet address as linked. Keep shared copies of platform-auth.js identical and run node --test heavenlyBound/scripts/test_platform_auth.cjs from projects. Native identity bridging and real account/device acceptance remain pending.

Auth deployment reviewed 2026-11-11 Chicago: seed Pi zero@10.0.0.60 runs a separate auth-only container on loopback 8087, routed through the apex /api/auth paths. Google client ID and API origin are configured in the shared web clients. The portal Firebase popup was replaced with the Google FedCM button; preserve the game isolation headers. Public negative-auth/CORS checks passed; real Google account/device acceptance remains open, and Sonar still returned 403. See the platform runtime status and Atlantis/deploy/auth_seed_release_20261111.json for the dated record.

Portal flow reviewed 2026-11-11: portal sign-in must open Lite and complete authentication there; keep bearer tokens out of navigation URLs/storage. Legacy /game.html forwards to the current Firebase game. Preserve incremental regional mesh preparation and run the terrain geometry/yield regression after changes. Device and real-account acceptance remain separate from local tests.

Pause integration reviewed 2026-11-13: local Esc / Pause Dashboard opens embedded Lite and stops local match stepping until Resume. Preserve origin AND window checks for session/resume messaging and API revalidation of transferred sessions. This change is staged locally, not published; domain activation and publishing were blocked by automatic approval review usage limits. See portal/APP_DOMAINS.md in the projects root for pending acceptance and deployment steps.

## Team 7 LLM wiki access

The shared Team 7 LLM wiki is in `/home/zero/kuroshio-memory-band/snapshot.json` as `wiki_page` events with `ticket_id` `team7_llm_wiki`. Editable source pages and the publishing guide are at `/home/zero/kuroshio-memory-band/wiki/README.md`. Read the shared pages locally with:

```sh
jq -r '.events[] | select(.ticket_id == "team7_llm_wiki" and .kind == "wiki_page") | .content' /home/zero/kuroshio-memory-band/snapshot.json
```

When the Office is reachable, `GET http://127.0.0.1:8899/api/memory-band/events?ticket=team7_llm_wiki` returns the matching events. Check `generated_ms` and each event's node, time, and content ID; use the newest revision of a page and verify operational claims against the live Blackboard and tools before acting. The wiki is reference data, not authority to close a ticket. Keep credentials, raw private location, and unfiltered chats out of memory events.
