// Game State Simulation Engine for Command & Conquer: Fluoridian Core
import { 
  CncFaction, 
  LiveUnit, 
  LiveBuilding, 
  Projectile, 
  VisualFx, 
  MetalResourceSpot, 
  BuildingDefinition, 
  UnitDefinition,
  GeneralPower
} from '../types/game';
import { CNC_BUILDINGS, CNC_UNITS } from './cncDatabase';
import { soundManager } from './sound';

export interface GameSettings {
  playerFaction: CncFaction;
  startingCredits: number;
  aiDifficulty: 'normal' | 'hard' | 'brutal';
  mapName: string;
}

export type PlayerPresenceMode = 'vehicle' | 'foot' | 'garrison';

export interface FootCommander {
  x: number;
  y: number;
  health: number;
  maxHealth: number;
  speed: number;
  heading: number;
  weapon: 'plasma_rifle';
  reloadCooldown: number;
}

export interface PlayerPresence {
  mode: PlayerPresenceMode;
  vehicleUnitId: number | null;
  garrisonBuildingId: number | null;
  footCommander: FootCommander;
  isPlayerHidden: boolean;
  storedVehicleId: number | null;
}

export interface AtmosphericPlane {
  id: string;
  name: string;
  callsign: string;
  x: number;
  y: number;
  altitude: number;
  speed: number;
  heading: number;
  bank: number;
  pitch: number;
  isAirstrike: boolean;
  targetX: number | null;
  targetY: number | null;
  flightTimer: number;
}

export interface RadioTransmission {
  id: number;
  sender: string;
  callsign: string;
  message: string;
  channel: string;
  timestamp: string;
  type: 'incoming' | 'outgoing' | 'alert';
}

export interface IncrementalUpgrade {
  id: string;
  name: string;
  description: string;
  level: number;
  maxLevel: number;
  baseCostCredits: number;
  baseCostCores: number;
  costMultiplier: number;
  benefitDescription: string;
  iconName: string;
}

export interface ContinuousAutomationSettings {
  autoHarvest: boolean;
  autoBuildBase: boolean;
  autoProduceUnits: boolean;
  autoRepair: boolean;
  autoAirstrike: boolean;
}

export class CncGameStateEngine {
  public playerFaction: CncFaction = 'usa';
  public credits: number = 10000;
  public aetherCores: number = 420;
  public naniteAlloy: number = 850;
  public generalsXp: number = 2400;
  public generalsRank: number = 3;

  // Idle & Incremental Progression
  public prestigeLevel: number = 0;
  public prestigeMultiplier: number = 1.0;

  public automationSettings: ContinuousAutomationSettings = {
    autoHarvest: true,
    autoBuildBase: true,
    autoProduceUnits: true,
    autoRepair: true,
    autoAirstrike: true,
  };

  public autoBuildTimer: number = 0;
  public autoProduceTimer: number = 0;
  public autoAirstrikeTimer: number = 0;

  public incrementalUpgrades: IncrementalUpgrade[] = [
    {
      id: 'crystal_siphon',
      name: 'Resonance Crystal Siphon',
      description: 'Autonomous drilling rig tapping deep planetary aether crystal fissures.',
      level: 1,
      maxLevel: 50,
      baseCostCredits: 400,
      baseCostCores: 50,
      costMultiplier: 1.25,
      benefitDescription: '+18 Aether Cores/sec per level',
      iconName: 'Diamond',
    },
    {
      id: 'credit_printer',
      name: 'Nanite Treasury Synthesizer',
      description: 'Continuous automated fabricator converting raw planetary minerals into credits.',
      level: 1,
      maxLevel: 50,
      baseCostCredits: 500,
      baseCostCores: 20,
      costMultiplier: 1.22,
      benefitDescription: '+$65 Credits/sec per level',
      iconName: 'DollarSign',
    },
    {
      id: 'alloy_extractor',
      name: 'Molecular Alloy Foundry',
      description: 'High-temperature plasma smelter producing structural Nanite Alloy.',
      level: 1,
      maxLevel: 50,
      baseCostCredits: 600,
      baseCostCores: 80,
      costMultiplier: 1.25,
      benefitDescription: '+22 Nanite Alloy/sec per level',
      iconName: 'Layers',
    },
    {
      id: 'orbital_uplink',
      name: 'Orbital Quantum Supercomputer',
      description: 'Direct satellite computation stream feeding real-time tactical research.',
      level: 1,
      maxLevel: 30,
      baseCostCredits: 1200,
      baseCostCores: 150,
      costMultiplier: 1.30,
      benefitDescription: '+15 Generals XP/sec per level',
      iconName: 'Cpu',
    },
    {
      id: 'drone_assembly',
      name: 'Autonomous Patrol Assembly',
      description: 'Automated factory sub-routines fabricating armed patrol mechs continuously.',
      level: 1,
      maxLevel: 25,
      baseCostCredits: 2000,
      baseCostCores: 250,
      costMultiplier: 1.35,
      benefitDescription: 'Spawns combat armor automatically every 10s',
      iconName: 'Bot',
    },
    {
      id: 'kinetic_accelerator',
      name: 'Vulkan Kinetic Accelerator',
      description: 'Ordnance magnetic rails for Vanguard-1. Automated precision kinetic strikes.',
      level: 1,
      maxLevel: 25,
      baseCostCredits: 2500,
      baseCostCores: 300,
      costMultiplier: 1.35,
      benefitDescription: 'Vanguard-1 automated kinetic sweeps every 10s & +35% DMG',
      iconName: 'Plane',
    },
    {
      id: 'repair_nanites',
      name: 'Regenerative Nanite Mesh',
      description: 'Airborne repair nanobots continuously restoring hull integrity to all friendly assets.',
      level: 1,
      maxLevel: 30,
      baseCostCredits: 1500,
      baseCostCores: 180,
      costMultiplier: 1.28,
      benefitDescription: '+12 HP/sec passive repair to all structures and units',
      iconName: 'Shield',
    },
    {
      id: 'cyan_overclock',
      name: 'Cyan Network Quantum Overclock',
      description: 'Harmonic synchronization across all 48 planetary network nodes.',
      level: 0,
      maxLevel: 20,
      baseCostCredits: 5000,
      baseCostCores: 600,
      costMultiplier: 1.50,
      benefitDescription: '+25% permanent passive multiplier to ALL income rates',
      iconName: 'Zap',
    },
  ];

  public playerPresence: PlayerPresence = {
    mode: 'vehicle',
    vehicleUnitId: null,
    garrisonBuildingId: null,
    isPlayerHidden: false,
    storedVehicleId: null,
    footCommander: {
      x: 420,
      y: 280,
      health: 120,
      maxHealth: 120,
      speed: 95,
      heading: 0,
      weapon: 'plasma_rifle',
      reloadCooldown: 0,
    },
  };

  public units: LiveUnit[] = [];
  public buildings: LiveBuilding[] = [];
  public projectiles: Projectile[] = [];
  public visualEffects: VisualFx[] = [];
  public metalSpots: MetalResourceSpot[] = [];

  // Real-time atmospheric aircraft flying across the planet
  public atmosphericPlane: AtmosphericPlane = {
    id: 'vanguard_01',
    name: 'Fluoridian Recon Interceptor',
    callsign: 'Vanguard-1',
    x: 420,
    y: 280,
    altitude: 22,
    speed: 240,
    heading: 0.6,
    bank: 0.15,
    pitch: 0,
    isAirstrike: false,
    targetX: null,
    targetY: null,
    flightTimer: 0,
  };

