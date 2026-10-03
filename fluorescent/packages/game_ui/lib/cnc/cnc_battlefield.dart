// lib/cnc/cnc_battlefield.dart
import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'cnc_game_state.dart';
import '../fluoropod/telemetry_stream.dart';
import '../engine_3d/mesh_3d_renderer.dart';
import '../engine_3d/baked_unit_meshes.dart';

class CncBattlefieldView extends StatefulWidget {
  final CncGameState state;
  final VoidCallback onStateChanged;

  const CncBattlefieldView({
    super.key,
    required this.state,
    required this.onStateChanged,
  });

  @override
  State<CncBattlefieldView> createState() => _CncBattlefieldViewState();
}

class _CncBattlefieldViewState extends State<CncBattlefieldView> with SingleTickerProviderStateMixin {
  Offset? _dragStart;
  Offset? _dragCurrent;
  Offset? _hoverPos;
  Offset? _waypointPos;

  Offset _cameraPan = const Offset(100, 50);
  double _zoom = 1.0;
  Timer? _wasdTimer;
  late AnimationController _animController;

  // Metal resource spot locations on the map
  final List<Offset> _metalSpots = const [
    Offset(160, 220),
    Offset(490, 300),
    Offset(720, 180),
    Offset(880, 240),
    Offset(340, 560),
    Offset(620, 480),
    Offset(960, 520),
    Offset(1120, 260),
  ];

  @override
  void initState() {
    super.initState();
    _animController = AnimationController(vsync: this, duration: const Duration(seconds: 2))..repeat();
    _wasdTimer = Timer.periodic(const Duration(milliseconds: 20), (_) => _handleWasdTick());
  }

  @override
  void dispose() {
    _animController.dispose();
    _wasdTimer?.cancel();
    super.dispose();
  }

