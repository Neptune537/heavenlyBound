/**
 * Seraphim Unbound: Dungeon Heart & Edge Governor Simulation Engine
 * Hybrid Edge-Computing Node for Mobile & In-Vehicle Realms.
 * 
 * Supports:
 * - Persistent Dungeon Heart state (Volcano, Sky, Lake, Mountain biomes)
 * - Offline/Away simulation & resource ticking (Darksteel, Celestial Essence, Chi Orbs)
 * - Edge Governor AI for live remote defense against incoming raiders
 * - Tamper-evident event sourcing ledger with replay capability
 */

const crypto = typeof require !== 'undefined' ? require('crypto') : null;

class DungeonHeartEngine {
  constructor(operativeId = 'tritonSama', initialBiome = 'INFERNAL_VOLCANO') {
    this.operativeId = operativeId;
    this.biome = initialBiome;
    this.createdAt = new Date().toISOString();
    this.lastTickTime = Date.now();

    // Dungeon Heart Core Metrics
    this.heart = {
      level: 4,
      coreHp: 18500,
      maxCoreHp: 18500,
      shieldIntegrity: 7200,
      maxShieldIntegrity: 7200,
      chiResonance: 1.35, // Multiplier for defenses & yields
      status: 'PEACEFUL'  // 'PEACEFUL', 'INTRUSION_DETECTED', 'ACTIVE_RAID', 'OVERLOAD'
    };

    // Edge-Simulated Resource Vault
    this.resources = {
      darksteelOre: 4250,
      celestialEssence: 1820,
      dragonfireIngots: 340,
      chiOrbs: 115,
      productionRatePerMin: {
        darksteelOre: 45,
        celestialEssence: 18,
        dragonfireIngots: 4,
        chiOrbs: 1.5
      }
    };

    // Defensive Roster & Traps
    this.traps = [
      { id: 'TRAP_FLAME_01', name: 'Infernal Flame Jet', tier: 3, hp: 3500, maxHp: 3500, ready: true, damage: 680, element: 'FIRE' },
      { id: 'TRAP_SPIKE_01', name: 'Darksteel Spike Pit', tier: 2, hp: 2800, maxHp: 2800, ready: true, damage: 450, element: 'PHYSICAL' },
      { id: 'TRAP_FROST_01', name: 'Abyssal Frost Glyph', tier: 3, hp: 3000, maxHp: 3000, ready: true, damage: 520, element: 'WATER' }
    ];

    // NPC Guardians (Simulated AI Units)
    this.guardians = [
      { id: 'GUARD_01', name: 'Boar Fiend Vanguard', tier: 3, hp: 8200, maxHp: 8200, atk: 480, status: 'PATROLLING' },
      { id: 'GUARD_02', name: 'Obsidian Earth Golem', tier: 4, hp: 16500, maxHp: 16500, atk: 850, status: 'STANDBY' },
      { id: 'GUARD_03', name: 'Infernal Winged Wyvern', tier: 4, hp: 12000, maxHp: 12000, atk: 920, status: 'AERIAL_SCOUT' }
    ];

    // Append-Only Event Stream for Replay & Anti-Cheat Audits
    this.eventStream = [];
    this.recordEvent('HEART_INITIALIZED', {
      operativeId,
      biome: this.biome,
      level: this.heart.level
    });
  }

  // --- Cryptographic Hash for Event Stream Ledger ---
  generateHash(data, prevHash = '') {
    const raw = prevHash + JSON.stringify(data);
    if (crypto) {
      return crypto.createHash('sha256').update(raw).digest('hex').substring(0, 16);
    }
    // Browser fallback hash
    let hash = 0;
    for (let i = 0; i < raw.length; i++) {
      hash = ((hash << 5) - hash) + raw.charCodeAt(i);
      hash |= 0;
    }
    return Math.abs(hash).toString(16).padStart(16, '0');
  }

