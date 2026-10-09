# Upgrade 1: Worldwide Multi-Base Command & Conquer (Global Theater)

**Assigned Agent:** `fluonder-tactical-agent`  
**Target Subsystems:** `stage2_flutter_pwa/lib/game/team_world_state.dart`, `stage2_flutter_pwa/lib/widgets/mmo_game_canvas.dart`

---

## 1. Architectural Objective
Transform the Fluonder from a single localized sector into a worldwide Command & Conquer theater where players can deploy Forward Operating Bases (FOBs) across any continental or oceanic sector on Earth, establish automated inter-base trade corridors, and seamlessly jump tactical control between sectors without loading pauses.

---

## 2. Technical Requirements

### 2.1 Multi-Base Data Model
Expand `TeamWorldManager` to support multiple `ForwardOperatingBase` nodes:
```dart
class ForwardOperatingBase {
  final String id;
  final String name;
  final double latitude;   // Degrees [-90.0, +90.0]
  final double longitude;  // Degrees [-180.0, +180.0]
  final BaseTier tier;     // outpost, citadel, fortress
  final List<CitadelStructure> structures;
  final List<ArmyUnit> garrison;
  double health;
  double shieldEnergy;
  bool isPrimary;
}
```

### 2.2 Click-to-Deploy from High Orbit ($D > 220$)
- In high-orbit globe mode, clicking anywhere on the visible hemisphere of the Fluonder:
  1. Raycasts the click coordinates `(screenX, screenY)` into spherical lat/lon coordinates:
     $$dLon = \text{atan2}(x, z), \quad Lat = \text{asin}(y / R)$$
  2. If within valid sector boundaries, opens the **"DEPLOY ORBITAL CONSTRUCTION POD"** tactical modal.
  3. Spawns an orbital drop pod animation dropping from orbit down to that coordinate.
  4. Smoothly interpolates camera `_targetYaw`, `_targetPitch`, and zooms `_cameraDistance` down from $300.0 \to 120.0$ directly onto the newly established base.

### 2.3 Great-Circle Parabolic Cargo Corridors
- Between any two active bases $A(\lambda_1, \phi_1)$ and $B(\lambda_2, \phi_2)$:
  - Calculate great-circle spherical intermediate points via SLERP:
    $$P(t) = \frac{\sin((1-t)\theta)}{\sin\theta} A + \frac{\sin(t\theta)}{\sin\theta} B$$
  - Add an altitude arc parabolic curve:
    $$R(t) = R_0 + 4 \cdot h_{\max} \cdot t(1-t)$$
  - Render animated pulse drones flying along the route delivering titanium, energy, and Tiberium between refineries.

---

## 3. Build & Verification Steps
1. Add `ForwardOperatingBase` collection into `TeamWorldManager`.
2. Connect `onTapDown` in `mmo_game_canvas.dart` when `cameraDistance > 220` to raycast coordinates into spherical lat/lon.
3. Test deployment of bases in Europe, North America, and Asia.
4. Verify smooth camera swoop from High Orbit ($D=280$) directly down to tactical RTS ($D=110$) centering the selected base.
