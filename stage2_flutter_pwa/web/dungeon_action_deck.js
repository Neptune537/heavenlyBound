/**
 * Seraphim Unbound: Dungeon Action Deck Engine (5v5v5v5 Scalable Realms)
 * 
 * Replaces fixed MMO hotbars with a living, adaptive action card ecosystem:
 * - 40-Card Player Action Deck with 5-Card Dynamic Hand (Draw -> Play in 3D -> Discard -> Recycle)
 * - Timeline Marker System (0s, 15s, 30s, 45s, 60s) triggering automatic draw & dungeon events
 * - Living Dungeon Room Decks (Encounter, Trap, Hazard, Boss decks) with reactive triggers
 * - Gear as Cards: Equipping gear injects cards & passive traits into the draw pile
 * - Scalable 5v5v5v5 4-Faction Realm Averments (Abyssal Tide, Infernal Forge, Void Stalkers, Iron Bastion)
 */

class DungeonActionDeckEngine {
  constructor(operativeId = 'tritonSama', faction = 'ABYSSAL_TIDE', options = {}) {
    this.operativeId = operativeId;
    this.faction = faction; // ABYSSAL_TIDE, INFERNAL_FORGE, VOID_STALKERS, IRON_BASTION
    this.options = options;

    // --- TIMELINE MARKER SYSTEM (Cycle: 60s in 15s intervals) ---
    this.timeline = {
      currentTime: 0,
      interval: 15,
      cycleLength: 60,
      activeMarkerIndex: 0,
      markers: [0, 15, 30, 45, 60],
      markerLogs: []
    };

    // --- AUTOMATIC DICE ROLL DRAW TIMER ---
    this.diceTimer = {
      currentRoll: 20,     // 20s fixed interval
      timeRemaining: 20,   // counts down continuously
      totalDraws: 0,
      lastD6: null         // last D6 result (null until first fire)
    };

    // --- YU-GI-OH! REAL-TIME CHAIN ENGINE (Chainbreak) ---
    this.chain = {
      isOpen: false,
      windowRemaining: 0,
      maxWindow: 5.0,      // 5.0s tactical response window
      links: [],           // Stack of { linkNumber, owner, card, target, negated }
      hardCap: 5,          // Max 5 links per chain
      isResolving: false,
      lastResolved: []
    };

    // --- PLAYER ACTION DECK & HAND ---
    // --- 40-CARD MINIMUM DECK RULE ---
    this.minDeckSize = 40;
    this.maxDeckSize = 60;

    this.handSize = 5;
    this.maxHandSize = 7;
    this.energy = 100;
    this.maxEnergy = 100;
    this.cp = 10;          // Chain Points
    this.maxCp = 10;
    this.equippedGear = [];
    this.activeEnhancements = []; // Active Enhancements/Armor/Abilities boosting character
    this.maxActiveEnhancements = 3;

    // Master Card Library: Cards are Enhancements, Armor & Abilities that boost ATK/DEF and empower physical moves
    this.cardLibrary = [
      { 
        id: 'ACT_01', 
        name: 'Azure Dragon Blade Infusion', 
        category: 'WEAPON',
        type: 'Weapon', 
        spell_speed: 1, 
        cost: 15, 
        cp: 1, 
        power: 650, 
        atkBonus: 340, 
        defBonus: 120, 
        strikeCharges: 5,
        strikeMoveName: 'Dragon Ascending Wave',
        element: 'WATER', 
        elementEffect: 'WATER_DRAGON_WAVE',
        desc: 'Speed 1 Weapon: +340 ATK / +120 DEF. Equips Azure Glaive blade, empowering strikes with soaring water dragon waves.' 
      },
      { 
        id: 'ACT_02', 
        name: 'Crimson Flare Dragon Armor', 
        category: 'ARMOR',
        type: 'Spell', 
        spell_speed: 2, 
        cost: 20, 
        cp: 2, 
        power: 480, 
        atkBonus: 280, 
        defBonus: 320, 
        strikeCharges: 4,
        strikeMoveName: 'Fire Dash Piercer',
        element: 'FIRE', 
        elementEffect: 'FLAME_IGNITE',
        desc: 'Speed 2 Armor: +280 ATK / +320 DEF. Ignites strikes with scorching flame trails that burn enemies.' 
      },
      { 
        id: 'ACT_03', 
        name: 'Aether Bastion Shield Barrier', 
        category: 'ARMOR',
        type: 'Trap', 
        spell_speed: 2, 
        cost: 25, 
        cp: 2, 
        power: 500, 
        atkBonus: 80, 
        defBonus: 580, 
        strikeCharges: 6,
        strikeMoveName: 'Bastion Kinetic Slam',
        element: 'EARTH', 
        elementEffect: 'AETHER_BARRIER',
        desc: 'Speed 2 Armor: +80 ATK / +580 DEF. Projects kinetic barrier, converting strikes into defensive shield bashes.' 
      },
      { 
        id: 'ACT_04', 
        name: 'Tempest Gale Blade Stance', 
        category: 'WEAPON',
        type: 'Weapon', 
        spell_speed: 1, 
        cost: 30, 
        cp: 2, 
        power: 740, 
        atkBonus: 390, 
        defBonus: 140, 
        strikeCharges: 4,
        strikeMoveName: 'Whirlwind Cleave Strike',
        element: 'WIND', 
        elementEffect: 'TEMPEST_CLEAVE',
        desc: 'Speed 1 Weapon: +390 ATK / +140 DEF. Equips Gale Greatsword, unlocking 360-degree tempest whirlwind cleaves.' 
      },
      { 
        id: 'ACT_05', 
        name: 'Sacred Chi Rejuvenation Aura', 
        category: 'ABILITY',
        type: 'Spell', 
        spell_speed: 2, 
        cost: 35, 
        cp: 2, 
        power: 850, 
        atkBonus: 120, 
        defBonus: 380, 
        strikeCharges: 5,
        strikeMoveName: 'Chi Palm Surge',
        element: 'WATER', 
        elementEffect: 'CHI_SURGE',
        desc: 'Speed 2 Ability: +120 ATK / +380 DEF. Purges debuffs, restores 850 HP, and channels chi on strikes.' 
      },
      { 
        id: 'ACT_06', 
        name: 'Thunder God Pulse Infusion', 
        category: 'PROJECTILE',
        type: 'Spell', 
        spell_speed: 2, 
        cost: 15, 
        cp: 1, 
        power: 300, 
        atkBonus: 310, 
        defBonus: 200, 
        strikeCharges: 4,
        strikeMoveName: 'Thunder Disruptor Thrust',
        element: 'LIGHTNING', 
        elementEffect: 'LIGHTNING_DISRUPT',
        desc: 'Speed 2 Projectile: +310 ATK / +200 DEF. Unlocks ranged projectile blasts and click-and-hold energy charging.' 
      },
      { 
        id: 'ACT_07', 
        name: 'Cataclysmic Tidal Titan Armor', 
        category: 'ARMOR',
        type: 'Spell', 
        spell_speed: 3, 
        cost: 60, 
        cp: 4, 
        power: 1850, 
        atkBonus: 460, 
        defBonus: 620, 
        strikeCharges: 3,
        strikeMoveName: 'Tidal Vortex Finisher',
        element: 'WATER', 
        elementEffect: 'TIDAL_VORTEX',
        desc: 'Speed 3 Titan Armor: +460 ATK / +620 DEF. Closes chain! Strikes unleash titanic oceanic tidal vortexes.' 
      },
      { 
        id: 'ACT_08', 
        name: 'Infernal Spikes Repulsion Stance', 
        category: 'STANCE',
        type: 'Trap', 
        spell_speed: 2, 
        cost: 20, 
        cp: 2, 
        power: 580, 
        atkBonus: 220, 
        defBonus: 480, 
        strikeCharges: 5,
        strikeMoveName: 'Infernal Counter Parry',
        element: 'FIRE', 
        elementEffect: 'INFERNAL_REFLECT',
        desc: 'Speed 2 Stance: +220 ATK / +480 DEF. Reflects 50% damage back to attacker on every strike impact.' 
      },
      { 
        id: 'ACT_09', 
        name: 'Void Shadow Step Mastery', 
        category: 'ABILITY',
        type: 'Spell', 
        spell_speed: 2, 
        cost: 25, 
        cp: 2, 
        power: 520, 
        atkBonus: 440, 
        defBonus: 100, 
        strikeCharges: 3,
        strikeMoveName: 'Void Ambush Finisher',
        element: 'SHADOW', 
        elementEffect: 'VOID_SHADOW_STEP',
        desc: 'Speed 2 Ability: +440 ATK / +100 DEF. Grants 100% Critical Strike and teleport dash on combo finisher.' 
      },
      { 
        id: 'ACT_10', 
        name: 'Seraphic Chain Breaker Aegis', 
        category: 'ARMOR',
        type: 'Trap', 
        spell_speed: 3, 
        cost: 30, 
        cp: 3, 
        power: 600, 
        atkBonus: 200, 
        defBonus: 650, 
        strikeCharges: 4,
        strikeMoveName: 'Negation Shockwave Blast',
        element: 'LIGHTNING', 
        elementEffect: 'SERAPHIC_NEGATE',
        desc: 'Speed 3 Counter Armor: +200 ATK / +650 DEF. Negates previous chain link, closes chain, wards character.' 
      },
      {
        id: 'ACT_11',
        name: 'Infernal Hellfire Rune Trap',
        category: 'TRAP',
        type: 'Trap',
        spell_speed: 2,
        cost: 20,
        cp: 1,
        power: 750,
        atkBonus: 320,
        defBonus: 260,
        strikeCharges: 4,
        strikeMoveName: 'Hellfire Detonation Blast',
        element: 'FIRE',
        elementEffect: 'HELLFIRE_BURN',
        desc: 'Speed 2 Trap: Drag onto arena floor to arm a 3.8m proximity trap. Detonates when enemy steps near for 750 Fire DMG!'
      },
      {
        id: 'ACT_12',
        name: 'Cryo Frost Spire Snare Trap',
        category: 'TRAP',
        type: 'Trap',
        spell_speed: 2,
        cost: 25,
        cp: 2,
        power: 680,
        atkBonus: 190,
        defBonus: 430,
        strikeCharges: 4,
        strikeMoveName: 'Cryo Spire Freezing Blast',
        element: 'WATER',
        elementEffect: 'CRYO_FREEZE',
        desc: 'Speed 2 Trap: Drag onto arena floor to arm a 3.8m proximity snare. Freezes enemies and blasts 680 Cryo DMG!'
      },
      {
        id: 'ACT_13',
        name: 'Thunder Shock Mine Trap',
        category: 'TRAP',
        type: 'Trap',
        spell_speed: 3,
        cost: 30,
        cp: 2,
        power: 880,
        atkBonus: 360,
        defBonus: 340,
        strikeCharges: 5,
        strikeMoveName: 'Thunder Discharge Shockwave',
        element: 'LIGHTNING',
        elementEffect: 'LIGHTNING_DISRUPT',
        desc: 'Speed 3 Counter Trap: Drag onto floor to arm a 3.8m high-voltage mine. Detonates for 880 Lightning DMG & Stun!'
      }
    ];

    // Build initial 40-card draw pile
    this.drawPile = [];
    this.discardPile = [];
    this.activeHand = [];
    this.buildPlayerDeck();
    if (!this.options || !this.options.startEmptyHand) {
      this.drawHand();
    }
    this.rollNextDrawTimer();

    // --- LIVING DUNGEON ROOM DECKS ---
    this.dungeonRoomDeck = [
      { id: 'DUNG_TRAP_01', name: 'Spike Pit Activation', type: 'TRAP', trigger: 'PLAYER_MOVE', condition: 'Proximity < 4m', outcome: 'Deals 450 Physical bleed damage' },
      { id: 'DUNG_HAZARD_01', name: 'Poison Cloud Miasma', type: 'HAZARD', trigger: 'TIMELINE_30S', condition: 'Every 30s', outcome: 'Spawns 8m poison fog field dealing 180 dmg/sec' },
      { id: 'DUNG_ENCOUNTER_01', name: 'Summon Boar Fiend Grunts', type: 'ENCOUNTER', trigger: 'DOOR_BREACH', condition: 'Room Entered', outcome: 'Spawns 3 Minion Grunts with cleavers' },
      { id: 'DUNG_LOCK_01', name: 'Infernal Gate Lock', type: 'ENVIRONMENT', trigger: 'BOSS_AGGRO', condition: 'Boss HP < 80%', outcome: 'Locks chamber exit with Hellfire barrier' },
      { id: 'DUNG_BOSS_01', name: 'Hellfire Ground Stomp', type: 'BOSS_SPECIAL', trigger: 'TIMELINE_45S', condition: 'Overlord Threat > 50%', outcome: 'Telegraphs 8.5m ground stomp ring' }
    ];
    this.activeRoomHazards = [];

    // --- 5v5v5v5 SCALABLE REALM AVERMENTS (4 Factions) ---
    this.realmBattlefield = {
      name: 'Demon Bull Temple // Grand Faction Averment',
      factions: {
        ABYSSAL_TIDE: { score: 1450, controlledZones: 2, operatives: 5, color: '#38bdf8' },
        INFERNAL_FORGE: { score: 1320, controlledZones: 1, operatives: 5, color: '#ef4444' },
        VOID_STALKERS: { score: 1180, controlledZones: 1, operatives: 5, color: '#a855f7' },
        IRON_BASTION: { score: 1290, controlledZones: 1, operatives: 5, color: '#f59e0b' }
      }
    };
  }

