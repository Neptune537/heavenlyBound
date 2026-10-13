import 'dart:math' as math;
import 'fluonder_coordinates.dart';
import 'fluonder_astronomy.dart';

/// Camera scale and perspective state for the Fluonder planetary engine.
enum FluonderScaleLevel {
  orbital(10000000.0, 'Planetary Orbit'), // 10^7 m
  mesosphere(1000000.0, 'Mesosphere & Logistics Corridors'), // 10^6 m
  regional(100000.0, 'Regional & Forward Operating Bases'), // 10^5 m
  tactical(10000.0, 'Tactical Airspace & OpenSky'), // 10^4 m
  local(1000.0, 'Ground / Surface Level'); // 10^3 m

  final double altitudeMeters;
  final String label;
  const FluonderScaleLevel(this.altitudeMeters, this.label);
}

/// Fluonder camera viewing state in spherical and ECEF coordinates.
class FluonderCameraState {
  /// Target center latitude on the planet (degrees).
  final double centerLatitude;

  /// Target center longitude on the planet (degrees).
  final double centerLongitude;

  /// Camera viewing altitude in meters.
  final double altitudeMeters;

  /// Pitch / tilt angle in radians (0 = top-down / nadir).
  final double pitchAngle;

  /// Rotation / yaw angle in radians.
  final double yawAngle;

  const FluonderCameraState({
    this.centerLatitude = 20.0,
    this.centerLongitude = 0.0,
    this.altitudeMeters = 10000000.0,
    this.pitchAngle = 0.35,
    this.yawAngle = 0.0,
  });

  FluonderGeodetic get targetGeodetic => FluonderGeodetic(
        latitude: centerLatitude,
        longitude: centerLongitude,
        altitudeMeters: 0.0,
      );

  FluonderEcef get targetEcef => targetGeodetic.toEcef();

  FluonderScaleLevel get currentScaleLevel {
    if (altitudeMeters >= 5000000.0) return FluonderScaleLevel.orbital;
    if (altitudeMeters >= 500000.0) return FluonderScaleLevel.mesosphere;
    if (altitudeMeters >= 50000.0) return FluonderScaleLevel.regional;
    if (altitudeMeters >= 5000.0) return FluonderScaleLevel.tactical;
    return FluonderScaleLevel.local;
  }

  FluonderCameraState copyWith({
    double? centerLatitude,
    double? centerLongitude,
    double? altitudeMeters,
    double? pitchAngle,
    double? yawAngle,
  }) {
    return FluonderCameraState(
      centerLatitude: centerLatitude ?? this.centerLatitude,
      centerLongitude: centerLongitude ?? this.centerLongitude,
      altitudeMeters: altitudeMeters ?? this.altitudeMeters,
      pitchAngle: pitchAngle ?? this.pitchAngle,
      yawAngle: yawAngle ?? this.yawAngle,
    );
  }
}

/// Core simulation engine encapsulating planetary transforms and projections.
class FluonderEngine {
  FluonderCameraState camera;
  DateTime currentUtcTime;

  FluonderEngine({
    FluonderCameraState? initialCamera,
    DateTime? initialTime,
  })  : camera = initialCamera ?? const FluonderCameraState(),
        currentUtcTime = initialTime ?? DateTime.now().toUtc();

  /// Subsolar location for the active simulation time.
  FluonderGeodetic get subsolarPoint =>
      FluonderAstronomy.calculateSubsolarPoint(currentUtcTime);

  /// Projects a geodetic point (lat/lon/alt) into normalized 2D screen viewport coordinates [-1.0 .. 1.0].
  /// Returns `null` if the point is occluded on the back face of the planetary sphere.
  math.Point<double>? projectToViewport(
    FluonderGeodetic geodetic,
    double viewportRadius,
  ) {
    final latRad = geodetic.latitude * (math.pi / 180.0);
    final lonRad = geodetic.longitude * (math.pi / 180.0);

    // Apply camera yaw / longitude rotation
    final rotLon = lonRad + camera.yawAngle;

    // Spherical coordinates with altitude scaling
    final r = 1.0 + (geodetic.altitudeMeters / Wgs84.a).clamp(0.0, 0.5);
    final x = r * math.cos(latRad) * math.sin(rotLon);
    final y = r * math.sin(latRad);
    final z = r * math.cos(latRad) * math.cos(rotLon);

    // Apply camera pitch (tilt around X axis)
    final cosP = math.cos(camera.pitchAngle);
    final sinP = math.sin(camera.pitchAngle);

    final yRot = y * cosP - z * sinP;
    final zRot = y * sinP + z * cosP;

    // Occlusion test: back-facing sphere cull
    if (zRot < -0.05) {
      return null;
    }

    return math.Point<double>(
      x * viewportRadius,
      -yRot * viewportRadius,
    );
  }
}
