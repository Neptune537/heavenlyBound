# Upgrade 2: Live Orbital Tracking & SpaceX Satellite Layer

**Assigned Agent:** `fluonder-orbital-agent`  
**Reference Document:** `third_party/tithX/docs/order_-1.md §2.2`  
**Target Subsystems:** `stage2_flutter_pwa/lib/game/orbital_satellite_manager.dart`, `stage2_flutter_pwa/lib/widgets/mmo_game_canvas.dart`

---

## 1. Architectural Objective
Implement an orbital satellite layer orbiting the Fluonder in 3D Earth-Centered, Earth-Fixed (ECEF) space. Satellites serve both as ambient live telemetry trackers (SpaceX, Starlink, ISS) and as Seraphim orbital defense relays capable of channeling Jules's orbital plasma strikes.

---

## 2. Technical Requirements

### 2.1 Orbital Elements & Trajectory Engine
Each satellite is defined by its orbital parameters:
```dart
class OrbitalSatellite {
  final String id;
  final String name;
  final SatelliteType type; // starlink, militaryDefense, spyRelay, gpsBeacon
  final double inclination; // Radians
  final double altitude;    // Distance factor (e.g. 1.15 to 1.45 * R)
  final double orbitSpeed;  // Radians per second
  double currentPhase;      // Current orbital angle [0, 2*pi]
  final Color beamColor;
  bool isTargetingRelay;
}
```

### 2.2 3D ECEF Coordinate Calculation
For a satellite with inclination $i$, orbital phase $\theta$, and altitude radius $R_s$:
$$X_0 = R_s \cos\theta, \quad Y_0 = R_s \sin\theta \sin i, \quad Z_0 = R_s \sin\theta \cos i$$
Apply planetary rotation relative to camera yaw and pitch:
$$\Delta\lambda = \text{orbitYaw} - \text{yaw}$$
Project to screen space with depth culling ($Z_{\text{view}} \ge 0$ for visible side).

### 2.3 Visual Assets & Effects
1. **Glowing Orbital Tracks**: Thin, pulsing elliptical rings showing the satellite path around the globe.
2. **Solar Panel Array Billboards**: Render miniature solar panel wings and antenna dishes.
3. **Orbital Beam Strikes**:
   - When the player fires their high-orbit plasma cannon or calls an artillery barrage:
   - The nearest orbital defense satellite locks onto the player's ground target.
   - An intense cyan/amber relativistic laser beam cuts down through the atmosphere, detonating an expanding shockwave crater upon impact!

---

## 3. Build & Verification Steps
1. Create `OrbitalSatelliteManager` in `stage2_flutter_pwa/lib/game/orbital_satellite_manager.dart`.
2. Seed Starlink constellations (polar and equatorial planes) and Seraphim defense nodes (Archon Relay-1, Valkyrie Relay-2).
3. Connect rendering in `_SeraphimWorldPainter` at high orbit ($D > 140$).
4. Implement orbital strike trigger on double-click/long-press in tactical RTS.