  // --- BARE-FIST MATCH START (START WITHOUT WEAPONS, ARMOR, ABILITIES, OR PROJECTILES) ---
  startMatchEmptyHand() {
    this.activeHand = [];
    this.discardPile = [];
    this.drawPile = [];
    this.activeEnhancements = [];
    this.buildPlayerDeck();
    this.rollNextDrawTimer();
    this.chain = {
      isOpen: false,
      windowRemaining: 0,
      maxWindow: 5.0,
      links: [],
      hardCap: 5,
      isResolving: false,
      lastResolved: []
    };
    return {
      activeHandCount: 0,
      drawPileCount: this.drawPile.length,
      isBareFist: true
    };
  }

  // --- EQUIPMENT & ACTION CLASSIFICATION FROM HAND ---
  isWeaponCard(card) {
    if (!card) return false;
    if (card.category === 'WEAPON' || card.type === 'Weapon') return true;
    const n = (card.name || '').toLowerCase();
    return n.includes('blade') || n.includes('glaive') || n.includes('sword') || n.includes('spear') || n.includes('axe') || n.includes('dagger');
  }

  isArmorCard(card) {
    if (!card) return false;
    if (card.category === 'ARMOR') return true;
    const n = (card.name || '').toLowerCase();
    return n.includes('armor') || n.includes('shield') || n.includes('barrier') || n.includes('aegis') || n.includes('bulwark');
  }

