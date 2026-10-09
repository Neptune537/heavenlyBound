# The Complete 3D Anime Character Production Pipeline
## (VRoid Studio ➔ Mixamo ➔ Blender ➔ glTF/GLB ➔ Fluorite / Filament / Three.js)

This document provides the exact end-to-end workflow to replace the placeholder primitives with fully rigged, animated 3D anime characters (like **`tritonSama`** and the **`Boar Fiend`** boss) in the *Seraphim Unbound* Stage 2 engine.

---

## 🏛️ Pipeline Topology

```text
[VRoid Studio] (Create 3D Anime Mesh & Textures)
       │
       ▼ (Export .VRM)
[VRM to FBX Converter / Blender] (Prepare Bone Rig for Mixamo)
       │
       ▼ (Upload .FBX to Mixamo.com)
[Mixamo Animation Library] (Download Martial Arts & Action Clips)
       ├─► Idle (Wuxia Combat Stance)
       ├─► Sprint / Run
       ├─► Attack 1: Crescent Slash (Primary Weapon Strike)
       ├─► Attack 2: Flying Kick (Nirvana Kick)
       ├─► Attack 3: Palm Strike (Dragon Palm)
       ├─► Attack 4: Sweep Kick (Gale Sweep)
       ├─► Evasion: Dodge Roll (Shadow Dash)
       └─► Air Leap
       │
       ▼ (Export as single optimized .GLB with animation tracks)
[stage2_flutter_pwa/assets/models/characters/hero.glb]
       │
       ▼
[GltfCharacterLoader / Fluorite Engine / Three.js PWA]
```

---

## Step 1: Create the 3D Anime Character in VRoid Studio (Free)

1. Download and launch **[VRoid Studio](https://vroid.com/en/studio)** (Free on Steam / Windows).
2. Use the intuitive character customization sliders:
   - **Hairstyle:** Create the flowing, spiky celestial cyan hair.
   - **Face & Eyes:** Set anime eye textures, celestial cyan iris, and facial markings.
   - **Outfit:** Choose or customize Wuxia robes / cyber-sentai jacket with white and azure tones.
   - **Body Proportions:** Match the athletic heroic anime warrior aesthetic.
3. Click **Export** in the top right ➔ **Export as VRM**.
   - Set Polygon Reduction / Optimization if targeting mobile.
   - Save file as `tritonsama.vrm`.

---

## Step 2: Animate with Mixamo (Free)

VRM files already have standard humanoid bone weights. To bind martial arts animations:

1. **Option A: Automated Web Tool (Fastest):**
   - Use the free web tool **[VRM to Mixamo](https://vrm-to-mixamo.pages.dev/)** or **Blender VRM Addon**.
   - Drop `tritonsama.vrm` to export `tritonsama_mixamo.fbx`.
2. **Option B: Upload to Mixamo:**
   - Go to **[Mixamo.com](https://www.mixamo.com/)** (Free with Adobe ID).
   - Click **Upload Character** and select your `.fbx`.
3. **Search and Download Core Martial Arts Clips:**
   - Search `Martial Arts` / `Combat`:
     1. **Idle:** `Martial Arts Ready Idle`
     2. **Run:** `Fast Run` or `Sprint With Weapon`
     3. **Attack 1:** `Great Sword Slash` or `Katana Horizontal Slash`
     4. **Attack 2 (Nirvana Kick):** `Flying Kick` / `Tornado Kick`
     5. **Attack 3 (Dragon Palm):** `Palm Strike` / `Karate Strike`
     6. **Attack 4 (Gale Sweep):** `Low Kick Sweep` / `Breakdance Sweep`
     7. **Dash:** `Dodge Roll` or `Dive Roll`
   - For each clip, click **Download**:
     - Format: **FBX for Unity / Blender (.fbx)**
     - Skin: **Without Skin** (for the subsequent animation clips to save memory).

---

## Step 3: Bundle into a Game-Ready `.GLB` (in Blender)

1. Open **Blender** (Free).
2. Import `tritonsama_mixamo.fbx`.
3. Import the downloaded animation `.fbx` files.
4. In the **Nonlinear Animation (NLA)** editor, push down each action as a named track:
   - `Idle_Wuxia_Ready`
   - `Sprint_Martial`
   - `Slash_Crescent_Combo`
   - `Martial_Nirvana_Kick`
   - `Chi_Dragon_Palm`
   - `Low_Gale_Sweep`
   - `Dodge_Shadow_Dash`
5. Go to **File ➔ Export ➔ glTF 2.0 (.glb)**:
   - Format: **glTF Binary (.glb)**
   - Under **Animation**: Check **Group by NLA Track**, **Export Deformation Bones Only**.
6. Save the exported file directly into:
   ```text
   stage2_flutter_pwa/assets/models/characters/hero.glb
   ```

---

## Step 4: The Demon Bull Boss (`bullface_fiend.glb`)

Follow the identical process for the boss:
1. Grab a free Minotaur / Demon Bull model (e.g. from Sketchfab, Mixamo characters like *Mutant* or *Vanguard*, or Kenney assets).
2. Apply `Heavy Smash`, `Roar`, `Cleave`, and `Charge` animations from Mixamo.
3. Export as `.glb` and drop into:
   ```text
   stage2_flutter_pwa/assets/models/monsters/bullface_fiend.glb
   ```

---

## Step 5: How the Engine Loads It

In Flutter:
```dart
import 'package:seraphim_stage2_pwa/game/gltf_character_loader.dart';

// 1. Load the hero configuration
final heroConfig = CharacterModelConfig.defaultHero();

// 2. Initialize Skeletal Animation Controller
final animController = SkeletalAnimationController(config: heroConfig);

// 3. Play action with precise hit-frame damage synchronization:
animController.playState(
  CharacterAnimationState.nirvanaKick,
  onHitFrame: () {
    // Exact moment the flying kick connects!
    targetBoss.takeDamage(652);
    spawnVfxImpact(targetBoss.position);
  },
);
```

In the Web PWA ([`preview.html`](file:///c:/Users/blue-/Projects/heavenlyBound/stage2_flutter_pwa/preview.html)), the engine includes `THREE.GLTFLoader()`. When `assets/models/characters/hero.glb` exists, it automatically replaces the procedural mesh with the full VRoid model and triggers the Mixamo animation clips seamlessly!
