# HeavenlyBound: Lemuria V2 + Nautilus 3D

> **ARCHIVED (2026-12-04).** The current game is **Reincarnated in a Different World** at `/home/zero/projects/reincarnated-in-a-different-world`, built on the engine in `/home/zero/projects/kuroshio-sdk`. Do not add features here. This repo is kept as a read-only reference and art source (`dist/assets`).

**C&C Tactical Base-Building · Frontlines: Fuel of War Dynamic Sector Pushing · Karman Vortex Battle Royale**

Built with Rust/WebAssembly simulation and a JavaScript/WebGL2 browser renderer using the Lemuria and Nautilus engine crates.

The [platform runtime status](../PLATFORM_RUNTIME_STATUS.md) records the current playable features, controls, tests and outstanding integrations. The engine capability list below describes available components and architecture targets.

---

## Live Deployment
- **Firebase Hosting URL**: `https://heavenlysent-680ac.web.app`

## Play the local web build

On Windows, run `play-local.cmd` from this folder. On Linux or macOS, run
`cargo run -p lemuria_server --bin lemuria_server`. Open <http://127.0.0.1:8765/>.
The Rust server serves the existing `dist` bundle locally. Press Ctrl+C to stop it.

### Kuroshio Fortress

Choose **Land at Kuroshio Fortress** to visit the Team 7 home in the Atlantis sector. The fortress retains its 30 × 32 m floor plan. Its new site uses the bundled 2 km USGS elevation grid and NAIP imagery.

Kuroshio Boardroom serves the fortress scan at `/fortress` and its original controls at `/index.html`. The scan plots fresh in-game positions and reports runtime workload separately. In Studio → Holodeck, enter **Elemental Training Arena** or **Research Department** to load either preview program.

The `lemuria_fortress_scene` crate in Kuroshio Gyre defines the shared building in metres. Boardroom reads it for its cutaway, entrance and meeting-room renders and for the walls on its live presence map. The game bakes the same fixed geometry into its existing renderer. Terrain height, the approach ramp and exterior collision remain in the game. After editing the scene, run this from the Lemuria workspace and add `--check` to verify the checked-in bake:

```sh
cargo run -p lemuria_fortress_scene --bin bake_fortress -- ../../heavenlyBound/dist/index.html
```

Material factors distinguish matte tile and stone, coated workstation panels, bronze trim, translucent glass and emissive strips. Boardroom renders those factors in software. The crate includes a validated WGSL equivalent for future native binding. HeavenlyBound continues to use its existing WebGL material pass.

The local Lemuria server also serves an [elemental ability lab](/ability-lab) that previews combat timing and exports a JSON draft, and an [orbital transfer lab](/orbital-lab) that calculates departure and arrival burns under Earth gravity. These labs leave the live combat rules and Dart controls alone.

On the Atlantis auth service, set `ATLANTIS_FORTRESS_OWNER_DID` to the verified owner's principal DID. Signed-in accounts can read their estate at `GET /api/auth/estate` and name their personal planet with `POST /api/auth/estate/planet` and a JSON `name` field. Renaming keeps the planet ID.

Opening `dist/index.html` as a `file://` URL causes browsers to block the
game's WebAssembly, textures, models, and terrain requests. Use the HTTP
address to test local changes, including the Atlantis descent.

Open <http://127.0.0.1:8765/?venue=atlantis> and choose Land at Atlantis. Walk southeast to the Dart hangar and press E beside the ship. W/S move forward/backward, A/D turn, Space/C change altitude, R returns to the pad, mouse drag orbits the camera, the wheel zooms and X resets the view. Exit with E after touchdown.

The command table in the fortress opens the tactical map with E. Local orders and construction appear in the same ground scene. Regional aerial imagery and elevation snapshots cover roughly 64 km around Atlantis, with three imagery and terrain detail levels. Imagery acquisition dates vary, and 3D city building geometry still needs integration.

Run the four Node checks listed in the runtime status after changing camera, command, Dart or regional terrain behavior. Rebuild regional source assets with python scripts/prepare_atlantis_region.py when needed.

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
