import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:latlong2/latlong.dart';
import '../core/constants/app_constants.dart';

/// Fluoridian High-Resolution Celestia-Punk Vector Tile Globe & Map Viewport
class FluoridianVectorGlobe extends StatefulWidget {
  final double initialLat;
  final double initialLon;
  final double initialZoom;
  final MapController? mapController;

  const FluoridianVectorGlobe({
    super.key,
    this.initialLat = 37.7749,
    this.initialLon = -122.4194,
    this.initialZoom = 3.0,
    this.mapController,
  });

  @override
  State<FluoridianVectorGlobe> createState() => _FluoridianVectorGlobeState();
}

class _FluoridianVectorGlobeState extends State<FluoridianVectorGlobe> {
  late MapController _mapController;

  static const String darkMatterTileUrl = 'https://a.basemaps.cartocdn.com/dark_all/{z}/{x}/{y}.png';

  @override
  void initState() {
    super.initState();
    _mapController = widget.mapController ?? MapController();
  }

  @override
  void didUpdateWidget(covariant FluoridianVectorGlobe oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.mapController != null && widget.mapController != _mapController) {
      _mapController = widget.mapController!;
    }
  }

  @override
  Widget build(BuildContext context) {
    return Container(
      color: const Color(0xFF020611),
      child: FlutterMap(
        mapController: _mapController,
        options: MapOptions(
          initialCenter: LatLng(widget.initialLat, widget.initialLon),
          initialZoom: widget.initialZoom,
          minZoom: 1.5,
          maxZoom: 18.0,
        ),
        children: [
          // 1. Celestia-Punk Dark Matter Base Tiles
          TileLayer(
            urlTemplate: darkMatterTileUrl,
            subdomains: const ['a', 'b', 'c', 'd'],
            userAgentPackageName: 'com.heavenlybound.seraphim',
          ),

          // 2. High-Precision Tactical Nodes & Base Markers
          MarkerLayer(
            markers: [
              Marker(
                point: LatLng(widget.initialLat, widget.initialLon),
                width: 120,
                height: 50,
                child: Column(
                  children: [
                    Container(
                      width: 16,
                      height: 16,
                      decoration: BoxDecoration(
                        color: AppConstants.cyanNeon,
                        shape: BoxShape.circle,
                        border: Border.all(color: Colors.white, width: 2),
                        boxShadow: [
                          BoxShadow(color: AppConstants.cyanNeon.withValues(alpha: 0.6), blurRadius: 10),
                        ],
                      ),
                    ),
                    const SizedBox(height: 2),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        color: Colors.black.withValues(alpha: 0.85),
                        borderRadius: BorderRadius.circular(4),
                        border: Border.all(color: AppConstants.cyanNeon, width: 1),
                      ),
                      child: const Text(
                        "COMMANDER JULES",
                        style: TextStyle(color: AppConstants.cyanNeon, fontSize: 8, fontWeight: FontWeight.bold),
                      ),
                    ),
                  ],
                ),
              ),
              Marker(
                point: const LatLng(50.1109, 8.6821), // Frankfurt Core
                width: 120,
                height: 50,
                child: Column(
                  children: [
                    Container(
                      width: 14,
                      height: 14,
                      decoration: const BoxDecoration(
                        color: AppConstants.amberGold,
                        shape: BoxShape.circle,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        color: Colors.black.withValues(alpha: 0.85),
                        borderRadius: BorderRadius.circular(4),
                        border: Border.all(color: AppConstants.amberGold, width: 1),
                      ),
                      child: const Text(
                        "FRANKFURT CORE",
                        style: TextStyle(color: AppConstants.amberGold, fontSize: 8, fontWeight: FontWeight.bold),
                      ),
                    ),
                  ],
                ),
              ),
              Marker(
                point: const LatLng(35.6762, 139.6503), // Tokyo Hub
                width: 120,
                height: 50,
                child: Column(
                  children: [
                    Container(
                      width: 14,
                      height: 14,
                      decoration: const BoxDecoration(
                        color: AppConstants.emeraldNeon,
                        shape: BoxShape.circle,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        color: Colors.black.withValues(alpha: 0.85),
                        borderRadius: BorderRadius.circular(4),
                        border: Border.all(color: AppConstants.emeraldNeon, width: 1),
                      ),
                      child: const Text(
                        "TOKYO GATEWAY",
                        style: TextStyle(color: AppConstants.emeraldNeon, fontSize: 8, fontWeight: FontWeight.bold),
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