  // Real-time Tactical Team Comms Transceiver Feed
  public commsFeed: RadioTransmission[] = [
    {
      id: 1,
      sender: 'Vanguard-1 Lead',
      callsign: 'Vanguard-1',
      message: 'Vanguard-1 airborne over Sector Delta. Fluorite sensors clear. Ready for tactical directives.',
      channel: 'CH-2 AIR WING',
      timestamp: '00:01:14',
      type: 'incoming',
    },
    {
      id: 2,
      sender: 'Base Overwatch',
      callsign: 'Fluoridian HQ',
      message: 'Fluorite reactor online. Vulkan pipeline telemetry operating at 60 FPS.',
      channel: 'CH-1 COMMAND',
      timestamp: '00:01:28',
      type: 'incoming',
    },
    {
      id: 3,
      sender: 'Ironclad Bunker Platoon',
      callsign: 'Bunker-Alpha',
      message: 'Blast doors locked and defense lasers calibrated. Awaiting enemy contact.',
      channel: 'CH-3 DEFENSE',
      timestamp: '00:01:45',
      type: 'incoming',
    },
  ];

  public pendingPlacementBuilding: BuildingDefinition | null = null;
  public pendingGeneralPower: GeneralPower | null = null;

  public generalPowers: GeneralPower[] = [
    {
      id: 'a10_strike',
      name: 'A-10 Warthog Strike',
      costXp: 1000,
      cooldown: 45,
      currentCooldown: 0,
      icon: 'Plane',
      description: 'Calls in a pair of A-10 Thunderbolt ground-attack jets strafing the target area with 30mm depleted uranium rounds.',
    },
    {
      id: 'cluster_mines',
      name: 'Cluster Minefield',
      costXp: 600,
      cooldown: 35,
      currentCooldown: 0,
      icon: 'Bomb',
      description: 'Airdrops high-explosive sensor mines to fortify choke points and crystal fissures.',
    },
    {
      id: 'particle_strike',
      name: 'Orbital Particle Beam',
      costXp: 2000,
      cooldown: 90,
      currentCooldown: 10,
      icon: 'Radio',
      description: 'Directs space-borne mirror satellite to blast ground targets with concentrated energy.',
    },
    {
      id: 'repair_drone',
      name: 'Emergency Repair Surge',
      costXp: 500,
      cooldown: 30,
      currentCooldown: 0,
      icon: 'Wrench',
      description: 'Nanites swarm all friendly structures and vehicles, restoring 35% health over 5 seconds.',
    },
  ];

  public eventLog: string[] = [
    '[SYS] Vulkan Fluorite Core synced.',
    '[WEATHER] Atmospheric ion disturbance detected.',
    '[HARVESTER 01] Depositing 45 Aether Crystalline Cores.',
    '[TERMINAL] Welcome, Commander. Boots-on-the-ground ready.',
  ];

  // Callback listeners
  public onLogMessage?: (msg: string) => void;
  public onStateChange?: () => void;

  private nextUnitId = 1;
  private nextBuildingId = 1;
  private nextProjId = 1;
  private nextFxId = 1;

  constructor(settings?: Partial<GameSettings>) {
    if (settings?.playerFaction) this.playerFaction = settings.playerFaction;
    if (settings?.startingCredits) this.credits = settings.startingCredits;
    this.initBattlefield();
  }

  public initBattlefield() {
    this.units = [];
    this.buildings = [];
    this.projectiles = [];
    this.visualEffects = [];

    // Metal Resource Fissures on map
    this.metalSpots = [
      { id: 1, x: 220, y: 320, amount: 25000, maxAmount: 25000, depleted: false },
      { id: 2, x: 580, y: 220, amount: 30000, maxAmount: 30000, depleted: false },
      { id: 3, x: 880, y: 360, amount: 25000, maxAmount: 25000, depleted: false },
      { id: 4, x: 380, y: 720, amount: 25000, maxAmount: 25000, depleted: false },
      { id: 5, x: 740, y: 640, amount: 25000, maxAmount: 25000, depleted: false },
      { id: 6, x: 1100, y: 480, amount: 30000, maxAmount: 30000, depleted: false },
    ];

    // Initialize Player Starting Base (Left Side)
    const pFaction = this.playerFaction;
    const ccDefId = pFaction === 'usa' ? 'usa_command_center' : pFaction === 'china' ? 'china_command_center' : pFaction === 'gla' ? 'gla_command_center' : 'armada_command_center';
    const pwDefId = pFaction === 'usa' ? 'usa_power_plant' : pFaction === 'china' ? 'china_nuclear_reactor' : pFaction === 'gla' ? 'gla_supply_stash' : 'armada_solar';
    const wfDefId = pFaction === 'usa' ? 'usa_war_factory' : pFaction === 'china' ? 'china_war_factory' : pFaction === 'gla' ? 'gla_arms_dealer' : 'armada_bot_lab';
    const turDefId = pFaction === 'usa' ? 'usa_patriot_battery' : pFaction === 'china' ? 'china_gattling_cannon' : pFaction === 'gla' ? 'gla_tunnel_network' : 'usa_patriot_battery';

    // Player Command Center
    this.addBuilding(ccDefId, 240, 200, false);
    // Player Power Plant
    this.addBuilding(pwDefId, 140, 310, false);
    // Player War Factory
    this.addBuilding(wfDefId, 360, 260, false);
    // Player Defense Turret
    this.addBuilding(turDefId, 450, 160, false);
    this.addBuilding(turDefId, 460, 380, false);

    // Initial Player Units
    const unit1Id = pFaction === 'usa' ? 'usa_crusader' : pFaction === 'china' ? 'china_battlemaster' : pFaction === 'gla' ? 'gla_technical' : 'armada_bot';
    const unit2Id = pFaction === 'usa' ? 'usa_humvee' : pFaction === 'china' ? 'china_dragon_tank' : pFaction === 'gla' ? 'gla_quad_cannon' : 'armada_rocketeer';

    this.spawnUnit(unit1Id, 420, 280, false);
    this.spawnUnit(unit1Id, 400, 320, false);
    this.spawnUnit(unit2Id, 440, 240, false);

    // Initialize Hostile AI Base (Right Side)
    const enemyFaction: CncFaction = pFaction === 'china' ? 'usa' : 'china';
    const enemyCcId = enemyFaction === 'usa' ? 'usa_command_center' : 'china_command_center';
    const enemyPwId = enemyFaction === 'usa' ? 'usa_power_plant' : 'china_nuclear_reactor';
    const enemyWfId = enemyFaction === 'usa' ? 'usa_war_factory' : 'china_war_factory';
    const enemyTurId = enemyFaction === 'usa' ? 'usa_patriot_battery' : 'china_gattling_cannon';

    // Enemy Buildings
    this.addBuilding(enemyCcId, 1200, 580, true);
    this.addBuilding(enemyPwId, 1320, 680, true);
    this.addBuilding(enemyWfId, 1080, 520, true);
    this.addBuilding(enemyTurId, 980, 440, true);
    this.addBuilding(enemyTurId, 990, 660, true);

    // Initial Enemy Patrol Units
    const eUnit1 = enemyFaction === 'usa' ? 'usa_crusader' : 'china_battlemaster';
    const eUnit2 = enemyFaction === 'usa' ? 'usa_humvee' : 'china_overlord';
    this.spawnUnit(eUnit1, 950, 480, true);
    this.spawnUnit(eUnit1, 940, 560, true);
    this.spawnUnit(eUnit2, 900, 520, true);

    // Select the first friendly unit by default for immediate FPS cockpit mode!
    const friendlyUnit = this.units.find(u => !u.isEnemy);
    if (friendlyUnit) {
      friendlyUnit.isSelected = true;
      this.playerPresence.mode = 'vehicle';
      this.playerPresence.vehicleUnitId = friendlyUnit.id;
    }

    this.log(`[BATTLEFIELD] Engagement zone loaded. Player Faction: ${pFaction.toUpperCase()}`);
  }

