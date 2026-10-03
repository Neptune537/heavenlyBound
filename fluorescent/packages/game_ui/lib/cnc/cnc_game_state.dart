// lib/cnc/cnc_game_state.dart
import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../fluoropod/telemetry_stream.dart';
import 'bar_database.dart';

enum CncFaction { armada, cortex, legion, usa, china, gla }

enum UnitCategory { infantry, vehicle, aircraft, structure }

class CncUnitDef {
  final String id;
  final String displayName;
  final CncFaction faction;
  final UnitCategory category;
  final int cost;
  final double buildTime;
  final double maxHp;
  final double speed;
  final double range;
  final double damage;
  final String quote;
  final IconData icon;

  const CncUnitDef({
    required this.id,
    required this.displayName,
    required this.faction,
    required this.category,
    required this.cost,
    required this.buildTime,
    required this.maxHp,
    required this.speed,
    required this.range,
    required this.damage,
    required this.quote,
    required this.icon,
  });
}

class CncBuildingDef {
  final String id;
  final String displayName;
  final CncFaction faction;
  final int cost;
  final double buildTime;
  final double maxHp;
  final int powerProduced;
  final int powerConsumed;
  final Size footprint;
  final IconData icon;
  final String quote;

  const CncBuildingDef({
    required this.id,
    required this.displayName,
    required this.faction,
    required this.cost,
    required this.buildTime,
    required this.maxHp,
    this.powerProduced = 0,
    this.powerConsumed = 0,
    this.footprint = const Size(80, 80),
    required this.icon,
    required this.quote,
  });
}