  isAbilityCard(card) {
    if (!card) return false;
    if (card.category === 'ABILITY' || card.type === 'Spell') return true;
    const n = (card.name || '').toLowerCase();
    return n.includes('aura') || n.includes('mastery') || n.includes('kick') || n.includes('vortex') || n.includes('step') || n.includes('surge');
  }

  isProjectileCard(card) {
    if (!card) return false;
    if (card.category === 'PROJECTILE' || card.elementEffect === 'LIGHTNING_DISRUPT') return true;
    const n = (card.name || '').toLowerCase();
    return n.includes('pulse') || n.includes('blast') || n.includes('wave') || n.includes('infusion') || n.includes('discharge') || n.includes('projectile');
  }

  hasWeaponInHand() {
    return this.activeHand.some(card => this.isWeaponCard(card));
  }

  hasArmorInHand() {
    return this.activeHand.some(card => this.isArmorCard(card));
  }

  hasAbilityInHand() {
    return this.activeHand.some(card => this.isAbilityCard(card));
  }

  hasProjectileInHand() {
    return this.activeHand.some(card => this.isProjectileCard(card));
  }

  getEquipmentStateFromHand() {
    const weapons = this.activeHand.filter(c => this.isWeaponCard(c));
    const armors = this.activeHand.filter(c => this.isArmorCard(c));
    const abilities = this.activeHand.filter(c => this.isAbilityCard(c));
    const projectiles = this.activeHand.filter(c => this.isProjectileCard(c));
    const hasWeapon = weapons.length > 0;
    return {
      hasWeapon,
      weapons,
      hasArmor: armors.length > 0,
      armors,
      hasAbility: abilities.length > 0,
      abilities,
      hasProjectile: projectiles.length > 0,
      projectiles,
      isBareFist: !hasWeapon
    };
  }

