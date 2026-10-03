// lib/engine_3d/mesh_3d.dart
import 'dart:math' as math;
import 'package:flutter/material.dart';

/// Represents a 3D Vertex with position, normal, and texture coordinates.
class Vertex3D {
  final double x;
  final double y;
  final double z;
  final double nx;
  final double ny;
  final double nz;
  final double u;
  final double v;

  const Vertex3D({
    required this.x,
    required this.y,
    required this.z,
    this.nx = 0.0,
    this.ny = 1.0,
    this.nz = 0.0,
    this.u = 0.0,
    this.v = 0.0,
  });

  Vertex3D transformed(double tx, double ty, double tz, double scale, double yaw) {
    final cosY = math.cos(yaw);
    final sinY = math.sin(yaw);
    final rx = (x * cosY - z * sinY) * scale + tx;
    final ry = y * scale + ty;
    final rz = (x * sinY + z * cosY) * scale + tz;
    return Vertex3D(x: rx, y: ry, z: rz, nx: nx, ny: ny, nz: nz, u: u, v: v);
  }
}

/// Represents a 3-vertex polygon face in 3D space.
class Face3D {
  final int v0;
  final int v1;
  final int v2;
  final Color? color;

  const Face3D(this.v0, this.v1, this.v2, [this.color]);
}

/// Core 3D Mesh object representing converted Beyond All Reason / Fluorescent 3D units.
class Mesh3D {
  final String name;
  final List<Vertex3D> vertices;
  final List<Face3D> faces;
  final double radius;
  final double height;
  final Color primaryColor;
  final Color accentColor;

  const Mesh3D({
    required this.name,
    required this.vertices,
    required this.faces,
    this.radius = 20.0,
    this.height = 30.0,
    this.primaryColor = const Color(0xFF37474F),
    this.accentColor = const Color(0xFF00E5FF),
  });

  /// Parse from Wavefront OBJ string format
  factory Mesh3D.fromObj(
    String name,
    String objString, {
    Color primaryColor = const Color(0xFF37474F),
    Color accentColor = const Color(0xFF00E5FF),
  }) {
    final positions = <List<double>>[];
    final normals = <List<double>>[];
    final uvs = <List<double>>[];
    final verts = <Vertex3D>[];
    final faces = <Face3D>[];

    final lines = objString.split('\n');
    for (final rawLine in lines) {
      final line = rawLine.trim();
      if (line.isEmpty || line.startsWith('#')) continue;

      final parts = line.split(RegExp(r'\s+'));
      if (parts.isEmpty) continue;

      if (parts[0] == 'v' && parts.length >= 4) {
        positions.add([
          double.tryParse(parts[1]) ?? 0.0,
          double.tryParse(parts[2]) ?? 0.0,
          double.tryParse(parts[3]) ?? 0.0,
        ]);
      } else if (parts[0] == 'vn' && parts.length >= 4) {
        normals.add([
          double.tryParse(parts[1]) ?? 0.0,
          double.tryParse(parts[2]) ?? 0.0,
          double.tryParse(parts[3]) ?? 0.0,
        ]);
      } else if (parts[0] == 'vt' && parts.length >= 3) {
        uvs.add([
          double.tryParse(parts[1]) ?? 0.0,
          double.tryParse(parts[2]) ?? 0.0,
        ]);
      } else if (parts[0] == 'f' && parts.length >= 4) {
        final fIndices = <int>[];
        for (int i = 1; i <= 3; i++) {
          final facePart = parts[i].split('/');
          final vIdx = (int.tryParse(facePart[0]) ?? 1) - 1;
          
          double nx = 0.0, ny = 1.0, nz = 0.0;
          if (facePart.length >= 3 && facePart[2].isNotEmpty) {
            final vnIdx = (int.tryParse(facePart[2]) ?? 1) - 1;
            if (vnIdx >= 0 && vnIdx < normals.length) {
              nx = normals[vnIdx][0];
              ny = normals[vnIdx][1];
              nz = normals[vnIdx][2];
            }
          }
          
          double u = 0.0, v = 0.0;
          if (facePart.length >= 2 && facePart[1].isNotEmpty) {
            final vtIdx = (int.tryParse(facePart[1]) ?? 1) - 1;
            if (vtIdx >= 0 && vtIdx < uvs.length) {
              u = uvs[vtIdx][0];
              v = uvs[vtIdx][1];
            }
          }

          if (vIdx >= 0 && vIdx < positions.length) {
            final pos = positions[vIdx];
            verts.add(Vertex3D(x: pos[0], y: pos[1], z: pos[2], nx: nx, ny: ny, nz: nz, u: u, v: v));
            fIndices.add(verts.length - 1);
          }
        }
        if (fIndices.length == 3) {
          faces.add(Face3D(fIndices[0], fIndices[1], fIndices[2]));
        }
      }
    }

    return Mesh3D(
      name: name,
      vertices: verts,
      faces: faces,
      primaryColor: primaryColor,
      accentColor: accentColor,
    );
  }
}