// Unified Authentic RTS Database (Beyond All Reason + C&C Generals)
class CncDatabase {
  static const List<CncBuildingDef> buildings = [
    // --- ARMADA (BAR) ---
    CncBuildingDef(
      id: 'armcom_bldg',
      displayName: 'Armada Command Center',
      faction: CncFaction.armada,
      cost: 2000,
      buildTime: 1.0,
      maxHp: 3000,
      powerProduced: 60,
      powerConsumed: 20,
      footprint: Size(130, 90),
      icon: Icons.precision_manufacturing,
      quote: 'Armada Command initialized.',
    ),
    CncBuildingDef(
      id: 'armsolar',
      displayName: 'Solar Collector',
      faction: CncFaction.armada,
      cost: 400,
      buildTime: 4.0,
      maxHp: 500,
      powerProduced: 80,
      icon: Icons.solar_power,
      quote: 'Solar energy online.',
    ),
    CncBuildingDef(
      id: 'armmex',
      displayName: 'Metal Extractor',
      faction: CncFaction.armada,
      cost: 600,
      buildTime: 5.0,
      maxHp: 750,
      powerConsumed: 10,
      icon: Icons.terrain,
      quote: 'Metal extraction online.',
    ),
    CncBuildingDef(
      id: 'armlab',
      displayName: 'Bot Lab',
      faction: CncFaction.armada,
      cost: 800,
      buildTime: 6.0,
      maxHp: 1200,
      powerConsumed: 20,
      icon: Icons.smart_toy,
      quote: 'Bot Lab ready for construction.',
    ),
    CncBuildingDef(
      id: 'armvp',
      displayName: 'Vehicle Plant',
      faction: CncFaction.armada,
      cost: 1500,
      buildTime: 10.0,
      maxHp: 1500,
      powerConsumed: 30,
      icon: Icons.shield,
      quote: 'Vehicle Plant operational.',
    ),
    CncBuildingDef(
      id: 'armllt',
      displayName: 'Light Laser Tower',
      faction: CncFaction.armada,
      cost: 550,
      buildTime: 5.0,
      maxHp: 700,
      powerConsumed: 15,
      icon: Icons.security,
      quote: 'Laser perimeter online.',
    ),

    // --- CORTEX (BAR) ---
    CncBuildingDef(
      id: 'corcom_bldg',
      displayName: 'Cortex Neural Core',
      faction: CncFaction.cortex,
      cost: 2000,
      buildTime: 1.0,
      maxHp: 3200,
      powerProduced: 70,
      powerConsumed: 20,
      footprint: Size(130, 90),
      icon: Icons.memory,
      quote: 'Cortex Neural Core active.',
    ),
    CncBuildingDef(
      id: 'corsolar',
      displayName: 'Solar Collector',
      faction: CncFaction.cortex,
      cost: 400,
      buildTime: 4.0,
      maxHp: 550,
      powerProduced: 80,
      icon: Icons.solar_power,
      quote: 'Solar power gathered.',
    ),
    CncBuildingDef(
      id: 'cormex',
      displayName: 'Metal Extractor',
      faction: CncFaction.cortex,
      cost: 600,
      buildTime: 5.0,
      maxHp: 800,
      powerConsumed: 10,
      icon: Icons.terrain,
      quote: 'Extracting metal reserves.',
    ),
    CncBuildingDef(
      id: 'corlab',
      displayName: 'Bot Lab',
      faction: CncFaction.cortex,
      cost: 800,
      buildTime: 6.0,
      maxHp: 1300,
      powerConsumed: 20,
      icon: Icons.smart_toy,
      quote: 'Cortex Bot Lab online.',
    ),
    CncBuildingDef(
      id: 'corvp',
      displayName: 'Vehicle Plant',
      faction: CncFaction.cortex,
      cost: 1500,
      buildTime: 10.0,
      maxHp: 1600,
      powerConsumed: 30,
      icon: Icons.shield,
      quote: 'Armor plant manufacturing.',
    ),
    CncBuildingDef(
      id: 'corhllt',
      displayName: 'Heavy Laser Tower',
      faction: CncFaction.cortex,
      cost: 650,
      buildTime: 6.0,
      maxHp: 850,
      powerConsumed: 20,
      icon: Icons.security,
      quote: 'Heavy defensive laser active.',
    ),

    // --- LEGION (BAR) ---
    CncBuildingDef(
      id: 'legcom_bldg',
      displayName: 'Legion Central Hub',
      faction: CncFaction.legion,
      cost: 2000,
      buildTime: 1.0,
      maxHp: 3400,
      powerProduced: 75,
      powerConsumed: 20,
      footprint: Size(130, 90),
      icon: Icons.hub,
      quote: 'Legion Hub established.',
    ),
    CncBuildingDef(
      id: 'legsolar',
      displayName: 'Singularity Solar',
      faction: CncFaction.legion,
      cost: 450,
      buildTime: 4.5,
      maxHp: 600,
      powerProduced: 90,
      icon: Icons.wb_sunny,
      quote: 'Singularity matrix online.',
    ),
    CncBuildingDef(
      id: 'legmex',
      displayName: 'Ore Extractor',
      faction: CncFaction.legion,
      cost: 650,
      buildTime: 5.0,
      maxHp: 850,
      powerConsumed: 12,
      icon: Icons.terrain,
      quote: 'Ore extraction operational.',
    ),
    CncBuildingDef(
      id: 'legfoundry',
      displayName: 'Bot Foundry',
      faction: CncFaction.legion,
      cost: 850,
      buildTime: 6.5,
      maxHp: 1350,
      powerConsumed: 25,
      icon: Icons.smart_toy,
      quote: 'Bot Foundry ready.',
    ),
    CncBuildingDef(
      id: 'legmechbay',
      displayName: 'Mech Assembly Bay',
      faction: CncFaction.legion,
      cost: 1600,
      buildTime: 11.0,
      maxHp: 1650,
      powerConsumed: 35,
      icon: Icons.precision_manufacturing,
      quote: 'Mech Bay online.',
    ),
    CncBuildingDef(
      id: 'legflak',
      displayName: 'Coil Flak Turret',
      faction: CncFaction.legion,
      cost: 600,
      buildTime: 5.5,
      maxHp: 750,
      powerConsumed: 20,
      icon: Icons.security,
      quote: 'Coil turret armed.',
    ),

    // --- USA ---
    CncBuildingDef(
      id: 'AmericaPowerPlant',
      displayName: 'Cold Fusion Reactor',
      faction: CncFaction.usa,
      cost: 800,
      buildTime: 5.0,
      maxHp: 600,
      powerProduced: 100,
      icon: Icons.bolt,
      quote: 'Cold Fusion online. Full power output.',
    ),
    CncBuildingDef(
      id: 'AmericaSupplyCenter',
      displayName: 'Supply Center',
      faction: CncFaction.usa,
      cost: 2000,
      buildTime: 10.0,
      maxHp: 1200,
      powerConsumed: 10,
      icon: Icons.inventory_2,
      quote: 'Supply Center established. Trucks deployed.',
    ),
    CncBuildingDef(
      id: 'AmericaBarracks',
      displayName: 'Barracks',
      faction: CncFaction.usa,
      cost: 500,
      buildTime: 6.0,
      maxHp: 800,
      powerConsumed: 10,
      icon: Icons.groups,
      quote: 'Barracks ready for infantry training.',
    ),
    CncBuildingDef(
      id: 'AmericaWarFactory',
      displayName: 'War Factory',
      faction: CncFaction.usa,
      cost: 2000,
      buildTime: 12.0,
      maxHp: 1500,
      powerConsumed: 30,
      icon: Icons.precision_manufacturing,
      quote: 'War Factory bay open for armor manufacturing.',
    ),
    CncBuildingDef(
      id: 'AmericaPatriotBattery',
      displayName: 'Patriot Battery',
      faction: CncFaction.usa,
      cost: 1000,
      buildTime: 8.0,
      maxHp: 750,
      powerConsumed: 30,
      icon: Icons.security,
      quote: 'Patriot missile defense locked and loaded.',
    ),

    // --- CHINA ---
    CncBuildingDef(
      id: 'ChinaPowerPlant',
      displayName: 'Nuclear Reactor',
      faction: CncFaction.china,
      cost: 1000,
      buildTime: 6.0,
      maxHp: 800,
      powerProduced: 150,
      icon: Icons.electric_bolt,
      quote: 'Nuclear core active. Power for the Republic!',
    ),
    CncBuildingDef(
      id: 'ChinaWarFactory',
      displayName: 'War Factory',
      faction: CncFaction.china,
      cost: 2000,
      buildTime: 12.0,
      maxHp: 1600,
      powerConsumed: 30,
      icon: Icons.precision_manufacturing,
      quote: 'China War Factory ready to roll tanks.',
    ),

    // --- GLA ---
    CncBuildingDef(
      id: 'GLABarracks',
      displayName: 'Barracks',
      faction: CncFaction.gla,
      cost: 500,
      buildTime: 5.0,
      maxHp: 700,
      powerConsumed: 0,
      icon: Icons.groups,
      quote: 'Our warriors are ready for action.',
    ),
    CncBuildingDef(
      id: 'GLAArmsDealer',
      displayName: 'Arms Dealer',
      faction: CncFaction.gla,
      cost: 2000,
      buildTime: 12.0,
      maxHp: 1200,
      powerConsumed: 0,
      icon: Icons.build,
      quote: 'Arms Dealer open! Scrap metal ready!',
    ),
  ];