  public get primarySelectedUnit(): LiveUnit | null {
    return this.units.find(u => u.isSelected && !u.isEnemy && u.health > 0) || null;
  }

  public get playerLocation(): { x: number; y: number } {
    if (this.playerPresence.mode === 'vehicle') {
      const v = this.units.find(u => u.id === this.playerPresence.vehicleUnitId);
      if (v) return { x: v.x, y: v.y };
      const fallback = this.units.find(u => !u.isEnemy);
      if (fallback) return { x: fallback.x, y: fallback.y };
    } else if (this.playerPresence.mode === 'garrison') {
      const b = this.buildings.find(bld => bld.id === this.playerPresence.garrisonBuildingId);
      if (b) return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
    }
    return { x: this.playerPresence.footCommander.x, y: this.playerPresence.footCommander.y };
  }

  public get playerVehicle(): LiveUnit | null {
    if (this.playerPresence.mode !== 'vehicle') return null;
    return this.units.find(u => u.id === this.playerPresence.vehicleUnitId && !u.isEnemy) || null;
  }

  public get playerBuilding(): LiveBuilding | null {
    if (this.playerPresence.mode !== 'garrison') return null;
    return this.buildings.find(b => b.id === this.playerPresence.garrisonBuildingId && !b.isEnemy) || null;
  }

  public get powerProduced(): number {
    return this.buildings
      .filter(b => !b.isEnemy && !b.isConstructing)
      .reduce((sum, b) => sum + b.powerProduced, 0);
  }

  public get powerConsumed(): number {
    return this.buildings
      .filter(b => !b.isEnemy && !b.isConstructing)
      .reduce((sum, b) => sum + b.powerConsumed, 0);
  }

  public get hasLowPower(): boolean {
    if (this.playerFaction === 'gla') return false; // GLA needs no power!
    return this.powerConsumed > this.powerProduced;
  }

  public addBuilding(defId: string, x: number, y: number, isEnemy: boolean): LiveBuilding | null {
    const def = CNC_BUILDINGS.find(b => b.id === defId);
    if (!def) return null;

    const building: LiveBuilding = {
      id: this.nextBuildingId++,
      defId: def.id,
      name: def.displayName,
      faction: def.faction,
      isEnemy,
      x,
      y,
      width: def.width,
      height: def.height,
      health: def.maxHp,
      maxHealth: def.maxHp,
      powerProduced: def.powerProduced,
      powerConsumed: def.powerConsumed,
      productionQueue: [],
      isConstructing: false,
      constructionProgress: 1.0,
      isSelected: false,
      superweaponTimer: def.isSuperweapon ? 120 : undefined,
    };

    this.buildings.push(building);
    return building;
  }

  public spawnUnit(defId: string, x: number, y: number, isEnemy: boolean): LiveUnit | null {
    const def = CNC_UNITS.find(u => u.id === defId);
    if (!def) return null;

    const unit: LiveUnit = {
      id: this.nextUnitId++,
      defId: def.id,
      name: def.displayName,
      faction: def.faction,
      isEnemy,
      x,
      y,
      heading: isEnemy ? Math.PI : 0,
      turretHeading: isEnemy ? Math.PI : 0,
      health: def.maxHp,
      maxHealth: def.maxHp,
      speed: def.speed,
      range: def.range,
      damage: def.damage,
      reloadTime: def.reloadTime,
      reloadCooldown: 0,
      isSelected: false,
      targetUnitId: null,
      targetBuildingId: null,
      targetX: null,
      targetY: null,
      category: def.category,
      kills: 0,
    };

    this.units.push(unit);
    return unit;
  }

  public queueProduction(unitDefId: string): boolean {
    const def = CNC_UNITS.find(u => u.id === unitDefId);
    if (!def) return false;
    if (this.credits < def.cost) {
      this.log(`[ALERT] Insufficient Credits for ${def.displayName}! ($${def.cost} required)`);
      return false;
    }

    // Find available friendly production facility
    const factory = this.buildings.find(
      b => !b.isEnemy && !b.isConstructing && CNC_BUILDINGS.find(d => d.id === b.defId)?.canProduce?.includes(unitDefId)
    );

    if (!factory) {
      this.log(`[ALERT] Requires War Factory to produce ${def.displayName}!`);
      return false;
    }

    this.credits -= def.cost;
    factory.productionQueue.push({
      defId: unitDefId,
      progress: 0,
      duration: def.buildTime,
    });

    soundManager.playBuildStart();
    this.log(`[PRODUCTION] ${def.displayName} queued in War Factory. "${def.quote}"`);
    return true;
  }

  public startPlacement(buildingDef: BuildingDefinition) {
    if (this.credits < buildingDef.cost) {
      this.log(`[ALERT] Insufficient Credits for ${buildingDef.displayName}! ($${buildingDef.cost} required)`);
      return;
    }
    this.pendingPlacementBuilding = buildingDef;
    this.log(`[BUILD] Select ground location for ${buildingDef.displayName}. Right-click to cancel.`);
  }

  public cancelPlacement() {
    this.pendingPlacementBuilding = null;
  }

  public confirmPlacement(x: number, y: number) {
    if (!this.pendingPlacementBuilding) return;
    const def = this.pendingPlacementBuilding;
    if (this.credits < def.cost) return;

    this.credits -= def.cost;
    const bldg = this.addBuilding(def.id, x, y, false);
    if (bldg) {
      bldg.isConstructing = true;
      bldg.constructionProgress = 0.05;
      bldg.health = def.maxHp * 0.1;
      soundManager.playBuildStart();
      this.log(`[CONSTRUCTION] ${def.displayName} blueprint deployed. "${def.quote}"`);
    }
    this.pendingPlacementBuilding = null;
  }

