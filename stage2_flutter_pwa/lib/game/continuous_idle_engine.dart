import 'dart:math' as math;
import 'team_world_state.dart';

class ContinuousIdleEngine {
  // Primary Incremental Currencies
  double cyanEnergy = 120.0;
  double darksteelAlloy = 60.0;
  double naniteUnits = 15.0;
  double titheTokens = 100.0; // Base $TITHE qualifying stake ($10)

  // Prestige Currency & Milestones
  int divineAscensionSparks = 0;
  int ascensionCount = 0;
  double celestialMultiplier = 1.0;

  // Convenient aliases and real-time generation rates
  double get energy => cyanEnergy;
  double get darksteel => darksteelAlloy;
  double energyPerSec = 1.5;
  double darksteelPerSec = 0.5;

  // Automation & EVA AFK Butler
  bool isButlerAiActive = true;
  double idleEfficiencyRating = 1.0;
  DateTime lastActiveTime = DateTime.now();

  // Floating Pulse Notifications for Canvas (+15 Energy, etc.)
  final List<FloatingYieldEvent> floatingEvents = [];

  void tick(double dt, TeamWorldManager worldManager) {
    // 1. Calculate raw yields from all constructed team structures
    double energyRate = 1.5; // Baseline planetary ambient intake
    double darksteelRate = 0.5;
    double naniteRate = 0.0;
    double titheRatePerSec = 0.0;

    for (final s in worldManager.structures) {
      energyRate += s.currentEnergyRate;
      darksteelRate += s.currentDarksteelRate;
      naniteRate += s.currentNaniteRate;
      titheRatePerSec += (s.currentTitheRate / 60.0);
    }

    // 2. Apply Team Synergy & Celestial Ascension Multipliers
    final totalMult = celestialMultiplier * worldManager.teamSynergyMultiplier * idleEfficiencyRating;

    energyPerSec = energyRate * totalMult;
    darksteelPerSec = darksteelRate * totalMult;

    final earnedEnergy = energyRate * totalMult * dt;
    final earnedDarksteel = darksteelRate * totalMult * dt;
    final earnedNanites = naniteRate * totalMult * dt;
    final earnedTithe = titheRatePerSec * totalMult * dt;

    cyanEnergy += earnedEnergy;
    darksteelAlloy += earnedDarksteel;
    naniteUnits += earnedNanites;
    titheTokens += earnedTithe;

    // 3. Autonomous Butler AI Auto-Maintenance
    if (isButlerAiActive) {
      _runButlerAutoManagement(worldManager);
    }

    // 4. Update floating canvas pulse animations
    _updateFloatingEvents(dt);
  }

  void _runButlerAutoManagement(TeamWorldManager worldManager) {
    // If we have abundant energy and structures can be leveled up, auto-upgrade lowest level
    if (cyanEnergy > 200.0 && worldManager.structures.isNotEmpty) {
      TeamStructure? lowest;
      for (final s in worldManager.structures) {
        if (lowest == null || s.level < lowest.level) {
          lowest = s;
        }
      }

      if (lowest != null) {
        final costE = lowest.upgradeCostEnergy;
        final costD = lowest.upgradeCostDarksteel;
        if (cyanEnergy >= costE * 1.5 && darksteelAlloy >= costD) {
          cyanEnergy -= costE;
          darksteelAlloy -= costD;
          lowest.level += 1;
          addFloatingEvent(
            "+LVL ${lowest.level} ${lowest.name}",
            lowest.x,
            lowest.y,
            0xFF00FFCC,
          );
        }
      }
    }
  }

