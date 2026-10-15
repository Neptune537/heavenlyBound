import 'package:flutter/material.dart';
import 'dart:math' as math;

enum TeammateTask {
  harvesting,
  building,
  defending,
  overclocking,
  patrolling,
}

class TeamMember {
  final String id;
  final String callsign;
  final String elementalHouse; // Flame, Storm, Tide, Terra, Gale, Radiance, Shadow
  final String paladinRank;
  double x;
  double y;
  double targetX;
  double targetY;
  TeammateTask currentTask;
  String assignedBuildingId;
  double contributionYield; // Bonus multiplier provided to team
  int level;

  TeamMember({
    required this.id,
    required this.callsign,
    required this.elementalHouse,
    required this.paladinRank,
    required this.x,
    required this.y,
    this.targetX = 0,
    this.targetY = 0,
    this.currentTask = TeammateTask.patrolling,
    this.assignedBuildingId = '',
    this.contributionYield = 1.15,
    this.level = 1,
  }) {
    targetX = x;
    targetY = y;
  }

  void updateMovement(double dt, double speed) {
    final dx = targetX - x;
    final dy = targetY - y;
    final dist = math.sqrt(dx * dx + dy * dy);
    if (dist > 2.0) {
      x += (dx / dist) * speed * dt;
      y += (dy / dist) * speed * dt;
    }
  }
}

enum StructureType {
  quantumEnergyPylon,
  darksteelExtractionRig,
  automatedMagitechFoundry,
  sentinelRailTurret,
  titheTreasuryVault,
  atmosphericQkdRelay,
}

class TeamStructure {
  final String id;
  final StructureType type;
  final String name;
  double x;
  double y;
  int level;
  double baseEnergyPerSec;
  double baseDarksteelPerSec;
  double baseNanitePerSec;
  double baseTithePerMin;
  double defenseDps;
  String assignedTeammateId;

  TeamStructure({
    required this.id,
    required this.type,
    required this.name,
    required this.x,
    required this.y,
    this.level = 1,
    this.baseEnergyPerSec = 0,
    this.baseDarksteelPerSec = 0,
    this.baseNanitePerSec = 0,
    this.baseTithePerMin = 0,
    this.defenseDps = 0,
    this.assignedTeammateId = '',
  });

  double get upgradeCostEnergy => 50.0 * math.pow(1.18, level - 1);
  double get upgradeCostDarksteel => 25.0 * math.pow(1.16, level - 1);

  double get currentEnergyRate => baseEnergyPerSec * level;
  double get currentDarksteelRate => baseDarksteelPerSec * level;
  double get currentNaniteRate => baseNanitePerSec * level;
  double get currentTitheRate => baseTithePerMin * level;
}

class TeamHomeNode {
  final String id;
  String name;
  String sector;
  double x;
  double y;
  bool isDeployed;
  int level;
  double shieldRadius;
  double maxIntegrity;
  double currentIntegrity;

  TeamHomeNode({
    required this.id,
    this.name = "Cyan Sanctuary Spire Alpha",
    this.sector = "Fluoridian Prime Sector 07",
    this.x = 0,
    this.y = 0,
    this.isDeployed = true,
    this.level = 1,
    this.shieldRadius = 140.0,
    this.maxIntegrity = 5000.0,
    this.currentIntegrity = 5000.0,
  });

  void deploy(String newName, double deployX, double deployY) {
    name = newName;
    x = deployX;
    y = deployY;
    isDeployed = true;
  }
}

class ForwardOperatingBase {
  final String id;
  String name;
  double latDeg;
  double lonDeg;
  double worldX;
  double worldY;
  bool isDeployed;
  double shieldRadius;
  double integrity;
  final Color themeColor;

  ForwardOperatingBase({
    required this.id,
    required this.name,
    required this.latDeg,
    required this.lonDeg,
    this.worldX = 0.0,
    this.worldY = 0.0,
    this.isDeployed = true,
    this.shieldRadius = 120.0,
    this.integrity = 5000.0,
    this.themeColor = const Color(0xFF00F0FF),
  });

