# Seraphim Unbound // Stage 2: Player vs Player vs Game (PvPvE) Gameplay Guide

## 1. Executive Summary & Core Philosophy

**Player vs Player vs Game (PvPvE)** in *Seraphim Unbound* blends high-stakes 1v1 tactical armor dueling (Yu-Gi-Oh / Super Sentai cyber-mecha aesthetics) with an environmental World Raid Boss that acts as the 3rd autonomous combatant (**The Game**).

```text
       ┌─────────────────────────────────────────────────────────┐
       │                   THE GAME (WORLD BOSS)                 │
       │           Boar Fiend Overlord // 10,000 HP              │
       │               Threat: [0% ───► 100%]                    │
       └──────────────┬───────────────────────────┬──────────────┘
                      │                           │
         Threat Rage  │                           │ Threat Rage
         AoE Stomp    │                           │ AoE Stomp
                      ▼                           ▼
       ┌────────────────────────┐   PvP Clash   ┌────────────────────────┐
       │      OPERATIVE P1      │◄─────────────►│      OPERATIVE P2      │
       │    (Abyssal Tide)      │  LIFO Chains  │    (Infernal Forge)    │
       │  4000 LP // 100 Energy │               │  4000 LP // 100 Energy │
       └────────────────────────┘               └────────────────────────┘
```

Operatives must manage two opposing vectors:
1. **PvP Elimination:** Reduce the opponent operative's Life Points (4,000 LP) to 0 or break through their equipped armor pieces.
2. **PvE Survival & Bounty Extraction:** Coordinate strikes against **The Game Boss** to claim rare Darksteel Ore and Aether Shards, while keeping its **Threat Gauge** suppressed below 100% to avoid a party-wide catastrophic raid wipeout.

---

## 2. Operative Armor Loadout Architecture (5 Slots)

Each operative possesses a 5-point modular chassis rigging:

| Slot | Icon | Archetype Role | Primary Attributes |
| :--- | :--- | :--- | :--- |
| **HELM** | 🪖 | Command & Sonar / Optics | Stat Multipliers, Card Search, Hand Disruption |
| **TORSO** | 🛡️ | Kinetic Carapace & Core Reactor | Primary DEF, Passive LP/Energy Regeneration, Armor Recovery |
| **ARMS** | ⚔️ | Strike Gauntlets & Pauldrons | Primary ATK, Card Draw on Equip, Active Negation |
| **LEGS** | 🦵 | Thrust Striders & Greaves | Speed, Evasion, Mobility Refund, Hand Stripping |
| **BACK** | 🦅 | Phase Wings & Adaptive Cloak | Energy Conservation, Counter Retaliation, Resource Refund |

### Combat Power & Stat Computation
- **Base Stats:** Each operative begins at **500 ATK** and **500 DEF**.
- **Equipping Gear:** When a card is equipped (e.g., `Atlantean Dragoon Shoulderplates` to `ARMS`), its energy cost is deducted (e.g., 30 Energy), and stats stack:
  $$\text{Total ATK} = \text{Base ATK} + \sum \text{Equipped Slot ATK Bonuses}$$
  $$\text{Total DEF} = \text{Base DEF} + \sum \text{Equipped Slot DEF Bonuses}$$
- **Gear Count:** Reflects current pieces mounted (from `0/5` to `5/5`). Equipping a full set unlocks the *Chassis Resonance Overdrive* (+500 ATK / +500 DEF bonus).

---

## 3. The Turn Sequence & Phase Progression

Each turn progresses across standard tactical windows:

```text
[DRAW] ➔ [STANDBY] ➔ [MAIN1] ➔ [BATTLE] ➔ [MAIN2] ➔ [END] ➔ [THE GAME BOSS]
```

