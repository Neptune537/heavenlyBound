import 'package:flutter/material.dart';

/// Type of tactical card played during Seraphim combat encounters.
enum TacticalCardType {
  attack,
  defense,
  control,
  ultimate,
  counter,
}

/// A tactical combat card representing elemental Titan invocations or Seraph countermeasures.
class TacticalCard {
  final String id;
  final String name;
  final String titanSource; // Mythological figure (Gaia, Oceanus, Prometheus, Astraeus)
  final String popCultureTitan; // Pop-culture counterpart (Lithos, Hydros, Pyros, Stratos)
  final String elementalHouse; // House of Terra, Tide, Flame, Gale
  final TacticalCardType cardType;
  final int energyCost; // Command Points (CP) / Energy
  final int damage;
  final int shield;
  final double cooldownSeconds;
  final String description;
  final String quote;
  final String liturgicalFormula;
  final Color elementalColor;
  final IconData icon;

  const TacticalCard({
    required this.id,
    required this.name,
    required this.titanSource,
    required this.popCultureTitan,
    required this.elementalHouse,
    required this.cardType,
    required this.energyCost,
    this.damage = 0,
    this.shield = 0,
    this.cooldownSeconds = 5.0,
    required this.description,
    required this.quote,
    required this.liturgicalFormula,
    required this.elementalColor,
    required this.icon,
  });
}

/// Detailed Boss Stats and Combat Profile for Primordial Elemental Titans.
class TitanBossStats {
  final String titanId;
  final String mythologicalName;
  final String popCultureName;
  final String elementalHouse;
  final int threatRating; // 1 - 10
  final int maxHp;
  final int damage;
  final double attackRange;
  final double speed;
  final int armorRating;
  final double elementalResistance; // 0.0 - 1.0 (e.g. 0.60 = 60% resist)
  final String elementalVulnerability;
  final String habitatName;
  final double latitude;
  final double longitude;
  final double altitudeMeters;
  final String defenseProtocol;
  final String phase1Name;
  final String phase1Behavior;
  final String phase2Name;
  final String phase2Overdrive;
  final List<TacticalCard> tacticalDeck;

  const TitanBossStats({
    required this.titanId,
    required this.mythologicalName,
    required this.popCultureName,
    required this.elementalHouse,
    required this.threatRating,
    required this.maxHp,
    required this.damage,
    required this.attackRange,
    required this.speed,
    required this.armorRating,
    required this.elementalResistance,
    required this.elementalVulnerability,
    required this.habitatName,
    required this.latitude,
    required this.longitude,
    required this.altitudeMeters,
    required this.defenseProtocol,
    required this.phase1Name,
    required this.phase1Behavior,
    required this.phase2Name,
    required this.phase2Overdrive,
    required this.tacticalDeck,
  });
}

/// Canonical registry of Primordial Titans, their habitats, boss stats, and combat card decks.
class TitanTacticalRegistry {
  // ---------------------------------------------------------------------------
  // 1. EARTH TITAN: GAIA / LITHOS (HOUSE OF TERRA)
  // ---------------------------------------------------------------------------
  static const TacticalCard cardGaiaTectonicWard = TacticalCard(
    id: 'CARD-TERRA-01',
    name: 'Gaia Tectonic Ward',
    titanSource: 'Gaia (Gaea)',
    popCultureTitan: 'Lithos, the Rock Titan',
    elementalHouse: 'House of Terra',
    cardType: TacticalCardType.defense,
    energyCost: 3,
    shield: 1400,
    cooldownSeconds: 8.0,
    description: 'Manifests a granite tectonic bulwark absorbing 1,400 damage and reflecting 35% kinetic energy as seismic waves.',
    quote: '"The bedrock never kneels to the sky."',
    liturgicalFormula: 'Fundamentum Terrae Invoco — In fracture we stand unshaken.',
    elementalColor: Color(0xFFFFC107),
    icon: Icons.landscape,
  );

