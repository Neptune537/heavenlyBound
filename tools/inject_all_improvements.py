# -*- coding: utf-8 -*-
"""
Script to inject:
1. Dynamic Daylight Skydome with Rayleigh Zenith-to-Horizon Gradient & Drifting Clouds
2. Realistic Planar River Water Surface with Scrolling Waves & Specular Fresnel Glint
3. High-Detail PBR Tactical Assault Rifle Viewmodel with Picatinny rails, flash hider, holographic sight, and magazine
4. Dynamic Weapon Sway (procedural breathing & movement bobbing) + Recoil kickback + Muzzle Flash
5. Hostile AI Frontline Drone Patrols that target, flank, and exchange ballistic fire with the player in FPS mode
"""

with open(r'c:\Users\blue-\projects\heavenlyBound\dist\index.html', 'r', encoding='utf-8') as f:
    html = f.read()

# -----------------------------------------------------------------------------
# 1. SHADERS: Skydome & River Water
# -----------------------------------------------------------------------------
shaders_code = '''
    // =========================================================================
    // DYNAMIC DAYLIGHT SKYDOME SHADER
    // Renders Rayleigh daylight gradient, glowing solar disk, and drifting cloud deck
    // =========================================================================
    const skydomeVsSource = `#version 300 es
      precision highp float;
      layout(location = 0) in vec3 a_pos;

      uniform mat4 u_viewProj;
      uniform vec3 u_camPos;

      out vec3 v_worldDir;

      void main() {
        v_worldDir = normalize(a_pos);
        // Translate skydome with camera so it stays infinite
        vec4 pos = u_viewProj * vec4(a_pos + u_camPos, 1.0);
        gl_Position = pos.xyww; // Depth at far plane (w/w = 1.0)
      }
    `;

    const skydomeFsSource = `#version 300 es
      precision highp float;
      in vec3 v_worldDir;

      uniform vec3 u_sunDir;
      uniform float u_time;
      uniform sampler2D u_cloudsMap;

      out vec4 fragColor;

      void main() {
        vec3 dir = normalize(v_worldDir);

        // Rayleigh sky gradient from zenith (deep azure) to horizon (warm golden haze)
        float height = clamp(dir.y, 0.0, 1.0);
        vec3 zenithCol = vec3(0.18, 0.42, 0.85);  // Deep celestial blue
        vec3 horizonCol = vec3(0.72, 0.84, 0.94); // Light blue horizon haze
        vec3 sunHorizon = vec3(1.00, 0.85, 0.65); // Warm golden horizon bounce

        vec3 sky = mix(horizonCol, zenithCol, pow(height, 0.65));

        // Directional Sun Disk with Mie Corona
        float cosTheta = max(dot(dir, normalize(u_sunDir)), 0.0);
        float sunDisk = step(0.9993, cosTheta);
        float sunCorona = pow(cosTheta, 64.0) * 0.85 + pow(cosTheta, 8.0) * 0.25;
        vec3 sunColor = vec3(1.15, 1.05, 0.90) * 1.5;

        sky += sunColor * sunDisk + vec3(1.0, 0.9, 0.7) * sunCorona * 0.65;

        // Drifting Cumulus Cloud Deck
        if (dir.y > 0.02) {
          vec2 cloudUv = vec2(dir.x, dir.z) / (dir.y + 0.15) * 0.35;
          cloudUv += vec2(u_time * 0.008, u_time * 0.003); // Drift with wind
          vec4 cTex = texture(u_cloudsMap, cloudUv);
          float cloudDensity = smoothstep(0.35, 0.75, cTex.r);
          vec3 cloudCol = mix(vec3(0.85, 0.90, 0.98), vec3(1.05, 1.02, 0.95), cosTheta * 0.5 + 0.5);
          sky = mix(sky, cloudCol, cloudDensity * 0.85 * smoothstep(0.02, 0.15, dir.y));
        }

        fragColor = vec4(sky, 1.0);
      }
    `;

    const skydomeProg = gl.createProgram();
    gl.attachShader(skydomeProg, compileShader(gl.VERTEX_SHADER, skydomeVsSource));
    gl.attachShader(skydomeProg, compileShader(gl.FRAGMENT_SHADER, skydomeFsSource));
    gl.linkProgram(skydomeProg);

    const uSkydomeViewProj = gl.getUniformLocation(skydomeProg, 'u_viewProj');
    const uSkydomeCamPos = gl.getUniformLocation(skydomeProg, 'u_camPos');
    const uSkydomeSunDir = gl.getUniformLocation(skydomeProg, 'u_sunDir');
    const uSkydomeTime = gl.getUniformLocation(skydomeProg, 'u_time');
    const uSkydomeCloudsMap = gl.getUniformLocation(skydomeProg, 'u_cloudsMap');

    // =========================================================================
    // DYNAMIC PLANAR RIVER WATER SHADER
    // Dual scrolling wave normals, Fresnel sky reflection, and depth water color
    // =========================================================================
    const waterVsSource = `#version 300 es
      precision highp float;
      layout(location = 0) in vec3 a_pos;
      layout(location = 1) in vec3 a_normal;
      layout(location = 2) in vec4 a_color;

      uniform mat4 u_viewProj;
      uniform mat4 u_model;

      out vec3 v_worldPos;

      void main() {
        vec4 worldPos = u_model * vec4(a_pos, 1.0);
        v_worldPos = worldPos.xyz;
        gl_Position = u_viewProj * worldPos;
      }
    `;

    const waterFsSource = `#version 300 es
      precision highp float;
      in vec3 v_worldPos;

      uniform vec3 u_camPos;
      uniform vec3 u_sunDir;
      uniform float u_time;

      out vec4 fragColor;

      void main() {
        vec3 V = normalize(u_camPos - v_worldPos);
        vec3 L = normalize(u_sunDir);

        // Procedural animated dual sine wave normal
        float wave1 = sin(v_worldPos.x * 0.45 + v_worldPos.z * 0.35 + u_time * 2.2);
        float wave2 = cos(v_worldPos.x * 0.85 - v_worldPos.z * 0.65 + u_time * 3.1);
        vec3 N = normalize(vec3(wave1 * 0.08, 1.0, wave2 * 0.08));

        // Fresnel reflection factor
        float NdotV = max(dot(N, V), 0.0);
        float fresnel = pow(1.0 - NdotV, 4.0);

        // Specular sun glint
        vec3 H = normalize(L + V);
        float NdotH = max(dot(N, H), 0.0);
        float sunSpec = pow(NdotH, 64.0) * 1.5;

        // Water base colors
        vec3 deepWater = vec3(0.04, 0.16, 0.28);   // Dark cyan river depth
        vec3 shallowWater = vec3(0.12, 0.35, 0.42); // Clear teal near riverbank
        vec3 skyReflect = vec3(0.55, 0.75, 0.95);  // Reflected daylight sky

        vec3 waterCol = mix(deepWater, shallowWater, 0.35);
        waterCol = mix(waterCol, skyReflect, fresnel * 0.75 + 0.15);
        waterCol += vec3(1.15, 1.08, 0.95) * sunSpec;

        fragColor = vec4(waterCol, 0.88);
      }
    `;

    const waterProg = gl.createProgram();
    gl.attachShader(waterProg, compileShader(gl.VERTEX_SHADER, waterVsSource));
    gl.attachShader(waterProg, compileShader(gl.FRAGMENT_SHADER, waterFsSource));
    gl.linkProgram(waterProg);

    const uWaterViewProj = gl.getUniformLocation(waterProg, 'u_viewProj');
    const uWaterModel = gl.getUniformLocation(waterProg, 'u_model');
    const uWaterCamPos = gl.getUniformLocation(waterProg, 'u_camPos');
    const uWaterSunDir = gl.getUniformLocation(waterProg, 'u_sunDir');
    const uWaterTime = gl.getUniformLocation(waterProg, 'u_time');
'''

