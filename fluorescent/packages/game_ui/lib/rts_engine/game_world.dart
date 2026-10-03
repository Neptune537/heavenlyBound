// lib/rts_engine/game_world.dart
import 'dart:math' as math;
import 'package:flutter/material.dart';

class RtsUnit {
  final int id;
  final String name;
  final String faction;
  Offset position;
  Offset? targetPosition;
  int? attackTargetId;
  double heading; // radians
  double turretHeading; // radians
  double speed;
  double health;
  double maxHealth;
  double attackRange;
  double damage;
  double cooldown;
  double maxCooldown;
  bool isEnemy;
  bool isSelected;
  double size;
  Color primaryColor;
  bool isDestroyed;

  RtsUnit({
    required this.id,
    required this.name,
    required this.faction,
    required this.position,
    this.targetPosition,
    this.attackTargetId,
    this.heading = 0.0,
    this.turretHeading = 0.0,
    required this.speed,
    required this.health,
    required this.maxHealth,
    required this.attackRange,
    required this.damage,
    this.cooldown = 0.0,
    required this.maxCooldown,
    required this.isEnemy,
    this.isSelected = false,
    this.size = 28.0,
    required this.primaryColor,
    this.isDestroyed = false,
  });
}

class RtsBuilding {
  final int id;
  final String name;
  final String faction;
  final Offset position;
  final Size size;
  double health;
  double maxHealth;
  bool isEnemy;
  double turretHeading;
  double defenseCooldown;
  String? currentProduction;
  double productionProgress; // 0..1
  double productionTime;

  RtsBuilding({
    required this.id,
    required this.name,
    required this.faction,
    required this.position,
    required this.size,
    required this.health,
    required this.maxHealth,
    required this.isEnemy,
    this.turretHeading = 0.0,
    this.defenseCooldown = 0.0,
    this.currentProduction,
    this.productionProgress = 0.0,
    this.productionTime = 5.0,
  });

  Rect get bounds => Rect.fromCenter(center: position, width: size.width, height: size.height);
}

class RtsProjectile {
  Offset position;
  Offset targetPos;
  double speed;
  double damage;
  Color color;
  bool isRocket;
  int targetId;
  double lifeTime;

  RtsProjectile({
    required this.position,
    required this.targetPos,
    required this.speed,
    required this.damage,
    required this.color,
    this.isRocket = false,
    required this.targetId,
    this.lifeTime = 0.0,
  });
}

class RtsExplosion {
  Offset position;
  double radius;
  double maxRadius;
  Color color;
  double progress; // 0..1

  RtsExplosion({
    required this.position,
    this.radius = 4.0,
    this.maxRadius = 36.0,
    required this.color,
    this.progress = 0.0,
  });
}

class HarvesterTruck {
  Offset position;
  Offset basePos;
  Offset crystalPos;
  double heading;
  double speed;
  bool returning;
  double loadProgress;

  HarvesterTruck({
    required this.position,
    required this.basePos,
    required this.crystalPos,
    this.heading = 0.0,
    this.speed = 35.0,
    this.returning = false,
    this.loadProgress = 0.0,
  });
}

class RtsGameWorld {
  final List<RtsUnit> units = [];
  final List<RtsBuilding> buildings = [];
  final List<RtsProjectile> projectiles = [];
  final List<RtsExplosion> explosions = [];
  late HarvesterTruck harvester;
  final Offset crystalField = const Offset(820, 220);

  int _nextId = 1000;
  double enemySpawnTimer = 0.0;
  final math.Random random = math.Random(1337);

  // Callbacks
  void Function(String message)? onLogMessage;
  void Function(double deltaCores)? onResourcesEarned;

  RtsGameWorld() {
    _initStartingWorld();
  }

