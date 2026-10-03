// lib/engine_3d/mesh_3d_renderer.dart
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'mesh_3d.dart';

class ProjectedPoly {
  final List<Offset> points;
  final double depth;
  final Color color;
  final Color? edgeColor;

  const ProjectedPoly({
    required this.points,
    required this.depth,
    required this.color,
    this.edgeColor,
  });
}

class Camera3D {
  final double x;
  final double y;
  final double z;
  final double yaw;   // In radians
  final double pitch; // In radians
  final double fov;   // In radians (e.g. 60 deg = 1.047 rad)

  const Camera3D({
    required this.x,
    required this.y,
    required this.z,
    required this.yaw,
    required this.pitch,
    this.fov = 1.047,
  });
}

/// High-Performance Fluorescent 3D Mesh Renderer
class Mesh3DRenderer {
  static const double _nearPlane = 1.5;

  /// Sunlight directional vector (normalized)
  static final _sunDir = _normalize(0.45, 0.85, -0.3);

  static List<double> _normalize(double x, double y, double z) {
    final len = math.sqrt(x * x + y * y + z * z);
    if (len < 1e-6) return [0.0, 1.0, 0.0];
    return [x / len, y / len, z / len];
  }

  /// High-Performance Direct RTS Isometric 3D Renderer
  /// Renders directly centered around the canvas current transform (Offset.zero)
  static void renderRtsIsometricMesh(
    Canvas canvas,
    Mesh3D mesh, {
    double heading = 0.0,
    double scale = 1.0,
    Color? teamColor,
    bool drawShadow = true,
    double pitchAngle = 0.95, // ~54.5 degrees
  }) {
    if (mesh.vertices.isEmpty || mesh.faces.isEmpty) return;

    final primaryCol = teamColor ?? mesh.primaryColor;
    final accentCol = mesh.accentColor;

    // 1. Draw Real-Time Ground Shadow under the model
    if (drawShadow) {
      final shadowR = (mesh.radius * scale).clamp(5.0, 100.0);
      canvas.drawOval(
        Rect.fromCenter(
          center: Offset.zero,
          width: shadowR * 2.2,
          height: shadowR * 1.15,
        ),
        Paint()..color = Colors.black.withValues(alpha: 0.45),
      );
    }

    final cosYaw = math.cos(heading);
    final sinYaw = math.sin(heading);
    final cosP = math.cos(pitchAngle);
    final sinP = math.sin(pitchAngle);

    final numVerts = mesh.vertices.length;
    final screenPts = List<Offset>.filled(numVerts, Offset.zero, growable: false);
    final depths = List<double>.filled(numVerts, 0.0, growable: false);
    final worldNorms = List<List<double>>.filled(numVerts, const [0.0, 0.0, 1.0], growable: false);

    // Light vector from top-left sun
    const lx = -0.42;
    const ly = -0.55;
    const lz = 0.72;

    for (int i = 0; i < numVerts; i++) {
      final v = mesh.vertices[i];

      // Ground plane coordinates (x, y) rotate by heading; z is height above ground
      final gx = (v.x * cosYaw - v.y * sinYaw) * scale;
      final gy = (v.x * sinYaw + v.y * cosYaw) * scale;
      final gz = v.z * scale;

      // Isometric projection centered on (0, 0)
      final sx = gx;
      final sy = gy * sinP - gz * cosP;
      screenPts[i] = Offset(sx, sy);
      depths[i] = gy * cosP + gz * sinP;

      // Normal rotation
      final gnx = v.nx * cosYaw - v.ny * sinYaw;
      final gny = v.nx * sinYaw + v.ny * cosYaw;
      final gnz = v.nz;
      worldNorms[i] = [gnx, gny, gnz];
    }

    final polysToDraw = <ProjectedPoly>[];

    // Dynamic LOD: limit max evaluated faces per unit to 240 for silky-smooth 120 FPS
    final totalFaces = mesh.faces.length;
    final step = totalFaces > 260 ? (totalFaces / 240).ceil() : 1;

    for (int fi = 0; fi < totalFaces; fi += step) {
      final face = mesh.faces[fi];
      if (face.v0 >= numVerts || face.v1 >= numVerts || face.v2 >= numVerts) continue;
      final s0 = screenPts[face.v0];
      final s1 = screenPts[face.v1];
      final s2 = screenPts[face.v2];

      // Backface Culling (2D cross product in screen space)
      final cross = (s1.dx - s0.dx) * (s2.dy - s0.dy) - (s1.dy - s0.dy) * (s2.dx - s0.dx);
      if (cross <= 0.0) continue;

      // Normal and lighting
      final n0 = worldNorms[face.v0];
      final n1 = worldNorms[face.v1];
      final n2 = worldNorms[face.v2];
      final nx = (n0[0] + n1[0] + n2[0]) / 3.0;
      final ny = (n0[1] + n1[1] + n2[1]) / 3.0;
      final nz = (n0[2] + n1[2] + n2[2]) / 3.0;

      final nDotL = math.max(0.0, nx * lx + ny * ly + nz * lz);
      final light = (0.35 + 0.65 * nDotL).clamp(0.1, 1.0);

      final r = (primaryCol.r * 255.0 * light).toInt().clamp(0, 255);
      final g = (primaryCol.g * 255.0 * light).toInt().clamp(0, 255);
      final b = (primaryCol.b * 255.0 * light).toInt().clamp(0, 255);
      final shadedColor = Color.fromARGB(255, r, g, b);

      final avgDepth = (depths[face.v0] + depths[face.v1] + depths[face.v2]) / 3.0;
      polysToDraw.add(ProjectedPoly(
        points: [s0, s1, s2],
        depth: avgDepth,
        color: shadedColor,
        edgeColor: accentCol.withValues(alpha: 0.15),
      ));
    }

    // Depth sort (farthest first)
    polysToDraw.sort((a, b) => b.depth.compareTo(a.depth));

    final fillPaint = Paint()..style = PaintingStyle.fill;
    final edgePaint = Paint()..style = PaintingStyle.stroke..strokeWidth = 0.7;

    for (final poly in polysToDraw) {
      final path = Path()
        ..moveTo(poly.points[0].dx, poly.points[0].dy)
        ..lineTo(poly.points[1].dx, poly.points[1].dy)
        ..lineTo(poly.points[2].dx, poly.points[2].dy)
        ..close();
      canvas.drawPath(path, fillPaint..color = poly.color);
      if (poly.edgeColor != null) {
        canvas.drawPath(path, edgePaint..color = poly.edgeColor!);
      }
    }
  }