  // --- AUTOMATIC DICE ROLL DRAW TIMER (20s countdown → D6 draw table) ---
  // D6 result: 1–2 = no draw, 3–5 = draw 1, 6 = draw 2
  rollNextDrawTimer() {
    this.diceTimer.currentRoll = 20; // fixed 20s interval
    this.diceTimer.timeRemaining = 20;
    this.diceTimer.lastD6 = null;    // will be set when timer fires
    return 20;
  }

  tickDiceTimer(dt = 0.016) {
    this.diceTimer.timeRemaining -= dt;
    if (this.diceTimer.timeRemaining <= 0) {
      if (this.activeHand.length >= this.maxHandSize) {
        this.diceTimer.timeRemaining = 0;
        this.diceTimer.readyDrawAvailable = true;
        return { drewCard: null, handFull: true, ready: true };
      }
      // Roll D6 to determine draw outcome
      const d6 = Math.floor(Math.random() * 6) + 1;
      this.diceTimer.lastD6 = d6;
      let drawCount = 0;
      if (d6 >= 3 && d6 <= 5) drawCount = 1;
      else if (d6 === 6) drawCount = 2;
      // else d6 1–2: no draw

      // If hand is empty (unarmed start), guarantee at least 1 card draw so player is never stuck
      if (this.activeHand.length === 0 && drawCount === 0) {
        drawCount = 1;
      }

      let drawnCard = null;
      for (let i = 0; i < drawCount; i++) {
        if (this.activeHand.length < this.maxHandSize) {
          const card = this.drawCard();
          if (card) { this.activeHand.push(card); drawnCard = card; }
        }
      }
      this.diceTimer.totalDraws += drawCount;
      this.diceTimer.readyDrawAvailable = false;
      const nextRoll = this.rollNextDrawTimer();
      return {
        drewCard: drawnCard,
        drawCount,
        d6Result: d6,
        nextRoll,
        totalDraws: this.diceTimer.totalDraws
      };
    }
    return null;
  }