  void _initStartingWorld() {
    // 1. Friendly Base Buildings
    buildings.add(
      RtsBuilding(
        id: 1,
        name: 'Command Center',
        faction: 'USA',
        position: const Offset(200, 360),
        size: const Size(120, 80),
        health: 2000.0,
        maxHealth: 2000.0,
        isEnemy: false,
      ),
    );

    buildings.add(
      RtsBuilding(
        id: 2,
        name: 'War Factory',
        faction: 'USA',
        position: const Offset(360, 380),
        size: const Size(110, 75),
        health: 1500.0,
        maxHealth: 1500.0,
        isEnemy: false,
      ),
    );

    buildings.add(
      RtsBuilding(
        id: 3,
        name: 'Aether Harvester Hub',
        faction: 'USA',
        position: const Offset(490, 280),
        size: const Size(90, 70),
        health: 1200.0,
        maxHealth: 1200.0,
        isEnemy: false,
      ),
    );

    buildings.add(
      RtsBuilding(
        id: 4,
        name: 'Heavy Gauss Turret',
        faction: 'USA',
        position: const Offset(560, 430),
        size: const Size(60, 60),
        health: 800.0,
        maxHealth: 800.0,
        isEnemy: false,
      ),
    );

    // 2. Starting Player Units (USA)
    units.add(
      RtsUnit(
        id: _nextId++,
        name: 'Crusader Tank',
        faction: 'USA',
        position: const Offset(380, 480),
        heading: 0.2,
        turretHeading: 0.2,
        speed: 65.0,
        health: 480.0,
        maxHealth: 480.0,
        attackRange: 180.0,
        damage: 65.0,
        maxCooldown: 1.6,
        isEnemy: false,
        size: 32.0,
        primaryColor: const Color(0xFF00E5FF),
      ),
    );

    units.add(
      RtsUnit(
        id: _nextId++,
        name: 'Crusader Tank',
        faction: 'USA',
        position: const Offset(430, 520),
        heading: 0.0,
        turretHeading: 0.0,
        speed: 65.0,
        health: 480.0,
        maxHealth: 480.0,
        attackRange: 180.0,
        damage: 65.0,
        maxCooldown: 1.6,
        isEnemy: false,
        size: 32.0,
        primaryColor: const Color(0xFF00E5FF),
      ),
    );

    units.add(
      RtsUnit(
        id: _nextId++,
        name: 'Humvee TOW',
        faction: 'USA',
        position: const Offset(330, 520),
        heading: -0.2,
        turretHeading: -0.2,
        speed: 95.0,
        health: 240.0,
        maxHealth: 240.0,
        attackRange: 210.0,
        damage: 40.0,
        maxCooldown: 1.1,
        isEnemy: false,
        size: 26.0,
        primaryColor: const Color(0xFF00B0FF),
      ),
    );

    // 3. Enemy Hostiles across the valley (GLA / Renegades)
    units.add(
      RtsUnit(
        id: _nextId++,
        name: 'GLA Scorpion Tank',
        faction: 'GLA',
        position: const Offset(920, 360),
        heading: math.pi,
        turretHeading: math.pi,
        speed: 60.0,
        health: 380.0,
        maxHealth: 380.0,
        attackRange: 160.0,
        damage: 45.0,
        maxCooldown: 1.5,
        isEnemy: true,
        size: 30.0,
        primaryColor: const Color(0xFFFF5252),
      ),
    );

    units.add(
      RtsUnit(
        id: _nextId++,
        name: 'GLA Technical',
        faction: 'GLA',
        position: const Offset(980, 420),
        heading: math.pi - 0.2,
        turretHeading: math.pi - 0.2,
        speed: 90.0,
        health: 200.0,
        maxHealth: 200.0,
        attackRange: 150.0,
        damage: 25.0,
        maxCooldown: 0.6,
        isEnemy: true,
        size: 24.0,
        primaryColor: const Color(0xFFFF7043),
      ),
    );

    // 4. Harvester Truck
    harvester = HarvesterTruck(
      position: const Offset(490, 280),
      basePos: const Offset(490, 280),
      crystalPos: crystalField,
    );
  }

