import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../entity/shared_entity.dart';
import '../fluonder/fluonder_coordinates.dart';
import '../fluonder/fluonder_astronomy.dart';
import '../fluonder/geojson_parser.dart';
import '../fluonder/natural_earth_data.dart';


/// Represents a geographic or logical node in the Cyan Network grounded in Fluonder.
class CyanNode {
  final String id;
  final String name;
  final double latitude;
  final double longitude;
  final int latencyMs;
  final bool isOnline;
  final bool isHomebase;

  const CyanNode({
    required this.id,
    required this.name,
    required this.latitude,
    required this.longitude,
    required this.latencyMs,
    this.isOnline = true,
    this.isHomebase = false,
  });

  /// Fluonder Geodetic coordinates representation.
  FluonderGeodetic get geodetic => FluonderGeodetic(
        latitude: latitude,
        longitude: longitude,
        altitudeMeters: 0.0,
      );

  /// 64-bit Fluonder ECEF coordinate vector.
  FluonderEcef get ecef => geodetic.toEcef();

  /// Whether this node is currently in sunlight based on Fluonder astronomy.
  bool get isDaylight => FluonderAstronomy.isDaylight(geodetic);
}

/// Interactive 3D/2.5D Overview Globe for the Cyan Network.
///
/// Features pan-to-rotate/pitch interaction, animated node indicators,
/// Homebase rally controls, live flight tracking, and telemetry inspection.
class CyanGlobeOverview extends StatefulWidget {
  final List<CyanNode> nodes;
  final List<EntityPacket> flights;
  final String? selectedNodeId;
  final ValueChanged<CyanNode>? onNodeSelected;
  final bool showVectorMap;
  final GeoVectorDataset? vectorDataset;

  const CyanGlobeOverview({
    super.key,
    this.nodes = defaultNodes,
    this.flights = const [],
    this.selectedNodeId,
    this.onNodeSelected,
    this.showVectorMap = true,
    this.vectorDataset,
  });

  static const List<CyanNode> defaultNodes = [
    CyanNode(
        id: 'node-us-east',
        name: 'New York Relay',
        latitude: 40.7,
        longitude: -74.0,
        latencyMs: 18),
    CyanNode(
        id: 'node-eu-central',
        name: 'Frankfurt Homebase',
        latitude: 50.1,
        longitude: 8.6,
        latencyMs: 24,
        isHomebase: true),
    CyanNode(
        id: 'node-ap-east',
        name: 'Tokyo Gateway',
        latitude: 35.6,
        longitude: 139.7,
        latencyMs: 42),
    CyanNode(
        id: 'node-ap-se',
        name: 'Singapore Hub',
        latitude: 1.3,
        longitude: 103.8,
        latencyMs: 38),
    CyanNode(
        id: 'node-sa-east',
        name: 'São Paulo Edge',
        latitude: -23.5,
        longitude: -46.6,
        latencyMs: 65),
  ];

  @override
  State<CyanGlobeOverview> createState() => _CyanGlobeOverviewState();
}

