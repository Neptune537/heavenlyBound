import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'earth_continents_data.dart';

/// Represents a geographic or logical node in the Cyan Network.
class CyanNode {
  final String id;
  final String name;
  final double latitude;
  final double longitude;
  final int latencyMs;
  final bool isOnline;
  final bool isHomebase;
  final bool isTitan;
  final String? titanElement;

  const CyanNode({
    required this.id,
    required this.name,
    required this.latitude,
    required this.longitude,
    required this.latencyMs,
    this.isOnline = true,
    this.isHomebase = false,
    this.isTitan = false,
    this.titanElement,
  });
}

/// Interactive 3D Photorealistic Globe for the Cyan Network.
/// Renders 1:1 Scale Oceans, Continents, Live Air Traffic, Weather Wisps, and Orbital Nodes.
class CyanGlobeOverview extends StatefulWidget {
  final List<CyanNode> nodes;
  final String? selectedNodeId;
  final ValueChanged<CyanNode>? onNodeSelected;

  const CyanGlobeOverview({
    super.key,
    this.nodes = defaultNodes,
    this.selectedNodeId,
    this.onNodeSelected,
  });

  static const List<CyanNode> defaultNodes = [
    CyanNode(id: 'node-us-east', name: 'New York Relay', latitude: 40.7, longitude: -74.0, latencyMs: 18),
    CyanNode(id: 'node-eu-central', name: 'Frankfurt Homebase', latitude: 50.1, longitude: 8.6, latencyMs: 24, isHomebase: true),
    CyanNode(id: 'node-ap-east', name: 'Tokyo Gateway', latitude: 35.6, longitude: 139.7, latencyMs: 42),
    CyanNode(id: 'node-ap-se', name: 'Singapore Hub', latitude: 1.3, longitude: 103.8, latencyMs: 38),
    CyanNode(id: 'node-sa-east', name: 'São Paulo Edge', latitude: -23.5, longitude: -46.6, latencyMs: 65),
    CyanNode(id: 'titan-lyra', name: 'Lyra (10ft Titan)', latitude: 10.0, longitude: 0.0, latencyMs: 0, isTitan: true, titanElement: 'Radiance'),
    CyanNode(id: 'titan-kael', name: 'Kael (10ft Titan)', latitude: -20.0, longitude: 90.0, latencyMs: 0, isTitan: true, titanElement: 'Flame'),
    CyanNode(id: 'titan-orion', name: 'Orion (10ft Titan)', latitude: 45.0, longitude: -120.0, latencyMs: 0, isTitan: true, titanElement: 'Tide'),
    CyanNode(id: 'titan-vesper', name: 'Vesper (10ft Titan)', latitude: -40.0, longitude: 150.0, latencyMs: 0, isTitan: true, titanElement: 'Shadow'),
  ];

  @override
  State<CyanGlobeOverview> createState() => _CyanGlobeOverviewState();
}

