import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../core/constants/app_constants.dart';

/// 3D Vector Math, Polygon Meshes, Dynamic Lighting & PBR Shading Pipeline
/// Enables true real-time 3D modeling and rendering in Flutter without static images.

class Vertex3D {
  double x;
  double y;
  double z;
  double u;
  double v;

  Vertex3D(this.x, this.y, this.z, [this.u = 0.0, this.v = 0.0]);

  Vertex3D copy() => Vertex3D(x, y, z, u, v);

  Vertex3D add(Vertex3D o) => Vertex3D(x + o.x, y + o.y, z + o.z);
  Vertex3D sub(Vertex3D o) => Vertex3D(x - o.x, y - o.y, z - o.z);
  Vertex3D scale(double s) => Vertex3D(x * s, y * s, z * s);

  double dot(Vertex3D o) => x * o.x + y * o.y + z * o.z;

  Vertex3D cross(Vertex3D o) => Vertex3D(
        y * o.z - z * o.y,
        z * o.x - x * o.z,
        x * o.y - y * o.x,
      );

  double length() => math.sqrt(x * x + y * y + z * z);

  Vertex3D normalize() {
    final len = length();
    if (len < 0.00001) return Vertex3D(0, 1, 0);
    return Vertex3D(x / len, y / len, z / len);
  }
}

class Polygon3D {
  final List<Vertex3D> vertices;
  final Color baseColor;
  final Color? emissiveColor;
  final double metallic;
  final double roughness;
  final bool isDoubleSided;
  final bool isWireframe;

  Vertex3D? normal;
  double depth = 0.0;

  Polygon3D({
    required this.vertices,
    required this.baseColor,
    this.emissiveColor,
    this.metallic = 0.4,
    this.roughness = 0.5,
    this.isDoubleSided = false,
    this.isWireframe = false,
  }) {
    computeNormal();
  }

  void computeNormal() {
    if (vertices.length < 3) return;
    final v0 = vertices[0];
    final v1 = vertices[1];
    final v2 = vertices[2];
    final e1 = v1.sub(v0);
    final e2 = v2.sub(v0);
    normal = e1.cross(e2).normalize();
  }
}

class Mesh3D {
  final String name;
  final List<Polygon3D> polygons;
  Vertex3D position;
  Vertex3D rotation; // Euler angles in radians (pitch, yaw, roll)
  Vertex3D scale;

  Mesh3D({
    required this.name,
    required this.polygons,
    Vertex3D? position,
    Vertex3D? rotation,
    Vertex3D? scale,
  })  : position = position ?? Vertex3D(0, 0, 0),
        rotation = rotation ?? Vertex3D(0, 0, 0),
        scale = scale ?? Vertex3D(1, 1, 1);

  double? _maxDim;
  double get maxDimension {
    final cached = _maxDim;
    if (cached != null) return cached;
    if (polygons.isEmpty) return 1.0;
    double maxDistSq = 0.0;
    for (final p in polygons) {
      for (final v in p.vertices) {
        final dSq = v.x * v.x + v.y * v.y + v.z * v.z;
        if (dSq > maxDistSq) maxDistSq = dSq;
      }
    }
    double dim = math.sqrt(maxDistSq) * 2.0;
    if (dim <= 0.001) dim = 1.0;
    _maxDim = dim;
    return dim;
  }
}

class Camera3D {
  Vertex3D position;
  Vertex3D target;
  double fov; // Field of view in degrees
  double yaw;
  double pitch;
  double distance;

  Camera3D({
    Vertex3D? position,
    Vertex3D? target,
    this.fov = 60.0,
    this.yaw = 0.0,
    this.pitch = 0.3,
    this.distance = 250.0,
  })  : position = position ?? Vertex3D(0, 50, -250),
        target = target ?? Vertex3D(0, 0, 0);

  void updateOrbit(double dYaw, double dPitch, double dDist) {
    yaw += dYaw;
    pitch = (pitch + dPitch).clamp(-math.pi / 2.2, math.pi / 2.2);
    distance = (distance + dDist).clamp(40.0, 600.0);

    position.x = target.x + distance * math.cos(pitch) * math.sin(yaw);
    position.y = target.y + distance * math.sin(pitch);
    position.z = target.z + distance * math.cos(pitch) * math.cos(yaw);
  }
}

class Light3D {
  Vertex3D direction;
  Color color;
  double ambientIntensity;
  double diffuseIntensity;
  double specularIntensity;

  Light3D({
    Vertex3D? direction,
    this.color = Colors.white,
    this.ambientIntensity = 0.28,
    this.diffuseIntensity = 0.72,
    this.specularIntensity = 0.55,
  }) : direction = (direction ?? Vertex3D(0.6, 0.8, -0.7)).normalize();
}