  static const TacticalCard cardLithosSeismicRupture = TacticalCard(
    id: 'CARD-TERRA-02',
    name: 'Lithos Seismic Rupture',
    titanSource: 'Gaia (Gaea)',
    popCultureTitan: 'Lithos, the Rock Titan',
    elementalHouse: 'House of Terra',
    cardType: TacticalCardType.attack,
    energyCost: 4,
    damage: 980,
    cooldownSeconds: 6.5,
    description: 'Slams the earth to splinter continental crust, dealing 980 Earth damage and staggering heavy colossi for 2.5s.',
    quote: '"Feel the crushing weight of five billion years."',
    liturgicalFormula: 'Tremor Fractura — Rupture the foundations of the unascended.',
    elementalColor: Color(0xFFFFB300),
    icon: Icons.broken_image,
  );

  static final TitanBossStats titanEarthGaia = TitanBossStats(
    titanId: 'BOSS-TITAN-GAIA',
    mythologicalName: 'Gaia (Gaea) — Primordial Earth Mother',
    popCultureName: 'Lithos, the Rock Titan',
    elementalHouse: 'House of Terra',
    threatRating: 10,
    maxHp: 18000,
    damage: 95,
    attackRange: 190.0,
    speed: 28.0,
    armorRating: 850,
    elementalResistance: 0.65, // 65% resistance to physical & ballistic
    elementalVulnerability: 'House of Gale (Vortex erosion & hypersonic shear)',
    habitatName: 'Olympus Tectonic Crag & Crystalline Fault',
    latitude: 38.0,
    longitude: 22.5,
    altitudeMeters: 2917.0,
    defenseProtocol: 'Continental Mantle Shockwave // Subterranean Ore Shielding',
    phase1Name: 'Territorial Bastion',
    phase1Behavior: 'Anchors to tectonic fault lines, deploying granite spires and absorbing incoming kinetic fire.',
    phase2Name: 'Tectonic Cataclysm Overdrive (HP < 40%)',
    phase2Overdrive: 'Enters Magma Core Awakening: triples seismic slam radius and radiates persistent subterranean tremors.',
    tacticalDeck: [cardGaiaTectonicWard, cardLithosSeismicRupture],
  );

  // ---------------------------------------------------------------------------
  // 2. WATER TITAN: OCEANUS & TETHYS / HYDROS (HOUSE OF TIDE)
  // ---------------------------------------------------------------------------
  static const TacticalCard cardOceanusGlacialAegis = TacticalCard(
    id: 'CARD-TIDE-01',
    name: 'Oceanus Glacial Aegis',
    titanSource: 'Oceanus & Tethys',
    popCultureTitan: 'Hydros, the Water Titan',
    elementalHouse: 'House of Tide',
    cardType: TacticalCardType.defense,
    energyCost: 3,
    shield: 1250,
    cooldownSeconds: 7.0,
    description: 'Envelops the chassis in a swirling hydrostatic cryo-barrier that slows attackers by 45%.',
    quote: '"All rivers run to me, yet I am never filled."',
    liturgicalFormula: 'Circumfluus Abyssi — Let the primordial currents envelop the soul.',
    elementalColor: Color(0xFF00E5FF),
    icon: Icons.shield,
  );

  static const TacticalCard cardHydrosAbyssalMaelstrom = TacticalCard(
    id: 'CARD-TIDE-02',
    name: 'Hydros Abyssal Maelstrom',
    titanSource: 'Oceanus & Tethys',
    popCultureTitan: 'Hydros, the Water Titan',
    elementalHouse: 'House of Tide',
    cardType: TacticalCardType.ultimate,
    energyCost: 5,
    damage: 1350,
    cooldownSeconds: 12.0,
    description: 'Summons a roaring high-pressure pelagic vortex dealing 1,350 Tide damage and draining enemy thruster energy.',
    quote: '"Drown in the cold silence of the world-encircling stream."',
    liturgicalFormula: 'Vortex Profundis — From the abyss we rise, into the depths you plunge.',
    elementalColor: Color(0xFF00B0FF),
    icon: Icons.water_drop,
  );

