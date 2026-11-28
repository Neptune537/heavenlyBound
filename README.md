# HeavenlyBound: Seraphim Unbound (Angelic Warrior RPG)

## 1. Executive Summary & Narrative Concept

**HeavenlyBound (Seraphim Unbound)** is a 3-year, 1,095-episode live-service narrative RPG and strategic universe spanning a GitHub Pages tabletop core, a Flutter mobile PWA, a GCP serverless backend, and a Unity HDRP 3D open-world client.

This project expands upon previous iterations (such as [lite](https://github.com/tritonSama/lite)) into a unified, massive single game using the **[fluorescent](fluorescent/)** game engine workspace as its underlying foundation.

### The World & Lore
* **Official Aesthetic:** **Celestialpunk**—merging high-end cybernetic machinery, zero-point energy physics, and sacred biblical angelology with urban mysticism.
* **The Protagonist & Cast:** Follows **Julian "Jules" Vance** (Aquarius Sun / Pisces Moon), a VR FPS and tactical card game specialist known as "The Caring Asshole". He leads a celestial-punk band and navigation crew through high-school energy glitches and political marriage negotiations with **Triton’s 7 Daughters**.
* **Core Fantasy:** Become an angelic warrior, master an elemental House, forge your own Order, and rise from Initiate to legendary Paladin.

---

## 2. Core Character Progression & The Paladin System

Players progress through a strict hierarchical warrior system:
*Initiate → Squire → Knight → High Knight → Paladin → Celestial Paladin → Archon → Ascendant*

### Elemental Houses
Players pledge to an Elemental House that dictates their combat style, abilities, and lore:
1. **House of Flame (Fire):** Aggressive melee, heavy armor, fiery wings.
2. **House of Storm (Lightning/Wind):** Fast attacks, mobility, aerial combat.
3. **House of Tide (Water/Ice):** Defensive counter-attacks, balanced flowing combat.
4. **House of Terra (Earth):** Heavy weapons, crystalline shields, enduring strength.
5. **House of Gale (Wind):** Extreme mobility, ranged attacks, optimized for flight.
6. **House of Radiance (Light):** Justice, healing, support, celestial plate armor.
7. **House of Shadow (Darkness/Void):** Knowledge, sacrifice, secrecy, void abilities.

### Wings & Celestial Ascension
Wings are functional and cosmetic, evolving from dormant to radiant as players progress. At higher tiers, players unlock **Celestial Ascension**—a temporary, empowered state transforming armor, weapons, and abilities to devastating effect.

---

## 3. Product Roadmap & Build Phases (Current Status)

The overarching architecture is split into 5 distinct phases.

**Current Assessment:** We are currently bridging **Stage 1** and **Stage 2**, with the `fluorescent` engine established as the core foundation for rendering and physics moving forward.

| Stage / Phase | Focus & Environment | Current Repository Status |
| --- | --- | --- |
| **Stage 1** | **Tabletop Core** (GitHub Pages + Google Sheets) | **[IN PROGRESS]** Web client (`index.html`, `script.js`) and GAS backend (`backend/Code.gs`) are implemented. |
| **Stage 2** | **Flutter PWA Mobile MMORPG** (Jaspr / Fluorite 3D) | **[IN PROGRESS]** Mobile shell initialized in `stage2_flutter_pwa/`, integrating multi-observer terminals and SQLite. Leveraging the `fluorescent` engine for ECS/3D logic. |
| **Stage 3** | **GCP Serverless Engine** (Cloud Run + Gemini API) | **[PENDING]** Automated daily script generation and Cinematic Research Agent infrastructure to be built. |
| **Stage 4** | **Unity HDRP 3D Gaming Engine** | **[PENDING]** Immersive 3D open world with volumetric lighting and Teleport Vector Controllers. |
| **Stage 5** | **Economics & Scale** (Solana Web3) | **[PENDING]** NFT card-merging economy, tokenized staking, and decentralized governance (SMI DAC). |

---

## 4. Mono-repo Architecture & Sub-Projects

This repository contains multiple foundational pillars that build towards the final Stage 5 MMO-Verse:

* **`/fluorescent`**: The foundational Dart/Flutter AAA game engine workspace (ECS, Vulkan/Metal/WebGPU, Physics). **All new core game logic should build upon this engine rather than reinventing the wheel.**
* **`/stage2_flutter_pwa`**: The Stage 2 Flutter Mobile Dashboard. Implements action MMORPG combat, second-person POV mechanics, dual-operator pass-and-play, and offline narrative caching.
* **`Root Web Client` (`index.html`, `script.js`)**: The Stage 1 Tactical Tabletop Core for early mechanics testing, dice rolling ($d20$ Innie Ascent), and Google Apps Script telemetry syncing.
* **`/backend`**: Google Apps Script logic (`Code.gs`) handling early-stage Stage 1 user telemetry, inventory tracking, and daily tithes.
* **`/GuardiansCreedMvp`**: Legacy/Prototype Blazor WebAssembly environment for initial web validation.

---

## 5. Development Directives & AI Integration

* **Lore Database / RAG Architecture:** All AI-generated quests, dialogue, and NPCs must reference the structured lore (Houses, Characters, Factions).
* **Morality & Consequences:** AI behaviors and quests adjust dynamically based on whether a player is acting as a Guardian, Judge, Vengeance-seeker, or Fallen Paladin.

> *"Choose your element. Forge your oath. Earn your wings. Become a Paladin."*


## Seed Node 01 Registration Desk & Spatial World View
As of Stage 1+, **tr7n7nt7.com** renders as an interactive 3D in-world viewport positioned at the **Registration Desk of Seed Node 01** ():
- **3D World Viewport**: Features an interactive obsidian/tungsten registration counter, holographic Seraph terminal (), and high-altitude spire windows overlooking Earth's planetary horizon.
- **Auto-Playing Music**: Plays the official *Guardians Creed Spiritual Rap OST* automatically with seamless gesture unlock and procedural cyber-synth fallback.
- **Programmable Elemental Spell Matrix**: Supports natural language prompt compilation and Gemini AI Oracle synthesis for Fire, Water, Earth, Air, and Aether skills, saved persistently in the Seed Node Grimoire.
- **Celestial Angelic Oracle & Lore Generator (`GEMINI ORACLE` Tab)**: Connects via the local AI Revolver (`:8084`) and ChaCha20-encrypted Atlantis Cluster Vault (`:8081`) to run live streaming (`gemini-4-hydrogen`, `gemini-4-argon`, `gemini-4-carbon`, `gpt-4o`, or Auto Revolver) across three modes (`NPC Dialogue`, `Angelic Lore Codex`, and `4-Act Daily Episode`) featuring **Julian "Jules" Vance** and all canonical **Seven Daughters** (`Maia`, `Alcyone`, `Asterope`, `Celaeno`, `Electra`, `Taygete`, `Merope`).
- **Complete Architecture Docs**: See [docs/SEEDNODE_ELEMENTAL_SYSTEM.md](docs/SEEDNODE_ELEMENTAL_SYSTEM.md) for technical specifications.
