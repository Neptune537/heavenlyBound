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

export class CncGameStateEngine {
  public playerFaction: CncFaction = 'usa';
  public credits: number = 10000;
  public aetherCores: number = 420;
  public naniteAlloy: number = 850;
  public generalsXp: number = 2400;
  public generalsRank: number = 3;

  public units: LiveUnit[] = [];
  public buildings: LiveBuilding[] = [];
  public projectiles: Projectile[] = [];
  public visualEffects: VisualFx[] = [];
  public metalSpots: MetalResourceSpot[] = [];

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
    }

    this.log(`[BATTLEFIELD] Engagement zone loaded. Player Faction: ${pFaction.toUpperCase()}`);
  }

  public get primarySelectedUnit(): LiveUnit | null {
    return this.units.find(u => u.isSelected && !u.isEnemy && u.health > 0) || null;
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
      soundManager.playMissile();
      this.log(`[GENERALS POWER] A-10 Thunderbolt airstrike converging on target (${Math.round(targetX)}, ${Math.round(targetY)})!`);
      // Spawn multiple heavy missile strikes
      for (let i = -2; i <= 2; i++) {
        setTimeout(() => {
          this.triggerExplosion(targetX + i * 40, targetY + (Math.random() * 40 - 20), 80, 180);
          soundManager.playCannonShot();
        }, (i + 2) * 150);
      }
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

  // Manual weapon fire from First-Person cockpit
  public manualFirePrimary(aimAngle: number, pitchOffset: number = 0): boolean {
    const unit = this.primarySelectedUnit;
    if (!unit || unit.reloadCooldown > 0) return false;

    unit.reloadCooldown = unit.reloadTime;
    const fireDistance = unit.range * 1.3;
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
      speed: 480,
      damage: unit.damage * 1.25, // Bonus damage for manual first-person aiming!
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
        this.buildings.splice(i, 1);
      }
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
