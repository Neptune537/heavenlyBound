// lib/rts_engine/rts_battlefield_view.dart
import 'dart:math' as math;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'game_world.dart';

class RtsBattlefieldView extends StatefulWidget {
  final RtsGameWorld world;
  final VoidCallback? onSelectionChanged;

  const RtsBattlefieldView({
    super.key,
    required this.world,
    this.onSelectionChanged,
  });

  @override
  State<RtsBattlefieldView> createState() => _RtsBattlefieldViewState();
}

class _RtsBattlefieldViewState extends State<RtsBattlefieldView> {
  Offset? _dragStart;
  Offset? _dragCurrent;
  Offset? _lastMoveOrderTarget;

  @override
  Widget build(BuildContext context) {
    return Listener(
      onPointerDown: (event) {
        if (event.buttons == kSecondaryMouseButton) {
          // Right-Click: Move or Attack order
          _handleRightClick(event.localPosition);
        }
      },
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTapDown: (details) {
          final pos = details.localPosition;
          // Check if tapped on enemy unit
          final tappedEnemy = _findEnemyAt(pos);
          if (tappedEnemy != null) {
            widget.world.orderAttackTarget(tappedEnemy.id);
            widget.onSelectionChanged?.call();
            return;
          }

          // Check if tapped on friendly unit
          final tappedFriendly = _findFriendlyAt(pos);
          if (tappedFriendly != null) {
            widget.world.selectUnitAt(pos);
            widget.onSelectionChanged?.call();
            setState(() {});
            return;
          }

          // If units are selected and clicked empty ground -> Move order
          if (widget.world.units.any((u) => u.isSelected && !u.isDestroyed)) {
            widget.world.orderMoveSelected(pos);
            setState(() {
              _lastMoveOrderTarget = pos;
            });
            widget.onSelectionChanged?.call();
          } else {
            // Deselect all
            widget.world.selectUnitAt(pos);
            widget.onSelectionChanged?.call();
            setState(() {});
          }
        },
        onPanStart: (details) {
          setState(() {
            _dragStart = details.localPosition;
            _dragCurrent = details.localPosition;
          });
        },
        onPanUpdate: (details) {
          setState(() {
            _dragCurrent = details.localPosition;
          });
        },
        onPanEnd: (details) {
          if (_dragStart != null && _dragCurrent != null) {
            final rect = Rect.fromPoints(_dragStart!, _dragCurrent!);
            if (rect.width > 8 || rect.height > 8) {
              widget.world.selectUnitsInRect(rect);
              widget.onSelectionChanged?.call();
            }
          }
          setState(() {
            _dragStart = null;
            _dragCurrent = null;
          });
        },
        child: CustomPaint(
          size: Size.infinite,
          painter: BattlefieldPainter(
            world: widget.world,
            selectionRect: (_dragStart != null && _dragCurrent != null)
                ? Rect.fromPoints(_dragStart!, _dragCurrent!)
                : null,
            moveBeacon: _lastMoveOrderTarget,
          ),
        ),
      ),
    );
  }

  void _handleRightClick(Offset pos) {
    final tappedEnemy = _findEnemyAt(pos);
    if (tappedEnemy != null) {
      widget.world.orderAttackTarget(tappedEnemy.id);
    } else {
      widget.world.orderMoveSelected(pos);
      setState(() {
        _lastMoveOrderTarget = pos;
      });
    }
    widget.onSelectionChanged?.call();
  }

  RtsUnit? _findEnemyAt(Offset pos) {
    for (final u in widget.world.units) {
      if (u.isEnemy && !u.isDestroyed && (u.position - pos).distance <= u.size + 4) {
        return u;
      }
    }
    return null;
  }

  RtsUnit? _findFriendlyAt(Offset pos) {
    for (final u in widget.world.units) {
      if (!u.isEnemy && !u.isDestroyed && (u.position - pos).distance <= u.size + 4) {
        return u;
      }
    }
    return null;
  }
}

class BattlefieldPainter extends CustomPainter {
  final RtsGameWorld world;
  final Rect? selectionRect;
  final Offset? moveBeacon;

  BattlefieldPainter({
    required this.world,
    this.selectionRect,
    this.moveBeacon,
  });

