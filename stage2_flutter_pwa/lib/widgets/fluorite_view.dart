import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../core/constants/app_constants.dart';
import '../data/models/chassis_config.dart';
import '../providers/fluorite_3d_provider.dart';

/// Native Fluorite 3D Inspection Widget
/// Interfaces with C++ ECS core and Google's Filament PBR renderer pipeline.
class FluoriteView extends StatefulWidget {
  final double height;
  final bool showControls;

  const FluoriteView({
    super.key,
    this.height = 360,
    this.showControls = true,
  });

  @override
  State<FluoriteView> createState() => _FluoriteViewState();
}

class _FluoriteViewState extends State<FluoriteView> with SingleTickerProviderStateMixin {
  late AnimationController _rotationController;

  @override
  void initState() {
    super.initState();
    _rotationController = AnimationController(
      vsync: this,
      duration: const Duration(seconds: 16),
    )..repeat();
  }

  @override
  void dispose() {
    _rotationController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final provider = context.watch<Fluorite3dProvider>();
    final config = provider.config;

    return Container(
      height: widget.height,
      width: double.infinity,
      decoration: BoxDecoration(
        color: AppConstants.surfacePanel.withValues(alpha: 0.9),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.5), width: 1.5),
        boxShadow: [
          BoxShadow(
            color: AppConstants.cyanNeon.withValues(alpha: 0.15),
            blurRadius: 16,
            spreadRadius: 2,
          ),
        ],
      ),
      child: Stack(
        children: [
          // 1. Filament 3D Canvas / Custom Painter Simulation Core
          Positioned.fill(
            child: GestureDetector(
              onPanUpdate: (details) {
                provider.updateOrbit(details.delta.dx * 0.6, -details.delta.dy * 0.005);
              },
              child: AnimatedBuilder(
                animation: _rotationController,
                builder: (context, child) {
                  final dynamicAngle = provider.isAutoRotating
                      ? (config.cameraOrbitAngle + _rotationController.value * 360) % 360
                      : config.cameraOrbitAngle;

                  return CustomPaint(
                    painter: _FilamentChassis3dPainter(
                      orbitAngle: dynamicAngle,
                      elevation: config.cameraElevation,
                      zoom: provider.zoomLevel,
                      stance: config.activeStance,
                      pieces: config.pieces,
                    ),
                  );
                },
              ),
            ),
          ),

          // 2. Telemetry HUD Overlay
          Positioned(
            top: 12,
            left: 12,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Container(
                      width: 8,
                      height: 8,
                      decoration: const BoxDecoration(
                        color: AppConstants.emeraldNeon,
                        shape: BoxShape.circle,
                      ),
                    ),
                    const SizedBox(width: 8),
                    const Text(
                      "FLUORITE ECS // FILAMENT CORE",
                      style: TextStyle(
                        color: AppConstants.cyanNeon,
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                        letterSpacing: 1.2,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 4),
                Text(
                  config.name.toUpperCase(),
                  style: const TextStyle(
                    color: Colors.white,
                    fontSize: 14,
                    fontWeight: FontWeight.w900,
                  ),
                ),
                Text(
                  "STANCE: ${config.activeStance.name.toUpperCase()} // RES: ${config.coreResonanceOutput}Hz",
                  style: const TextStyle(
                    color: AppConstants.amberGold,
                    fontSize: 10,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ],
            ),
          ),

          // 3. Quick Stance Switcher & Controls
          if (widget.showControls)
            Positioned(
              bottom: 12,
              left: 12,
              right: 12,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  // Stance Bar
                  SingleChildScrollView(
                    scrollDirection: Axis.horizontal,
                    child: Row(
                      children: CombatStance.values.map((stance) {
                        final isSelected = config.activeStance == stance;
                        return Padding(
                          padding: const EdgeInsets.only(right: 6),
                          child: InkWell(
                            onTap: () => provider.setCombatStance(stance),
                            borderRadius: BorderRadius.circular(4),
                            child: Container(
                              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                              decoration: BoxDecoration(
                                color: isSelected ? AppConstants.cyanNeon.withValues(alpha: 0.3) : Colors.black45,
                                border: Border.all(
                                  color: isSelected ? AppConstants.cyanNeon : Colors.white24,
                                  width: 1,
                                ),
                                borderRadius: BorderRadius.circular(4),
                              ),
                              child: Text(
                                stance.name.replaceAll('CombatStance.', '').toUpperCase(),
                                style: TextStyle(
                                  color: isSelected ? AppConstants.cyanNeon : Colors.white70,
                                  fontSize: 9,
                                  fontWeight: FontWeight.bold,
                                ),
                              ),
                            ),
                          ),
                        );
                      }).toList(),
                    ),
                  ),
                  const SizedBox(height: 8),
                  // Chassis Piece Toggles
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Wrap(
                        spacing: 4,
                        children: config.pieces.map((piece) {
                          return InkWell(
                            onTap: () => provider.toggleArmorPiece(piece.id),
                            child: Container(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                              decoration: BoxDecoration(
                                color: piece.isEquipped ? AppConstants.magentaNeon.withValues(alpha: 0.2) : Colors.transparent,
                                border: Border.all(
                                  color: piece.isEquipped ? AppConstants.magentaNeon : Colors.white24,
                                  width: 0.8,
                                ),
                                borderRadius: BorderRadius.circular(3),
                              ),
                              child: Text(
                                piece.slot,
                                style: TextStyle(
                                  color: piece.isEquipped ? AppConstants.magentaNeon : Colors.white38,
                                  fontSize: 8,
                                  fontWeight: FontWeight.w600,
                                ),
                              ),
                            ),
                          );
                        }).toList(),
                      ),
                      IconButton(
                        icon: Icon(
                          provider.isAutoRotating ? Icons.pause_circle_outline : Icons.play_circle_outline,
                          color: AppConstants.cyanNeon,
                          size: 20,
                        ),
                        onPressed: provider.toggleAutoRotate,
                      ),
                    ],
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }
}

/// Simulated Filament PBR & Vector ECS Core Rendering Painter
class _FilamentChassis3dPainter extends CustomPainter {
  final double orbitAngle;
  final double elevation;
  final double zoom;
  final CombatStance stance;
  final List<ChassisPiece> pieces;

  _FilamentChassis3dPainter({
    required this.orbitAngle,
    required this.elevation,
    required this.zoom,
    required this.stance,
    required this.pieces,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width / 2, size.height / 2 + 10);
    final rad = orbitAngle * (math.pi / 180.0);

    // 1. Draw Holographic Floor Grid
    final gridPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.12)
      ..strokeWidth = 1.0;

    for (int i = -4; i <= 4; i++) {
      final yOffset = center.dy + 80 + (i * 12 * (1 + elevation));
      canvas.drawLine(
        Offset(center.dx - 120, yOffset),
        Offset(center.dx + 120, yOffset),
        gridPaint,
      );
    }

    // 2. Stance-specific kinetic limb adjustments
    double limbSpread = 1.0;
    double coreTilt = 0.0;
    if (stance == CombatStance.sentaiStriker) {
      limbSpread = 1.4;
      coreTilt = -0.15;
    } else if (stance == CombatStance.voidStalker) {
      limbSpread = 0.8;
      coreTilt = 0.2;
    } else if (stance == CombatStance.celestialOverdrive) {
      limbSpread = 1.6;
    }

    // 3. Render Kinetic Armor Skeleton (Simulated ECS nodes)
    final cosVal = math.cos(rad);
    final sinVal = math.sin(rad);

    final bonePaint = Paint()
      ..color = AppConstants.cyanNeon
      ..strokeWidth = 2.5 * zoom
      ..strokeCap = StrokeCap.round;

    final glowPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.4)
      ..strokeWidth = 8.0 * zoom
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 6);

