import sys
from pathlib import Path

def patch_air_strikes_and_explosions():
    html_path = Path(r"c:\Users\blue-\projects\heavenlyBound\dist\index.html")
    with open(html_path, "r", encoding="utf-8") as f:
        content = f.read()

    # 1. Insert Stealth Bomber & Explosion Mesh Builders
    needle1 = "function buildProceduralKuroshioTitan(r, g, b) {"
    idx1 = content.find(needle1)
    if idx1 == -1:
        print("[ERROR] Could not find buildProceduralKuroshioTitan")
        return
    end_titan = content.find("return createMeshVao(v);\n    }", idx1)
    if end_titan == -1:
        print("[ERROR] Could not find end of buildProceduralKuroshioTitan")
        return
    insert_pos1 = end_titan + len("return createMeshVao(v);\n    }")

    new_mesh_funcs = """

    // =========================================================================
    // STEALTH BOMBER B-2 & CARPET STRIKE EXPLOSION SHOCKWAVE MESHES
    // =========================================================================
    function buildStealthBomberMesh() {
      const v = [];
      // Angular stealth flying-wing hull (radar absorbent graphite black)
      pushBox(v, 0, 0, 0, 7.5, 0.75, 4.2, 0.12, 0.13, 0.15, 0.99);
      // Needle nose & stealth cockpit canopy
      pushBox(v, 0, 0.25, -2.8, 2.2, 0.45, 3.2, 0.08, 0.09, 0.10, 0.99);
      pushBox(v, 0, 0.55, -1.8, 1.4, 0.35, 1.8, 0.18, 0.75, 0.95, 0.98); // gold-tint canopy
      // Swept flying wing panels
      for (const s of [-1, 1]) {
        pushBox(v, s * 6.5, -0.05, 0.4, 6.8, 0.32, 3.4, 0.11, 0.12, 0.14, 0.99);
        pushBox(v, s * 13.0, -0.10, 1.4, 6.6, 0.22, 2.6, 0.10, 0.11, 0.13, 0.99);
        pushBox(v, s * 18.5, -0.14, 2.2, 5.2, 0.15, 1.8, 0.09, 0.10, 0.12, 0.99);
        // Jet exhaust trenches
        pushBox(v, s * 2.8, 0.15, 2.1, 1.6, 0.35, 1.2, 0.04, 0.04, 0.05, 0.99);
        // Trailing thermal glowing reheat
        pushBox(v, s * 2.8, 0.12, 2.8, 1.1, 0.20, 0.6, 1.00, 0.55, 0.15, 0.99);
      }
      return createMeshVao(v);
    }

    function buildBombExplosionMesh() {
      const v = [];
      // Multi-tier fiery explosion fireball & shockwave smoke ring
      pushBox(v, 0, 3.5, 0, 5.5, 7.0, 5.5, 1.00, 0.45, 0.05, 0.98); // core fireball
      pushBox(v, 0, 7.5, 0, 7.2, 5.5, 7.2, 1.00, 0.72, 0.12, 0.96); // mid fire plume
      pushBox(v, 0, 12.0, 0, 9.5, 6.0, 9.5, 0.28, 0.24, 0.22, 0.94); // black billowing smoke
      // Ground shockwave ring
      for (let i = 0; i < 8; i++) {
        const a = (i / 8) * Math.PI * 2;
        pushBox(v, Math.cos(a) * 8.5, 0.6, Math.sin(a) * 8.5, 3.2, 0.8, 3.2, 0.85, 0.55, 0.20, 0.95);
      }
      return createMeshVao(v);
    }
"""
    content = content[:insert_pos1] + new_mesh_funcs + content[insert_pos1:]
    print("[SUCCESS] Added buildStealthBomberMesh & buildBombExplosionMesh")

    # 2. Add stealthBomber and bombExplosion to meshes dict
    needle2 = "sunDisk: buildSunDiskMesh(),"
    idx2 = content.find(needle2)
    if idx2 == -1:
        print("[ERROR] Could not find sunDisk in meshes")
        return
    insert_pos2 = idx2 + len(needle2)
    new_mesh_entries = """
      stealthBomber: buildStealthBomberMesh(),
      bombExplosion: buildBombExplosionMesh(),"""
    content = content[:insert_pos2] + new_mesh_entries + content[insert_pos2:]
    print("[SUCCESS] Added stealthBomber & bombExplosion to meshes dict")

    # 3. Add activeStealthBombers and activeExplosions lists and callStealthBomberStrike function
    needle3 = "function fireElementalProjectile() {"
    idx3 = content.find(needle3)
    if idx3 == -1:
        print("[ERROR] Could not find fireElementalProjectile")
        return
    strike_logic = """
    // Active B-2 Stealth Bomber Airstrikes & Multi-Detonation Explosions
    const activeStealthBombers = [];
    const activeExplosions = [];

    function callStealthBomberStrike(targetX, targetZ) {
      const altitude = 42.0;
      const startZ = targetZ - 380.0;
      const endZ = targetZ + 380.0;
      const speed = 190.0; // Supersonic frontline run
      activeStealthBombers.push({
        x: targetX,
        y: altitude,
        z: startZ,
        targetX,
        targetZ,
        endZ,
        speed,
        bombsDropped: 0,
        totalBombs: 8,
        life: 4.5
      });
      playSirenSfx(140, 1.2, 'sawtooth', 0.0);
      const hint = document.getElementById('placement-hint');
      if (hint) {
        hint.textContent = '✈️ B-2 STEALTH BOMBER FLIGHT INBOUND — CARPET STRIKE ACTIVE!';
        hint.style.color = '#ff9900';
        setTimeout(() => { if (hint.textContent.includes('STEALTH')) hint.textContent = 'READY'; }, 2400);
      }
    }
    window.callStealthBomberStrike = callStealthBomberStrike;

"""
    content = content[:idx3] + strike_logic + content[idx3:]
    print("[SUCCESS] Added callStealthBomberStrike and animation state")

    # 4. Add 'b' key shortcut to call stealth bomber carpet strike
    needle4 = "if (k === ' ' || k === 'f') {"
    idx4 = content.find(needle4)
    if idx4 == -1:
        print("[ERROR] Could not find projectile fire key listener")
        return
    key_patch = """if (k === 'b' || k === 'v') {
        callStealthBomberStrike(footmanPos.x, footmanPos.z + 45.0 * Math.cos(footmanHeading));
      }
      """
    content = content[:idx4] + key_patch + content[idx4:]
    print("[SUCCESS] Bound 'B' key to B-2 Stealth Bomber Carpet Strike")

    # 5. Render Stealth Bombers & Carpet Strike Explosions in renderLoop
    needle5 = "// 7. Draw Ballistic Tracers & Orbital Ion Cannon Beams on Ground"
    idx5 = content.find(needle5)
    if idx5 == -1:
        print("[ERROR] Could not find tracer rendering loop")
        return
    render_patch = """// 6e. Render B-2 Stealth Bombers in Formation & Carpet Bomb Strikes
            for (let bIdx = activeStealthBombers.length - 1; bIdx >= 0; bIdx--) {
              const b = activeStealthBombers[bIdx];
              b.z += b.speed * dt;
              // Drop bombs when passing over target zone
              if (b.bombsDropped < b.totalBombs && b.z >= (b.targetZ - 80.0 + b.bombsDropped * 20.0)) {
                b.bombsDropped++;
                const spreadX = (Math.random() - 0.5) * 16.0;
                const bombX = b.x + spreadX;
                const bombZ = b.z;
                const groundY = terrainHeight(bombX, bombZ);
                activeExplosions.push({
                  x: bombX,
                  y: groundY,
                  z: bombZ,
                  scale: 0.2,
                  maxScale: 2.8 + Math.random() * 0.8,
                  life: 1.2
                });
                playSirenSfx(65 + Math.random() * 30, 0.45, 'triangle', spreadX / 20.0);
              }

              // Render Lead Stealth Bomber
              if (meshes.stealthBomber) {
                const bMat = mat4Model(b.x, b.y, b.z, 0.0, 1.45, 1.45, 1.45);
                drawMesh(meshes.stealthBomber, bMat);
                // Wingman Left & Right (V-Formation from Trailer)
                const wingmanL = mat4Model(b.x - 28.0, b.y + 4.5, b.z - 18.0, 0.0, 1.35, 1.35, 1.35);
                const wingmanR = mat4Model(b.x + 28.0, b.y + 4.5, b.z - 18.0, 0.0, 1.35, 1.35, 1.35);
                drawMesh(meshes.stealthBomber, wingmanL);
                drawMesh(meshes.stealthBomber, wingmanR);
              }

              if (b.z > b.endZ) {
                activeStealthBombers.splice(bIdx, 1);
              }
            }

            // 6f. Render Volumetric Carpet Strike Explosions
            for (let eIdx = activeExplosions.length - 1; eIdx >= 0; eIdx--) {
              const exp = activeExplosions[eIdx];
              exp.life -= dt;
              exp.scale += (exp.maxScale - exp.scale) * 8.0 * dt;
              if (meshes.bombExplosion && exp.life > 0.0) {
                const s = exp.scale;
                const expMat = mat4Model(exp.x, exp.y, exp.z, now * 0.002 + eIdx, s, s * 1.2, s);
                drawMesh(meshes.bombExplosion, expMat);
              }
              if (exp.life <= 0.0) {
                activeExplosions.splice(eIdx, 1);
              }
            }

            """
    content = content[:idx5] + render_patch + content[idx5:]
    print("[SUCCESS] Added Stealth Bomber formation & Carpet Strike Explosions to render loop")

    with open(html_path, "w", encoding="utf-8") as f:
        f.write(content)
    print("[ALL DONE] dist/index.html updated successfully with trailer feature parity!")

if __name__ == "__main__":
    patch_air_strikes_and_explosions()