  static final List<CncUnitDef> units = [
    // --- ARMADA (BAR) ---
    CncUnitDef(
      id: 'armcom',
      displayName: 'Armada Commander',
      faction: CncFaction.armada,
      category: UnitCategory.vehicle,
      cost: 1500,
      buildTime: 12.0,
      maxHp: 3000,
      speed: 45,
      range: 220,
      damage: 90,
      quote: 'Armada Commander ready for deployment.',
      icon: Icons.account_circle,
    ),
    CncUnitDef(
      id: 'armpw',
      displayName: 'Peewee (Assault Bot)',
      faction: CncFaction.armada,
      category: UnitCategory.infantry,
      cost: 120,
      buildTime: 3.0,
      maxHp: 180,
      speed: 85,
      range: 120,
      damage: 16,
      quote: 'Peewee moving to target.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'armham',
      displayName: 'Hammer (Artillery Bot)',
      faction: CncFaction.armada,
      category: UnitCategory.infantry,
      cost: 320,
      buildTime: 5.0,
      maxHp: 350,
      speed: 50,
      range: 240,
      damage: 45,
      quote: 'Hammer artillery ready.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'armzeus',
      displayName: 'Zeus (Lightning Bot)',
      faction: CncFaction.armada,
      category: UnitCategory.infantry,
      cost: 750,
      buildTime: 8.0,
      maxHp: 850,
      speed: 40,
      range: 170,
      damage: 80,
      quote: 'Zeus lightning capacitors primed.',
      icon: Icons.bolt,
    ),
    CncUnitDef(
      id: 'armflash',
      displayName: 'Flash (Raider Tank)',
      faction: CncFaction.armada,
      category: UnitCategory.vehicle,
      cost: 250,
      buildTime: 4.0,
      maxHp: 300,
      speed: 95,
      range: 140,
      damage: 24,
      quote: 'Flash speed tank rolling.',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'armbull',
      displayName: 'Bulldog (Heavy Tank)',
      faction: CncFaction.armada,
      category: UnitCategory.vehicle,
      cost: 950,
      buildTime: 9.0,
      maxHp: 1200,
      speed: 45,
      range: 190,
      damage: 95,
      quote: 'Bulldog heavy armor advancing.',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'armbrawl',
      displayName: 'Brawler (Gunship)',
      faction: CncFaction.armada,
      category: UnitCategory.aircraft,
      cost: 800,
      buildTime: 7.0,
      maxHp: 550,
      speed: 110,
      range: 180,
      damage: 60,
      quote: 'Brawler gunship in flight.',
      icon: Icons.flight,
    ),

    // --- CORTEX (BAR) ---
    CncUnitDef(
      id: 'corcom',
      displayName: 'Cortex Commander',
      faction: CncFaction.cortex,
      category: UnitCategory.vehicle,
      cost: 1500,
      buildTime: 12.0,
      maxHp: 3200,
      speed: 40,
      range: 210,
      damage: 95,
      quote: 'Cortex Commander online.',
      icon: Icons.account_circle,
    ),
    CncUnitDef(
      id: 'corak',
      displayName: 'A.K. (Assault Bot)',
      faction: CncFaction.cortex,
      category: UnitCategory.infantry,
      cost: 130,
      buildTime: 3.0,
      maxHp: 190,
      speed: 80,
      range: 125,
      damage: 18,
      quote: 'A.K. unit active.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'corthud',
      displayName: 'Thud (Plasma Bot)',
      faction: CncFaction.cortex,
      category: UnitCategory.infantry,
      cost: 300,
      buildTime: 5.0,
      maxHp: 380,
      speed: 48,
      range: 210,
      damage: 40,
      quote: 'Thud plasma cannon loaded.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'corcan',
      displayName: 'The Can (Heavy Assault)',
      faction: CncFaction.cortex,
      category: UnitCategory.infantry,
      cost: 800,
      buildTime: 9.0,
      maxHp: 1100,
      speed: 35,
      range: 160,
      damage: 85,
      quote: 'The Can armor locked.',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'corgol',
      displayName: 'Goliath (Assault Tank)',
      faction: CncFaction.cortex,
      category: UnitCategory.vehicle,
      cost: 1400,
      buildTime: 14.0,
      maxHp: 1600,
      speed: 38,
      range: 220,
      damage: 130,
      quote: 'Goliath super-heavy tank ready.',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'correap',
      displayName: 'Reaper (Battle Tank)',
      faction: CncFaction.cortex,
      category: UnitCategory.vehicle,
      cost: 850,
      buildTime: 8.0,
      maxHp: 900,
      speed: 60,
      range: 180,
      damage: 70,
      quote: 'Reaper ready for combat.',
      icon: Icons.shield,
    ),

    // --- LEGION (BAR) ---
    CncUnitDef(
      id: 'legcom',
      displayName: 'Legion Commander',
      faction: CncFaction.legion,
      category: UnitCategory.vehicle,
      cost: 1500,
      buildTime: 12.0,
      maxHp: 3100,
      speed: 42,
      range: 215,
      damage: 92,
      quote: 'Legion Commander operational.',
      icon: Icons.account_circle,
    ),
    CncUnitDef(
      id: 'legpaw',
      displayName: 'Paw (Raider Bot)',
      faction: CncFaction.legion,
      category: UnitCategory.infantry,
      cost: 125,
      buildTime: 3.0,
      maxHp: 185,
      speed: 88,
      range: 115,
      damage: 17,
      quote: 'Paw advancing swiftly.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'legstepper',
      displayName: 'Stepper (Scout Walker)',
      faction: CncFaction.legion,
      category: UnitCategory.infantry,
      cost: 220,
      buildTime: 4.0,
      maxHp: 260,
      speed: 75,
      range: 140,
      damage: 25,
      quote: 'Stepper walker scanning area.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'legstygian',
      displayName: 'Stygian (Assault Mech)',
      faction: CncFaction.legion,
      category: UnitCategory.infantry,
      cost: 550,
      buildTime: 6.0,
      maxHp: 650,
      speed: 55,
      range: 175,
      damage: 55,
      quote: 'Stygian plasma weapon ready.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'legminotaur',
      displayName: 'Minotaur (Heavy Mech)',
      faction: CncFaction.legion,
      category: UnitCategory.vehicle,
      cost: 1600,
      buildTime: 15.0,
      maxHp: 1800,
      speed: 36,
      range: 230,
      damage: 145,
      quote: 'Minotaur siege walker online.',
      icon: Icons.precision_manufacturing,
    ),
    CncUnitDef(
      id: 'legbombard',
      displayName: 'Bombard (Siege Mech)',
      faction: CncFaction.legion,
      category: UnitCategory.vehicle,
      cost: 1100,
      buildTime: 10.0,
      maxHp: 950,
      speed: 32,
      range: 270,
      damage: 110,
      quote: 'Bombard siege cannons loaded.',
      icon: Icons.shield,
    ),

    // --- USA ---
    CncUnitDef(
      id: 'AmericaVehicleCrusader',
      displayName: 'Crusader Tank',
      faction: CncFaction.usa,
      category: UnitCategory.vehicle,
      cost: 900,
      buildTime: 8.0,
      maxHp: 480,
      speed: 65,
      range: 180,
      damage: 65,
      quote: 'Crusader tank ready for action.',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'AmericaVehicleHumvee',
      displayName: 'Humvee',
      faction: CncFaction.usa,
      category: UnitCategory.vehicle,
      cost: 700,
      buildTime: 5.0,
      maxHp: 240,
      speed: 100,
      range: 150,
      damage: 30,
      quote: "Let's take her for a spin!",
      icon: Icons.directions_car,
    ),
    CncUnitDef(
      id: 'AmericaInfantryRanger',
      displayName: 'Ranger',
      faction: CncFaction.usa,
      category: UnitCategory.infantry,
      cost: 225,
      buildTime: 3.0,
      maxHp: 120,
      speed: 40,
      range: 120,
      damage: 15,
      quote: 'Ranger reporting for duty, sir.',
      icon: Icons.person,
    ),

    // --- CHINA ---
    CncUnitDef(
      id: 'ChinaTankBattlemaster',
      displayName: 'Battlemaster',
      faction: CncFaction.china,
      category: UnitCategory.vehicle,
      cost: 800,
      buildTime: 7.0,
      maxHp: 400,
      speed: 60,
      range: 170,
      damage: 55,
      quote: 'Serving the Republic!',
      icon: Icons.military_tech,
    ),
    CncUnitDef(
      id: 'ChinaTankOverlord',
      displayName: 'Overlord Tank',
      faction: CncFaction.china,
      category: UnitCategory.vehicle,
      cost: 2000,
      buildTime: 16.0,
      maxHp: 1100,
      speed: 40,
      range: 220,
      damage: 140,
      quote: 'This is the Overlord tank.',
      icon: Icons.shield,
    ),

    // --- GLA ---
    CncUnitDef(
      id: 'GLATankScorpion',
      displayName: 'Scorpion Tank',
      faction: CncFaction.gla,
      category: UnitCategory.vehicle,
      cost: 650,
      buildTime: 6.0,
      maxHp: 370,
      speed: 70,
      range: 160,
      damage: 50,
      quote: 'Scorpion ready to strike!',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'GLAVehicleTechnical',
      displayName: 'Technical',
      faction: CncFaction.gla,
      category: UnitCategory.vehicle,
      cost: 500,
      buildTime: 4.0,
      maxHp: 200,
      speed: 110,
      range: 130,
      damage: 28,
      quote: 'Need a ride?',
      icon: Icons.local_shipping,
    ),
    // --- CUSTOM BAKED UNITS & MECHS (USER ASSETS) ---
    CncUnitDef(
      id: 'mech_t1',
      displayName: 'Titan Walker T1',
      faction: CncFaction.armada,
      category: UnitCategory.vehicle,
      cost: 1200,
      buildTime: 10.0,
      maxHp: 1400,
      speed: 48,
      range: 220,
      damage: 95,
      quote: 'Titan Walker online. Heavy kinetic cannons primed.',
      icon: Icons.precision_manufacturing,
    ),
    CncUnitDef(
      id: 'mech_t1_usa',
      displayName: 'Titan Walker T1',
      faction: CncFaction.usa,
      category: UnitCategory.vehicle,
      cost: 1200,
      buildTime: 10.0,
      maxHp: 1400,
      speed: 48,
      range: 220,
      damage: 95,
      quote: 'Titan Walker standing by, Commander.',
      icon: Icons.precision_manufacturing,
    ),
    CncUnitDef(
      id: 'mech_t2',
      displayName: 'Siege Titan Walker T2',
      faction: CncFaction.armada,
      category: UnitCategory.vehicle,
      cost: 2000,
      buildTime: 15.0,
      maxHp: 2200,
      speed: 38,
      range: 280,
      damage: 180,
      quote: 'Siege Titan deployed. Dual seismic cannons ready.',
      icon: Icons.precision_manufacturing,
    ),
    CncUnitDef(
      id: 'mech_t2_cortex',
      displayName: 'Siege Titan Walker T2',
      faction: CncFaction.cortex,
      category: UnitCategory.vehicle,
      cost: 2000,
      buildTime: 15.0,
      maxHp: 2200,
      speed: 38,
      range: 280,
      damage: 180,
      quote: 'Cortex Siege Titan eliminating resistance.',
      icon: Icons.precision_manufacturing,
    ),
    CncUnitDef(
      id: 'mecha0',
      displayName: 'Cyber Mecha Strike',
      faction: CncFaction.armada,
      category: UnitCategory.vehicle,
      cost: 850,
      buildTime: 8.0,
      maxHp: 800,
      speed: 70,
      range: 180,
      damage: 60,
      quote: 'Cyber Mecha advancing on target.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'mecha0_usa',
      displayName: 'Cyber Mecha Strike',
      faction: CncFaction.usa,
      category: UnitCategory.vehicle,
      cost: 850,
      buildTime: 8.0,
      maxHp: 800,
      speed: 70,
      range: 180,
      damage: 60,
      quote: 'Cyber Mecha ready for orders.',
      icon: Icons.smart_toy,
    ),
    CncUnitDef(
      id: 'mecha5',
      displayName: 'Assault Quad Mecha',
      faction: CncFaction.cortex,
      category: UnitCategory.vehicle,
      cost: 1400,
      buildTime: 12.0,
      maxHp: 1600,
      speed: 52,
      range: 210,
      damage: 110,
      quote: 'Quad Mecha plasma array fully charged.',
      icon: Icons.pest_control,
    ),
    CncUnitDef(
      id: 'cyber_katana',
      displayName: 'Cyber Samurai Hero',
      faction: CncFaction.armada,
      category: UnitCategory.infantry,
      cost: 1000,
      buildTime: 9.0,
      maxHp: 1200,
      speed: 80,
      range: 90,
      damage: 150,
      quote: 'The blade thirsts for justice.',
      icon: Icons.sports_martial_arts,
    ),
    CncUnitDef(
      id: 'cyber_katana_usa',
      displayName: 'Cyber Samurai Hero',
      faction: CncFaction.usa,
      category: UnitCategory.infantry,
      cost: 1000,
      buildTime: 9.0,
      maxHp: 1200,
      speed: 80,
      range: 90,
      damage: 150,
      quote: 'Honor and plasma, Commander.',
      icon: Icons.sports_martial_arts,
    ),
    CncUnitDef(
      id: 'droid_korah',
      displayName: 'Battle Droid Korah',
      faction: CncFaction.armada,
      category: UnitCategory.infantry,
      cost: 450,
      buildTime: 5.0,
      maxHp: 450,
      speed: 75,
      range: 160,
      damage: 38,
      quote: 'Droid Korah unit active. Eliminating threats.',
      icon: Icons.android,
    ),
    CncUnitDef(
      id: 'droid_korah_usa',
      displayName: 'Battle Droid Korah',
      faction: CncFaction.usa,
      category: UnitCategory.infantry,
      cost: 450,
      buildTime: 5.0,
      maxHp: 450,
      speed: 75,
      range: 160,
      damage: 38,
      quote: 'Roger roger. Combat systems nominal.',
      icon: Icons.android,
    ),
    CncUnitDef(
      id: 'toon_trooper',
      displayName: 'Heavy Cyber Trooper',
      faction: CncFaction.armada,
      category: UnitCategory.infantry,
      cost: 350,
      buildTime: 4.0,
      maxHp: 340,
      speed: 55,
      range: 140,
      damage: 30,
      quote: 'Trooper locked and loaded!',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'toon_trooper_usa',
      displayName: 'Heavy Cyber Trooper',
      faction: CncFaction.usa,
      category: UnitCategory.infantry,
      cost: 350,
      buildTime: 4.0,
      maxHp: 340,
      speed: 55,
      range: 140,
      damage: 30,
      quote: 'Exo-suit ready, Sir!',
      icon: Icons.shield,
    ),
    CncUnitDef(
      id: 'space_ship',
      displayName: 'Orbital Dropship Gunship',
      faction: CncFaction.armada,
      category: UnitCategory.aircraft,
      cost: 1800,
      buildTime: 14.0,
      maxHp: 1500,
      speed: 95,
      range: 250,
      damage: 130,
      quote: 'Orbital gunship entering atmosphere.',
      icon: Icons.flight,
    ),
    CncUnitDef(
      id: 'space_ship_usa',
      displayName: 'Orbital Dropship Gunship',
      faction: CncFaction.usa,
      category: UnitCategory.aircraft,
      cost: 1800,
      buildTime: 14.0,
      maxHp: 1500,
      speed: 95,
      range: 250,
      damage: 130,
      quote: 'Air support on station.',
      icon: Icons.flight,
    ),
    CncUnitDef(
      id: 'robot_foreman',
      displayName: 'Robot Foreman Builder',
      faction: CncFaction.armada,
      category: UnitCategory.infantry,
      cost: 500,
      buildTime: 6.0,
      maxHp: 650,
      speed: 50,
      range: 100,
      damage: 15,
      quote: 'Foreman unit on the job.',
      icon: Icons.build,
    ),
    ...BarDatabase.units,
  ];
}