  // --- Append Event to Stream ---
  recordEvent(eventType, payload) {
    const prevHash = this.eventStream.length > 0 
      ? this.eventStream[this.eventStream.length - 1].hash 
      : 'GENESIS_HASH_0000';

    const event = {
      eventId: `EVT_${Date.now()}_${Math.random().toString(36).substring(2, 6)}`,
      type: eventType,
      timestamp: new Date().toISOString(),
      payload,
      prevHash,
      hash: ''
    };
    event.hash = this.generateHash(event, prevHash);
    this.eventStream.push(event);

    // Keep memory stream bounded to last 500 events
    if (this.eventStream.length > 500) {
      this.eventStream.shift();
    }
    return event;
  }

  // --- Edge Resource Simulation (Calculates yield for elapsed time) ---
  simulateTimeTick(currentTime = Date.now()) {
    const elapsedSeconds = Math.max(0, (currentTime - this.lastTickTime) / 1000);
    if (elapsedSeconds < 1) return { resourcesGained: {} };

    const elapsedMinutes = elapsedSeconds / 60;
    const resonance = this.heart.chiResonance;

    const gained = {
      darksteelOre: Math.floor(this.resources.productionRatePerMin.darksteelOre * elapsedMinutes * resonance),
      celestialEssence: Math.floor(this.resources.productionRatePerMin.celestialEssence * elapsedMinutes * resonance),
      dragonfireIngots: Math.floor(this.resources.productionRatePerMin.dragonfireIngots * elapsedMinutes * resonance),
      chiOrbs: +(this.resources.productionRatePerMin.chiOrbs * elapsedMinutes * resonance).toFixed(2)
    };

    this.resources.darksteelOre += gained.darksteelOre;
    this.resources.celestialEssence += gained.celestialEssence;
    this.resources.dragonfireIngots += gained.dragonfireIngots;
    this.resources.chiOrbs = +(this.resources.chiOrbs + gained.chiOrbs).toFixed(2);

    this.lastTickTime = currentTime;

    // Passive shield regeneration when peaceful
    if (this.heart.status === 'PEACEFUL' && this.heart.shieldIntegrity < this.heart.maxShieldIntegrity) {
      const shieldRegen = Math.min(this.heart.maxShieldIntegrity - this.heart.shieldIntegrity, Math.floor(elapsedSeconds * 12));
      this.heart.shieldIntegrity += shieldRegen;
    }

    return { elapsedSeconds, gained };
  }

  // --- Edge Governor AI: Live Remote Defense Decision Matrix ---
  evaluateRaidIncursion(attackerProfile) {
    this.heart.status = 'ACTIVE_RAID';
    const attackerName = attackerProfile.name || 'Unknown Raider';
    const attackerPower = attackerProfile.combatPower || 45000;
    const attackerElement = attackerProfile.element || 'WATER';

    const tacticalOrders = [];

    // 1. Tactical Trap Selection based on elemental counter
    if (attackerElement === 'WATER') {
      // Counter Water with Earth/Spike traps & Fire overcharge
      tacticalOrders.push({
        action: 'TRIGGER_TRAP',
        trapId: 'TRAP_SPIKE_01',
        detail: 'Deploy Darksteel Spike Pit (Physical breach against Water stance)',
        damage: 620
      });
    } else {
      tacticalOrders.push({
        action: 'TRIGGER_TRAP',
        trapId: 'TRAP_FLAME_01',
        detail: 'Trigger Infernal Flame Jet wall',
        damage: 680
      });
    }

    // 2. Tactical Guardian Deployment
    if (attackerPower > 50000) {
      tacticalOrders.push({
        action: 'DEPLOY_GUARDIAN',
        guardianId: 'GUARD_02',
        name: 'Obsidian Earth Golem',
        order: 'ENGAGE_HEAVY_VANGUARD',
        bonusDef: 350
      });
      tacticalOrders.push({
        action: 'AERIAL_INTERCEPT',
        guardianId: 'GUARD_03',
        name: 'Infernal Winged Wyvern',
        order: 'AIR_BOMBARDMENT',
        damage: 920
      });
    } else {
      tacticalOrders.push({
        action: 'DEPLOY_GUARDIAN',
        guardianId: 'GUARD_01',
        name: 'Boar Fiend Vanguard',
        order: 'FRONTLINE_CLEAVE',
        damage: 480
      });
    }

    // 3. Heart Core Shield Action
    const shieldAbsorb = Math.min(this.heart.shieldIntegrity, Math.floor(attackerPower * 0.08));
    this.heart.shieldIntegrity -= shieldAbsorb;
    tacticalOrders.push({
      action: 'DEFENSIVE_WARD',
      detail: `Heart Shield absorbed ${shieldAbsorb} incoming kinetic damage`,
      remainingShield: this.heart.shieldIntegrity
    });

    const dialogue = `[GOVERNOR TACTICAL RETORT] Intruder "${attackerName}" detected! Perimeter defenses engaged. Golem summoned to chokepoint!`;

    // Record Event
    this.recordEvent('RAID_DEFENSE_EXECUTED', {
      attacker: attackerName,
      attackerPower,
      tacticalOrders,
      remainingShield: this.heart.shieldIntegrity
    });

    return {
      defenseStatus: 'ENGAGED',
      dialogue,
      tacticalOrders,
      heartSnapshot: {
        coreHp: this.heart.coreHp,
        shieldIntegrity: this.heart.shieldIntegrity
      }
    };
  }

