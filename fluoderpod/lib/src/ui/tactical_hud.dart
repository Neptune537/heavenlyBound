import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../state/cyan_state.dart';

/// Tactical HUD overlay adhering to Fluorite AAA specifications.
/// Displays tactical visors, telemetry metrics, and status badges.
class CyanTacticalHud extends ConsumerWidget {
  final Widget? child;
  final int? latencyMs;
  final double? batteryLevel;
  final String? activeNodeName;
  final bool? isXrActive;
  final bool? isAutoActive;

  const CyanTacticalHud({
    super.key,
    this.child,
    this.latencyMs,
    this.batteryLevel,
    this.activeNodeName,
    this.isXrActive,
    this.isAutoActive,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    CyanHardwareTelemetry? telemetry;
    CyanNetworkState? network;
    CyanTelemetryState? worldTelemetry;
    try {
      telemetry = ref.watch(cyanHardwareProvider);
      network = ref.watch(cyanNetworkProvider);
      worldTelemetry = ref.watch(cyanTelemetryProvider);
    } catch (_) {
      // Gracefully allow widget tests without ProviderScope
    }

    final isFallbackMode = telemetry?.isFallbackMode ?? false;
    final effectiveIsXrActive = isXrActive ?? telemetry?.isXrActive ?? true;
    final effectiveIsAutoActive = isAutoActive ?? telemetry?.isCarConnected ?? true;
    final effectiveBattery = batteryLevel ?? telemetry?.xrBattery ?? 1.0;

    final effectiveLatency = latencyMs ?? network?.averageLatencyMs ?? 0;
    final effectiveNodeName = activeNodeName ?? network?.selectedNodeId ?? 'Node';
    final flightCount = worldTelemetry?.flightCount ?? 0;
    final geofenceZones = worldTelemetry?.activeGeofenceZones ?? const [];

    return Stack(
      children: [
        if (child case final c?) Positioned.fill(child: c),

        // Visor border frame (corner brackets)
        Positioned.fill(
          child: IgnorePointer(
            child: CustomPaint(
              painter: _VisorBracketPainter(),
            ),
          ),
        ),

        // Top Telemetry Header
        Positioned(
          top: 36,
          left: 24,
          right: 24,
          child: IgnorePointer(
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                // Network Status
                Container(
                  padding:
                      const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                  decoration: BoxDecoration(
                    color: Colors.black.withValues(alpha: 0.6),
                    borderRadius: BorderRadius.circular(8),
                    border: Border.all(
                        color: Colors.cyanAccent.withValues(alpha: 0.6)),
                  ),
                  child: Row(
                    children: [
                      const Icon(Icons.hub, color: Colors.cyanAccent, size: 16),
                      const SizedBox(width: 6),
                      Text(
                        "$effectiveNodeName • ${effectiveLatency}ms",
                        style: const TextStyle(
                          color: Colors.white,
                          fontSize: 12,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                    ],
                  ),
                ),

                // Hardware & Subsystems
                if (!isFallbackMode)
                  Row(
                    children: [
                      _buildStatusChip(
                        icon: Icons.view_in_ar,
                        label: "XR",
                        isActive: effectiveIsXrActive,
                      ),
                      const SizedBox(width: 8),
                      _buildStatusChip(
                        icon: Icons.directions_car,
                        label: "AUTO",
                        isActive: effectiveIsAutoActive,
                      ),
                      if (flightCount > 0) ...[
                        const SizedBox(width: 8),
                        _buildStatusChip(
                          icon: Icons.flight,
                          label: "$flightCount FLIGHTS",
                          isActive: true,
                        ),
                      ],
                      if (geofenceZones.isNotEmpty) ...[
                        const SizedBox(width: 8),
                        _buildStatusChip(
                          icon: Icons.fence,
                          label: geofenceZones.first,
                          isActive: true,
                        ),
                      ],
                      const SizedBox(width: 8),
                      Container(
                        padding: const EdgeInsets.symmetric(
                            horizontal: 10, vertical: 6),
                        decoration: BoxDecoration(
                          color: Colors.black.withValues(alpha: 0.6),
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(
                              color: Colors.cyanAccent.withValues(alpha: 0.6)),
                        ),
                        child: Row(
                          children: [
                            Icon(
                              effectiveBattery > 0.2
                                  ? Icons.battery_charging_full
                                  : Icons.battery_alert,
                              color: effectiveBattery > 0.2
                                  ? Colors.cyanAccent
                                  : Colors.redAccent,
                              size: 16,
                            ),
                            const SizedBox(width: 4),
                            Text(
                              "${(effectiveBattery * 100).toInt()}%",
                              style: const TextStyle(
                                  color: Colors.white, fontSize: 12),
                            ),
                          ],
                        ),
                      ),
                    ],
                  )
                else
                  Container(
                    padding:
                        const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                    decoration: BoxDecoration(
                      color: Colors.black.withValues(alpha: 0.6),
                      borderRadius: BorderRadius.circular(8),
                      border: Border.all(
                          color: Colors.orangeAccent.withValues(alpha: 0.6)),
                    ),
                    child: Row(
                      children: const [
                        Icon(Icons.warning_amber_rounded,
                            color: Colors.orangeAccent, size: 16),
                        SizedBox(width: 6),
                        Text(
                          "FALLBACK MODE",
                          style: TextStyle(
                            color: Colors.orangeAccent,
                            fontSize: 12,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ],
                    ),
                  ),
              ],
            ),
          ),
        ),

        // Center Dynamic Reticle
        Center(
          child: IgnorePointer(
            child: Container(
              width: 80,
              height: 80,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                border: Border.all(
                    color: Colors.cyanAccent.withValues(alpha: 0.4),
                    width: 1.5),
              ),
              child: Stack(
                alignment: Alignment.center,
                children: [
                  Container(
                    width: 6,
                    height: 6,
                    decoration: const BoxDecoration(
                      shape: BoxShape.circle,
                      color: Colors.cyanAccent,
                    ),
                  ),
                  Positioned(
                    top: 4,
                    child: Container(
                        width: 1.5, height: 8, color: Colors.cyanAccent),
                  ),
                  Positioned(
                    bottom: 4,
                    child: Container(
                        width: 1.5, height: 8, color: Colors.cyanAccent),
                  ),
                  Positioned(
                    left: 4,
                    child: Container(
                        width: 8, height: 1.5, color: Colors.cyanAccent),
                  ),
                  Positioned(
                    right: 4,
                    child: Container(
                        width: 8, height: 1.5, color: Colors.cyanAccent),
                  ),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildStatusChip({
    required IconData icon,
    required String label,
    required bool isActive,
  }) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
      decoration: BoxDecoration(
        color: Colors.black.withValues(alpha: 0.6),
        borderRadius: BorderRadius.circular(8),
        border: Border.all(
          color:
              isActive ? Colors.cyanAccent : Colors.grey.withValues(alpha: 0.5),
        ),
      ),
      child: Row(
        children: [
          Icon(
            icon,
            size: 14,
            color: isActive ? Colors.cyanAccent : Colors.grey,
          ),
          const SizedBox(width: 4),
          Text(
            label,
            style: TextStyle(
              color: isActive ? Colors.white : Colors.grey,
              fontSize: 11,
              fontWeight: FontWeight.bold,
            ),
          ),
        ],
      ),
    );
  }
}

class _VisorBracketPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = Colors.cyanAccent.withValues(alpha: 0.6)
      ..strokeWidth = 2.0
      ..style = PaintingStyle.stroke;

    const bracketLen = 30.0;
    const padding = 16.0;

    // Top-Left
    canvas.drawLine(const Offset(padding, padding + bracketLen),
        const Offset(padding, padding), paint);
    canvas.drawLine(const Offset(padding, padding),
        const Offset(padding + bracketLen, padding), paint);

    // Top-Right
    canvas.drawLine(Offset(size.width - padding - bracketLen, padding),
        Offset(size.width - padding, padding), paint);
    canvas.drawLine(Offset(size.width - padding, padding),
        Offset(size.width - padding, padding + bracketLen), paint);

    // Bottom-Left
    canvas.drawLine(Offset(padding, size.height - padding - bracketLen),
        Offset(padding, size.height - padding), paint);
    canvas.drawLine(Offset(padding, size.height - padding),
        Offset(padding + bracketLen, size.height - padding), paint);

    // Bottom-Right
    canvas.drawLine(
        Offset(size.width - padding - bracketLen, size.height - padding),
        Offset(size.width - padding, size.height - padding),
        paint);
    canvas.drawLine(
        Offset(size.width - padding, size.height - padding - bracketLen),
        Offset(size.width - padding, size.height - padding),
        paint);
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}