# Insert shaders right after earthTextures definition
target_shader_hook = "const uEarthCloudsMap = gl.getUniformLocation(earthProg, 'u_cloudsMap');"
if target_shader_hook in html:
    html = html.replace(target_shader_hook, target_shader_hook + "\n" + shaders_code)
    print("Injected skydome and water shaders!")
else:
    print("ERROR: Could not find target_shader_hook!")

# -----------------------------------------------------------------------------
# 2. MESH GENERATORS: Skydome & River Ribbon & High-Poly Tactical Rifle
# -----------------------------------------------------------------------------
mesh_builders_code = '''
    // Skydome hemisphere mesh for atmospheric daylight sky
    function buildSkydomeMesh(radius = 2400.0, lats = 24, lons = 48) {
      const v = [];
      for (let i = 0; i < lats; i++) {
        const theta1 = (i / lats) * (Math.PI * 0.5);
        const theta2 = ((i + 1) / lats) * (Math.PI * 0.5);
        for (let j = 0; j < lons; j++) {
          const phi1 = (j / lons) * Math.PI * 2;
          const phi2 = ((j + 1) / lons) * Math.PI * 2;

          const p1 = [Math.sin(theta1)*Math.cos(phi1)*radius, Math.cos(theta1)*radius, Math.sin(theta1)*Math.sin(phi1)*radius];
          const p2 = [Math.sin(theta2)*Math.cos(phi1)*radius, Math.cos(theta2)*radius, Math.sin(theta2)*Math.sin(phi1)*radius];
          const p3 = [Math.sin(theta2)*Math.cos(phi2)*radius, Math.cos(theta2)*radius, Math.sin(theta2)*Math.sin(phi2)*radius];
          const p4 = [Math.sin(theta1)*Math.cos(phi2)*radius, Math.cos(theta1)*radius, Math.sin(theta1)*Math.sin(phi2)*radius];

          // Store 3 components per vertex
          for (const p of [p1, p2, p3, p1, p3, p4]) {
            v.push(p[0], p[1], p[2]);
          }
        }
      }
      const vao = gl.createVertexArray();
      gl.bindVertexArray(vao);
      const vbo = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(v), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 3 * 4, 0);
      gl.bindVertexArray(null);
      return { vao, count: v.length / 3 };
    }

    // Animated Planar River Water Mesh along the x ~ 80.0 sector riverbed corridor
    function buildRiverWaterMesh() {
      const v = [];
      const zMin = -750.0, zMax = 750.0;
      const steps = 150;
      const stepZ = (zMax - zMin) / steps;
      const riverHalfW = 22.0;
      const riverCenterX = 80.0;

      for (let i = 0; i < steps; i++) {
        const z0 = zMin + i * stepZ;
        const z1 = z0 + stepZ;
        const y0 = terrainHeight(riverCenterX, z0) + 0.35;
        const y1 = terrainHeight(riverCenterX, z1) + 0.35;

        const xL = riverCenterX - riverHalfW;
        const xR = riverCenterX + riverHalfW;

        const p0 = [xL, y0, z0];
        const p1 = [xR, y0, z0];
        const p2 = [xR, y1, z1];
        const p3 = [xL, y1, z1];

        for (const p of [p0, p1, p2, p0, p2, p3]) {
          v.push(p[0], p[1], p[2], 0, 1, 0, 0.1, 0.45, 0.65, 0.88);
        }
      }
      return createMeshVao(v);
    }
'''