  // --- Manual/Glanceable Tactical Override ---
  executeTacticalOverride(commandType) {
    let result = {};
    if (commandType === 'FORTIFY_HEART') {
      const shieldBoost = 1500;
      this.heart.shieldIntegrity = Math.min(this.heart.maxShieldIntegrity, this.heart.shieldIntegrity + shieldBoost);
      result = { success: true, message: `Dungeon Heart reinforced! +${shieldBoost} Shield Integrity.` };
    } else if (commandType === 'OVERLOAD_TRAPS') {
      this.traps.forEach(t => t.damage = Math.floor(t.damage * 1.3));
      result = { success: true, message: 'All dungeon traps surged with Chi (+30% damage output)!' };
    } else if (commandType === 'DEPLOY_WYVERNS') {
      const wyvern = this.guardians.find(g => g.id === 'GUARD_03');
      if (wyvern) wyvern.status = 'ACTIVE_DEFENSE';
      result = { success: true, message: 'Infernal Winged Wyvern deployed to aerial intercept pattern!' };
    } else {
      result = { success: false, message: `Unknown command: ${commandType}` };
    }

    this.recordEvent('GOVERNOR_TACTICAL_OVERRIDE', { commandType, result });
    return result;
  }

  // --- Serialization Snapshot for Cloud Sync & Fallback ---
  exportSnapshot() {
    this.simulateTimeTick();
    return {
      version: '2.4.0',
      operativeId: this.operativeId,
      biome: this.biome,
      syncedAt: new Date().toISOString(),
      heart: { ...this.heart },
      resources: { ...this.resources },
      traps: [ ...this.traps ],
      guardians: [ ...this.guardians ],
      eventStreamLength: this.eventStream.length,
      latestEventHash: this.eventStream.length > 0 ? this.eventStream[this.eventStream.length - 1].hash : 'GENESIS'
    };
  }

  // --- Ingest Snapshot (Load from Cloud / Local Vault) ---
  importSnapshot(snapshot) {
    if (!snapshot || !snapshot.heart || !snapshot.resources) return false;
    this.operativeId = snapshot.operativeId || this.operativeId;
    this.biome = snapshot.biome || this.biome;
    this.heart = { ...snapshot.heart };
    this.resources = { ...snapshot.resources };
    if (snapshot.traps) this.traps = [ ...snapshot.traps ];
    if (snapshot.guardians) this.guardians = [ ...snapshot.guardians ];
    this.lastTickTime = Date.now();
    this.recordEvent('SNAPSHOT_RESTORED', { syncedAt: snapshot.syncedAt });
    return true;
  }
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = { DungeonHeartEngine };
}