  // --- REAL-TIME YU-GI-OH! CHAIN MECHANIC ---
  declareChainLink(owner, card, target = 'boss') {
    if (this.chain.links.length > 0) {
      const topLink = this.chain.links[this.chain.links.length - 1];
      if (topLink.card.spell_speed === 3) {
        return { success: false, reason: 'SPEED_3_CLOSES_CHAIN' };
      }
      if (card.spell_speed < 2) {
        return { success: false, reason: 'CANNOT_CHAIN_SPEED_1' };
      }
    }

    const linkNumber = this.chain.links.length + 1;
    const link = {
      linkNumber,
      owner,
      card,
      target,
      negated: false
    };

    this.chain.links.push(link);
    this.chain.isOpen = true;
    this.chain.windowRemaining = this.chain.maxWindow; // Full 5.0-second tactical response window per declared link

    const autoClose = card.spell_speed === 3 || this.chain.links.length >= this.chain.hardCap;
    return {
      success: true,
      link,
      chainLength: this.chain.links.length,
      autoClose
    };
  }

  tickChain(dt = 0.016) {
    if (!this.chain.isOpen) return null;
    this.chain.windowRemaining -= dt;
    if (this.chain.windowRemaining <= 0) {
      return { autoResolve: true, links: this.chain.links };
    }
    return {
      windowRemaining: this.chain.windowRemaining,
      windowProgress: Math.max(0, this.chain.windowRemaining / this.chain.maxWindow)
    };
  }

