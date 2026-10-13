import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'fluonder_engine.dart';

import 'geojson_parser.dart';
import 'natural_earth_data.dart';

/// Visual styling configuration for the Celestia-Punk Hologram vector map.
class CelestiaPunkMapStyle {
  /// Color of continent and island coastline vector lines.
  final Color coastlineColor;

  /// Glow aura color painted behind coastline vectors.
  final Color coastlineGlowColor;

  /// Width of coastline vector stroke.
  final double coastlineWidth;

  /// Translucent fill color for continental landmasses.
  final Color landFillColor;

  /// Holographic coordinate grid line color.
  final Color gridColor;

  /// Grid line stroke width.
  final double gridWidth;

  /// Enable luminescent phosphor emission on the night side of the planet.
  final bool enableNightPhosphor;

  /// Phosphor accent color on the dark hemisphere.
  final Color nightPhosphorColor;

  const CelestiaPunkMapStyle({
    this.coastlineColor = const Color(0xFF00FFFF),
    this.coastlineGlowColor = const Color(0x5500FFFF),
    this.coastlineWidth = 1.2,
    this.landFillColor = const Color(0x1400FFFF),
    this.gridColor = const Color(0x1A00FFFF),
    this.gridWidth = 0.8,
    this.enableNightPhosphor = true,
    this.nightPhosphorColor = const Color(0x2200E5FF),
  });

  CelestiaPunkMapStyle copyWith({
    Color? coastlineColor,
    Color? coastlineGlowColor,
    double? coastlineWidth,
    Color? landFillColor,
    Color? gridColor,
    double? gridWidth,
    bool? enableNightPhosphor,
    Color? nightPhosphorColor,
  }) {
    return CelestiaPunkMapStyle(
      coastlineColor: coastlineColor ?? this.coastlineColor,
      coastlineGlowColor: coastlineGlowColor ?? this.coastlineGlowColor,
      coastlineWidth: coastlineWidth ?? this.coastlineWidth,
      landFillColor: landFillColor ?? this.landFillColor,
      gridColor: gridColor ?? this.gridColor,
      gridWidth: gridWidth ?? this.gridWidth,
      enableNightPhosphor: enableNightPhosphor ?? this.enableNightPhosphor,
      nightPhosphorColor: nightPhosphorColor ?? this.nightPhosphorColor,
    );
  }
}

/// High-resolution vector map renderer for Fluonder planetary globes.
/// Converts geographic GeoJSON/TopoJSON coordinates to projected spherical viewport canvas paths.
class FluonderVectorRenderer {
  final GeoVectorDataset dataset;
  final CelestiaPunkMapStyle style;

  FluonderVectorRenderer({
    GeoVectorDataset? dataset,
    this.style = const CelestiaPunkMapStyle(),
  }) : dataset = dataset ?? NaturalEarth110mData.dataset;

  /// Renders the vector dataset onto the canvas given the camera engine and viewport bounds.
  void render({
    required Canvas canvas,
    required Offset center,
    required double radius,
    required FluonderEngine engine,
    double pulsePhase = 0.0,
  }) {
    // 1. Setup Paints
    final glowPaint = Paint()
      ..color = style.coastlineGlowColor.withValues(
        alpha: (style.coastlineGlowColor.a * (0.8 + 0.2 * math.sin(pulsePhase * math.pi * 2))).clamp(0.0, 1.0),
      )
      ..style = PaintingStyle.stroke
      ..strokeWidth = style.coastlineWidth * 2.5
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 2.0);

    final strokePaint = Paint()
      ..color = style.coastlineColor
      ..style = PaintingStyle.stroke
      ..strokeWidth = style.coastlineWidth;

    final fillPaint = Paint()
      ..color = style.landFillColor
      ..style = PaintingStyle.fill;

    // 2. Precompute camera rotation matrix once per frame (Zero trig in vertex loop!)
    final yaw = engine.camera.yawAngle;
    final pitch = engine.camera.pitchAngle;
    final cosYaw = math.cos(yaw);
    final sinYaw = math.sin(yaw);
    final cosPitch = math.cos(pitch);
    final sinPitch = math.sin(pitch);

    // 3. Iterate through features and polygons
    for (final feature in dataset.features) {
      for (final poly in feature.polygons) {
        _renderPolygonFast(
          canvas: canvas,
          polygon: poly,
          center: center,
          radius: radius,
          cosYaw: cosYaw,
          sinYaw: sinYaw,
          cosPitch: cosPitch,
          sinPitch: sinPitch,
          glowPaint: glowPaint,
          strokePaint: strokePaint,
          fillPaint: fillPaint,
        );
      }
    }
  }

  void _renderPolygonFast({
    required Canvas canvas,
    required GeoPolygon polygon,
    required Offset center,
    required double radius,
    required double cosYaw,
    required double sinYaw,
    required double cosPitch,
    required double sinPitch,
    required Paint glowPaint,
    required Paint strokePaint,
    required Paint fillPaint,
  }) {
    // O(1) Bounding sphere occlusion test: cull polygon if back-facing
    final bc = polygon.boundingCenter;
    final bcZtemp = bc.z * cosYaw - bc.x * sinYaw;
    final bcZ = bc.y * sinPitch + bcZtemp * cosPitch;

    // If bounding sphere is entirely behind the horizon, reject entire polygon
    if (polygon.boundingAngularRadius < 1.4 && bcZ < -math.sin(polygon.boundingAngularRadius) - 0.05) {
      return;
    }

    final uvs = polygon.unitVectors;
    final count = uvs.length;
    if (count < 3) return;

    final strokePath = Path();
    final fillPath = Path();

    bool inSegment = false;
    Offset? firstVisible;
    int visibleCount = 0;

    for (var i = 0; i < count; i++) {
      final v = uvs[i];
      // Fast matrix rotation: R_pitch * R_yaw * v
      final vx = v.x * cosYaw + v.z * sinYaw;
      final vzTemp = v.z * cosYaw - v.x * sinYaw;
      final vy = v.y * cosPitch - vzTemp * sinPitch;
      final vz = v.y * sinPitch + vzTemp * cosPitch;

      if (vz >= -0.05) {
        visibleCount++;
        final px = center.dx + vx * radius;
        final py = center.dy - vy * radius;

        if (!inSegment) {
          strokePath.moveTo(px, py);
          if (firstVisible == null) {
            firstVisible = Offset(px, py);
            fillPath.moveTo(px, py);
          } else {
            fillPath.lineTo(px, py);
          }
          inSegment = true;
        } else {
          strokePath.lineTo(px, py);
          fillPath.lineTo(px, py);
        }
      } else {
        inSegment = false;
      }
    }

    if (visibleCount == 0) return;

    // Fill polygon interior with holographic phosphor if largely visible
    if (visibleCount >= count * 0.45) {
      fillPath.close();
      canvas.drawPath(fillPath, fillPaint);
    }

    // Draw glowing holographic wireframe coastline
    canvas.drawPath(strokePath, glowPaint);
    canvas.drawPath(strokePath, strokePaint);
  }
}