  @override
  void paint(Canvas canvas, Size size) {
    // 1. Draw Terrain Ground & Grid
    _drawTerrain(canvas, size);

    // 2. Draw Crystal Deposit Fields
    _drawCrystalField(canvas);

    // 3. Draw Buildings
    _drawBuildings(canvas);

    // 4. Draw Harvester Truck
    _drawHarvester(canvas);

    // 5. Draw Units (Tanks, Humvees, Infantry)
    _drawUnits(canvas);

    // 6. Draw Ballistics & Projectiles
    _drawProjectiles(canvas);

    // 7. Draw Explosions
    _drawExplosions(canvas);

    // 8. Draw Move Order Beacon
    if (moveBeacon != null) {
      final beaconPaint = Paint()
        ..color = const Color(0xFF00FF9D).withValues(alpha: 0.6)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0;
      canvas.drawCircle(moveBeacon!, 12, beaconPaint);
      canvas.drawCircle(moveBeacon!, 4, beaconPaint..style = PaintingStyle.fill);
    }

    // 9. Draw Drag Selection Box
    if (selectionRect != null) {
      final fillPaint = Paint()
        ..color = const Color(0x3300FF9D)
        ..style = PaintingStyle.fill;
      final borderPaint = Paint()
        ..color = const Color(0xFF00FF9D)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5;
      canvas.drawRect(selectionRect!, fillPaint);
      canvas.drawRect(selectionRect!, borderPaint);
    }
  }

