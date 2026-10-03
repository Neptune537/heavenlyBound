// lib/rts_engine/first_person_combat_view.dart
import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'game_world.dart';
import '../cnc/cnc_game_state.dart';
import '../engine_3d/mesh_3d_renderer.dart';
import '../engine_3d/baked_unit_meshes.dart';
import '../fluoropod/bridge.dart';

/// Lightweight combat entity adapter for both CncGameState and RtsGameWorld.
class FpsTargetEntity {
  final int id;
  final String name;
  Offset position;
  double heading;
  double health;
  double maxHealth;
  double damage;
  bool isEnemy;
  bool isBuilding;
  bool isDestroyed;

  FpsTargetEntity({
    required this.id,
    required this.name,
    required this.position,
    this.heading = 0.0,
    required this.health,
    required this.maxHealth,
    this.damage = 60.0,
    required this.isEnemy,
    this.isBuilding = false,
    this.isDestroyed = false,
  });
}

class FirstPersonCombatView extends StatefulWidget {
  final RtsGameWorld? world;
  final CncGameState? cncState;
  final VoidCallback? onExitToRts;

  const FirstPersonCombatView({
    super.key,
    this.world,
    this.cncState,
    this.onExitToRts,
  });

  @override
  State<FirstPersonCombatView> createState() => _FirstPersonCombatViewState();
}

class _FirstPersonCombatViewState extends State<FirstPersonCombatView> {
  final FluoriteBridge _bridge = FluoriteBridge.instance;

  // Camera & Cockpit controls
  double _camYaw = 0.0;   // Radians relative to tank heading
  double _camPitch = 0.0; // Radians pitch (-0.85 to +0.85)
  double _recoil = 0.0;
  double _cannonCooldown = 0.0;
  bool _muzzleFlash = false;

  // Inversion toggles
  bool _invertPitch = false;
  bool _invertYaw = false;
  bool _invertSteer = false;

  // Drive loop timer & keyboard
  final Set<LogicalKeyboardKey> _pressedKeys = {};
  late final FocusNode _focusNode;
  Timer? _driveLoopTimer;

  @override
  void initState() {
    super.initState();
    _focusNode = FocusNode();

    // 60 FPS smooth vehicle physics tick
    _driveLoopTimer = Timer.periodic(const Duration(milliseconds: 16), (_) => _drivePhysicsTick());

    // Optional telemetry sync with Fluorite core if present
    if (_bridge.isAvailable) {
      _bridge.pollTelemetry();
    }
  }

  @override
  void dispose() {
    _driveLoopTimer?.cancel();
    _focusNode.dispose();
    super.dispose();
  }

  /// Resolve current piloted combat unit
  FpsTargetEntity _getPilotedUnit() {
    if (widget.cncState != null) {
      final state = widget.cncState!;
      // Find selected friendly unit, or first friendly unit
      LiveUnit? live;
      for (final u in state.units) {
        if (!u.isEnemy && u.isSelected) {
          live = u;
          break;
        }
      }
      if (live == null) {
        for (final u in state.units) {
          if (!u.isEnemy) {
            live = u;
            break;
          }
        }
      }

      // If no friendly units exist on battlefield, spawn a commander vehicle
      if (live == null) {
        final def = CncDatabase.units.firstWhere(
          (u) => u.id == 'AmericaVehicleCrusader',
          orElse: () => CncDatabase.units.first,
        );
        live = LiveUnit(
          id: 999,
          def: def,
          position: const Offset(450, 400),
          health: def.maxHp,
          isEnemy: false,
          isSelected: true,
        );
        state.units.add(live);
      }

      return FpsTargetEntity(
        id: live.id,
        name: live.def.displayName,
        position: live.position,
        heading: live.heading,
        health: live.health,
        maxHealth: live.def.maxHp,
        damage: live.def.damage,
        isEnemy: false,
      );
    }

    if (widget.world != null) {
      final u = widget.world!.primarySelectedUnit ??
          widget.world!.units.firstWhere(
            (u) => !u.isEnemy && !u.isDestroyed,
            orElse: () => widget.world!.units.first,
          );
      return FpsTargetEntity(
        id: u.id,
        name: u.name,
        position: u.position,
        heading: u.heading,
        health: u.health,
        maxHealth: u.maxHealth,
        damage: u.damage,
        isEnemy: false,
      );
    }

    return FpsTargetEntity(
      id: 1,
      name: 'Crusader Tank',
      position: const Offset(450, 400),
      heading: 0.0,
      health: 480.0,
      maxHealth: 480.0,
      damage: 65.0,
      isEnemy: false,
    );
  }