class LiveUnit {
  final int id;
  final CncUnitDef def;
  Offset position;
  Offset? targetPosition;
  int? attackTargetId;
  double heading;
  double turretHeading;
  double health;
  double cooldown;
  bool isEnemy;
  bool isSelected;

  LiveUnit({
    required this.id,
    required this.def,
    required this.position,
    this.targetPosition,
    this.attackTargetId,
    this.heading = 0.0,
    this.turretHeading = 0.0,
    required this.health,
    this.cooldown = 0.0,
    required this.isEnemy,
    this.isSelected = false,
  });
}

class LiveBuilding {
  final int id;
  final CncBuildingDef def;
  final Offset position;
  double health;
  bool isConstructed;
  double buildProgress; // 0..1
  String? unitProductionId;
  double unitProductionProgress; // 0..1
  bool isEnemy;

  LiveBuilding({
    required this.id,
    required this.def,
    required this.position,
    required this.health,
    this.isConstructed = true,
    this.buildProgress = 1.0,
    this.unitProductionId,
    this.unitProductionProgress = 0.0,
    required this.isEnemy,
  });

  Rect get bounds => Rect.fromCenter(center: position, width: def.footprint.width, height: def.footprint.height);
}

class SupplyTruck {
  Offset position;
  final Offset supplyDockPos;
  final Offset supplyCenterPos;
  bool returning;
  double timer;
  double heading;

