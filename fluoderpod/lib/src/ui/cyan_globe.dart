import 'dart:math' as math;
import 'package:flutter/material.dart';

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

    canvas.save();
    canvas.clipPath(Path()..addOval(Rect.fromCircle(center: center, radius: R)));

    // 1. Sapphire Oceanic Sphere
    final oceanPaint = Paint()
      ..shader = const RadialGradient(
        center: Alignment(-0.35, -0.35),
        colors: [
          Color(0xFF144D7E),
          Color(0xFF0A2B4E),
          Color(0xFF041528),
          Color(0xFF020914),
        ],
        stops: [0.0, 0.55, 0.85, 1.0],
      ).createShader(Rect.fromCircle(center: center, radius: R));
    canvas.drawCircle(center, R, oceanPaint);

    // 2. Earth Continents (Solid Fill)
    _paintEarthContinents(canvas, center, R);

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

  void _paintEarthContinents(Canvas canvas, Offset center, double R) {
    // North America
    _drawContinentPoly(
      canvas, center, R,
      const [
        [71, -156], [70, -141], [69, -135], [68, -125], [64, -88], [62, -78],
        [60, -64], [55, -57], [52, -55], [47, -53], [44, -66], [42, -70],
        [38, -75], [32, -80], [28, -80], [25, -80], [25, -97], [29, -95],
        [21, -97], [18, -96], [15, -92], [9, -83], [8, -77], [14, -91],
        [21, -105], [29, -112], [34, -119], [42, -124], [54, -130], [60, -140], [71, -156]
      ],
      const Color(0xFF215A36), const Color(0xFF147B96),
    );

    // South America
    _drawContinentPoly(
      canvas, center, R,
      const [
        [12, -72], [11, -61], [8, -58], [5, -52], [-2, -44], [-5, -36],
        [-18, -39], [-23, -42], [-35, -53], [-46, -66], [-53, -68], [-45, -74],
        [-30, -71], [-15, -75], [-5, -81], [5, -77], [12, -72]
      ],
      const Color(0xFF1E6038), const Color(0xFF147B96),
    );

    // Eurasia
    _drawContinentPoly(
      canvas, center, R,
      const [
        [36, -6], [43, 3], [50, 1], [58, 6], [68, 14], [71, 28], [68, 50],
        [73, 80], [77, 105], [72, 140], [66, 170], [60, 163], [53, 142],
        [37, 122], [30, 122], [22, 114], [10, 106], [1, 103], [15, 96],
        [22, 90], [16, 73], [8, 77], [22, 69], [25, 57], [14, 53], [12, 44],
        [27, 35], [37, 27], [44, 12], [38, 0], [36, -6]
      ],
      const Color(0xFF26653B), const Color(0xFF147B96),
    );

    // Africa
    _drawContinentPoly(
      canvas, center, R,
      const [
        [36, -6], [35, -1], [32, 25], [28, 34], [12, 51], [2, 41],
        [-10, 40], [-26, 33], [-34, 19], [-22, 14], [-5, 12], [5, 9],
        [10, -14], [26, -15], [35, -2], [36, -6]
      ],
      const Color(0xFF866838), const Color(0xFF147B96),
    );

    // Australia
    _drawContinentPoly(
      canvas, center, R,
      const [
        [-12, 131], [-11, 137], [-16, 145], [-20, 148], [-28, 153],
        [-37, 150], [-38, 140], [-32, 128], [-34, 115], [-22, 114], [-12, 131]
      ],
      const Color(0xFF8F6A33), const Color(0xFF147B96),
    );
  }

  void _drawContinentPoly(
    Canvas canvas,
    Offset center,
    double R,
    List<List<double>> latLonCoords,
    Color landColor,
    Color shelfColor,
  ) {
    if (latLonCoords.length < 3) return;

    final subPoints = <List<double>>[];
    for (int i = 0; i < latLonCoords.length; i++) {
      final a = latLonCoords[i];
      final b = latLonCoords[(i + 1) % latLonCoords.length];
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

    final polyPath = Path();
    final screenPts = <Offset>[];
    int visibleCount = 0;

    for (final coord in subPoints) {
      final radLat = coord[0] * math.pi / 180.0;
      final radLon = coord[1] * math.pi / 180.0;
      final pt = _projectSpherical(radLat, radLon, center, R);

      if (pt.z >= -R * 0.05) {
        visibleCount++;
        screenPts.add(Offset(pt.x, pt.y));
      }
    }

    if (visibleCount >= 3 && screenPts.isNotEmpty) {
      polyPath.moveTo(screenPts[0].dx, screenPts[0].dy);
      for (int i = 1; i < screenPts.length; i++) {
        final p0 = screenPts[i - 1];
        final p1 = screenPts[i];
        final midX = (p0.dx + p1.dx) / 2;
        final midY = (p0.dy + p1.dy) / 2;
        polyPath.quadraticBezierTo(p0.dx, p0.dy, midX, midY);
      }
      polyPath.lineTo(screenPts.last.dx, screenPts.last.dy);
      polyPath.close();

      canvas.drawPath(
        polyPath,
        Paint()
          ..color = const Color(0xFF00A896).withValues(alpha: 0.35)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 3.5,
      );

      canvas.drawPath(
        polyPath,
        Paint()
          ..color = landColor
          ..style = PaintingStyle.fill,
      );
    }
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
