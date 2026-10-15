import 'dart:math' as math;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('FluonderEngine Tool Tests', () {
    test('FluonderScaleLevel categorizes viewing altitude bands correctly', () {
      expect(const FluonderCameraState(altitudeMeters: 10000000.0).currentScaleLevel,
          equals(FluonderScaleLevel.orbital));

      expect(const FluonderCameraState(altitudeMeters: 1500000.0).currentScaleLevel,
          equals(FluonderScaleLevel.mesosphere));

      expect(const FluonderCameraState(altitudeMeters: 200000.0).currentScaleLevel,
          equals(FluonderScaleLevel.regional));

      expect(const FluonderCameraState(altitudeMeters: 25000.0).currentScaleLevel,
          equals(FluonderScaleLevel.tactical));

      expect(const FluonderCameraState(altitudeMeters: 500.0).currentScaleLevel,
          equals(FluonderScaleLevel.local));
    });

    test('FluonderCameraState defaults, copyWith, and target conversions', () {
      const defaultState = FluonderCameraState();
      expect(defaultState.centerLatitude, equals(20.0));
      expect(defaultState.centerLongitude, equals(0.0));
      expect(defaultState.altitudeMeters, equals(10000000.0));
      expect(defaultState.pitchAngle, equals(0.35));
      expect(defaultState.yawAngle, equals(0.0));

      final geo = defaultState.targetGeodetic;
      expect(geo.latitude, equals(20.0));
      expect(geo.longitude, equals(0.0));
      expect(geo.altitudeMeters, equals(0.0));

      final ecef = defaultState.targetEcef;
      expect(ecef.magnitude, closeTo(Wgs84.a, 50000.0));

      final updated = defaultState.copyWith(
        centerLatitude: -33.8688,
        centerLongitude: 151.2093,
        altitudeMeters: 50000.0,
      );
      expect(updated.centerLatitude, equals(-33.8688));
      expect(updated.centerLongitude, equals(151.2093));
      expect(updated.altitudeMeters, equals(50000.0));
      expect(updated.pitchAngle, equals(0.35)); // Unchanged
    });

    test('FluonderEngine projectToViewport projects front face and occludes back face', () {
      final engine = FluonderEngine(
        initialCamera: const FluonderCameraState(
          centerLatitude: 0.0,
          centerLongitude: 0.0,
          pitchAngle: 0.0,
          yawAngle: 0.0,
        ),
      );

      // Point directly centered at (0, 0)
      const centerPoint = FluonderGeodetic(latitude: 0.0, longitude: 0.0);
      final centerScreen = engine.projectToViewport(centerPoint, 200.0);
      expect(centerScreen, isNotNull);
      expect(centerScreen!.x, closeTo(0.0, 0.001));
      expect(centerScreen.y, closeTo(0.0, 0.001));

      // Point on the back hemisphere (180° away) must be occluded
      const backPoint = FluonderGeodetic(latitude: 0.0, longitude: 180.0);
      final backScreen = engine.projectToViewport(backPoint, 200.0);
      expect(backScreen, isNull);

      // Point at 90° East longitude
      const eastPoint = FluonderGeodetic(latitude: 0.0, longitude: 90.0);
      final eastScreen = engine.projectToViewport(eastPoint, 200.0);
      expect(eastScreen, isNotNull);
      expect(eastScreen!.x, closeTo(200.0, 1.0));
      expect(eastScreen.y, closeTo(0.0, 1.0));
    });

    test('FluonderEngine applies yaw and pitch camera rotations', () {
      // Rotating camera yaw by +90° turns the prime meridian to the left
      final engineWithYaw = FluonderEngine(
        initialCamera: const FluonderCameraState(
          pitchAngle: 0.0,
          yawAngle: math.pi / 2, // 90°
        ),
      );

      const primePoint = FluonderGeodetic(latitude: 0.0, longitude: 0.0);
      final screenYaw = engineWithYaw.projectToViewport(primePoint, 100.0);
      expect(screenYaw, isNotNull);
      expect(screenYaw!.x, closeTo(100.0, 1.0)); // Rotated to right limb
    });

    test('FluonderEngine subsolarPoint reflects active simulation time', () {
      final utcNoon = DateTime.utc(2026, 3, 20, 12, 0, 0); // Equinox noon
      final engine = FluonderEngine(initialTime: utcNoon);
      final subsolar = engine.subsolarPoint;

      expect(subsolar.latitude, closeTo(0.0, 1.5));
      expect(subsolar.longitude, closeTo(0.0, 5.0));
    });
  });
}
