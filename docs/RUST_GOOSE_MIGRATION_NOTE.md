# Rust & Goose Migration Note (Zero JavaScript / Zero Python Mandate)

**Directive Date:** 2026-11-21
**Mandatory Policy:** Zero JavaScript (`.js`, `.cjs`, `.mjs`, inline `<script>` JS) and zero Python (`.py`, `python3`) are permitted across HeavenlyBound, Nautilus, Lemuria, and Atlantis. Every client runtime, server, asset tool, test harness, and edge automation must be written or rewritten exclusively in **Rust** (`.rs`, native binaries, or `wasm32-unknown-unknown` / Leptos / `wgpu` / `web-sys`) or **Goose** (`.goose` executed by `/home/zero/.local/bin/gooselang`).

> **Note:** Existing `.js`, `.cjs`, inline `<script>` blocks, and `.py` scripts currently in the repository are strictly **transitional legacy debt** retained only so the live build keeps running while each component is ported to Rust or Goose. Do not add new JavaScript or Python code anywhere.

---

## Migration Inventory

### 1. Browser 3D Client, Cockpit HUD, Combat & Modular Front-End (Legacy JS → Pure Rust / WASM)
- **Phase 1 Ported to Pure Rust / WASM (`lemuria_engine`, `nautilus_world`, `lemuria_leptos_client` — DONE):**
  - `crates/lemuria_engine/src/dart_flight.rs` (Flying Dart kinematics, polar/circumnavigation navigation, bubble-canopy cockpit geometry + sightline tests, `lemuria_wasm_dart_cockpit_vertex_count`)
  - `crates/lemuria_engine/src/avatar_combat.rs` (Distance LODs `select_avatar_lod_tier`, per-foot terrain IK `compute_avatar_foot_ik`, 4-Club Elemental Combat techniques + stamina/cooldown rules, `lemuria_wasm_select_avatar_lod`)
  - `crates/nautilus_world/src/mesh_cache.rs` (`NAUTMESH` v1 codec + LRU cache, `lemuria_wasm_nautmesh_verify`)
  - `crates/lemuria_leptos_client/src/herdr_office.rs` & `celestial_oracle.rs` (11 fortress stations, 12 patrol landmarks, obstacle-free routing, Seven Daughters personas, LAN guard, d20 synergy, `lemuria_wasm_herdr_station_count`, `lemuria_wasm_oracle_persona_count`)
- **Phase 2 Remaining Transitional WebGL2/DOM Shims (Scheduled for `web-sys` / `wgpu` DOM takeover):**
  - `dist/index.html` (WebGL2 shader/DOM glue calling `lemuria_leptos_client.wasm`)
  - `dist/atlantis-region.js`, `dist/avatar-animation.js`, `dist/celestial-oracle.js`, `dist/club-comms.js`, `dist/device-metrics.js`, `dist/herdr-office.js`, `dist/nautilus-cache.js`, `dist/pause-dashboard.js`, `dist/platform-auth.js`, `dist/sonar-client.js`, `dist/station-radio.js`

### 2. Multiplayer WebSocket World Server & Dev HTTP Server (DONE — Pure Rust)
- **Replaced:** `scripts/world_server.cjs` and `python3 -m http.server` — **RETIRED & DELETED**.
- **Pure Rust Implementation:** `crates/lemuria_server` (`src/lib.rs`, `src/bin/lemuria_server.rs`) serving `dist/` static assets, `/health`, `/presence`, `/ws`, and root WebSocket upgrade with full `HELLO`, `FRAME_UPDATE`, `WORLD_ACTION`, `CHAT_MESSAGE`, and `COMBAT_INTENT` validation/broadcast parity.

### 3. Automated Test Suites (Phase 1 Pure Rust + Goose — Remaining DOM `.cjs` Tests Tracked for Phase 2)
- **Replaced & Retired:** `scripts/test_world_server.cjs` → **DONE** inside `crates/lemuria_server/src/lib.rs` (`cargo test -p lemuria_server`).
- **Ported Core Logic Covered by `cargo test` (`lemuria_engine`, `nautilus_world`, `lemuria_leptos_client`, `atlantis_protocol`):** Dart flight & cockpit sightline tests, LOD/Foot IK/4-club combat tests, `NAUTMESH` codec & LRU tests, Herdr office layout/routing tests, Celestial Oracle tests.
- **Remaining Browser-DOM Harnesses (Phase 2 until `dist/*.js` retired):** `test_atlantis_dart.cjs`, `test_controls_orientation.cjs`, `test_herdr_office.cjs`, `test_nautilus_cache.cjs`, `test_pause_dashboard.cjs`, `test_celestial_oracle.cjs`, `test_avatar_animation.cjs`, `test_glb_geometry.cjs`, `test_globe_camera.cjs`, `test_atlantis_command.cjs`, `test_atlantis_region.cjs`, `test_atlantis_dungeon.cjs`, `test_platform_auth.cjs`.

### 4. Preflight, Headless Chrome CDP Capture & Legacy Injectors (DONE — Pure Rust & Goose)
- **Replaced & Retired (Zero Python in `scripts/` Achieved):** `scripts/release_preflight.py`, `scripts/capture_atlantis_route.py`, `scripts/inject_*.py` (6 files), `scripts/upgrade_webrtc_and_impostors.py`, `scripts/prepare_atlantis_region.py`, `scripts/build_default_humanoid.py`, and `scripts/optimize_owned_humanoid.py` — **ALL RETIRED & DELETED (0 `.py` files remain in `scripts/`)**.
- **Pure Rust & Goose Implementations:**
  - `crates/lemuria_server/src/bin/lemuria_preflight.rs` (`--browser` Chrome CDP WebSocket verification + SHA-256 asset checks + `release-preflight.json`)
  - `crates/lemuria_server/src/bin/prepare_atlantis_region.rs` (`--verify-local` + live USGS NAIP/3DEP Float32 DEM preparation)
  - `crates/lemuria_engine/src/bin/build_seraphim_avatar.rs` (Pure-Rust 22-joint Celestial-Punk Seraphim Guild Wayfarer LOD0/LOD1 GLB builder)
  - `goose/heavenlybound_audit.goose` and `goose/dart_avionics.goose` (`/home/zero/.local/bin/gooselang`)
  - Note: `dist/station-radio.js` has also been switched off dead `:8080` to loopback `/api/radio/live.mp3` and `/api/radio/status` proxied through `lemuria_server` (`crates/lemuria_server/src/lib.rs`).

### 5. Already Pure Rust (Preserve & Extend)
- `Atlantis/crates/home_node/src/sessions.rs` & `src/bin/auth_api.rs` (Node browser session lifecycle & combat/dungeon clear persistence)
- `Atlantis/crates/tide_ledger` & `Atlantis/crates/atlantis_protocol`
- `heavenlyBound` crates: `crates/lemuria_engine`, `crates/nautilus_world`, `crates/lemuria_leptos_client`, `third_party/atlantis_protocol`
