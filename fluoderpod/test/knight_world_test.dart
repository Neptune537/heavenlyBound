import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/src/network/cyan_identity.dart';
import 'package:fluoderpod/src/world/knight_world.dart';

class _OceanEverywhereButEnds implements TerrainProbe {
  @override
  bool isLand(GeoPoint p) => p.lon > -60 || p.lon < -90;
}

void main() {
  group('Cyan identity', () {
    test('did:nexus derives from public key and signs', () async {
      final id = await CyanIdentity.generate();
      expect(id.did, startsWith('did:nexus:'));
      expect(id.publicKeyHex.length, 64);
      final ev = await CyanNetworkEvent.sign(id, 'MESH_HEARTBEAT', {'b': 1, 'a': 2});
      expect(ev.signature.length, 128);
    });

    test('canonical JSON sorts keys recursively', () {
      expect(canonicalJson({'b': 1, 'a': {'d': 1, 'c': 2}}), '{"a":{"c":2,"d":1},"b":1}');
    });
  });

  group('Knight world', () {
    const austin = GeoPoint(30.27, -97.74);
    const london = GeoPoint(51.51, -0.13);
    final t0 = DateTime.utc(2026, 10, 14);

    test('travel takes real-world time', () {
      final m = Movement(unitId: 'k', origin: austin, destination: london, departUtc: t0, mode: TravelMode.wings);
      expect(m.distanceKm, closeTo(7900, 100));
      expect(m.duration.inHours, inInclusiveRange(8, 9));
      expect(m.hasArrived(t0.add(const Duration(hours: 4))), isFalse);
    });

    test('land units cannot cross oceans; boats can', () {
      final probe = _OceanEverywhereButEnds();
      final walk = Movement(unitId: 'k', origin: austin, destination: const GeoPoint(30, -50), departUtc: t0, mode: TravelMode.foot);
      final boat = Movement(unitId: 'k', origin: const GeoPoint(30, -90.1), destination: const GeoPoint(30, -59.9), departUtc: t0, mode: TravelMode.boat);
      expect(walk.isRouteValid(probe), isFalse);
      expect(boat.isRouteValid(probe), isTrue);
    });

    test('NaturalEarthTerrainProbe detects continental land vs Atlantic ocean', () {
      final probe = NaturalEarthTerrainProbe();
      // Austin, Texas is in North America
      expect(probe.isLand(austin), isTrue);
      // Mid-Atlantic Ocean (lat 30.0, lon -40.0) is ocean
      expect(probe.isLand(const GeoPoint(30.0, -40.0)), isFalse);
    });

    test('one start per life; respawn only after death', () {
      final w = KnightWorld();
      final f = w.foundNodeFortress(nodeDid: 'did:nexus:company', location: austin);
      w.spawn('jules', f.id, t0);
      expect(() => w.spawn('jules', f.id, t0), throwsA(isA<WorldRuleViolation>()));
      w.knightFell('jules');
      expect(w.spawn('jules', f.id, t0).lifeNumber, 2);
    });

    test('node fortress is never relocated', () {
      final w = KnightWorld();
      final a = w.foundNodeFortress(nodeDid: 'did:nexus:pi', location: austin);
      final b = w.foundNodeFortress(nodeDid: 'did:nexus:pi', location: london);
      expect(identical(a, b), isTrue);
      expect(b.location.lat, austin.lat);
    });

    test('territory requires being there; only nearby knights defend', () {
      final w = KnightWorld();
      final home = w.foundNodeFortress(nodeDid: 'did:nexus:pi', location: austin);
      w.spawn('jules', home.id, t0);
      expect(() => w.claimTerritory('jules', london, t0), throwsA(isA<WorldRuleViolation>()));
      w.move('jules', london, TravelMode.wings, t0);
      final later = t0.add(const Duration(hours: 10));
      expect(w.claimTerritory('jules', london, later).kind, FortressKind.outpost);
      expect(w.defendersNear(home.id, later), isEmpty);
    });
  });
}