  SupplyTruck({
    required this.position,
    required this.supplyDockPos,
    required this.supplyCenterPos,
    this.returning = false,
    this.timer = 0.0,
    this.heading = 0.0,
  });
}

class CncGameState {
  CncFaction playerFaction = CncFaction.usa;
  int credits = 10000;
  int techLevel = 1;
  int generalsXp = 450;
  int generalsRank = 1;
  int generalPoints = 1;

  final List<LiveUnit> units = [];
  final List<LiveBuilding> buildings = [];
  final List<SupplyTruck> supplyTrucks = [];
  final Offset supplyDock = const Offset(880, 240);
  int supplyCratesRemaining = 60;

  // AFK Butler State
  double afkTimer = 0.0;
  bool autoCommanderActive = false;
  double _butlerTickTimer = 0.0;

  // AI entity snapshots from Rust telemetry ring
  List<AiEntitySnapshotDart> aiSnapshots = [];
  
  // Current 3D camera altitude from telemetry
  double cameraAltitude = 100.0;

  // Active production queues
  final List<String> buildQueue = [];
  CncBuildingDef? pendingPlacementBuilding;

  // EVA announcements
  final List<String> evaMessages = [
    'Welcome back, General. Battlefield telemetry synced.',
    'Command Center operational. Construct a Power Plant to power defense grid.',
  ];