  static final TitanBossStats titanWaterOceanus = TitanBossStats(
    titanId: 'BOSS-TITAN-OCEANUS',
    mythologicalName: 'Oceanus & Tethys — Circumterrestrial World River & Freshwaters',
    popCultureName: 'Hydros, the Water Titan',
    elementalHouse: 'House of Tide',
    threatRating: 10,
    maxHp: 15500,
    damage: 80,
    attackRange: 210.0,
    speed: 32.0,
    armorRating: 720,
    elementalResistance: 0.60, // 60% resistance to fire & plasma
    elementalVulnerability: 'House of Storm (Superconductive electrical cascades)',
    habitatName: 'Mariana Abyssal Trench & Pelagic Core',
    latitude: 11.35,
    longitude: 142.2,
    altitudeMeters: -10984.0,
    defenseProtocol: 'Hydrostatic Cryo-Aegis // Triton Diplomatic Sanctuary',
    phase1Name: 'Pelagic Sanctuary Defense',
    phase1Behavior: 'Submerges within high-pressure hydro-currents, unleashing freezing tidal pulses and hydro-cannons.',
    phase2Name: 'Circumterrestrial Deluge Overdrive (HP < 40%)',
    phase2Overdrive: 'Unleashes oceanic planetary flash floods, creating freezing vortex rings that extinguish all plasma thrust.',
    tacticalDeck: [cardOceanusGlacialAegis, cardHydrosAbyssalMaelstrom],
  );

  // ---------------------------------------------------------------------------
  // 3. FIRE TITAN: PROMETHEUS & HEPHAESTUS / PYROS (HOUSE OF FLAME)
  // ---------------------------------------------------------------------------
  static const TacticalCard cardPrometheanOverclock = TacticalCard(
    id: 'CARD-FLAME-01',
    name: 'Promethean Celestial Overclock',
    titanSource: 'Prometheus',
    popCultureTitan: 'Pyros, the Fire Titan',
    elementalHouse: 'House of Flame',
    cardType: TacticalCardType.ultimate,
    energyCost: 4,
    damage: 1550,
    cooldownSeconds: 9.0,
    description: 'Channels stolen celestial flame through plasma lances, dealing 1,550 Fire damage and igniting battlefield terrain.',
    quote: '"I brought you fire; now burn the stars."',
    liturgicalFormula: 'Ignis Aetherius — What was stolen from heaven shall liberate the earth.',
    elementalColor: Color(0xFFFF5722),
    icon: Icons.local_fire_department,
  );

  static const TacticalCard cardPyrosMagmaFurnace = TacticalCard(
    id: 'CARD-FLAME-02',
    name: 'Pyros Magma Furnace',
    titanSource: 'Hephaestus',
    popCultureTitan: 'Pyros, the Fire Titan',
    elementalHouse: 'House of Flame',
    cardType: TacticalCardType.attack,
    energyCost: 3,
    damage: 880,
    cooldownSeconds: 5.5,
    description: 'Erupts superheated volcanic slag in a 45-degree forward cone, melting 200 armor over 4 seconds.',
    quote: '"Forged in the belly of Etna, quenched in righteous rage."',
    liturgicalFormula: 'Fornax Vulcanica — By anvil and embers, iron turns to liquid sun.',
    elementalColor: Color(0xFFFF3D00),
    icon: Icons.whatshot,
  );

  static final TitanBossStats titanFirePrometheus = TitanBossStats(
    titanId: 'BOSS-TITAN-PROMETHEUS',
    mythologicalName: 'Prometheus & Hephaestus — Stealer of Celestial Flame & Forge',
    popCultureName: 'Pyros, the Fire Titan',
    elementalHouse: 'House of Flame',
    threatRating: 10,
    maxHp: 14000,
    damage: 115,
    attackRange: 220.0,
    speed: 36.0,
    armorRating: 680,
    elementalResistance: 0.70, // 70% resistance to heat & thermal
    elementalVulnerability: 'House of Tide (Cryogenic quenching & hydrostatic shock)',
    habitatName: 'Mount Etna Caldera Forge & Sub-crustal Smelters',
    latitude: 37.75,
    longitude: 15.0,
    altitudeMeters: 3357.0,
    defenseProtocol: 'Thermal Overdrive Eruption // Plasma Lance Field Denial',
    phase1Name: 'Volcanic Forge Warden',
    phase1Behavior: 'Patrols the molten slag pools, raining incandescent mortar shells and charging with plasma thrust.',
    phase2Name: 'Solar Flare Overdrive (HP < 40%)',
    phase2Overdrive: 'Enters Supernova Overheat: triples weapon fire rate and leaves burning plasma footprints across the map.',
    tacticalDeck: [cardPrometheanOverclock, cardPyrosMagmaFurnace],
  );

