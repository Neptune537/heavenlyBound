import sys

with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'r', encoding='utf-8') as f:
    html = f.read()

# 1. Update setCameraRegime(mode) to support mode === 'fps'
old_cam_snippet = """      if (mode === 'avatar') {"""
new_cam_snippet = """      // Toggle Tactical HUD visibility based on mode
      const isFps = (mode === 'fps');
      document.getElementById('fps-tactical-compass')?.classList.toggle('active', isFps);
      document.getElementById('fps-circular-radar')?.classList.toggle('active', isFps);
      document.getElementById('fps-tactical-ammo')?.classList.toggle('active', isFps);
      document.getElementById('fps-squad-roster')?.classList.toggle('active', isFps);
      if (!isFps) {
        document.getElementById('tactical-ads-scope')?.classList.remove('active');
        isAimingDownSights = false;
      }

      if (mode === 'fps') {
        const ty = terrainHeight(footmanPos.x, footmanPos.z);
        fpsYaw = footmanHeading;
        fpsPitch = 0.0;
        camPos = { x: footmanPos.x, y: ty + 1.72, z: footmanPos.z };
        camLook = {
          x: footmanPos.x + Math.sin(fpsYaw) * 10.0,
          y: ty + 1.72 + Math.tan(fpsPitch) * 10.0,
          z: footmanPos.z + Math.cos(fpsYaw) * 10.0
        };
        const hint = document.getElementById('placement-hint');
        if (hint) {
          hint.textContent = '🎯 BOOTS-ON-THE-GROUND TACTICAL FPS ENGAGED (WASD: MOVE | RMB: ADS | LMB: FIRE | V: GLOBE)';
          hint.style.color = '#e69138';
          setTimeout(() => { if (hint.textContent.includes('BOOTS-ON-THE-GROUND')) hint.textContent = 'READY'; }, 4000);
        }
      } else if (mode === 'avatar') {"""

if 'if (mode === \'fps\') {' not in html:
    html = html.replace(old_cam_snippet, new_cam_snippet)

# 2. Update isGroundRegime to include 'fps'
old_ground_regime = "const isGroundRegime = cameraRegime === 'ground' || cameraRegime === 'mech' || cameraRegime === 'avatar';"
new_ground_regime = "const isGroundRegime = cameraRegime === 'ground' || cameraRegime === 'mech' || cameraRegime === 'avatar' || cameraRegime === 'fps';"

html = html.replace(old_ground_regime, new_ground_regime)

# 3. Add FPS camera handling in renderLoop
old_avatar_cam_loop = """        if (cameraRegime === 'avatar') {"""
new_fps_cam_loop = """        if (cameraRegime === 'fps') {
          // Authentic First-Person Shooter Eye Camera
          const ty = terrainHeight(footmanPos.x, footmanPos.z);
          // Head bobbing when walking/sprinting
          let bobY = 0.0, bobSide = 0.0;
          if (isPlayerMoving) {
            const stepFreq = curMoveSpeed > 12.0 ? 0.016 : 0.010;
            bobY = Math.abs(Math.sin(now * stepFreq)) * 0.06;
            bobSide = Math.cos(now * stepFreq * 0.5) * 0.03;
          }
          const eyeY = ty + 1.72 + bobY;
          camPos.x = footmanPos.x + bobSide * Math.cos(fpsYaw);
          camPos.y = eyeY;
          camPos.z = footmanPos.z - bobSide * Math.sin(fpsYaw);

          camLook.x = camPos.x + Math.sin(fpsYaw) * Math.cos(fpsPitch) * 10.0;
          camLook.y = camPos.y + Math.sin(fpsPitch) * 10.0;
          camLook.z = camPos.z + Math.cos(fpsYaw) * Math.cos(fpsPitch) * 10.0;
          footmanHeading = fpsYaw;
        } else if (cameraRegime === 'avatar') {"""

if 'if (cameraRegime === \'fps\') {' not in html:
    html = html.replace(old_avatar_cam_loop, new_fps_cam_loop)

# 4. Render first-person rifle viewmodel in front of camera
rifle_render_snippet = """
          // =========================================================================
          // RENDER FIRST-PERSON 3D TACTICAL RIFLE (Images 1 & 2)
          // =========================================================================
          if (cameraRegime === 'fps' && meshes.tacticalRifle) {
            // Position weapon relative to camera eye
            const forward = [Math.sin(fpsYaw) * Math.cos(fpsPitch), Math.sin(fpsPitch), Math.cos(fpsYaw) * Math.cos(fpsPitch)];
            const right = [Math.cos(fpsYaw), 0, -Math.sin(fpsYaw)];
            const up = [-Math.sin(fpsYaw) * Math.sin(fpsPitch), Math.cos(fpsPitch), -Math.cos(fpsYaw) * Math.sin(fpsPitch)];

            // Hip-fire offset vs ADS center-screen alignment
            const offsetX = isAimingDownSights ? 0.0 : 0.16;
            const offsetY = isAimingDownSights ? -0.075 : -0.15;
            const offsetZ = isAimingDownSights ? 0.32 : 0.38;

            const wx = camPos.x + forward[0] * offsetZ + right[0] * offsetX + up[0] * offsetY;
            const wy = camPos.y + forward[1] * offsetZ + right[1] * offsetX + up[1] * offsetY;
            const wz = camPos.z + forward[2] * offsetZ + right[2] * offsetX + up[2] * offsetY;

            // Recoil kickback on fire
            const recoilZ = isFiringWeapon ? -0.025 : 0.0;
            const rifleMat = mat4ModelArticulated(wx, wy, wz, fpsYaw, fpsPitch, 0.0, 0.95, 0.95, 0.95);
            drawMesh(meshes.tacticalRifle, rifleMat);
          }
"""