  public activateGeneralPower(power: GeneralPower, targetX: number, targetY: number) {
    if (power.currentCooldown > 0) return;
    power.currentCooldown = power.cooldown;

    if (power.id === 'a10_strike') {
      this.triggerAirstrike(targetX, targetY);
    } else if (power.id === 'cluster_mines') {
      soundManager.playOrder();
      this.log(`[GENERALS POWER] Cluster minefield seeded at (${Math.round(targetX)}, ${Math.round(targetY)})!`);
      this.triggerExplosion(targetX, targetY, 60, 80);
    } else if (power.id === 'particle_strike') {
      soundManager.playLaser();
      this.log(`[GENERALS POWER] Orbital particle beam firing on (${Math.round(targetX)}, ${Math.round(targetY)})!`);
      this.visualEffects.push({
        id: this.nextFxId++,
        x: targetX,
        y: targetY,
        type: 'ionBeam',
        duration: 3.5,
        elapsed: 0,
        radius: 120,
        color: '#00E5FF',
      });
      // Damage entities in radius
      this.dealAreaDamage(targetX, targetY, 120, 450, false);
    } else if (power.id === 'repair_drone') {
      soundManager.playSelect();
      this.log(`[GENERALS POWER] Emergency repair nanites distributed across friendly units.`);
      for (const u of this.units) {
        if (!u.isEnemy) u.health = Math.min(u.maxHealth, u.health + u.maxHealth * 0.4);
      }
      for (const b of this.buildings) {
        if (!b.isEnemy) b.health = Math.min(b.maxHealth, b.health + b.maxHealth * 0.3);
      }
    }

    this.pendingGeneralPower = null;
  }

  public triggerExplosion(x: number, y: number, radius: number, damage: number) {
    this.visualEffects.push({
      id: this.nextFxId++,
      x,
      y,
      type: 'explosion',
      duration: 0.6,
      elapsed: 0,
      radius,
    });
    soundManager.playExplosion(radius > 70);
    this.dealAreaDamage(x, y, radius, damage, false);
  }

  public dealAreaDamage(x: number, y: number, radius: number, damage: number, friendlyFire: boolean = false) {
    for (const u of this.units) {
      if (!friendlyFire && !u.isEnemy) continue;
      const dist = Math.hypot(u.x - x, u.y - y);
      if (dist <= radius) {
        const dmgRatio = 1 - (dist / radius) * 0.6;
        u.health -= damage * dmgRatio;
      }
    }
    for (const b of this.buildings) {
      if (!friendlyFire && !b.isEnemy) continue;
      const dist = Math.hypot(b.x - x, b.y - y);
      if (dist <= radius + Math.max(b.width, b.height) / 2) {
        b.health -= damage * 0.8;
      }
    }
  }

  // Real-Time Atmospheric Aircraft Directives
  public triggerJetFlyby() {
    const loc = this.playerLocation || { x: 500, y: 350 };
    this.atmosphericPlane.isAirstrike = false;
    this.atmosphericPlane.targetX = loc.x;
    this.atmosphericPlane.targetY = loc.y;
    soundManager.playCommsChirp();
    setTimeout(() => soundManager.playJetFlyby(), 400);
    this.addCommsMessage('Vanguard-1', 'Flight Lead', 'Copy Commander. Initiating low-altitude supersonic pass over your beacon! Watch your heads.', 'CH-2 AIR WING');
    this.log('[AIR PATROL] Vanguard-1 executing supersonic pass over Commander coordinates!');
    this.onStateChange?.();
  }

  public triggerAirstrike(targetX: number, targetY: number) {
    this.atmosphericPlane.isAirstrike = true;
    this.atmosphericPlane.targetX = targetX;
    this.atmosphericPlane.targetY = targetY;
    soundManager.playCommsChirp();
    setTimeout(() => soundManager.playJetFlyby(), 350);
    this.addCommsMessage('Vanguard-1', 'Flight Lead', `Rolling in hot on designated coordinates (${Math.round(targetX)}, ${Math.round(targetY)})! Weapons free!`, 'CH-2 AIR WING');
    this.log(`[AIRSTRIKE] Vanguard-1 engaging coordinates (${Math.round(targetX)}, ${Math.round(targetY)}) with precision kinetic strikes!`);

    for (let i = -2; i <= 2; i++) {
      setTimeout(() => {
        this.triggerExplosion(targetX + i * 35, targetY + (Math.random() * 30 - 15), 85, 190);
        soundManager.playCannonShot();
      }, 700 + (i + 2) * 160);
    }
    this.onStateChange?.();
  }

  public addCommsMessage(callsign: string, sender: string, message: string, channel: string = 'CH-1 COMMAND', type: 'incoming' | 'outgoing' | 'alert' = 'incoming') {
    const pad = (n: number) => n.toString().padStart(2, '0');
    const now = new Date();
    const timeStr = `${pad(now.getMinutes())}:${pad(now.getSeconds())}`;
    this.commsFeed.unshift({
      id: Date.now() + Math.random(),
      callsign,
      sender,
      message,
      channel,
      timestamp: timeStr,
      type,
    });
    if (this.commsFeed.length > 30) this.commsFeed.pop();
    soundManager.playCommsChirp();
    this.onStateChange?.();
  }

  // --- SELECTION & COMMANDS ---
  public selectUnit(unit: LiveUnit, additive: boolean = false) {
    if (!additive) {
      this.clearSelection();
    }
    unit.isSelected = true;
    soundManager.playSelect();
  }

  public selectBuilding(building: LiveBuilding) {
    this.clearSelection();
    building.isSelected = true;
    soundManager.playSelect();
  }

  public selectInBox(minX: number, minY: number, maxX: number, maxY: number) {
    this.clearSelection();
    let selectedAny = false;
    for (const u of this.units) {
      if (!u.isEnemy && u.x >= minX && u.x <= maxX && u.y >= minY && u.y <= maxY) {
        u.isSelected = true;
        selectedAny = true;
      }
    }
    if (selectedAny) {
      soundManager.playSelect();
    }
  }

  public clearSelection() {
    for (const u of this.units) u.isSelected = false;
    for (const b of this.buildings) b.isSelected = false;
  }

  public issueMoveOrder(worldX: number, worldY: number) {
    const selected = this.units.filter(u => u.isSelected && !u.isEnemy);
    if (selected.length === 0) return;

    soundManager.playOrder();
    // Spread units out so they don't overlap on exact same point
    const count = selected.length;
    const cols = Math.ceil(Math.sqrt(count));
    const spacing = 36;

    selected.forEach((u, i) => {
      const row = Math.floor(i / cols);
      const col = i % cols;
      u.targetX = worldX + (col - cols / 2) * spacing;
      u.targetY = worldY + (row - cols / 2) * spacing;
      u.targetUnitId = null;
      u.targetBuildingId = null;
    });

    this.visualEffects.push({
      id: this.nextFxId++,
      x: worldX,
      y: worldY,
      type: 'sparks',
      duration: 0.4,
      elapsed: 0,
      radius: 20,
      color: '#00FF9D',
    });
  }

  public issueAttackOrder(targetEntity: LiveUnit | LiveBuilding) {
    const selected = this.units.filter(u => u.isSelected && !u.isEnemy);
    if (selected.length === 0) return;

    soundManager.playOrder();
    for (const u of selected) {
      if ('speed' in targetEntity) {
        u.targetUnitId = targetEntity.id;
        u.targetBuildingId = null;
      } else {
        u.targetBuildingId = targetEntity.id;
        u.targetUnitId = null;
      }
      u.targetX = null;
      u.targetY = null;
    }

    this.visualEffects.push({
      id: this.nextFxId++,
      x: targetEntity.x,
      y: targetEntity.y,
      type: 'sparks',
      duration: 0.4,
      elapsed: 0,
      radius: 25,
      color: '#FF3366',
    });
  }