  resolveChain() {
    if (this.chain.links.length === 0) return [];
    this.chain.isResolving = true;

    const reversed = [ ...this.chain.links ].reverse();
    const resolutionSequence = [];
    let pendingNegation = false;

    reversed.forEach((item, index) => {
      const cloned = { ...item, resolveOrder: index + 1 };
      if (pendingNegation && cloned.card.spell_speed !== 3) {
        cloned.negated = true;
        pendingNegation = false;
      }
      if (cloned.card.name.includes('Breaker') || cloned.card.id === 'ACT_10') {
        pendingNegation = true;
      }
      resolutionSequence.push(cloned);
    });

    this.chain.lastResolved = resolutionSequence;
    this.chain.links = [];
    this.chain.isOpen = false;
    this.chain.isResolving = false;
    this.chain.windowRemaining = 0;

    return resolutionSequence;
  }

  passChain() {
    if (!this.chain.isOpen) return [];
    return this.resolveChain();
  }

  // --- 40-Card Minimum Deck Validation Rule ---
  validateDeck(deck = null) {
    const totalCards = deck ? deck.length : (this.drawPile.length + this.activeHand.length + this.discardPile.length);
    if (totalCards < this.minDeckSize) {
      return {
        valid: false,
        reason: 'DECK_BELOW_MINIMUM',
        currentCount: totalCards,
        minRequired: this.minDeckSize,
        maxAllowed: this.maxDeckSize,
        message: `Standard Deck Rule: Deck must contain at least ${this.minDeckSize} cards! (Current: ${totalCards}/${this.minDeckSize})`
      };
    }
    return {
      valid: true,
      currentCount: totalCards,
      minRequired: this.minDeckSize,
      maxAllowed: this.maxDeckSize,
      status: 'STANDARD_COMPLIANT'
    };
  }

  // --- Deck Assembly & Gear Card Injection ---
  buildPlayerDeck() {
    this.drawPile = [];
    // Populate 40 cards by cycling thematic library
    for (let i = 0; i < 40; i++) {
      const template = this.cardLibrary[i % this.cardLibrary.length];
      this.drawPile.push({
        ...template,
        instanceId: `CRD_${Date.now()}_${i}`
      });
    }
    this.shuffle(this.drawPile);
  }

  // Equipping Gear injects new unique cards into the deck!
  equipGearCard(gearItem) {
    this.equippedGear.push(gearItem);
    // Inject gear's special card into the draw pile
    const specialCard = {
      id: `GEAR_CARD_${gearItem.id}`,
      name: `${gearItem.name} // Special Artefact`,
      category: 'ARMOR',
      type: 'GEAR_ABILITY',
      cost: gearItem.cost || 20,
      power: gearItem.power || 750,
      atkBonus: gearItem.atkBonus || 250,
      defBonus: gearItem.statBonus || 500,
      strikeCharges: 5,
      strikeMoveName: `${gearItem.name} Shock Strike`,
      element: gearItem.element || 'LIGHTNING',
      elementEffect: 'LIGHTNING_DISRUPT',
      desc: `Artefact Armor: +${gearItem.atkBonus || 250} ATK / +${gearItem.statBonus || 500} DEF. Imbues 5 strikes with relic shockwaves.`
    };
    this.drawPile.unshift(specialCard); // Push to top of draw pile for immediate accessibility
    return specialCard;
  }