  /// Gather all live targets on battlefield (Units + Buildings)
  List<FpsTargetEntity> _getAllTargets() {
    final list = <FpsTargetEntity>[];

    if (widget.cncState != null) {
      final state = widget.cncState!;
      for (final u in state.units) {
        list.add(FpsTargetEntity(
          id: u.id,
          name: u.def.displayName,
          position: u.position,
          heading: u.heading,
          health: u.health,
          maxHealth: u.def.maxHp,
          damage: u.def.damage,
          isEnemy: u.isEnemy,
        ));
      }
      for (final b in state.buildings) {
        list.add(FpsTargetEntity(
          id: b.id,
          name: b.def.displayName,
          position: b.position,
          health: b.health,
          maxHealth: b.def.maxHp,
          isEnemy: b.isEnemy,
          isBuilding: true,
        ));
      }
      return list;
    }

    if (widget.world != null) {
      for (final u in widget.world!.units) {
        if (!u.isDestroyed) {
          list.add(FpsTargetEntity(
            id: u.id,
            name: u.name,
            position: u.position,
            heading: u.heading,
            health: u.health,
            maxHealth: u.maxHealth,
            damage: u.damage,
            isEnemy: u.isEnemy,
          ));
        }
      }
      for (final b in widget.world!.buildings) {
        if (b.health > 0) {
          list.add(FpsTargetEntity(
            id: b.id,
            name: b.name,
            position: b.position,
            health: b.health,
            maxHealth: b.maxHealth,
            isEnemy: b.isEnemy,
            isBuilding: true,
          ));
        }
      }
    }

    return list;
  }

