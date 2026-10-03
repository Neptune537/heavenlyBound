import 'dart:math' as math;
import 'package:flutter/material.dart';

class HolographicRadar extends StatelessWidget {
  final List<Offset> enemyBlips;
  final List<Offset> friendlyBlips;
  final double sweepAngle;

  const HolographicRadar({
    super.key,
    this.enemyBlips = const [],
    this.friendlyBlips = const [],
    this.sweepAngle = 0.0,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 140,
      height: 140,
      decoration: BoxDecoration(
        color: Colors.black.withAlpha(180),
        shape: BoxShape.circle,
        border: Border.all(color: const Color(0xFF00E5FF).withAlpha(120), width: 1.5),
        boxShadow: const [BoxShadow(color: Colors.black87, blurRadius: 8)],
      ),
      child: CustomPaint(
        painter: RadarPainter(
          enemyBlips: enemyBlips,
          friendlyBlips: friendlyBlips,
          sweepAngle: sweepAngle,
        ),
      ),
    );
  }
}

class RadarPainter extends CustomPainter {
  final List<Offset> enemyBlips;
  final List<Offset> friendlyBlips;
  final double sweepAngle;

  RadarPainter({
    required this.enemyBlips,
    required this.friendlyBlips,
    required this.sweepAngle,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width * 0.5, size.height * 0.5);
    final radius = size.width * 0.5;

    final gridPaint = Paint()
      ..color = const Color(0x3300E5FF)
      ..style = PaintingStyle.stroke;

    canvas.drawCircle(center, radius * 0.5, gridPaint);
    canvas.drawLine(Offset(center.dx, 0), Offset(center.dx, size.height), gridPaint);
    canvas.drawLine(Offset(0, center.dy), Offset(size.width, center.dy), gridPaint);

    // Radar sweep line
    final sweepX = center.dx + radius * math.cos(sweepAngle);
    final sweepY = center.dy + radius * math.sin(sweepAngle);
    canvas.drawLine(
      center,
      Offset(sweepX, sweepY),
      Paint()..color = const Color(0x8800FF9D)..strokeWidth = 1.5,
    );

    // Friendly blips
    final friendlyPaint = Paint()..color = const Color(0xFF00FF9D);
    for (var blip in friendlyBlips) {
      canvas.drawCircle(center + blip * radius * 0.8, 3, friendlyPaint);
    }

    // Hostile blips
    final enemyPaint = Paint()..color = const Color(0xFFFF3D00);
    for (var blip in enemyBlips) {
      canvas.drawCircle(center + blip * radius * 0.8, 3.5, enemyPaint);
    }
  }

  @override
  bool shouldRepaint(covariant RadarPainter oldDelegate) => true;
}
