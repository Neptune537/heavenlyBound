import 'package:flutter_test/flutter_test.dart';
import 'package:seraphim_stage2_pwa/game/map_tile_manager.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('MapTileManager Slippy Quadtree Tests', () {
    test('latLonToTile converts known landmark coordinates correctly', () {
      // Greenwich Prime Meridian / Equator at zoom 1
      final originTile = MapTileManager.latLonToTile(0.0, 0.0, 1);
      expect(originTile.z, 1);
      expect(originTile.x, 1);
      expect(originTile.y, 1);

      // Sagres / Atlantic Coast Sanctuary (37.0°N, -9.2°W) at zoom 13
      final sanctuaryTile = MapTileManager.latLonToTile(37.0, -9.2, 13);
      expect(sanctuaryTile.z, 13);
      expect(sanctuaryTile.x, isNonNegative);
      expect(sanctuaryTile.y, isNonNegative);
      expect(sanctuaryTile.x, lessThan(1 << 13));
      expect(sanctuaryTile.y, lessThan(1 << 13));

      // Tokyo (35.6762°N, 139.6503°E) at zoom 12
      final tokyoTile = MapTileManager.latLonToTile(35.6762, 139.6503, 12);
      expect(tokyoTile.z, 12);
      expect(tokyoTile.x, greaterThan(1 << 11)); // Eastern hemisphere
    });

    test('tileToBounds round-trip consistency', () {
      const tile = TileCoordinate(10, 500, 380);
      final bounds = MapTileManager.tileToBounds(tile);

      expect(bounds.minLon, lessThan(bounds.maxLon));
      expect(bounds.minLat, lessThan(bounds.maxLat));

      // Re-project center of bounds back to tile
      final centerLat = (bounds.minLat + bounds.maxLat) / 2.0;
      final centerLon = (bounds.minLon + bounds.maxLon) / 2.0;
      final reprojected = MapTileManager.latLonToTile(centerLat, centerLon, 10);

      expect(reprojected.x, tile.x);
      expect(reprojected.y, tile.y);
    });

    test('Tile URLs generate valid CartoDB Dark Matter endpoints', () {
      final manager = MapTileManager();
      const coord = TileCoordinate(13, 3886, 3195);

      final cartoUrl = manager.getTileUrl(coord, MapTileSource.cartoDarkMatter);
      expect(cartoUrl, contains('basemaps.cartocdn.com/dark_all/13/3886/3195.png'));

      final osmUrl = manager.getTileUrl(coord, MapTileSource.openStreetMap);
      expect(osmUrl, equals('https://tile.openstreetmap.org/13/3886/3195.png'));

      final noLabelsUrl = manager.getTileUrl(coord, MapTileSource.cartoDarkNoLabels);
      expect(noLabelsUrl, contains('basemaps.cartocdn.com/dark_nolabels/13/3886/3195.png'));
    });

    test('Cycle tile sources and toggle streaming', () {
      final manager = MapTileManager();
      manager.setTileSource(MapTileSource.cartoDarkMatter);
      expect(manager.activeSource, MapTileSource.cartoDarkMatter);

      manager.cycleTileSource();
      expect(manager.activeSource, MapTileSource.cartoDarkNoLabels);

      manager.cycleTileSource();
      expect(manager.activeSource, MapTileSource.openStreetMap);

      expect(manager.tileStreamingEnabled, isTrue);
      manager.toggleTileStreaming();
      expect(manager.tileStreamingEnabled, isFalse);
      manager.toggleTileStreaming();
      expect(manager.tileStreamingEnabled, isTrue);
    });
  });
}