  void _handleWasdTick() {
    if (!mounted) return;
    final hw = HardwareKeyboard.instance;
    final w = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyW) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyW) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowUp) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowUp);

    final s = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyS) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyS) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowDown) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowDown);

    final a = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyA) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyA) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowLeft) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowLeft);

    final d = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyD) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyD) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowRight) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowRight);

    if (!w && !s && !a && !d) return;

    final selected = widget.state.units.where((u) => u.isSelected && !u.isEnemy).toList();
    if (selected.isNotEmpty) {
      // Direct WASD unit driving on the tactical battlefield
      double dx = 0;
      double dy = 0;
      if (w) dy -= 6.0;
      if (s) dy += 6.0;
      if (a) dx -= 6.0;
      if (d) dx += 6.0;

      for (final u in selected) {
        u.heading = math.atan2(dy, dx);
        u.turretHeading = u.heading;
        u.position += Offset(dx, dy);
        u.targetPosition = null;
      }
      widget.onStateChanged();
      setState(() {});
    } else {
      // Smooth camera panning across battlefield
      setState(() {
        if (w) _cameraPan += const Offset(0, 12.0);
        if (s) _cameraPan -= const Offset(0, 12.0);
        if (a) _cameraPan += const Offset(12.0, 0);
        if (d) _cameraPan -= const Offset(12.0, 0);
      });
    }
  }

  Offset _screenToWorld(Offset screenPos) {
    return (screenPos - _cameraPan) / _zoom;
  }

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        Listener(
          onPointerSignal: (signal) {
            if (signal is PointerScrollEvent) {
              setState(() {
                if (signal.scrollDelta.dy < 0) {
                  _zoom = (_zoom * 1.12).clamp(0.4, 2.2);
                } else {
                  _zoom = (_zoom / 1.12).clamp(0.4, 2.2);
                }
              });
            }
          },
          onPointerHover: (event) {
            if (widget.state.pendingPlacementBuilding != null) {
              setState(() => _hoverPos = _screenToWorld(event.localPosition));
            }
          },
          onPointerDown: (event) {
            if (event.buttons == kSecondaryMouseButton) {
              final worldPos = _screenToWorld(event.localPosition);
              // Right-Click: Cancel placement OR Move/Attack order
              if (widget.state.pendingPlacementBuilding != null) {
                widget.state.cancelPlacement();
                widget.onStateChanged();
                setState(() {});
              } else {
                _handleRightClick(worldPos);
              }
            }
          },
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTapDown: (details) {
              final pos = _screenToWorld(details.localPosition);

              // If placing building, confirm placement
              if (widget.state.pendingPlacementBuilding != null) {
                widget.state.placeBuildingAt(pos);
                widget.onStateChanged();
                setState(() {});
                return;
              }

              // Check if clicked enemy -> Attack order
              final enemy = _findUnitAt(pos, true);
              if (enemy != null) {
                for (final u in widget.state.units) {
                  if (u.isSelected && !u.isEnemy) {
                    u.attackTargetId = enemy.id;
                  }
                }
                widget.onStateChanged();
                return;
              }

              // Check if clicked friendly -> Select
              final friendly = _findUnitAt(pos, false);
              if (friendly != null) {
                for (final u in widget.state.units) {
                  u.isSelected = false;
                }
                friendly.isSelected = true;
                widget.onStateChanged();
                setState(() {});
                return;
              }

              // If clicking empty ground with selected units -> Move
              final selected = widget.state.units.where((u) => u.isSelected && !u.isEnemy).toList();
              if (selected.isNotEmpty) {
                for (int i = 0; i < selected.length; i++) {
                  final angle = (i * 2.0 * math.pi) / math.max(1, selected.length);
                  final offset = selected.length == 1 ? Offset.zero : Offset(math.cos(angle) * 35.0, math.sin(angle) * 35.0);
                  selected[i].targetPosition = pos + offset;
                  selected[i].attackTargetId = null;
                }
                setState(() => _waypointPos = pos);
                widget.onStateChanged();
              } else {
                // Deselect
                for (final u in widget.state.units) {
                  u.isSelected = false;
                }
                widget.onStateChanged();
                setState(() {});
              }
            },
            onPanStart: (details) {
              if (widget.state.pendingPlacementBuilding != null) return;
              final pos = _screenToWorld(details.localPosition);
              setState(() {
                _dragStart = pos;
                _dragCurrent = pos;
              });
            },
            onPanUpdate: (details) {
              if (_dragStart != null) {
                setState(() => _dragCurrent = _screenToWorld(details.localPosition));
              }
            },
            onPanEnd: (details) {
              if (_dragStart != null && _dragCurrent != null) {
                final rect = Rect.fromPoints(_dragStart!, _dragCurrent!);
                if (rect.width > 8 || rect.height > 8) {
                  for (final u in widget.state.units) {
                    if (!u.isEnemy) {
                      u.isSelected = rect.contains(u.position);
                    }
                  }
                  widget.onStateChanged();
                }
              }
              setState(() {
                _dragStart = null;
                _dragCurrent = null;
              });
            },
            child: AnimatedBuilder(
              animation: _animController,
              builder: (context, _) {
                return CustomPaint(
                  size: Size.infinite,
                  painter: BarStrategicBattlefieldPainter(
                    state: widget.state,
                    dragRect: (_dragStart != null && _dragCurrent != null) ? Rect.fromPoints(_dragStart!, _dragCurrent!) : null,
                    ghostBuilding: widget.state.pendingPlacementBuilding,
                    ghostPos: _hoverPos,
                    waypoint: _waypointPos,
                    cameraPan: _cameraPan,
                    zoom: _zoom,
                    animVal: _animController.value,
                    metalSpots: _metalSpots,
                  ),
                );
              },
            ),
          ),
        ),

        // BAR Strategic HUD Controls & Zoom Level
        Positioned(
          top: 10,
          left: 16,
          child: Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
                decoration: BoxDecoration(
                  color: const Color(0xCC090E14),
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(color: const Color(0xFF00FFCC).withValues(alpha: 0.6)),
                  boxShadow: const [BoxShadow(color: Colors.black54, blurRadius: 6)],
                ),
                child: Row(
                  children: [
                    const Icon(Icons.hub, color: Color(0xFF00FFCC), size: 14),
                    const SizedBox(width: 6),
                    Text(
                      'BAR STRATEGIC OVERLAY | ZOOM: ${(_zoom * 100).toInt()}% | [SCROLL] ZOOM | [WASD] PAN/DRIVE',
                      style: const TextStyle(color: Color(0xFF00FFCC), fontSize: 10, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              InkWell(
                onTap: () => setState(() => _zoom = 1.0),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                  decoration: BoxDecoration(
                    color: const Color(0xCC162333),
                    borderRadius: BorderRadius.circular(4),
                    border: Border.all(color: Colors.white24),
                  ),
                  child: const Text('RESET ZOOM', style: TextStyle(color: Colors.white70, fontSize: 9, fontWeight: FontWeight.bold)),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  void _handleRightClick(Offset pos) {
    final enemy = _findUnitAt(pos, true);
    final selected = widget.state.units.where((u) => u.isSelected && !u.isEnemy).toList();
    if (selected.isEmpty) return;

    if (enemy != null) {
      for (final u in selected) {
        u.attackTargetId = enemy.id;
      }
    } else {
      for (int i = 0; i < selected.length; i++) {
        final angle = (i * 2.0 * math.pi) / math.max(1, selected.length);
        final offset = selected.length == 1 ? Offset.zero : Offset(math.cos(angle) * 35.0, math.sin(angle) * 35.0);
        selected[i].targetPosition = pos + offset;
        selected[i].attackTargetId = null;
      }
      setState(() => _waypointPos = pos);
    }
    widget.onStateChanged();
  }

  LiveUnit? _findUnitAt(Offset pos, bool isEnemy) {
    for (final u in widget.state.units) {
      if (u.isEnemy == isEnemy && (u.position - pos).distance <= 32.0) {
        return u;
      }
    }
    return null;
  }
}

class BarStrategicBattlefieldPainter extends CustomPainter {
  final CncGameState state;
  final Rect? dragRect;
  final CncBuildingDef? ghostBuilding;
  final Offset? ghostPos;
  final Offset? waypoint;
  final Offset cameraPan;
  final double zoom;
  final double animVal;
  final List<Offset> metalSpots;

  BarStrategicBattlefieldPainter({
    required this.state,
    this.dragRect,
    this.ghostBuilding,
    this.ghostPos,
    this.waypoint,
    required this.cameraPan,
    required this.zoom,
    required this.animVal,
    required this.metalSpots,
  });

  @override
  void paint(Canvas canvas, Size size) {
    // 1. Draw Textured Realistic Desert Canyon & Ridge Terrain
    _drawRealisticCanyonTerrain(canvas, size);

    canvas.save();
    canvas.translate(cameraPan.dx, cameraPan.dy);
    canvas.scale(zoom, zoom);

    // 2. Draw Metal Extraction Spots (Mex Resource Vents)
    _drawMetalSpots(canvas);

    // 3. Draw Range Rings & LOS Circles for Selected Units
    _drawTacticalRangeRings(canvas);

    // 4. Draw Supply Dock Platform
    _drawSupplyDock(canvas, state.supplyDock, state.supplyCratesRemaining);

    // 5. Draw Buildings with Authentic BAR / RTS Strategic Icons
    for (final b in state.buildings) {
      _drawBuilding(canvas, b);
    }

    // 6. Draw Supply Trucks
    for (final truck in state.supplyTrucks) {
      _drawSupplyTruck(canvas, truck);
    }

    // 7. Draw Tactical Order Lines (Move Formation Arrows & Weapon Laser Beams)
    _drawTacticalOrderLines(canvas);

    // 8. Draw Live Units (BAR Commander, Bots, Mechs, Tanks)
    for (final unit in state.units) {
      _drawUnit(canvas, unit);
    }

    // 9. Draw AI Telemetry Entities
    for (final snap in state.aiSnapshots) {
      _drawAiEntity(canvas, snap);
    }

    // 10. Waypoint Beacon
    if (waypoint != null) {
      final wpPaint = Paint()
        ..color = const Color(0xFF00FF66)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0;
      canvas.drawCircle(waypoint!, 8 + (animVal * 4), wpPaint);
      canvas.drawCircle(waypoint!, 16, wpPaint..color = const Color(0x5500FF66));
    }

    // 11. Building Placement Ghost
    if (ghostBuilding != null && ghostPos != null) {
      final rect = Rect.fromCenter(
        center: ghostPos!,
        width: ghostBuilding!.footprint.width,
        height: ghostBuilding!.footprint.height,
      );
      final ghostFill = Paint()..color = const Color(0x6600FF66);
      final ghostStroke = Paint()
        ..color = const Color(0xFF00FF66)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0;

      canvas.drawRect(rect, ghostFill);
      canvas.drawRect(rect, ghostStroke);
    }

    // 12. Green Drag Selection Box
    if (dragRect != null) {
      final fill = Paint()..color = const Color(0x2200FF66);
      final stroke = Paint()
        ..color = const Color(0xFF00FF66)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5;
      canvas.drawRect(dragRect!, fill);
      canvas.drawRect(dragRect!, stroke);
    }

    canvas.restore();
  }

  // --- PHOTOREALISTIC CANYON / PLANETARY GLOBE PLAYING FIELD ---
  void _drawRealisticCanyonTerrain(Canvas canvas, Size size) {
    // 0. Space void background with Deep Space Starfield
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), Paint()..color = const Color(0xFF02050A));

    // Twinkling stars in deep space
    final starPaint = Paint()..color = Colors.white70;
    final starGlowPaint = Paint()..color = const Color(0x3300E5FF);
    for (int i = 0; i < 45; i++) {
      final sx = ((i * 137.5) % size.width);
      final sy = ((i * 223.7) % (size.height * 0.7));
      final twinkle = 0.8 + 0.4 * math.sin((animVal * math.pi * 2) + i);
      canvas.drawCircle(Offset(sx, sy), 1.2 * twinkle, starPaint);
      if (i % 5 == 0) {
        canvas.drawCircle(Offset(sx, sy), 3.5 * twinkle, starGlowPaint);
      }
    }

    // 1. Curvature of the Globe Horizon (Global Planetary Spherical Playing Field)
    final globeCenter = Offset(size.width * 0.5 + (cameraPan.dx * 0.08), size.height * 0.5 + (cameraPan.dy * 0.08) + 280.0);
    final globeRadius = math.max(size.width, size.height) * (1.15 / math.max(0.35, zoom));

    // Planetary Outer Orbital Rings
    final ringPaint = Paint()
      ..color = const Color(0x1F00E5FF)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.0;
    canvas.drawOval(
      Rect.fromCenter(center: globeCenter, width: globeRadius * 2.5, height: globeRadius * 0.7),
      ringPaint,
    );
    canvas.drawOval(
      Rect.fromCenter(center: globeCenter, width: globeRadius * 2.3, height: globeRadius * 0.62),
      ringPaint..strokeWidth = 1.0..color = const Color(0x1400FF9D),
    );

    // Planetary Atmosphere Rim Glow (Multi-Layered Radiant Violet & Ultraviolet Ionosphere)
    final atmoGlow = Paint()
      ..shader = RadialGradient(
        colors: [
          const Color(0x66D500F9), // Electric Purple Rim
          const Color(0x338A2BE2), // Blue Violet
          const Color(0x1800E5FF), // Ion Cyan
          Colors.transparent,
        ],
        stops: const [0.80, 0.90, 0.96, 1.0],
      ).createShader(Rect.fromCircle(center: globeCenter, radius: globeRadius * 1.10));
    canvas.drawCircle(globeCenter, globeRadius * 1.10, atmoGlow);

    // Planetary Globe Surface Body (Rich Cyberpunk Obsidian Purple / Amethyst Terrain)
    final globeSurfacePaint = Paint()
      ..shader = RadialGradient(
        center: const Alignment(-0.25, -0.45),
        radius: 1.15,
        colors: const [
          Color(0xFF5E2A8A), // Radiant Amethyst Plateau
          Color(0xFF45186E), // Deep Purple Highlands
          Color(0xFF2C0F4A), // Midnight Violet Crust
          Color(0xFF19062D), // Deep Obsidian Purple Shadow
          Color(0xFF0C0317), // Deep Space Terminator
        ],
        stops: const [0.0, 0.38, 0.68, 0.88, 1.0],
      ).createShader(Rect.fromCircle(center: globeCenter, radius: globeRadius));
    canvas.drawCircle(globeCenter, globeRadius, globeSurfacePaint);

    // Global Latitude & Longitude Curvature Grid Lines
    final latLongPaint = Paint()
      ..color = const Color(0x28BA55D3)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;
    for (double ring = 0.20; ring <= 0.95; ring += 0.12) {
      canvas.drawOval(
        Rect.fromCenter(center: globeCenter, width: globeRadius * 2 * ring, height: globeRadius * 1.25 * ring),
        latLongPaint,
      );
    }
    // Meridian longitudinal arcs
    for (double deg = -0.6; deg <= 0.6; deg += 0.3) {
      canvas.drawOval(
        Rect.fromCenter(center: globeCenter + Offset(globeRadius * deg * 0.4, 0), width: globeRadius * 0.9, height: globeRadius * 2),
        latLongPaint..color = const Color(0x18D500F9),
      );
    }

    // Active Planetary Radar Uplink Scan Wave
    if (state.radarUplinkActive) {
      final sweepR = (globeRadius * ((animVal * 1.5) % 1.0));
      canvas.drawCircle(
        globeCenter,
        sweepR,
        Paint()
          ..color = const Color(0x44D500F9)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2.5,
      );
    }

    canvas.save();
    canvas.translate(cameraPan.dx, cameraPan.dy);
    canvas.scale(zoom, zoom);

    // --- SOLID BATTLEFIELD GROUND PLANE (CYBERPUNK NEON PURPLE & OBSIDIAN AMETHYST) ---
    final groundRect = Rect.fromLTWH(-1500, -1000, 3800, 2800);
    final groundSurface = Paint()
      ..shader = RadialGradient(
        center: const Alignment(0.0, -0.1),
        radius: 1.25,
        colors: const [
          Color(0xFF33154E), // Luminous Amethyst Core Ground
          Color(0xFF260D3E), // Deep Royal Purple
          Color(0xFF1A082E), // Midnight Obsidian Violet
          Color(0xFF10041E), // Deep Void Edge
        ],
        stops: const [0.0, 0.40, 0.72, 1.0],
      ).createShader(groundRect);
    canvas.drawRect(groundRect, groundSurface);

    // Glowing Purple Crystalline Veins / Magma Fissures
    final fissurePaint = Paint()
      ..color = const Color(0x33D500F9)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 4.0
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 8);
    final fissureLines = Paint()
      ..color = const Color(0x66E040FB)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5;

    final fissurePath = Path()
      ..moveTo(-400, 350)
      ..quadraticBezierTo(200, 310, 500, 420)
      ..quadraticBezierTo(850, 480, 1400, 390);
    canvas.drawPath(fissurePath, fissurePaint);
    canvas.drawPath(fissurePath, fissureLines);

    // 2. High-Elevation Mountain Ridges & Shaded Crags (Amethyst Violet Crags)
    final ridgePaint = Paint()
      ..color = const Color(0xFF45196E)
      ..style = PaintingStyle.fill;
    final cliffShadowPaint = Paint()
      ..color = const Color(0xAA130524)
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 12);
    final cliffHighlight = Paint()
      ..color = const Color(0x77BA55D3)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 3;

    // Mountain 1 (North-West Ridge)
    final pathNw = Path()
      ..moveTo(-300, -200)
      ..lineTo(350, -200)
      ..lineTo(280, 160)
      ..lineTo(120, 240)
      ..lineTo(-80, 180)
      ..lineTo(-300, 60)
      ..close();
    canvas.drawPath(pathNw, cliffShadowPaint);
    canvas.drawPath(pathNw, ridgePaint);
    canvas.drawPath(pathNw, cliffHighlight);

    // Mountain 2 (East Crag & Canyon Spine)
    final pathEast = Path()
      ..moveTo(650, -150)
      ..lineTo(1400, -150)
      ..lineTo(1400, 450)
      ..lineTo(1100, 280)
      ..lineTo(920, 120)
      ..lineTo(750, 80)
      ..close();
    canvas.drawPath(pathEast, cliffShadowPaint);
    canvas.drawPath(pathEast, ridgePaint);
    canvas.drawPath(pathEast, cliffHighlight);

    // Mountain 3 (South Canyon Ridge)
    final pathSouth = Path()
      ..moveTo(180, 580)
      ..lineTo(480, 620)
      ..lineTo(820, 720)
      ..lineTo(1300, 680)
      ..lineTo(1300, 1100)
      ..lineTo(100, 1100)
      ..close();
    canvas.drawPath(pathSouth, cliffShadowPaint);
    canvas.drawPath(pathSouth, ridgePaint);
    canvas.drawPath(pathSouth, cliffHighlight);

    // 3. Topographic Contours in Electric Violet
    final contourPaint = Paint()
      ..color = const Color(0x28D500F9)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5;
    for (double r = 40; r <= 240; r += 50) {
      canvas.drawCircle(const Offset(220, 10), r, contourPaint);
      canvas.drawCircle(const Offset(980, 140), r * 1.2, contourPaint);
      canvas.drawCircle(const Offset(600, 780), r * 1.4, contourPaint);
    }

    // 4. Cyberpunk Purple Tactical Grid
    final gridPaint = Paint()
      ..color = const Color(0x18BA55D3)
      ..strokeWidth = 1.0;
    const cellSize = 80.0;
    for (double x = -600; x < 1800; x += cellSize) {
      canvas.drawLine(Offset(x, -600), Offset(x, 1400), gridPaint);
    }
    for (double y = -600; y < 1400; y += cellSize) {
      canvas.drawLine(Offset(-600, y), Offset(1800, y), gridPaint);
    }

    canvas.restore();
  }

  // --- METAL RESOURCE NODES (BAR MEX VENTS) ---
  void _drawMetalSpots(Canvas canvas) {
    for (final spot in metalSpots) {
      // Outer glow ring
      canvas.drawCircle(
        spot,
        18,
        Paint()
          ..color = const Color(0x3300FF9D)
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 6),
      );
      // Mex deposit pad
      canvas.drawCircle(
        spot,
        14,
        Paint()
          ..color = const Color(0xFF1E3A2F)
          ..style = PaintingStyle.fill,
      );
      canvas.drawCircle(
        spot,
        14,
        Paint()
          ..color = const Color(0xFF00FF9D)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.5,
      );
      // Pulsing center indicator
      canvas.drawCircle(
        spot,
        5 + (animVal * 2),
        Paint()..color = const Color(0xFF00FF9D),
      );

      final tp = TextPainter(
        text: const TextSpan(
          text: 'METAL',
          style: TextStyle(color: Color(0xFF00FF9D), fontSize: 7, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
        ),
        textDirection: TextDirection.ltr,
      )..layout();
      tp.paint(canvas, Offset(spot.dx - tp.width / 2, spot.dy + 15));
    }
  }

  // --- TACTICAL RANGE RINGS & LOS CIRCLES ---
  void _drawTacticalRangeRings(Canvas canvas) {
    final selectedUnits = state.units.where((u) => u.isSelected && !u.isEnemy);
    for (final u in selectedUnits) {
      // Weapon Range Circle (Cyan)
      canvas.drawCircle(
        u.position,
        u.def.range,
        Paint()
          ..color = const Color(0x1A00E5FF)
          ..style = PaintingStyle.fill,
      );
      canvas.drawCircle(
        u.position,
        u.def.range,
        Paint()
          ..color = const Color(0x8800E5FF)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.5,
      );

      // Radar / Vision Circle (Yellow)
      canvas.drawCircle(
        u.position,
        u.def.range * 1.35,
        Paint()
          ..color = const Color(0x33FFD700)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.0,
      );
    }
  }

  // --- TACTICAL FORMATION MOVE ARROWS & COMBAT LASER RAYS (EXACT MATCH TO BAR) ---
  void _drawTacticalOrderLines(Canvas canvas) {
    // 1. Move Order Lines & Formation Green Arrows
    for (final unit in state.units) {
      if (unit.targetPosition != null && !unit.isEnemy) {
        final start = unit.position;
        final end = unit.targetPosition!;
        final delta = end - start;
        final dist = delta.distance;
        if (dist > 10) {
          // Green dotted connector path
          canvas.drawLine(
            start,
            end,
            Paint()
              ..color = const Color(0x8800FF66)
              ..strokeWidth = 1.5,
          );

          // Draw multiple bright green directional chevrons (>>>) along path
          final stepCount = math.max(1, (dist / 35.0).floor());
          for (int i = 1; i <= stepCount; i++) {
            final t = ((i / (stepCount + 1)) + (animVal * 0.3)) % 1.0;
            final arrowPos = start + (delta * t);
            final angle = math.atan2(delta.dy, delta.dx);

            canvas.save();
            canvas.translate(arrowPos.dx, arrowPos.dy);
            canvas.rotate(angle);

            final arrowPath = Path()
              ..moveTo(-8, -6)
              ..lineTo(4, 0)
              ..lineTo(-8, 6);
            canvas.drawPath(
              arrowPath,
              Paint()
                ..color = const Color(0xFF00FF66)
                ..style = PaintingStyle.stroke
                ..strokeWidth = 2.5
                ..strokeCap = StrokeCap.round,
            );
            canvas.restore();
          }

          // Destination waypoint circle
          canvas.drawCircle(end, 4, Paint()..color = const Color(0xFF00FF66));
        }
      }
    }

    // 2. Attack Order & Weapon Laser Beams (Neon Magenta / Purple Rays)
    for (final unit in state.units) {
      if (unit.attackTargetId != null) {
        final target = state.units.cast<LiveUnit?>().firstWhere(
              (t) => t != null && t.id == unit.attackTargetId && t.health > 0,
              orElse: () => null,
            );
        if (target != null) {
          final start = unit.position;
          final end = target.position;

          // Glowing neon attack laser ray
          final laserPaint = Paint()
            ..color = const Color(0xFFFF007F)
            ..strokeWidth = 2.0;
          final laserGlow = Paint()
            ..color = const Color(0x66FF00E5)
            ..strokeWidth = 6.0
            ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4);

          canvas.drawLine(start, end, laserGlow);
          canvas.drawLine(start, end, laserPaint);

          // Target lock reticle around enemy
          canvas.drawCircle(
            end,
            16 + (math.sin(animVal * math.pi * 2) * 2),
            Paint()
              ..color = const Color(0xFFFF0055)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 1.5,
          );
        }
      }
    }
  }

  // --- AUTHENTIC BEYOND ALL REASON STRATEGIC ICONS & 3D UNITS ---
  void _drawUnit(Canvas canvas, LiveUnit unit) {
    canvas.save();
    canvas.translate(unit.position.dx, unit.position.dy);

    final isSelected = unit.isSelected;
    final isEnemy = unit.isEnemy;
    final mainColor = isEnemy ? const Color(0xFFFF3333) : const Color(0xFF00E5FF);
    final idLower = unit.def.id.toLowerCase();
    final nameLower = unit.def.displayName.toLowerCase();

    // Selection ring
    if (isSelected) {
      canvas.drawCircle(
        Offset.zero,
        22,
        Paint()
          ..color = const Color(0xFF00FF66)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2.0,
      );
    }

    // When zoomed extremely far out (zoom <= 0.45), draw strategic icon; otherwise draw full 3D mesh
    if (zoom <= 0.45) {
      if (idLower.contains('com') || nameLower.contains('commander')) {
        _drawBarCommanderIcon(canvas, mainColor, isEnemy);
      } else if (unit.def.category == UnitCategory.infantry || nameLower.contains('bot') || nameLower.contains('mech') || nameLower.contains('walker') || idLower.contains('pw') || idLower.contains('ak') || idLower.contains('paw')) {
        _drawBarBotIcon(canvas, mainColor, unit.heading);
      } else if (unit.def.category == UnitCategory.aircraft || nameLower.contains('gunship') || nameLower.contains('brawler')) {
        _drawBarAircraftIcon(canvas, mainColor, unit.heading);
      } else {
        _drawBarTankIcon(canvas, mainColor, unit.heading, unit.turretHeading);
      }
    } else {
      final mesh = BakedUnitMeshes.getMeshForUnit(unit.def.id) ?? BakedUnitMeshes.mesh_armcom;
      Mesh3DRenderer.renderRtsIsometricMesh(
        canvas,
        mesh,
        heading: unit.heading,
        scale: 0.95,
        teamColor: isEnemy ? const Color(0xFFD32F2F) : const Color(0xFF1976D2),
        drawShadow: true,
        pitchAngle: 0.95,
      );
    }

    // Health bar above unit
    final hpRatio = (unit.health / unit.def.maxHp).clamp(0.0, 1.0);
    const hpRect = Rect.fromLTWH(-14, -24, 28, 3.5);
    canvas.drawRect(hpRect, Paint()..color = Colors.black87);
    canvas.drawRect(
      Rect.fromLTWH(hpRect.left, hpRect.top, hpRect.width * hpRatio, hpRect.height),
      Paint()..color = isEnemy ? Colors.redAccent : const Color(0xFF00FF66),
    );

    canvas.restore();
  }

  // --- BAR COMMANDER ICON (THE ICONIC MECH SILHOUETTE) ---
  void _drawBarCommanderIcon(Canvas canvas, Color color, bool isEnemy) {
    final bgPaint = Paint()..color = isEnemy ? const Color(0xFF4A1010) : const Color(0xFF0B2A3D);
    final borderPaint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.0;

    // Diamond backing badge
    final bgPath = Path()
      ..moveTo(0, -18)
      ..lineTo(18, 0)
      ..lineTo(0, 18)
      ..lineTo(-18, 0)
      ..close();
    canvas.drawPath(bgPath, bgPaint);
    canvas.drawPath(bgPath, borderPaint);

    // Humanoid Commander Robot Glyph
    final mechPaint = Paint()..color = color;
    // Head
    canvas.drawRect(const Rect.fromLTWH(-3, -11, 6, 4), mechPaint);
    // Torso / Shoulders
    canvas.drawRect(const Rect.fromLTWH(-7, -6, 14, 8), mechPaint);
    // Left & Right Arm Cannons
    canvas.drawRect(const Rect.fromLTWH(-10, -4, 2.5, 7), mechPaint);
    canvas.drawRect(const Rect.fromLTWH(7.5, -4, 2.5, 7), mechPaint);
    // Legs
    canvas.drawRect(const Rect.fromLTWH(-5, 3, 3.5, 7), mechPaint);
    canvas.drawRect(const Rect.fromLTWH(1.5, 3, 3.5, 7), mechPaint);
  }

  // --- BAR ASSAULT BOT ICON (DIAMOND WALKER) ---
  void _drawBarBotIcon(Canvas canvas, Color color, double heading) {
    canvas.save();
    canvas.rotate(heading);

    final bgPaint = Paint()..color = color.withValues(alpha: 0.25);
    final borderPaint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.8;

    final diamond = Path()
      ..moveTo(0, -11)
      ..lineTo(9, 0)
      ..lineTo(0, 11)
      ..lineTo(-9, 0)
      ..close();
    canvas.drawPath(diamond, bgPaint);
    canvas.drawPath(diamond, borderPaint);

    // Bot legs & core dot
    canvas.drawCircle(Offset.zero, 3, Paint()..color = color);
    canvas.drawLine(const Offset(-6, 0), const Offset(6, 0), Paint()..color = color..strokeWidth = 2);

    canvas.restore();
  }

  // --- BAR TANK / ARMOR ICON (SHIELD CHASSIS) ---
  void _drawBarTankIcon(Canvas canvas, Color color, double heading, double turretHeading) {
    canvas.save();
    canvas.rotate(heading);

    final bgPaint = Paint()..color = color.withValues(alpha: 0.3);
    final borderPaint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.8;

    // Chevron / Shield Tank Shape
    final tankPath = Path()
      ..moveTo(0, -12)
      ..lineTo(10, 4)
      ..lineTo(6, 12)
      ..lineTo(-6, 12)
      ..lineTo(-10, 4)
      ..close();
    canvas.drawPath(tankPath, bgPaint);
    canvas.drawPath(tankPath, borderPaint);
    canvas.restore();

    // Turret Barrel
    canvas.save();
    canvas.rotate(turretHeading);
    canvas.drawLine(Offset.zero, const Offset(0, -16), Paint()..color = color..strokeWidth = 2.5);
    canvas.drawCircle(Offset.zero, 4, Paint()..color = color);
    canvas.restore();
  }

  // --- BAR AIRCRAFT / GUNSHIP ICON ---
  void _drawBarAircraftIcon(Canvas canvas, Color color, double heading) {
    canvas.save();
    canvas.rotate(heading);

    final deltaWing = Path()
      ..moveTo(0, -14)
      ..lineTo(12, 10)
      ..lineTo(0, 5)
      ..lineTo(-12, 10)
      ..close();
    canvas.drawPath(deltaWing, Paint()..color = color.withValues(alpha: 0.3));
    canvas.drawPath(deltaWing, Paint()..color = color..style = PaintingStyle.stroke..strokeWidth = 2.0);

    canvas.restore();
  }

  // --- SUPPLY TRUCK ---
  void _drawSupplyTruck(Canvas canvas, SupplyTruck truck) {
    canvas.save();
    canvas.translate(truck.position.dx, truck.position.dy);
    canvas.rotate(truck.heading);

    canvas.drawRect(const Rect.fromLTWH(-12, -7, 24, 14), Paint()..color = const Color(0xFF2E441D));
    canvas.drawRect(const Rect.fromLTWH(-12, -7, 24, 14), Paint()..color = const Color(0xFF7CB342)..style = PaintingStyle.stroke..strokeWidth = 1.5);
    if (truck.returning) {
      canvas.drawCircle(Offset.zero, 4, Paint()..color = const Color(0xFFFFD700));
    }

    canvas.restore();
  }

  // --- STRATEGIC BUILDINGS & STRUCTURES ---
  void _drawBuilding(Canvas canvas, LiveBuilding b) {
    final rect = b.bounds;
    final isFriendly = !b.isEnemy;
    final bColor = isFriendly ? const Color(0xFF00E5FF) : const Color(0xFFFF3333);

    // 1. Foundation Base on ground
    canvas.drawRect(
      rect,
      Paint()..color = isFriendly ? const Color(0x990E2336) : const Color(0x993D1414),
    );
    canvas.drawRect(
      rect,
      Paint()
        ..color = bColor.withValues(alpha: 0.6)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5,
    );

    // 2. Render authentic 3D Building Mesh
    if (zoom > 0.45) {
      final bMesh = BakedUnitMeshes.getMeshForUnit(b.def.id) ?? BakedUnitMeshes.mesh_armsolar;
      canvas.save();
      canvas.translate(b.position.dx, b.position.dy);
      Mesh3DRenderer.renderRtsIsometricMesh(
        canvas,
        bMesh,
        heading: 0.0,
        scale: 1.15,
        teamColor: isFriendly ? const Color(0xFF1976D2) : const Color(0xFFD32F2F),
        drawShadow: true,
        pitchAngle: 0.95,
      );
      canvas.restore();
    } else {
      // Inner Strategic Glyph when zoomed far out
      final iconColor = isFriendly ? Colors.cyanAccent : Colors.redAccent;
      canvas.drawCircle(b.position, 14, Paint()..color = iconColor.withValues(alpha: 0.25));
    }

    final tp = TextPainter(
      text: TextSpan(
        text: b.def.displayName.toUpperCase(),
        style: TextStyle(color: Colors.white.withValues(alpha: 0.9), fontSize: 9, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
      ),
      textDirection: TextDirection.ltr,
    )..layout();
    tp.paint(canvas, Offset(b.position.dx - tp.width / 2, b.position.dy - 5));

    // Construction progress
    if (!b.isConstructed) {
      final pbRect = Rect.fromLTWH(rect.left + 6, rect.bottom - 8, rect.width - 12, 4);
      canvas.drawRect(pbRect, Paint()..color = Colors.black87);
      canvas.drawRect(
        Rect.fromLTWH(pbRect.left, pbRect.top, pbRect.width * b.buildProgress, pbRect.height),
        Paint()..color = Colors.amberAccent,
      );
    }

    // Health bar above building
    final hpRatio = (b.health / b.def.maxHp).clamp(0.0, 1.0);
    final hpRect = Rect.fromLTWH(rect.left + 8, rect.top - 10, rect.width - 16, 4);
    canvas.drawRect(hpRect, Paint()..color = Colors.black87);
    canvas.drawRect(
      Rect.fromLTWH(hpRect.left, hpRect.top, hpRect.width * hpRatio, hpRect.height),
      Paint()..color = hpRatio > 0.5 ? const Color(0xFF00FF66) : Colors.redAccent,
    );
  }

  // --- SUPPLY DOCK ---
  void _drawSupplyDock(Canvas canvas, Offset pos, int crates) {
    final baseRect = Rect.fromCenter(center: pos, width: 120, height: 90);
    canvas.drawRect(baseRect, Paint()..color = const Color(0xFF2C241B));
    canvas.drawRect(baseRect, Paint()..color = const Color(0xFF755B3F)..style = PaintingStyle.stroke..strokeWidth = 2);

    final cratePaint = Paint()..color = const Color(0xFFB8860B);
    for (int i = 0; i < math.min(12, crates); i++) {
      final cx = pos.dx - 40 + (i % 4) * 22;
      final cy = pos.dy - 25 + (i ~/ 4) * 22;
      canvas.drawRect(Rect.fromLTWH(cx, cy, 16, 16), cratePaint);
    }

    final tp = TextPainter(
      text: TextSpan(
        text: 'SUPPLY DOCK ($crates)',
        style: const TextStyle(color: Color(0xFFFFD700), fontSize: 9, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
      ),
      textDirection: TextDirection.ltr,
    )..layout();
    tp.paint(canvas, Offset(pos.dx - tp.width / 2, pos.dy - 54));
  }

  // --- AI TELEMETRY ENTITIES ---
  void _drawAiEntity(Canvas canvas, AiEntitySnapshotDart snap) {
    final pos = Offset(snap.x, snap.z);
    canvas.save();
    canvas.translate(pos.dx, pos.dy);

    canvas.drawCircle(Offset.zero, 8, Paint()..color = const Color(0xFFFF3333));
    canvas.drawCircle(
      Offset.zero,
      14,
      Paint()
        ..color = const Color(0x66FF3333)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5,
    );

    canvas.restore();
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => true;
}