  void tick(double dt) {
    // 1. Update Units
    for (final unit in units) {
      if (unit.isDestroyed) continue;

      // Cooldown timer
      if (unit.cooldown > 0.0) {
        unit.cooldown = math.max(0.0, unit.cooldown - dt);
      }

      // Movement logic
      if (unit.targetPosition != null) {
        final delta = unit.targetPosition! - unit.position;
        final dist = delta.distance;
        if (dist > 4.0) {
          final targetAngle = math.atan2(delta.dy, delta.dx);
          unit.heading = _rotateTowards(unit.heading, targetAngle, 4.0 * dt);
          final step = math.min(dist, unit.speed * dt);
          unit.position += Offset(math.cos(unit.heading) * step, math.sin(unit.heading) * step);
        } else {
          unit.targetPosition = null;
        }
      }

      // Target selection & combat
      RtsUnit? target;
      if (unit.attackTargetId != null) {
        target = _findUnitById(unit.attackTargetId!);
        if (target == null || target.isDestroyed) {
          unit.attackTargetId = null;
          target = null;
        }
      }

      // Auto-acquire closest hostile in range if idle
      if (target == null) {
        target = _findClosestHostile(unit.position, unit.isEnemy, unit.attackRange);
        if (target != null) {
          unit.attackTargetId = target.id;
        }
      }

      // Engage target
      if (target != null) {
        final toTarget = target.position - unit.position;
        final targetDist = toTarget.distance;
        final targetAngle = math.atan2(toTarget.dy, toTarget.dx);
        unit.turretHeading = _rotateTowards(unit.turretHeading, targetAngle, 6.0 * dt);

        if (targetDist <= unit.attackRange) {
          // Fire weapon when cooldown is ready
          if (unit.cooldown <= 0.0) {
            unit.cooldown = unit.maxCooldown;
            final isRocket = unit.name.contains('TOW') || unit.name.contains('Scud');
            projectiles.add(
              RtsProjectile(
                position: unit.position,
                targetPos: target.position,
                speed: isRocket ? 240.0 : 420.0,
                damage: unit.damage,
                color: unit.isEnemy ? const Color(0xFFFF5252) : const Color(0xFF00FF9D),
                isRocket: isRocket,
                targetId: target.id,
              ),
            );
          }
        } else if (unit.targetPosition == null) {
          // Close distance to target
          unit.targetPosition = target.position;
        }
      } else {
        // Recenter turret to hull heading
        unit.turretHeading = _rotateTowards(unit.turretHeading, unit.heading, 3.0 * dt);
      }
    }

    // 2. Update Defense Turret
    for (final b in buildings) {
      if (b.name.contains('Turret')) {
        if (b.defenseCooldown > 0.0) {
          b.defenseCooldown = math.max(0.0, b.defenseCooldown - dt);
        }
        final enemy = _findClosestHostile(b.position, b.isEnemy, 240.0);
        if (enemy != null) {
          final toEnemy = enemy.position - b.position;
          b.turretHeading = math.atan2(toEnemy.dy, toEnemy.dx);
          if (b.defenseCooldown <= 0.0) {
            b.defenseCooldown = 0.8;
            projectiles.add(
              RtsProjectile(
                position: b.position,
                targetPos: enemy.position,
                speed: 480.0,
                damage: 50.0,
                color: const Color(0xFF00E5FF),
                targetId: enemy.id,
              ),
            );
          }
        }
      }

      // Factory Production Update
      if (b.currentProduction != null) {
        b.productionProgress += dt / b.productionTime;
        if (b.productionProgress >= 1.0) {
          _spawnManufacturedUnit(b.currentProduction!, b.position + const Offset(0, 60));
          b.currentProduction = null;
          b.productionProgress = 0.0;
        }
      }
    }

    // 3. Update Projectiles
    for (int i = projectiles.length - 1; i >= 0; i--) {
      final p = projectiles[i];
      p.lifeTime += dt;
      final target = _findUnitById(p.targetId);
      final dest = target?.position ?? p.targetPos;
      final delta = dest - p.position;
      final dist = delta.distance;

      if (dist <= 16.0 || p.lifeTime > 2.0) {
        // Impact
        if (target != null && !target.isDestroyed) {
          target.health = math.max(0.0, target.health - p.damage);
          if (target.health <= 0.0) {
            target.isDestroyed = true;
            explosions.add(
              RtsExplosion(
                position: target.position,
                maxRadius: target.size * 1.5,
                color: target.isEnemy ? const Color(0xFFFF5252) : const Color(0xFF00E5FF),
              ),
            );
            onLogMessage?.call('[COMBAT] ${target.name} destroyed in combat!');
          }
        }
        explosions.add(RtsExplosion(position: p.position, color: p.color));
        projectiles.removeAt(i);
      } else {
        final step = math.min(dist, p.speed * dt);
        p.position += Offset(delta.dx / dist * step, delta.dy / dist * step);
      }
    }

    // 4. Update Explosions
    for (int i = explosions.length - 1; i >= 0; i--) {
      final exp = explosions[i];
      exp.progress += dt * 3.5;
      exp.radius = exp.maxRadius * exp.progress;
      if (exp.progress >= 1.0) {
        explosions.removeAt(i);
      }
    }

    // 5. Update Harvester Truck
    _updateHarvester(dt);

    // 6. Periodic Enemy Reinforcement Wave
    enemySpawnTimer += dt;
    if (enemySpawnTimer > 18.0) {
      enemySpawnTimer = 0.0;
      _spawnEnemyWave();
    }
  }