  int _nextId = 100;
  double enemyWaveTimer = 0.0;

  CncGameState({this.playerFaction = CncFaction.usa}) {
    initStartingBase();
  }

  void addEvaMessage(String msg) {
    evaMessages.insert(0, msg);
    if (evaMessages.length > 25) evaMessages.removeLast();
  }

  int get powerProduced => buildings.where((b) => !b.isEnemy && b.isConstructed).fold(0, (sum, b) => sum + b.def.powerProduced);
  int get powerConsumed => buildings.where((b) => !b.isEnemy && b.isConstructed).fold(0, (sum, b) => sum + b.def.powerConsumed);
  bool get isLowPower => powerConsumed > powerProduced;

  void initStartingBase() {
    units.clear();
    buildings.clear();
    supplyTrucks.clear();

    // 1. Player Command Center / Core
    final mainBldgDef = CncDatabase.buildings.firstWhere(
      (b) => b.faction == playerFaction && (b.id.contains('Command') || b.id.contains('com_bldg') || b.id.contains('Center')),
      orElse: () => CncDatabase.buildings.firstWhere((b) => b.faction == playerFaction),
    );

    buildings.add(
      LiveBuilding(
        id: _nextId++,
        def: mainBldgDef,
        position: const Offset(220, 360),
        health: mainBldgDef.maxHp,
        isEnemy: false,
      ),
    );

    // 2. Starting Power / Extraction / Factory
    final powerDef = CncDatabase.buildings.firstWhere(
      (b) => b.faction == playerFaction && (b.id.contains('Power') || b.id.contains('solar')),
      orElse: () => mainBldgDef,
    );
    final supplyDef = CncDatabase.buildings.firstWhere(
      (b) => b.faction == playerFaction && (b.id.contains('Supply') || b.id.contains('mex')),
      orElse: () => mainBldgDef,
    );
    final factoryDef = CncDatabase.buildings.firstWhere(
      (b) => b.faction == playerFaction && (b.id.contains('WarFactory') || b.id.contains('lab') || b.id.contains('vp') || b.id.contains('bay') || b.id.contains('Dealer')),
      orElse: () => mainBldgDef,
    );

    buildings.add(LiveBuilding(id: _nextId++, def: powerDef, position: const Offset(360, 260), health: powerDef.maxHp, isEnemy: false));
    buildings.add(LiveBuilding(id: _nextId++, def: supplyDef, position: const Offset(490, 300), health: supplyDef.maxHp, isEnemy: false));
    buildings.add(LiveBuilding(id: _nextId++, def: factoryDef, position: const Offset(380, 420), health: factoryDef.maxHp, isEnemy: false));

    // 3. Starting Supply Harvester / Truck
    supplyTrucks.add(
      SupplyTruck(
        position: const Offset(490, 300),
        supplyDockPos: supplyDock,
        supplyCenterPos: const Offset(490, 300),
      ),
    );

    // 4. Starting Units (Titan Walker T1, Cyber Mecha, Droid Korah, Cyber Samurai)
    final mechDef = CncDatabase.units.firstWhere((u) => u.id == 'mech_t1' || u.id == 'mech_t1_usa', orElse: () => CncDatabase.units.first);
    final mecha0Def = CncDatabase.units.firstWhere((u) => u.id == 'mecha0' || u.id == 'mecha0_usa', orElse: () => CncDatabase.units.first);
    final droidDef = CncDatabase.units.firstWhere((u) => u.id == 'droid_korah' || u.id == 'droid_korah_usa', orElse: () => CncDatabase.units.first);
    final heroDef = CncDatabase.units.firstWhere((u) => u.id == 'cyber_katana' || u.id == 'cyber_katana_usa', orElse: () => CncDatabase.units.first);

    units.add(LiveUnit(id: _nextId++, def: mechDef, position: const Offset(460, 460), health: mechDef.maxHp, isEnemy: false));
    units.add(LiveUnit(id: _nextId++, def: mecha0Def, position: const Offset(520, 500), health: mecha0Def.maxHp, isEnemy: false));
    units.add(LiveUnit(id: _nextId++, def: droidDef, position: const Offset(410, 490), health: droidDef.maxHp, isEnemy: false));
    units.add(LiveUnit(id: _nextId++, def: heroDef, position: const Offset(490, 530), health: heroDef.maxHp, isEnemy: false));

    // 5. Hostile Enemy Camp with Siege Titan & Assault Quad
    final enemyTitanDef = CncDatabase.units.firstWhere((u) => u.id == 'mech_t2' || u.id == 'mech_t2_cortex', orElse: () => CncDatabase.units.first);
    final enemyQuadDef = CncDatabase.units.firstWhere((u) => u.id == 'mecha5', orElse: () => CncDatabase.units.first);
    units.add(LiveUnit(id: _nextId++, def: enemyTitanDef, position: const Offset(1050, 380), health: enemyTitanDef.maxHp, heading: math.pi, turretHeading: math.pi, isEnemy: true));
    units.add(LiveUnit(id: _nextId++, def: enemyQuadDef, position: const Offset(1100, 470), health: enemyQuadDef.maxHp, heading: math.pi, turretHeading: math.pi, isEnemy: true));
  }

  // --- PLANETARY GLOBE UPGRADES ---
  bool ionStrikeAvailable = true;
  bool radarUplinkActive = false;
  bool titanOverdriveActive = false;

  void orbitalIonStrike(Offset target) {
    if (credits >= 2000 && ionStrikeAvailable) {
      credits -= 2000;
      addEvaMessage('[EVA] Orbital Ion Cannon firing! Particle beam descending on globe coordinate.');
      for (final u in units.where((u) => u.isEnemy)) {
        if ((u.position - target).distance <= 180) {
          u.health = math.max(0, u.health - 700);
        }
      }
    } else {
      addEvaMessage('[ALERT] Insufficient credits for Orbital Ion Strike (\$2,000 required).');
    }
  }

