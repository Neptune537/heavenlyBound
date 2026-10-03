import 'package:flutter/material.dart';

class DynamicReticle extends StatelessWidget {
  final bool isTargetLocked;
  final double ballisticLeadOffset;

  const DynamicReticle({
    super.key,
    this.isTargetLocked = false,
    this.ballisticLeadOffset = 0.0,
  });

  @override
  Widget build(BuildContext context) {
    final reticleColor = isTargetLocked ? const Color(0xFFFF3D00) : const Color(0xFF00E5FF);

    return Center(
      child: Transform.translate(
        offset: Offset(ballisticLeadOffset * 20.0, 0),
        child: Container(
          width: 52,
          height: 52,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            border: Border.all(color: reticleColor.withAlpha(160), width: 1.5),
          ),
          child: Stack(
            alignment: Alignment.center,
            children: [
              Container(
                width: 6,
                height: 6,
                decoration: BoxDecoration(
                  color: isTargetLocked ? Colors.redAccent : const Color(0xFF00FF9D),
                  shape: BoxShape.circle,
                ),
              ),
              if (isTargetLocked)
                Positioned(
                  top: 2,
                  child: Text('LOCK', style: TextStyle(color: reticleColor, fontSize: 8, fontWeight: FontWeight.bold)),
                ),
            ],
          ),
        ),
      ),
    );
  }
}