  void _updateHarvester(double dt) {
    final dest = harvester.returning ? harvester.basePos : harvester.crystalPos;
    final delta = dest - harvester.position;
    final dist = delta.distance;

    if (dist > 8.0) {
      final targetAngle = math.atan2(delta.dy, delta.dx);
      harvester.heading = _rotateTowards(harvester.heading, targetAngle, 4.0 * dt);
      final step = math.min(dist, harvester.speed * dt);
      harvester.position += Offset(math.cos(harvester.heading) * step, math.sin(harvester.heading) * step);
    } else {
      // At destination
      harvester.loadProgress += dt;
      if (harvester.loadProgress >= 2.0) {
        harvester.loadProgress = 0.0;
        harvester.returning = !harvester.returning;
        if (!harvester.returning) {
          // Deposited resources!
          onResourcesEarned?.call(45.0);
          onLogMessage?.call('[HARVESTER] Deposited 45 Aether Crystalline Cores.');
        }
      }
    }
  }

  void _spawnEnemyWave() {
    final y = 300.0 + random.nextDouble() * 260.0;
    final isOverlord = random.nextBool();
    final name = isOverlord ? 'Overlord Heavy Battle Tank' : 'Scorpion Raiding Tank';
    units.add(
      RtsUnit(
        id: _nextId++,
        name: name,
        faction: 'GLA',
        position: Offset(1100, y),
        heading: math.pi,
        turretHeading: math.pi,
        speed: isOverlord ? 45.0 : 70.0,
        health: isOverlord ? 700.0 : 350.0,
        maxHealth: isOverlord ? 700.0 : 350.0,
        attackRange: 170.0,
        damage: isOverlord ? 80.0 : 40.0,
        maxCooldown: isOverlord ? 2.0 : 1.2,
        isEnemy: true,
        size: isOverlord ? 36.0 : 28.0,
        primaryColor: const Color(0xFFFF3333),
      ),
    );
    onLogMessage?.call('[ALERT] Hostile $name inbound from eastern sector!');
  }

  void _spawnManufacturedUnit(String unitName, Offset spawnPos) {
    Color col = const Color(0xFF00E5FF);
    double hp = 450.0;
    double dmg = 60.0;
    double spd = 65.0;
    double size = 30.0;

    if (unitName.contains('Overlord')) {
      col = const Color(0xFFFF5252);
      hp = 950.0;
      dmg = 110.0;
      spd = 40.0;
      size = 38.0;
    } else if (unitName.contains('Humvee') || unitName.contains('Technical')) {
      col = const Color(0xFF00B0FF);
      hp = 220.0;
      dmg = 35.0;
      spd = 95.0;
      size = 24.0;
    }

    final newUnit = RtsUnit(
      id: _nextId++,
      name: unitName,
      faction: 'USA',
      position: spawnPos,
      targetPosition: spawnPos + const Offset(100, 40),
      heading: 0.3,
      turretHeading: 0.3,
      speed: spd,
      health: hp,
      maxHealth: hp,
      attackRange: 180.0,
      damage: dmg,
      maxCooldown: 1.5,
      isEnemy: false,
      size: size,
      primaryColor: col,
    );
    units.add(newUnit);
    onLogMessage?.call('[FACTORY] $unitName assembled and deployed to front line!');
  }