  // ---------------------------------------------------------------------------
  // 4. WIND TITAN: ASTRAEUS & AEOLUS / STRATOS (HOUSE OF GALE)
  // ---------------------------------------------------------------------------
  static const TacticalCard cardAstraeusAnemoiGale = TacticalCard(
    id: 'CARD-GALE-01',
    name: 'Astraeus Anemoi Gale',
    titanSource: 'Astraeus & The Anemoi',
    popCultureTitan: 'Stratos, the Wind Titan',
    elementalHouse: 'House of Gale',
    cardType: TacticalCardType.attack,
    energyCost: 3,
    damage: 820,
    cooldownSeconds: 5.0,
    description: 'Unleashes the four directional winds (Boreas, Zephyrus, Notus, Eurus) dealing 820 Gale damage and 50m knockback.',
    quote: '"The sky has four cardinal wrathful voices."',
    liturgicalFormula: 'Quadrivium Ventorum — Boreas, Zephyrus, Notus, Eurus, strike as one.',
    elementalColor: Color(0xFFFFEE58),
    icon: Icons.air,
  );

  static const TacticalCard cardStratosVortexRailgun = TacticalCard(
    id: 'CARD-GALE-02',
    name: 'Stratos Stratospheric Railgun',
    titanSource: 'Aeolus',
    popCultureTitan: 'Stratos, the Wind Titan',
    elementalHouse: 'House of Gale',
    cardType: TacticalCardType.ultimate,
    energyCost: 4,
    damage: 1420,
    cooldownSeconds: 8.5,
    description: 'Fires an ultra-dense Mach-8 atmospheric kinetic slug with vacuum vortex stabilization, piercing all shields.',
    quote: '"You cannot outfly the air you breathe."',
    liturgicalFormula: 'Acceleratio Mach Octo — Void precedes the impact.',
    elementalColor: Color(0xFFFFF176),
    icon: Icons.flash_on,
  );

  static final TitanBossStats titanWindAstraeus = TitanBossStats(
    titanId: 'BOSS-TITAN-ASTRAEUS',
    mythologicalName: 'Astraeus & Aeolus with The Anemoi (Boreas, Zephyrus, Notus, Eurus)',
    popCultureName: 'Stratos, the Wind Titan',
    elementalHouse: 'House of Gale',
    threatRating: 10,
    maxHp: 12500,
    damage: 105,
    attackRange: 240.0,
    speed: 48.0,
    armorRating: 580,
    elementalResistance: 0.65, // 65% resistance to wind & shockwaves
    elementalVulnerability: 'House of Terra (Seismic grounding & gravity anchors)',
    habitatName: 'Aeolian Stratospheric Apex & Jetstream Vault',
    latitude: 38.5,
    longitude: 14.9,
    altitudeMeters: 25000.0, // Stratospheric jetstream
    defenseProtocol: 'Hypersonic Vortex Wall // Atmospheric Ionospheric Railgun',
    phase1Name: 'Jetstream Air-Dominance',
    phase1Behavior: 'Circles in high-altitude hypersonic loops, strafing with gale railguns and evading ground lock-on.',
    phase2Name: 'Cyclone Overdrive (HP < 40%)',
    phase2Overdrive: 'Spawns twin Category-5 tornadoes that pull players and projectile fire toward its eye.',
    tacticalDeck: [cardAstraeusAnemoiGale, cardStratosVortexRailgun],
  );

  // ---------------------------------------------------------------------------
  // CONVENIENCE ACCESSORS
  // ---------------------------------------------------------------------------
  /// All 4 Primordial Titans
  static final List<TitanBossStats> allTitans = [
    titanEarthGaia,
    titanWaterOceanus,
    titanFirePrometheus,
    titanWindAstraeus,
  ];

  /// All 8 signature Tactical Combat Cards
  static final List<TacticalCard> allTitanCards = [
    cardGaiaTectonicWard,
    cardLithosSeismicRupture,
    cardOceanusGlacialAegis,
    cardHydrosAbyssalMaelstrom,
    cardPrometheanOverclock,
    cardPyrosMagmaFurnace,
    cardAstraeusAnemoiGale,
    cardStratosVortexRailgun,
  ];

  static TitanBossStats? getBossStats(String titanId) {
    for (final t in allTitans) {
      if (t.titanId == titanId) return t;
    }
    return null;
  }

  static List<TacticalCard> getCardsForHouse(String house) {
    return allTitanCards.where((c) => c.elementalHouse == house).toList();
  }
}
