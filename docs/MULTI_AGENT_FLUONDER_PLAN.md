# Multi-Agent Fluonder Architecture & Implementation Plan

This document establishes the official **Multi-Agent Development Plan** for elevating the **Fluonder** (the interactive multi-scale 3D planetary open-world globe and tactical simulation engine) into a full-scale celestialpunk experience as specified in [`third_party/tithX/AGENTS.md`](../third_party/tithX/AGENTS.md) and [`third_party/tithX/docs/order_-1.md`](../third_party/tithX/docs/order_-1.md).

---

## Agent Roles & Ownership Matrix

| Agent Name | Scope & Responsibilities | Core Deliverables |
|---|---|---|
| **`fluonder-tactical-agent`** | Planetary multi-base deployment, C&C logistics routes, and sector combat transitions. | `UPGRADE_1_GLOBAL_THEATER.md`, multi-base state manager, great-circle trade corridors. |
| **`fluonder-orbital-agent`** | 3D ECEF satellite tracking, SpaceX/Starlink constellations, orbital artillery relays. | `UPGRADE_2_ORBITAL_SATELLITES.md`, TLE/Catmull-Rom spline orbital renderer, beam strikes. |
| **`fluonder-astronomy-agent`** | Subsolar point computation, spherical day/night terminator, night city webs, local skybox alignment. | `UPGRADE_3_DAY_NIGHT_ASTRONOMY.md`, solar terminator shader/painter, twilight horizon. |
| **`fluonder-geodata-agent`** | Maps Embed API & Google Maps URLs integration, street view drops, real-world GPS operative sync. | `UPGRADE_4_GEODATA_STREET_VIEW.md`, street view overlays, device geolocation bridge. |
| **`fluonder-economy-agent`** | TitheX ledger integration, node territory yield harvesting, planetary DAO quadratic shield voting. | `UPGRADE_5_TITHEX_TERRITORY_YIELDS.md`, double-entry yield reconciler, DAO voting UI. |

---

## Detailed Upgrade Architecture & Build Instructions

Each upgrade has a dedicated technical build instruction specification located in `docs/fluonder_upgrades/`:

1. [**Upgrade 1: Worldwide Multi-Base Command & Conquer (Global Theater)**](fluonder_upgrades/UPGRADE_1_GLOBAL_THEATER.md)
   - Planetary coordinate anchors for arbitrary lat/lon Forward Operating Bases (FOBs).
   - Click-to-deploy orbital construction pods from high orbit.
   - Great-circle parabolic arcs for inter-continental cargo transports.
   - Dynamic sector zoom without loading screens.

2. [**Upgrade 2: Live Orbital Tracking & SpaceX Satellite Layer**](fluonder_upgrades/UPGRADE_2_ORBITAL_SATELLITES.md)
   - 3D ECEF orbital tracks ($R \times 1.15 \dots R \times 1.50$) around the Fluonder.
   - Starlink/SpaceX constellations with Catmull-Rom smooth interpolation.
   - High-orbit targeting relays for Commander Jules Vance's orbital plasma strikes.
   - Reinforcement drops from orbiting defense stations.

3. [**Upgrade 3: Dynamic Day/Night Terminator & Astronomy Engine**](fluonder_upgrades/UPGRADE_3_DAY_NIGHT_ASTRONOMY.md)
   - Real-world UTC subsolar latitude and longitude calculation.
   - Great-circle solar terminator dividing radiant day from atmospheric shadow.
   - Night-side continent city light matrices and illuminated base shields.
   - First-person FPS celestial horizon azimuth/elevation alignment.

4. [**Upgrade 4: Real-World Geodata & Street View Drops**](fluonder_upgrades/UPGRADE_4_GEODATA_STREET_VIEW.md)
   - Google Maps Embed API 360° Street View drop at $D \le 70$ in real-world cities.
   - Real-world mobile GPS sync spawning the operative at their physical location.
   - Shareable Google Maps URLs with cryptographic beacon pins.

5. [**Upgrade 5: TitheX Geoeconomic Territory Yields**](fluonder_upgrades/UPGRADE_5_TITHEX_TERRITORY_YIELDS.md)
   - Territory control monetization: $TITHE generation per active sector node.
   - Internal double-entry `TitheLedger` reconciliation for automated harvesters.
   - Anti-whale quadratic voting ($V = \sqrt{\text{Stake}}$) on planetary defense shield allocations.