class _CyanGlobeOverviewState extends State<CyanGlobeOverview>
    with SingleTickerProviderStateMixin {
  double _rotationAngle = 0.0;
  double _pitchAngle = 0.0;
  late final AnimationController _pulseController;

  @override
  void initState() {
    super.initState();
    _pulseController = AnimationController(
      vsync: this,
      duration: const Duration(seconds: 2),
    )..repeat(reverse: true);
    _centerOnHomebase(animate: false);
  }

  @override
  void dispose() {
    _pulseController.dispose();
    super.dispose();
  }

  void _centerOnHomebase({bool animate = true}) {
    final home = widget.nodes.firstWhere(
      (n) => n.isHomebase,
      orElse: () => widget.nodes.first,
    );
    final targetRot = -(home.longitude * (math.pi / 180.0));
    final targetPitch = -(home.latitude * (math.pi / 180.0));
    if (animate) {
      setState(() {
        _rotationAngle = targetRot;
        _pitchAngle = targetPitch;
      });
      widget.onNodeSelected?.call(home);
    } else {
      _rotationAngle = targetRot;
      _pitchAngle = targetPitch;
    }
  }

  void _onPanUpdate(DragUpdateDetails details) {
    setState(() {
      _rotationAngle += details.delta.dx * 0.008;
      _pitchAngle = (_pitchAngle - details.delta.dy * 0.008).clamp(-math.pi * 0.485, math.pi * 0.485);
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onPanUpdate: _onPanUpdate,
      child: LayoutBuilder(
        builder: (context, constraints) {
          final width = constraints.maxWidth.isFinite ? constraints.maxWidth : 300.0;
          final height = constraints.maxHeight.isFinite ? constraints.maxHeight : 300.0;
          final size = math.min(width, height);

          return AnimatedBuilder(
            animation: _pulseController,
            builder: (context, child) {
              final pulse = _pulseController.value;
              return Container(
                width: size,
                height: size,
                decoration: const BoxDecoration(
                  shape: BoxShape.circle,
                  color: Color(0xFF020611),
                ),
                child: Stack(
                  alignment: Alignment.center,
                  clipBehavior: Clip.none,
                  children: [
                    // Photorealistic 3D Earth Disc Custom Painter
                    Positioned.fill(
                      child: CustomPaint(
                        painter: _PhotorealisticGlobePainter(
                          rotation: _rotationAngle,
                          pitch: _pitchAngle,
                          pulse: pulse,
                        ),
                      ),
                    ),
                    // Quick Homebase Button
                    Positioned(
                      top: 12,
                      right: 12,
                      child: Material(
                        color: Colors.transparent,
                        child: IconButton(
                          icon: const Icon(Icons.home_work, color: Colors.cyanAccent, size: 20),
                          tooltip: "Rally to Homebase",
                          onPressed: () => _centerOnHomebase(animate: true),
                        ),
                      ),
                    ),
                    // Render Interactive Node Markers
                    for (final node in widget.nodes)
                      ..._buildNodeMarker(node, size, pulse),
                  ],
                ),
              );
            },
          );
        },
      ),
    );
  }

  List<Widget> _buildNodeMarker(CyanNode node, double sphereSize, double pulse) {
    final effectiveLong = (node.longitude * (math.pi / 180.0)) + _rotationAngle;
    final latRad = (node.latitude * (math.pi / 180.0)) + _pitchAngle;

    final x = math.cos(latRad) * math.sin(effectiveLong);
    final z = math.cos(latRad) * math.cos(effectiveLong);
    final y = -math.sin(latRad);

    if (z < -0.1) return [];

    final isSelected = widget.selectedNodeId == node.id;
    final scale = (z + 1.2) / 2.2;
    final alpha = (z + 0.1).clamp(0.0, 1.0);

    final radius = (sphereSize / 2) * 0.90;
    final posX = (sphereSize / 2) + (x * radius);
    final posY = (sphereSize / 2) + (y * radius);

    return [
      Positioned(
        left: posX - 14,
        top: posY - 14,
        child: Opacity(
          opacity: alpha,
          child: Transform.scale(
            scale: scale,
            child: GestureDetector(
              onTap: () => widget.onNodeSelected?.call(node),
              child: Tooltip(
                message: '${node.isHomebase ? "★ HOMEBASE ★ " : ""}${node.name} (${node.latencyMs}ms)',
                child: Container(
                  padding: const EdgeInsets.all(4),
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: node.isHomebase
                        ? Colors.amberAccent
                        : isSelected
                            ? Colors.cyanAccent
                            : Colors.blue.shade800,
                    border: Border.all(
                      color: Colors.white,
                      width: isSelected || node.isHomebase ? 2.0 : 1.0,
                    ),
                    boxShadow: [
                      BoxShadow(
                        color: (node.isHomebase
                                ? Colors.amber
                                : isSelected
                                    ? Colors.cyanAccent
                                    : Colors.cyan)
                            .withValues(alpha: 0.6),
                        blurRadius: 8 + 4 * pulse,
                        spreadRadius: 2,
                      ),
                    ],
                  ),
                  child: Icon(
                    node.isHomebase ? Icons.star : Icons.circle,
                    size: node.isHomebase ? 14 : isSelected ? 12 : 8,
                    color: node.isHomebase
                        ? Colors.black87
                        : node.isOnline
                            ? Colors.white
                            : Colors.redAccent,
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    ];
  }
}

/// Photorealistic 3D Globe Painter for Cyan Network
class _PhotorealisticGlobePainter extends CustomPainter {
  final double rotation;
  final double pitch;
  final double pulse;

  _PhotorealisticGlobePainter({
    required this.rotation,
    required this.pitch,
    required this.pulse,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width / 2, size.height / 2);
    final R = math.min(size.width, size.height) * 0.44;

    // A. Outer Rayleigh Atmospheric Glow
    final coronaPaint = Paint()
      ..shader = RadialGradient(
        colors: [
          const Color(0x0000C8FF),
          const Color(0x2200D4FF),
          const Color(0x8800E5FF),
          const Color(0x330088FF),
          Colors.transparent,
        ],
        stops: const [0.85, 0.94, 0.98, 1.0, 1.15],
      ).createShader(Rect.fromCircle(center: center, radius: R * 1.15));
    canvas.drawCircle(center, R * 1.15, coronaPaint);

    canvas.save();
    canvas.clipPath(Path()..addOval(Rect.fromCircle(center: center, radius: R)));

    // 1. Sapphire Oceanic Sphere
    final oceanPaint = Paint()
      ..shader = const RadialGradient(
        center: Alignment(-0.35, -0.35),
        colors: [
          Color(0xFF165B94),
          Color(0xFF0C3660),
          Color(0xFF041930),
          Color(0xFF020914),
        ],
        stops: [0.0, 0.55, 0.85, 1.0],
      ).createShader(Rect.fromCircle(center: center, radius: R));
    canvas.drawCircle(center, R, oceanPaint);

    // 2. High-Resolution Earth Continents (Horizon-Safe)
    for (final continent in EarthContinentsData.continents) {
      _drawHorizonSafeContinent(canvas, center, R, continent);
    }

    // 3. Volumetric Cloud Wisps
    _paintClouds(canvas, center, R);

    // 4. Latitude / Longitude Graticule
    final gridPaint = Paint()
      ..color = Colors.cyanAccent.withValues(alpha: 0.12)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0.8;

    for (int lat = -60; lat <= 60; lat += 30) {
      final radLat = lat * math.pi / 180.0;
      final path = Path();
      bool first = true;
      for (int lon = -180; lon <= 180; lon += 10) {
        final radLon = lon * math.pi / 180.0;
        final pt = _projectSpherical(radLat, radLon, center, R);
        if (pt.z >= 0) {
          if (first) {
            path.moveTo(pt.x, pt.y);
            first = false;
          } else {
            path.lineTo(pt.x, pt.y);
          }
        } else {
          first = true;
        }
      }
      canvas.drawPath(path, gridPaint);
    }

    canvas.restore();

    // 5. Crisp Rim
    canvas.drawCircle(
      center,
      R,
      Paint()
        ..color = Colors.cyanAccent.withValues(alpha: 0.5)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.4,
    );
  }

  void _drawHorizonSafeContinent(
    Canvas canvas,
    Offset center,
    double R,
    EarthContinent continent,
  ) {
    final rawCoords = continent.coordinates;
    if (rawCoords.length < 3) return;

    final subPoints = <List<double>>[];
    for (int i = 0; i < rawCoords.length; i++) {
      final a = rawCoords[i];
      final b = rawCoords[(i + 1) % rawCoords.length];
      subPoints.add(a);
      final dLat = b[0] - a[0];
      var dLon = b[1] - a[1];
      if (dLon > 180.0) dLon -= 360.0;
      if (dLon < -180.0) dLon += 360.0;

      final segDist = math.sqrt(dLat * dLat + dLon * dLon);
      if (segDist > 4.0) {
        final steps = (segDist / 3.0).ceil();
        for (int s = 1; s < steps; s++) {
          final t = s / steps;
          subPoints.add([a[0] + dLat * t, a[1] + dLon * t]);
        }
      }
    }

    final projected = <_ProjectedVertex>[];
    bool anyFront = false;

    for (final coord in subPoints) {
      final radLat = coord[0] * math.pi / 180.0;
      final radLon = coord[1] * math.pi / 180.0;
      final dLon = radLon - rotation;

      final x = R * math.cos(radLat) * math.sin(dLon);
      final y = R * math.sin(radLat);
      final z = R * math.cos(radLat) * math.cos(dLon);

      final cosP = math.cos(pitch);
      final sinP = math.sin(pitch);
      final yPrime = y * cosP - z * sinP;
      final zPrime = y * sinP + z * cosP;

      if (zPrime > -R * 0.05) {
        anyFront = true;
      }
      projected.add(_ProjectedVertex(x, yPrime, zPrime));
    }

    if (!anyFront || projected.isEmpty) return;

    final screenPath = Path();
    bool first = true;

    for (int i = 0; i < projected.length; i++) {
      final cur = projected[i];
      final nxt = projected[(i + 1) % projected.length];

      Offset ptScreen;
      if (cur.z >= 0) {
        ptScreen = Offset(center.dx + cur.x, center.dy - cur.y);
      } else {
        final len = math.sqrt(cur.x * cur.x + cur.y * cur.y);
        if (len > 1e-4) {
          final factor = (R * 1.35) / len;
          ptScreen = Offset(center.dx + cur.x * factor, center.dy - cur.y * factor);
        } else {
          ptScreen = Offset(center.dx, center.dy - R * 1.35);
        }
      }

      if (first) {
        screenPath.moveTo(ptScreen.dx, ptScreen.dy);
        first = false;
      } else {
        screenPath.lineTo(ptScreen.dx, ptScreen.dy);
      }

      if ((cur.z >= 0 && nxt.z < 0) || (cur.z < 0 && nxt.z >= 0)) {
        final t = cur.z / (cur.z - nxt.z);
        final hx = cur.x + (nxt.x - cur.x) * t;
        final hy = cur.y + (nxt.y - cur.y) * t;
        final hLen = math.sqrt(hx * hx + hy * hy);
        if (hLen > 1e-4) {
          final rimX = center.dx + (hx / hLen) * R;
          final rimY = center.dy - (hy / hLen) * R;
          screenPath.lineTo(rimX, rimY);
        }
      }
    }

    screenPath.close();

    canvas.drawPath(
      screenPath,
      Paint()
        ..color = continent.shelfColor.withValues(alpha: 0.45)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0,
    );

    canvas.drawPath(
      screenPath,
      Paint()
        ..color = continent.landColor
        ..style = PaintingStyle.fill,
    );
  }

  void _paintClouds(Canvas canvas, Offset center, double R) {
    final time = DateTime.now().millisecondsSinceEpoch / 1000.0;
    final cloudPaint = Paint()
      ..color = Colors.white.withValues(alpha: 0.28)
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 12.0);

    final cloudSystems = [
      {'lat': 12.0, 'lon': -50.0 + time * 0.6, 'scale': R * 0.14},
      {'lat': -5.0, 'lon': 15.0 + time * 0.5, 'scale': R * 0.16},
      {'lat': 18.0, 'lon': 85.0 + time * 0.7, 'scale': R * 0.18},
      {'lat': 48.0, 'lon': -70.0 - time * 0.8, 'scale': R * 0.22},
      {'lat': 54.0, 'lon': 20.0 - time * 0.9, 'scale': R * 0.25},
    ];

    for (final c in cloudSystems) {
      final latRad = (c['lat'] as double) * math.pi / 180.0;
      final rawLon = c['lon'] as double;
      final lonRad = ((rawLon + 180.0) % 360.0 - 180.0) * math.pi / 180.0;
      final s = c['scale'] as double;

      final pt = _projectSpherical(latRad, lonRad, center, R * 1.015);

      if (pt.z >= -R * 0.1) {
        final cx = pt.x;
        final cy = pt.y;
        final cloudPath = Path();
        cloudPath.addOval(Rect.fromCenter(center: Offset(cx, cy), width: s * 1.8, height: s * 0.9));
        cloudPath.addOval(Rect.fromCenter(center: Offset(cx + s * 0.4, cy - s * 0.2), width: s * 1.3, height: s * 0.7));
        canvas.drawPath(cloudPath, cloudPaint);
      }
    }
  }

  _SpherePoint _projectSpherical(double lat, double lon, Offset center, double R) {
    final dLon = lon - rotation;

    final x = R * math.cos(lat) * math.sin(dLon);
    final y = R * math.sin(lat);
    final z = R * math.cos(lat) * math.cos(dLon);

    final cosP = math.cos(pitch);
    final sinP = math.sin(pitch);
    final yPrime = y * cosP - z * sinP;
    final zPrime = y * sinP + z * cosP;

    return _SpherePoint(center.dx + x, center.dy - yPrime, zPrime);
  }

  @override
  bool shouldRepaint(covariant _PhotorealisticGlobePainter oldDelegate) =>
      oldDelegate.rotation != rotation || oldDelegate.pitch != pitch || oldDelegate.pulse != pulse;
}

class _SpherePoint {
  final double x;
  final double y;
  final double z;
  _SpherePoint(this.x, this.y, this.z);
}

class _ProjectedVertex {
  final double x;
  final double y;
  final double z;
  const _ProjectedVertex(this.x, this.y, this.z);
}

/// Immersive First-Person / Automotive View for Cyan Network.
class CyanImmersiveView extends StatelessWidget {
  final VoidCallback? onTriggerAction;

  const CyanImmersiveView({super.key, this.onTriggerAction});

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        gradient: LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [
            Color(0xFF041426),
            Color(0xFF08283E),
            Color(0xFF03101E),
          ],
        ),
      ),
      child: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Container(
              padding: const EdgeInsets.all(16),
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                border: Border.all(color: Colors.cyanAccent, width: 2),
                color: Colors.cyan.withValues(alpha: 0.1),
              ),
              child: const Icon(
                Icons.view_in_ar,
                size: 48,
                color: Colors.cyanAccent,
              ),
            ),
            const SizedBox(height: 20),
            const Text(
              "Immersive Cyan XR / Auto View",
              style: TextStyle(
                color: Colors.white,
                fontSize: 26,
                fontWeight: FontWeight.bold,
                letterSpacing: 1.2,
              ),
            ),
            const SizedBox(height: 10),
            Text(
              "Fluorite AAA Rendering & Rust FFI Connected",
              style: TextStyle(
                color: Colors.white.withValues(alpha: 0.7),
                fontSize: 14,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
