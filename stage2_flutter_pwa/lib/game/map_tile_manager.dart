import 'dart:math' as math;
import 'dart:ui' as ui;
import 'package:flutter/material.dart';

/// Supported Map Tile Base Layer Providers per order_-1.md §2.2
enum MapTileSource {
  cartoDarkMatter, // CartoDB Dark Matter (Celestia-punk dark mode default)
  cartoDarkNoLabels, // CartoDB Dark Matter without road text labels
  openStreetMap, // Standard OpenStreetMap
  cartoVoyager, // CartoDB Voyager tactical satellite-contrast layer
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
/// Implements order_-1.md §2.2:
/// - Streams CartoDB Dark Matter and OpenStreetMap tiles across multi-scale zoom levels.
/// - In High-Orbit (D > 220): streams orbital base tiles (z=1..2) for spherical planetary mapping.
/// - In Tactical RTS (70 < D <= 220): streams localized high-resolution tiles (z=11..14) for base terrain.
/// - In First-Person (D <= 70): anchors world origin (0,0) to tactical street tiles.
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
    if (_activeSource == source) return;
    _activeSource = source;
    notifyListeners();
  }

  void cycleTileSource() {
    final nextIndex = (_activeSource.index + 1) % MapTileSource.values.length;
    _activeSource = MapTileSource.values[nextIndex];
    notifyListeners();
  }

  int get cachedTileCount => _tileCache.length;
  int get activeRequestsCount => _inFlight.length;

  /// Get the CDN URL for a given tile coordinate
  String getTileUrl(TileCoordinate coord, [MapTileSource? source]) {
    final src = source ?? _activeSource;
    switch (src) {
      case MapTileSource.cartoDarkMatter:
        final sub = ['a', 'b', 'c', 'd'][(coord.x + coord.y) % 4];
        return 'https://$sub.basemaps.cartocdn.com/dark_all/${coord.z}/${coord.x}/${coord.y}.png';
      case MapTileSource.cartoDarkNoLabels:
        final sub = ['a', 'b', 'c', 'd'][(coord.x + coord.y) % 4];
        return 'https://$sub.basemaps.cartocdn.com/dark_nolabels/${coord.z}/${coord.x}/${coord.y}.png';
      case MapTileSource.openStreetMap:
        return 'https://tile.openstreetmap.org/${coord.z}/${coord.x}/${coord.y}.png';
      case MapTileSource.cartoVoyager:
        final sub = ['a', 'b', 'c', 'd'][(coord.x + coord.y) % 4];
        return 'https://$sub.basemaps.cartocdn.com/rastertiles/voyager/${coord.z}/${coord.x}/${coord.y}.png';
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
      // Defer request out of paint() call stack to avoid synchronous stream resolution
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
            // Evict oldest entry
            final firstKey = _tileCache.keys.first;
            _tileCache.remove(firstKey);
          }
          _tileCache[key] = info.image;
          _inFlight.remove(key);
          // Defer notification to microtask to prevent build scheduled during frame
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