/// 3D Procedural Mesh Generators for AAA Celestialpunk Assets
class MeshGenerator {
  /// 1. Textured 3D Planetary Sphere with Procedural Continental Elevation
  static Mesh3D createPlanetSphere({
    double radius = 130.0,
    int rings = 20,
    int segments = 28,
  }) {
    final polygons = <Polygon3D>[];

    for (int r = 0; r < rings; r++) {
      final phi1 = (r / rings) * math.pi;
      final phi2 = ((r + 1) / rings) * math.pi;

      for (int s = 0; s < segments; s++) {
        final theta1 = (s / segments) * 2 * math.pi;
        final theta2 = ((s + 1) / segments) * 2 * math.pi;

        // Spherical noise for elevation relief
        final h1 = _sampleElevation(phi1, theta1);
        final h2 = _sampleElevation(phi1, theta2);
        final h3 = _sampleElevation(phi2, theta2);
        final h4 = _sampleElevation(phi2, theta1);

        final r1 = radius * (1.0 + h1);
        final r2 = radius * (1.0 + h2);
        final r3 = radius * (1.0 + h3);
        final r4 = radius * (1.0 + h4);

        final p1 = Vertex3D(r1 * math.sin(phi1) * math.sin(theta1), r1 * math.cos(phi1), r1 * math.sin(phi1) * math.cos(theta1));
        final p2 = Vertex3D(r2 * math.sin(phi1) * math.sin(theta2), r2 * math.cos(phi1), r2 * math.sin(phi1) * math.cos(theta2));
        final p3 = Vertex3D(r3 * math.sin(phi2) * math.sin(theta2), r3 * math.cos(phi2), r3 * math.sin(phi2) * math.cos(theta2));
        final p4 = Vertex3D(r4 * math.sin(phi2) * math.sin(theta1), r4 * math.cos(phi2), r4 * math.sin(phi2) * math.cos(theta1));

        // Biome / Texture color based on average elevation & latitude
        final avgH = (h1 + h2 + h3 + h4) / 4.0;
        final latRatio = math.sin((phi1 + phi2) / 2.0);
        final color = _getTerrainColor(avgH, latRatio);

        polygons.add(
          Polygon3D(
            vertices: [p1, p2, p3, p4],
            baseColor: color,
            roughness: avgH > 0.02 ? 0.8 : 0.2, // Rough mountains vs shiny water
            metallic: avgH > 0.03 ? 0.3 : 0.0,
          ),
        );
      }
    }

    // Add glowing orbital energy ring around equator
    for (int s = 0; s < 36; s++) {
      final t1 = (s / 36.0) * 2 * math.pi;
      final t2 = ((s + 1) / 36.0) * 2 * math.pi;
      final rInner = radius * 1.38;
      final rOuter = radius * 1.52;

      polygons.add(
        Polygon3D(
          vertices: [
            Vertex3D(rInner * math.sin(t1), 0, rInner * math.cos(t1)),
            Vertex3D(rOuter * math.sin(t1), 0, rOuter * math.cos(t1)),
            Vertex3D(rOuter * math.sin(t2), 0, rOuter * math.cos(t2)),
            Vertex3D(rInner * math.sin(t2), 0, rInner * math.cos(t2)),
          ],
          baseColor: AppConstants.cyanNeon.withValues(alpha: 0.35),
          emissiveColor: AppConstants.cyanNeon,
          isDoubleSided: true,
        ),
      );
    }

    return Mesh3D(name: "PlanetSphere", polygons: polygons);
  }

  static double _sampleElevation(double phi, double theta) {
    // Multi-harmonic procedural noise for continental plateaus
    final n1 = math.sin(theta * 3.0) * math.cos(phi * 4.0) * 0.035;
    final n2 = math.cos(theta * 7.0 + 1.2) * math.sin(phi * 6.0) * 0.015;
    final n3 = math.sin(theta * 12.0) * 0.008;
    return (n1 + n2 + n3).clamp(-0.04, 0.05);
  }

  static Color _getTerrainColor(double elev, double lat) {
    if (elev < -0.01) {
      // Deep abyssal cyan ocean
      return const Color(0xFF04192B);
    } else if (elev < 0.005) {
      // Shallows / coastlines
      return const Color(0xFF07486B);
    } else if (elev < 0.025) {
      // Darksteel terrain / lowlands
      return const Color(0xFF132F38);
    } else if (elev < 0.038) {
      // Magitech mesas / crystalline plateaus
      return const Color(0xFF1A4D59);
    } else {
      // Radiant mountain peaks
      return const Color(0xFF388B9E);
    }
  }