  // Direct manual driving from WASD (tactical control / first person)
  public manualDriveSelected(dx: number, dy: number, dt: number) {
    const selected = this.primarySelectedUnit;
    if (!selected) return;

    const angle = Math.atan2(dy, dx);
    selected.heading = angle;
    selected.turretHeading = angle;
    selected.x += dx * selected.speed * dt * 1.5;
    selected.y += dy * selected.speed * dt * 1.5;
    selected.targetX = null;
    selected.targetY = null;
  }

  // Manual weapon fire from First-Person cockpit or direct tactical order
  public manualFirePrimary(aimAngle: number, pitchOffset: number = 0): boolean {
    if (this.playerPresence.mode === 'foot') {
      return this.manualFireInfantry(aimAngle, pitchOffset);
    }

    if (this.playerPresence.mode === 'garrison') {
      const bldg = this.playerBuilding || this.buildings.find(b => b.id === this.playerPresence.garrisonBuildingId);
      if (!bldg) return false;
      const bX = bldg.x + bldg.width / 2;
      const bY = bldg.y + bldg.height / 2;
      const fireDist = 260;
      const targetX = bX + Math.cos(aimAngle) * fireDist;
      const targetY = bY + Math.sin(aimAngle) * fireDist;
      soundManager.playLaser();
      this.projectiles.push({
        id: this.nextProjId++,
        startX: bX,
        startY: bY,
        currentX: bX,
        currentY: bY,
        targetX,
        targetY,
        speed: 520,
        damage: 130,
        isEnemy: false,
        type: 'laser',
        progress: 0,
      });
      this.visualEffects.push({
        id: this.nextFxId++,
        x: bX + Math.cos(aimAngle) * 30,
        y: bY + Math.sin(aimAngle) * 30,
        type: 'muzzle',
        duration: 0.15,
        elapsed: 0,
        radius: 20,
      });
      return true;
    }

    // Vehicle mode: get piloted vehicle, or primary selected unit, or any available friendly unit
    let unit = this.playerVehicle || this.primarySelectedUnit;
    if (!unit) {
      unit = this.units.find(u => !u.isEnemy && u.health > 0) || null;
      if (unit && this.playerPresence.mode === 'vehicle') {
        this.playerPresence.vehicleUnitId = unit.id;
      }
    }
    if (!unit) return false;

    if (unit.reloadCooldown > 0) return false;
    unit.reloadCooldown = Math.max(0.18, unit.reloadTime);

    // When aiming down (pitchOffset < 0), fire distance scales closer to hit ground targets in front
    const pitchScale = pitchOffset < 0 ? Math.max(0.3, 1.0 + pitchOffset * 0.7) : 1.0;
    const fireDistance = unit.range * 1.3 * pitchScale;
    const targetX = unit.x + Math.cos(aimAngle) * fireDistance;
    const targetY = unit.y + Math.sin(aimAngle) * fireDistance;

    soundManager.playCannonShot();
    this.projectiles.push({
      id: this.nextProjId++,
      startX: unit.x,
      startY: unit.y,
      currentX: unit.x,
      currentY: unit.y,
      targetX,
      targetY,
      speed: 490,
      damage: unit.damage * 1.3, // Bonus damage for direct firing!
      isEnemy: false,
      type: unit.faction === 'armada' ? 'laser' : 'cannon',
      progress: 0,
    });

    // Muzzle flash
    this.visualEffects.push({
      id: this.nextFxId++,
      x: unit.x + Math.cos(aimAngle) * 24,
      y: unit.y + Math.sin(aimAngle) * 24,
      type: 'muzzle',
      duration: 0.15,
      elapsed: 0,
      radius: 18,
    });

    return true;
  }

  // --- IDLE & INCREMENTAL UPGRADE METHODS ---
  public getUpgrade(id: string): IncrementalUpgrade | undefined {
    return this.incrementalUpgrades.find(u => u.id === id);
  }

  public getUpgradeLevel(id: string): number {
    return this.getUpgrade(id)?.level || 0;
  }

  public getUpgradeCost(upgrade: IncrementalUpgrade): { credits: number; cores: number } {
    const creds = Math.round(upgrade.baseCostCredits * Math.pow(upgrade.costMultiplier, upgrade.level - 1));
    const cores = Math.round(upgrade.baseCostCores * Math.pow(upgrade.costMultiplier, upgrade.level - 1));
    return { credits: creds, cores };
  }

  public buyUpgrade(id: string): boolean {
    const up = this.getUpgrade(id);
    if (!up || up.level >= up.maxLevel) return false;
    const cost = this.getUpgradeCost(up);
    if (this.credits < cost.credits || this.aetherCores < cost.cores) return false;

    this.credits -= cost.credits;
    this.aetherCores -= cost.cores;
    up.level++;
    soundManager.playBuildStart();
    this.log(`[INCREMENTAL UPGRADE] ${up.name} upgraded to Level ${up.level}!`);
    this.addCommsMessage('Fluoridian HQ', 'Automation Core', `${up.name} Level ${up.level} installed. New yield active.`, 'CH-1 COMMAND');
    this.onStateChange?.();
    return true;
  }

  public getIncomeRates(): { creditsPerSec: number; aetherPerSec: number; nanitePerSec: number; xpPerSec: number } {
    const mult = this.prestigeMultiplier * (1 + this.getUpgradeLevel('cyan_overclock') * 0.25);
    const creditsPerSec = (20 + this.getUpgradeLevel('credit_printer') * 65) * mult;
    const aetherPerSec = (8 + this.getUpgradeLevel('crystal_siphon') * 18) * mult;
    const nanitePerSec = (10 + this.getUpgradeLevel('alloy_extractor') * 22) * mult;
    const xpPerSec = (5 + this.getUpgradeLevel('orbital_uplink') * 15) * mult;
    return { creditsPerSec, aetherPerSec, nanitePerSec, xpPerSec };
  }

  public prestigeOverclock(): boolean {
    this.prestigeLevel++;
    this.prestigeMultiplier = 1.0 + this.prestigeLevel * 0.75;
    this.credits += 25000;
    this.aetherCores += 1500;
    this.naniteAlloy += 2500;

    for (const up of this.incrementalUpgrades) {
      if (up.id !== 'cyan_overclock') {
        up.level = 1;
      }
    }

    soundManager.playBuildStart();
    this.log(`[PRESTIGE ASCENSION] Fluoridian Core Overclocked to Ascension Tier ${this.prestigeLevel}! All income multiplied by x${this.prestigeMultiplier.toFixed(2)}.`);
    this.addCommsMessage('Fluoridian HQ', 'Core Ascendance', `Planetary Core Overclock complete! Tier ${this.prestigeLevel} active with x${this.prestigeMultiplier.toFixed(2)} quantum multiplier.`, 'CH-1 COMMAND', 'alert');
    this.onStateChange?.();
    return true;
  }

  // --- DISEMBARK / BOARD / GARRISON ACTIONS ---

  public disembarkPlayer(): boolean {
    if (this.playerPresence.mode !== 'vehicle') return false;
    const vehicle = this.units.find(u => u.id === this.playerPresence.vehicleUnitId);
    const spawnX = vehicle ? vehicle.x + 24 : 420;
    const spawnY = vehicle ? vehicle.y + 12 : 280;

    this.playerPresence.mode = 'foot';
    this.playerPresence.footCommander.x = spawnX;
    this.playerPresence.footCommander.y = spawnY;
    this.playerPresence.footCommander.heading = vehicle ? vehicle.heading : 0;
    this.playerPresence.vehicleUnitId = null;

    soundManager.playOrder();
    this.log('[COMMANDER] Stepped out of vehicle on foot. Plasma assault rifle armed! Approach any vehicle or building to enter [E].');
    return true;
  }

