import 'dart:math' as math;
import 'fluonder_coordinates.dart';

/// Celestial astronomy and solar terminator calculations for the Fluonder planetary engine.
class FluonderAstronomy {
  /// Computes the subsolar latitude and longitude (the point directly beneath the Sun)
  /// for a given UTC timestamp.
  static FluonderGeodetic calculateSubsolarPoint(DateTime utcTime) {
    // Days since J2000.0 (January 1, 2000, 12:00 UTC)
    final d = (utcTime.millisecondsSinceEpoch / 86400000.0) - 10957.5;

    // Mean anomaly of the Sun (degrees)
    final g = (357.529 + 0.98560028 * d) % 360.0;
    final gRad = g * (math.pi / 180.0);

    // Mean longitude of the Sun (degrees)
    final q = (280.459 + 0.98564736 * d) % 360.0;

    // Apparent ecliptic longitude of the Sun (degrees)
    final lambda =
        q + 1.915 * math.sin(gRad) + 0.020 * math.sin(2.0 * gRad);
    final lambdaRad = lambda * (math.pi / 180.0);

    // Obliquity of the ecliptic (degrees)
    final epsilon = 23.439 - 0.00000036 * d;
    final epsilonRad = epsilon * (math.pi / 180.0);

    // Solar Declination (degrees)
    final sinDeclination = math.sin(epsilonRad) * math.sin(lambdaRad);
    final declinationRad = math.asin(sinDeclination);
    final subsolarLat = declinationRad * (180.0 / math.pi);

    // Greenwich Hour Angle (GHA) of the Sun in degrees
    final hourFrac = utcTime.hour +
        (utcTime.minute / 60.0) +
        (utcTime.second / 3600.0) +
        (utcTime.millisecond / 3600000.0);
    final subsolarLon = (180.0 - (hourFrac * 15.0)) % 360.0;
    final normalizedLon = subsolarLon > 180.0 ? subsolarLon - 360.0 : subsolarLon;

    return FluonderGeodetic(
      latitude: subsolarLat,
      longitude: normalizedLon,
      altitudeMeters: 0.0,
    );
  }

  /// Calculates the solar elevation angle in degrees for a given location and UTC time.
  /// > 0° = Daylight
  /// 0° to -6° = Civil Twilight
  /// < -6° = Night
  static double getSolarElevationAngle(FluonderGeodetic location, DateTime utcTime) {
    final subsolar = calculateSubsolarPoint(utcTime);

    final latRad = location.latitude * (math.pi / 180.0);
    final subLatRad = subsolar.latitude * (math.pi / 180.0);
    final dLonRad = (location.longitude - subsolar.longitude) * (math.pi / 180.0);

    final sinElevation = math.sin(latRad) * math.sin(subLatRad) +
        math.cos(latRad) * math.cos(subLatRad) * math.cos(dLonRad);

    return math.asin(sinElevation.clamp(-1.0, 1.0)) * (180.0 / math.pi);
  }

  /// Evaluates whether a location on the Fluonder is currently illuminated by daylight.
  static bool isDaylight(FluonderGeodetic location, [DateTime? utcTime]) {
    final time = utcTime ?? DateTime.now().toUtc();
    return getSolarElevationAngle(location, time) > 0.0;
  }
}