  /// 2. 3D Cyan Heavy Siege Tank Model (Chassis, Treads, Turret & 120mm Gun)
  static Mesh3D createTankModel({double scale = 1.0}) {
    final polygons = <Polygon3D>[];
    const cyan = AppConstants.cyanNeon;
    const darkArmor = Color(0xFF0A1C24);
    const metalTread = Color(0xFF0F171E);
    const accentGold = AppConstants.amberGold;

    // --- A. Left & Right Continuous Treads ---
    for (double side in [-1.0, 1.0]) {
      final xOffset = side * 14.0 * scale;
      final w = 5.0 * scale;
      final l = 28.0 * scale;
      final h = 7.0 * scale;

      // Tread box
      polygons.addAll(_createBox(
        center: Vertex3D(xOffset, -h / 2, 0),
        width: w,
        height: h,
        depth: l,
        color: metalTread,
        roughness: 0.9,
      ));

      // Tread neon rim
      polygons.add(
        Polygon3D(
          vertices: [
            Vertex3D(xOffset - w / 2, -h + 1, -l / 2),
            Vertex3D(xOffset + w / 2, -h + 1, -l / 2),
            Vertex3D(xOffset + w / 2, -h + 1, l / 2),
            Vertex3D(xOffset - w / 2, -h + 1, l / 2),
          ],
          baseColor: cyan.withValues(alpha: 0.6),
          emissiveColor: cyan,
        ),
      );
    }

    // --- B. Sloped Heavy Armored Hull ---
    final hw = 22.0 * scale;
    final hl = 26.0 * scale;
    final hh = 6.0 * scale;
    polygons.addAll(_createBox(
      center: Vertex3D(0, 1.0 * scale, 0),
      width: hw,
      height: hh,
      depth: hl,
      color: darkArmor,
      metallic: 0.6,
    ));

    // Sloped Glacis Armor Plate (Front)
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-hw / 2, hh / 2, hl / 2),
          Vertex3D(hw / 2, hh / 2, hl / 2),
          Vertex3D(hw / 2 - 2, -hh / 2, hl / 2 + 6 * scale),
          Vertex3D(-hw / 2 + 2, -hh / 2, hl / 2 + 6 * scale),
        ],
        baseColor: const Color(0xFF16323F),
        metallic: 0.7,
      ),
    );

    // --- C. Rotating Turret Cupola ---
    final tw = 14.0 * scale;
    final tl = 16.0 * scale;
    final th = 5.5 * scale;
    polygons.addAll(_createBox(
      center: Vertex3D(0, hh + th / 2, -2 * scale),
      width: tw,
      height: th,
      depth: tl,
      color: const Color(0xFF102834),
      metallic: 0.7,
    ));

    // Turret Crest / Shield Insignia
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-3 * scale, hh + th + 0.5, 0),
          Vertex3D(3 * scale, hh + th + 0.5, 0),
          Vertex3D(0, hh + th + 0.5, 5 * scale),
        ],
        baseColor: accentGold,
        emissiveColor: accentGold,
      ),
    );

    // --- D. 120mm Heavy Plasma Rifled Cannon Barrel ---
    final bw = 2.4 * scale;
    final bl = 28.0 * scale;
    final by = hh + th / 2;
    polygons.addAll(_createBox(
      center: Vertex3D(0, by, tl / 2 + bl / 2),
      width: bw,
      height: bw,
      depth: bl,
      color: const Color(0xFF1E4353),
      metallic: 0.8,
    ));

    // Muzzle Brake (Tip glow)
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-bw, by - bw, tl / 2 + bl),
          Vertex3D(bw, by - bw, tl / 2 + bl),
          Vertex3D(bw, by + bw, tl / 2 + bl),
          Vertex3D(-bw, by + bw, tl / 2 + bl),
        ],
        baseColor: cyan,
        emissiveColor: cyan,
      ),
    );

    return Mesh3D(name: "CyanTank", polygons: polygons);
  }

  /// 3. 3D Commander Jules Vance / Seraphim Warrior Model with 6 Celestial Wings
  static Mesh3D createJulesWarriorModel({double scale = 1.0, double wingFlap = 0.0}) {
    final polygons = <Polygon3D>[];
    const armorCyan = AppConstants.cyanNeon;
    const armorWhite = Color(0xFFF1F5F9);
    const goldAccent = AppConstants.amberGold;

    // Head / Helm
    polygons.addAll(_createBox(
      center: Vertex3D(0, 30 * scale, 0),
      width: 5 * scale,
      height: 6 * scale,
      depth: 5 * scale,
      color: armorWhite,
    ));

    // Visor
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-2 * scale, 29 * scale, 2.6 * scale),
          Vertex3D(2 * scale, 29 * scale, 2.6 * scale),
          Vertex3D(2 * scale, 31 * scale, 2.6 * scale),
          Vertex3D(-2 * scale, 31 * scale, 2.6 * scale),
        ],
        baseColor: armorCyan,
        emissiveColor: armorCyan,
      ),
    );

    // Torso / Paladin Cuirass
    polygons.addAll(_createBox(
      center: Vertex3D(0, 18 * scale, 0),
      width: 10 * scale,
      height: 14 * scale,
      depth: 6 * scale,
      color: const Color(0xFF0F2B38),
      metallic: 0.8,
    ));

    // Cuirass Emblem (Celestial Star)
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(0, 22 * scale, 3.2 * scale),
          Vertex3D(-2.5 * scale, 18 * scale, 3.2 * scale),
          Vertex3D(0, 14 * scale, 3.2 * scale),
          Vertex3D(2.5 * scale, 18 * scale, 3.2 * scale),
        ],
        baseColor: goldAccent,
        emissiveColor: goldAccent,
      ),
    );

    // Limbs: Legs
    for (double side in [-1.0, 1.0]) {
      polygons.addAll(_createBox(
        center: Vertex3D(side * 3.5 * scale, 5 * scale, 0),
        width: 3.5 * scale,
        height: 14 * scale,
        depth: 4 * scale,
        color: const Color(0xFF091E27),
      ));
    }

    // --- 6 Articulated 3D Celestial Wings (Seraphim Overdrive) ---
    for (int i = 0; i < 3; i++) {
      final yBase = (22 - i * 5.0) * scale;
      final span = (24.0 + i * 8.0) * scale;
      final angle = (0.2 + i * 0.15) + math.sin(wingFlap) * 0.12;

      for (double side in [-1.0, 1.0]) {
        final xTip = side * span * math.cos(angle);
        final yTip = yBase + span * math.sin(angle);
        final zTip = -6 * scale + (side * math.sin(wingFlap) * 4 * scale);

        polygons.add(
          Polygon3D(
            vertices: [
              Vertex3D(side * 2 * scale, yBase, -3.1 * scale),
              Vertex3D(xTip, yTip, zTip),
              Vertex3D(side * 3 * scale, yBase - 4 * scale, -3.1 * scale),
            ],
            baseColor: armorCyan.withValues(alpha: 0.7),
            emissiveColor: armorCyan,
            isDoubleSided: true,
          ),
        );
      }
    }

    return Mesh3D(name: "JulesWarrior", polygons: polygons);
  }

  /// 4. 3D Home Base Sanctuary Spire / Citadel
  static Mesh3D createCitadelModel({double scale = 1.0}) {
    final polygons = <Polygon3D>[];
    const steel = Color(0xFF0F2430);
    const cyan = AppConstants.cyanNeon;

    // Multi-tier hexagonal base
    polygons.addAll(_createCylinder(
      center: Vertex3D(0, 4 * scale, 0),
      radius: 22 * scale,
      height: 8 * scale,
      segments: 8,
      color: steel,
    ));

    // Mid Tower
    polygons.addAll(_createCylinder(
      center: Vertex3D(0, 20 * scale, 0),
      radius: 14 * scale,
      height: 24 * scale,
      segments: 8,
      color: const Color(0xFF133242),
    ));

    // Beacon Core
    polygons.addAll(_createCylinder(
      center: Vertex3D(0, 42 * scale, 0),
      radius: 6 * scale,
      height: 20 * scale,
      segments: 6,
      color: cyan,
      emissive: cyan,
    ));

    return Mesh3D(name: "CitadelSpire", polygons: polygons);
  }

  /// 5. 3D Modular Structure: Energy Pylon with Rotating Crystal
  static Mesh3D createPylonModel({double scale = 1.0, double rot = 0.0}) {
    final polygons = <Polygon3D>[];
    // Base platform
    polygons.addAll(_createBox(
      center: Vertex3D(0, 3 * scale, 0),
      width: 14 * scale,
      height: 6 * scale,
      depth: 14 * scale,
      color: const Color(0xFF0D212B),
    ));

    // Floating crystal
    final cy = (18 + math.sin(rot * 2) * 2) * scale;
    final cr = 7 * scale;
    final ch = 14 * scale;

    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(0, cy + ch / 2, 0),
          Vertex3D(cr * math.cos(rot), cy, cr * math.sin(rot)),
          Vertex3D(cr * math.cos(rot + math.pi / 2), cy, cr * math.sin(rot + math.pi / 2)),
        ],
        baseColor: AppConstants.cyanNeon,
        emissiveColor: AppConstants.cyanNeon,
      ),
    );
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(0, cy - ch / 2, 0),
          Vertex3D(cr * math.cos(rot + math.pi / 2), cy, cr * math.sin(rot + math.pi / 2)),
          Vertex3D(cr * math.cos(rot), cy, cr * math.sin(rot)),
        ],
        baseColor: AppConstants.cyanNeon,
        emissiveColor: AppConstants.cyanNeon,
      ),
    );

    return Mesh3D(name: "Pylon", polygons: polygons);
  }

  /// 6. 3D Interior Command Bunker Architectural Room
  /// A functional 3D room that can be entered, with walls, floor tiles,
  /// holographic central war table, and interactive stations.
  static Mesh3D createBunkerInteriorRoom({double width = 240, double length = 240, double height = 90}) {
    final polygons = <Polygon3D>[];
    const floorTile = Color(0xFF0C1B25);
    const wallPlate = Color(0xFF102633);
    const cyan = AppConstants.cyanNeon;
    const gold = AppConstants.amberGold;

    final hw = width / 2;
    final hl = length / 2;

    // --- 1. Floor Steel Grating (Grid of Tiles) ---
    for (double x = -hw; x < hw; x += 30) {
      for (double z = -hl; z < hl; z += 30) {
        final isBorder = (x == -hw || x + 30 >= hw || z == -hl || z + 30 >= hl);
        polygons.add(
          Polygon3D(
            vertices: [
              Vertex3D(x, 0, z),
              Vertex3D(x + 30, 0, z),
              Vertex3D(x + 30, 0, z + 30),
              Vertex3D(x, 0, z + 30),
            ],
            baseColor: isBorder ? const Color(0xFF142E3D) : floorTile,
            roughness: 0.6,
            metallic: 0.5,
          ),
        );
      }
    }

    // Floor Glowing Neon Conduits (Cross pattern)
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-hw + 10, 0.2, -2),
          Vertex3D(hw - 10, 0.2, -2),
          Vertex3D(hw - 10, 0.2, 2),
          Vertex3D(-hw + 10, 0.2, 2),
        ],
        baseColor: cyan.withValues(alpha: 0.8),
        emissiveColor: cyan,
      ),
    );
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-2, 0.2, -hl + 10),
          Vertex3D(2, 0.2, -hl + 10),
          Vertex3D(2, 0.2, hl - 10),
          Vertex3D(-2, 0.2, hl - 10),
        ],
        baseColor: cyan.withValues(alpha: 0.8),
        emissiveColor: cyan,
      ),
    );

    // --- 2. Octagonal Perimeter Bulkhead Walls ---
    // North Wall (with large Observation Window overlooking the 3D Planet)
    polygons.addAll(_createBox(
      center: Vertex3D(0, height / 2, hl),
      width: width,
      height: height,
      depth: 6,
      color: wallPlate,
      metallic: 0.7,
    ));

    // South Wall: Architectural Cutaway Sill (Airlock threshold, allowing camera to look inside room)
    polygons.addAll(_createBox(
      center: Vertex3D(0, 4, -hl),
      width: width,
      height: 8,
      depth: 6,
      color: wallPlate,
      metallic: 0.7,
    ));

    // East Wall
    polygons.addAll(_createBox(
      center: Vertex3D(hw, height / 2, 0),
      width: 6,
      height: height,
      depth: length,
      color: wallPlate,
      metallic: 0.7,
    ));

    // West Wall
    polygons.addAll(_createBox(
      center: Vertex3D(-hw, height / 2, 0),
      width: 6,
      height: height,
      depth: length,
      color: wallPlate,
      metallic: 0.7,
    ));

    // --- 3. Central Holographic War Table Pedestal ---
    polygons.addAll(_createCylinder(
      center: Vertex3D(0, 10, 0),
      radius: 26,
      height: 20,
      segments: 10,
      color: const Color(0xFF0F2633),
    ));

    // Floating Holographic Planetary Map Projection above Table
    const tableHolo = AppConstants.cyanNeon;
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(0, 40, 0),
          Vertex3D(-10, 26, -10),
          Vertex3D(10, 26, -10),
        ],
        baseColor: tableHolo,
        emissiveColor: tableHolo,
      ),
    );
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(0, 40, 0),
          Vertex3D(10, 26, -10),
          Vertex3D(10, 26, 10),
        ],
        baseColor: tableHolo,
        emissiveColor: tableHolo,
      ),
    );
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(0, 40, 0),
          Vertex3D(10, 26, 10),
          Vertex3D(-10, 26, 10),
        ],
        baseColor: tableHolo,
        emissiveColor: tableHolo,
      ),
    );
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(0, 40, 0),
          Vertex3D(-10, 26, 10),
          Vertex3D(-10, 26, -10),
        ],
        baseColor: tableHolo,
        emissiveColor: tableHolo,
      ),
    );
    polygons.addAll(_createBox(
      center: Vertex3D(0, 32, 0),
      width: 8,
      height: 8,
      depth: 8,
      color: AppConstants.magentaNeon,
      emissive: AppConstants.magentaNeon,
    ));

    // --- 4. Interactive Consoles (East: Fabrication Bay, West: QKD Relay, North: Radar) ---
    // Station A: Nanite Fabrication Terminal (East)
    polygons.addAll(_createBox(
      center: Vertex3D(hw - 18, 14, 20),
      width: 22,
      height: 28,
      depth: 44,
      color: const Color(0xFF132F3D),
    ));
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(hw - 29.5, 12, 5),
          Vertex3D(hw - 29.5, 26, 5),
          Vertex3D(hw - 29.5, 26, 35),
          Vertex3D(hw - 29.5, 12, 35),
        ],
        baseColor: gold,
        emissiveColor: gold,
      ),
    );

    // Station B: QKD Quantum Transceiver (West)
    polygons.addAll(_createBox(
      center: Vertex3D(-hw + 18, 14, 20),
      width: 22,
      height: 28,
      depth: 44,
      color: const Color(0xFF132F3D),
    ));
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-hw + 29.5, 12, 5),
          Vertex3D(-hw + 29.5, 26, 5),
          Vertex3D(-hw + 29.5, 26, 35),
          Vertex3D(-hw + 29.5, 12, 35),
        ],
        baseColor: cyan,
        emissiveColor: cyan,
      ),
    );

    // Station C: Airlock Gateway Exit (South Wall)
    polygons.addAll(_createBox(
      center: Vertex3D(0, 24, -hl + 6),
      width: 36,
      height: 48,
      depth: 6,
      color: const Color(0xFF1A3F52),
    ));
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-14, 4, -hl + 9.5),
          Vertex3D(14, 4, -hl + 9.5),
          Vertex3D(14, 44, -hl + 9.5),
          Vertex3D(-14, 44, -hl + 9.5),
        ],
        baseColor: AppConstants.emeraldNeon.withValues(alpha: 0.6),
        emissiveColor: AppConstants.emeraldNeon,
      ),
    );

    return Mesh3D(name: "BunkerInterior", polygons: polygons);
  }

  /// 7. 12-Foot Giant Titan Mecha Boss Model (Mecha-0 Colossus)
  static Mesh3D createTitanMechaBossModel({double scale = 1.0, double legPhase = 0.0}) {
    final polygons = <Polygon3D>[];
    const darkArmor = Color(0xFF1E2229);
    const crimsonCore = Color(0xFFFF1E38);
    const podArmor = Color(0xFF12141A);
    const jointMetal = Color(0xFF2C323D);

    // --- A. Bipedal Hydraulic Legs & Feet ---
    for (double side in [-1.0, 1.0]) {
      final legOffset = math.sin(legPhase + (side > 0 ? math.pi : 0)) * 4.0 * scale;
      // Thigh & Shin Pillar
      polygons.addAll(_createBox(
        center: Vertex3D(side * 10 * scale, 12 * scale, legOffset),
        width: 6 * scale,
        height: 22 * scale,
        depth: 7 * scale,
        color: jointMetal,
        metallic: 0.8,
      ));

      // Armored Knee Guard
      polygons.add(
        Polygon3D(
          vertices: [
            Vertex3D((side * 10 - 3.5) * scale, 14 * scale, legOffset + 4 * scale),
            Vertex3D((side * 10 + 3.5) * scale, 14 * scale, legOffset + 4 * scale),
            Vertex3D(side * 10 * scale, 10 * scale, legOffset + 7 * scale),
          ],
          baseColor: crimsonCore,
          emissiveColor: crimsonCore,
        ),
      );

      // Foot Pad
      polygons.addAll(_createBox(
        center: Vertex3D(side * 10 * scale, 1.5 * scale, legOffset + 2 * scale),
        width: 8 * scale,
        height: 3 * scale,
        depth: 12 * scale,
        color: darkArmor,
        metallic: 0.9,
      ));
    }

    // --- B. Heavy Armored Torso & Reactor Core ---
    polygons.addAll(_createBox(
      center: Vertex3D(0, 30 * scale, 0),
      width: 22 * scale,
      height: 16 * scale,
      depth: 14 * scale,
      color: darkArmor,
      metallic: 0.7,
    ));

    // Chest Fusion Reactor (Crimson Pulse Core)
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-4 * scale, 34 * scale, 7.2 * scale),
          Vertex3D(4 * scale, 34 * scale, 7.2 * scale),
          Vertex3D(5 * scale, 26 * scale, 7.2 * scale),
          Vertex3D(-5 * scale, 26 * scale, 7.2 * scale),
        ],
        baseColor: crimsonCore,
        emissiveColor: crimsonCore,
      ),
    );

    // --- C. Towering Shoulder Missile Pod Racks ---
    for (double side in [-1.0, 1.0]) {
      polygons.addAll(_createBox(
        center: Vertex3D(side * 16 * scale, 38 * scale, -1 * scale),
        width: 8 * scale,
        height: 12 * scale,
        depth: 16 * scale,
        color: podArmor,
        metallic: 0.8,
      ));

      // Missile Warhead Cells (Front Face Grid)
      for (int mx = -1; mx <= 1; mx += 2) {
        for (int my = -1; my <= 1; my += 2) {
          polygons.add(
            Polygon3D(
              vertices: [
                Vertex3D((side * 16 + mx * 2.2 - 1.2) * scale, (38 + my * 3.5 - 1.2) * scale, 7.2 * scale),
                Vertex3D((side * 16 + mx * 2.2 + 1.2) * scale, (38 + my * 3.5 - 1.2) * scale, 7.2 * scale),
                Vertex3D((side * 16 + mx * 2.2 + 1.2) * scale, (38 + my * 3.5 + 1.2) * scale, 7.2 * scale),
                Vertex3D((side * 16 + mx * 2.2 - 1.2) * scale, (38 + my * 3.5 + 1.2) * scale, 7.2 * scale),
              ],
              baseColor: const Color(0xFFFF3333),
              emissiveColor: const Color(0xFFFF3333),
            ),
          );
        }
      }

      // Heavy Forearm Autocannon
      polygons.addAll(_createBox(
        center: Vertex3D(side * 14 * scale, 24 * scale, 10 * scale),
        width: 3.5 * scale,
        height: 4 * scale,
        depth: 16 * scale,
        color: jointMetal,
        metallic: 0.9,
      ));
    }

    // --- D. Angular Mecha Helm & Visor ---
    polygons.addAll(_createBox(
      center: Vertex3D(0, 41 * scale, 2 * scale),
      width: 7 * scale,
      height: 6 * scale,
      depth: 7 * scale,
      color: darkArmor,
      metallic: 0.8,
    ));

    // Glowing Horizontal Crimson Eye Visor
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-3 * scale, 41.5 * scale, 5.6 * scale),
          Vertex3D(3 * scale, 41.5 * scale, 5.6 * scale),
          Vertex3D(3 * scale, 40.5 * scale, 5.6 * scale),
          Vertex3D(-3 * scale, 40.5 * scale, 5.6 * scale),
        ],
        baseColor: crimsonCore,
        emissiveColor: crimsonCore,
      ),
    );

    return Mesh3D(name: "TitanMechaBoss", polygons: polygons);
  }

  /// 8. Sleek Astral Cyberbike Companion Model
  static Mesh3D createCyberbikeCompanionModel({double scale = 1.0}) {
    final polygons = <Polygon3D>[];
    const chassisDark = Color(0xFF0F1E29);
    const neonMagenta = AppConstants.magentaNeon;
    const neonCyan = AppConstants.cyanNeon;

    // Streamlined Chassis Body
    polygons.addAll(_createBox(
      center: Vertex3D(0, 5 * scale, 0),
      width: 5 * scale,
      height: 6 * scale,
      depth: 18 * scale,
      color: chassisDark,
      metallic: 0.8,
    ));

    // Cyber Canopy / Windshield
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-2.2 * scale, 8 * scale, 2 * scale),
          Vertex3D(2.2 * scale, 8 * scale, 2 * scale),
          Vertex3D(1.5 * scale, 5.5 * scale, 8 * scale),
          Vertex3D(-1.5 * scale, 5.5 * scale, 8 * scale),
        ],
        baseColor: neonCyan,
        emissiveColor: neonCyan,
      ),
    );

    // Front Hubless Plasma Wheel
    polygons.addAll(_createCylinder(
      center: Vertex3D(0, 4 * scale, 11 * scale),
      radius: 4.5 * scale,
      height: 2.5 * scale,
      segments: 8,
      color: neonMagenta,
      emissive: neonMagenta,
    ));

    // Rear Hubless Plasma Wheel
    polygons.addAll(_createCylinder(
      center: Vertex3D(0, 4.5 * scale, -9 * scale),
      radius: 5 * scale,
      height: 3.5 * scale,
      segments: 8,
      color: neonMagenta,
      emissive: neonMagenta,
    ));

    // Twin Neon Speed Conduits (Side Trims)
    for (double side in [-1.0, 1.0]) {
      polygons.add(
        Polygon3D(
          vertices: [
            Vertex3D(side * 2.6 * scale, 5 * scale, -8 * scale),
            Vertex3D(side * 2.6 * scale, 6 * scale, 6 * scale),
            Vertex3D(side * 2.6 * scale, 4.5 * scale, 6 * scale),
            Vertex3D(side * 2.6 * scale, 4 * scale, -8 * scale),
          ],
          baseColor: neonCyan,
          emissiveColor: neonCyan,
        ),
      );
    }

    return Mesh3D(name: "CyberbikeCompanion", polygons: polygons);
  }

  /// 9. Sentinel Combat Drone Companion Model
  static Mesh3D createCombatDroneModel({double scale = 1.0, double propPhase = 0.0}) {
    final polygons = <Polygon3D>[];
    const chassisColor = Color(0xFF142C38);
    const cyan = AppConstants.cyanNeon;
    const emerald = AppConstants.emeraldNeon;

    // Central Avionics Pod
    polygons.addAll(_createBox(
      center: Vertex3D(0, 0, 0),
      width: 7 * scale,
      height: 3 * scale,
      depth: 7 * scale,
      color: chassisColor,
      metallic: 0.7,
    ));

    // Targeting Eye
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-1.5 * scale, 0.5 * scale, 3.6 * scale),
          Vertex3D(1.5 * scale, 0.5 * scale, 3.6 * scale),
          Vertex3D(1.5 * scale, -0.8 * scale, 3.6 * scale),
          Vertex3D(-1.5 * scale, -0.8 * scale, 3.6 * scale),
        ],
        baseColor: emerald,
        emissiveColor: emerald,
      ),
    );

    // 4 Repulsor Thruster Rings
    for (int i = 0; i < 4; i++) {
      final angle = i * math.pi / 2.0;
      final rx = math.cos(angle) * 8 * scale;
      final rz = math.sin(angle) * 8 * scale;

      polygons.addAll(_createCylinder(
        center: Vertex3D(rx, math.sin(propPhase + i) * 1.0 * scale, rz),
        radius: 3 * scale,
        height: 1.5 * scale,
        segments: 6,
        color: cyan,
        emissive: cyan,
      ));
    }

    return Mesh3D(name: "CombatDrone", polygons: polygons);
  }

  /// 10. C&C Darksteel Ore Harvester Model
  static Mesh3D createHarvesterModel({double scale = 1.0}) {
    final polygons = <Polygon3D>[];
    const chassisColor = Color(0xFF16252F);
    const oreGold = AppConstants.amberGold;
    const treadColor = Color(0xFF0B141A);

    // Chassis Base & Treads
    for (double side in [-1.0, 1.0]) {
      polygons.addAll(_createBox(
        center: Vertex3D(side * 9 * scale, 3 * scale, 0),
        width: 4 * scale,
        height: 5 * scale,
        depth: 22 * scale,
        color: treadColor,
        metallic: 0.9,
      ));
    }

    // Armored Cab
    polygons.addAll(_createBox(
      center: Vertex3D(0, 8 * scale, 3 * scale),
      width: 14 * scale,
      height: 7 * scale,
      depth: 16 * scale,
      color: chassisColor,
      metallic: 0.6,
    ));

    // Front Tiberium/Mineral Scoop
    polygons.add(
      Polygon3D(
        vertices: [
          Vertex3D(-7 * scale, 2 * scale, 11 * scale),
          Vertex3D(7 * scale, 2 * scale, 11 * scale),
          Vertex3D(9 * scale, 0.5 * scale, 17 * scale),
          Vertex3D(-9 * scale, 0.5 * scale, 17 * scale),
        ],
        baseColor: const Color(0xFF263D4D),
        metallic: 0.8,
      ),
    );

    // Rear Ore Cargo Hopper (Gems / Tiberium Crystals)
    polygons.addAll(_createBox(
      center: Vertex3D(0, 11 * scale, -5 * scale),
      width: 12 * scale,
      height: 6 * scale,
      depth: 8 * scale,
      color: oreGold,
      emissive: oreGold.withValues(alpha: 0.8),
    ));

    return Mesh3D(name: "OreHarvester", polygons: polygons);
  }

  // --- Helper Primitives ---
  static List<Polygon3D> _createBox({
    required Vertex3D center,
    required double width,
    required double height,
    required double depth,
    required Color color,
    Color? emissive,
    double metallic = 0.5,
    double roughness = 0.5,
  }) {
    final hw = width / 2;
    final hh = height / 2;
    final hd = depth / 2;

    final p0 = Vertex3D(center.x - hw, center.y - hh, center.z - hd);
    final p1 = Vertex3D(center.x + hw, center.y - hh, center.z - hd);
    final p2 = Vertex3D(center.x + hw, center.y + hh, center.z - hd);
    final p3 = Vertex3D(center.x - hw, center.y + hh, center.z - hd);

    final p4 = Vertex3D(center.x - hw, center.y - hh, center.z + hd);
    final p5 = Vertex3D(center.x + hw, center.y - hh, center.z + hd);
    final p6 = Vertex3D(center.x + hw, center.y + hh, center.z + hd);
    final p7 = Vertex3D(center.x - hw, center.y + hh, center.z + hd);

    return [
      Polygon3D(vertices: [p0, p3, p2, p1], baseColor: color, emissiveColor: emissive, metallic: metallic, roughness: roughness), // Front
      Polygon3D(vertices: [p5, p6, p7, p4], baseColor: color, emissiveColor: emissive, metallic: metallic, roughness: roughness), // Back
      Polygon3D(vertices: [p4, p7, p3, p0], baseColor: color, emissiveColor: emissive, metallic: metallic, roughness: roughness), // Left
      Polygon3D(vertices: [p1, p2, p6, p5], baseColor: color, emissiveColor: emissive, metallic: metallic, roughness: roughness), // Right
      Polygon3D(vertices: [p3, p7, p6, p2], baseColor: color, emissiveColor: emissive, metallic: metallic, roughness: roughness), // Top
      Polygon3D(vertices: [p0, p1, p5, p4], baseColor: color, emissiveColor: emissive, metallic: metallic, roughness: roughness), // Bottom
    ];
  }

  static List<Polygon3D> _createCylinder({
    required Vertex3D center,
    required double radius,
    required double height,
    required int segments,
    required Color color,
    Color? emissive,
  }) {
    final polygons = <Polygon3D>[];
    final hh = height / 2;

    for (int i = 0; i < segments; i++) {
      final a1 = (i / segments) * 2 * math.pi;
      final a2 = ((i + 1) / segments) * 2 * math.pi;

      final p1 = Vertex3D(center.x + radius * math.cos(a1), center.y - hh, center.z + radius * math.sin(a1));
      final p2 = Vertex3D(center.x + radius * math.cos(a2), center.y - hh, center.z + radius * math.sin(a2));
      final p3 = Vertex3D(center.x + radius * math.cos(a2), center.y + hh, center.z + radius * math.sin(a2));
      final p4 = Vertex3D(center.x + radius * math.cos(a1), center.y + hh, center.z + radius * math.sin(a1));

      // Side wall
      polygons.add(Polygon3D(vertices: [p1, p2, p3, p4], baseColor: color, emissiveColor: emissive));

      // Top cap
      polygons.add(Polygon3D(vertices: [
        Vertex3D(center.x, center.y + hh, center.z),
        p4,
        p3,
      ], baseColor: color, emissiveColor: emissive));
    }
    return polygons;
  }
}

