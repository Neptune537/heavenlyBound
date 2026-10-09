# Upgrade 4: Real-World Geodata & Street View Drops

**Assigned Agent:** `fluonder-geodata-agent`  
**Reference Document:** `third_party/tithX/docs/maps_embed_integration.md`  
**Target Subsystems:** `stage2_flutter_pwa/lib/widgets/street_view_overlay.dart`, `stage2_flutter_pwa/lib/widgets/mmo_game_canvas.dart`

---

## 1. Architectural Objective
Integrate real-world geographic data, Google Maps URLs, and Google Maps Embed API into the Fluonder. When an operative zooms down to ground level in real-world metropolitan areas or designated battle zones, the game drops them into an interactive 360° Street View backdrop behind the 3D Seraphim HUD and weapon view models.

---

## 2. Technical Requirements

### 2.1 Maps Embed Integration (Free, Unlimited Tier)
Per `docs/maps_embed_integration.md`:
- Mode: Street View Panorama (`mode=streetview`).
- Parameters: `location={lat},{lng}&heading={playerFacing}&pitch={fpsPitch}&fov=90`.
- Web Implementation: Rendered using Flutter Web's `HtmlElementView` via `dart:ui_web.platformViewRegistry` embedding an `<iframe>`.
- Mobile/Desktop Implementation: Uses `webview_flutter` or native platform view.

### 2.2 Seamless Transition Gate ($D \le 70$)
- In high-orbit or tactical RTS mode: Pure 3D Canvas / WebGPU rendering.
- When `cameraDistance <= 70` AND the player is within a geocoded city zone:
  - Street View iframe fades in behind the 3D Katana blade and Seraphim HUD reticle.
  - As the player turns with the mouse, `heading` updates dynamically.
  - If entering uncharted wilderness: Falls back seamlessly to procedural heightfield terrain.

### 2.3 Physical GPS Sync
- Mobile/PWA browsers request HTML5 Geolocation API:
  - Spawns the player's Seraphim Commander at their actual real-world location on Earth.
  - Generates shareable cryptographic beacon URLs:
    `https://www.google.com/maps/search/?api=1&query={lat},{lng}`

---

## 3. Build & Verification Steps
1. Create `StreetViewOverlay` widget in `stage2_flutter_pwa/lib/widgets/street_view_overlay.dart`.
2. Connect altitude trigger ($D \le 70$) in `_buildViewportStack`.
3. Test GPS coordinate translation and iframe rendering.
