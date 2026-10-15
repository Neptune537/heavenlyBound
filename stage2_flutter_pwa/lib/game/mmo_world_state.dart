import 'dart:math';

enum EntityType {
  player,
  cyberCompanion, // Cyberbike, Astral Drone
  armyUnit, // Tanks, Mech walkers, Infantry, Harvesters
  robotBoss, // 12-foot Giant Hostile Robot Colossus
  hostileMob, // Roaming enemy units
  miningVein, // Darksteel / Tiberium crystal deposits
  defenseStructure, // Base defense rail turrets, walls
  environmentalTree, // C&C Foliage / mutated redwood groves
  waterTileDecal, // C&C Shoreline water pools & tidal basins
  forwardCrawler, // C&C Massive Mobile Construction Crawler
}

class WorldEntity {
  final String id;
  final String name;
  final EntityType entityType;
  final String role; // "CYBER_COMPANION", "ARMY_UNIT", "ROBOT_BOSS", "MINING_VEIN", etc.
  double x;
  double y;
  double targetX;
  double targetY;
  double facing; // Radians
  int hp;
  int maxHp;
  bool isHostile;
  bool isSelected;
  double attackRange;
  double attackCooldown;
  int damage;
  double speed;
  String? currentTargetId;
  final String? elementalHouse;
  final String? titanTitle;
  final String? habitat;
  final String? specialAttackName;

  WorldEntity({
    required this.id,
    required this.name,
    required this.entityType,
    required this.role,
    required this.x,
    required this.y,
    double? targetX,
    double? targetY,
    this.facing = 0.0,
    this.hp = 500,
    this.maxHp = 500,
    this.isHostile = false,
    this.isSelected = false,
    this.attackRange = 60.0,
    this.attackCooldown = 0.0,
    this.damage = 25,
    this.speed = 45.0,
    this.currentTargetId,
    this.elementalHouse,
    this.titanTitle,
    this.habitat,
    this.specialAttackName,
  })  : targetX = targetX ?? x,
        targetY = targetY ?? y;

  bool get isDead => hp <= 0;

  void updateAI(double dt, double playerX, double playerY, List<WorldEntity> allEntities) {
    if (isDead) return;
    if (attackCooldown > 0) attackCooldown -= dt;

    if (entityType == EntityType.cyberCompanion) {
      // Follow player closely as a cyber companion (cyberbike / drone)
      final distToPlayer = sqrt(pow(playerX - x, 2) + pow(playerY - y, 2));
      if (distToPlayer > 35) {
        final angle = atan2(playerY - y, playerX - x);
        facing = angle;
        x += cos(angle) * (speed * 1.4) * dt;
        y += sin(angle) * (speed * 1.4) * dt;
      }

      // Auto-target closest hostile
      for (final e in allEntities) {
        if (e.isHostile && !e.isDead) {
          final dist = sqrt(pow(e.x - x, 2) + pow(e.y - y, 2));
          if (dist < 110 && attackCooldown <= 0) {
            e.hp -= damage;
            attackCooldown = 0.6;
            break;
          }
        }
      }
    } else if (entityType == EntityType.robotBoss) {
      // 12-foot Giant Hostile Robot Colossus AI
      final distToPlayer = sqrt(pow(playerX - x, 2) + pow(playerY - y, 2));
      facing = atan2(playerY - y, playerX - x);

      // Stomp toward player or base
      if (distToPlayer > 50) {
        x += cos(facing) * speed * dt;
        y += sin(facing) * speed * dt;
      }
    } else if (entityType == EntityType.armyUnit) {
      // Player-controlled C&C army unit moving to ordered waypoint
      final distToTarget = sqrt(pow(targetX - x, 2) + pow(targetY - y, 2));
      if (distToTarget > 4.0) {
        final angle = atan2(targetY - y, targetX - x);
        facing = angle;
        x += cos(angle) * speed * dt;
        y += sin(angle) * speed * dt;
      }

      // Engage nearby hostiles within weapon range
      for (final e in allEntities) {
        if (e.isHostile && !e.isDead) {
          final dist = sqrt(pow(e.x - x, 2) + pow(e.y - y, 2));
          if (dist <= attackRange && attackCooldown <= 0) {
            e.hp -= damage;
            attackCooldown = 0.8;
            break;
          }
        }
      }
    } else if (isHostile) {
      // Roaming enemy units wandering or engaging
      final distToPlayer = sqrt(pow(playerX - x, 2) + pow(playerY - y, 2));
      if (distToPlayer < 90) {
        final angle = atan2(playerY - y, playerX - x);
        facing = angle;
        x += cos(angle) * speed * dt;
        y += sin(angle) * speed * dt;
      }
    }
  }
}

class MmoWorldState {
  // Player Position in the open world
  double playerX = 0;
  double playerY = 0;
  double playerFacing = 0; // Radians