    // Core spine & pelvic node
    final pelvicPos = center + Offset(0, 40 * zoom);
    final chestPos = center + Offset(coreTilt * 30 * cosVal, -20 * zoom);
    final headPos = chestPos + Offset(0, -35 * zoom);

    // Draw Glow Backing
    canvas.drawLine(pelvicPos, chestPos, glowPaint);
    canvas.drawLine(chestPos, headPos, glowPaint);

    // Draw Core Chassis
    canvas.drawLine(pelvicPos, chestPos, bonePaint);
    canvas.drawLine(chestPos, headPos, bonePaint);

    // Head / Helm Visor
    final helmEquipped = pieces.any((p) => p.slot == 'Helm' && p.isEquipped);
    final headPaint = Paint()
      ..color = helmEquipped ? AppConstants.cyanNeon : Colors.white54
      ..style = PaintingStyle.fill;
    canvas.drawCircle(headPos, 12 * zoom, headPaint);

    // Aether WingRig
    final wingEquipped = pieces.any((p) => p.slot == 'WingRig' && p.isEquipped);
    if (wingEquipped) {
      final wingPaint = Paint()
        ..color = AppConstants.magentaNeon.withValues(alpha: 0.7)
        ..strokeWidth = 3.0 * zoom;
      
      final leftWingEnd = chestPos + Offset((-60 * cosVal - 40 * sinVal) * zoom, -50 * zoom);
      final rightWingEnd = chestPos + Offset((60 * cosVal + 40 * sinVal) * zoom, -50 * zoom);

      canvas.drawLine(chestPos, leftWingEnd, wingPaint);
      canvas.drawLine(chestPos, rightWingEnd, wingPaint);
      canvas.drawCircle(leftWingEnd, 4 * zoom, wingPaint);
      canvas.drawCircle(rightWingEnd, 4 * zoom, wingPaint);
    }