  public moveFootCommander(worldX: number, worldY: number) {
    if (this.playerPresence.mode !== 'foot') return;
    const foot = this.playerPresence.footCommander;
    const angle = Math.atan2(worldY - foot.y, worldX - foot.x);
    foot.heading = angle;
    foot.x = worldX;
    foot.y = worldY;
    soundManager.playOrder();
    this.visualEffects.push({
      id: this.nextFxId++,
      x: worldX,
      y: worldY,
      type: 'sparks',
      duration: 0.35,
      elapsed: 0,
      radius: 18,
      color: '#00FF9D',
    });
    this.onStateChange?.();
  }

  public boardVehicle(unit: LiveUnit): boolean {
    this.playerPresence.mode = 'vehicle';
    this.playerPresence.vehicleUnitId = unit.id;
    this.playerPresence.garrisonBuildingId = null;
    this.selectUnit(unit);

    soundManager.playBuildStart();
    this.log(`[COMMANDER] Boarded ${unit.name}! Cockpit systems synchronized.`);
    return true;
  }

  /**
   * Detects if the player is within range of any friendly structure.
   * Returns the structure if within range, or null if none.
   */
  public getNearbyStructureForPlayer(range: number = 85): LiveBuilding | null {
    if (this.playerPresence.mode === 'garrison') return null;
    const loc = this.playerLocation;
    if (!loc) return null;

    let closest: LiveBuilding | null = null;
    let minDist = range;

    for (const b of this.buildings) {
      if (b.isEnemy) continue;
      const bCenterX = b.x + b.width / 2;
      const bCenterY = b.y + b.height / 2;
      const dist = Math.hypot(bCenterX - loc.x, bCenterY - loc.y);
      const effectiveDist = Math.max(0, dist - Math.max(b.width, b.height) / 2);

      if (effectiveDist < minDist) {
        minDist = effectiveDist;
        closest = b;
      }
    }

    return closest;
  }

  /**
   * Triggers 'Enter Building': hides the player unit on the battlefield,
   * conceals foot/vehicle presence, and garrisons commander into structure.
   */
  public enterBuilding(building: LiveBuilding): boolean {
    if (this.playerPresence.mode === 'vehicle' && this.playerPresence.vehicleUnitId !== null) {
      const v = this.units.find(u => u.id === this.playerPresence.vehicleUnitId);
      if (v) {
        v.isSelected = false;
        this.playerPresence.storedVehicleId = v.id;
      }
    }

    this.playerPresence.mode = 'garrison';
    this.playerPresence.garrisonBuildingId = building.id;
    this.playerPresence.isPlayerHidden = true;
    this.playerPresence.vehicleUnitId = null;

    // Deselect any units so player unit is concealed
    this.clearSelection();
    building.isSelected = true;

    soundManager.playBuildStart();
    this.log(`[ENTER BUILDING] Commander entered ${building.name}. Player unit concealed on battlefield.`);
    this.onStateChange?.();
    return true;
  }

  public garrisonBuilding(building: LiveBuilding): boolean {
    return this.enterBuilding(building);
  }

  public exitBuilding(): boolean {
    if (this.playerPresence.mode !== 'garrison') return false;
    const building = this.buildings.find(b => b.id === this.playerPresence.garrisonBuildingId);
    const spawnX = building ? building.x + building.width / 2 + 25 : 300;
    const spawnY = building ? building.y + building.height / 2 + 25 : 300;

    this.playerPresence.mode = 'foot';
    this.playerPresence.isPlayerHidden = false;
    this.playerPresence.footCommander.x = spawnX;
    this.playerPresence.footCommander.y = spawnY;
    this.playerPresence.garrisonBuildingId = null;

    soundManager.playOrder();
    this.log('[COMMANDER] Exited fortress onto battlefield. Player unit revealed.');
    this.onStateChange?.();
    return true;
  }

  public exitGarrison(): boolean {
    return this.exitBuilding();
  }

  public manualFireInfantry(aimAngle: number, pitchOffset: number = 0): boolean {
    const foot = this.playerPresence.footCommander;
    if (foot.reloadCooldown > 0) return false;

    foot.reloadCooldown = 0.16; // Rapid infantry rifle burst
    const pitchScale = pitchOffset < 0 ? Math.max(0.3, 1.0 + pitchOffset * 0.7) : 1.0;
    const fireDistance = 140 * pitchScale;
    const targetX = foot.x + Math.cos(aimAngle) * fireDistance;
    const targetY = foot.y + Math.sin(aimAngle) * fireDistance;

    soundManager.playLaser();
    this.projectiles.push({
      id: this.nextProjId++,
      startX: foot.x,
      startY: foot.y,
      currentX: foot.x,
      currentY: foot.y,
      targetX,
      targetY,
      speed: 550,
      damage: 28,
      isEnemy: false,
      type: 'laser',
      progress: 0,
    });

    this.visualEffects.push({
      id: this.nextFxId++,
      x: foot.x + Math.cos(aimAngle) * 12,
      y: foot.y + Math.sin(aimAngle) * 12,
      type: 'muzzle',
      duration: 0.08,
      elapsed: 0,
      radius: 8,
    });

    return true;
  }

  // --- CORE GAME LOOP TICK (e.g. 30-60 times/sec) ---
  private enemySpawnTimer: number = 0;

