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

/// Interactive 3D/2.5D Overview Globe for the Cyan Network.
///
/// Features pan-to-rotate/pitch interaction, animated node indicators,
/// Homebase rally controls, and live telemetry inspection.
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
    // Center yaw and pitch directly over the home node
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
      _rotationAngle += details.delta.dx * 0.01;
      // Dragging UP (delta.dy < 0) tilts North upward, dragging DOWN tilts South downward
      _pitchAngle = (_pitchAngle - details.delta.dy * 0.01).clamp(-math.pi / 3, math.pi / 3);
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
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  gradient: RadialGradient(
                    colors: [
                      Colors.cyan.shade300,
                      Colors.blue.shade900,
                      const Color(0xFF020B1A),
                    ],
                    stops: const [0.0, 0.7, 1.0],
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
                    // Latitude / Longitude grid lines
                    Positioned.fill(
                      child: CustomPaint(
                        painter: _GlobeGridPainter(rotation: _rotationAngle, pitch: _pitchAngle),
                      ),
                    ),
                    // Center Title
                    Center(
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          const Icon(Icons.public, color: Colors.cyanAccent, size: 36),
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
                            "${widget.nodes.length} Nodes Active",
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
                          icon: const Icon(Icons.home_work, color: Colors.cyanAccent, size: 20),
                          tooltip: "Rally to Homebase",
                          onPressed: () => _centerOnHomebase(animate: true),
                        ),
                      ),
                    ),
                    // Render Interactive Node Markers directly inside Stack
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

class _GlobeGridPainter extends CustomPainter {
  final double rotation;
  final double pitch;

  _GlobeGridPainter({required this.rotation, required this.pitch});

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
      Rect.fromCenter(center: center, width: radius * 1.8 * cosRot.abs().clamp(0.1, 1.0), height: radius * 1.8),
      paint,
    );
  }

  @override
  bool shouldRepaint(covariant _GlobeGridPainter oldDelegate) =>
      oldDelegate.rotation != rotation || oldDelegate.pitch != pitch;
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

