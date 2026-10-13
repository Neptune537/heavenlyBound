import 'package:flutter/material.dart';
import 'package:fluoderpod/fluoderpod.dart';
import '../core/constants/app_constants.dart';

/// Fluoridian High-Resolution Celestia-Punk Vector Globe & Tactical Viewport.
/// Canonical planetary globe driven by Fluonder vector engine and fluoderpod 2D UI.
class FluoridianVectorGlobe extends StatefulWidget {
  final double initialLat;
  final double initialLon;
  final double initialZoom;

  const FluoridianVectorGlobe({
    super.key,
    this.initialLat = 37.7749,
    this.initialLon = -122.4194,
    this.initialZoom = 3.0,
  });

  @override
  State<FluoridianVectorGlobe> createState() => _FluoridianVectorGlobeState();
}

class _FluoridianVectorGlobeState extends State<FluoridianVectorGlobe> {
  @override
  Widget build(BuildContext context) {
    return Container(
      color: const Color(0xFF020611),
      child: CrtPhosphorScanlines(
        scanlineOpacity: 0.08,
        child: FluonderGlobe(
          initialRadius: 180.0,
          showVectorMap: true,
          nodes: [
            FluonderGeodetic(latitude: widget.initialLat, longitude: widget.initialLon),
            const FluonderGeodetic(latitude: 50.1109, longitude: 8.6821),
            const FluonderGeodetic(latitude: 35.6762, longitude: 139.6503),
          ],
          overlayChild: const Align(
            alignment: Alignment.bottomLeft,
            child: Padding(
              padding: EdgeInsets.all(16.0),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  TacticalNodeMarker(
                    label: "COMMANDER JULES",
                    subLabel: "ACTIVE SURFACE LOCK",
                    accentColor: AppConstants.cyanNeon,
                    isHomebase: true,
                    latencyMs: 14,
                  ),
                  SizedBox(height: 8),
                  Row(
                    children: [
                      TacticalNodeMarker(
                        label: "FRANKFURT CORE",
                        subLabel: "24ms",
                        accentColor: AppConstants.amberGold,
                        latencyMs: 24,
                      ),
                      SizedBox(width: 8),
                      TacticalNodeMarker(
                        label: "TOKYO GATEWAY",
                        subLabel: "42ms",
                        accentColor: AppConstants.emeraldNeon,
                        latencyMs: 42,
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