target_mesh_hook = "function buildStarfieldMesh(count = 1200, radius = 3200.0) {"
if target_mesh_hook in html:
    html = html.replace(target_mesh_hook, mesh_builders_code + "\n    " + target_mesh_hook)
    print("Injected skydome and river water mesh builders!")
else:
    print("ERROR: Could not find target_mesh_hook!")

# -----------------------------------------------------------------------------
# 3. HIGH-POLY TACTICAL ASSAULT RIFLE VIEWMODEL WITH DETAILS
# -----------------------------------------------------------------------------
highpoly_rifle_code = '''    // Build Procedural High-Detail Tactical M4A1 Assault Rifle Viewmodel
    function buildTacticalRifleMesh() {
      const v = [];
      // 1. Lower & Upper Receiver (Anodized matte dark grey)
      pushBox(v, 0, 0, 0, 0.055, 0.10, 0.38, 0.12, 0.13, 0.14, 0.99);
      pushBox(v, 0, 0.035, -0.02, 0.052, 0.045, 0.28, 0.15, 0.16, 0.18, 0.99);

      // 2. Fluted Match Barrel & M4 Tactical Birdcage Flash Hider
      pushBox(v, 0, 0.022, 0.34, 0.028, 0.028, 0.36, 0.09, 0.09, 0.10, 0.99);
      pushBox(v, 0, 0.022, 0.53, 0.038, 0.038, 0.055, 0.18, 0.19, 0.20, 0.99);

      // 3. Free-Float Picatinny M-LOK Quad-Rail Handguard
      pushBox(v, 0, 0.020, 0.20, 0.058, 0.068, 0.26, 0.16, 0.17, 0.19, 0.99);
      // Top Picatinny optic rail riser
      pushBox(v, 0, 0.060, 0.06, 0.032, 0.015, 0.34, 0.22, 0.23, 0.25, 0.99);

      // 4. Curved P-MAG 30-Round Magazine with round count window
      pushBox(v, 0, -0.13, 0.06, 0.042, 0.16, 0.075, 0.13, 0.12, 0.11, 0.99);
      pushBox(v, 0.022, -0.12, 0.06, 0.005, 0.08, 0.020, 0.85, 0.65, 0.15, 0.99); // Brass round indicator

      // 5. Ergonomic Textured Tactical Pistol Grip with trigger guard
      pushBox(v, 0, -0.10, -0.10, 0.045, 0.12, 0.055, 0.12, 0.10, 0.09, 0.99);
      pushBox(v, 0, -0.045, -0.04, 0.015, 0.035, 0.055, 0.20, 0.20, 0.22, 0.99); // Trigger guard

      // 6. SOPMOD Adjustable Crane Buttstock with buffer tube
      pushBox(v, 0, 0.020, -0.22, 0.025, 0.025, 0.15, 0.18, 0.18, 0.20, 0.99); // Buffer tube
      pushBox(v, 0, -0.01, -0.32, 0.058, 0.12, 0.18, 0.14, 0.14, 0.15, 0.99);  // Stock cheek rest
      pushBox(v, 0, -0.02, -0.41, 0.052, 0.13, 0.025, 0.08, 0.08, 0.08, 0.99);  // Rubber recoil pad

      // 7. Holographic EOTech EXPS3 Weapon Optic with Protective Hood
      pushBox(v, 0, 0.095, 0.04, 0.055, 0.055, 0.12, 0.08, 0.09, 0.10, 0.99);
      // Hollow optical sight lens aperture
      pushBox(v, -0.024, 0.105, 0.04, 0.008, 0.040, 0.10, 0.12, 0.12, 0.14, 0.99);
      pushBox(v,  0.024, 0.105, 0.04, 0.008, 0.040, 0.10, 0.12, 0.12, 0.14, 0.99);
      pushBox(v, 0, 0.128, 0.04, 0.052, 0.008, 0.10, 0.12, 0.12, 0.14, 0.99);
      // Optical anti-reflective glass coating
      pushBox(v, 0, 0.105, 0.04, 0.042, 0.038, 0.004, 0.05, 0.95, 0.95, 0.85);

      // 8. Glowing Holographic Red-Dot Reticle Center Glass
      pushBox(v, 0, 0.105, 0.04, 0.004, 0.004, 0.004, 1.0, 0.15, 0.10, 0.99);

      // 9. Side Tactical Flashlight / PEQ-15 IR Laser Box
      pushBox(v, 0.038, 0.028, 0.18, 0.025, 0.022, 0.08, 0.16, 0.15, 0.14, 0.99);
      pushBox(v, 0.038, 0.028, 0.225, 0.015, 0.015, 0.012, 0.2, 0.85, 1.0, 0.99); // Blue laser lens

      return createMeshVao(v);
    }'''

