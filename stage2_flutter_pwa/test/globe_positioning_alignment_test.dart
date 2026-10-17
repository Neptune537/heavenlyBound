import 'dart:math' as math;
import 'package:flutter_test/flutter_test.dart';
import 'package:seraphim_stage2_pwa/game/team_world_state.dart';

// Standalone spherical projection matching _SeraphimWorldPainter._projectSpherical
class SphericalProjector {
  final double yaw;
  final double pitch;

  const SphericalProjector({required this.yaw, required this.pitch});

  // Replicates exact projection math from mmo_game_canvas.dart
  ({double x, double y, double zPrime}) project(
    double lat,
    double lon,
    Offset center,
    double radius,
  ) {
    final dLon = lon - yaw;

    final x = radius * math.cos(lat) * math.sin(dLon);
    final y = radius * math.sin(lat);
    final z = radius * math.cos(lat) * math.cos(dLon);

    final cosP = math.cos(pitch);
    final sinP = math.sin(pitch);
    final yPrime = y * cosP - z * sinP;
    final zPrime = y * sinP + z * cosP;

    return (
      x: center.dx + x,
      y: center.dy - yPrime,
      zPrime: zPrime,
    );
  }
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('Globe Positioning Alignments & Mathematical Intent Tests', () {
    const center = Offset(400.0, 300.0);
    const radius = 200.0;

    test('Camera center geodetic alignment: Point at (yaw, pitch) projects exactly to screen center', () {
      const yaw = 0.5236; // 30 degrees lon
      const pitch = 0.3491; // 20 degrees lat
      final projector = SphericalProjector(yaw: yaw, pitch: pitch);

      // Project target directly at camera center
      final pt = projector.project(pitch, yaw, center, radius);

      expect(pt.x, closeTo(center.dx, 1e-4), reason: 'Screen X must match center X');
      expect(pt.y, closeTo(center.dy, 1e-4), reason: 'Screen Y must match center Y');
      expect(pt.zPrime, closeTo(radius, 1e-4), reason: 'zPrime must be at maximum positive radius (facing camera)');
    });

    test('Cardinal directions screen alignment: East is Right, West is Left, North is Up, South is Down', () {
      const yaw = 0.0;
      const pitch = 0.0;
      final projector = SphericalProjector(yaw: yaw, pitch: pitch);

      const offsetRad = 0.2; // ~11.4 degrees

      // 1. East (lon > yaw) -> Screen X > center.dx (Right)
      final eastPt = projector.project(0.0, offsetRad, center, radius);
      expect(eastPt.x, greaterThan(center.dx), reason: 'East of camera must project to the right on screen');
      expect(eastPt.y, closeTo(center.dy, 1e-4));

      // 2. West (lon < yaw) -> Screen X < center.dx (Left)
      final westPt = projector.project(0.0, -offsetRad, center, radius);
      expect(westPt.x, lessThan(center.dx), reason: 'West of camera must project to the left on screen');
      expect(westPt.y, closeTo(center.dy, 1e-4));

      // 3. North (lat > pitch) -> Screen Y < center.dy (Up in Flutter coordinates)
      final northPt = projector.project(offsetRad, 0.0, center, radius);
      expect(northPt.y, lessThan(center.dy), reason: 'North of camera must project upwards (smaller Y) on screen');
      expect(northPt.x, closeTo(center.dx, 1e-4));

      // 4. South (lat < pitch) -> Screen Y > center.dy (Down in Flutter coordinates)
      final southPt = projector.project(-offsetRad, 0.0, center, radius);
      expect(southPt.y, greaterThan(center.dy), reason: 'South of camera must project downwards (larger Y) on screen');
      expect(southPt.x, closeTo(center.dx, 1e-4));
    });

    test('FluonderVectorRenderer and SphericalProjector mathematical parity', () {
      // Test that the unit vector matrix rotation in FluonderVectorRenderer with yawAngle: -yaw
      // matches SphericalProjector with yaw: yaw
      const testLats = [-0.6, -0.2, 0.0, 0.3, 0.7];
      const testLons = [-1.2, -0.4, 0.0, 0.5, 1.1];
      const yaw = 0.45;
      const pitch = 0.25;

      final projector = SphericalProjector(yaw: yaw, pitch: pitch);

      // Fluonder precomputed camera matrix with yawAngle = -yaw
      final fYaw = -yaw;
      final fPitch = pitch;
      final cosYaw = math.cos(fYaw);
      final sinYaw = math.sin(fYaw);
      final cosPitch = math.cos(fPitch);
      final sinPitch = math.sin(fPitch);

      for (final lat in testLats) {
        for (final lon in testLons) {
          // SphericalProjector point
          final sPt = projector.project(lat, lon, center, radius);

          // Fluonder SphericalUnitVector transformation:
          // v.x = cos(lat) * sin(lon)
          // v.y = sin(lat)
          // v.z = cos(lat) * cos(lon)
          final vx0 = math.cos(lat) * math.sin(lon);
          final vy0 = math.sin(lat);
          final vz0 = math.cos(lat) * math.cos(lon);

          final vx = vx0 * cosYaw + vz0 * sinYaw;
          final vzTemp = vz0 * cosYaw - vx0 * sinYaw;
          final vy = vy0 * cosPitch - vzTemp * sinPitch;
          final vz = vy0 * sinPitch + vzTemp * cosPitch;

          final fScreenX = center.dx + vx * radius;
          final fScreenY = center.dy - vy * radius;

          // Parity check: Fluonder vector vertex and Artifact SphericalPoint must land on the same pixel!
          expect(fScreenX, closeTo(sPt.x, 1e-4), reason: 'Fluonder vector X must match artifact projection X for lat=$lat, lon=$lon');
          expect(fScreenY, closeTo(sPt.y, 1e-4), reason: 'Fluonder vector Y must match artifact projection Y for lat=$lat, lon=$lon');
          expect(vz * radius, closeTo(sPt.zPrime, 1e-4), reason: 'Depth / occlusion parity must match');
        }
      }
    });

    test('Globe touch drag intent aligns with physical globe rotation', () {
      // Swiping finger to the right (delta.dx > 0) should rotate the surface of the globe to the right,
      // bringing points originally to the West (lon < currentLon) towards the screen center.
      // Therefore, the camera center yaw must DECREASE when delta.dx > 0.
      double currentYaw = 0.0;
      const dragDeltaX = 50.0; // swipe right 50 pixels
      const globeSens = 0.0055;

      // Applied change:
      currentYaw -= dragDeltaX * globeSens;
      expect(currentYaw, lessThan(0.0), reason: 'Camera yaw must decrease so western features move to screen right');

      // Now verify that a point originally on the left (West, lon = -0.2)
      // moves towards the center (x increases) under this updated yaw:
      final pOriginal = SphericalProjector(yaw: 0.0, pitch: 0.0).project(0.0, -0.2, center, radius);
      final pAfterSwipe = SphericalProjector(yaw: currentYaw, pitch: 0.0).project(0.0, -0.2, center, radius);

      expect(pAfterSwipe.x, greaterThan(pOriginal.x),
          reason: 'Swiping right MUST move the globe feature to the right on screen');

      // Swiping finger down (delta.dy > 0) should pull the surface down,
      // bringing northern points (lat > currentLat) down towards screen center.
      // Therefore, camera center pitch must INCREASE when delta.dy > 0.
      double currentPitch = 0.0;
      const dragDeltaY = 50.0; // swipe down 50 pixels
      currentPitch += dragDeltaY * globeSens;
      expect(currentPitch, greaterThan(0.0), reason: 'Camera pitch must increase so northern features move down');

      final pNorthOrig = SphericalProjector(yaw: 0.0, pitch: 0.0).project(0.2, 0.0, center, radius);
      final pNorthAfterSwipe = SphericalProjector(yaw: 0.0, pitch: currentPitch).project(0.2, 0.0, center, radius);

      expect(pNorthAfterSwipe.y, greaterThan(pNorthOrig.y),
          reason: 'Swiping down MUST move the northern feature down on screen');
    });

    test('Forward operating bases, Titans, and Player avatar coordinates remain anchored during camera pan', () {
      final teamWorld = TeamWorldManager();
      final base1 = teamWorld.deployForwardBase("Citadel Alpha", 51.5074, -0.1278); // London
      final base2 = teamWorld.deployForwardBase("Citadel Pacific", 35.6762, 139.6503); // Tokyo

      expect(base1.latDeg, equals(51.5074));
      expect(base1.lonDeg, equals(-0.1278));
      expect(base2.latDeg, equals(35.6762));
      expect(base2.lonDeg, equals(139.6503));

      // As camera yaw changes from 0 to 1.0 (looking at different continent),
      // base geodetic coordinates must remain unchanged and stable
      double cameraYaw = 0.0;
      final proj1 = SphericalProjector(yaw: cameraYaw, pitch: 0.3);
      final p1 = proj1.project(base1.latRad, base1.lonRad, center, radius);

      cameraYaw = 1.0;
      final proj2 = SphericalProjector(yaw: cameraYaw, pitch: 0.3);
      final p2 = proj2.project(base1.latRad, base1.lonRad, center, radius);

      // Base geographic position never drifted
      expect(base1.latRad, closeTo(51.5074 * math.pi / 180.0, 1e-5));
      expect(base1.lonRad, closeTo(-0.1278 * math.pi / 180.0, 1e-5));
      // But projected screen coordinate shifted as expected
      expect(p1.x, isNot(equals(p2.x)));
    });

    test('Screen-to-Globe click inverse transformation recovers original lat and lon', () {
      // Simulate clicking on the globe at screen point (cx + 60, cy - 40)
      const testYaw = 0.35;
      const testPitch = 0.20;
      final projector = SphericalProjector(yaw: testYaw, pitch: testPitch);

      // Project a known lat/lon on the visible hemisphere:
      const targetLat = 0.25; // radians
      const targetLon = 0.40; // radians
      final screenPt = projector.project(targetLat, targetLon, center, radius);

      expect(screenPt.zPrime, greaterThan(0.0), reason: 'Must be on front hemisphere');

      // Now invert screenPt back using _handleGlobeClick un-projection math
      final dx = screenPt.x - center.dx;
      final dy = -(screenPt.y - center.dy);
      final distSq = dx * dx + dy * dy;
      final z = math.sqrt(radius * radius - distSq);

      final cosP = math.cos(-testPitch);
      final sinP = math.sin(-testPitch);
      final yOrig = dy * cosP - z * sinP;
      final zOrig = dy * sinP + z * cosP;

      final recoveredLat = math.asin((yOrig / radius).clamp(-1.0, 1.0));
      final recoveredDLon = math.atan2(dx, zOrig);
      final recoveredLon = testYaw + recoveredDLon;

      expect(recoveredLat, closeTo(targetLat, 1e-3), reason: 'Recovered latitude must match target latitude');
      expect(recoveredLon, closeTo(targetLon, 1e-3), reason: 'Recovered longitude must match target longitude');
    });
  });
}