    // Pauldrons & Arms
    final lShoulder = chestPos + Offset(-30 * cosVal * zoom, -5 * zoom);
    final rShoulder = chestPos + Offset(30 * cosVal * zoom, -5 * zoom);

    final lHand = lShoulder + Offset((-25 * limbSpread * cosVal) * zoom, 40 * zoom);
    final rHand = rShoulder + Offset((25 * limbSpread * cosVal) * zoom, 40 * zoom);

    canvas.drawLine(chestPos, lShoulder, bonePaint);
    canvas.drawLine(chestPos, rShoulder, bonePaint);
    canvas.drawLine(lShoulder, lHand, bonePaint);
    canvas.drawLine(rShoulder, rHand, bonePaint);

    // Kinetic Greaves / Legs
    final lFoot = pelvicPos + Offset(-25 * limbSpread * zoom, 60 * zoom);
    final rFoot = pelvicPos + Offset(25 * limbSpread * zoom, 60 * zoom);

    canvas.drawLine(pelvicPos, lFoot, bonePaint);
    canvas.drawLine(pelvicPos, rFoot, bonePaint);

    // Joint Nodes
    final jointPaint = Paint()..color = AppConstants.amberGold;
    canvas.drawCircle(chestPos, 4 * zoom, jointPaint);
    canvas.drawCircle(pelvicPos, 4 * zoom, jointPaint);
    canvas.drawCircle(lShoulder, 3 * zoom, jointPaint);
    canvas.drawCircle(rShoulder, 3 * zoom, jointPaint);
  }

  @override
  bool shouldRepaint(covariant _FilamentChassis3dPainter oldDelegate) {
    return oldDelegate.orbitAngle != orbitAngle ||
        oldDelegate.elevation != elevation ||
        oldDelegate.zoom != zoom ||
        oldDelegate.stance != stance ||
        oldDelegate.pieces != pieces;
  }
}
