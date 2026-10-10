import 'dart:math' as math;
import 'dart:ui' as ui;
import 'package:flutter/material.dart';

/// Supported Map Tile Base Layer Providers per order_-1.md §2.2
enum MapTileSource {
  cartoDarkMatter,
  cartoDarkNoLabels,
  openStreetMap,
  cartoVoyager,
}

/// Slippy map tile coordinate (z = zoom level, x = column, y = row)
class TileCoordinate {
  final int z;
  final int x;
  final int y;

  const TileCoordinate(this.z, this.x, this.y);

  String get key => '$z/$x/$y';

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is TileCoordinate &&
          runtimeType == other.runtimeType &&
          z == other.z &&
          x == other.x &&
          y == other.y;

  @override
  int get hashCode => Object.hash(z, x, y);

  @override
  String toString() => 'Tile($z, $x, $y)';
}

/// Geographic WGS84 bounding box of a tile
class TileBounds {
  final double minLat;
  final double maxLat;
  final double minLon;
  final double maxLon;

  const TileBounds({
    required this.minLat,
    required this.maxLat,
    required this.minLon,
    required this.maxLon,
  });

  double get minLatRad => minLat * math.pi / 180.0;
  double get maxLatRad => maxLat * math.pi / 180.0;
  double get minLonRad => minLon * math.pi / 180.0;
  double get maxLonRad => maxLon * math.pi / 180.0;
}

/// Fluonder Map Tile Manager & Asynchronous Quadtree Streamer.
class MapTileManager extends ChangeNotifier {
  static final MapTileManager _instance = MapTileManager._internal();
  factory MapTileManager() => _instance;
  MapTileManager._internal();

  MapTileSource _activeSource = MapTileSource.cartoDarkMatter;
  MapTileSource get activeSource => _activeSource;

  // In-memory tile image cache: "source/z/x/y" -> ui.Image
  final Map<String, ui.Image> _tileCache = {};
  final Set<String> _inFlight = {};
  static const int maxCacheEntries = 64;

  bool _tileStreamingEnabled = true;
  bool get tileStreamingEnabled => _tileStreamingEnabled;

  void toggleTileStreaming() {
    _tileStreamingEnabled = !_tileStreamingEnabled;
    notifyListeners();
  }

  void setTileSource(MapTileSource source) {
    if (_activeSource != source) {
      _activeSource = source;
      notifyListeners();
    }
  }

  void cycleTileSource() {
    final values = MapTileSource.values;
    final nextIdx = (_activeSource.index + 1) % values.length;
    _activeSource = values[nextIdx];
    notifyListeners();
  }

  int get cachedTileCount => _tileCache.length;
  int get activeRequestsCount => _inFlight.length;

  /// Get the CDN URL for a given tile coordinate
  String getTileUrl(TileCoordinate coord, [MapTileSource? source]) {
    final s = source ?? _activeSource;
    switch (s) {
      case MapTileSource.cartoDarkMatter:
        final subdomain = ['a', 'b', 'c', 'd'][(coord.x + coord.y).abs() % 4];
        return 'https://$subdomain.basemaps.cartocdn.com/dark_all/${coord.z}/${coord.x}/${coord.y}.png';
      case MapTileSource.cartoDarkNoLabels:
        final subdomain = ['a', 'b', 'c', 'd'][(coord.x + coord.y).abs() % 4];
        return 'https://$subdomain.basemaps.cartocdn.com/dark_nolabels/${coord.z}/${coord.x}/${coord.y}.png';
      case MapTileSource.cartoVoyager:
        final subdomain = ['a', 'b', 'c', 'd'][(coord.x + coord.y).abs() % 4];
        return 'https://$subdomain.basemaps.cartocdn.com/rastertiles/voyager/${coord.z}/${coord.x}/${coord.y}.png';
      case MapTileSource.openStreetMap:
        return 'https://tile.openstreetmap.org/${coord.z}/${coord.x}/${coord.y}.png';
    }
  }

