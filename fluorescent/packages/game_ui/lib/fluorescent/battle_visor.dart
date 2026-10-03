import 'package:flutter/material.dart';

enum VisorVisionMode { standard, nightVision, thermal }

class BattleVisorOverlay extends StatelessWidget {
  final VisorVisionMode visionMode;

  const BattleVisorOverlay({
    super.key,
    this.visionMode = VisorVisionMode.standard,
  });

  @override
  Widget build(BuildContext context) {
    Color filterColor;
    switch (visionMode) {
      case VisorVisionMode.nightVision:
        filterColor = const Color(0x3300FF66);
        break;
      case VisorVisionMode.thermal:
        filterColor = const Color(0x33FF6600);
        break;
      case VisorVisionMode.standard:
        filterColor = Colors.transparent;
        break;
    }

    return IgnorePointer(
      child: Stack(
        fit: StackFit.expand,
        children: [
          if (visionMode != VisorVisionMode.standard)
            Container(color: filterColor),
          CustomPaint(
            painter: VisorGlassPainter(),
            size: Size.infinite,
          ),
        ],
      ),
    );
  }
}

class VisorGlassPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final framePaint = Paint()
      ..color = const Color(0x3300E5FF)
      ..strokeWidth = 2.0
      ..style = PaintingStyle.stroke;

    // Corner brackets
    final path = Path()
      ..moveTo(30, 50)..lineTo(120, 50)
      ..moveTo(size.width - 120, 50)..lineTo(size.width - 30, 50)
      ..moveTo(30, size.height - 70)..lineTo(120, size.height - 70)
      ..moveTo(size.width - 120, size.height - 70)..lineTo(size.width - 30, size.height - 70);

    canvas.drawPath(path, framePaint);
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}