  void globalRadarUplink() {
    if (credits >= 1500) {
      credits -= 1500;
      radarUplinkActive = true;
      addEvaMessage('[EVA] Global Satellite Uplink established. Planetary fog of war cleared.');
    } else {
      addEvaMessage('[ALERT] Insufficient credits for Satellite Uplink (\$1,500 required).');
    }
  }

  void naniteGridOvercharge() {
    if (credits >= 1800) {
      credits -= 1800;
      for (final u in units.where((u) => !u.isEnemy)) {
        u.health = u.def.maxHp;
      }
      for (final b in buildings.where((b) => !b.isEnemy)) {
        b.health = b.def.maxHp;
      }
      addEvaMessage('[EVA] Nanite shield overcharge active! Planetary battle grid 100% repaired.');
    } else {
      addEvaMessage('[ALERT] Insufficient credits for Nanite Overcharge (\$1,800 required).');
    }
  }

  void geothermalTap() {
    if (credits >= 2000) {
      credits -= 2000;
      addEvaMessage('[EVA] Planetary Core Geothermal Tap online. +150 MW sustained energy.');
    } else {
      addEvaMessage('[ALERT] Insufficient credits for Geothermal Tap (\$2,000 required).');
    }
  }

  void titanOverdrive() {
    if (credits >= 2200) {
      credits -= 2200;
      titanOverdriveActive = true;
      for (final u in units.where((u) => !u.isEnemy)) {
        u.health = math.min(u.def.maxHp * 1.5, u.health + 500);
      }
      addEvaMessage('[EVA] Titan Mecha Overdrive engaged! Weapon reactors operating at 150% capacity.');
    } else {
      addEvaMessage('[ALERT] Insufficient credits for Titan Overdrive (\$2,200 required).');
    }
  }

  void tick(double dt) {
    afkTimer += dt;
    if (afkTimer > 10.0 && !autoCommanderActive) {
      autoCommanderActive = true;
      addEvaMessage('[EVA] Commander has been AFK. Auto-Commander engaging base management protocol.');
    }

    if (autoCommanderActive) {
      _butlerTickTimer += dt;
      if (_butlerTickTimer > 5.0) {
        _butlerTickTimer = 0.0;
        
        // Butler Logic 1: Boost Economy
        if (credits >= 1000 && supplyTrucks.length < 5) {
          // Find if we have a War Factory to build a supply truck
          final hasWarFactory = buildings.any((b) => !b.isEnemy && b.isConstructed && b.def.id.contains('WarFactory'));
          if (hasWarFactory) {
            // Queue a supply truck (or vehicle equivalent) - for simplicity we just spawn it in this mockup
            credits -= 1000;
            supplyTrucks.add(
              SupplyTruck(
                position: const Offset(380, 420), // War Factory pos
                supplyDockPos: supplyDock,
                supplyCenterPos: const Offset(490, 300),
              ),
            );
            addEvaMessage('[AUTO-COMMANDER] Queued Supply Gatherer to boost economy.');
          }
        }
        
        // Butler Logic 2: Base Defenses
        if (credits >= 3000) {
          final defenseDef = CncDatabase.buildings.firstWhere((b) => b.id == 'AmericaPatriotBattery');
          credits -= defenseDef.cost;
          buildings.add(LiveBuilding(
            id: _nextId++,
            def: defenseDef,
            position: Offset(400 + (math.Random().nextDouble() * 200 - 100), 200 + (math.Random().nextDouble() * 200 - 100)),
            health: defenseDef.maxHp,
            isConstructed: true,
            isEnemy: false,
          ));
          addEvaMessage('[AUTO-COMMANDER] Constructed Patriot Battery to fortify perimeter.');
        }

        // Butler Logic 3: Army Production
        if (credits >= 4000) {
           final crusaderDef = CncDatabase.units.firstWhere((u) => u.id == 'AmericaVehicleCrusader');
           queueUnit(crusaderDef);
           addEvaMessage('[AUTO-COMMANDER] Queued Crusader Tank for offensive operations.');
        }
      }
    }

    // 1. Process Supply Trucks (Economy)
    for (final truck in supplyTrucks) {
      final dest = truck.returning ? truck.supplyCenterPos : truck.supplyDockPos;
      final delta = dest - truck.position;
      final dist = delta.distance;

      if (dist > 8.0) {
        truck.heading = math.atan2(delta.dy, delta.dx);
        final step = math.min(dist, 75.0 * dt);
        truck.position += Offset(math.cos(truck.heading) * step, math.sin(truck.heading) * step);
      } else {
        truck.timer += dt;
        if (truck.timer >= 2.0) {
          truck.timer = 0.0;
          truck.returning = !truck.returning;
          if (!truck.returning) {
            // Deposited crates!
            credits += 300;
            generalsXp += 25;
            addEvaMessage('[SUPPLY] Supply truck deposited 1 crate (+\$300 Credits).');
          }
        }
      }
    }

    // 2. Process Building Construction & Unit Production
    for (final b in buildings) {
      if (!b.isConstructed) {
        b.buildProgress += dt / b.def.buildTime;
        if (b.buildProgress >= 1.0) {
          b.buildProgress = 1.0;
          b.isConstructed = true;
          addEvaMessage('[EVA] ${b.def.displayName} construction complete.');
        }
      }

      if (b.unitProductionId != null) {
        final uDef = CncDatabase.units.firstWhere((u) => u.id == b.unitProductionId);
        final rate = isLowPower ? 0.5 : 1.0;
        b.unitProductionProgress += (dt * rate) / uDef.buildTime;

        if (b.unitProductionProgress >= 1.0) {
          units.add(
            LiveUnit(
              id: _nextId++,
              def: uDef,
              position: b.position + const Offset(0, 70),
              targetPosition: b.position + const Offset(120, 80),
              health: uDef.maxHp,
              isEnemy: false,
            ),
          );
          addEvaMessage('[EVA] ${uDef.displayName} ready. "${uDef.quote}"');
          b.unitProductionId = null;
          b.unitProductionProgress = 0.0;
        }
      }
    }

    // 3. Process Live Units (Locomotion & Combat)
    for (final u in units) {
      if (u.health <= 0) continue;
      if (u.cooldown > 0.0) u.cooldown = math.max(0.0, u.cooldown - dt);

      // Movement
      if (u.targetPosition != null) {
        final delta = u.targetPosition! - u.position;
        final dist = delta.distance;
        if (dist > 4.0) {
          u.heading = math.atan2(delta.dy, delta.dx);
          final step = math.min(dist, u.def.speed * dt);
          u.position += Offset(math.cos(u.heading) * step, math.sin(u.heading) * step);
        } else {
          u.targetPosition = null;
        }
      }

      // Attack
      LiveUnit? target;
      if (u.attackTargetId != null) {
        target = units.cast<LiveUnit?>().firstWhere((t) => t != null && t.id == u.attackTargetId && t.health > 0, orElse: () => null);
        if (target == null) u.attackTargetId = null;
      }

      // Auto-target closest enemy in range
      if (target == null) {
        double closestDist = u.def.range;
        for (final other in units) {
          if (other.isEnemy != u.isEnemy && other.health > 0) {
            final d = (other.position - u.position).distance;
            if (d <= closestDist) {
              closestDist = d;
              target = other;
            }
          }
        }
      }

      if (target != null) {
        final delta = target.position - u.position;
        u.turretHeading = math.atan2(delta.dy, delta.dx);
        if (delta.distance <= u.def.range) {
          if (u.cooldown <= 0.0) {
            u.cooldown = 1.6;
            target.health = math.max(0.0, target.health - u.def.damage);
            if (target.health <= 0.0) {
              addEvaMessage('[COMBAT] ${target.def.displayName} destroyed!');
            }
          }
        } else if (u.targetPosition == null) {
          u.targetPosition = target.position;
        }
      }
    }

    // Clean dead units
    units.removeWhere((u) => u.health <= 0);

    // 4. Enemy Reinforcement Waves
    enemyWaveTimer += dt;
    if (enemyWaveTimer >= 22.0) {
      enemyWaveTimer = 0.0;
      final scorp = CncDatabase.units.firstWhere((u) => u.id == 'GLATankScorpion');
      units.add(LiveUnit(id: _nextId++, def: scorp, position: Offset(1150, 300.0 + math.Random().nextDouble() * 200), health: scorp.maxHp, heading: math.pi, turretHeading: math.pi, isEnemy: true));
      addEvaMessage('[WARNING] General! Hostile GLA reinforcements detected on eastern sector.');
    }
  }

