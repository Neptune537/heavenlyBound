# Seraphim Unbound: Stage 2 Mobile MMORPG & Action Framework Documentation

---

## 1. Executive Summary & Design Scope

**Seraphim Unbound** (*HeavenlyBound*) Stage 2 transitions the foundational GitHub Pages tabletop core into a fully responsive, high-performance **Flutter Progressive Web App (PWA) and native mobile MMORPG dashboard**. Designed for high-octane action, fluid oriental martial arts combat, and player-driven economic interactions, this stage introduces local multi-observer support, native 3D rendering via the Fluorite/Filament engine, second-person camera tracking, and encrypted offline narrative caching.

### Key Performance Targets:
- **Cross-Platform Parity:** Pixel-perfect parity between Web (PWA), Android, iOS, and PC desktop shells.
- **Wemade Action Combat Parity:** Real-time oriental martial arts action combat inspired by *MIR4*, featuring 7 active skill decks, dash evasion, primary strike combos, auto-hunt loops, and health/Qi management.
- **Second-Person Observer Dynamics:** Perspective projection anchored through in-world observers (Sentinel Recon Drone POV, Boss/Opponent POV, Partner Overwatch POV).
- **Player-Driven Economy:** Darksteel mining, ore-to-bullion smelting (100 Darksteel = 10 `$SMI`), enhancement forge (+1 to +12), and decentralized player marketplace.

---

## 2. Stage 2 System Prompt (Initialization & Execution)

The operational parameters for initializing the mobile MMORPG environment are governed by the following system prompt specification:

```text
[SYSTEM PROMPT: STAGE 2 FLUTTER MMORPG CORE]
Target Environment: Flutter (Dart), WebSocket (Socket.io / WSS), SQLite (Encrypted Local Storage), Fluorite 3D View, Filament PBR.
Operational Mandate: Initialize mobile-first runtime for high-octane action, oriental martial arts combat execution, and player-driven economic tracking. 
Core Directives:
1. Establish real-time WebSocket connection to the cloud backend, replacing static fetch protocols with live event listeners.
2. Render the Dual-Operator / Pass-and-Play split-screen UI for local multi-observer input handling.
3. Initialize the Fluorite 3D View widget for native rendering of character models, martial arts combat stances, and kinetic armor chassis.
4. Mount offline fallback engines using encrypted SQLite to maintain local readability of narrative chapters and inventory ledgers during connectivity drops.
5. Display live player-driven marketplace tickers, Aether Shard balances, Darksteel smelting rates, and inventory trade nodes.
```

---

## 3. Mobile Dashboard Layout & UI Architecture

The Stage 2 UI layout is structured as a modular mobile container optimized for smartphones, foldables, and tablets:

```text
┌───────────────────────────────────────────────────────────────────────────────────────┐
│ [Lv.65 ⚔️ 53,310] [HP: 36,766] [MP: 235]       [COMN: Demon Bull Temple 3F] [🛒 🎒 ⚙️] │
│ ───────────────────────────────────────────────────────────────────────────────────── │
│                                                                                       │
│                           [Lv.35 Boar Fiend's Slave 2,523 / 5,350]                    │
│                                                                                       │
│                                         652                                           │
│                         524                                                           │
│                                      (Boss)                                           │
│                                    /                                                  │
│                       [tritonSama] ◄─── (Second-Person Drone / Opponent POV)          │
│                                                                                       │
│ [👥]                                                                                  │
│ [🔄]                                                                                  │
│ [🎥]                                                   [🌪️] [🐉] [⚡] [💥] [🌸] [🛡️] [🔥]   │
│                                                  [💨 Evade]             [🗡️ Attack]   │
│ [g.top MagaiverSon obtained [E] Nirvana Kick]    [AUTO] [🧪 8.3K] [💧 27.4K]         │
└───────────────────────────────────────────────────────────────────────────────────────┘
```

* **Top Header & Economic Status Bar:**
  - Displays authenticated user UUID, active Tech Guild affiliation, and real-time **Aether Shard** and **Darksteel** liquidity trackers.
  - Features real-time player telemetry: `Lv. 65 tritonSama`, Combat Power `⚔️ 53,310`, HP/MP status bars, and `Peaceful` PK stance.
  - Includes a WebSocket network latency indicator (`📶 135 ms`) ensuring glass-to-glass synchronization.

* **Primary Viewport (Fluorite 3D Interactive Canvas & Second-Person Arena):**
  - Powered by the native `FluoriteView` widget (integrating a C++ ECS performance core and Filament renderer directly within Dart).
  - Renders real-time 3D character models executing oriental martial arts forms, fluid kinetic strikes, and weapon transitions.
  - Allows players to rotate, inspect, and modify equipped **Super Sentai / Power Ranger armor chassis** and elemental gem sockets.
  - Enables **Second-Person Camera Switching**: Switch camera between Sentinel Drone POV, Opponent Boss POV (fighting while looking through the monster's eyes!), and Partner Overwatch POV.

* **Dual-Operator / Split-Screen Terminal (Pass-and-Play Mode):**
  - Designed for tablets and foldables, splitting the screen dynamically into **Observer Terminal A** and **Observer Terminal B**.
  - Enables multiple local players to register individual operator IDs, submit tactical prompts simultaneously, and execute cooperative combat maneuvers without device switching.

* **Player-Driven Marketplace & Economy Drawer:**
  - A dedicated bottom sheet interface hosting real-time buy/sell orders, escrow bids, and player-forged NFT card assets.
  - Wemade-inspired Darksteel Smelting Forge (100 Darksteel = 10 `$SMI`) and Equipment Enhancement Forge (+1 to +12).

* **Offline Narrative Fallback Feed:**
  - An auxiliary tab backed by encrypted local SQLite storage. Automatically populates cached daily narrative chapters, script snippets, and character dialogue trees when network connectivity drops.

---

## 4. Technical Stack & Deliverables Summary

| Component | Technology | Functional Role |
| --- | --- | --- |
| **Mobile Shell** | Flutter (Dart), Jaspr / PWA Framework | Cross-platform UI distribution across iOS, Android, and web browsers. |
| **Action MMORPG Canvas** | CustomPainter (Dart), WebGL 60 FPS Core | Real-time action oriental martial arts combat, 7 active skill decks, damage numbers, and boss targeting. |
| **3D Rendering** | Fluorite 3D View (C++ ECS / Google Filament) | Renders character inspect views, martial arts animations, and kinetic chassis modifications natively in mobile UI. |
| **Real-Time Sync** | WebSockets (Socket.io / WSS) | Delivers low-latency state mutations, live chat streams, and multiplayer event coordination. |
| **Data Storage** | Local SQLite (Encrypted / SQLCipher) | Secures offline narrative caches, user grimoires, and local inventory records. |
| **Security & Auth** | Firebase Auth (JWT / Google SSO) | Evaluates user UUIDs against Firestore rules and API gateways to prevent BOLA exploits. |