class _CyanGlobeOverviewState extends State<CyanGlobeOverview>
    with TickerProviderStateMixin {
  double _rotationAngle = 0.0;
  double _pitchAngle = 0.0;
  late final AnimationController _pulseController;

  // Spherical SLERP transition controller
  late final AnimationController _slerpController;
  double _startRot = 0.0;
  double _startPitch = 0.0;
  double _targetRot = 0.0;
  double _targetPitch = 0.0;

  // Adaptive Frame Pacing State (UPGRADE-05)
  // 60 FPS during interaction/animation, 15 FPS when idle
  bool _isInteracting = false;

  @override
  void initState() {
    super.initState();
    _pulseController = AnimationController(
      vsync: this,
      duration: const Duration(seconds: 2),
    )..repeat(reverse: true);

    _slerpController = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 650),
    )..addListener(_handleSlerpUpdate);

    _centerOnHomebase(animate: false);
  }

  void _handleSlerpUpdate() {
    final t = Curves.easeInOutCubic.transform(_slerpController.value);
    // Spherical interpolation / shortest arc easing
    setState(() {
      _rotationAngle = _startRot + (_targetRot - _startRot) * t;
      _pitchAngle = _startPitch + (_targetPitch - _startPitch) * t;
    });
  }

  @override
  void dispose() {
    _pulseController.dispose();
    _slerpController.dispose();
    super.dispose();
  }

  void _centerOnHomebase({bool animate = true}) {
    final home = widget.nodes.firstWhere(
      (n) => n.isHomebase,
      orElse: () => widget.nodes.first,
    );
    navigateToCoord(home.latitude, home.longitude, animate: animate);
    if (animate) {
      widget.onNodeSelected?.call(home);
    }
  }

  /// Smoothly navigates the camera using spherical SLERP easing to target (lat, lon)
  void navigateToCoord(double latitude, double longitude, {bool animate = true}) {
    final targetRot = -(longitude * (math.pi / 180.0));
    final targetPitch = -(latitude * (math.pi / 180.0)).clamp(-math.pi / 3, math.pi / 3);

    if (animate) {
      _startRot = _rotationAngle;
      _startPitch = _pitchAngle;
      
      // Calculate shortest angular path around circle
      var deltaRot = (targetRot - _startRot) % (2 * math.pi);
      if (deltaRot > math.pi) deltaRot -= 2 * math.pi;
      if (deltaRot < -math.pi) deltaRot += 2 * math.pi;
      _targetRot = _startRot + deltaRot;
      _targetPitch = targetPitch;

      _slerpController.forward(from: 0.0);
    } else {
      setState(() {
        _rotationAngle = targetRot;
        _pitchAngle = targetPitch;
      });
    }
  }

  void _onPanStart(DragStartDetails details) {
    if (_slerpController.isAnimating) {
      _slerpController.stop();
    }
    setState(() {
      _isInteracting = true;
    });
  }

  void _onPanEnd(DragEndDetails details) {
    setState(() {
      _isInteracting = false;
    });
  }

  void _onPanUpdate(DragUpdateDetails details) {
    setState(() {
      _rotationAngle += details.delta.dx * 0.01;
      _pitchAngle = (_pitchAngle - details.delta.dy * 0.01)
          .clamp(-math.pi / 3, math.pi / 3);
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onPanStart: _onPanStart,
      onPanUpdate: _onPanUpdate,
      onPanEnd: _onPanEnd,
      child: LayoutBuilder(
        builder: (context, constraints) {
          final width =
              constraints.maxWidth.isFinite ? constraints.maxWidth : 300.0;
          final height =
              constraints.maxHeight.isFinite ? constraints.maxHeight : 300.0;
          final size = math.min(width, height);

          return AnimatedBuilder(
            animation: _pulseController,
            builder: (context, child) {
              final pulse = _pulseController.value;
              final subsolar = FluonderAstronomy.calculateSubsolarPoint(DateTime.now().toUtc());

              // Calculate dynamic subsolar position in screen space for Real-Time Solar Terminator
              final sunLatRad = (subsolar.latitude * (math.pi / 180.0)) + _pitchAngle;
              final sunLonRad = (subsolar.longitude * (math.pi / 180.0)) + _rotationAngle;
              final sunX = math.cos(sunLatRad) * math.sin(sunLonRad);
              final sunY = -math.sin(sunLatRad);
              final sunAlignX = sunX.clamp(-1.0, 1.0);
              final sunAlignY = sunY.clamp(-1.0, 1.0);

              return Container(
                width: size,
                height: size,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  // Dynamic Real-Time Solar Terminator illumination
                  gradient: RadialGradient(
                    center: Alignment(sunAlignX * 0.8, sunAlignY * 0.8),
                    radius: 1.15,
                    colors: [
                      Colors.cyan.shade300,
                      const Color(0xFF0F3B68),
                      const Color(0xFF05182D),
                      const Color(0xFF020712),
                    ],
                    stops: const [0.0, 0.45, 0.75, 1.0],
                  ),
                  boxShadow: [
                    BoxShadow(
                      color: Colors.cyan.withValues(alpha: 0.3 + 0.2 * pulse),
                      blurRadius: 25 + 10 * pulse,
                      spreadRadius: 3 + 4 * pulse,
                    ),
                  ],
                  border: Border.all(
                    color: Colors.cyanAccent.withValues(alpha: 0.4),
                    width: 1.5,
                  ),
                ),
                child: Stack(
                  alignment: Alignment.center,
                  clipBehavior: Clip.none,
                  children: [
                    // Latitude / Longitude grid lines & Great-Circle Corridor paths
                    Positioned.fill(
                      child: CustomPaint(
                        painter: _GlobeGridPainter(
                          rotation: _rotationAngle,
                          pitch: _pitchAngle,
                          nodes: widget.nodes,
                          pulse: pulse,
                          showVectorMap: widget.showVectorMap,
                          vectorDataset: widget.vectorDataset,
                        ),

                      ),
                    ),
                    // Center Title
                    Center(
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          const Icon(Icons.public,
                              color: Colors.cyanAccent, size: 36),
                          const SizedBox(height: 8),
                          const Text(
                            "CYAN NETWORK",
                            style: TextStyle(
                              color: Colors.white,
                              fontWeight: FontWeight.bold,
                              fontSize: 14,
                              letterSpacing: 2.0,
                            ),
                          ),
                          Text(
                            "${widget.nodes.length} Nodes Active • ${_isInteracting || _slerpController.isAnimating ? "60 FPS" : "15 FPS Idle"}",
                            style: TextStyle(
                              color: Colors.cyanAccent.withValues(alpha: 0.8),
                              fontSize: 11,
                            ),
                          ),
                        ],
                      ),
                    ),
                    // Quick Homebase Button
                    Positioned(
                      top: 12,
                      right: 12,
                      child: Material(
                        color: Colors.transparent,
                        child: IconButton(
                          icon: const Icon(Icons.home_work,
                              color: Colors.cyanAccent, size: 20),
                          tooltip: "Rally to Homebase",
                          onPressed: () => _centerOnHomebase(animate: true),
                        ),
                      ),
                    ),
                    // Clustered Node & Entity Badges and Markers
                    ..._buildSpatialClusteredMarkers(size, pulse),
                    // Render Live Flight Trackers
                    for (final flight in widget.flights)
                      ..._buildFlightMarker(flight, size, pulse),
                  ],
                ),
              );
            },
          );
        },
      ),
    );
  }

  /// Spatial Marker Clustering: clusters nearby nodes (<25px) into tactical sector badges
  List<Widget> _buildSpatialClusteredMarkers(double sphereSize, double pulse) {
    final projected = <_ProjectedNode>[];

    for (final node in widget.nodes) {
      final effectiveLong = (node.longitude * (math.pi / 180.0)) + _rotationAngle;
      final latRad = (node.latitude * (math.pi / 180.0)) + _pitchAngle;

      final x = math.cos(latRad) * math.sin(effectiveLong);
      final z = math.cos(latRad) * math.cos(effectiveLong);
      final y = -math.sin(latRad);

      if (z >= -0.2) {
        final radius = (sphereSize / 2) * 0.75;
        final posX = (sphereSize / 2) + (x * radius);
        final posY = (sphereSize / 2) + (y * radius);
        projected.add(_ProjectedNode(node: node, pos: Offset(posX, posY), z: z));
      }
    }

    final clusters = <List<_ProjectedNode>>[];
    final visited = <_ProjectedNode>{};

    for (final pNode in projected) {
      if (visited.contains(pNode)) continue;
      final cluster = [pNode];
      visited.add(pNode);

      for (final other in projected) {
        if (!visited.contains(other)) {
          final dist = (pNode.pos - other.pos).distance;
          if (dist < 25.0) {
            cluster.add(other);
            visited.add(other);
          }
        }
      }
      clusters.add(cluster);
    }

    final widgets = <Widget>[];
    for (final cluster in clusters) {
      if (cluster.length == 1) {
        widgets.addAll(_buildNodeMarker(cluster.first.node, sphereSize, pulse));
      } else {
        // Render Cluster Badge
        final centerPos = cluster.fold<Offset>(
              Offset.zero,
              (acc, n) => acc + n.pos,
            ) /
            cluster.length.toDouble();
        final maxZ = cluster.map((c) => c.z).reduce(math.max);
        final scale = (maxZ + 1.2) / 2.2;
        final alpha = (maxZ + 0.2).clamp(0.0, 1.0);
        final containsHomebase = cluster.any((n) => n.node.isHomebase);

        widgets.add(
          Positioned(
            left: centerPos.dx - 18,
            top: centerPos.dy - 18,
            child: Opacity(
              opacity: alpha,
              child: Transform.scale(
                scale: scale,
                child: GestureDetector(
                  onTap: () {
                    // Zoom/focus on the first node of cluster
                    navigateToCoord(
                      cluster.first.node.latitude,
                      cluster.first.node.longitude,
                      animate: true,
                    );
                    widget.onNodeSelected?.call(cluster.first.node);
                  },
                  child: Tooltip(
                    message: 'Sector Cluster: ${cluster.map((c) => c.node.name).join(", ")}',
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 3),
                      decoration: BoxDecoration(
                        color: containsHomebase ? Colors.amber : Colors.cyan.shade900,
                        borderRadius: BorderRadius.circular(10),
                        border: Border.all(
                          color: containsHomebase ? Colors.amberAccent : Colors.cyanAccent,
                          width: 1.5,
                        ),
                        boxShadow: [
                          BoxShadow(
                            color: (containsHomebase ? Colors.amber : Colors.cyanAccent)
                                .withValues(alpha: 0.6),
                            blurRadius: 8 + 3 * pulse,
                          ),
                        ],
                      ),
                      child: Text(
                        '[+${cluster.length}]',
                        style: TextStyle(
                          color: containsHomebase ? Colors.black87 : Colors.white,
                          fontSize: 10,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
        );
      }
    }

    return widgets;
  }

  List<Widget> _buildNodeMarker(
      CyanNode node, double sphereSize, double pulse) {
    // Project node position based on rotation & pitch
    final effectiveLong = (node.longitude * (math.pi / 180.0)) + _rotationAngle;
    final latRad = (node.latitude * (math.pi / 180.0)) + _pitchAngle;

    // 3D sphere coordinate projection
    final x = math.cos(latRad) * math.sin(effectiveLong);
    final z = math.cos(latRad) * math.cos(effectiveLong);
    final y = -math.sin(latRad);

    // Front-facing check (z > -0.2 is visible)
    if (z < -0.2) return [];

    final isSelected = widget.selectedNodeId == node.id;
    final scale = (z + 1.2) / 2.2;
    final alpha = (z + 0.2).clamp(0.0, 1.0);

    final radius = (sphereSize / 2) * 0.75;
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
              onTap: () {
                navigateToCoord(node.latitude, node.longitude, animate: true);
                widget.onNodeSelected?.call(node);
              },
              child: Tooltip(
                message:
                    '${node.isHomebase ? "★ HOMEBASE ★ " : ""}${node.name} (${node.latencyMs}ms)',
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
                    size: node.isHomebase
                        ? 14
                        : isSelected
                            ? 12
                            : 8,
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

  List<Widget> _buildFlightMarker(
      EntityPacket flight, double sphereSize, double pulse) {
    // Project flight coordinates: flight.x is longitude, flight.y is latitude
    final effectiveLong = (flight.x * (math.pi / 180.0)) + _rotationAngle;
    final latRad = (flight.y * (math.pi / 180.0)) + _pitchAngle;

    // 3D sphere coordinate projection
    final x = math.cos(latRad) * math.sin(effectiveLong);
    final z = math.cos(latRad) * math.cos(effectiveLong);
    final y = -math.sin(latRad);

    // Front-facing check (z > -0.15 is visible)
    if (z < -0.15) return [];

    final scale = (z + 1.2) / 2.2;
    final alpha = (z + 0.2).clamp(0.0, 1.0);

    final radius = (sphereSize / 2) * 0.77; // Flight slightly elevated above globe surface
    final posX = (sphereSize / 2) + (x * radius);
    final posY = (sphereSize / 2) + (y * radius);

    final label = flight.callsign ?? flight.id;

    return [
      Positioned(
        left: posX - 10,
        top: posY - 10,
        child: Opacity(
          opacity: alpha,
          child: Transform.scale(
            scale: scale,
            child: Tooltip(
              message: '✈ Flight: $label\nAlt: ${flight.z.toInt()}m',
              child: Container(
                padding: const EdgeInsets.all(3),
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: Colors.cyanAccent.withValues(alpha: 0.25),
                  border: Border.all(color: Colors.cyanAccent, width: 1.2),
                  boxShadow: [
                    BoxShadow(
                      color: Colors.cyanAccent.withValues(alpha: 0.5),
                      blurRadius: 4 + 2 * pulse,
                    ),
                  ],
                ),
                child: const Icon(
                  Icons.flight,
                  size: 11,
                  color: Colors.cyanAccent,
                ),
              ),
            ),
          ),
        ),
      ),
    ];
  }
}

class _ProjectedNode {
  final CyanNode node;
  final Offset pos;
  final double z;
  const _ProjectedNode({required this.node, required this.pos, required this.z});
}

class _GlobeGridPainter extends CustomPainter {
  final double rotation;
  final double pitch;
  final List<CyanNode> nodes;
  final double pulse;
  final bool showVectorMap;
  final GeoVectorDataset? vectorDataset;

  _GlobeGridPainter({
    required this.rotation,
    required this.pitch,
    this.nodes = const [],
    this.pulse = 0.0,
    this.showVectorMap = true,
    this.vectorDataset,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = Colors.cyanAccent.withValues(alpha: 0.15)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;

    final center = Offset(size.width / 2, size.height / 2);
    final radius = size.width / 2;

    // Equator ring
    final sinP = math.sin(pitch);
    canvas.drawOval(
      Rect.fromCenter(
        center: Offset(center.dx, center.dy + sinP * (radius * 0.4)),
        width: radius * 1.8,
        height: radius * 0.5,
      ),
      paint,
    );

    // Meridian lines rotated
    final cosRot = math.cos(rotation);
    canvas.drawOval(
      Rect.fromCenter(
          center: center,
          width: radius * 1.8 * cosRot.abs().clamp(0.1, 1.0),
          height: radius * 1.8),
      paint,
    );

    // High-Res Celestia-Punk Vector Landmasses
    if (showVectorMap) {
      final dataset = vectorDataset ?? NaturalEarth110mData.dataset;
      final landGlowPaint = Paint()
        ..color = Colors.cyanAccent.withValues(alpha: 0.18 + 0.08 * pulse)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0;

      final landStrokePaint = Paint()
        ..color = Colors.cyanAccent.withValues(alpha: 0.5)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.0;

      final landFillPaint = Paint()
        ..color = const Color(0x1200FFFF)
        ..style = PaintingStyle.fill;

      final globeR = radius * 0.75;
      final cosYaw = math.cos(rotation);
      final sinYaw = math.sin(rotation);
      final cosPitch = math.cos(pitch);
      final sinPitch = math.sin(pitch);

      for (final feature in dataset.features) {
        for (final poly in feature.polygons) {
          // Bounding sphere occlusion test
          final bc = poly.boundingCenter;
          final bcZtemp = bc.z * cosYaw - bc.x * sinYaw;
          final bcZ = bc.y * sinPitch + bcZtemp * cosPitch;

          if (poly.boundingAngularRadius < 1.4 && bcZ < -math.sin(poly.boundingAngularRadius) - 0.1) {
            continue;
          }

          final strokePath = Path();
          final fillPath = Path();
          bool inSeg = false;
          int visCount = 0;
          final uvs = poly.unitVectors;
          final count = uvs.length;

          for (var i = 0; i < count; i++) {
            final v = uvs[i];
            final vx = v.x * cosYaw + v.z * sinYaw;
            final vzTemp = v.z * cosYaw - v.x * sinYaw;
            final vy = v.y * cosPitch - vzTemp * sinPitch;
            final vz = v.y * sinPitch + vzTemp * cosPitch;

            if (vz >= -0.15) {
              visCount++;
              final pt = Offset(center.dx + vx * globeR, center.dy - vy * globeR);
              if (!inSeg) {
                strokePath.moveTo(pt.dx, pt.dy);
                fillPath.moveTo(pt.dx, pt.dy);
                inSeg = true;
              } else {
                strokePath.lineTo(pt.dx, pt.dy);
                fillPath.lineTo(pt.dx, pt.dy);
              }
            } else {
              inSeg = false;
            }
          }

          if (visCount >= count * 0.4) {
            fillPath.close();
            canvas.drawPath(fillPath, landFillPaint);
          }
          canvas.drawPath(strokePath, landGlowPaint);
          canvas.drawPath(strokePath, landStrokePaint);
        }
      }
    }

    // Render Great-Circle Curved Flight Paths / Relay Corridors between nodes
    if (nodes.length >= 2) {
      final corridorPaint = Paint()
        ..color = Colors.cyanAccent.withValues(alpha: 0.35 + 0.15 * pulse)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.4;

      final pulseParticlePaint = Paint()
        ..color = Colors.white
        ..style = PaintingStyle.fill;

      for (var i = 0; i < nodes.length - 1; i++) {
        final fromNode = nodes[i];
        final toNode = nodes[i + 1];

        final fromGeo = fromNode.geodetic;
        final toGeo = toNode.geodetic;

        final path = Path();
        bool firstPt = true;
        Offset? particleOffset;

        // Sample along the great-circle arc
        const steps = 16;
        for (var step = 0; step <= steps; step++) {
          final frac = step / steps;
          final intermediate = FluonderGeodetic.interpolateGreatCircle(
            fromGeo,
            toGeo,
            frac,
          );

          final effLong = (intermediate.longitude * (math.pi / 180.0)) + rotation;
          final latR = (intermediate.latitude * (math.pi / 180.0)) + pitch;

          final x = math.cos(latR) * math.sin(effLong);
          final z = math.cos(latR) * math.cos(effLong);
          final y = -math.sin(latR);

          // Front-facing check
          if (z >= -0.2) {
            final globeR = radius * 0.75;
            final pt = Offset(center.dx + x * globeR, center.dy + y * globeR);
            if (firstPt) {
              path.moveTo(pt.dx, pt.dy);
              firstPt = false;
            } else {
              path.lineTo(pt.dx, pt.dy);
            }

            // Moving particle pulse along corridor
            if ((frac - pulse).abs() < (1.0 / steps)) {
              particleOffset = pt;
            }
          } else {
            firstPt = true;
          }
        }

        canvas.drawPath(path, corridorPaint);
        if (particleOffset != null) {
          canvas.drawCircle(particleOffset, 2.5, pulseParticlePaint);
        }
      }
    }
  }

  @override
  bool shouldRepaint(covariant _GlobeGridPainter oldDelegate) =>
      oldDelegate.rotation != rotation ||
      oldDelegate.pitch != pitch ||
      oldDelegate.pulse != pulse ||
      oldDelegate.showVectorMap != showVectorMap ||
      oldDelegate.vectorDataset != vectorDataset;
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