  // User Actions
  void upgradeTechLevel() {
    int cost = techLevel == 1 ? 2000 : 5000;
    if (techLevel < 3 && credits >= cost) {
      credits -= cost;
      techLevel++;
      addEvaMessage('[UPGRADE] Commander upgraded to Tech Level $techLevel!');
    } else {
      addEvaMessage('[ALERT] Insufficient funds for Tech Upgrade (\$$cost required).');
    }
  }

  void startBuilding(CncBuildingDef def) {
    resetAfk();
    if (credits >= def.cost) {
      pendingPlacementBuilding = def;
      addEvaMessage('[CONSTRUCTION] Select placement zone for ${def.displayName}.');
    } else {
      addEvaMessage('[ALERT] Insufficient funds for ${def.displayName} (\$${def.cost} required).');
    }
  }

  void placeBuildingAt(Offset pos) {
    resetAfk();
    if (pendingPlacementBuilding == null) return;
    final def = pendingPlacementBuilding!;
    credits -= def.cost;
    buildings.add(
      LiveBuilding(
        id: _nextId++,
        def: def,
        position: pos,
        health: def.maxHp,
        isConstructed: false,
        buildProgress: 0.0,
        isEnemy: false,
      ),
    );
    addEvaMessage('[CONSTRUCTION] ${def.displayName} foundation laid. "${def.quote}"');
    pendingPlacementBuilding = null;
  }

  void cancelPlacement() {
    pendingPlacementBuilding = null;
  }

  void resetAfk() {
    afkTimer = 0.0;
    if (autoCommanderActive) {
      autoCommanderActive = false;
      addEvaMessage('[EVA] Commander has returned. Auto-Commander disabled.');
    }
  }

  void queueUnit(CncUnitDef def) {
    resetAfk();
    if (credits < def.cost) {
      addEvaMessage('[ALERT] Insufficient funds for ${def.displayName} (\$${def.cost} required).');
      return;
    }

    // Find factory capable of building this unit
    LiveBuilding? factory;
    for (final b in buildings) {
      if (!b.isEnemy && b.isConstructed && b.unitProductionId == null) {
        final bId = b.def.id.toLowerCase();
        if (def.category == UnitCategory.vehicle && 
            (bId.contains('warfactory') || bId.contains('vp') || bId.contains('bay') || bId.contains('dealer') || bId.contains('plant') || bId.contains('com_bldg') || bId.contains('command'))) {
          factory = b;
          break;
        } else if (def.category == UnitCategory.infantry && 
            (bId.contains('barracks') || bId.contains('lab') || bId.contains('foundry') || bId.contains('com_bldg') || bId.contains('command'))) {
          factory = b;
          break;
        } else if (def.category == UnitCategory.aircraft &&
            (bId.contains('air') || bId.contains('warfactory') || bId.contains('vp') || bId.contains('bay') || bId.contains('com_bldg') || bId.contains('command'))) {
          factory = b;
          break;
        }
      }
    }

    if (factory != null) {
      credits -= def.cost;
      factory.unitProductionId = def.id;
      factory.unitProductionProgress = 0.0;
      addEvaMessage('[PRODUCTION] ${def.displayName} queued in ${factory.def.displayName}.');
    } else {
      addEvaMessage('[EVA] No available production facility ready for ${def.displayName}.');
    }
  }
}
