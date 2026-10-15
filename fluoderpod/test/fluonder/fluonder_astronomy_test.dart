import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('FluonderAstronomy Tool Tests', () {
    test('calculateSubsolarPoint solar declination across seasonal solstices and equinoxes', () {
      // 1. Summer Solstice (around June 21): subsolar lat ~ +23.4°
      final summerSolstice = DateTime.utc(2026, 6, 21, 12, 0, 0);
      final summerPoint = FluonderAstronomy.calculateSubsolarPoint(summerSolstice);
      expect(summerPoint.latitude, closeTo(23.44, 1.0));
      expect(summerPoint.longitude, closeTo(0.0, 5.0)); // 12:00 UTC = noon near longitude 0°

      // 2. Winter Solstice (around Dec 21): subsolar lat ~ -23.4°
      final winterSolstice = DateTime.utc(2026, 12, 21, 12, 0, 0);
      final winterPoint = FluonderAstronomy.calculateSubsolarPoint(winterSolstice);
      expect(winterPoint.latitude, closeTo(-23.44, 1.0));
      expect(winterPoint.longitude, closeTo(0.0, 5.0));

      // 3. Vernal Equinox (around March 20): subsolar lat ~ 0°
      final vernalEquinox = DateTime.utc(2026, 3, 20, 12, 0, 0);
      final vernalPoint = FluonderAstronomy.calculateSubsolarPoint(vernalEquinox);
      expect(vernalPoint.latitude, closeTo(0.0, 1.5));

      // 4. Autumnal Equinox (around Sept 22): subsolar lat ~ 0°
      final autumnalEquinox = DateTime.utc(2026, 9, 22, 12, 0, 0);
      final autumnalPoint = FluonderAstronomy.calculateSubsolarPoint(autumnalEquinox);
      expect(autumnalPoint.latitude, closeTo(0.0, 1.5));
    });

    test('calculateSubsolarPoint diurnal rotation tracking (00:00 vs 12:00 UTC)', () {
      // At 00:00 UTC, the sun is over the antimeridian (longitude ~ 180° / -180°)
      final midnightUtc = DateTime.utc(2026, 6, 21, 0, 0, 0);
      final midnightPoint = FluonderAstronomy.calculateSubsolarPoint(midnightUtc);
      expect(midnightPoint.longitude.abs(), closeTo(180.0, 5.0));

      // At 06:00 UTC, the sun has rotated 90° East (longitude ~ 90° East)
      final morningUtc = DateTime.utc(2026, 6, 21, 6, 0, 0);
      final morningPoint = FluonderAstronomy.calculateSubsolarPoint(morningUtc);
      expect(morningPoint.longitude, closeTo(90.0, 5.0));
    });

    test('getSolarElevationAngle distinguishes noon daylight, twilight, and night', () {
      final utcNoon = DateTime.utc(2026, 6, 21, 12, 0, 0);

      // Cairo (Lat 30°, Lon 31° East): high in sky at ~14:00 local time
      const cairo = FluonderGeodetic(latitude: 30.0444, longitude: 31.2357);
      final cairoAngle = FluonderAstronomy.getSolarElevationAngle(cairo, utcNoon);
      expect(cairoAngle, greaterThan(60.0));

      // Tokyo (Lat 35.6762, Lon 139.6503): midnight in Tokyo at 12:00 UTC
      const tokyo = FluonderGeodetic(latitude: 35.6762, longitude: 139.6503);
      final tokyoAngle = FluonderAstronomy.getSolarElevationAngle(tokyo, utcNoon);
      expect(tokyoAngle, lessThan(-6.0)); // Deep night (< -6°)
    });

    test('isDaylight boolean flag evaluates illuminated hemisphere accurately', () {
      final utcNoon = DateTime.utc(2026, 6, 21, 12, 0, 0);

      const london = FluonderGeodetic(latitude: 51.5074, longitude: -0.1278);
      expect(FluonderAstronomy.isDaylight(london, utcNoon), isTrue);

      const newZealand = FluonderGeodetic(latitude: -41.2865, longitude: 174.7762);
      expect(FluonderAstronomy.isDaylight(newZealand, utcNoon), isFalse);
    });
  });
}
