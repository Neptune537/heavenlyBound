import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

class MockMapLibreController {
  final List<String> addedLayers = [];
  final List<String> addedSources = [];
  String? terrainSource;
  double? terrainExaggeration;
  bool shouldThrowOnTerrain = false;
  bool shouldThrowOnLayer = false;

  Future<void> addLayer(
      String beforeId, String layerId, Map<String, dynamic> properties) async {
    if (shouldThrowOnLayer) {
      throw Exception('Simulated layer error');
    }
    addedLayers.add(layerId);
  }

  Future<void> addSource(
      String sourceId, Map<String, dynamic> properties) async {
    addedSources.add(sourceId);
  }

  Future<void> setTerrain(String sourceId, {double exaggeration = 1.0}) async {
    if (shouldThrowOnTerrain) {
      throw Exception('Terrain not supported on mock platform');
    }
    terrainSource = sourceId;
    terrainExaggeration = exaggeration;
  }
}

void main() {
  group('AtakMapConfig Tool Tests', () {
    test('verifies ATAK hybrid mapStyle endpoint is valid', () {
      expect(AtakMapConfig.mapStyle, contains('api.maptiler.com/maps/hybrid/style.json'));
    });

    test('ecefToMapCenter correctly transforms ECEF to [longitude, latitude]', () {
      // 0, 0 at sea level on WGS-84 equator
      const ecefEquator = FluonderEcef(Wgs84.a, 0.0, 0.0);
      final center = AtakMapConfig.ecefToMapCenter(ecefEquator);
      expect(center.length, equals(2));
      expect(center[0], closeTo(0.0, 0.0001)); // longitude
      expect(center[1], closeTo(0.0, 0.0001)); // latitude

      // Specific known location: Lat 37.7749, Lon -122.4194
      const geo = FluonderGeodetic(latitude: 37.7749, longitude: -122.4194);
      final ecefSf = geo.toEcef();
      final centerSf = AtakMapConfig.ecefToMapCenter(ecefSf);
      expect(centerSf[0], closeTo(-122.4194, 0.0001));
      expect(centerSf[1], closeTo(37.7749, 0.0001));
    });

    test('configureController successfully adds atmospheric sky, DEM source, and sets terrain', () async {
      final mock = MockMapLibreController();
      await AtakMapConfig.configureController(mock);

      expect(mock.addedLayers, contains('sky'));
      expect(mock.addedSources, contains('terrain-source'));
      expect(mock.terrainSource, equals('terrain-source'));
      expect(mock.terrainExaggeration, equals(1.5));
    });

    test('configureController handles platform terrain exceptions gracefully without crashing', () async {
      final mock = MockMapLibreController()..shouldThrowOnTerrain = true;
      await expectLater(AtakMapConfig.configureController(mock), completes);
      expect(mock.addedLayers, contains('sky'));
      expect(mock.addedSources, contains('terrain-source'));
    });

    test('configureController handles general setup errors gracefully', () async {
      final mock = MockMapLibreController()..shouldThrowOnLayer = true;
      await expectLater(AtakMapConfig.configureController(mock), completes);
    });
  });
}