/// Real-time 3D Software Rasterizer & Shader Pipeline for Flutter Canvas
class Rasterizer3D {
  static void renderScene({
    required Canvas canvas,
    required Size size,
    required Camera3D camera,
    required Light3D light,
    required List<Mesh3D> meshes,
  }) {
    final cx = size.width / 2;
    final cy = size.height / 2;
    final fovFactor = size.height * 0.9 / math.tan((camera.fov * math.pi / 360.0));

    // 1. Transform Camera View Matrix
    final cPos = camera.position;
    final cTarget = camera.target;

    final forward = cTarget.sub(cPos).normalize();
    final right = forward.cross(Vertex3D(0, 1, 0)).normalize();
    final up = right.cross(forward).normalize();

    // 2. Transform, Cull, Light & Collect All Visible Polygons
    final projectedPolys = <_RenderPoly>[];

    for (final mesh in meshes) {
      final cosY = math.cos(mesh.rotation.y);
      final sinY = math.sin(mesh.rotation.y);
      final cosP = math.cos(mesh.rotation.x);
      final sinP = math.sin(mesh.rotation.x);

      for (final poly in mesh.polygons) {
        final worldVerts = <Vertex3D>[];
        double avgZ = 0.0;

        for (final v in poly.vertices) {
          // Mesh Local Scale
          var vx = v.x * mesh.scale.x;
          var vy = v.y * mesh.scale.y;
          var vz = v.z * mesh.scale.z;

          // Mesh Rotation (Yaw & Pitch)
          final x1 = vx * cosY - vz * sinY;
          final z1 = vx * sinY + vz * cosY;
          final y2 = vy * cosP - z1 * sinP;
          final z2 = vy * sinP + z1 * cosP;

          // Mesh Translation
          final wx = x1 + mesh.position.x;
          final wy = y2 + mesh.position.y;
          final wz = z2 + mesh.position.z;

          worldVerts.add(Vertex3D(wx, wy, wz));
        }

        // Compute Face Normal in World Space
        final e1 = worldVerts[1].sub(worldVerts[0]);
        final e2 = worldVerts[2].sub(worldVerts[0]);
        final worldNormal = e1.cross(e2).normalize();

        // Back-Face Culling relative to camera
        final toCam = cPos.sub(worldVerts[0]).normalize();
        final dotCam = worldNormal.dot(toCam);
        if (dotCam <= 0 && !poly.isDoubleSided) continue;

        // Project World Vertices to Camera / Screen Space
        final screenPts = <Offset>[];
        bool behindCamera = false;

        for (final wv in worldVerts) {
          // Camera Space Transformation
          final rel = wv.sub(cPos);
          final camX = rel.dot(right);
          final camY = rel.dot(up);
          final camZ = rel.dot(forward);

          if (camZ <= 1.0) {
            behindCamera = true;
            break;
          }

          // Perspective Projection
          final sx = cx + (camX / camZ) * fovFactor;
          final sy = cy - (camY / camZ) * fovFactor;
          screenPts.add(Offset(sx, sy));
          avgZ += camZ;
        }

        if (behindCamera || screenPts.length < 3) continue;

        avgZ /= worldVerts.length;

        // Dynamic Phong Shading: Ambient + Diffuse + Specular
        final dotLight = math.max(0.0, worldNormal.dot(light.direction));
        final diffuse = light.diffuseIntensity * dotLight;
        final ambient = light.ambientIntensity;

        // Specular highlight
        final halfVec = (light.direction.add(toCam)).normalize();
        final dotSpec = math.max(0.0, worldNormal.dot(halfVec));
        final spec = math.pow(dotSpec, 16.0) * light.specularIntensity * poly.metallic;

        final finalFactor = (ambient + diffuse).clamp(0.0, 1.0);

        Color shadedColor;
        final emissive = poly.emissiveColor;
        if (emissive != null) {
          shadedColor = emissive;
        } else {
          final r = ((poly.baseColor.r * finalFactor + spec) * 255).clamp(0, 255).toInt();
          final g = ((poly.baseColor.g * finalFactor + spec) * 255).clamp(0, 255).toInt();
          final b = ((poly.baseColor.b * finalFactor + spec) * 255).clamp(0, 255).toInt();
          shadedColor = Color.fromARGB(255, r, g, b);
        }

        projectedPolys.add(
          _RenderPoly(
            points: screenPts,
            color: shadedColor,
            depth: avgZ,
            isWireframe: poly.isWireframe,
          ),
        );
      }
    }

    // 3. Painter's Algorithm: Depth Sort from Far to Near
    projectedPolys.sort((a, b) => b.depth.compareTo(a.depth));

    // 4. Rasterize Polygons to Canvas
    final fillPaint = Paint()..style = PaintingStyle.fill;
    final strokePaint = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.15);

    for (final p in projectedPolys) {
      final path = Path();
      path.moveTo(p.points[0].dx, p.points[0].dy);
      for (int i = 1; i < p.points.length; i++) {
        path.lineTo(p.points[i].dx, p.points[i].dy);
      }
      path.close();

      fillPaint.color = p.color;
      canvas.drawPath(path, fillPaint);
      canvas.drawPath(path, strokePaint); // Panel lines for AAA sci-fi look
    }
  }
}

class _RenderPoly {
  final List<Offset> points;
  final Color color;
  final double depth;
  final bool isWireframe;

  _RenderPoly({
    required this.points,
    required this.color,
    required this.depth,
    this.isWireframe = false,
  });
}