  double get latRad => latDeg * math.pi / 180.0;
  double get lonRad => lonDeg * math.pi / 180.0;
}

class TeamWorldManager {
  final TeamHomeNode homeNode = TeamHomeNode(id: "NODE-01");
  final List<ForwardOperatingBase> forwardBases = [];
  final List<TeamMember> teammates = [];
  final List<TeamStructure> structures = [];

  TeamWorldManager() {
    _initializeDefaultBases();
    _initializeDefaultSquad();
    deployHomeNodeAt(0.0, 0.0, "Cyan Sanctuary Spire Alpha");
  }

  void _initializeDefaultBases() {
    forwardBases.addAll([
      ForwardOperatingBase(
        id: "BASE-01",
        name: "Iberian Coastal Sanctuary",
        latDeg: 37.0,
        lonDeg: -9.2,
        themeColor: const Color(0xFF00F0FF),
      ),
      ForwardOperatingBase(
        id: "BASE-02",
        name: "Frankfurt Quantum Foundry",
        latDeg: 50.11,
        lonDeg: 8.68,
        themeColor: const Color(0xFF10B981),
      ),
      ForwardOperatingBase(
        id: "BASE-03",
        name: "Tokyo Neo-Shinjuku Citadel",
        latDeg: 35.68,
        lonDeg: 139.69,
        themeColor: const Color(0xFFFF0055),
      ),
    ]);
  }

  ForwardOperatingBase deployForwardBase(String name, double latDeg, double lonDeg, {Color? color}) {
    final base = ForwardOperatingBase(
      id: "BASE-${DateTime.now().millisecondsSinceEpoch % 10000}",
      name: name,
      latDeg: latDeg,
      lonDeg: lonDeg,
      themeColor: color ?? const Color(0xFFF59E0B),
    );
    forwardBases.add(base);
    return base;
  }

  void _initializeDefaultSquad() {
    teammates.addAll([
      TeamMember(
        id: "TM-01",
        callsign: "Vesper [Gale]",
        elementalHouse: "Gale",
        paladinRank: "High Knight",
        x: -45,
        y: -30,
        currentTask: TeammateTask.harvesting,
        contributionYield: 1.20,
        level: 3,
      ),
      TeamMember(
        id: "TM-02",
        callsign: "Lyra [Tide]",
        elementalHouse: "Tide",
        paladinRank: "Paladin",
        x: 55,
        y: 40,
        currentTask: TeammateTask.building,
        contributionYield: 1.25,
        level: 4,
      ),
      TeamMember(
        id: "TM-03",
        callsign: "Orion [Terra]",
        elementalHouse: "Terra",
        paladinRank: "Celestial Paladin",
        x: -30,
        y: 60,
        currentTask: TeammateTask.defending,
        contributionYield: 1.35,
        level: 5,
      ),
      TeamMember(
        id: "TM-04",
        callsign: "Kael [Flame]",
        elementalHouse: "Flame",
        paladinRank: "Knight",
        x: 70,
        y: -50,
        currentTask: TeammateTask.overclocking,
        contributionYield: 1.15,
        level: 2,
      ),
    ]);
  }

  /// Establishes the Team Home Node and automatically relocates the team epicenter
  void deployHomeNodeAt(double playerX, double playerY, String nodeName) {
    homeNode.deploy(nodeName, playerX, playerY);

    // Relocate teammates to form a fortified defensive perimeter around the new Home Node
    final angles = [0.0, math.pi / 2, math.pi, 3 * math.pi / 2];
    for (int i = 0; i < teammates.length; i++) {
      final angle = angles[i % angles.length];
      final radius = 55.0 + (i * 8.0);
      teammates[i].targetX = homeNode.x + math.cos(angle) * radius;
      teammates[i].targetY = homeNode.y + math.sin(angle) * radius;
      teammates[i].currentTask = TeammateTask.patrolling;
    }

    // Anchor first essential infrastructure around the newly erected Home Node
    if (structures.isEmpty) {
      addStructure(
        StructureType.quantumEnergyPylon,
        "Cyan Energy Pylon-01",
        homeNode.x - 35,
        homeNode.y - 25,
      );
      addStructure(
        StructureType.darksteelExtractionRig,
        "Darksteel Rig Alpha",
        homeNode.x + 40,
        homeNode.y + 30,
      );
    }
  }

