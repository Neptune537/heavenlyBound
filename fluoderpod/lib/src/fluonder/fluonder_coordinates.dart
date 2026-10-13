import 'dart:math' as math;

/// Earth reference parameters based on the WGS-84 standard ellipsoid.
class Wgs84 {
  /// Semi-major axis in meters (equatorial radius).
  static const double a = 6378137.0;

  /// Reciprocal of flattening.
  static const double fInv = 298.257223563;

  /// Flattening: f = 1 / fInv.
  static const double f = 1.0 / fInv;

  /// Semi-minor axis in meters (polar radius): b = a * (1 - f).
  static const double b = a * (1.0 - f);

  /// First eccentricity squared: e^2 = 2f - f^2.
  static const double e2 = (2.0 * f) - (f * f);

  /// Second eccentricity squared: e'^2 = (a^2 - b^2) / b^2.
  static const double ePrime2 = (a * a - b * b) / (b * b);
}

/// 64-bit Earth-Centered, Earth-Fixed (ECEF) Cartesian coordinate vector.
/// Represents physical 3D spatial points from deep planetary orbit (10^7m)
/// to sub-meter surface precision (10^-1m).
class FluonderEcef {
  final double x;
  final double y;
  final double z;

  const FluonderEcef(this.x, this.y, this.z);

  /// Vector length from planetary center (meters).
  double get magnitude => math.sqrt(x * x + y * y + z * z);

  /// Converts this ECEF position to geodetic latitude, longitude, and ellipsoidal altitude.
  FluonderGeodetic toGeodetic() {
    final p = math.sqrt(x * x + y * y);
    if (p < 1e-6) {
      final lat = z > 0 ? 90.0 : -90.0;
      final alt = z.abs() - Wgs84.b;
      return FluonderGeodetic(latitude: lat, longitude: 0.0, altitudeMeters: alt);
    }

    // Bowring's closed-form algorithm
    final theta = math.atan2(z * Wgs84.a, p * Wgs84.b);
    final sinTheta = math.sin(theta);
    final cosTheta = math.cos(theta);

    final latRad = math.atan2(
      z + Wgs84.ePrime2 * Wgs84.b * sinTheta * sinTheta * sinTheta,
      p - Wgs84.e2 * Wgs84.a * cosTheta * cosTheta * cosTheta,
    );
    final lonRad = math.atan2(y, x);

    final sinLat = math.sin(latRad);
    final n = Wgs84.a / math.sqrt(1.0 - Wgs84.e2 * sinLat * sinLat);
    final alt = (p / math.cos(latRad)) - n;

    return FluonderGeodetic(
      latitude: latRad * (180.0 / math.pi),
      longitude: lonRad * (180.0 / math.pi),
      altitudeMeters: alt,
    );
  }

  /// Transforms ECEF coordinate into a camera-relative float32 offset
  /// to eliminate float jitter during high-zoom rendering.
  List<double> toCameraRelative(FluonderEcef cameraEcef) {
    return [
      x - cameraEcef.x,
      y - cameraEcef.y,
      z - cameraEcef.z,
    ];
  }

  FluonderEcef operator +(FluonderEcef other) =>
      FluonderEcef(x + other.x, y + other.y, z + other.z);

  FluonderEcef operator -(FluonderEcef other) =>
      FluonderEcef(x - other.x, y - other.y, z - other.z);

  FluonderEcef scale(double factor) =>
      FluonderEcef(x * factor, y * factor, z * factor);

  @override
  String toString() =>
      'FluonderEcef(x: ${x.toStringAsFixed(1)}, y: ${y.toStringAsFixed(1)}, z: ${z.toStringAsFixed(1)})';
}

/// Geodetic coordinates (latitude, longitude, altitude) on the WGS-84 reference ellipsoid.
class FluonderGeodetic {
  final double latitude;
  final double longitude;
  final double altitudeMeters;

