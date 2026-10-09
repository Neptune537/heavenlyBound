# 🗡️ AGENTS.md — Master Entity & AI Registry
## Guardians' Creed: Heavenly Bound // Seraphim Unbound — Stage 2

> *"For we wrestle not against flesh and blood, but against principalities, against powers,*
> *against the rulers of the darkness of this world."* — Ephesians 6:12

---

## Table of Contents

1. [World & Raid Bosses](#1-world--raid-bosses)
2. [Guild Faction Leaders & Lieutenants](#2-guild-faction-leaders--lieutenants)
3. [Challenger Squad Allies](#3-challenger-squad-allies--companions)
4. [Recruited Garrison Defenders](#4-recruited-garrison-defenders)
5. [Dynamic Minion & Monster Archetypes](#5-dynamic-minion--monster-archetypes)
6. [Elevated Catwalk Entities](#6-elevated-catwalk-entities)
7. [PvP Rival Operative](#7-pvp-rival-operative)
8. [Dungeon Heart Guardians & Traps](#8-dungeon-heart-guardians--traps)
9. [Extraction Mode Entities](#9-extraction-mode-entities)
10. [Interactive NPCs & Terminals](#10-interactive-npcs--terminals)
11. [Open World Entities (Flutter)](#11-open-world-entities-flutter)
12. [Hero Operative Profile](#12-hero-operative-profile)
13. [AI Behavior Systems](#13-ai-behavior-systems)
14. [Entity Count Summary](#14-entity-count-summary)

---

## 1. World & Raid Bosses

### 1.1 ⚔️ Rogue Archangel Azrael the Defiant // Seraph of the Eclipse

The primary antagonist and Sanctum 3F Overlord. A fallen celestial warrior wielding divine judgement.

| Stat | Value |
| :--- | :--- |
| **Type** | 3D Raid Boss / Sanctum Overlord / Gym Champion |
| **HP (Normal)** | 5,350 |
| **HP (Club King)** | 2,600 |
| **ATK** | 2,100 (Normal) / 175 (Club) |
| **DEF** | 1,400 |
| **Level** | 35 (Normal) / 65 (Club King) |
| **Element** | Celestial / Fire |
| **Weapon** | Celestial Greatsword |

**Abilities:**

| Ability | Type | Description |
| :--- | :--- | :--- |
| **Cleaver Melee Strike** | Melee | Heavy broadsword slash (0.7s anim, hits at 50–65% window). Deals `ATK × 0.45 + variance`. Blocked by walls (LOS check). |
| **Earthquake AoE Ground Stomp** | AoE | 8.5m radius telegraphed circle. 1.8s charge windup with ground warning ring. Deals 460–580 dmg + 4.5m knockback. Evadable via dash (rewards +150 MP). Cooldown: 8.5s. |
| **Seraphic Eclipse Shield** | Phase 2 | Levitates to Y=16.0m at <50% HP. Deploys impenetrable barrier tethered to 4 Balcony Focus Crystals. Shield must be broken by destroying all 4 crystals. |
| **Orbital Celestial Smite** | Phase 2 | Periodic targeted sky-beam (every 4.5–5.5s). 1.2s warning telegraph ring. Deals 120 AoE damage. |
| **Boss Counter Chain Links** | Reaction | 45% probability reactive chain link counter in Yu-Gi-Oh mode (CL2/CL3, −1,600 damage). |

**Phase Mechanics:**
- **Phase 1 (100–50% HP):** Ground-level combat. Alternates between melee strikes and AoE stomps.
- **Phase 2 (<50% HP — Enrage):** Levitates to catwalk height. Deploys Seraphic Shield + Orbital Smite. Players must ascend catwalks to destroy 4 Focus Crystals. Shield break inflicts *Shattered Divinity* (+50% bonus damage taken).

**Dialogue & Taunts:**
> *"TRESPASSER! You dare enter the Sanctum?! Fall before celestial wrath!"*
> *"MORTAL! You stand before the Fallen Seraph's judgement!"*
> *"FEEL THE PURIFYING WRATH OF MY CELESTIAL GREATSWORD!"*
> *"THE HEAVENS HAVE CAST YOU DOWN INTO THE ECLIPSE!"*
> *"YOUR SOUL SHALL BE WEIGHED UPON THE DIVINE SCALES!"*
> *"CELESTIAL RECKONING! YOU CANNOT ESCAPE THE LIGHT!"*
> *"BEHOLD THE WINGS OF JUDGEMENT!"*

**Phase 2 Enrage:**
> *"CELESTIAL PURGE! WITNESS TRUE ECLIPSE DIVINITY!"*

**Shield Break:**
> *"GAHHH! MY DIVINE SHIELD... SHATTERED BY MORTALS?!"*

**Code References:** `preview.html` — Definition (L4580, L4948, L5484–5500), Phase 2 Crystals (L8715–8850), State Machine (L10476–10490), Combat AI (L16971–17120)

---

### 1.2 🐗 Boar Fiend's Bullface Fiend Overlord — "The Game"

The autonomous world raid boss in PvPvE Tri-Combat mode. An environmental 3rd combatant that threatens both operatives equally.

| Stat | Value |
| :--- | :--- |
| **Type** | World Raid Boss / Autonomous PvPvE 3rd Party |
| **HP** | 10,000 |
| **ATK** | 2,100 |
| **DEF** | 1,400 |
| **Level** | 35 |
| **Threat Gauge** | 0% → 100% (+20% per turn) |
| **Bounty** | 5,000 $SMI on defeat |

**Threat Phases:**

| Threat % | State | Behavior |
| :--- | :--- | :--- |
| 0–59% | 🟢 **CALM** | Passive monitoring. Minimal interference. |
| 60–99% | 🟡 **AGITATED** | Elevated critical strikes. Ground tremors. |
| 100% | 🔴 **ENRAGED** | Forces `[CL1: Catastrophic Raid Stomp]` onto the active chain stack. Full party wipeout imminent. |

**PvE Strike Interaction:**
- Attacking the Boss directly reduces Threat by **−30%**
- Suppresses the wipeout chain link
- Awards **+500 Darksteel Ore** and **+250 Aether Shards**

**Code References:** `docs/PVPVE_GAMEPLAY_GUIDE.md` (L8–27, L91–117), `preview.html` (L640–668, L2101–2120)

---

### 1.3 📋 Alternate Raid Boss Roster

Additional boss names registered in the encounter rotation system:

| # | Boss Name | Status |
| :--- | :--- | :--- |
| 1 | Rogue Archangel Azrael // Seraph of the Eclipse | ✅ Fully Implemented |
| 2 | Rogue Dominion Commander // Iron Wing | 📋 Registered |
| 3 | Fallen Seraph Arbiter // Sovereign of the Lost Realm | 📋 Registered |
| 4 | Rogue Cherub High Inquisitor | 📋 Registered |

**Code References:** `preview.html` (L5483–5488, L2917)

---

## 2. Guild Faction Leaders & Lieutenants

Four rival guilds compete for dominion over the Sanctum. Each guild fields a **Gym King**, a **High Lieutenant**, **3 Frontline Sentinels**, and **5 Bench Reserves** for a full 10-warrior roster.

### 2.1 🛡️ Ironclad Brotherhood — Ironclad Bastion (EARTH)

**Guild Passcode:** *ironclad*

#### Faction Leader: Warlord Braum Ironbreaker
| Stat | Value |
| :--- | :--- |
| **Rank** | Bastion Gym Champion // High Archon |
| **HP** | 2,200 |
| **ATK** | 140 |
| **DEF** | 850 |
| **Color** | `#f59e0b` (Amber) |
| **Weapon** | Great Cleaver + Golden Ground Aura Ring + Crown |

> *"None break the Ironclad Bastion! Fall before my shield!"*

#### Gym High Lieutenant
| Name | HP | ATK |
| :--- | :--- | :--- |
| Commander Vance Stonegaze | 680 | 90 |

#### Frontline Sentinels
| Name | HP | ATK |
| :--- | :--- | :--- |
| Bastion Vanguard Sentinel Alpha | 420 | 70 |
| Bastion Vanguard Sentinel Beta | 420 | 70 |
| Bastion Vanguard Sentinel Gamma | 440 | 75 |

#### Bench Reserves (10s Wave Reinforcements)
| Name | HP | ATK |
| :--- | :--- | :--- |
| Iron Sentinel Garrick | 440 | 75 |
| Iron Halberdier Tanya | 430 | 78 |
| Bulwark Crusher Boris | 480 | 82 |
| Iron Wall Thorin | 500 | 70 |
| Vanguard Cleaver Jax | 460 | 85 |

---

### 2.2 🌑 Shadowmere Conclave — Shadowmere Crypt (VOID / SHADOW)

**Guild Passcode:** *shadowmere*

#### Faction Leader: Shadow Archon Vespera
| Stat | Value |
| :--- | :--- |
| **Rank** | Void Gym Champion // Night Queen |
| **HP** | 1,900 |
| **ATK** | 165 |
| **DEF** | 850 |
| **Color** | `#a855f7` (Purple) |

> *"You walk into the dark alone. The Void will claim your soul!"*

#### Gym High Lieutenant
| Name | HP | ATK |
| :--- | :--- | :--- |
| Nightblade Malakai | 580 | 110 |

#### Frontline Sentinels
| Name | HP | ATK |
| :--- | :--- | :--- |
| Shadow Stalker Nyx | 360 | 85 |
| Crypt Infiltrator Sombra | 360 | 85 |
| Void Sentinel Umbra | 380 | 90 |

#### Bench Reserves
| Name | HP | ATK |
| :--- | :--- | :--- |
| Shadowblade Kieran | 380 | 92 |
| Void Weaver Selene | 390 | 95 |
| Dusk Prowler Raven | 400 | 90 |
| Phantom Striker Kage | 410 | 98 |
| Abyssal Shade Damien | 430 | 102 |

---

### 2.3 🔥 Fallen Angel Marauders — Fallen Seraph Citadel (CELESTIAL / FIRE)

**Guild Passcode:** *fallenangel*

#### Faction Leader: High Seraph Azrael the Defiant
| Stat | Value |
| :--- | :--- |
| **Rank** | Celestial Gym Champion // Fallen Archon |
| **HP** | 2,600 |
| **ATK** | 175 |
| **DEF** | 850 |
| **Color** | `#ef4444` (Crimson) |

> *"TRESPASSER! You dare enter the Sanctum?! Fall before celestial wrath!"*

#### Gym Celestial Lieutenant
| Name | HP | ATK |
| :--- | :--- | :--- |
| Dominion Commander Caelum | 750 | 115 |

#### Frontline Sentinels
| Name | HP | ATK |
| :--- | :--- | :--- |
| Rogue Seraph Guard Uriel | 460 | 95 |
| Fallen Throne Sentinel Sariel | 460 | 95 |
| Celestial Aegis Phanuel | 480 | 98 |

#### Bench Reserves
| Name | HP | ATK |
| :--- | :--- | :--- |
| Celestial Punisher Jophiel | 480 | 100 |
| Blazing Wing Zadkiel | 500 | 105 |
| Rogue Cherub Sentinel Raziel | 520 | 110 |
| Iron Seraph Cassiel | 540 | 98 |
| Divine Avenger Michaelis | 560 | 115 |

---

### 2.4 ✝️ Seraphim Vanguard — Player's Guild (HOLY / WATER)

**Guild Passcode:** *seraphim*

The player's home guild. The Hero Operative serves as the faction's champion.

**Code References:** `preview.html` — `GUILD_REGISTRY` (L4052–4085), `CLUB_ROSTERS` (L4509–4606)

---

## 3. Challenger Squad Allies & Companions

The player's 5v5 Capture The King invasion team. Deployed during stadium mode with Mortal Kombat-style versus intros.

### Starters (Kickoff Formation)

| # | Name | Role | CP | HP | ATK | DEF |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **Hero Operative [You]** | Lead Striker | 2,250 | — | — | — |
| 2 | Allied Sentinel Kaiden | Frontline Blocker | 1,680 | 650 | 90 | 350 |
| 3 | Allied Vanguard Lyra | Arcane Flanker | 1,720 | 650 | 90 | 350 |
| 4 | Allied Crusher Jax | Heavy Guard | 1,800 | 650 | 90 | 350 |
| 5 | Allied Striker Elena | Speed Blade | 1,850 | 650 | 90 | 350 |

### Bench Reserves (Wave Reinforcements)

| # | Name | Role | CP |
| :--- | :--- | :--- | :--- |
| 6 | Allied Tactician Ronin | Disruptor | 1,920 |
| 7 | Allied Berserker Kael | Brawler | 2,050 |
| 8 | Allied Aegis Morgan | Bastion | 2,100 |
| 9 | Allied Phantom Nyx | Shadow Striker | 2,150 |
| 10 | Allied Archon Orion | Celestial Vanguard | 2,200 |

### Tactical Orders (`alliedSquadOrder`)

| Order | Behavior |
| :--- | :--- |
| `FOLLOW` | 3.5m circular escort ring around the player |
| `CATWALK` | Auto-pathfinds to nearest grav-lift to storm high ground |
| `FOCUS_BOSS` | Charges downfield to swarm the King / Boss |
| `FLANK` | Splits wide left (−18m) and right (+18m) for pincer ambush |

- Auto-attacks defending sentinels within **2.8m** on a **1.4s** cooldown.

**Code References:** `preview.html` — `CHALLENGER_SQUAD` (L4609–4624), AI Behavior (L15360–15422, L15480–15567)

---

## 4. Recruited Garrison Defenders

Domain defense units recruited via **D20 dice rolls** every 10 minutes. Each roll tier produces a different warrior archetype.

| D20 Roll | Archetype | Icon | HP | ATK | Armor Color | Weapon |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Nobody | 💨 | 0 | 0 | — | — |
| 2–5 | Farmer | 🌾 | 120 | 15 | Green | 1.6m Pitchfork |
| 6–9 | Guard | 🗡️ | 280 | 45 | Slate/Sky | 2.4m Spear + Shield |
| 10–14 | Knight | ⚔️ | 520 | 95 | Royal Blue | 2.2m Blade + Shield |
| 15–17 | Elite Knight | 🛡️ | 850 | 160 | Purple | 2.6m Greatsword + Shield |
| 18–19 | Named Hero | ⭐ | 1,400 | 280 | Amber Gold | 2.3m Broadsword |
| 20 | Legendary Champion | 👑 | 2,500 | 480 | Gold/Sky | 2.8m Claymore + Crown |

> *"Nobody arrived this hour."* — Roll of 1

**Name Generator Roots:** Aldric, Bram, Caelith, Dorvan, Erin, Fenn, Gara, Holt, Idris, Joryn

**Defender AI:**
- Guards assigned coordinates/rooms
- Sweeps for hostile targets within **16.0m**
- Chases and executes melee strikes on **1.3s** cooldown with VFX + floating combat text
- Returns to guard station when area is clear

**Code References:** `preview.html` — `recruitmentSystem` (L14604–14906), Defender AI Loop (L17570–17660)

---

## 5. Dynamic Minion & Monster Archetypes

Four elemental minion types populate dungeons, invasion waves, and defense simulations.

### 🔥 Flame Berserker

| Stat | Value |
| :--- | :--- |
| **Element** | FIRE |
| **HP** | 2,200 |
| **ATK** | 480 |
| **DEF** | 320 |
| **Speed** | 4.8 m/s |
| **Aggro Range** | 14.0m |
| **Attack Range** | 2.8m |
| **Weapon** | Twin Fiend Axes |
| **Color** | `#ef4444` |

> *"Infernal fury burns you all!"*

### 🌑 Void Stalker

| Stat | Value |
| :--- | :--- |
| **Element** | SHADOW |
| **HP** | 1,650 |
| **ATK** | 560 |
| **DEF** | 260 |
| **Speed** | 6.0 m/s |
| **Aggro Range** | 15.0m |
| **Attack Range** | 2.5m |
| **Weapon** | Shadow Daggers |
| **Color** | `#c084fc` |

> *"You cannot parry what you cannot see!"*

### ❄️ Frost Sorcerer

| Stat | Value |
| :--- | :--- |
| **Element** | WATER |
| **HP** | 1,850 |
| **ATK** | 510 |
| **DEF** | 310 |
| **Speed** | 4.2 m/s |
| **Aggro Range** | 16.0m |
| **Attack Range** | 6.0m (Ranged) |
| **Weapon** | Glacial Staff |
| **Color** | `#38bdf8` |

> *"Freeze beneath the abyssal glacier!"*

### ⚡ Thunder Vanguard

| Stat | Value |
| :--- | :--- |
| **Element** | LIGHTNING |
| **HP** | 2,500 |
| **ATK** | 440 |
| **DEF** | 480 |
| **Speed** | 4.5 m/s |
| **Aggro Range** | 13.0m |
| **Attack Range** | 3.2m |
| **Weapon** | Storm Halberd |
| **Color** | `#facc15` |

> *"Thunder crack and lightning strike!"*

**Code References:** `preview.html` — `OPPONENT_ARCHETYPES` (L11088–11237), Minion AI Loop (L17462–17565)

---

## 6. Elevated Catwalk Entities

### 6.1 🎯 Balcony Snipers (Y = 14.5m)

Long-range elevated sentries on residential catwalks.

| Name | Position (X, Z) | Color | HP | Weapon | Cooldown |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Balcony Sniper Alpha | −34, −36 | `#ef4444` Red | 350 | 1.8m Sniper Railgun | 3.2–4.1s |
| Balcony Sniper Beta | 34, −36 | `#f59e0b` Amber | 350 | 1.8m Sniper Railgun | 3.2–4.1s |
| Balcony Sniper Gamma | −34, 36 | `#ec4899` Pink | 350 | 1.8m Sniper Railgun | 3.2–4.1s |
| Balcony Sniper Delta | 34, 36 | `#a855f7` Purple | 350 | 1.8m Sniper Railgun | 3.2–4.1s |

**AI:** Detects player within **42m**. Fires downward energy bolts with laser guide beam.

### 6.2 🛸 Aerial Hunter Drones (Y = 17.0m)

Autonomous flying sentinels patrolling catwalk flight level.

| Name | Position (X, Z) | Color | HP | Detect Range | Cooldown |
| :--- | :--- | :--- | :--- | :--- | :--- |
| DRONE_0 | −18, −20 | `#00f0ff` Cyan | 280 | 36m | 2.4–3.2s |
| DRONE_1 | 18, −20 | `#00f0ff` Cyan | 280 | 36m | 2.4–3.2s |
| DRONE_2 | −18, 20 | `#f59e0b` Amber | 280 | 36m | 2.4–3.2s |
| DRONE_3 | 18, 20 | `#f59e0b` Amber | 280 | 36m | 2.4–3.2s |

**Chassis:** Aerodynamic cylinder body with 4 quad-thruster energy rings. 15.5m downward searchlight cone. Sinusoidal hover bob (±0.45m). Target of the `AERIAL_INTERCEPTOR` guild bounty.

### 6.3 💎 Balcony Focus Crystals — Boss Shield Tethers (Y = 15.8m)

Azrael's Phase 2 shield power sources. All 4 must be destroyed to break the Seraphic Eclipse Shield.

| Name | Position (X, Z) | Color | HP |
| :--- | :--- | :--- | :--- |
| Northwest Seraph Crystal | −34, −36 | `#00f0ff` Cyan | 400 |
| Northeast Seraph Crystal | 34, −36 | `#f59e0b` Amber | 400 |
| Southwest Seraph Crystal | −34, 36 | `#ec4899` Pink | 400 |
| Southeast Seraph Crystal | 34, 36 | `#a855f7` Purple | 400 |

**Mechanic:** Dodecahedron crystal on pedestal with orbiting rune ring + laser tether to Boss. Destroying all 4 inflicts *Shattered Divinity* on Azrael (+50% bonus damage taken).

**Code References:** `preview.html` — Snipers & Drones (L7667–7850), Crystals (L8648–8713)

---

## 7. PvP Rival Operative

### Operative Omega — Infernal Forge

The player's primary PvP adversary in Tri-Combat Arena and WebRTC multiplayer.

| Stat | Value |
| :--- | :--- |
| **Type** | 3D Rival Duelist / P2 Controller |
| **LP** | 4,000 |
| **Energy** | 100 |
| **ATK** | 1,320 |
| **DEF** | 920 |
| **Deck** | `INFERNAL_FORGE` |
| **Weapon** | Dual Crimson Energy Blades |
| **Armor** | Crimson procedural humanoid with purple floor ring reticle |

**Control Modes:**
- WebRTC P2P (online multiplayer)
- Local split-screen dual operator terminal
- Local duel bot (AI-controlled)

**Code References:** `preview.html` (L4935–4946, L10416–10465, L12739, L16035)

---

## 8. Dungeon Heart Guardians & Traps

The Dungeon Heart is the core of the player's domain — an edge-computed autonomous defense system.

### 8.1 Dungeon Heart Core Stats

| Stat | Value |
| :--- | :--- |
| **Level** | 4 |
| **Core HP** | 18,500 |
| **Shield Integrity** | 7,200 |
| **Chi Resonance** | 1.35× |

### 8.2 Guardian Entities

| Name | ID | Tier | HP | ATK | Status | Order |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Boar Fiend Vanguard | GUARD_01 | 3 | 8,200 | 480 | PATROLLING | FRONTLINE_CLEAVE |
| Obsidian Earth Golem | GUARD_02 | 4 | 16,500 | 850 | STANDBY | ENGAGE_HEAVY_VANGUARD (+350 DEF) |
| Infernal Winged Wyvern | GUARD_03 | 4 | 12,000 | 920 | AERIAL_SCOUT | AIR_BOMBARDMENT |

### 8.3 Dungeon Traps

| Name | ID | Tier | HP | DMG | Element |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Infernal Flame Jet | TRAP_FLAME_01 | 3 | 3,500 | 680 | FIRE |
| Darksteel Spike Pit | TRAP_SPIKE_01 | 2 | 2,800 | 450 | PHYSICAL |
| Abyssal Frost Glyph | TRAP_FROST_01 | 3 | 3,000 | 520 | WATER |

### 8.4 Living Room Deck Events

| Name | ID | Type | Trigger | Effect |
| :--- | :--- | :--- | :--- | :--- |
| Spike Pit Activation | DUNG_TRAP_01 | TRAP | Player proximity < 4m | 450 physical bleed damage |
| Poison Cloud Miasma | DUNG_HAZARD_01 | HAZARD | Every 30s | 8m poison fog, 180 dmg/sec |
| Summon Boar Fiend Grunts | DUNG_ENCOUNTER_01 | ENCOUNTER | Room enter | Spawns 3 Minion Grunts |
| Infernal Gate Lock | DUNG_LOCK_01 | ENVIRONMENT | Boss HP < 80% | Locks exit with Hellfire barrier |
| Hellfire Ground Stomp | DUNG_BOSS_01 | BOSS_SPECIAL | 45s timer + Threat > 50% | 8.5m telegraphed stomp ring |

### 8.5 Deployable Action Card Traps

| Name | ID | Range | DMG | Element | Special |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Infernal Hellfire Rune Trap | ACT_11 | 3.8m proximity | 750 | FIRE | — |
| Cryo Frost Spire Snare Trap | ACT_12 | 3.8m proximity | 680 | WATER | Freeze |
| Thunder Shock Mine Trap | ACT_13 | 3.8m proximity | 880 | LIGHTNING | Stun |

### 8.6 Edge Governor Decision AI

The Dungeon Heart's autonomous defense coordinator:
- If attacker CP > 50,000 → deploys Obsidian Golem + Wyvern air bombardment
- If attacker CP ≤ 50,000 → deploys Boar Fiend Vanguard only
- Triggers elemental trap counters based on attacker element weaknesses
- Logs all events to an append-only cryptographic ledger

**Code References:** `dungeon_heart.js` (L14–67, L140–220), `dungeon_action_deck.js` (L298–306, L810–828)

---

## 9. Extraction Mode Entities

A 180-second timed extraction with scattered plunder across the compound.

### Ground-Level Loot Orbs

| Name | Position (X, Z) | Value |
| :--- | :--- | :--- |
| Vault Ore Stash | −12, 28 | 350 Darksteel Ore |
| Arcane Alloy Core | 12, 30 | 420 Darksteel Ore |
| Sanctum Relic Shard | −8, 6 | 600 Darksteel Ore |
| Rival Treasury Vessel | 10, −8 | 850 Darksteel Ore |

### Catwalk Extraction Crates (Y ≥ 10.0m)

Interactive wooden/iron chests on residential catwalks. Opening grants **+250 Darksteel Ore** and **+450 CP**.

**Code References:** `preview.html` (L4182–4345, L9010–9028)

---

## 10. Interactive NPCs & Terminals

### 10.1 🏪 Sanctum Bazaar Merchant Kiosk
- **Position:** X: 0, Z: −8 (Ground Level)
- **Mesh:** Rotating Holo-Gem display
- **Catalog:**
  - Plasma Edge Katana
  - Celestial Sun Glaive
  - Void Rail-Bow
  - Radiant Dawn Pack (card booster)
  - Abyssal Void Pack (card booster)
  - Kinetic Shield Nanites (cyberware)
  - Hydraulic Thrusters (cyberware)

### 10.2 📋 Guild Quest Bounty Terminal
- **Position:** X: 0, Z: 8 (Ground Level)
- **Mesh:** Rotating Holo-Core & Rune Ring

**Active Bounties:**

| Bounty | Objective |
| :--- | :--- |
| Aerial Interceptor | Destroy Aerial Hunter Drones |
| High-Ground Plunder | Loot catwalk extraction crates |
| Elemental Alchemist | Defeat all 4 elemental minion types |
| Catwalk Dominance | Control all 4 elevated catwalk zones |

**Rank Progression:**

| Rank | CP Required |
| :--- | :--- |
| Acolyte | 0 |
| Mage | 1,000 |
| Knight | 2,500 |
| Paladin Archon | 5,000 |

### 10.3 🏰 Dungeon Chamber Map

9 explorable rooms forming the Sanctum dungeon layout:

| Room | Position (X, Z) | Purpose |
| :--- | :--- | :--- |
| Entrance Gate | 0, −42 | Entry point |
| Main Hallway | 0, −18 | Central corridor |
| Trap Room | −32, −32 | Hazard gauntlet |
| Knight Barracks | 32, −32 | Garrison quarters |
| Throne Room / Sanctum | 0, 0 | Boss chamber |
| Vault & Treasury | 32, 32 | Loot repository |
| Secret Crypt | −32, 32 | Hidden area |
| Iron Prison Cells | −18, 0 | Side dungeon |
| Forge Armory | 18, 0 | Crafting station |

**Code References:** `preview.html` (L8880–8990, L9040–9130)

---

## 11. Open World Entities (Flutter)

Entities defined in the Flutter/Dart codebase for the planned native client.

### Hostile Open-World Mobs

| Name | ID | Role | Position (X, Y) | HP | Hostile |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Shadow-Sect Duelist | MOB-01 | RIVAL_DUELIST | 60, −40 | 450 | ✅ |
| Bicheon Iron Golem | MOB-02 | RIVAL_DUELIST | −110, 70 | 800 | ✅ |

### Allied NPCs

| Name | ID | Role | Position (X, Y) | HP | Hostile |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Seraph Operative Vesper | ALLY-03 | ALLIED_WARRIOR | −50, −70 | 600 | ❌ |

### Resource Nodes

| Name | ID | Role | Position (X, Y) | HP |
| :--- | :--- | :--- | :--- | :--- |
| Darksteel Vein [Alpha] | MINE-01 | MINING_VEIN | 130, 110 | 1,000 |

### Observer Camera AIs

| Mode | Behavior |
| :--- | :--- |
| `sentinelDrone` | Airborne recon orbit (radius 90px, elevation 180px, smooth inertia) |
| `rivalDuelist` | Through-opponent's-eyes view (combat standoff distance 140px) |
| `terminalPartner` | Fixed watchtower overlook for co-op partner |

### Academy Glitches (Tech Club)

| ID | Location | Severity | Reward |
| :--- | :--- | :--- | :--- |
| GLITCH-701 | Sector 4 Audio-Visual Lab | CRITICAL | 250 Shards |
| GLITCH-702 | Cyber Gym Stance Rig | MODERATE | 120 Shards |
| GLITCH-703 | Band Rehearsal Hall | LOW | 60 Shards |

**Code References:** `lib/game/mmo_world_state.dart`, `lib/game/second_person_camera.dart`, `lib/widgets/tech_club_hub.dart`

---

## 12. Hero Operative Profile

The player character as defined in `character_vault.json`:

| Stat | Value |
| :--- | :--- |
| **Operative ID** | `tritonSama` |
| **Guild Class** | Abyssal Vanguard (WATER) |
| **Combat Stance** | Dragon Ascent |
| **Style** | Azure Palm |
| **Weapon** | Azure Glaive |
| **HP** | 36,899 |
| **MP** | 4,005 |
| **ATK** | 1,450 |
| **DEF** | 820 |
| **Crit** | 28.5% |
| **Speed** | 1.15× |
| **Combat Power** | 58,867 |

**Skills:**

| Skill | Type | Cost | Power |
| :--- | :--- | :--- | :--- |
| Dragon Ascending Slash | Primary | 15 | 650 |
| Void Step Dash | Secondary | 25 | 420 |
| Cataclysmic Tidal Vortex | Ultimate | 60 | 1,850 |

---

## 13. AI Behavior Systems

### 13.1 Boss State Machine (Azrael)

```
idle ──(player within 28m)──▶ chase ──(dist < 12m & cd ≤ 0)──▶ aoe_windup
  ▲                              │                                    │
  │                              ▼                                    ▼
  │                          melee ◄──(dist < 2.8m)──── cooldown ◄────┘
  │                              │         (1.0s melee / 8.5s AoE)
  └──────────(player > 28m)──────┘
```

- **Chase Speed:** 5.6 m/s with smooth rotation to face player
- **LOS Wall Checks:** All attacks validate line-of-sight; walls block damage

### 13.2 Minion State Machine

```
patrol ──(player within aggroDist)──▶ chase ──(dist < attackRange)──▶ attack
  ▲                                       │                              │
  │                                       ▼                              │
  └───────(player leaves range)───────────┘◄─────(1.8s cooldown)────────┘
                                          │
                                  march_core (DEFEND mode)
                                     │
                                     ▼
                              attacks Keep Core at (0,0)
                              every 1.6s until destroyed
```

### 13.3 Defender Garrison AI

```
guard_station ──(enemy within 16m)──▶ chase ──(dist < melee)──▶ attack
       ▲                                                           │
       └──────────────(area clear)─────────────────────────────────┘
                                                          (1.3s cooldown)
```

### 13.4 Allied Companion AI (CTK)

```
formation ──(order issued)──▶ FOLLOW / CATWALK / FOCUS_BOSS / FLANK
                                    │
                                    ▼
                            execute_order ──(enemy within 2.8m)──▶ auto_attack
                                                                    (1.4s cd)
```

### 13.5 Dungeon Heart Governor AI

```
monitor_raid ──▶ evaluate_attacker_CP
                        │
              ┌─────────┴─────────┐
              ▼                    ▼
        CP > 50,000           CP ≤ 50,000
              │                    │
              ▼                    ▼
    Deploy Golem +           Deploy Boar
    Wyvern Bombardment       Vanguard Only
              │                    │
              └────────┬───────────┘
                       ▼
              Trigger Elemental
              Trap Counters
                       │
                       ▼
              Log to Crypto Ledger
```

---

## 14. Entity Count Summary

| Category | Count | Notes |
| :--- | :--- | :--- |
| **World / Raid Bosses** | 5 | 1 fully implemented, 3 registered, 1 PvPvE autonomous |
| **Faction Leaders (Gym Kings)** | 4 | 1 per guild |
| **Gym Lieutenants** | 4 | 1 per guild |
| **Frontline Sentinels** | 12 | 3 per guild |
| **Bench Reserves** | 20 | 5 per guild |
| **Challenger Squad Allies** | 10 | 5 starters + 5 reserves |
| **Garrison Archetypes** | 6 | D20-rolled, procedurally named |
| **Minion Archetypes** | 4 | Elemental types + Grunts |
| **Catwalk Snipers** | 4 | Elevated railgun sentries |
| **Aerial Drones** | 4 | Flying hunter sentinels |
| **Boss Shield Crystals** | 4 | Phase 2 tether targets |
| **Dungeon Guardians** | 3 | Tier 3–4 autonomous defenders |
| **Dungeon Traps** | 3 | Elemental hazards |
| **Extraction Loot Orbs** | 4 | Timed collection targets |
| **Vendor / Terminal NPCs** | 2 | Bazaar + Quest Board |
| **Dungeon Rooms** | 9 | Explorable chambers |
| **Flutter Open-World Mobs** | 3 | 2 hostile + 1 ally |
| **Observer Camera AIs** | 3 | Drone, Rival, Partner |
| **Academy Glitches** | 3 | Tech Club side quests |
| **PvP Rival Operative** | 1 | Operative Omega |
| **──────────────** | **──────** | **──────────────** |
| **TOTAL UNIQUE ENTITIES** | **~104** | Across all game systems |

---

> *"Put on the whole armor of God, that ye may be able to stand against the wiles of the devil."*
> — Ephesians 6:11

---

*Document Version: 1.0.0*
*Last Updated: September 2026*
*Project: Guardians' Creed: Heavenly Bound // Stage 2 MMORPG*