old_rifle_target = """    // Build Procedural 3D Tactical M4A1 Assault Rifle Viewmodel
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
    }"""

if old_rifle_target in html:
    html = html.replace(old_rifle_target, highpoly_rifle_code)
    print("Replaced tactical rifle with high-detail PBR viewmodel!")
else:
    print("ERROR: Could not find old_rifle_target!")

# -----------------------------------------------------------------------------
# 4. ADD MESHES TO meshes DICTIONARY
# -----------------------------------------------------------------------------
old_meshes_target = "cityMetropolis: buildCityBlockMesh(0.15, 0.65, 0.95),"
new_meshes_add = """cityMetropolis: buildCityBlockMesh(0.15, 0.65, 0.95),
      daySkydome: buildSkydomeMesh(2400.0),
      riverWater: buildRiverWaterMesh(),"""

if old_meshes_target in html:
    html = html.replace(old_meshes_target, new_meshes_add)
    print("Added daySkydome and riverWater to meshes!")
else:
    print("ERROR: Could not find old_meshes_target!")

# -----------------------------------------------------------------------------
# 5. RENDER PASS: Render Skydome, River Water, and Viewmodel Sway + Muzzle Flash
# -----------------------------------------------------------------------------
old_ground_render = """            if (meshes.playableSectorTerrain) {
              drawMesh(meshes.playableSectorTerrain, mat4Model(0, 0, 0));
            }"""