1. **DRAW PHASE:** Operative draws 1 card from their tactical deck.
2. **STANDBY PHASE:** Continuous Spells and Traps resolve (e.g., `Virtue Stream Feedback Loop` recovers +300 LP and +20 Energy).
3. **MAIN PHASE 1:** Operatives equip armor cards, set traps, or activate normal spells.
4. **BATTLE PHASE:** Operatives declare tactical strikes (`⚔️ Declare Strike`).
5. **MAIN PHASE 2:** Post-combat adjustments, setting quick-reaction counter cards.
6. **END PHASE:** Turn passes to the opposing operative. +25 Energy restored to both duelists.
7. **THE GAME BOSS PHASE:** The World Boss Threat gauge increases by **+20%**.

---

## 4. Active LIFO Chain Link Stack (Reaction Engine)

Whenever an action occurs (Equipping armor, activating a Quick-Play Spell, triggering a Counter Trap, or World Boss Rage ability), a **Chain Link (CL)** opens:

```text
Stack Top:     [CL3: Ash Blossom Pulse Disruptor]     (Negate & Expel)
               ▲
               │
Middle:        [CL2: Called by the Void Tide]         (Target opponent armor)
               ▲
               │
Stack Base:    [CL1: Equip Atlantean Dragoon Plates]   (Initiating equip action)
```

### Resolution Rules (Last-In, First-Out)
- When both operatives click **`⏭️ Pass Reaction`**, the stack resolves in reverse order:
  1. **CL3 Resolves First:** The negate counter triggers, resolving immediately.
  2. **CL2 Resolves Next:** If not negated, executes its armor destruction.
  3. **CL1 Resolves Last:** If valid, mounts to the operative's chassis and updates ATK/DEF.

---

## 5. The Game (World Raid Boss) Mechanics

### Boss Specifications:
- **Entity Name:** `Boar Fiend's Bullface Fiend Overlord`
- **Health Pool:** `10,000 HP`
- **Threat Meter:** `0%` to `100%`
- **Status States:**
  - `0% - 59%`: **CALM** (Green) — Normal monitoring state.
  - `60% - 99%`: **AGITATED** (Amber) — Seismic rumblings; critical strike chance elevated.
  - `100%`: **ENRAGED (RAID WIPEOUT INCOMING)** (Crimson Flashing) — The Game forces `[CL1: Catastrophic Raid Stomp]` onto the Chain Link stack!

### The Strike Decision (PvP vs PvE):
When an operative clicks **`⚔️ Declare Strike`**, they face a critical tactical dilemma:

#### Option A: Strike Opponent Operative (PvP)
- Deals kinetic clash damage:
  $$\text{Damage to LP} = \max(100, \text{Attacker ATK} - \text{Defender DEF})$$
- If $\text{Attacker ATK} > \text{Defender DEF} + 300$, the defender's equipped armor piece is **fractured and destroyed**.
- Win condition: Reduce rival to 0 LP.

#### Option B: Strike The Game Boss (PvE)
- Deals **direct full ATK damage** to `Boar Fiend Overlord`.
- **Suppresses Boss Threat:** Reduces Threat gauge by **-30%**, preventing the Raid Stomp.
- **Harvests Bounty:** Awards **+500 Darksteel Ore** and **+250 Aether Shards** directly to the operative.
- If Boss HP reaches 0: Unlocks a massive **+5,000 $SMI bounty** and advances to higher raid tiers.

---

## 6. Access & Hotkeys

- **Master View Switcher:** Use the top navigation bar tabs or press **`M`** on keyboard to cycle between:
  - `[🎮 3D Action MMORPG]` (Demon Bull Temple 3F Three.js view)
  - `[⚡ PvPvE Tri-Combat Arena]` (Active LIFO Tactical Battler)
  - `[🏛️ Darksteel Forge & Economy]` (Mining, Smelting, and +1 to +12 Enhancement)
- **Direct URL Parameter:**
  - `http://localhost:8080/preview.html?mode=pvpve` launches directly into the Tactical Arena.
  - `http://localhost:8080/preview.html?role=player` (PC 1 Hero)
  - `http://localhost:8080/preview.html?role=opponent` (PC 2 Boss controller)
