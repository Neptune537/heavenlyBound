import sys

with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'r', encoding='utf-8') as f:
    html = f.read()

# 1. Add tactical state variables and weapon mesh builder
tactical_js_state = """
    // =========================================================================
    // TACTICAL FPS & WARZONE HUD STATE (Images 1 & 2)
    // =========================================================================
    let isAimingDownSights = false;
    let fpsPitch = 0.0; // Pitch angle in radians (-1.2 to 1.2)
    let fpsYaw = 0.0;   // Yaw angle in radians (0 to 2*PI)
    let playerAmmoClip = 20;
    let playerAmmoReserve = 148;
    let isFiringWeapon = false;

    // Build Procedural 3D Tactical M4A1 Assault Rifle Viewmodel
    function buildTacticalRifleMesh() {
      const v = [];
      // Matte black / dark carbon receiver
      pushBox(v, 0, 0, 0, 0.07, 0.12, 0.42, 0.12, 0.13, 0.15, 0.99);
      // Rifle barrel & compensator muzzle
      pushBox(v, 0, 0.02, 0.32, 0.035, 0.035, 0.35, 0.08, 0.09, 0.10, 0.99);
      // Picatinny quad-rail handguard
      pushBox(v, 0, 0.015, 0.20, 0.065, 0.075, 0.24, 0.18, 0.18, 0.19, 0.99);
      // Curved STANAG 30-round magazine
      pushBox(v, 0, -0.15, 0.06, 0.05, 0.18, 0.085, 0.15, 0.14, 0.12, 0.99);
      // Ergonomic pistol grip
      pushBox(v, 0, -0.12, -0.12, 0.05, 0.14, 0.06, 0.14, 0.12, 0.10, 0.99);
      // Collapsible SOPMOD buttstock
      pushBox(v, 0, -0.01, -0.32, 0.065, 0.14, 0.24, 0.16, 0.16, 0.18, 0.99);
      // Holographic / Reflex Red-Dot Sight Housing
      pushBox(v, 0, 0.09, 0.04, 0.065, 0.08, 0.14, 0.10, 0.11, 0.13, 0.99);
      // Collimator glass lens frame
      pushBox(v, 0, 0.11, 0.04, 0.05, 0.055, 0.02, 0.05, 0.85, 0.95, 0.95);
      return createMeshVao(v);
    }
"""

if 'buildTacticalRifleMesh' not in html:
    # Inject before const meshes = {
    target = '    const meshes = {'
    html = html.replace(target, tactical_js_state + '\n' + target)

    # Add tacticalRifle to meshes
    html = html.replace('kuroshioTitan: buildProceduralKuroshioTitan(0.12, 0.55, 0.95),',
                        'kuroshioTitan: buildProceduralKuroshioTitan(0.12, 0.55, 0.95),\n      tacticalRifle: buildTacticalRifleMesh(),')

print('Tactical rifle mesh added.')

with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'w', encoding='utf-8') as f:
    f.write(html)