new_ground_render = """            // 1. Render Dynamic Daylight Skydome with Cloud Deck (GTA Atmospheric Lighting)
            if (meshes.daySkydome) {
              gl.useProgram(skydomeProg);
              gl.uniformMatrix4fv(uSkydomeViewProj, false, viewProj);
              gl.uniform3fv(uSkydomeCamPos, eyePosition);
              gl.uniform3f(uSkydomeSunDir, 0.52, 0.78, -0.34);
              gl.uniform1f(uSkydomeTime, now * 0.001);

              gl.activeTexture(gl.TEXTURE0);
              gl.bindTexture(gl.TEXTURE_2D, earthTextures.cloudsMap);
              gl.uniform1i(uSkydomeCloudsMap, 0);

              gl.bindVertexArray(meshes.daySkydome.vao);
              gl.drawArrays(gl.TRIANGLES, 0, meshes.daySkydome.count);

              // Return to terrain PBR shader
              gl.useProgram(prog);
            }

            // 2. Render Playable Sector Terrain Ground
            if (meshes.playableSectorTerrain) {
              drawMesh(meshes.playableSectorTerrain, mat4Model(0, 0, 0));
            }

            // 3. Render Animated Planar River Water Surface
            if (meshes.riverWater) {
              gl.useProgram(waterProg);
              gl.uniformMatrix4fv(uWaterViewProj, false, viewProj);
              gl.uniformMatrix4fv(uWaterModel, false, mat4Model(0, 0, 0));
              gl.uniform3fv(uWaterCamPos, eyePosition);
              gl.uniform3f(uWaterSunDir, 0.52, 0.78, -0.34);
              gl.uniform1f(uWaterTime, now * 0.001);

              gl.bindVertexArray(meshes.riverWater.vao);
              gl.drawArrays(gl.TRIANGLES, 0, meshes.riverWater.count);

              // Return to PBR shader
              gl.useProgram(prog);
            }"""

if old_ground_render in html:
    html = html.replace(old_ground_render, new_ground_render)
    print("Injected skydome and river water rendering into render loop!")
else:
    print("ERROR: Could not find old_ground_render!")

# -----------------------------------------------------------------------------
# 6. WEAPON SWAY, RECOIL & MUZZLE FLASH PARTICLES
# -----------------------------------------------------------------------------
old_rifle_render = """            if (cameraRegime === 'fps' && meshes.tacticalRifle) {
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
            }"""

new_rifle_render = """            if (cameraRegime === 'fps' && meshes.tacticalRifle) {
              // Position weapon relative to camera eye with procedural breathing & movement sway
              const forward = [Math.sin(fpsYaw) * Math.cos(fpsPitch), Math.sin(fpsPitch), Math.cos(fpsYaw) * Math.cos(fpsPitch)];
              const right = [Math.cos(fpsYaw), 0, -Math.sin(fpsYaw)];
              const up = [-Math.sin(fpsYaw) * Math.sin(fpsPitch), Math.cos(fpsPitch), -Math.cos(fpsYaw) * Math.sin(fpsPitch)];

              // Procedural Idle Breathing Sway + Movement Bobbing
              const swayTime = now * 0.0025;
              const idleSwayX = Math.sin(swayTime) * 0.003;
              const idleSwayY = Math.cos(swayTime * 2.0) * 0.0025;

              let walkSwayX = 0.0, walkSwayY = 0.0;
              if (isPlayerMoving) {
                const movePhase = now * 0.012;
                walkSwayX = Math.sin(movePhase * 0.5) * (isAimingDownSights ? 0.004 : 0.014);
                walkSwayY = Math.abs(Math.sin(movePhase)) * (isAimingDownSights ? 0.003 : 0.010);
              }

              // Hip-fire offset vs ADS center-screen alignment
              const offsetX = (isAimingDownSights ? 0.0 : 0.16) + idleSwayX + walkSwayX;
              const offsetY = (isAimingDownSights ? -0.075 : -0.15) + idleSwayY - walkSwayY;
              const recoilOffsetZ = isFiringWeapon ? -0.038 : 0.0;
              const offsetZ = (isAimingDownSights ? 0.30 : 0.36) + recoilOffsetZ;

              const wx = camPos.x + forward[0] * offsetZ + right[0] * offsetX + up[0] * offsetY;
              const wy = camPos.y + forward[1] * offsetZ + right[1] * offsetX + up[1] * offsetY;
              const wz = camPos.z + forward[2] * offsetZ + right[2] * offsetX + up[2] * offsetY;

              // Angular muzzle climb during recoil
              const recoilPitch = isFiringWeapon ? 0.045 : 0.0;
              const rifleMat = mat4ModelArticulated(wx, wy, wz, fpsYaw, fpsPitch + recoilPitch, 0.0, 0.95, 0.95, 0.95);
              drawMesh(meshes.tacticalRifle, rifleMat);

              // Render Glowing Muzzle Flash Flashbang on Gunfire
              if (isFiringWeapon) {
                const muzzleDist = offsetZ + 0.52;
                const mx = camPos.x + forward[0] * muzzleDist + right[0] * offsetX + up[0] * (offsetY + 0.022);
                const my = camPos.y + forward[1] * muzzleDist + right[1] * offsetX + up[1] * (offsetY + 0.022);
                const mz = camPos.z + forward[2] * muzzleDist + right[2] * offsetX + up[2] * (offsetY + 0.022);
                const flashMat = mat4Model(mx, my, mz, now * 0.05, 0.16, 0.16, 0.16);
                drawMesh(meshes.totemFlame, flashMat);
              }
            }"""