  void _drivePhysicsTick() {
    if (!mounted) return;
    const dt = 0.016;

    final hw = HardwareKeyboard.instance;
    final forward = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyW) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyW) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowUp) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowUp) ||
        _pressedKeys.contains(LogicalKeyboardKey.keyW);

    final backward = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyS) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyS) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowDown) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowDown) ||
        _pressedKeys.contains(LogicalKeyboardKey.keyS);

    final rawLeft = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyA) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyA) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowLeft) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowLeft) ||
        _pressedKeys.contains(LogicalKeyboardKey.keyA);

    final rawRight = hw.isLogicalKeyPressed(LogicalKeyboardKey.keyD) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.keyD) ||
        hw.isLogicalKeyPressed(LogicalKeyboardKey.arrowRight) ||
        hw.isPhysicalKeyPressed(PhysicalKeyboardKey.arrowRight) ||
        _pressedKeys.contains(LogicalKeyboardKey.keyD);

    final steerLeft = _invertSteer ? rawRight : rawLeft;
    final steerRight = _invertSteer ? rawLeft : rawRight;

    bool stateChanged = false;

    // Apply movement to actual live unit
    if (widget.cncState != null) {
      final state = widget.cncState!;
      LiveUnit? live;
      for (final u in state.units) {
        if (!u.isEnemy && u.isSelected) {
          live = u;
          break;
        }
      }
      live ??= state.units.firstWhere((u) => !u.isEnemy, orElse: () => state.units.first);

      if (steerLeft) {
        live.heading -= 2.2 * dt;
        live.turretHeading -= 2.2 * dt;
        stateChanged = true;
      }
      if (steerRight) {
        live.heading += 2.2 * dt;
        live.turretHeading += 2.2 * dt;
        stateChanged = true;
      }

      if (forward) {
        const speed = 160.0;
        live.position += Offset(
          math.cos(live.heading) * speed * dt,
          math.sin(live.heading) * speed * dt,
        );
        stateChanged = true;
      }
      if (backward) {
        const speed = 90.0;
        live.position -= Offset(
          math.cos(live.heading) * speed * dt,
          math.sin(live.heading) * speed * dt,
        );
        stateChanged = true;
      }
    } else if (widget.world != null) {
      final playerUnit = widget.world!.primarySelectedUnit ??
          widget.world!.units.firstWhere((u) => !u.isEnemy && !u.isDestroyed, orElse: () => widget.world!.units.first);

      if (steerLeft) {
        playerUnit.heading -= 2.2 * dt;
        playerUnit.turretHeading -= 2.2 * dt;
        stateChanged = true;
      }
      if (steerRight) {
        playerUnit.heading += 2.2 * dt;
        playerUnit.turretHeading += 2.2 * dt;
        stateChanged = true;
      }
      if (forward) {
        const speed = 160.0;
        playerUnit.position += Offset(
          math.cos(playerUnit.heading) * speed * dt,
          math.sin(playerUnit.heading) * speed * dt,
        );
        stateChanged = true;
      }
      if (backward) {
        const speed = 90.0;
        playerUnit.position -= Offset(
          math.cos(playerUnit.heading) * speed * dt,
          math.sin(playerUnit.heading) * speed * dt,
        );
        stateChanged = true;
      }
    }

    // Decay recoil and cooldown
    if (_recoil > 0.0) {
      _recoil = math.max(0.0, _recoil - dt * 3.5);
      stateChanged = true;
    }
    if (_cannonCooldown > 0.0) {
      _cannonCooldown = math.max(0.0, _cannonCooldown - dt);
    }

    if (stateChanged) {
      setState(() {});
    }
  }

  void _fireCannon() {
    if (_cannonCooldown > 0.0) return;
    final player = _getPilotedUnit();

    setState(() {
      _recoil = 1.0;
      _cannonCooldown = 0.55;
      _muzzleFlash = true;
    });

    final effectiveHeading = player.heading + _camYaw;
    final targets = _getAllTargets();

    FpsTargetEntity? hitTarget;
    double bestDist = 950.0;

    for (final t in targets) {
      if (t.isEnemy && t.health > 0) {
        final delta = t.position - player.position;
        final dist = delta.distance;
        if (dist > 5.0 && dist < bestDist) {
          final targetAngle = math.atan2(delta.dy, delta.dx);
          var angleDiff = (targetAngle - effectiveHeading).abs();
          while (angleDiff > math.pi) {
            angleDiff = (2 * math.pi - angleDiff).abs();
          }
          if (angleDiff < 0.28) {
            bestDist = dist;
            hitTarget = t;
          }
        }
      }
    }

    if (hitTarget != null) {
      hitTarget.health = math.max(0.0, hitTarget.health - player.damage);

      if (widget.cncState != null) {
        final state = widget.cncState!;
        // Apply damage to live unit or building in state
        LiveUnit? liveU;
        for (final u in state.units) {
          if (u.id == hitTarget.id) {
            liveU = u;
            break;
          }
        }
        if (liveU != null) {
          liveU.health = math.max(0.0, liveU.health - player.damage);
          if (liveU.health <= 0.0) {
            state.units.remove(liveU);
            state.credits += 150;
            state.generalsXp += 80;
            state.addEvaMessage('[COMBAT] Direct hit! Hostile ${liveU.def.displayName} destroyed!');
          } else {
            state.addEvaMessage('[COMBAT] Hit ${liveU.def.displayName} for ${player.damage.toInt()} damage!');
          }
        }
        LiveBuilding? liveB;
        for (final b in state.buildings) {
          if (b.id == hitTarget.id) {
            liveB = b;
            break;
          }
        }
        if (liveB != null) {
          liveB.health = math.max(0.0, liveB.health - player.damage);
          if (liveB.health <= 0.0) {
            state.buildings.remove(liveB);
            state.credits += 500;
            state.generalsXp += 200;
            state.addEvaMessage('[COMBAT] Heavy hit! Hostile ${liveB.def.displayName} collapsed!');
          }
        }
      } else if (widget.world != null) {
        RtsUnit? u;
        for (final unit in widget.world!.units) {
          if (unit.id == hitTarget.id) {
            u = unit;
            break;
          }
        }
        if (u != null) {
          u.health = math.max(0.0, u.health - player.damage);
          if (u.health <= 0) {
            u.isDestroyed = true;
            widget.world!.onLogMessage?.call('[COMBAT] Target ${u.name} destroyed!');
          }
        }
      }
    }

    Future.delayed(const Duration(milliseconds: 60), () {
      if (mounted) setState(() => _muzzleFlash = false);
    });
  }

  Widget _buildInvertChip(String label, bool isActive, VoidCallback onToggle) {
    return InkWell(
      onTap: onToggle,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
        decoration: BoxDecoration(
          color: isActive ? const Color(0xFFFF5252).withValues(alpha: 0.25) : Colors.white10,
          borderRadius: BorderRadius.circular(4),
          border: Border.all(
            color: isActive ? const Color(0xFFFF5252) : Colors.white24,
            width: 1,
          ),
        ),
        child: Text(
          '$label: ${isActive ? "INVERT" : "NORMAL"}',
          style: TextStyle(
            color: isActive ? const Color(0xFFFF8A80) : Colors.white70,
            fontSize: 9,
            fontWeight: FontWeight.bold,
            fontFamily: 'monospace',
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final player = _getPilotedUnit();
    final allTargets = _getAllTargets();

    return Focus(
      focusNode: _focusNode,
      autofocus: true,
      onKeyEvent: (node, event) {
        if (event is KeyDownEvent) {
          _pressedKeys.add(event.logicalKey);
          if (event.logicalKey == LogicalKeyboardKey.space) {
            _fireCannon();
            return KeyEventResult.handled;
          }
          if (event.logicalKey == LogicalKeyboardKey.keyV || event.logicalKey == LogicalKeyboardKey.escape) {
            widget.onExitToRts?.call();
            return KeyEventResult.handled;
          }
          if (event.logicalKey == LogicalKeyboardKey.keyY) {
            setState(() => _invertPitch = !_invertPitch);
            return KeyEventResult.handled;
          }
          if (event.logicalKey == LogicalKeyboardKey.keyX) {
            setState(() => _invertYaw = !_invertYaw);
            return KeyEventResult.handled;
          }
        } else if (event is KeyUpEvent) {
          _pressedKeys.remove(event.logicalKey);
        }
        return KeyEventResult.ignored;
      },
      child: MouseRegion(
        cursor: SystemMouseCursors.precise,
        child: Listener(
          behavior: HitTestBehavior.opaque,
          onPointerDown: (event) {
            _focusNode.requestFocus();
            if (event.buttons == kPrimaryMouseButton) {
              _fireCannon();
            }
          },
          onPointerHover: (event) {
            setState(() {
              final yawSign = _invertYaw ? -1.0 : 1.0;
              final pitchSign = _invertPitch ? 1.0 : -1.0;
              _camYaw += event.delta.dx * 0.0035 * yawSign;
              _camPitch = (_camPitch + event.delta.dy * 0.0035 * pitchSign).clamp(-0.85, 0.85);
            });
          },
          onPointerMove: (event) {
            setState(() {
              final yawSign = _invertYaw ? -1.0 : 1.0;
              final pitchSign = _invertPitch ? 1.0 : -1.0;
              _camYaw += event.delta.dx * 0.0035 * yawSign;
              _camPitch = (_camPitch + event.delta.dy * 0.0035 * pitchSign).clamp(-0.85, 0.85);
            });
          },
          child: Stack(
            fit: StackFit.expand,
            children: [
              // =========================================================
              // LAYER 0: 3D Battlefield Viewport (CYBERPUNK PURPLE GROUND)
              // Renders all real-time battlefield units & buildings
              // =========================================================
              CustomPaint(
                size: Size.infinite,
                painter: FirstPerson3dPainter(
                  player: player,
                  allTargets: allTargets,
                  camYaw: _camYaw,
                  camPitch: _camPitch,
                  recoil: _recoil,
                ),
              ),

              // LAYER 1: Muzzle Flash Overlay
              if (_muzzleFlash)
                Container(
                  color: const Color(0x55E040FB),
                ),

              // LAYER 2: Cockpit HUD Reticle & Crosshairs
              CustomPaint(
                size: Size.infinite,
                painter: TankCockpitHudPainter(
                  camPitch: _camPitch,
                  recoil: _recoil,
                ),
              ),

              // LAYER 3: Prominent Top Header with Return Button
              Positioned(
                top: 14,
                left: 16,
                right: 16,
                child: Row(
                  children: [
                    ElevatedButton.icon(
                      style: ElevatedButton.styleFrom(
                        backgroundColor: const Color(0xFF00E5FF),
                        foregroundColor: Colors.black,
                        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                        elevation: 8,
                      ),
                      onPressed: widget.onExitToRts,
                      icon: const Icon(Icons.arrow_back, size: 18, color: Colors.black),
                      label: const Text(
                        '← RETURN TO BATTLEFIELD (V)',
                        style: TextStyle(fontWeight: FontWeight.w900, letterSpacing: 0.8, fontSize: 12),
                      ),
                    ),
                    const SizedBox(width: 14),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                      decoration: BoxDecoration(
                        color: Colors.black.withValues(alpha: 0.8),
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: const Color(0xFFD500F9), width: 1.2),
                      ),
                      child: Row(
                        children: [
                          const Icon(Icons.videogame_asset, color: Color(0xFF00FF9D), size: 16),
                          const SizedBox(width: 8),
                          Text(
                            '3D COCKPIT SIMULATOR | PILOTING: ${player.name.toUpperCase()}',
                            style: const TextStyle(
                              color: Color(0xFF00FF9D),
                              fontFamily: 'monospace',
                              fontWeight: FontWeight.bold,
                              fontSize: 12,
                            ),
                          ),
                        ],
                      ),
                    ),
                    const Spacer(),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      decoration: BoxDecoration(
                        color: const Color(0xFF130926),
                        borderRadius: BorderRadius.circular(4),
                        border: Border.all(color: const Color(0xFFE040FB)),
                      ),
                      child: Text(
                        'MAP: PURPLE SANCTUM | LOCKED 60+ FPS',
                        style: const TextStyle(color: Color(0xFFE040FB), fontSize: 10, fontFamily: 'monospace', fontWeight: FontWeight.bold),
                      ),
                    ),
                  ],
                ),
              ),

              // LAYER 4: Cockpit Status & Action Bar (Bottom Left)
              Positioned(
                bottom: 24,
                left: 24,
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
                  decoration: BoxDecoration(
                    color: Colors.black.withValues(alpha: 0.88),
                    borderRadius: BorderRadius.circular(10),
                    border: Border.all(color: const Color(0xFF00E5FF), width: 1.5),
                    boxShadow: const [BoxShadow(color: Colors.black87, blurRadius: 14)],
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Row(
                        children: [
                          Text(
                            'VEHICLE: ${player.name.toUpperCase()}',
                            style: const TextStyle(color: Color(0xFF00FF9D), fontWeight: FontWeight.w900, fontSize: 13, fontFamily: 'monospace'),
                          ),
                          const SizedBox(width: 14),
                          Text(
                            'HULL: ${player.health.toInt()} / ${player.maxHealth.toInt()} HP',
                            style: TextStyle(
                              color: player.health > player.maxHealth * 0.4 ? const Color(0xFF00E5FF) : const Color(0xFFFF5252),
                              fontWeight: FontWeight.bold,
                              fontSize: 12,
                              fontFamily: 'monospace',
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 6),
                      Text(
                        'CONTROLS: [W/S] Drive | [A/D] Steer | [Mouse] 360° Aim | [Space / Left-Click] Fire | [V] Exit',
                        style: TextStyle(color: Colors.cyan.shade200, fontSize: 10, fontFamily: 'monospace', fontWeight: FontWeight.bold),
                      ),
                      const SizedBox(height: 8),
                      Row(
                        children: [
                          _buildInvertChip('PITCH [Y]', _invertPitch, () => setState(() => _invertPitch = !_invertPitch)),
                          const SizedBox(width: 6),
                          _buildInvertChip('YAW [X]', _invertYaw, () => setState(() => _invertYaw = !_invertYaw)),
                          const SizedBox(width: 6),
                          _buildInvertChip('STEER', _invertSteer, () => setState(() => _invertSteer = !_invertSteer)),
                          const SizedBox(width: 14),
                          ElevatedButton.icon(
                            style: ElevatedButton.styleFrom(
                              backgroundColor: const Color(0xFFFF3333),
                              foregroundColor: Colors.white,
                              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
                            ),
                            onPressed: _fireCannon,
                            icon: const Icon(Icons.flash_on, size: 16),
                            label: const Text('FIRE CANNON [SPACE]', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class FirstPerson3dPainter extends CustomPainter {
  final FpsTargetEntity player;
  final List<FpsTargetEntity> allTargets;
  final double camYaw;
  final double camPitch;
  final double recoil;

  FirstPerson3dPainter({
    required this.player,
    required this.allTargets,
    required this.camYaw,
    required this.camPitch,
    required this.recoil,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final horizonY = size.height * 0.5 + (camPitch * 250.0) + (recoil * 18.0);
    final clampedHorizon = horizonY.clamp(20.0, size.height - 20.0);

    // 1. Midnight Cyberpunk Sky Gradient
    final skyPaint = Paint()
      ..shader = LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: const [
          Color(0xFF090414), // Deep void indigo
          Color(0xFF1B0B2E), // Cyber twilight purple
        ],
      ).createShader(Rect.fromLTWH(0, 0, size.width, clampedHorizon));
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, clampedHorizon), skyPaint);

    // Distant Starfield in night sky
    final starPaint = Paint()..color = Colors.white60;
    for (int i = 0; i < 35; i++) {
      final sx = ((i * 137.5) % size.width);
      final sy = ((i * 223.7) % (clampedHorizon * 0.85));
      canvas.drawCircle(Offset(sx, sy), 1.0, starPaint);
    }

    // 2. EXPANSIVE CYBERPUNK PURPLE GROUND (Amethyst Obsidian Floor)
    final groundPaint = Paint()
      ..shader = LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: const [
          Color(0xFF381256), // Luminous Amethyst Horizon
          Color(0xFF260A3D), // Deep Royal Purple
          Color(0xFF160626), // Midnight Obsidian Violet Base
        ],
      ).createShader(Rect.fromLTWH(0, clampedHorizon, size.width, size.height - clampedHorizon));
    canvas.drawRect(Rect.fromLTWH(0, clampedHorizon, size.width, size.height - clampedHorizon), groundPaint);

    // 3. Glowing Horizon Divider (Electric Magenta / Neon Violet)
    canvas.drawLine(
      Offset(0, clampedHorizon),
      Offset(size.width, clampedHorizon),
      Paint()..color = const Color(0xFFE040FB)..strokeWidth = 2.0,
    );
    canvas.drawLine(
      Offset(0, clampedHorizon),
      Offset(size.width, clampedHorizon),
      Paint()
        ..color = const Color(0x66D500F9)
        ..strokeWidth = 6.0
        ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4),
    );

    final camHeading = player.heading + camYaw;
    final vpX = size.width * 0.5;

    // 4. Perspective Ground Grid in Vibrant Neon Purple
    final gridPaint = Paint()
      ..color = const Color(0x38D500F9)
      ..strokeWidth = 1.2;

    // Longitudinal grid rays rotating with camera heading
    final headingDeg = camHeading * (180.0 / math.pi);
    final subAngle = (headingDeg % 15.0) / 15.0;

    for (int i = -16; i <= 16; i++) {
      final bottomX = vpX + (i - subAngle) * 140.0;
      canvas.drawLine(Offset(vpX, clampedHorizon), Offset(bottomX, size.height), gridPaint);
    }

    // Transverse distance rings streaming forward with motion
    final playerForwardDist = player.position.dx * math.cos(camHeading) + player.position.dy * math.sin(camHeading);
    final distOffset = (playerForwardDist % 40.0) / 40.0;

    final ringPaint = Paint()
      ..color = const Color(0x40E040FB)
      ..strokeWidth = 1.2;

    for (double d = 0.1; d <= 1.0; d += 0.12) {
      final ringFactor = (d + (distOffset * 0.12)).clamp(0.05, 1.0);
      final y = clampedHorizon + (size.height - clampedHorizon) * (ringFactor * ringFactor);
      if (y <= size.height) {
        canvas.drawLine(Offset(0, y), Offset(size.width, y), ringPaint);
      }
    }

    // 5. Authentic 3D Units Rendered via Mesh3DRenderer
    final camera = Camera3D(
      x: player.position.dx,
      y: 16.0,
      z: player.position.dy,
      yaw: camHeading,
      pitch: camPitch,
      fov: 1.15,
    );

    // Sort visible targets by distance descending
    final visible = List<FpsTargetEntity>.from(
      allTargets.where((t) => !t.isDestroyed && t.id != player.id),
    );
    visible.sort((a, b) {
      final distA = (a.position - player.position).distanceSquared;
      final distB = (b.position - player.position).distanceSquared;
      return distB.compareTo(distA);
    });

    final focalLength = (size.width * 0.5) / math.tan(camera.fov * 0.5);

    for (final target in visible) {
      final dx = target.position.dx - player.position.dx;
      final dy = target.position.dy - player.position.dy;

      final forwardDist = dx * math.cos(camHeading) + dy * math.sin(camHeading);
      final rightDist = -dx * math.sin(camHeading) + dy * math.cos(camHeading);

      if (forwardDist > 8.0) {
        final screenX = vpX + (rightDist / forwardDist) * focalLength;
        final screenY = clampedHorizon + (28.0 / forwardDist) * focalLength;

        // Render 3D Mesh
        final mesh = BakedUnitMeshes.getMeshForUnit(target.name) ?? BakedUnitMeshes.mesh_corgol;
        Mesh3DRenderer.renderMesh(
          canvas,
          size,
          mesh,
          camera: camera,
          worldX: target.position.dx,
          worldY: 0.0,
          worldZ: target.position.dy,
          heading: target.heading,
          scale: target.isBuilding ? 1.5 : 0.75,
          teamColor: target.isEnemy ? const Color(0xFFD32F2F) : const Color(0xFF1976D2),
          drawShadow: true,
        );

        // 3D Overhead Tactical Health Bar & Tag
        if (screenX >= -100 && screenX <= size.width + 100) {
          final depthScale = (focalLength / (forwardDist * 4.5)).clamp(0.15, 2.5);
          final barW = 80.0 * depthScale;
          final barY = screenY - (40.0 * depthScale);
          final hpRatio = (target.health / target.maxHealth).clamp(0.0, 1.0);

          canvas.drawRect(
            Rect.fromCenter(center: Offset(screenX, barY), width: barW, height: 5 * depthScale),
            Paint()..color = Colors.black87,
          );
          canvas.drawRect(
            Rect.fromLTWH(screenX - barW * 0.5, barY - (2.5 * depthScale), barW * hpRatio, 5 * depthScale),
            Paint()..color = target.isEnemy
                ? (hpRatio > 0.5 ? const Color(0xFFFF5252) : const Color(0xFFFF1744))
                : const Color(0xFF00FF9D),
          );

          final distMeters = (forwardDist * 0.5).toInt();
          final labelPainter = TextPainter(
            text: TextSpan(
              text: '${target.name.toUpperCase()} [${distMeters}M]',
              style: TextStyle(
                color: target.isEnemy ? const Color(0xFFFF8A80) : const Color(0xFF80D8FF),
                fontSize: (10 * depthScale).clamp(8.0, 16.0),
                fontWeight: FontWeight.bold,
                fontFamily: 'monospace',
              ),
            ),
            textDirection: TextDirection.ltr,
          )..layout();
          labelPainter.paint(canvas, Offset(screenX - (labelPainter.width * 0.5), barY - (13 * depthScale)));
        }
      }
    }

    // 6. Foreground 3D Weapon Turret / Cockpit Gun Barrel with Recoil & Pitch
    final playerMesh = BakedUnitMeshes.getMeshForUnit(player.name) ?? BakedUnitMeshes.mesh_armcom;
    final gunRecoilOffset = recoil * 4.0;
    final cockpitCamera = Camera3D(
      x: 0.0,
      y: 1.2,
      z: -4.5 + gunRecoilOffset,
      yaw: 0.0,
      pitch: -camPitch * 0.35,
      fov: 1.15,
    );
    Mesh3DRenderer.renderMesh(
      canvas,
      size,
      playerMesh,
      camera: cockpitCamera,
      worldX: 0.0,
      worldY: -1.8,
      worldZ: 0.0,
      heading: 0.0,
      scale: 0.12,
      teamColor: const Color(0xFF263238),
      drawShadow: false,
    );
  }

  @override
  bool shouldRepaint(covariant FirstPerson3dPainter oldDelegate) => true;
}

class TankCockpitHudPainter extends CustomPainter {
  final double camPitch;
  final double recoil;

  TankCockpitHudPainter({required this.camPitch, required this.recoil});

  @override
  void paint(Canvas canvas, Size size) {
    final cx = size.width * 0.5;
    final cy = size.height * 0.5 - (recoil * 22.0);

    final reticlePaint = Paint()
      ..color = const Color(0xFF00FF9D)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.0;

    // Crosshair outer and inner ring
    canvas.drawCircle(Offset(cx, cy), 34, reticlePaint);
    canvas.drawCircle(Offset(cx, cy), 4, reticlePaint..style = PaintingStyle.fill);

    // Crosshair hash marks
    canvas.drawLine(Offset(cx - 52, cy), Offset(cx - 38, cy), reticlePaint..style = PaintingStyle.stroke);
    canvas.drawLine(Offset(cx + 38, cy), Offset(cx + 52, cy), reticlePaint);
    canvas.drawLine(Offset(cx, cy - 52), Offset(cx, cy - 38), reticlePaint);
    canvas.drawLine(Offset(cx, cy + 38), Offset(cx, cy + 52), reticlePaint);

    // Ballistic drop stadia lines
    for (int i = 1; i <= 3; i++) {
      final y = cy + (i * 18.0);
      final halfW = 16.0 - (i * 2.0);
      canvas.drawLine(Offset(cx - halfW, y), Offset(cx + halfW, y), reticlePaint..strokeWidth = 1.2);
    }
  }

  @override
  bool shouldRepaint(covariant TankCockpitHudPainter oldDelegate) => true;
}