  void _drawTerrain(Canvas canvas, Size size) {
    // Base dark desert / industrial terrain
    final groundPaint = Paint()..color = const Color(0xFF141921);
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), groundPaint);

    // Grid lines (Tactical RTS coordinate grid)
    final gridPaint = Paint()
      ..color = const Color(0x1500E5FF)
      ..strokeWidth = 1.0;

    const cellSize = 60.0;
    for (double x = 0; x < size.width; x += cellSize) {
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), gridPaint);
    }
    for (double y = 0; y < size.height; y += cellSize) {
      canvas.drawLine(Offset(0, y), Offset(size.width, y), gridPaint);
    }
  }

  void _drawCrystalField(Canvas canvas) {
    final pos = world.crystalField;
    // Glowing crystal deposit
    final glowPaint = Paint()
      ..shader = RadialGradient(
        colors: [const Color(0x8800E5FF), Colors.transparent],
      ).createShader(Rect.fromCircle(center: pos, radius: 60));
    canvas.drawCircle(pos, 60, glowPaint);

    // Crystal spires
    final crystalPaint = Paint()
      ..color = const Color(0xFF80D8FF)
      ..style = PaintingStyle.fill;

    for (int i = 0; i < 7; i++) {
      final angle = i * (math.pi * 2 / 7);
      final r = 18.0 + (i % 3) * 10;
      final cx = pos.dx + math.cos(angle) * r;
      final cy = pos.dy + math.sin(angle) * r;

      final path = Path()
        ..moveTo(cx, cy - 14)
        ..lineTo(cx + 6, cy + 8)
        ..lineTo(cx - 6, cy + 8)
        ..close();
      canvas.drawPath(path, crystalPaint);
    }
  }

  void _drawBuildings(Canvas canvas) {
    for (final b in world.buildings) {
      final rect = b.bounds;

      // Foundation
      final bPaint = Paint()..color = const Color(0xFF222D3B);
      canvas.drawRRect(RRect.fromRectAndRadius(rect, const Radius.circular(6)), bPaint);

      // Border glow
      final borderPaint = Paint()
        ..color = b.isEnemy ? const Color(0xFFFF5252) : const Color(0xFF00E5FF)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0;
      canvas.drawRRect(RRect.fromRectAndRadius(rect, const Radius.circular(6)), borderPaint);

      // Building label
      final textPainter = TextPainter(
        text: TextSpan(
          text: b.name.toUpperCase(),
          style: const TextStyle(color: Colors.white70, fontSize: 9, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
        ),
        textDirection: TextDirection.ltr,
      )..layout();
      textPainter.paint(canvas, Offset(rect.left + 6, rect.top + 6));

      // Production progress bar if fabricating
      if (b.currentProduction != null) {
        final barRect = Rect.fromLTWH(rect.left + 8, rect.bottom - 12, (rect.width - 16) * b.productionProgress, 6);
        canvas.drawRect(barRect, Paint()..color = const Color(0xFF00FF9D));
      }

      // Turret barrel for defense turret
      if (b.name.contains('Turret')) {
        canvas.save();
        canvas.translate(b.position.dx, b.position.dy);
        canvas.rotate(b.turretHeading);
        canvas.drawRect(
          const Rect.fromLTWH(0, -3, 26, 6),
          Paint()..color = const Color(0xFF00E5FF),
        );
        canvas.drawCircle(Offset.zero, 10, Paint()..color = const Color(0xFF1E2838));
        canvas.drawCircle(Offset.zero, 10, Paint()..color = const Color(0xFF00E5FF)..style = PaintingStyle.stroke);
        canvas.restore();
      }
    }
  }

  void _drawHarvester(Canvas canvas) {
    final h = world.harvester;
    canvas.save();
    canvas.translate(h.position.dx, h.position.dy);
    canvas.rotate(h.heading);

    // Truck Body
    canvas.drawRRect(
      RRect.fromRectAndRadius(const Rect.fromLTWH(-16, -10, 32, 20), const Radius.circular(3)),
      Paint()..color = const Color(0xFFE6A100),
    );
    // Cabin
    canvas.drawRect(
      const Rect.fromLTWH(6, -8, 8, 16),
      Paint()..color = const Color(0xFF333333),
    );
    // Crystal cargo if returning
    if (h.returning) {
      canvas.drawCircle(const Offset(-6, 0), 6, Paint()..color = const Color(0xFF00E5FF));
    }
    canvas.restore();
  }

  void _drawUnits(Canvas canvas) {
    for (final u in world.units) {
      if (u.isDestroyed) continue;

      canvas.save();
      canvas.translate(u.position.dx, u.position.dy);

      // Selection Ring
      if (u.isSelected) {
        final ringPaint = Paint()
          ..color = const Color(0xFF00FF9D)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2.0;
        canvas.drawCircle(Offset.zero, u.size + 4, ringPaint);
      }

      // Hull (rotates with heading)
      canvas.save();
      canvas.rotate(u.heading);

      // Treads
      final treadPaint = Paint()..color = const Color(0xFF1A1A1A);
      canvas.drawRect(Rect.fromLTWH(-u.size * 0.5, -u.size * 0.45, u.size, 6), treadPaint);
      canvas.drawRect(Rect.fromLTWH(-u.size * 0.5, u.size * 0.45 - 6, u.size, 6), treadPaint);

      // Main Armor Hull
      final hullPaint = Paint()..color = u.primaryColor;
      canvas.drawRRect(
        RRect.fromRectAndRadius(
          Rect.fromCenter(center: Offset.zero, width: u.size * 0.85, height: u.size * 0.65),
          const Radius.circular(4),
        ),
        hullPaint,
      );
      canvas.restore();

      // Turret & Cannon Barrel (rotates with turretHeading)
      canvas.save();
      canvas.rotate(u.turretHeading);

      final isOverlord = u.name.contains('Overlord');
      if (isOverlord) {
        // Dual twin cannons for Overlord
        canvas.drawRect(const Rect.fromLTWH(0, -6, 26, 4), Paint()..color = Colors.white70);
        canvas.drawRect(const Rect.fromLTWH(0, 2, 26, 4), Paint()..color = Colors.white70);
      } else {
        // Single cannon barrel
        canvas.drawRect(
          Rect.fromLTWH(0, -2.5, u.size * 0.7, 5),
          Paint()..color = Colors.white70,
        );
      }

      // Turret Cupola
      canvas.drawCircle(
        Offset.zero,
        u.size * 0.28,
        Paint()..color = const Color(0xFF263238),
      );
      canvas.drawCircle(
        Offset.zero,
        u.size * 0.28,
        Paint()..color = u.primaryColor..style = PaintingStyle.stroke..strokeWidth = 1.5,
      );
      canvas.restore();

      // Overhead Health Bar
      final hpRatio = (u.health / u.maxHealth).clamp(0.0, 1.0);
      const barWidth = 30.0;
      final hpBgRect = Rect.fromLTWH(-barWidth * 0.5, -u.size * 0.8, barWidth, 4);
      final hpFgRect = Rect.fromLTWH(-barWidth * 0.5, -u.size * 0.8, barWidth * hpRatio, 4);

      canvas.drawRect(hpBgRect, Paint()..color = Colors.black87);
      canvas.drawRect(
        hpFgRect,
        Paint()..color = hpRatio > 0.5 ? const Color(0xFF00FF9D) : (hpRatio > 0.25 ? Colors.orangeAccent : Colors.redAccent),
      );

      canvas.restore();
    }
  }

  void _drawProjectiles(Canvas canvas) {
    for (final p in world.projectiles) {
      final paint = Paint()
        ..color = p.color
        ..style = PaintingStyle.fill;
      canvas.drawCircle(p.position, p.isRocket ? 3.5 : 2.5, paint);

      // Tracer line
      final delta = p.targetPos - p.position;
      if (delta.distance > 0) {
        final norm = delta / delta.distance;
        final tail = p.position - (norm * 12.0);
        canvas.drawLine(
          p.position,
          tail,
          Paint()..color = p.color.withValues(alpha: 0.5)..strokeWidth = 1.5,
        );
      }
    }
  }

  void _drawExplosions(Canvas canvas) {
    for (final exp in world.explosions) {
      final alpha = (1.0 - exp.progress).clamp(0.0, 1.0);
      final expPaint = Paint()
        ..color = exp.color.withValues(alpha: alpha)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 3.0 * (1.0 - exp.progress);

      canvas.drawCircle(exp.position, exp.radius, expPaint);
      canvas.drawCircle(
        exp.position,
        exp.radius * 0.5,
        Paint()..color = Colors.white.withValues(alpha: alpha * 0.8),
      );
    }
  }

  @override
  bool shouldRepaint(covariant BattlefieldPainter oldDelegate) => true;
}