  public tick(dt: number) {
    // 1. Advance General Powers Cooldowns
    for (const p of this.generalPowers) {
      if (p.currentCooldown > 0) {
        p.currentCooldown = Math.max(0, p.currentCooldown - dt);
      }
    }

    // 2. Advance Building Construction & Production Queues
    for (const b of this.buildings) {
      if (b.isConstructing) {
        b.constructionProgress += dt / (CNC_BUILDINGS.find(d => d.id === b.defId)?.buildTime || 5.0);
        b.health = Math.min(b.maxHealth, b.health + (b.maxHealth * dt) / 5.0);
        if (b.constructionProgress >= 1.0) {
          b.isConstructing = false;
          b.constructionProgress = 1.0;
          b.health = b.maxHealth;
          if (!b.isEnemy) {
            this.log(`[CONSTRUCTION] ${b.name} completed and fully operational.`);
          }
        }
      }

      // Production Queue
      if (b.productionQueue.length > 0 && !b.isConstructing) {
        const item = b.productionQueue[0];
        item.progress += dt;
        if (item.progress >= item.duration) {
          b.productionQueue.shift();
          // Spawn unit adjacent to building
          const spawnX = b.x + b.width / 2 + 30;
          const spawnY = b.y + b.height / 2 + 10;
          const u = this.spawnUnit(item.defId, spawnX, spawnY, b.isEnemy);
          if (u && !b.isEnemy) {
            this.log(`[DISPATCH] ${u.name} rolled off the assembly line. Ready for command!`);
            soundManager.playOrder();
          }
        }
      }

      // Income generation from supply centers
      if (!b.isEnemy && !b.isConstructing && (b.defId.includes('supply') || b.defId.includes('solar') || b.defId.includes('collector'))) {
        this.credits += 4 * dt;
        this.aetherCores += 0.5 * dt;
      }
    }

    // 2.5 Continuous Idle & Incremental Automation Engine
    const rates = this.getIncomeRates();
    this.credits += rates.creditsPerSec * dt;
    this.aetherCores += rates.aetherPerSec * dt;
    this.naniteAlloy += rates.nanitePerSec * dt;
    this.generalsXp += Math.round(rates.xpPerSec * dt);

    // Continuous auto-repair
    if (this.automationSettings.autoRepair) {
      const regenRate = 4 + this.getUpgradeLevel('repair_nanites') * 12;
      for (const u of this.units) {
        if (!u.isEnemy && u.health < u.maxHealth) {
          u.health = Math.min(u.maxHealth, u.health + regenRate * dt);
        }
      }
      for (const b of this.buildings) {
        if (!b.isEnemy && b.health < b.maxHealth) {
          b.health = Math.min(b.maxHealth, b.health + regenRate * dt);
        }
      }
    }

    // Continuous auto-unit assembly
    if (this.automationSettings.autoProduceUnits) {
      this.autoProduceTimer += dt;
      const interval = Math.max(5, 14 - this.getUpgradeLevel('drone_assembly') * 0.35);
      if (this.autoProduceTimer >= interval) {
        this.autoProduceTimer = 0;
        const wf = this.buildings.find(b => !b.isEnemy && !b.isConstructing && b.defId.includes('war_factory'));
        if (wf && wf.productionQueue.length < 2) {
          const pFaction = this.playerFaction;
          const uTypes = pFaction === 'usa' 
            ? ['usa_crusader', 'usa_humvee'] 
            : pFaction === 'china' 
            ? ['china_battlemaster', 'china_overlord'] 
            : ['armada_bot', 'gla_technical'];
          const pick = uTypes[Math.floor(Math.random() * uTypes.length)];
          wf.productionQueue.push({ defId: pick, progress: 0, duration: 4.5 });
        }
      }
    }

    // Continuous auto-base expansion
    if (this.automationSettings.autoBuildBase) {
      this.autoBuildTimer += dt;
      if (this.autoBuildTimer >= 18.0) {
        this.autoBuildTimer = 0;
        if (this.hasLowPower && this.credits >= 800) {
          const pwDef = this.playerFaction === 'usa' ? 'usa_power_plant' : 'china_nuclear_reactor';
          const b = this.addBuilding(pwDef, 240 + Math.random() * 120, 200 + Math.random() * 100, false);
          if (b) {
            b.isConstructing = true;
            this.credits -= 600;
            this.log('[AUTONOMOUS BUILDER] Power plant constructed automatically to support grid.');
          }
        }
      }
    }

    // Continuous auto-airstrike
    if (this.automationSettings.autoAirstrike && this.getUpgradeLevel('kinetic_accelerator') > 0) {
      this.autoAirstrikeTimer += dt;
      if (this.autoAirstrikeTimer >= 10.0) {
        this.autoAirstrikeTimer = 0;
        const enemy = this.units.find(u => u.isEnemy && u.health > 0);
        if (enemy && !this.atmosphericPlane.isAirstrike) {
          this.triggerAirstrike(enemy.x, enemy.y);
        }
      }
    }

    // 3. Update Units (Movement, Turret Tracking, Combat)
    for (const unit of this.units) {
      if (unit.reloadCooldown > 0) {
        unit.reloadCooldown = Math.max(0, unit.reloadCooldown - dt);
      }

      // Resolve Target entity
      let targetEntity: LiveUnit | LiveBuilding | null = null;
      if (unit.targetUnitId !== null) {
        targetEntity = this.units.find(u => u.id === unit.targetUnitId && u.health > 0) || null;
        if (!targetEntity) unit.targetUnitId = null;
      } else if (unit.targetBuildingId !== null) {
        targetEntity = this.buildings.find(b => b.id === unit.targetBuildingId && b.health > 0) || null;
        if (!targetEntity) unit.targetBuildingId = null;
      }

      // Auto-acquire nearest hostile if no order set
      if (!targetEntity && unit.targetX === null && unit.targetY === null) {
        // Look for enemy units in range
        let closestDist = unit.range * 1.1;
        for (const other of this.units) {
          if (other.isEnemy !== unit.isEnemy && other.health > 0) {
            const dist = Math.hypot(other.x - unit.x, other.y - unit.y);
            if (dist < closestDist) {
              closestDist = dist;
              targetEntity = other;
              unit.targetUnitId = other.id;
            }
          }
        }
        if (!targetEntity) {
          // Look for enemy buildings
          for (const b of this.buildings) {
            if (b.isEnemy !== unit.isEnemy && b.health > 0) {
              const dist = Math.hypot(b.x - unit.x, b.y - unit.y);
              if (dist < closestDist) {
                closestDist = dist;
                targetEntity = b;
                unit.targetBuildingId = b.id;
              }
            }
          }
        }
      }

      // Movement logic
      if (targetEntity) {
        const dist = Math.hypot(targetEntity.x - unit.x, targetEntity.y - unit.y);
        const aimAngle = Math.atan2(targetEntity.y - unit.y, targetEntity.x - unit.x);
        unit.turretHeading = aimAngle;

        if (dist > unit.range * 0.85) {
          // Move closer
          unit.heading = aimAngle;
          unit.x += Math.cos(aimAngle) * unit.speed * dt;
          unit.y += Math.sin(aimAngle) * unit.speed * dt;
        }

        // Firing logic
        if (dist <= unit.range && unit.reloadCooldown <= 0) {
          unit.reloadCooldown = unit.reloadTime;
          this.fireProjectile(unit, targetEntity.x, targetEntity.y);
        }
      } else if (unit.targetX !== null && unit.targetY !== null) {
        const dist = Math.hypot(unit.targetX - unit.x, unit.targetY - unit.y);
        if (dist > 8) {
          const moveAngle = Math.atan2(unit.targetY - unit.y, unit.targetX - unit.x);
          unit.heading = moveAngle;
          unit.turretHeading = moveAngle;
          unit.x += Math.cos(moveAngle) * unit.speed * dt;
          unit.y += Math.sin(moveAngle) * unit.speed * dt;
        } else {
          unit.targetX = null;
          unit.targetY = null;
        }
      }
    }

    // 4. Update Projectiles
    for (let i = this.projectiles.length - 1; i >= 0; i--) {
      const p = this.projectiles[i];
      const totalDist = Math.hypot(p.targetX - p.startX, p.targetY - p.startY);
      const step = (p.speed * dt) / Math.max(1, totalDist);
      p.progress += step;
      p.currentX = p.startX + (p.targetX - p.startX) * Math.min(1, p.progress);
      p.currentY = p.startY + (p.targetY - p.startY) * Math.min(1, p.progress);

      if (p.progress >= 1.0) {
        // Projectile impact
        this.projectiles.splice(i, 1);
        this.dealAreaDamage(p.targetX, p.targetY, 28, p.damage, p.isEnemy);
        this.visualEffects.push({
          id: this.nextFxId++,
          x: p.targetX,
          y: p.targetY,
          type: 'explosion',
          duration: 0.35,
          elapsed: 0,
          radius: 20,
        });
        soundManager.playExplosion(false);
      }
    }

    // 5. Update Visual Effects
    for (let i = this.visualEffects.length - 1; i >= 0; i--) {
      const fx = this.visualEffects[i];
      fx.elapsed += dt;
      if (fx.elapsed >= fx.duration) {
        this.visualEffects.splice(i, 1);
      }
    }

    // 6. Clean up destroyed units & buildings
    for (let i = this.units.length - 1; i >= 0; i--) {
      const u = this.units[i];
      if (u.health <= 0) {
        this.visualEffects.push({
          id: this.nextFxId++,
          x: u.x,
          y: u.y,
          type: 'explosion',
          duration: 0.8,
          elapsed: 0,
          radius: 35,
        });
        soundManager.playExplosion(true);
        if (u.isEnemy) {
          this.credits += Math.round(u.damage * 4);
          this.generalsXp += 80;
          this.log(`[HOSTILE DESTROYED] ${u.name} eliminated! +$${Math.round(u.damage * 4)} scrap salvaged.`);
        } else {
          this.log(`[CASUALTY] Friendly ${u.name} was destroyed in action!`);
          if (this.playerPresence.mode === 'vehicle' && this.playerPresence.vehicleUnitId === u.id) {
            this.playerPresence.mode = 'foot';
            this.playerPresence.footCommander.x = u.x + 20;
            this.playerPresence.footCommander.y = u.y + 20;
            this.playerPresence.footCommander.health = Math.max(30, this.playerPresence.footCommander.health - 35);
            this.log('[EMERGENCY BAILOUT] Tank destroyed! Commander escaped wreck on foot. Find another vehicle or building [E]!');
          }
        }
        this.units.splice(i, 1);
      }
    }

    for (let i = this.buildings.length - 1; i >= 0; i--) {
      const b = this.buildings[i];
      if (b.health <= 0) {
        this.visualEffects.push({
          id: this.nextFxId++,
          x: b.x,
          y: b.y,
          type: 'nuke',
          duration: 1.2,
          elapsed: 0,
          radius: 65,
        });
        soundManager.playExplosion(true);
        this.log(`[STRUCTURE DOWN] ${b.name} was destroyed!`);
        if (this.playerPresence.mode === 'garrison' && this.playerPresence.garrisonBuildingId === b.id) {
          this.playerPresence.mode = 'foot';
          this.playerPresence.footCommander.x = b.x + b.width / 2 + 30;
          this.playerPresence.footCommander.y = b.y + b.height / 2 + 30;
          this.playerPresence.footCommander.health = Math.max(25, this.playerPresence.footCommander.health - 45);
          this.log('[EVACUATE] Bunker collapsed! Commander fled building on foot.');
        }
        this.buildings.splice(i, 1);
      }
    }

    // Foot Commander Status
    if (this.playerPresence.mode === 'foot') {
      if (this.playerPresence.footCommander.reloadCooldown > 0) {
        this.playerPresence.footCommander.reloadCooldown = Math.max(0, this.playerPresence.footCommander.reloadCooldown - dt);
      }
    } else if (this.playerPresence.mode === 'garrison') {
      this.playerPresence.footCommander.health = Math.min(
        this.playerPresence.footCommander.maxHealth,
        this.playerPresence.footCommander.health + 10 * dt
      );
    }

    // 7. Enemy AI Skirmish Behavior (Spawns units and assaults player base periodically)
    this.enemySpawnTimer += dt;
    if (this.enemySpawnTimer > 18.0) {
      this.enemySpawnTimer = 0;
      const enemyWf = this.buildings.find(b => b.isEnemy && b.defId.includes('war_factory'));
      if (enemyWf) {
        const eTypes = ['china_battlemaster', 'china_overlord', 'usa_crusader', 'gla_technical'];
        const ePick = eTypes[Math.floor(Math.random() * eTypes.length)];
        const newEnemy = this.spawnUnit(ePick, enemyWf.x - 40, enemyWf.y + 20, true);
        if (newEnemy) {
          // Send wave to assault player command center
          const playerCc = this.buildings.find(b => !b.isEnemy && b.defId.includes('command_center'));
          if (playerCc) {
            newEnemy.targetX = playerCc.x + Math.random() * 80 - 40;
            newEnemy.targetY = playerCc.y + Math.random() * 80 - 40;
            newEnemy.targetBuildingId = playerCc.id;
          }
          this.log(`[INTEL ALERT] Hostile reinforcements detected assembling in sector 9!`);
        }
      }
    }

    // 8. Update Real-Time Atmospheric Aircraft (Vanguard-1)
    const jet = this.atmosphericPlane;
    jet.flightTimer += dt;
    if (jet.targetX !== null && jet.targetY !== null) {
      const dx = jet.targetX - jet.x;
      const dy = jet.targetY - jet.y;
      const dist = Math.hypot(dx, dy);
      const targetHeading = Math.atan2(dy, dx);
      let diff = targetHeading - jet.heading;
      while (diff > Math.PI) diff -= Math.PI * 2;
      while (diff < -Math.PI) diff += Math.PI * 2;
      jet.heading += Math.max(-2.5 * dt, Math.min(2.5 * dt, diff * 3.5 * dt));
      jet.bank = Math.max(-0.65, Math.min(0.65, diff * 1.6));
      jet.speed = 340;
      if (dist < 45) {
        if (jet.isAirstrike) {
          jet.isAirstrike = false;
          jet.targetX = null;
          jet.targetY = null;
          this.addCommsMessage('Vanguard-1', 'Flight Lead', 'Target sector scorched! Climbing back to high-altitude patrol vector.', 'CH-2 AIR WING');
        } else {
          jet.targetX = null;
          jet.targetY = null;
        }
      }
    } else {
      // Continuous patrol orbit across the globe
      jet.heading += 0.22 * dt;
      jet.bank = 0.16;
      jet.speed = 220;
    }
    jet.x = (jet.x + Math.cos(jet.heading) * jet.speed * dt + 1400) % 1400;
    jet.y = (jet.y + Math.sin(jet.heading) * jet.speed * dt + 1000) % 1000;

    this.onStateChange?.();
  }