  // 12-Foot Boss Robot Colossus reference & Primordial Elemental Titans
  WorldEntity? bossRobot;
  WorldEntity? bossGaia;
  WorldEntity? bossOceanus;
  WorldEntity? bossPrometheus;
  WorldEntity? bossAstraeus;

  List<WorldEntity> get elementalTitans => [
        if (bossGaia != null) bossGaia!,
        if (bossOceanus != null) bossOceanus!,
        if (bossPrometheus != null) bossPrometheus!,
        if (bossAstraeus != null) bossAstraeus!,
      ];

  // Selected C&C Army Units
  final Set<String> selectedUnitIds = {};

  // Roaming Entities & Army Units
  final List<WorldEntity> entities = [];

  MmoWorldState() {
    _initWorldEntities();
  }

  void _initWorldEntities() {
    // 1. The Four Primordial Elemental Titans guarding their ancestral habitats
    // A. Earth Titan: Gaia / Lithos (House of Terra)
    final earthTitan = WorldEntity(
      id: "BOSS-TITAN-GAIA",
      name: "GAIA // LITHOS [EARTH TITAN]",
      entityType: EntityType.robotBoss,
      role: "ROBOT_BOSS",
      elementalHouse: "House of Terra",
      titanTitle: "Gaia (Gaea) — Primordial Earth Mother",
      habitat: "Olympus Tectonic Crag & Crystalline Fault",
      specialAttackName: "Seismic Mantle Rupture",
      x: 180,
      y: 160,
      hp: 18000,
      maxHp: 18000,
      damage: 95,
      attackRange: 190,
      speed: 28,
      isHostile: true,
    );
    bossGaia = earthTitan;
    entities.add(earthTitan);

    // B. Water Titan: Oceanus & Tethys / Hydros (House of Tide)
    final waterTitan = WorldEntity(
      id: "BOSS-TITAN-OCEANUS",
      name: "OCEANUS & TETHYS // HYDROS [WATER TITAN]",
      entityType: EntityType.robotBoss,
      role: "ROBOT_BOSS",
      elementalHouse: "House of Tide",
      titanTitle: "Oceanus & Tethys — Circumterrestrial World River & Freshwaters",
      habitat: "Mariana Abyssal Trench & Pelagic Core",
      specialAttackName: "Hydrostatic Cryo-Aegis Surge",
      x: -220,
      y: 140,
      hp: 15500,
      maxHp: 15500,
      damage: 80,
      attackRange: 210,
      speed: 32,
      isHostile: true,
    );
    bossOceanus = waterTitan;
    entities.add(waterTitan);

    // C. Fire Titan: Prometheus & Hephaestus / Pyros (House of Flame)
    final fireTitan = WorldEntity(
      id: "BOSS-TITAN-PROMETHEUS",
      name: "PROMETHEUS // PYROS [FIRE TITAN]",
      entityType: EntityType.robotBoss,
      role: "ROBOT_BOSS",
      elementalHouse: "House of Flame",
      titanTitle: "Prometheus & Hephaestus — Stealer of Celestial Flame & Forge",
      habitat: "Mount Etna Caldera Forge & Sub-crustal Smelters",
      specialAttackName: "Promethean Solar Lance Blast",
      x: 140,
      y: -120,
      hp: 14000,
      maxHp: 14000,
      damage: 115,
      attackRange: 220,
      speed: 36,
      isHostile: true,
    );
    bossPrometheus = fireTitan;
    bossRobot = fireTitan; // Active primary world boss target
    entities.add(fireTitan);

    // D. Wind Titan: Astraeus & Aeolus / Stratos (House of Gale)
    final windTitan = WorldEntity(
      id: "BOSS-TITAN-ASTRAEUS",
      name: "ASTRAEUS & AEOLUS // STRATOS [WIND TITAN]",
      entityType: EntityType.robotBoss,
      role: "ROBOT_BOSS",
      elementalHouse: "House of Gale",
      titanTitle: "Astraeus & Aeolus with The Anemoi (Boreas, Zephyrus, Notus, Eurus)",
      habitat: "Aeolian Stratospheric Apex & Jetstream Vault",
      specialAttackName: "Anemoi Hypersonic Vortex",
      x: -170,
      y: -180,
      hp: 12500,
      maxHp: 12500,
      damage: 105,
      attackRange: 240,
      speed: 46,
      isHostile: true,
    );
    bossAstraeus = windTitan;
    entities.add(windTitan);

    // 2. Cyber Companions (Fighting alongside Jules)
    entities.add(
      WorldEntity(
        id: "COMPANION-BIKE",
        name: "ASTRAL CYBERBIKE COMPANION",
        entityType: EntityType.cyberCompanion,
        role: "CYBER_COMPANION",
        x: -25,
        y: 20,
        hp: 1400,
        maxHp: 1400,
        damage: 52,
        attackRange: 110,
        speed: 95,
        isHostile: false,
      ),
    );
    entities.add(
      WorldEntity(
        id: "COMPANION-DRONE",
        name: "SENTINEL COMBAT DRONE",
        entityType: EntityType.cyberCompanion,
        role: "CYBER_COMPANION",
        x: 25,
        y: -15,
        hp: 1100,
        maxHp: 1100,
        damage: 38,
        attackRange: 100,
        speed: 85,
        isHostile: false,
      ),
    );

    // 3. Initial C&C Strike Army
    entities.add(
      WorldEntity(
        id: "UNIT-TANK-01",
        name: "Cyan Siege Tank Alpha",
        entityType: EntityType.armyUnit,
        role: "ARMY_UNIT",
        x: -60,
        y: -30,
        hp: 1800,
        maxHp: 1800,
        damage: 75,
        attackRange: 120,
        speed: 50,
        isHostile: false,
      ),
    );
    entities.add(
      WorldEntity(
        id: "UNIT-TANK-02",
        name: "Cyan Siege Tank Beta",
        entityType: EntityType.armyUnit,
        role: "ARMY_UNIT",
        x: -85,
        y: -10,
        hp: 1100,
        maxHp: 1100,
        damage: 55,
        attackRange: 110,
        speed: 50,
        isHostile: false,
      ),
    );
    entities.add(
      WorldEntity(
        id: "UNIT-MECH-01",
        name: "Titan Mech Walker V-1",
        entityType: EntityType.armyUnit,
        role: "ARMY_UNIT",
        x: -40,
        y: 45,
        hp: 1400,
        maxHp: 1400,
        damage: 60,
        attackRange: 120,
        speed: 40,
        isHostile: false,
      ),
    );
    entities.add(
      WorldEntity(
        id: "UNIT-HARVESTER-01",
        name: "Darksteel Armored Harvester",
        entityType: EntityType.armyUnit,
        role: "ARMY_UNIT",
        x: 60,
        y: 50,
        hp: 1600,
        maxHp: 1600,
        damage: 10,
        attackRange: 40,
        speed: 35,
        isHostile: false,
      ),
    );

    // 4. Resource Veins & Enemy Patrols
    entities.add(
      WorldEntity(
        id: "MINE-01",
        name: "Darksteel Vein [Alpha]",
        entityType: EntityType.miningVein,
        role: "MINING_VEIN",
        x: 130,
        y: 110,
        hp: 2000,
        maxHp: 2000,
        isHostile: false,
      ),
    );
    entities.add(
      WorldEntity(
        id: "MINE-02",
        name: "Tiberium Crystal Field [Beta]",
        entityType: EntityType.miningVein,
        role: "MINING_VEIN",
        x: -160,
        y: 90,
        hp: 2000,
        maxHp: 2000,
        isHostile: false,
      ),
    );
    entities.add(
      WorldEntity(
        id: "MOB-01",
        name: "Shadow-Sect Infiltrator",
        entityType: EntityType.hostileMob,
        role: "RIVAL_DUELIST",
        x: 90,
        y: -50,
        hp: 550,
        maxHp: 550,
        damage: 25,
        isHostile: true,
      ),
    );
    entities.add(
      WorldEntity(
        id: "MOB-02",
        name: "Corrupted Iron Golem",
        entityType: EntityType.hostileMob,
        role: "RIVAL_DUELIST",
        x: -120,
        y: -110,
        hp: 900,
        maxHp: 900,
        damage: 40,
        isHostile: true,
      ),
    );

    // 5. C&C Environmental Foliage & Conifer/Redwood Clusters
    final treeCoords = [
      [-75.0, -85.0], [-90.0, -95.0], [-60.0, -100.0],
      [80.0, 75.0], [95.0, 85.0], [110.0, 65.0],
      [-135.0, 30.0], [-150.0, 45.0], [-125.0, 55.0],
      [45.0, -140.0], [60.0, -155.0], [35.0, -165.0],
    ];
    for (int t = 0; t < treeCoords.length; t++) {
      entities.add(
        WorldEntity(
          id: "TREE-CNC-$t",
          name: "Tiberian Conifer Grove #${t + 1}",
          entityType: EntityType.environmentalTree,
          role: "ENVIRONMENT_TREE",
          x: treeCoords[t][0],
          y: treeCoords[t][1],
          hp: 800,
          maxHp: 800,
          isHostile: false,
        ),
      );
    }

    // 6. C&C Water Pools & Tidal Shallows
    final waterCoords = [
      [-110.0, 130.0, "Tidal Estuary Basin Alpha"],
      [150.0, -60.0, "Sub-terrene Aquifer Well Beta"],
      [-40.0, -130.0, "Glacial Meltwater Pond Delta"],
    ];
    for (int w = 0; w < waterCoords.length; w++) {
      entities.add(
        WorldEntity(
          id: "WATER-TILE-$w",
          name: waterCoords[w][2] as String,
          entityType: EntityType.waterTileDecal,
          role: "WATER_TILE",
          x: waterCoords[w][0] as double,
          y: waterCoords[w][1] as double,
          hp: 99999,
          maxHp: 99999,
          isHostile: false,
        ),
      );
    }

    // 7. C&C Mobile Construction Crawler
    entities.add(
      WorldEntity(
        id: "CRAWLER-COMMAND-01",
        name: "GDI Mobile Defense Crawler [Rig 01]",
        entityType: EntityType.forwardCrawler,
        role: "FORWARD_CRAWLER",
        x: -95.0,
        y: 40.0,
        hp: 8500,
        maxHp: 8500,
        damage: 120,
        attackRange: 160,
        speed: 25,
        isHostile: false,
      ),
    );
  }

