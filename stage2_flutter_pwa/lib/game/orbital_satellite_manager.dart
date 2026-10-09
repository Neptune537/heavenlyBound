import 'dart:math' as math;
import 'package:flutter/material.dart';

enum SatelliteType {
  starlinkRelay,
  seraphimDefenseArchon,
  spacexTelemetry,
  quantumQkdBeacon,
}

class OrbitalSatellite {
  final String id;
  final String name;
  final SatelliteType type;
  final double inclination; // Tilt of orbit in radians
  final double altitudeRatio; // Distance multiplier from Earth surface (e.g. 1.18 to 1.35)
  final double orbitSpeed; // Radians per second
  final Color glowColor;
  double phase; // Current orbital angle

  OrbitalSatellite({
    required this.id,
    required this.name,
    required this.type,
    required this.inclination,
    required this.altitudeRatio,
    required this.orbitSpeed,
    required this.glowColor,
    this.phase = 0.0,
  });

  void update(double dt) {
    phase = (phase + orbitSpeed * dt) % (2 * math.pi);
  }

  /// Calculates the 3D position in orbital space before camera yaw/pitch rotation.
  ({double x, double y, double z}) getPosition(double earthRadius) {
    final r = earthRadius * altitudeRatio;
    final cosP = math.cos(phase);
    final sinP = math.sin(phase);

    // Orbit in inclined plane
    final x0 = r * cosP;
    final y0 = r * sinP * math.sin(inclination);
    final z0 = r * sinP * math.cos(inclination);

    return (x: x0, y: y0, z: z0);
  }
}

class OrbitalSatelliteManager {
  final List<OrbitalSatellite> satellites = [
    OrbitalSatellite(
      id: "seraphim-archon-1",
      name: "ARCHON ORBITAL RELAY-I",
      type: SatelliteType.seraphimDefenseArchon,
      inclination: 0.45,
      altitudeRatio: 1.28,
      orbitSpeed: 0.12,
      glowColor: const Color(0xFF00F0FF),
      phase: 0.8,
    ),
    OrbitalSatellite(
      id: "seraphim-valkyrie-2",
      name: "VALKYRIE ION DEFENSE-II",
      type: SatelliteType.seraphimDefenseArchon,
      inclination: -0.65,
      altitudeRatio: 1.32,
      orbitSpeed: -0.09,
      glowColor: const Color(0xFFFF1E38),
      phase: 2.4,
    ),
    OrbitalSatellite(
      id: "starlink-swarm-a",
      name: "STARLINK-V2 SWARM 04",
      type: SatelliteType.starlinkRelay,
      inclination: 0.92,
      altitudeRatio: 1.18,
      orbitSpeed: 0.16,
      glowColor: const Color(0xFF10B981),
      phase: 4.1,
    ),
    OrbitalSatellite(
      id: "spacex-dragon-telemetry",
      name: "SPACEX DRAGON ORBITAL-8",
      type: SatelliteType.spacexTelemetry,
      inclination: 0.52,
      altitudeRatio: 1.22,
      orbitSpeed: 0.14,
      glowColor: const Color(0xFFF59E0B),
      phase: 1.5,
    ),
    OrbitalSatellite(
      id: "quantum-qkd-relay",
      name: "QKD-532nm PHOTONIC RELAY",
      type: SatelliteType.quantumQkdBeacon,
      inclination: 0.15,
      altitudeRatio: 1.36,
      orbitSpeed: 0.08,
      glowColor: const Color(0xFF9D4EDD),
      phase: 5.2,
    ),
  ];

  void update(double dt) {
    for (final sat in satellites) {
      sat.update(dt);
    }
  }
}