  // --- INTERACTION & ORDERS ---
  void selectUnitsInRect(Rect rect) {
    for (final unit in units) {
      if (!unit.isEnemy && !unit.isDestroyed) {
        unit.isSelected = rect.contains(unit.position);
      }
    }
  }

  void selectUnitAt(Offset point) {
    bool found = false;
    for (final unit in units.reversed) {
      if (!unit.isDestroyed && (unit.position - point).distance <= unit.size) {
        for (final u in units) {
          u.isSelected = false;
        }
        unit.isSelected = true;
        found = true;
        break;
      }
    }
    if (!found) {
      for (final u in units) {
        u.isSelected = false;
      }
    }
  }

  void orderMoveSelected(Offset target) {
    final selected = units.where((u) => u.isSelected && !u.isDestroyed).toList();
    for (int i = 0; i < selected.length; i++) {
      final u = selected[i];
      // Formation offset
      final angle = (i * 2.0 * math.pi) / math.max(1, selected.length);
      final offset = selected.length == 1 ? Offset.zero : Offset(math.cos(angle) * 35.0, math.sin(angle) * 35.0);
      u.targetPosition = target + offset;
      u.attackTargetId = null;
    }
    if (selected.isNotEmpty) {
      onLogMessage?.call('[ORDER] ${selected.length} units dispatched to coordinates (${target.dx.toInt()}, ${target.dy.toInt()}).');
    }
  }

  void orderAttackTarget(int enemyId) {
    final target = _findUnitById(enemyId);
    if (target == null) return;
    for (final u in units) {
      if (u.isSelected && !u.isDestroyed) {
        u.attackTargetId = enemyId;
        u.targetPosition = target.position;
      }
    }
    onLogMessage?.call('[ORDER] All selected units focused fire on ${target.name}!');
  }

  void queueUnitProduction(String unitName) {
    for (final b in buildings) {
      if (b.name == 'War Factory' && b.currentProduction == null) {
        b.currentProduction = unitName;
        b.productionProgress = 0.0;
        b.productionTime = unitName.contains('Overlord') ? 8.0 : 4.0;
        onLogMessage?.call('[PRODUCTION] Fabricating $unitName in War Factory bay.');
        return;
      }
    }
    onLogMessage?.call('[FACTORY] War Factory queue busy!');
  }

  RtsUnit? get primarySelectedUnit {
    return units.cast<RtsUnit?>().firstWhere(
      (u) => u != null && u.isSelected && !u.isDestroyed,
      orElse: () => null,
    );
  }

  RtsUnit? _findUnitById(int id) {
    return units.cast<RtsUnit?>().firstWhere((u) => u != null && u.id == id, orElse: () => null);
  }

  RtsUnit? _findClosestHostile(Offset from, bool seekerIsEnemy, double maxRange) {
    RtsUnit? closest;
    double minDist = maxRange;
    for (final u in units) {
      if (u.isEnemy != seekerIsEnemy && !u.isDestroyed) {
        final dist = (u.position - from).distance;
        if (dist <= minDist) {
          minDist = dist;
          closest = u;
        }
      }
    }
    return closest;
  }

  double _rotateTowards(double current, double target, double maxStep) {
    var diff = (target - current) % (2 * math.pi);
    if (diff > math.pi) diff -= 2 * math.pi;
    if (diff < -math.pi) diff += 2 * math.pi;
    if (diff.abs() <= maxStep) return target;
    return current + (diff > 0 ? maxStep : -maxStep);
  }
}
