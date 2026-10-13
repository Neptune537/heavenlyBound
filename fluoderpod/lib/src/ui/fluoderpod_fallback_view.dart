import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../entity/shared_entity.dart';

/// Fallback tactical radar view rendered when the native Vulkan `.so`
/// or WebGPU renderer is unavailable.
///
/// Ensures the application gracefully degrades (Deliverable D4) rather than
/// displaying an empty texture or crashing.
class FluoderpodFallbackView extends StatefulWidget {
  final List<EntityPacket> entities;
  final String? activeGeofenceZone;
  final int targetFps;
  final VoidCallback? onRetryNative;

  const FluoderpodFallbackView({
    super.key,
    this.entities = const [],
    this.activeGeofenceZone,
    this.targetFps = 60,
    this.onRetryNative,
  });

  @override
  State<FluoderpodFallbackView> createState() => _FluoderpodFallbackViewState();
}

class _FluoderpodFallbackViewState extends State<FluoderpodFallbackView>
    with SingleTickerProviderStateMixin {
  late final AnimationController _sweepController;

  @override
  void initState() {
    super.initState();
    _sweepController = AnimationController(
      vsync: this,
      duration: const Duration(seconds: 4),
    )..repeat();
  }

  @override
  void dispose() {
    _sweepController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final aircraftCount = widget.entities
        .where((e) => e.type == FluoderpodEntityType.aircraft)
        .length;
    final taskCount = widget.entities
        .where((e) => e.type == FluoderpodEntityType.task)
        .length;

    return Container(
      decoration: const BoxDecoration(
        color: Color(0xFF040B14),
      ),
      child: Stack(
        fit: StackFit.expand,
        children: [
          // Animated radar grid and sweep
          AnimatedBuilder(
            animation: _sweepController,
            builder: (context, child) {
              return CustomPaint(
                painter: _FallbackRadarPainter(
                  sweepAngle: _sweepController.value * 2 * math.pi,
                  entities: widget.entities,
                ),
              );
            },
          ),

          // Top Subsystem Status Banner
          Positioned(
            top: 20,
            left: 20,
            right: 20,
            child: Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 8,
              runSpacing: 8,
              children: [
                // Fallback indicator badge
                Container(
                  padding:
                      const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                  decoration: BoxDecoration(
                    color: Colors.amber.withValues(alpha: 0.15),
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(
                      color: Colors.amberAccent.withValues(alpha: 0.8),
                    ),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      const Icon(Icons.shield_outlined,
                          color: Colors.amberAccent, size: 14),
                      const SizedBox(width: 6),
                      Text(
                        "FALLBACK RADAR • ${widget.targetFps} FPS",
                        style: const TextStyle(
                          color: Colors.amberAccent,
                          fontSize: 11,
                          fontWeight: FontWeight.bold,
                          letterSpacing: 0.8,
                        ),
                      ),
                    ],
                  ),
                ),

                // Geofence zone banner if active
                if (widget.activeGeofenceZone != null)
                  Container(
                    padding:
                        const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                    decoration: BoxDecoration(
                      color: Colors.cyanAccent.withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(
                        color: Colors.cyanAccent.withValues(alpha: 0.8),
                      ),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        const Icon(Icons.fence,
                            color: Colors.cyanAccent, size: 14),
                        const SizedBox(width: 6),
                        Text(
                          "GEOFENCE: ${widget.activeGeofenceZone}",
                          style: const TextStyle(
                            color: Colors.cyanAccent,
                            fontSize: 11,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ],
                    ),
                  ),
              ],
            ),
          ),

          // Bottom Entity Metrics Card
          Positioned(
            bottom: 24,
            left: 24,
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
              decoration: BoxDecoration(
                color: Colors.black.withValues(alpha: 0.75),
                borderRadius: BorderRadius.circular(8),
                border: Border.all(
                    color: Colors.cyanAccent.withValues(alpha: 0.4)),
              ),
              child: Wrap(
                spacing: 14,
                runSpacing: 8,
                children: [
                  _metricChip(Icons.flight, "$aircraftCount Flights",
                      Colors.cyanAccent),
                  _metricChip(
                      Icons.assignment, "$taskCount Tasks", Colors.greenAccent),
                  _metricChip(
                      Icons.radar,
                      "${widget.entities.length} Tracked",
                      Colors.blueAccent),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _metricChip(IconData icon, String label, Color color) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(icon, color: color, size: 15),
        const SizedBox(width: 5),
        Text(
          label,
          style: TextStyle(
            color: color,
            fontSize: 12,
            fontWeight: FontWeight.w600,
          ),
        ),
      ],
    );
  }
}

class _FallbackRadarPainter extends CustomPainter {
  final double sweepAngle;
  final List<EntityPacket> entities;

  _FallbackRadarPainter({
    required this.sweepAngle,
    required this.entities,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width / 2, size.height / 2);
    final radius = math.min(size.width, size.height) * 0.42;

    final gridPaint = Paint()
      ..color = Colors.cyanAccent.withValues(alpha: 0.2)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;

    // Draw concentric radar rings
    for (var i = 1; i <= 4; i++) {
      final r = radius * (i / 4);
      canvas.drawCircle(center, r, gridPaint);
    }

    // Crosshairs
    canvas.drawLine(
      Offset(center.dx - radius, center.dy),
      Offset(center.dx + radius, center.dy),
      gridPaint,
    );
    canvas.drawLine(
      Offset(center.dx, center.dy - radius),
      Offset(center.dx, center.dy + radius),
      gridPaint,
    );

    // Rotating sweep cone
    final sweepPaint = Paint()
      ..shader = SweepGradient(
        center: FractionalOffset.center,
        startAngle: sweepAngle - 0.5,
        endAngle: sweepAngle,
        colors: [
          Colors.transparent,
          Colors.cyanAccent.withValues(alpha: 0.25),
        ],
      ).createShader(Rect.fromCircle(center: center, radius: radius));

    canvas.drawCircle(center, radius, sweepPaint);

    // Plot entity markers normalized within radar range
    final entityPaint = Paint()..style = PaintingStyle.fill;

    for (final e in entities) {
      // Map lon (-180..180) and lat (-90..90) to radar disc
      final nx = (e.x / 180.0) * (radius * 0.85);
      final ny = (-e.y / 90.0) * (radius * 0.85);
      final pos = Offset(center.dx + nx, center.dy + ny);

      if (e.type == FluoderpodEntityType.aircraft) {
        entityPaint.color = Colors.cyanAccent;
        canvas.drawCircle(pos, 3.5, entityPaint);
      } else if (e.type == FluoderpodEntityType.task) {
        entityPaint.color = Colors.greenAccent;
        canvas.drawRect(
            Rect.fromCenter(center: pos, width: 6, height: 6), entityPaint);
      } else {
        entityPaint.color = Colors.blueAccent;
        canvas.drawCircle(pos, 3.0, entityPaint);
      }
    }
  }

  @override
  bool shouldRepaint(covariant _FallbackRadarPainter oldDelegate) {
    return oldDelegate.sweepAngle != sweepAngle ||
        oldDelegate.entities.length != entities.length;
  }
}