  // --- Active Enhancement, Armor & Stance Management ---
  applyEnhancement(card) {
    const enhancement = {
      id: card.id,
      name: card.name,
      category: card.category || 'ENHANCEMENT',
      atkBonus: card.atkBonus || Math.round((card.power || 400) * 0.5),
      defBonus: card.defBonus || Math.round((card.power || 400) * 0.4),
      strikeCharges: card.strikeCharges || 4,
      chargesRemaining: card.strikeCharges || 4,
      strikeMoveName: card.strikeMoveName || card.name,
      element: card.element || 'WATER',
      elementEffect: card.elementEffect || 'WATER_DRAGON_WAVE',
      appliedAt: Date.now()
    };

    if (this.activeEnhancements.length >= this.maxActiveEnhancements) {
      this.activeEnhancements.shift(); // Drop oldest active enhancement
    }
    this.activeEnhancements.push(enhancement);
    return enhancement;
  }

  getActiveStatBonuses() {
    let bonusAtk = 0;
    let bonusDef = 0;
    this.activeEnhancements.forEach(enh => {
      bonusAtk += (enh.atkBonus || 0);
      bonusDef += (enh.defBonus || 0);
    });
    // If no enhancements explicitly socketed yet, provide passive card resonance from cards held in hand
    if (this.activeEnhancements.length === 0 && this.activeHand && this.activeHand.length > 0) {
      this.activeHand.forEach(c => {
        bonusAtk += Math.round((c.atkBonus || c.power || 200) * 0.5);
        bonusDef += Math.round((c.defBonus || c.power || 200) * 0.5);
      });
    }
    return { bonusAtk, bonusDef, activeCount: this.activeEnhancements.length, isHandPassive: (this.activeEnhancements.length === 0 && this.activeHand && this.activeHand.length > 0) };
  }

  consumeStrikeCharge() {
    const consumed = [];
    this.activeEnhancements.forEach(enh => {
      if (enh.chargesRemaining > 0) {
        enh.chargesRemaining--;
        consumed.push({
          id: enh.id,
          name: enh.name,
          move: enh.strikeMoveName,
          effect: enh.elementEffect,
          element: enh.element,
          atkBonus: enh.atkBonus,
          defBonus: enh.defBonus,
          chargesRemaining: enh.chargesRemaining
        });
      }
    });
    // Remove depleted enhancements
    this.activeEnhancements = this.activeEnhancements.filter(enh => enh.chargesRemaining > 0);
    return consumed;
  }

  shuffle(array) {
    for (let i = array.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [array[i], array[j]] = [array[j], array[i]];
    }
  }

  drawCard() {
    if (this.drawPile.length === 0) {
      if (this.discardPile.length === 0) return null;
      // Reshuffle discard into draw pile
      this.drawPile = [ ...this.discardPile ];
      this.discardPile = [];
      this.shuffle(this.drawPile);
    }
    return this.drawPile.shift();
  }

  drawHand() {
    while (this.activeHand.length < this.handSize) {
      const card = this.drawCard();
      if (!card) break;
      this.activeHand.push(card);
    }
  }

  // --- Playing an Action Card from Hand ---
  playCard(handSlotIndex, target = 'boss', immediateDraw = true) {
    if (handSlotIndex < 0 || handSlotIndex >= this.activeHand.length) {
      return { success: false, reason: 'INVALID_SLOT' };
    }

    const card = this.activeHand[handSlotIndex];
    if (this.energy < card.cost) {
      return { success: false, reason: 'INSUFFICIENT_ENERGY', cost: card.cost, currentEnergy: this.energy };
    }

    // Deduct energy & CP
    this.energy -= card.cost;
    this.cp = Math.max(0, this.cp - (card.cp || 1));

    // Remove from hand -> Discard Pile
    this.activeHand.splice(handSlotIndex, 1);
    this.discardPile.push(card);

    // Declare Chain Link (Yu-Gi-Oh! system)
    const chainRes = this.declareChainLink('P1', card, target);

    let newCard = null;
    if (immediateDraw) {
      newCard = this.drawCard();
      if (newCard) {
        this.activeHand.splice(handSlotIndex, 0, newCard);
      }
    } else if (this.diceTimer && this.diceTimer.readyDrawAvailable) {
      newCard = this.drawCard();
      if (newCard) {
        this.activeHand.push(newCard);
      }
      this.diceTimer.readyDrawAvailable = false;
      this.rollNextDrawTimer();
    }

    // Passive energy & CP recharge
    this.energy = Math.min(this.maxEnergy, this.energy + 5);
    this.cp = Math.min(this.maxCp, this.cp + 1);

    return {
      success: true,
      playedCard: card,
      target,
      chainResult: chainRes,
      newCardDrawn: newCard,
      remainingDeckCount: this.drawPile.length,
      discardCount: this.discardPile.length,
      currentEnergy: this.energy,
      currentCp: this.cp
    };
  }