  /// Renders a 3D Mesh in world space given the camera and viewport size
  static void renderMesh(
    Canvas canvas,
    Size size,
    Mesh3D mesh, {
    required Camera3D camera,
    required double worldX,
    required double worldY,
    required double worldZ,
    double heading = 0.0,
    double scale = 1.0,
    Color? teamColor,
    bool drawShadow = true,
  }) {
    if (mesh.vertices.isEmpty || mesh.faces.isEmpty) return;

    final primaryCol = teamColor ?? mesh.primaryColor;
    final accentCol = mesh.accentColor;

    final cosYaw = math.cos(heading);
    final sinYaw = math.sin(heading);

    final cosCamYaw = math.cos(-camera.yaw);
    final sinCamYaw = math.sin(-camera.yaw);
    final cosCamPitch = math.cos(-camera.pitch);
    final sinCamPitch = math.sin(-camera.pitch);

    final focalLength = (size.width * 0.5) / math.tan(camera.fov * 0.5);
    final centerX = size.width * 0.5;
    final centerY = size.height * 0.5;

    // 1. Draw Real-Time Ground Shadow
    if (drawShadow) {
      final shadowDx = worldX - camera.x;
      final shadowDy = worldY - camera.y;
      final shadowDz = worldZ - camera.z;

      // Rotate into camera space
      final camSx = shadowDx * cosCamYaw - shadowDz * sinCamYaw;
      final camSz = shadowDx * sinCamYaw + shadowDz * cosCamYaw;
      final camSy = shadowDy * cosCamPitch - camSz * sinCamPitch;
      final camSzFinal = shadowDy * sinCamPitch + camSz * cosCamPitch;

      if (camSzFinal > _nearPlane) {
        final screenSx = centerX + (camSx / camSzFinal) * focalLength;
        final screenSy = centerY - (camSy / camSzFinal) * focalLength;
        final shadowRadius = (mesh.radius * scale * focalLength / camSzFinal).clamp(4.0, 120.0);

        canvas.drawOval(
          Rect.fromCenter(
            center: Offset(screenSx, screenSy),
            width: shadowRadius * 2.2,
            height: shadowRadius * 1.1,
          ),
          Paint()..color = Colors.black.withValues(alpha: 0.45),
        );
      }
    }

    // 2. Transform Vertices to Camera Space
    final camVerts = List<List<double>>.filled(mesh.vertices.length, const [0, 0, 0], growable: false);
    final worldNormals = List<List<double>>.filled(mesh.vertices.length, const [0, 0, 0], growable: false);

    for (int i = 0; i < mesh.vertices.length; i++) {
      final v = mesh.vertices[i];

      // Model space -> World space
      final mx = (v.x * cosYaw - v.z * sinYaw) * scale + worldX;
      final my = v.y * scale + worldY;
      final mz = (v.x * sinYaw + v.z * cosYaw) * scale + worldZ;

      // Normal rotation
      final nx = v.nx * cosYaw - v.nz * sinYaw;
      final ny = v.ny;
      final nz = v.nx * sinYaw + v.nz * cosYaw;
      worldNormals[i] = [nx, ny, nz];

      // World space -> Camera space
      final dx = mx - camera.x;
      final dy = my - camera.y;
      final dz = mz - camera.z;

      final cx = dx * cosCamYaw - dz * sinCamYaw;
      final cz = dx * sinCamYaw + dz * cosCamYaw;
      final cy = dy * cosCamPitch - cz * sinCamPitch;
      final finalZ = dy * sinCamPitch + cz * cosCamPitch;

      camVerts[i] = [cx, cy, finalZ];
    }

    // 3. Project and Shade Triangles
    final polygonsToDraw = <ProjectedPoly>[];

    for (final face in mesh.faces) {
      if (face.v0 >= camVerts.length || face.v1 >= camVerts.length || face.v2 >= camVerts.length) {
        continue;
      }

      final c0 = camVerts[face.v0];
      final c1 = camVerts[face.v1];
      final c2 = camVerts[face.v2];

      // Near plane clipping
      if (c0[2] < _nearPlane || c1[2] < _nearPlane || c2[2] < _nearPlane) {
        continue;
      }

      // Project vertices to Screen Coordinates
      final s0 = Offset(centerX + (c0[0] / c0[2]) * focalLength, centerY - (c0[1] / c0[2]) * focalLength);
      final s1 = Offset(centerX + (c1[0] / c1[2]) * focalLength, centerY - (c1[1] / c1[2]) * focalLength);
      final s2 = Offset(centerX + (c2[0] / c2[2]) * focalLength, centerY - (c2[1] / c2[2]) * focalLength);

      // Backface Culling (2D Cross Product)
      final cross = (s1.dx - s0.dx) * (s2.dy - s0.dy) - (s1.dy - s0.dy) * (s2.dx - s0.dx);
      if (cross <= 0.0) {
        continue;
      }

      // Calculate Lighting from Average Vertex Normal
      final n0 = worldNormals[face.v0];
      final n1 = worldNormals[face.v1];
      final n2 = worldNormals[face.v2];
      final avgNx = (n0[0] + n1[0] + n2[0]) / 3.0;
      final avgNy = (n0[1] + n1[1] + n2[1]) / 3.0;
      final avgNz = (n0[2] + n1[2] + n2[2]) / 3.0;

      final nDotL = math.max(0.0, avgNx * _sunDir[0] + avgNy * _sunDir[1] + avgNz * _sunDir[2]);
      final lightIntensity = (0.28 + 0.72 * nDotL).clamp(0.0, 1.0);

      final r = (primaryCol.r * 255.0 * lightIntensity).toInt().clamp(0, 255);
      final g = (primaryCol.g * 255.0 * lightIntensity).toInt().clamp(0, 255);
      final b = (primaryCol.b * 255.0 * lightIntensity).toInt().clamp(0, 255);
      final shadedColor = Color.fromARGB(255, r, g, b);

      final avgDepth = (c0[2] + c1[2] + c2[2]) / 3.0;

      polygonsToDraw.add(
        ProjectedPoly(
          points: [s0, s1, s2],
          depth: avgDepth,
          color: shadedColor,
          edgeColor: accentCol.withValues(alpha: 0.25),
        ),
      );
    }

    // 4. Depth Sort (Painter's Algorithm: Draw farthest polygons first)
    polygonsToDraw.sort((a, b) => b.depth.compareTo(a.depth));

    // 5. Draw Shaded Polygons
    final fillPaint = Paint()..style = PaintingStyle.fill;
    final path = Path();

    for (final poly in polygonsToDraw) {
      path.reset();
      path.moveTo(poly.points[0].dx, poly.points[0].dy);
      path.lineTo(poly.points[1].dx, poly.points[1].dy);
      path.lineTo(poly.points[2].dx, poly.points[2].dy);
      path.close();

      fillPaint.color = poly.color;
      canvas.drawPath(path, fillPaint);
    }
  }
}