  bool canAffordStructure(StructureType type) {
    switch (type) {
      case StructureType.quantumEnergyPylon:
        return cyanEnergy >= 45.0;
      case StructureType.darksteelExtractionRig:
        return cyanEnergy >= 80.0 && darksteelAlloy >= 20.0;
      case StructureType.automatedMagitechFoundry:
        return cyanEnergy >= 150.0 && darksteelAlloy >= 60.0;
      case StructureType.sentinelRailTurret:
        return darksteelAlloy >= 90.0 && cyanEnergy >= 40.0;
      case StructureType.titheTreasuryVault:
        return cyanEnergy >= 300.0 && darksteelAlloy >= 120.0 && naniteUnits >= 30.0;
      case StructureType.atmosphericQkdRelay:
        return naniteUnits >= 25.0 && cyanEnergy >= 100.0;
    }
  }

  bool purchaseStructure(StructureType type, TeamWorldManager worldManager, double x, double y) {
    if (!canAffordStructure(type)) return false;

    String name;
    switch (type) {
      case StructureType.quantumEnergyPylon:
        cyanEnergy -= 45.0;
        name = "Energy Pylon #${worldManager.structures.length + 1}";
      case StructureType.darksteelExtractionRig:
        cyanEnergy -= 80.0;
        darksteelAlloy -= 20.0;
        name = "Extraction Rig #${worldManager.structures.length + 1}";
      case StructureType.automatedMagitechFoundry:
        cyanEnergy -= 150.0;
        darksteelAlloy -= 60.0;
        name = "Magitech Foundry #${worldManager.structures.length + 1}";
      case StructureType.sentinelRailTurret:
        darksteelAlloy -= 90.0;
        cyanEnergy -= 40.0;
        name = "Rail Turret #${worldManager.structures.length + 1}";
      case StructureType.titheTreasuryVault:
        cyanEnergy -= 300.0;
        darksteelAlloy -= 120.0;
        naniteUnits -= 30.0;
        name = "Tithe Vault #${worldManager.structures.length + 1}";
      case StructureType.atmosphericQkdRelay:
        naniteUnits -= 25.0;
        cyanEnergy -= 100.0;
        name = "QKD Relay #${worldManager.structures.length + 1}";
    }

    worldManager.addStructure(type, name, x, y);
    addFloatingEvent("CONSTRUCTED: $name", x, y, 0xFF00E5FF);
    return true;
  }

  /// Celestial Ascension Prestige Reset
  bool triggerCelestialAscension(TeamWorldManager worldManager) {
    if (cyanEnergy < 1000.0 && worldManager.structures.length < 3) {
      return false;
    }

    ascensionCount += 1;
    final newSparks = math.max(1, (math.sqrt(cyanEnergy / 100.0)).floor());
    divineAscensionSparks += newSparks;
    celestialMultiplier = 1.0 + (divineAscensionSparks * 0.5);

    // Reset base materials for prestige burst
    cyanEnergy = 100.0;
    darksteelAlloy = 50.0;
    naniteUnits = 10.0;

    // Reset building levels to 1, but retain placements
    for (final s in worldManager.structures) {
      s.level = 1;
    }

    addFloatingEvent(
      "★ CELESTIAL ASCENSION OVERDRIVE: +$newSparks SPARKS ($celestialMultiplier x)",
      worldManager.homeNode.x,
      worldManager.homeNode.y,
      0xFFFFD700,
    );
    return true;
  }

  void addFloatingEvent(String text, double x, double y, int colorHex) {
    floatingEvents.add(FloatingYieldEvent(
      text: text,
      x: x,
      y: y,
      colorHex: colorHex,
      lifespan: 1.8,
    ));
  }

  void _updateFloatingEvents(double dt) {
    for (int i = floatingEvents.length - 1; i >= 0; i--) {
      final ev = floatingEvents[i];
      ev.lifespan -= dt;
      ev.y -= 15.0 * dt; // Float upwards
      if (ev.lifespan <= 0) {
        floatingEvents.removeAt(i);
      }
    }
  }
}

class FloatingYieldEvent {
  final String text;
  final double x;
  double y;
  final int colorHex;
  double lifespan;

  FloatingYieldEvent({
    required this.text,
    required this.x,
    required this.y,
    required this.colorHex,
    required this.lifespan,
  });
}
