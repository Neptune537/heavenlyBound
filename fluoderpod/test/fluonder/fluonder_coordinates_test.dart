import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('FluonderCoordinates Tool Tests', () {
    test('WGS-84 reference ellipsoid physical parameters', () {
      expect(Wgs84.a, equals(6378137.0));
      expect(Wgs84.fInv, closeTo(298.257223563, 1e-9));
      expect(Wgs84.f, closeTo(1.0 / 298.257223563, 1e-12));
      expect(Wgs84.b, closeTo(6356752.3142, 1e-4));
      expect(Wgs84.e2, greaterThan(0.006));
      expect(Wgs84.ePrime2, greaterThan(Wgs84.e2));
    });

    test('FluonderEcef vector math operations', () {
      const v1 = FluonderEcef(10.0, 20.0, 30.0);
      const v2 = FluonderEcef(5.0, -10.0, 15.0);

      final sum = v1 + v2;
      expect(sum.x, equals(15.0));
      expect(sum.y, equals(10.0));
      expect(sum.z, equals(45.0));

      final diff = v1 - v2;
      expect(diff.x, equals(5.0));
      expect(diff.y, equals(30.0));
      expect(diff.z, equals(15.0));

      final scaled = v1.scale(2.5);
      expect(scaled.x, equals(25.0));
      expect(scaled.y, equals(50.0));
      expect(scaled.z, equals(75.0));

      expect(v1.magnitude, closeTo(37.4165, 0.001));

      final camRel = v1.toCameraRelative(v2);
      expect(camRel, equals([5.0, 30.0, 15.0]));
      expect(v1.toString(), contains('FluonderEcef'));
    });

    test('FluonderEcef polar singularity closed-form handling', () {
      // North pole point
      final northPoleEcef = FluonderEcef(0.0, 0.0, Wgs84.b + 100.0);
      final northGeo = northPoleEcef.toGeodetic();
      expect(northGeo.latitude, equals(90.0));
      expect(northGeo.altitudeMeters, closeTo(100.0, 0.001));

      // South pole point
      final southPoleEcef = FluonderEcef(0.0, 0.0, -(Wgs84.b + 250.0));
      final southGeo = southPoleEcef.toGeodetic();
      expect(southGeo.latitude, equals(-90.0));
      expect(southGeo.altitudeMeters, closeTo(250.0, 0.001));
    });

    test('FluonderGeodetic and FluonderEcef round-trip conversions', () {
      const locations = [
        FluonderGeodetic(latitude: 0.0, longitude: 0.0, altitudeMeters: 0.0),
        FluonderGeodetic(latitude: 45.0, longitude: 45.0, altitudeMeters: 1500.0),
        FluonderGeodetic(latitude: -34.6037, longitude: -58.3816, altitudeMeters: 25.0),
        FluonderGeodetic(latitude: 64.1466, longitude: -21.9426, altitudeMeters: 80.0),
      ];

      for (final loc in locations) {
        final ecef = loc.toEcef();
        final roundTrip = ecef.toGeodetic();

        expect(roundTrip.latitude, closeTo(loc.latitude, 1e-5));
        expect(roundTrip.longitude, closeTo(loc.longitude, 1e-5));
        expect(roundTrip.altitudeMeters, closeTo(loc.altitudeMeters, 1e-2));
      }
    });

    test('Haversine distance calculation matches realistic geodesics', () {
      // London to Paris (~343 km)
      const london = FluonderGeodetic(latitude: 51.5074, longitude: -0.1278);
      const paris = FluonderGeodetic(latitude: 48.8566, longitude: 2.3522);
      final distMeters = london.distanceTo(paris);
      expect(distMeters / 1000.0, closeTo(343.0, 15.0));

      // Distance to self must be 0
      expect(london.distanceTo(london), closeTo(0.0, 0.001));
    });

    test('interpolateGreatCircle endpoints and midpoint behavior', () {
      const start = FluonderGeodetic(latitude: 0.0, longitude: 0.0, altitudeMeters: 100.0);
      const end = FluonderGeodetic(latitude: 0.0, longitude: 90.0, altitudeMeters: 300.0);

      // t = 0 -> start
      final at0 = FluonderGeodetic.interpolateGreatCircle(start, end, 0.0);
      expect(at0.latitude, closeTo(0.0, 1e-4));
      expect(at0.longitude, closeTo(0.0, 1e-4));
      expect(at0.altitudeMeters, closeTo(100.0, 1e-4));

      // t = 1 -> end
      final at1 = FluonderGeodetic.interpolateGreatCircle(start, end, 1.0);
      expect(at1.latitude, closeTo(0.0, 1e-4));
      expect(at1.longitude, closeTo(90.0, 1e-4));
      expect(at1.altitudeMeters, closeTo(300.0, 1e-4));

      // t = 0.5 -> equator midpoint at 45°
      final atMid = FluonderGeodetic.interpolateGreatCircle(start, end, 0.5);
      expect(atMid.latitude, closeTo(0.0, 1e-4));
      expect(atMid.longitude, closeTo(45.0, 1e-4));
      expect(atMid.altitudeMeters, closeTo(200.0, 1e-4));
    });
  });
}