  const FluonderGeodetic({
    required this.latitude,
    required this.longitude,
    this.altitudeMeters = 0.0,
  });

  /// Converts geodetic latitude/longitude/altitude to 64-bit ECEF Cartesian vector.
  FluonderEcef toEcef() {
    final latRad = latitude * (math.pi / 180.0);
    final lonRad = longitude * (math.pi / 180.0);

    final sinLat = math.sin(latRad);
    final cosLat = math.cos(latRad);
    final sinLon = math.sin(lonRad);
    final cosLon = math.cos(lonRad);

    // Prime vertical radius of curvature
    final n = Wgs84.a / math.sqrt(1.0 - Wgs84.e2 * sinLat * sinLat);

    final x = (n + altitudeMeters) * cosLat * cosLon;
    final y = (n + altitudeMeters) * cosLat * sinLon;
    final z = (n * (1.0 - Wgs84.e2) + altitudeMeters) * sinLat;

    return FluonderEcef(x, y, z);
  }

  /// Calculates the Haversine great-circle distance to another geodetic point in meters.
  double distanceTo(FluonderGeodetic other) {
    const r = Wgs84.a;
    final dLat = (other.latitude - latitude) * (math.pi / 180.0);
    final dLon = (other.longitude - longitude) * (math.pi / 180.0);
    final lat1 = latitude * (math.pi / 180.0);
    final lat2 = other.latitude * (math.pi / 180.0);

    final a = math.sin(dLat / 2) * math.sin(dLat / 2) +
        math.sin(dLon / 2) *
            math.sin(dLon / 2) *
            math.cos(lat1) *
            math.cos(lat2);
    final c = 2 * math.atan2(math.sqrt(a), math.sqrt(1 - a));
    return r * c;
  }

  /// Spherical linear interpolation along the great-circle arc between two coordinates.
  static FluonderGeodetic interpolateGreatCircle(
    FluonderGeodetic from,
    FluonderGeodetic to,
    double fraction,
  ) {
    final f = fraction.clamp(0.0, 1.0);
    final lat1 = from.latitude * (math.pi / 180.0);
    final lon1 = from.longitude * (math.pi / 180.0);
    final lat2 = to.latitude * (math.pi / 180.0);
    final lon2 = to.longitude * (math.pi / 180.0);

    final dLon = lon2 - lon1;
    final d = math.acos(math.sin(lat1) * math.sin(lat2) +
        math.cos(lat1) * math.cos(lat2) * math.cos(dLon));

    if (d.abs() < 1e-6) {
      final alt = from.altitudeMeters +
          (to.altitudeMeters - from.altitudeMeters) * f;
      return FluonderGeodetic(
        latitude: from.latitude,
        longitude: from.longitude,
        altitudeMeters: alt,
      );
    }

    final sinD = math.sin(d);
    final a = math.sin((1.0 - f) * d) / sinD;
    final b = math.sin(f * d) / sinD;

    final x = a * math.cos(lat1) * math.cos(lon1) +
        b * math.cos(lat2) * math.cos(lon2);
    final y = a * math.cos(lat1) * math.sin(lon1) +
        b * math.cos(lat2) * math.sin(lon2);
    final z = a * math.sin(lat1) + b * math.sin(lat2);

    final latOut = math.atan2(z, math.sqrt(x * x + y * y));
    final lonOut = math.atan2(y, x);
    final altOut = from.altitudeMeters +
        (to.altitudeMeters - from.altitudeMeters) * f;

    return FluonderGeodetic(
      latitude: latOut * (180.0 / math.pi),
      longitude: lonOut * (180.0 / math.pi),
      altitudeMeters: altOut,
    );
  }

  @override
  String toString() =>
      'FluonderGeodetic(lat: ${latitude.toStringAsFixed(4)}°, lon: ${longitude.toStringAsFixed(4)}°, alt: ${altitudeMeters.toStringAsFixed(1)}m)';
}
