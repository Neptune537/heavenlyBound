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

    final scanlinePath = Path();
    for (double y = 0; y < size.height; y += spacing) {
      scanlinePath.moveTo(0, y);
      scanlinePath.lineTo(size.width, y);
    }
    canvas.drawPath(scanlinePath, linePaint);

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

/// Tactical Node Marker 2D UI Widget for planetary and tactical viewports.
/// Combines CRT phosphor aesthetics with high-precision reticle brackets,
/// pulsing beacon rings, status dots, and tactical telemetry tags.
class TacticalNodeMarker extends StatelessWidget {
  final String label;
  final String? subLabel;
  final Color accentColor;
  final bool isOnline;
  final bool isHomebase;
  final bool isSelected;
  final int? latencyMs;
  final double pulsePhase;
  final VoidCallback? onTap;

  const TacticalNodeMarker({
    super.key,
    required this.label,
    this.subLabel,
    this.accentColor = const Color(0xFF00FFFF),
    this.isOnline = true,
    this.isHomebase = false,
    this.isSelected = false,
    this.latencyMs,
    this.pulsePhase = 0.0,
    this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    final effectiveColor = isHomebase
        ? const Color(0xFF00FFFF)
        : (isOnline ? accentColor : const Color(0xFFFF5252));

    return GestureDetector(
      onTap: onTap,
      behavior: HitTestBehavior.opaque,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          // Tactical Reticle & Pulsing Beacon Core
          SizedBox(
            width: 32,
            height: 32,
            child: CustomPaint(
              painter: _TacticalMarkerIconPainter(
                color: effectiveColor,
                isSelected: isSelected,
                isHomebase: isHomebase,
                pulsePhase: pulsePhase,
              ),
            ),
          ),
          const SizedBox(height: 2),
          // Attached 2D Telemetry Tag
          TacticalTelemetryTag(
            label: label,
            subLabel: subLabel,
            accentColor: effectiveColor,
            isOnline: isOnline,
            latencyMs: latencyMs,
          ),
        ],
      ),
    );
  }
}

class _TacticalMarkerIconPainter extends CustomPainter {
  final Color color;
  final bool isSelected;
  final bool isHomebase;
  final double pulsePhase;

  _TacticalMarkerIconPainter({
    required this.color,
    required this.isSelected,
    required this.isHomebase,
    required this.pulsePhase,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width / 2, size.height / 2);

    // 1. Pulsing radar wave ring
    final pulseRadius = 5.0 + (pulsePhase * 9.0);
    final ringPaint = Paint()
      ..color = color.withValues(alpha: (1.0 - pulsePhase).clamp(0.0, 0.8))
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.2;
    canvas.drawCircle(center, pulseRadius, ringPaint);

    // 2. Selection Corner Brackets
    if (isSelected || isHomebase) {
      final bracketPaint = Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.4;
      const bracketSize = 5.0;
      const margin = 2.0;

      // Top-Left
      canvas.drawLine(const Offset(margin, margin + bracketSize), const Offset(margin, margin), bracketPaint);
      canvas.drawLine(const Offset(margin, margin), const Offset(margin + bracketSize, margin), bracketPaint);

      // Top-Right
      canvas.drawLine(Offset(size.width - margin - bracketSize, margin), Offset(size.width - margin, margin), bracketPaint);
      canvas.drawLine(Offset(size.width - margin, margin), Offset(size.width - margin, margin + bracketSize), bracketPaint);

      // Bottom-Left
      canvas.drawLine(Offset(margin, size.height - margin - bracketSize), Offset(margin, size.height - margin), bracketPaint);
      canvas.drawLine(Offset(margin, size.height - margin), Offset(margin + bracketSize, size.height - margin), bracketPaint);

      // Bottom-Right
      canvas.drawLine(Offset(size.width - margin - bracketSize, size.height - margin), Offset(size.width - margin, size.height - margin), bracketPaint);
      canvas.drawLine(Offset(size.width - margin, size.height - margin - bracketSize), Offset(size.width - margin, size.height - margin), bracketPaint);
    }

    // 3. Central Anchor Core Dot & Glow
    final glowPaint = Paint()
      ..color = color.withValues(alpha: 0.5)
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4.0);
    canvas.drawCircle(center, 5.0, glowPaint);

    final corePaint = Paint()
      ..color = isHomebase ? Colors.white : color
      ..style = PaintingStyle.fill;
    canvas.drawCircle(center, 3.5, corePaint);
  }

  @override
  bool shouldRepaint(covariant _TacticalMarkerIconPainter oldDelegate) =>
      oldDelegate.color != color ||
      oldDelegate.isSelected != isSelected ||
      oldDelegate.isHomebase != isHomebase ||
      oldDelegate.pulsePhase != pulsePhase;
}

