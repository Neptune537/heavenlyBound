import 'dart:math' as math;
import 'package:flutter/material.dart';

/// Procedural CRT Phosphor Scanline Overlay for 2D Tactical Viewports.
/// Simulates cathode ray tube (CRT) raster beams, phosphor luminescence glow,
/// and subtle scanline modulation.
class CrtPhosphorScanlines extends StatefulWidget {
  final double scanlineSpacing;
  final double scanlineOpacity;
  final Color phosphorColor;
  final bool animateScanRoll;
  final double curvature;
  final Widget? child;

  const CrtPhosphorScanlines({
    super.key,
    this.scanlineSpacing = 3.0,
    this.scanlineOpacity = 0.12,
    this.phosphorColor = const Color(0xFF00FFFF),
    this.animateScanRoll = true,
    this.curvature = 0.0,
    this.child,
  });

  @override
  State<CrtPhosphorScanlines> createState() => _CrtPhosphorScanlinesState();
}

class _CrtPhosphorScanlinesState extends State<CrtPhosphorScanlines>
    with SingleTickerProviderStateMixin {
  late final AnimationController _scanController;

  @override
  void initState() {
    super.initState();
    _scanController = AnimationController(
      vsync: this,
      duration: const Duration(seconds: 8),
    );
    if (widget.animateScanRoll) {
      _scanController.repeat();
    }
  }

  @override
  void didUpdateWidget(covariant CrtPhosphorScanlines oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.animateScanRoll != oldWidget.animateScanRoll) {
      if (widget.animateScanRoll) {
        _scanController.repeat();
      } else {
        _scanController.stop();
      }
    }
  }

  @override
  void dispose() {
    _scanController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        if (widget.child != null) Positioned.fill(child: widget.child!),
        Positioned.fill(
          child: IgnorePointer(
            child: AnimatedBuilder(
              animation: _scanController,
              builder: (context, _) {
                return CustomPaint(
                  painter: _CrtScanlinePainter(
                    spacing: widget.scanlineSpacing,
                    opacity: widget.scanlineOpacity,
                    phosphorColor: widget.phosphorColor,
                    phase: _scanController.value,
                  ),
                );
              },
            ),
          ),
        ),
      ],
    );
  }
}

class _CrtScanlinePainter extends CustomPainter {
  final double spacing;
  final double opacity;
  final Color phosphorColor;
  final double phase;

  _CrtScanlinePainter({
    required this.spacing,
    required this.opacity,
    required this.phosphorColor,
    required this.phase,
  });

  @override
  void paint(Canvas canvas, Size size) {
    if (size.width <= 0 || size.height <= 0) return;

    final linePaint = Paint()
      ..color = Colors.black.withValues(alpha: opacity)
      ..strokeWidth = 1.0;

    for (double y = 0; y < size.height; y += spacing) {
      canvas.drawLine(Offset(0, y), Offset(size.width, y), linePaint);
    }

    // Phosphor sweep band (rolling vertical beam)
    final sweepY = (phase * (size.height + 120.0)) - 60.0;
    final sweepPaint = Paint()
      ..shader = LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: [
          Colors.transparent,
          phosphorColor.withValues(alpha: opacity * 0.45),
          phosphorColor.withValues(alpha: opacity * 0.85),
          phosphorColor.withValues(alpha: opacity * 0.45),
          Colors.transparent,
        ],
        stops: const [0.0, 0.35, 0.5, 0.65, 1.0],
      ).createShader(Rect.fromLTWH(0, sweepY - 40, size.width, 80));

    canvas.drawRect(Rect.fromLTWH(0, sweepY - 40, size.width, 80), sweepPaint);

    // Phosphor vignette corner falloff
    final vignettePaint = Paint()
      ..shader = RadialGradient(
        center: Alignment.center,
        radius: 1.1,
        colors: [
          Colors.transparent,
          Colors.transparent,
          Colors.black.withValues(alpha: 0.35),
          Colors.black.withValues(alpha: 0.75),
        ],
        stops: const [0.0, 0.65, 0.9, 1.0],
      ).createShader(Rect.fromLTWH(0, 0, size.width, size.height));

    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), vignettePaint);
  }

  @override
  bool shouldRepaint(covariant _CrtScanlinePainter oldDelegate) =>
      oldDelegate.spacing != spacing ||
      oldDelegate.opacity != opacity ||
      oldDelegate.phosphorColor != phosphorColor ||
      oldDelegate.phase != phase;
}

/// Tactical 2D Telemetry Tag displaying callsigns, coordinates, and latency.
class TacticalTelemetryTag extends StatelessWidget {
  final String label;
  final String? subLabel;
  final Color accentColor;
  final bool isOnline;
  final int? latencyMs;

  const TacticalTelemetryTag({
    super.key,
    required this.label,
    this.subLabel,
    this.accentColor = const Color(0xFF00FFFF),
    this.isOnline = true,
    this.latencyMs,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 3),
      decoration: BoxDecoration(
        color: Colors.black.withValues(alpha: 0.8),
        borderRadius: BorderRadius.circular(4),
        border: Border.all(color: accentColor.withValues(alpha: 0.8), width: 1.0),
        boxShadow: [
          BoxShadow(
            color: accentColor.withValues(alpha: 0.3),
            blurRadius: 6,
          ),
        ],
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 6,
            height: 6,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              color: isOnline ? accentColor : Colors.redAccent,
            ),
          ),
          const SizedBox(width: 5),
          Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                label,
                style: TextStyle(
                  color: Colors.white,
                  fontSize: 10,
                  fontWeight: FontWeight.bold,
                  letterSpacing: 0.5,
                ),
              ),
              if (subLabel != null || latencyMs != null)
                Text(
                  subLabel ?? '${latencyMs ?? 0}ms',
                  style: TextStyle(
                    color: accentColor.withValues(alpha: 0.85),
                    fontSize: 8,
                    fontFamily: 'monospace',
                  ),
                ),
            ],
          ),
        ],
      ),
    );
  }
}