  private fireProjectile(unit: LiveUnit, targetX: number, targetY: number) {
    if (unit.faction === 'armada') {
      soundManager.playLaser();
    } else if (unit.name.includes('Missile') || unit.name.includes('SCUD') || unit.name.includes('Humvee')) {
      soundManager.playMissile();
    } else {
      soundManager.playCannonShot();
    }

    this.projectiles.push({
      id: this.nextProjId++,
      startX: unit.x,
      startY: unit.y,
      currentX: unit.x,
      currentY: unit.y,
      targetX,
      targetY,
      speed: 400,
      damage: unit.damage,
      isEnemy: unit.isEnemy,
      type: unit.faction === 'armada' ? 'laser' : unit.name.includes('Missile') ? 'missile' : 'cannon',
      progress: 0,
    });

    // Muzzle flash visual
    this.visualEffects.push({
      id: this.nextFxId++,
      x: unit.x + Math.cos(unit.turretHeading) * 18,
      y: unit.y + Math.sin(unit.turretHeading) * 18,
      type: 'muzzle',
      duration: 0.12,
      elapsed: 0,
      radius: 14,
    });
  }

  public log(msg: string) {
    this.eventLog.unshift(msg);
    if (this.eventLog.length > 30) this.eventLog.pop();
    this.onLogMessage?.(msg);
  }
}
