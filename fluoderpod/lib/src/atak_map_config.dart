// ATAK-Grade Satellite & Tactical Terrain Style
// Standardized across the tithX ecosystem (heavenlyBound, lite, fluoridian_app)

import 'package:flutter/foundation.dart';
import 'fluonder/fluonder_coordinates.dart';

class AtakMapConfig {
  /// The global ATAK hybrid style (Satellite imagery + vector overlays)
  static const String mapStyle = 'https://api.maptiler.com/maps/hybrid/style.json?key=get_your_own_OpIi9ZULNHzrUMG6FaVM'; // Replace with env key

  /// Converts a Fluonder 64-bit ECEF coordinate to MapLibre camera center [longitude, latitude].
  static List<double> ecefToMapCenter(FluonderEcef ecef) {
    final geodetic = ecef.toGeodetic();
    return [geodetic.longitude, geodetic.latitude];
  }

  /// Configures MapLibre controllers universally with 3D DEM Terrain and Atmospheric Sky layers
  static Future<void> configureController(dynamic controller) async {
    try {
      // 1. Atmospheric Sky for High Orbit Realism
      // We use raw dynamic maps as some MapLibre versions wrap these differently
      await controller.addLayer(
        'background',
        'sky',
        const <String, dynamic>{
          'sky-type': 'atmosphere',
          'sky-atmosphere-sun': [0.0, 90.0],
          'sky-atmosphere-sun-intensity': 15.0,
        },
      );

      // 2. 3D Terrain Data (DEM) for tactical mountain/valley extrusion
      await controller.addSource(
        'terrain-source',
        const <String, dynamic>{
          'type': 'raster-dem',
          'url': 'maptiler://sources/terrain-rgb',
          'tileSize': 256,
        },
      );

      // Set the terrain (wrapped in try-catch in case of platform binding differences)
      try {
        await controller.setTerrain('terrain-source', exaggeration: 1.5);
      } catch (e) {
        debugPrint('[ATAK Map Config] Terrain setting not yet supported on this platform: $e');
      }
    } catch (e) {
      debugPrint('[ATAK Map Config] Sky/Terrain layer setup deferred: $e');
    }
  }
}