  void addStructure(StructureType type, String name, double x, double y) {
    final id = "STRUCT-${DateTime.now().millisecondsSinceEpoch % 10000}";
    TeamStructure s;

    switch (type) {
      case StructureType.quantumEnergyPylon:
        s = TeamStructure(
          id: id,
          type: type,
          name: name,
          x: x,
          y: y,
          baseEnergyPerSec: 6.5,
        );
      case StructureType.darksteelExtractionRig:
        s = TeamStructure(
          id: id,
          type: type,
          name: name,
          x: x,
          y: y,
          baseDarksteelPerSec: 3.2,
        );
      case StructureType.automatedMagitechFoundry:
        s = TeamStructure(
          id: id,
          type: type,
          name: name,
          x: x,
          y: y,
          baseNanitePerSec: 1.5,
        );
      case StructureType.sentinelRailTurret:
        s = TeamStructure(
          id: id,
          type: type,
          name: name,
          x: x,
          y: y,
          defenseDps: 28.0,
        );
      case StructureType.titheTreasuryVault:
        s = TeamStructure(
          id: id,
          type: type,
          name: name,
          x: x,
          y: y,
          baseTithePerMin: 0.35,
        );
      case StructureType.atmosphericQkdRelay:
        s = TeamStructure(
          id: id,
          type: type,
          name: name,
          x: x,
          y: y,
          baseEnergyPerSec: 2.0,
          baseNanitePerSec: 0.8,
        );
    }

    structures.add(s);
  }

  void updateSimulation(double dt) {
    for (final tm in teammates) {
      tm.updateMovement(dt, 45.0);

      // Idle roaming / task execution around target
      if (math.sqrt(math.pow(tm.targetX - tm.x, 2) + math.pow(tm.targetY - tm.y, 2)) < 3.0) {
        if (math.Random().nextDouble() < 0.02) {
          // Wander slightly around assignment
          final wanderAngle = math.Random().nextDouble() * 2 * math.pi;
          final center = homeNode.isDeployed ? math.Point(homeNode.x, homeNode.y) : const math.Point(0.0, 0.0);
          final rad = 30.0 + math.Random().nextDouble() * 50.0;
          tm.targetX = center.x + math.cos(wanderAngle) * rad;
          tm.targetY = center.y + math.sin(wanderAngle) * rad;
        }
      }
    }
  }

  double get teamSynergyMultiplier {
    double mult = 1.0;
    for (final tm in teammates) {
      mult += (tm.contributionYield - 1.0);
    }
    return mult;
  }

  /// Upserts a live online player into the team roster.
  /// As long as teams are still forming, everyone joins the unified planetary vanguard team.
  TeamMember upsertOnlinePlayer({
    required String playerId,
    required String callsign,
    required double x,
    required double y,
    String elementalHouse = 'Radiance',
    String paladinRank = 'Knight',
    int level = 1,
  }) {
    for (final tm in teammates) {
      if (tm.id == playerId) {
        tm.targetX = x;
        tm.targetY = y;
        return tm;
      }
    }

    final newTeammate = TeamMember(
      id: playerId,
      callsign: callsign,
      elementalHouse: elementalHouse,
      paladinRank: paladinRank,
      x: x,
      y: y,
      level: level,
      currentTask: TeammateTask.patrolling,
      contributionYield: 1.20,
    );
    teammates.add(newTeammate);
    return newTeammate;
  }

  void removeOnlinePlayer(String playerId) {
    teammates.removeWhere((tm) => tm.id == playerId);
  }
}