if 'RENDER FIRST-PERSON 3D TACTICAL RIFLE' not in html:
    # Inject right before avatar render on ground
    target = '// Render Player\'s SimReady Seraph Avatar on Ground'
    html = html.replace(target, rifle_render_snippet + '\n          ' + target)

# 5. Add tactical input listeners: RMB for ADS, LMB for firing, V for toggle globe/fps, pointer lock/drag look
tactical_listeners = """
    // Tactical Keyboard Shortcuts & View Toggle
    window.addEventListener('keydown', e => {
      const k = e.key.toLowerCase();
      if (k === 'v') {
        // Instant Seamless Switch between Orbital God's Eye Globe and Boots-on-Ground FPS
        setCameraRegime(cameraRegime === 'fps' ? 'globe' : 'fps');
      }
    });

    // Right-Click Aim-Down-Sights (ADS) & Left-Click Tactical Firing
    canvas.addEventListener('contextmenu', e => {
      if (cameraRegime === 'fps') e.preventDefault();
    });

    canvas.addEventListener('mousedown', e => {
      if (cameraRegime === 'fps') {
        if (e.button === 2) {
          // Right-click: Aim Down Sights (ADS)
          e.preventDefault();
          isAimingDownSights = true;
          document.getElementById('tactical-ads-scope')?.classList.add('active');
        } else if (e.button === 0) {
          // Left-click: Fire weapon
          triggerTacticalFire();
        }
      }
    });

    window.addEventListener('mouseup', e => {
      if (e.button === 2 && isAimingDownSights) {
        isAimingDownSights = false;
        document.getElementById('tactical-ads-scope')?.classList.remove('active');
      }
    });

    // Tactical Weapon Fire Routine with Bullet Tracer & Hit Feedback
    function triggerTacticalFire() {
      if (playerAmmoClip <= 0) {
        playerAmmoClip = 20; // Auto-reload
        playSirenSfx(280, 0.12, 'sawtooth', 0.1);
        return;
      }
      playerAmmoClip--;
      const clipEl = document.getElementById('ammo-clip-val');
      if (clipEl) clipEl.textContent = playerAmmoClip;

      isFiringWeapon = true;
      setTimeout(() => { isFiringWeapon = false; }, 80);

      // Play tactical gunshot SFX
      playSirenSfx(140, 0.08, 'sawtooth', 0.2);

      // Spawn high-velocity bullet tracer along camera ray
      const speed = 120.0;
      const origin = [camPos.x, camPos.y - 0.05, camPos.z];
      const dir = [Math.sin(fpsYaw) * Math.cos(fpsPitch), Math.sin(fpsPitch), Math.cos(fpsYaw) * Math.cos(fpsPitch)];
      playerProjectiles.push({
        pos: origin,
        vel: [dir[0] * speed, dir[1] * speed, dir[2] * speed],
        seal: 'Fire',
        color: [1.0, 0.85, 0.2],
        life: 1.8
      });

      // Show Warzone +100 XP / Headshot Feedback
      const hitEl = document.getElementById('tactical-hit-feedback');
      if (hitEl) {
        hitEl.textContent = (Math.random() > 0.4) ? '+100 HEADSHOT' : '+100 KILL';
        hitEl.classList.add('show');
        setTimeout(() => hitEl.classList.remove('show'), 450);
      }
    }
"""

if 'triggerTacticalFire' not in html:
    target = '    function handleGroundTap(clientX, clientY) {'
    html = html.replace(target, tactical_listeners + '\n    ' + target)

# 6. Update pointer movement in FPS mode for seamless look
old_pointer_move = """      const sign = invertControls ? -1 : 1;
      // Authentic planetary orbit drag: rotating longitude (theta) and latitude (phi)
      globeTheta += dx * 0.0055 * sign;
      globePhi   -= dy * 0.0045 * sign;
      updateGlobeCamera();"""

new_pointer_move = """      const sign = invertControls ? -1 : 1;
      if (cameraRegime === 'fps') {
        // First-Person Look / Aiming controls
        const sens = isAimingDownSights ? 0.0022 : 0.0042;
        fpsYaw += dx * sens * sign;
        fpsPitch = Math.max(-1.3, Math.min(1.3, fpsPitch - dy * sens * sign));
      } else {
        // Authentic planetary orbit drag: rotating longitude (theta) and latitude (phi)
        globeTheta += dx * 0.0055 * sign;
        globePhi   -= dy * 0.0045 * sign;
        updateGlobeCamera();
      }"""

if 'cameraRegime === \'fps\'' not in html:
    html = html.replace(old_pointer_move, new_pointer_move)

with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'w', encoding='utf-8') as f:
    f.write(html)

print('FPS logic, weapon viewmodel, and controls injected successfully.')
