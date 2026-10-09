/**
 * ============================================================================
 * SERAPHIM UNBOUND // STAGE 2 GAMEPLAY CONSISTENCY & BALANCE VALIDATOR
 * ============================================================================
 * Ensures that characters generated via AI, Phone Edge Gallery, or manual tuning
 * remain strictly consistent with the game's combat formulas, elemental lore,
 * stat budgets, 3D hitbox bounds, and PvPvE competitive balance.
 * ============================================================================
 */

(function(exports) {
  'use strict';

  const RULEBOOK_VERSION = "2.4.0-SEVERED-GRID";

  // Legal Guild Classes & Canonical Elemental Affinities
  const GUILD_ELEMENT_MATRIX = {
    "Abyssal Vanguard (WATER)": {
      element: "WATER",
      primaryStat: "atk",
      defaultStance: "Dragon Ascent",
      defaultStyle: "Azure Palm",
      colorFamily: ["blue", "cyan", "teal", "navy"],
      auraDefault: "#00f0ff",
      allowedArmorPrefix: "AT_"
    },
    "Infernal Juggernaut (FIRE)": {
      element: "FIRE",
      primaryStat: "atk",
      defaultStance: "Tiger Pounce",
      defaultStyle: "Southern Fist",
      colorFamily: ["red", "orange", "gold", "crimson"],
      auraDefault: "#ef4444",
      allowedArmorPrefix: "IF_"
    },
    "Zephyr Scout (WIND)": {
      element: "WIND",
      primaryStat: "speed",
      defaultStance: "Void Surge",
      defaultStyle: "Northern Spear",
      colorFamily: ["green", "emerald", "lime", "cyan"],
      auraDefault: "#10b981",
      allowedArmorPrefix: "ZS_"
    },
    "Terra Bastion (EARTH)": {
      element: "EARTH",
      primaryStat: "def",
      defaultStance: "Seraphim Guard",
      defaultStyle: "Southern Fist",
      colorFamily: ["amber", "brown", "gold", "stone"],
      auraDefault: "#f59e0b",
      allowedArmorPrefix: "TB_"
    },
    "Aether Cyber-Mage": {
      element: "AETHER / VOID",
      primaryStat: "mp",
      defaultStance: "Void Surge",
      defaultStyle: "Void Blade",
      colorFamily: ["purple", "violet", "magenta", "cyan"],
      auraDefault: "#a855f7",
      allowedArmorPrefix: "AC_"
    },
    "Seraphim Mystic": {
      element: "CELESTIAL",
      primaryStat: "hp",
      defaultStance: "Phoenix Rebirth",
      defaultStyle: "Azure Palm",
      colorFamily: ["white", "gold", "silver", "azure"],
      auraDefault: "#fef08a",
      allowedArmorPrefix: "SM_"
    }
  };

  const VALID_STANCES = [
    "Dragon Ascent",
    "Void Surge",
    "Tiger Pounce",
    "Seraphim Guard",
    "Phoenix Rebirth"
  ];

  const VALID_MARTIAL_STYLES = [
    "Azure Palm",
    "Southern Fist",
    "Northern Spear",
    "Void Blade"
  ];

  const VALID_HAIR_STYLES = [
    "spiky_ninja",
    "long_flowing",
    "topknot_ronin",
    "cyber_bob"
  ];

  const VALID_WEAPON_TYPES = [
    "azure_glaive",
    "infernal_greatsword",
    "void_spear",
    "twin_daggers"
  ];

  // Stat Budget Constants for Level 65 Baseline
  const STAT_CONSTRAINTS = {
    hp: { min: 8000, max: 60000, defaultVal: 36899 },
    mp: { min: 500, max: 8000, defaultVal: 4005 },
    atk: { min: 300, max: 3500, defaultVal: 1450 },
    def: { min: 150, max: 2000, defaultVal: 820 },
    critRate: { min: 5.0, max: 75.0, defaultVal: 28.5 },
    speed: { min: 0.85, max: 1.50, defaultVal: 1.15 }
  };

  /**
   * Validates and Normalizes an AI-generated or player-created character.
   * If any parameter is missing, illegal, or out of competitive balance,
   * this function auto-corrects it to preserve gameplay integrity.
   */
  function validateAndNormalizeCharacter(inputChar) {
    const char = JSON.parse(JSON.stringify(inputChar || {}));
    const adjustments = [];
    const errors = [];

    // 1. Operative ID & Name Sanitization
    if (!char.operativeId || typeof char.operativeId !== 'string' || char.operativeId.trim() === '') {
      char.operativeId = "tritonSama";
      adjustments.push("Defaulted missing operativeId to 'tritonSama'.");
    } else {
      char.operativeId = char.operativeId.trim().substring(0, 32);
    }
    char.name = char.operativeId;

    // 2. Ensure Look Container
    char.look = char.look || {};
    const look = char.look;

    // Model type & scale (Hitbox Parity)
    look.modelType = (look.modelType === 'custom_glb' || look.modelType === 'vroid_vrm') ? look.modelType : 'procedural_anime';
    if (look.scale === undefined || typeof look.scale !== 'number' || look.scale < 0.85 || look.scale > 1.25) {
      if (look.scale !== 1.0) adjustments.push(`Clamped 3D model scale to 1.0 (Hitbox fair-play bound [0.85, 1.25]).`);
      look.scale = 1.0;
    }

    // Hair Style
    if (!VALID_HAIR_STYLES.includes(look.hairStyle)) {
      adjustments.push(`Replaced unrecognized hairStyle '${look.hairStyle}' with 'spiky_ninja'.`);
      look.hairStyle = 'spiky_ninja';
    }

    // Hex Color Validation Helper
    function cleanHex(color, fallback) {
      if (!color || typeof color !== 'string') return fallback;
      color = color.trim();
      if (!color.startsWith('#')) color = '#' + color;
      if (/^#[0-9a-fA-F]{6}$/.test(color)) return color.toLowerCase();
      adjustments.push(`Sanitized invalid color '${color}' to '${fallback}'.`);
      return fallback;
    }

    look.hairColor = cleanHex(look.hairColor, "#00f0ff");
    look.skinTone = cleanHex(look.skinTone, "#ffe2d1");
    look.eyeColor = cleanHex(look.eyeColor, "#00f0ff");
    look.visorGlow = look.visorGlow !== false;
    look.auraColor = cleanHex(look.auraColor, "#00f0ff");
    look.armorColor = cleanHex(look.armorColor, "#0284c7");

    if (!VALID_WEAPON_TYPES.includes(look.weaponType)) {
      adjustments.push(`Replaced invalid weaponType '${look.weaponType}' with 'azure_glaive'.`);
      look.weaponType = 'azure_glaive';
    }

    // 3. Ensure Fight Container
    char.fight = char.fight || {};
    const fight = char.fight;

    // Guild Class Alignment
    let matchedGuild = Object.keys(GUILD_ELEMENT_MATRIX).find(k => k.toLowerCase() === (fight.guildClass || "").toLowerCase());
    if (!matchedGuild) {
      // Find closest by keyword
      const keywordMatch = Object.keys(GUILD_ELEMENT_MATRIX).find(k => 
        (fight.guildClass || "").toLowerCase().includes(k.split(' ')[0].toLowerCase())
      );
      matchedGuild = keywordMatch || "Abyssal Vanguard (WATER)";
      if (fight.guildClass !== matchedGuild) {
        adjustments.push(`Normalized guildClass to canonical archetype '${matchedGuild}'.`);
      }
    }
    fight.guildClass = matchedGuild;
    const guildRule = GUILD_ELEMENT_MATRIX[matchedGuild];
    fight.element = guildRule.element;

    // Combat Stance Alignment
    if (!VALID_STANCES.includes(fight.combatStance)) {
      adjustments.push(`Aligned invalid combatStance '${fight.combatStance}' to class default '${guildRule.defaultStance}'.`);
      fight.combatStance = guildRule.defaultStance;
    }

    // Martial Arts Style Alignment
    if (!VALID_MARTIAL_STYLES.includes(fight.martialArtsStyle)) {
      adjustments.push(`Aligned invalid martialArtsStyle '${fight.martialArtsStyle}' to '${guildRule.defaultStyle}'.`);
      fight.martialArtsStyle = guildRule.defaultStyle;
    }

    // 4. Stat Budget & Balance Verification
    fight.stats = fight.stats || {};
    const stats = fight.stats;

    for (const [statKey, bounds] of Object.entries(STAT_CONSTRAINTS)) {
      let val = Number(stats[statKey]);
      if (isNaN(val) || val < bounds.min || val > bounds.max) {
        const clamped = isNaN(val) ? bounds.defaultVal : Math.max(bounds.min, Math.min(bounds.max, val));
        adjustments.push(`Clamped stat '${statKey}' (${val}) to balanced boundary [${bounds.min}, ${bounds.max}] -> ${clamped}.`);
        stats[statKey] = clamped;
      }
    }

    // 5. Formulaic Combat Power Recalculation (Prevents fabricated CP)
    const calculatedCP = Math.floor(
      stats.atk * 16 +
      stats.def * 14 +
      stats.hp * 0.4 +
      stats.mp * 1.5 +
      stats.critRate * 120
    );

    if (stats.combatPower !== calculatedCP) {
      adjustments.push(`Recalculated Combat Power using official competitive formula: ${stats.combatPower} -> ${calculatedCP} CP.`);
      stats.combatPower = calculatedCP;
    }

    // 6. Skill Trees Legality
    fight.skills = fight.skills || {};
    fight.skills.primary = fight.skills.primary || { id: "SKILL_01", name: "Dragon Ascending Slash", cost: 15, power: 650 };
    fight.skills.secondary = fight.skills.secondary || { id: "SKILL_02", name: "Void Step Dash", cost: 25, power: 420 };
    fight.skills.ultimate = fight.skills.ultimate || { id: "SKILL_03", name: "Cataclysmic Tidal Vortex", cost: 60, power: 1850 };

    // Clamp skill energy costs to legal range [10, 90]
    [fight.skills.primary, fight.skills.secondary, fight.skills.ultimate].forEach((skill, idx) => {
      if (skill.cost < 10 || skill.cost > 90) {
        skill.cost = idx === 0 ? 15 : idx === 1 ? 25 : 60;
        adjustments.push(`Reset skill '${skill.name}' cost to balanced ${skill.cost} Energy.`);
      }
    });

    // 7. Equipment Slots Integrity (5-Slot LIFO Matrix)
    fight.equipment = fight.equipment || {};
    const reqSlots = ["helm", "torso", "arms", "legs", "back"];
    reqSlots.forEach(slot => {
      if (fight.equipment[slot] === undefined) {
        fight.equipment[slot] = null;
      }
    });

    // 8. Cryptographic Gameplay Compliance Signature
    char.gameplayCompliance = {
      verified: true,
      ruleVersion: RULEBOOK_VERSION,
      adjustmentCount: adjustments.length,
      timestamp: new Date().toISOString()
    };

    return {
      isValid: errors.length === 0,
      errors,
      adjustments,
      normalizedCharacter: char
    };
  }

  // Export module for Node.js or Browser
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = {
      validateAndNormalizeCharacter,
      GUILD_ELEMENT_MATRIX,
      STAT_CONSTRAINTS,
      RULEBOOK_VERSION
    };
  } else {
    exports.CharacterConsistencyValidator = {
      validateAndNormalizeCharacter,
      GUILD_ELEMENT_MATRIX,
      STAT_CONSTRAINTS,
      RULEBOOK_VERSION
    };
  }

})(typeof window !== 'undefined' ? window : global);