  void updateSimulation(double dt) {
    for (final e in entities) {
      e.updateAI(dt, playerX, playerY, entities);
    }
  }

  void movePlayer(double dx, double dy, double speed, {bool updateFacing = true}) {
    playerX += dx * speed;
    playerY += dy * speed;
    if (updateFacing && (dx != 0 || dy != 0)) {
      playerFacing = atan2(dy, dx);
    }
  }

  /// Order all selected C&C army units to move or attack target coordinate
  void orderSelectedUnits(double targetX, double targetY) {
    int i = 0;
    for (final unitId in selectedUnitIds) {
      final unit = entities.firstWhere((e) => e.id == unitId, orElse: () => entities.first);
      if (unit.id == unitId) {
        // Offset in formation
        final angle = (i * 0.8);
        final radius = (i == 0) ? 0.0 : 25.0;
        unit.targetX = targetX + cos(angle) * radius;
        unit.targetY = targetY + sin(angle) * radius;
        i++;
      }
    }
  }

  /// Recruit new C&C unit from production queue at specific battlefield coordinates
  void spawnArmyUnitAt(String typeName, double targetX, double targetY) {
    final newId = "UNIT-${DateTime.now().millisecondsSinceEpoch % 10000}";
    if (typeName == "tank") {
      entities.add(
        WorldEntity(
          id: newId,
          name: "Cyan Siege Tank #${entities.length + 1}",
          entityType: EntityType.armyUnit,
          role: "ARMY_UNIT",
          x: targetX,
          y: targetY,
          hp: 1800,
          maxHp: 1800,
          damage: 75,
          attackRange: 120,
          speed: 50,
        ),
      );
    } else if (typeName == "mech") {
      entities.add(
        WorldEntity(
          id: newId,
          name: "Titan Mech Walker #${entities.length + 1}",
          entityType: EntityType.armyUnit,
          role: "ARMY_UNIT",
          x: targetX,
          y: targetY,
          hp: 2600,
          maxHp: 2600,
          damage: 110,
          attackRange: 130,
          speed: 40,
        ),
      );
    } else if (typeName == "bike") {
      entities.add(
        WorldEntity(
          id: newId,
          name: "Cyberbike Scout #${entities.length + 1}",
          entityType: EntityType.armyUnit,
          role: "ARMY_UNIT",
          x: targetX,
          y: targetY,
          hp: 950,
          maxHp: 950,
          damage: 55,
          attackRange: 90,
          speed: 75,
        ),
      );
    } else if (typeName == "harvester") {
      entities.add(
        WorldEntity(
          id: newId,
          name: "Ore Harvester #${entities.length + 1}",
          entityType: EntityType.armyUnit,
          role: "ARMY_UNIT",
          x: targetX,
          y: targetY,
          hp: 1600,
          maxHp: 1600,
          damage: 20,
          attackRange: 60,
          speed: 45,
        ),
      );
    }
  }

  /// Recruit new C&C unit from production queue
  void spawnArmyUnit(String typeName) {
    spawnArmyUnitAt(typeName, playerX - 30 + Random().nextDouble() * 20, playerY - 30 + Random().nextDouble() * 20);
  }

  WorldEntity? getClosestHostile() {
    WorldEntity? closest;
    double minDistance = double.infinity;

    for (final e in entities) {
      if (!e.isHostile || e.isDead) continue;
      final dist = sqrt(pow(e.x - playerX, 2) + pow(e.y - playerY, 2));
      if (dist < minDistance && dist < 160) {
        minDistance = dist;
        closest = e;
      }
    }
    return closest;
  }

  WorldEntity? getClosestMiningNode() {
    for (final e in entities) {
      if (e.role == "MINING_VEIN") {
        final dist = sqrt(pow(e.x - playerX, 2) + pow(e.y - playerY, 2));
        if (dist < 80) return e;
      }
    }
    return null;
  }
}
