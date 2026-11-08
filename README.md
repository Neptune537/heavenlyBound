# HeavenlyBound: Lemuria V2 + Nautilus 3D
**C&C Tactical Base-Building · Frontlines: Fuel of War Dynamic Sector Pushing · Karman Vortex Battle Royale**

Built purely in **Rust + WebAssembly (`wasm32-unknown-unknown`) + WebGL2/WebGPU** using the **Lemuria V2** and **Nautilus 3D** engine crates. Zero Flutter or Dart code.

---

## Live Deployment
- **Firebase Hosting URL**: `https://heavenlysent-680ac.web.app`

## Play the local web build

On Windows, run `play-local.cmd` from this folder and open
<http://127.0.0.1:8765/>. The launcher requires Python 3 on `PATH` and serves
the existing `dist` bundle on your computer only. Press Ctrl+C to stop it.

Opening `dist/index.html` as a `file://` URL causes browsers to block the
game's WebAssembly, textures, models, and terrain requests. Use the HTTP
address to test local changes, including the Atlantis descent.

---

## Architecture & Engine Capabilities

### 1. `lemuria_engine` (`crates/lemuria_engine`)
- **C&C Tactical + Frontlines: Fuel of War + Battle Royale (`tactical_frontline_br.rs`)**:
  - **5 Linked Frontline Sectors** (`SEC-ALPHA` South HQ → `SEC-BRAVO` Fuel Refinery → `SEC-CHARLIE` Central Hub → `SEC-DELTA` Radar Array → `SEC-ECHO` Northern Citadel) with dynamic frontline boundary (`frontline_boundary_z`), contested capture bars, and reinforcement ticket bleed.
  - **Command & Conquer Base Construction**: Mobile Construction Vehicle (MCV) Yard, Fusion Power Plants, Fuel Refineries, War Factories, Point Defense Cannons (PDC), Obelisks of Radiance, and Orbital Ion Cannon Beacons with live grid MW balance.
  - **Autonomous C&C Fuel Harvesters**: Refinery Rovers automatically shuttle between Fuel Refineries and sector fuel deposits.
  - **Frontlines Drones & Armored Units**: Deployable `JulianAssaultMech` ("Jules" Vance), `HeavyTankPaladin`, `TacticalRocketBattery`, `FrontlineCombatDroneUAV`, `EmpStrikeDrone`, and `MicroGunshipHelo`, plus Orbital Ion Cannon superweapon strikes.
  - **Karman Vortex Battle Royale Storm**: 5-phase collapsing storm perimeter and orbital supply drops.
- **Physics & Acoustics (`physics_audio.rs`)**:
  - Fixed 60Hz deterministic accumulator (`DeterministicPhysicsStepper`).
  - Kinematic Character Controller (`KinematicCharacterController`) & Pacejka Magic Formula 4-wheel raycast vehicle physics (`PacejkaVehicleDynamics`).
  - 32-byte cache-aligned `FlatBvhNode` top-down SAH builder (`FlatBvhBuilder`).
  - Sabine $RT_{60}$ reverberation & HRTF spatial audio (`SirenAcousticEngine`).
- **Rendering & XR (`rendering_xr.rs`)**:
  - 16MB Zero-GC `DoubleBufferedFrameAllocator`.
  - `GpuComputeCullingPipeline` with 6-plane Gribb-Hartmann frustum culling + `HierarchicalZBuffer` (HZB) occlusion pyramid emitting `DrawIndexedIndirectCommand`.
  - `ClusteredForwardPlusGrid` ($16 \times 9 \times 24 = 3,456$ froxels).
  - `GaussianSplattingPass` with 4-pass 8-bit LSD radix depth sorting for 3D Gaussian Splat Totems and fuel crystal clusters.
  - `WgslTemporalUpscaler` with Halton(2, 3) sub-pixel camera jitter.

### 2. `nautilus_world` (`crates/nautilus_world`)
- **64-Bit Geodesic Coordinate Engine**: `Wgs84GeoCoord` to 64-bit `DVec3` ECEF conversion with camera-relative 32-bit GPU origin rebasing (`WorldOriginRebaser`).
- **Planetary DEM Quadtree Streamer (`DemTerrainTileStreamer`)**: Levels 0..18 with automatic 500m ground-lock (`LockedLocalOrigin`) vs. stratospheric floating origin.
- **Atmospheric Scattering (`SpaceshipAscentController`)**: Rayleigh ($\lambda^{-4}$) and Mie optical depth across sea level to 100km Karman orbit.
- **Tactical Route Spline (`TacticalRouteSpline`)**: Catmull-Rom 3D corridor ribbons and Google Maps Turn-by-Turn / Street View handoff URLs.

### 3. `lemuria_leptos_client` (`crates/lemuria_leptos_client`)
- Compiles to `dist/lemuria_leptos_client.wasm` and drives the 3D Cook-Torrance GGX PBR + Gaussian Splat + Nautilus DEM Terrain viewport in `dist/index.html`.