  /// Convert Latitude/Longitude (degrees) to Tile Coordinates at zoom z
  static TileCoordinate latLonToTile(double latDeg, double lonDeg, int zoom) {
    final n = 1 << zoom;
    final clampedLat = latDeg.clamp(-85.05112878, 85.05112878);
    final clampedLon = ((lonDeg + 180.0) % 360.0 + 360.0) % 360.0 - 180.0;

    final x = (((clampedLon + 180.0) / 360.0) * n).floor().clamp(0, n - 1);
    final latRad = clampedLat * math.pi / 180.0;
    final y = ((1.0 - (math.log(math.tan(latRad) + (1.0 / math.cos(latRad))) / math.pi)) / 2.0 * n)
        .floor()
        .clamp(0, n - 1);

    return TileCoordinate(zoom, x, y);
  }

  /// Get WGS84 Lat/Lon bounding box for a tile
  static TileBounds tileToBounds(TileCoordinate coord) {
    final n = 1 << coord.z;
    final minLon = (coord.x / n) * 360.0 - 180.0;
    final maxLon = ((coord.x + 1) / n) * 360.0 - 180.0;

    final maxLatRad = math.atan(_sinh(math.pi * (1.0 - 2.0 * coord.y / n)));
    final minLatRad = math.atan(_sinh(math.pi * (1.0 - 2.0 * (coord.y + 1) / n)));

    return TileBounds(
      minLat: minLatRad * 180.0 / math.pi,
      maxLat: maxLatRad * 180.0 / math.pi,
      minLon: minLon,
      maxLon: maxLon,
    );
  }

  static double _sinh(double x) => (math.exp(x) - math.exp(-x)) / 2.0;

  /// Get cached tile if loaded, otherwise trigger background request
  ui.Image? getTile(TileCoordinate coord) {
    if (!_tileStreamingEnabled) return null;
    final key = '${_activeSource.name}/${coord.key}';
    final cached = _tileCache[key];
    if (cached != null) return cached;

    if (!_inFlight.contains(key)) {
      _inFlight.add(key);
      Future.microtask(() => _requestTile(coord));
    }
    return null;
  }

  void _requestTile(TileCoordinate coord) {
    final key = '${_activeSource.name}/${coord.key}';
    final url = getTileUrl(coord);

    try {
      final imageProvider = NetworkImage(url);
      final stream = imageProvider.resolve(const ImageConfiguration());
      late ImageStreamListener listener;
      listener = ImageStreamListener(
        (ImageInfo info, bool synchronousCall) {
          if (_tileCache.length >= maxCacheEntries) {
            final firstKey = _tileCache.keys.first;
            _tileCache.remove(firstKey);
          }
          _tileCache[key] = info.image;
          _inFlight.remove(key);
          Future.microtask(() {
            notifyListeners();
          });
          stream.removeListener(listener);
        },
        onError: (dynamic error, StackTrace? stackTrace) {
          _inFlight.remove(key);
          stream.removeListener(listener);
        },
      );
      stream.addListener(listener);
    } catch (_) {
      _inFlight.remove(key);
    }
  }

  /// Preload orbital base tiles (zoom 1: 4 tiles covering Earth)
  void preloadOrbitalTiles() {
    for (int x = 0; x < 2; x++) {
      for (int y = 0; y < 2; y++) {
        _requestTile(TileCoordinate(1, x, y));
      }
    }
  }

  /// Preload tactical neighborhood tiles around given lat/lon at tactical zoom
  void preloadTacticalRegion(double latDeg, double lonDeg, {int zoom = 13, int radius = 1}) {
    final centerTile = latLonToTile(latDeg, lonDeg, zoom);
    final n = 1 << zoom;
    for (int dx = -radius; dx <= radius; dx++) {
      for (int dy = -radius; dy <= radius; dy++) {
        final tx = (centerTile.x + dx) % n;
        final ty = (centerTile.y + dy).clamp(0, n - 1);
        _requestTile(TileCoordinate(zoom, tx < 0 ? tx + n : tx, ty));
      }
    }
  }
}
