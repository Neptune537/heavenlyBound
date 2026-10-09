import 'dart:math' as math;

/// Physical astronomy engine computing the real-time subsolar point,
/// solar terminator (day/night shadow boundary), and nighttime city light webs.
class AstronomyEngine {
  /// Computes the subsolar latitude (declination) and longitude (hour angle)
  /// given a specific UTC [DateTime].
  static ({double lat, double lon}) getSubsolarPoint([DateTime? time]) {
    final now = (time ?? DateTime.now()).toUtc();
    final dayOfYear = _getDayOfYear(now);

    // Approximate solar declination in radians (-23.44° to +23.44°)
    final declinationDeg = -23.44 * math.cos((2 * math.pi / 365.25) * (dayOfYear + 10));
    final declinationRad = declinationDeg * math.pi / 180.0;

    // Solar longitude: Greenwich Noon is 0°. Earth rotates 15° per hour.
    final utcHours = now.hour + now.minute / 60.0 + now.second / 3600.0;
    final solarLonDeg = -((utcHours - 12.0) * 15.0);
    final normalizedLonDeg = ((solarLonDeg + 180.0) % 360.0) - 180.0;
    final solarLonRad = normalizedLonDeg * math.pi / 180.0;

    return (lat: declinationRad, lon: solarLonRad);
  }

  /// Calculates cosine of the solar zenith angle for a point at [lat], [lon] in radians.
  /// Return value > 0 means daylight; < 0 means night; near 0 is twilight.
  static double getSolarIntensity(double lat, double lon, double sunLat, double sunLon) {
    final sinLat1 = math.sin(lat);
    final sinLat2 = math.sin(sunLat);
    final cosLat1 = math.cos(lat);
    final cosLat2 = math.cos(sunLat);
    final cosDLon = math.cos(lon - sunLon);

    return (sinLat1 * sinLat2) + (cosLat1 * cosLat2 * cosDLon);
  }

  /// Major global metropolitan clusters illuminated on the night side of the Fluonder.
  static const List<CityCluster> nightCities = [
    // Europe
    CityCluster(name: "London", latDeg: 51.5, lonDeg: -0.1, intensity: 1.0),
    CityCluster(name: "Paris", latDeg: 48.8, lonDeg: 2.3, intensity: 0.95),
    CityCluster(name: "Frankfurt", latDeg: 50.1, lonDeg: 8.6, intensity: 0.9),
    CityCluster(name: "Madrid", latDeg: 40.4, lonDeg: -3.7, intensity: 0.85),
    // North America
    CityCluster(name: "New York", latDeg: 40.7, lonDeg: -74.0, intensity: 1.0),
    CityCluster(name: "Chicago", latDeg: 41.8, lonDeg: -87.6, intensity: 0.85),
    CityCluster(name: "Los Angeles", latDeg: 34.0, lonDeg: -118.2, intensity: 0.95),
    CityCluster(name: "San Francisco", latDeg: 37.7, lonDeg: -122.4, intensity: 0.9),
    // Asia
    CityCluster(name: "Tokyo", latDeg: 35.6, lonDeg: 139.6, intensity: 1.0),
    CityCluster(name: "Seoul", latDeg: 37.5, lonDeg: 126.9, intensity: 0.95),
    CityCluster(name: "Shanghai", latDeg: 31.2, lonDeg: 121.4, intensity: 1.0),
    CityCluster(name: "Singapore", latDeg: 1.3, lonDeg: 103.8, intensity: 0.9),
    CityCluster(name: "Dubai", latDeg: 25.2, lonDeg: 55.2, intensity: 0.95),
    // South America & Africa & Oceania
    CityCluster(name: "São Paulo", latDeg: -23.5, lonDeg: -46.6, intensity: 0.85),
    CityCluster(name: "Cairo", latDeg: 30.0, lonDeg: 31.2, intensity: 0.8),
    CityCluster(name: "Sydney", latDeg: -33.8, lonDeg: 151.2, intensity: 0.85),
  ];

  static int _getDayOfYear(DateTime date) {
    return date.difference(DateTime.utc(date.year, 1, 1)).inDays + 1;
  }
}

class CityCluster {
  final String name;
  final double latDeg;
  final double lonDeg;
  final double intensity;

  const CityCluster({
    required this.name,
    required this.latDeg,
    required this.lonDeg,
    required this.intensity,
  });

  double get latRad => latDeg * math.pi / 180.0;
  double get lonRad => lonDeg * math.pi / 180.0;
}