  // --- Drag-and-Drop Proximity Trap Arming ---
  armProximityTrap(handSlotIndex, x, z, immediateDraw = true) {
    if (handSlotIndex < 0 || handSlotIndex >= this.activeHand.length) {
      return { success: false, reason: 'INVALID_SLOT' };
    }

    const card = this.activeHand[handSlotIndex];
    if (this.energy < card.cost) {
      return { success: false, reason: 'INSUFFICIENT_ENERGY', cost: card.cost, currentEnergy: this.energy };
    }

    // Deduct energy & CP
    this.energy -= card.cost;
    this.cp = Math.max(0, this.cp - (card.cp || 1));

    // Remove from hand -> Discard Pile
    this.activeHand.splice(handSlotIndex, 1);
    this.discardPile.push(card);

    const trapData = {
      id: `TRAP_${Date.now()}_${Math.floor(Math.random() * 1000)}`,
      card,
      x: Number(x) || 0,
      z: Number(z) || 0,
      radius: 3.8,
      damage: card.power || ((card.atkBonus || 250) + (card.defBonus || 300)),
      element: card.element || 'FIRE',
      name: card.name
    };

    let newCard = null;
    if (immediateDraw) {
      newCard = this.drawCard();
      if (newCard) {
        this.activeHand.splice(handSlotIndex, 0, newCard);
      }
    } else if (this.diceTimer && this.diceTimer.readyDrawAvailable) {
      newCard = this.drawCard();
      if (newCard) {
        this.activeHand.push(newCard);
      }
      this.diceTimer.readyDrawAvailable = false;
      this.rollNextDrawTimer();
    }

    return {
      success: true,
      trap: trapData,
      playedCard: card,
      newCardDrawn: newCard,
      currentEnergy: this.energy,
      currentCp: this.cp
    };
  }

  // --- Timeline Marker Ticking (0s -> 15s -> 30s -> 45s -> 60s) ---
  tickTimeline(elapsedSec = 1) {
    this.timeline.currentTime += elapsedSec;
    const currentSecondInCycle = Math.floor(this.timeline.currentTime) % this.timeline.cycleLength;

    // Check if we crossed a 15-second marker
    const markerIndex = Math.floor(currentSecondInCycle / this.timeline.interval);
    let markerEvent = null;

    if (markerIndex !== this.timeline.activeMarkerIndex) {
      this.timeline.activeMarkerIndex = markerIndex;
      const markerTime = markerIndex * this.timeline.interval;

      // 1. Player benefit: Automatic energy burst & tactical redraw option
      this.energy = Math.min(this.maxEnergy, this.energy + 25);

      // 2. Dungeon Room Draws Event Card!
      const dungeonCard = this.dungeonRoomDeck[Math.floor(Math.random() * this.dungeonRoomDeck.length)];
      this.activeRoomHazards.push({
        ...dungeonCard,
        spawnTime: this.timeline.currentTime
      });

      markerEvent = {
        markerTime: `${markerTime}s`,
        playerBonus: '+25 Energy Recharged',
        dungeonDraw: dungeonCard
      };
      this.timeline.markerLogs.unshift(markerEvent);
    }

    return {
      currentCycleTime: currentSecondInCycle,
      markerEvent
    };
  }

  // --- 5v5v5v5 Faction Score Tick ---
  tickFactionAverment() {
    Object.keys(this.realmBattlefield.factions).forEach(key => {
      const f = this.realmBattlefield.factions[key];
      f.score += f.controlledZones * 10;
    });
    return this.realmBattlefield;
  }
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = { DungeonActionDeckEngine };
}