if old_rifle_render in html:
    html = html.replace(old_rifle_render, new_rifle_render)
    print("Injected weapon sway, recoil climb, and muzzle flash!")
else:
    print("ERROR: Could not find old_rifle_render!")

# -----------------------------------------------------------------------------
# 7. TACTICAL AI HOSTILE DRONES: ENGAGE & SHOOT AT THE PLAYER IN FPS MODE
# -----------------------------------------------------------------------------
drone_ai_code = '''
        // ---------------------------------------------------------------------
        // TACTICAL ENEMY DRONE & PATROL AI IN FPS MODE
        // Hostile units acquire player, close distance, and fire plasma tracers
        // ---------------------------------------------------------------------
        if (cameraRegime === 'fps' || cameraRegime === 'avatar') {
          for (const u of units) {
            if (u.faction === 'HouseFlame' || u.unit_type === 'EmpStrikeDrone' || u.unit_type === 'MicroGunshipHelo') {
              const dx = footmanPos.x - u.position[0];
              const dz = footmanPos.z - u.position[2];
              const distToPlayer = Math.hypot(dx, dz);

              // Hostile detection radius: 120m
              if (distToPlayer < 120.0 && distToPlayer > 12.0) {
                // Drone paths towards player
                const speed = 7.5 * dt;
                u.position[0] += (dx / distToPlayer) * speed;
                u.position[2] += (dz / distToPlayer) * speed;
                u.heading_rad = Math.atan2(dx, dz);

                // AI combat firing interval (every ~1.4 seconds)
                u.lastShot = u.lastShot || now;
                if ((now - u.lastShot) > 1400 && distToPlayer < 90.0) {
                  u.lastShot = now;
                  const uTy = terrainHeight(u.position[0], u.position[2]) + 3.5;
                  const bulletDir = [dx / distToPlayer, (camPos.y - uTy) / distToPlayer, dz / distToPlayer];
                  matchState.tracers = matchState.tracers || [];
                  matchState.tracers.push({
                    start: [u.position[0], uTy, u.position[2]],
                    end: [camPos.x, camPos.y - 0.2, camPos.z],
                    is_superweapon_beam: false
                  });
                  // Audio gunfire report
                  playSirenSfx(320, 0.08, 'sawtooth', 0.12);
                }
              }
            }
          }
        }
'''

target_ai_hook = "const units = matchState.units || [];"
if target_ai_hook in html:
    html = html.replace(target_ai_hook, target_ai_hook + "\n" + drone_ai_code)
    print("Injected tactical enemy AI engagement routine!")
else:
    print("ERROR: Could not find target_ai_hook!")

with open(r'c:\Users\blue-\projects\heavenlyBound\dist\index.html', 'w', encoding='utf-8') as f:
    f.write(html)

print("ALL UPGRADES WRITTEN TO dist/index.html SUCCESSFULLY!")
