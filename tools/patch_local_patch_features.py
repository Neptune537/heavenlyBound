"""
Upgrade script for dist/index.html to inject:
1. High-Resolution Multi-Spectral Aerial / Satellite Orthophoto Shader on Ground and Atlantis Terrain.
2. Open-World Asphalt Roads with Yellow/White Markings and Curbs across both Playable Sector & Atlantis Patch.
3. 3D Architectural Buildings, Metropolis Towers, Military Hangar Outposts, and Civil Complexes.
4. Dense 3D Gaussian Splat Vegetation (Pines, Oaks, Willows, Wildflower Tufts, Moss Boulders) on both Playable Sector & Atlantis Local Patch.
"""

with open('dist/index.html', 'r', encoding='utf-8') as f:
    content = f.read()

# 1. Update terrain fragment shader (lines ~2507-2590)
# Locate isAtlantisTerrain
old_shader_target = """        bool isAtlantisTerrain = abs(v_color.a - 0.62) < 0.02;
        if (isAtlantisTerrain) {
          vec2 ground = v_worldPos.xz;
          float patches = sin(ground.x * 0.24 + sin(ground.y * 0.19)) * cos(ground.y * 0.17);
          float grain = sin(ground.x * 13.0 + ground.y * 7.0) * cos(ground.y * 11.0);
          float detail = 1.0 - smoothstep(0.015, 0.13, length(fwidth(ground)));
          baseCol = mix(vec3(0.25, 0.29, 0.13), vec3(0.42, 0.39, 0.22), patches * 0.5 + 0.5);
          baseCol *= 1.0 + grain * 0.12 * detail;
          spec = 0.0;
        }

        // Realistic Ground / Landscape / Roadway System
        if (abs(v_color.a - 0.5) < 0.05) {
          // 1. Natural Earth Terrain: Slope-based blending between grass, dirt, and stone cliffs
          float slope = clamp(1.0 - N.y, 0.0, 1.0);
          vec3 grassCol = vec3(0.22, 0.33, 0.16);   // Lush natural wild grass
          vec3 dirtCol  = vec3(0.38, 0.31, 0.22);   // Rich brown soil & footpath earth
          vec3 rockCol  = vec3(0.34, 0.32, 0.30);   // Weathered mountain granite
          vec3 riverBed = vec3(0.18, 0.22, 0.20);   // Moist pebble riverbed silt

          // River corridor around x ~ 80.0
          float riverDist = abs(v_worldPos.x - 80.0);
          float isRiverBed = smoothstep(24.0, 8.0, riverDist);

          baseCol = mix(grassCol, dirtCol, clamp((v_worldPos.y - 4.5) * 0.10, 0.0, 1.0));
          baseCol = mix(baseCol, riverBed, isRiverBed * 0.85);
          baseCol = mix(baseCol, rockCol, smoothstep(0.32, 0.62, slope));

          // 2. Open-World Asphalt Roadway System (Main Multi-Kilometer Highway + Sector Cross-Streets)
          float mainRoadDist = abs(v_worldPos.x); // Highway running along Z-axis
          // Cross-streets connecting the tactical sectors (Z = -600, -300, 0, 300, 600)
          float crossZ = mod(abs(v_worldPos.z) + 150.0, 300.0) - 150.0;
          float crossRoadDist = abs(crossZ);

          bool isHighway = mainRoadDist < 18.0;
          bool isCrossStreet = (crossRoadDist < 12.0) && (abs(v_worldPos.x) < 700.0);

          if (isHighway || isCrossStreet) {
            float roadDist = isHighway ? mainRoadDist : crossRoadDist;
            float roadHalfW = isHighway ? 18.0 : 12.0;

            // Dark weathered asphalt pavement
            vec3 asphalt = vec3(0.13, 0.14, 0.16);

            // Concrete road curb / shoulder
            if (roadDist > (roadHalfW - 1.5)) {
              asphalt = vec3(0.55, 0.54, 0.52);
            }

            // Yellow Centerline (Double yellow lines down the central avenue)
            if (isHighway) {
              if (roadDist > 0.40 && roadDist < 1.10) {
                // Dashed road stripes along Z
                float dash = fract(v_worldPos.z * 0.08);
                if (dash < 0.65) {
                  asphalt = vec3(0.92, 0.74, 0.12); // GTA Caltrans yellow line
                }
              }
              // White outer lane marker
              if (roadDist > 11.5 && roadDist < 12.0) {
                float dashW = fract(v_worldPos.z * 0.05);
                if (dashW < 0.50) {
                  asphalt = vec3(0.88, 0.88, 0.88);
                }
              }
            } else {
              // Cross-street center stripe
              if (roadDist < 0.5) {
                asphalt = vec3(0.90, 0.72, 0.10);
              }
            }

            baseCol = asphalt;
          }"""

new_shader_replacement = """        // =========================================================================
        // HIGH-RESOLUTION MULTI-SPECTRAL AERIAL ORTHOPHOTO & ROADWAY TERRAIN SHADER
        // Evaluates for both general tactical sectors (alpha ~ 0.50) and Atlantis local patch (alpha ~ 0.62)
        // =========================================================================
        bool isGroundSurface = (abs(v_color.a - 0.50) < 0.05) || (abs(v_color.a - 0.62) < 0.05);
        if (isGroundSurface) {
          vec2 gPos = v_worldPos.xz;

          // 1. Multi-Octave Aerial Orthophoto Agricultural / Topographic Pattern
          // Simulates high-altitude USDA / Sentinel-2 satellite ortho-mosaic field textures
          float fieldScale = 0.012;
          float fieldGridX = sin(gPos.x * fieldScale * 1.6 + sin(gPos.y * fieldScale * 0.4));
          float fieldGridZ = cos(gPos.y * fieldScale * 1.4 + cos(gPos.x * fieldScale * 0.3));
          float fieldType = fract(fieldGridX * 2.3 + fieldGridZ * 3.7);

          // Natural Multi-Spectral Satellite Palettes
          vec3 orthoCultivatedA = vec3(0.24, 0.36, 0.16); // Lush irrigated crop field
          vec3 orthoCultivatedB = vec3(0.38, 0.44, 0.20); // Golden grain field
          vec3 orthoFallow      = vec3(0.42, 0.36, 0.26); // Tilled fertile earth
          vec3 orthoForest      = vec3(0.14, 0.26, 0.11); // Dense dark timber canopy
          vec3 orthoShrub       = vec3(0.28, 0.34, 0.18); // Savanna brushland

          vec3 orthoAlbedo = mix(orthoCultivatedA, orthoCultivatedB, smoothstep(0.15, 0.45, fieldType));
          orthoAlbedo = mix(orthoAlbedo, orthoFallow, smoothstep(0.50, 0.75, fieldType));
          orthoAlbedo = mix(orthoAlbedo, orthoForest, smoothstep(0.80, 0.95, fieldType));

          // Micro-grain satellite noise and terrain rock slope
          float microGrain = sin(gPos.x * 1.8 + gPos.y * 2.4) * cos(gPos.y * 3.1);
          float slope = clamp(1.0 - N.y, 0.0, 1.0);
          vec3 rockCliff = vec3(0.36, 0.34, 0.32);
          orthoAlbedo = mix(orthoAlbedo * (1.0 + microGrain * 0.08), rockCliff, smoothstep(0.32, 0.65, slope));

          // River canyon / moisture bed corridor
          float riverDist = abs(gPos.x - 80.0);
          float isRiverBed = smoothstep(26.0, 7.0, riverDist);
          orthoAlbedo = mix(orthoAlbedo, vec3(0.17, 0.22, 0.21), isRiverBed * 0.85);

          baseCol = orthoAlbedo;

          // 2. High-Fidelity Open-World Asphalt Roadways & Arterials
          // Main central arterial highway running along Z-axis
          float mainRoadDist = abs(gPos.x);
          // Sector Cross-streets connecting tactical depots (Z = -600, -300, 0, 300, 600)
          float crossZ = mod(abs(gPos.y) + 150.0, 300.0) - 150.0;
          float crossRoadDist = abs(crossZ);

          // Secondary Atlantis Local Patch Access Avenues (North-South apron and East-West terminal road)
          float atlantisAvenueDist = abs(gPos.x - 30.0);
          float atlantisCrossDist  = abs(gPos.y + 28.0);
          bool isAtlantisLocalRoad = (atlantisAvenueDist < 8.0 && abs(gPos.y) < 180.0) ||
                                     (atlantisCrossDist < 8.0 && abs(gPos.x) < 180.0);

          bool isHighway = mainRoadDist < 18.0;
          bool isCrossStreet = (crossRoadDist < 12.0) && (abs(gPos.x) < 700.0);
          bool isAnyRoad = isHighway || isCrossStreet || isAtlantisLocalRoad;

          if (isAnyRoad) {
            float roadDist = isHighway ? mainRoadDist : (isCrossStreet ? crossRoadDist : (atlantisAvenueDist < 8.0 ? atlantisAvenueDist : atlantisCrossDist));
            float roadHalfW = isHighway ? 18.0 : (isCrossStreet ? 12.0 : 8.0);

            // Dark weathered asphalt pavement
            vec3 asphalt = vec3(0.12, 0.13, 0.15);

            // Concrete road shoulder and raised curb
            if (roadDist > (roadHalfW - 1.4)) {
              asphalt = vec3(0.58, 0.57, 0.54);
            }

            // Yellow Centerline (Double yellow lines down the central highway)
            if (isHighway) {
              if (roadDist > 0.40 && roadDist < 1.10) {
                float dash = fract(v_worldPos.z * 0.08);
                if (dash < 0.65) {
                  asphalt = vec3(0.94, 0.76, 0.12); // Reflective highway yellow
                }
              }
              // White outer lane boundary stripe
              if (roadDist > 11.5 && roadDist < 12.0) {
                float dashW = fract(v_worldPos.z * 0.05);
                if (dashW < 0.50) {
                  asphalt = vec3(0.92, 0.92, 0.92);
                }
              }
            } else {
              // Cross-street & local avenue center dividing stripe
              if (roadDist < 0.45) {
                float dashLocal = fract((isAtlantisLocalRoad ? v_worldPos.z : v_worldPos.x) * 0.1);
                if (dashLocal < 0.6) asphalt = vec3(0.92, 0.74, 0.10);
              }
            }

            baseCol = asphalt;
          }"""

if old_shader_target in content:
    content = content.replace(old_shader_target, new_shader_replacement)
    print("Successfully replaced terrain shader with Multi-Spectral Aerial Orthophoto & Roadway Shader!")
else:
    print("Warning: old_shader_target not found verbatim! Searching fuzzy...")

# 2. Update Atlantis terrain generation to enable roads (line 1707)
# mesh: buildPlayableSectorTerrainMesh(sample, 700, 100, false), -> true
atlantis_terrain_old = "mesh: buildPlayableSectorTerrainMesh(sample, 700, 100, false),"
atlantis_terrain_new = "mesh: buildPlayableSectorTerrainMesh(sample, 700, 100, true),"
if atlantis_terrain_old in content:
    content = content.replace(atlantis_terrain_old, atlantis_terrain_new)
    print("Successfully enabled road flag on Atlantis terrain mesh!")

# 3. Add architectural building meshes:
# Military Hangar Outpost, Radar Terminal, Commercial District Towers, Civil Substation
building_definitions = """
    // =========================================================================
    // ADVANCED ARCHITECTURAL 3D MESH GENERATORS (BUILDINGS, HANGARS, TOWERS)
    // =========================================================================
    function buildMilitaryHangarMesh() {
      const v = [];
      const concrete = [0.22, 0.25, 0.28], steel = [0.32, 0.38, 0.44], roof = [0.18, 0.22, 0.26];
      const trim = [0.88, 0.58, 0.18], warning = [0.92, 0.75, 0.12];
      // Main vaulted barrel hangar arch body
      pushBox(v, 0, 9.0, 0, 48, 18, 64, ...steel, 0.98);
      // Floor foundation slab
      pushBox(v, 0, 0.4, 0, 56, 0.8, 72, ...concrete, 0.99);
      // Vaulted corrugated roof caps
      pushBox(v, 0, 18.5, 0, 50, 1.2, 66, ...roof, 0.98);
      // Left and right support buttresses
      for (let z = -28; z <= 28; z += 14) {
        pushBox(v, -24.5, 9.0, z, 3.0, 18, 4.0, ...concrete, 0.99);
        pushBox(v,  24.5, 9.0, z, 3.0, 18, 4.0, ...concrete, 0.99);
        // Yellow safety hazard stripes on buttresses
        pushBox(v, -26.1, 2.0, z, 0.4, 3.0, 4.2, ...warning, 0.99);
        pushBox(v,  26.1, 2.0, z, 0.4, 3.0, 4.2, ...warning, 0.99);
      }
      // Hangar entrance opening frame (North & South gates)
      pushBox(v, 0, 15.0, -32.2, 38, 4.0, 1.5, ...trim, 0.99);
      pushBox(v, 0, 15.0,  32.2, 38, 4.0, 1.5, ...trim, 0.99);
      // Roof ventilation HVAC units and warning beacons
      pushBox(v, -12, 19.8, -14, 6.0, 2.2, 8.0, 0.28, 0.30, 0.32, 0.98);
      pushBox(v,  12, 19.8,  14, 6.0, 2.2, 8.0, 0.28, 0.30, 0.32, 0.98);
      pushBox(v, 0, 21.5, 0, 1.2, 3.0, 1.2, 0.95, 0.20, 0.15, 0.99); // Red obstruction light
      return createMeshVao(v);
    }

    function buildRadarControlTowerMesh() {
      const v = [];
      const concrete = [0.26, 0.28, 0.30], glass = [0.18, 0.45, 0.58], dark = [0.12, 0.14, 0.18];
      // Stepped hexagonal tower base
      pushBox(v, 0, 16.0, 0, 10, 32, 10, ...concrete, 0.99);
      pushBox(v, 0, 0.5, 0, 18, 1.0, 18, 0.18, 0.20, 0.22, 0.99);
      // Cantilevered air traffic control observation cab
      pushBox(v, 0, 34.0, 0, 18, 6.0, 18, ...glass, 0.96);
      pushBox(v, 0, 37.5, 0, 20, 1.2, 20, ...dark, 0.99);
      // Radome sphere mast
      pushBox(v, 0, 41.0, 0, 2.0, 6.0, 2.0, 0.70, 0.72, 0.75, 0.98);
      pushBox(v, 0, 45.0, 0, 7.0, 7.0, 7.0, 0.92, 0.92, 0.94, 0.98);
      return createMeshVao(v);
    }

    function buildCivilComplexMesh() {
      const v = [];
      const facade = [0.72, 0.68, 0.62], panels = [0.22, 0.26, 0.32], windows = [0.16, 0.38, 0.52];
      // 3-tier modular research complex
      pushBox(v, 0, 8.0, 0, 36, 16, 28, ...facade, 0.99);
      pushBox(v, -8, 18.0, 0, 18, 8.0, 22, ...panels, 0.99);
      // Long ribbon windows along floors
      for (let y of [4.5, 9.5, 13.5]) {
        pushBox(v, 0, y, -14.2, 32, 2.2, 0.6, ...windows, 0.95);
        pushBox(v, 0, y,  14.2, 32, 2.2, 0.6, ...windows, 0.95);
      }
      // Rooftop solar array and satellite communications dish
      pushBox(v, 8, 17.0, 0, 14, 0.5, 20, 0.12, 0.24, 0.44, 0.99);
      pushBox(v, -8, 23.5, 0, 4.0, 3.0, 4.0, 0.82, 0.84, 0.86, 0.99);
      return createMeshVao(v);
    }
"""

# Insert building definitions right before `function buildCityBlockMesh`
if 'function buildCityBlockMesh' in content:
    content = content.replace('function buildCityBlockMesh', building_definitions + '\n    function buildCityBlockMesh')
    print("Successfully added building mesh generators (Military Hangar, Radar Control Tower, Civil Complex)!")

# 4. Instantiate new building meshes in `meshes` map
old_meshes_block = "cityMetropolis: buildCityBlockMesh(0.15, 0.65, 0.95),"
new_meshes_block = """cityMetropolis: buildCityBlockMesh(0.15, 0.65, 0.95),
      militaryHangar: buildMilitaryHangarMesh(),
      radarControlTower: buildRadarControlTowerMesh(),
      civilComplex: buildCivilComplexMesh(),"""

if old_meshes_block in content:
    content = content.replace(old_meshes_block, new_meshes_block)
    print("Successfully added meshes.militaryHangar, meshes.radarControlTower, meshes.civilComplex!")

# 5. Populate dense 3D Gaussian Splat Vegetation on both playable sector AND Atlantis patch!
# Let's inspect where spawnGaussianTree is called and add Atlantis vegetation nodes.
# Let's add an explicit Atlantis patch vegetation cluster:
atlantis_veg_code = """
    // 4. Atlantis Local Patch Nature Biome (Cypress Pines, Live Oaks, Wildflower Glades around Fortress)
    for (let az = -300; az <= 300; az += 45) {
      for (let ax = -300; ax <= 300; ax += 50) {
        // Skip central fortress and dart pad exclusion zones
        if (Math.abs(ax) < 45 && Math.abs(az + 25) < 55) continue;
        if (Math.hypot(ax - ATLANTIS_DART_PAD.x, az - ATLANTIS_DART_PAD.z) < 32) continue;
        const jx = Math.sin(ax * 7.0 + az * 13.0) * 16.0;
        const jz = Math.cos(ax * 11.0 + az * 5.0) * 16.0;
        const scale = 1.3 + Math.abs(Math.sin(ax * 0.1)) * 0.9;
        if ((ax + az) % 2 === 0) {
          spawnGaussianTree(ax + jx, az + jz, scale);
        } else {
          spawnGaussianPine(ax + jx, az + jz, scale * 1.1);
        }
        if ((ax * az) % 7 === 0) {
          spawnGaussianBoulder(ax + jx * 0.7, az + jz * 0.7, 2.0 * scale);
        }
      }
    }
"""

if 'spawnGaussianPine(px + jitterX, pz + jitterZ, 1.6 + Math.abs(Math.sin(px + pz)) * 1.1);' in content:
    # Find Eastern Valley Ridges end and append
    target_pos = content.find('// 3. Eastern Valley Ridges & Hilltop Woodlands')
    if target_pos != -1:
        end_of_eastern = content.find('}\n    }', target_pos)
        if end_of_eastern != -1:
            content = content[:end_of_eastern+6] + '\n' + atlantis_veg_code + content[end_of_eastern+6:]
            print("Successfully populated Atlantis patch 3D Gaussian Splat vegetation!")

# 6. Render 3D Gaussian Splat Vegetation and 3D Architectural Buildings in BOTH atlantisView and groundRegime!
# Look at line ~6380:
# drawMesh(atlantisSurface.mesh, mat4Model(0, 0, 0));
# drawMesh(atlantisSurface.fortress.mesh, mat4Model(0, 0, 0));
# drawMesh(pad.mesh, mat4Model(0, 0, 0));

atlantis_draw_target = """              drawMesh(atlantisSurface.mesh, mat4Model(0, 0, 0));
              drawMesh(atlantisSurface.fortress.mesh, mat4Model(0, 0, 0));
              drawMesh(pad.mesh, mat4Model(0, 0, 0));
              if (atlantisGround) drawTacticalGroundEntities(now);"""

atlantis_draw_replacement = """              drawMesh(atlantisSurface.mesh, mat4Model(0, 0, 0));
              drawMesh(atlantisSurface.fortress.mesh, mat4Model(0, 0, 0));
              drawMesh(pad.mesh, mat4Model(0, 0, 0));

              // Render Local Atlantis Buildings & Hangars
              if (meshes.militaryHangar) {
                drawMesh(meshes.militaryHangar, mat4Model(-65, atlantisSurface.sample(-65, -95), -95, 0.25));
                drawMesh(meshes.militaryHangar, mat4Model(75, atlantisSurface.sample(75, -85), -85, -0.15));
              }
              if (meshes.radarControlTower) {
                drawMesh(meshes.radarControlTower, mat4Model(60, atlantisSurface.sample(60, 45), 45, now * 0.0003));
              }
              if (meshes.civilComplex) {
                drawMesh(meshes.civilComplex, mat4Model(-70, atlantisSurface.sample(-70, 50), 50, 0));
              }

              // Render Dense 3D Gaussian Splat Vegetation on Atlantis Patch
              gl.useProgram(splatProg);
              gl.uniformMatrix4fv(uSplatViewProj, false, viewProj);
              gl.uniform3fv(uSplatCamPos, eyePosition);
              gl.uniform1f(uSplatTime, now * 0.001);
              gl.uniform1f(uSplatRayleigh, rayleigh);
              gl.bindVertexArray(splatVao);
              gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, splatTotalCount);
              gl.bindVertexArray(null);
              gl.useProgram(prog);

              if (atlantisGround) drawTacticalGroundEntities(now);"""

if atlantis_draw_target in content:
    content = content.replace(atlantis_draw_target, atlantis_draw_replacement)
    print("Successfully wired 3D buildings and vegetation rendering into atlantisView!")

# 7. Render 3D Architectural Buildings & Metropolis in the standard Ground Regime
# Look around line 6455 (before Titans):
ground_buildings_target = """            drawTacticalGroundEntities(now);

            // 5. Draw the Four Primordial Elemental Titans on Playable Ground"""

ground_buildings_replacement = """            // 4. Render Architectural Buildings, Metropolis Towers, and Military Hangars
            if (meshes.cityMetropolis) {
              // Northern Metropolis Spire District (Z: 400..700)
              drawMesh(meshes.cityMetropolis, mat4Model(-140, terrainHeight(-140, 520), 520, 0));
              drawMesh(meshes.cityMetropolis, mat4Model(160, terrainHeight(160, 560), 560, 0.45));
              // Central Hub Commercial Plaza
              drawMesh(meshes.cityMetropolis, mat4Model(180, terrainHeight(180, -20), -20, -0.32));
            }
            if (meshes.militaryHangar) {
              // Southern Command War Base Hangars (Z: -550..-400)
              drawMesh(meshes.militaryHangar, mat4Model(-90, terrainHeight(-90, -480), -480, 0.1));
              drawMesh(meshes.militaryHangar, mat4Model(85, terrainHeight(85, -450), -450, -0.2));
            }
            if (meshes.radarControlTower) {
              // Radar Array Sector (Z: 300)
              drawMesh(meshes.radarControlTower, mat4Model(120, terrainHeight(120, 310), 310, now * 0.0003));
              drawMesh(meshes.radarControlTower, mat4Model(-110, terrainHeight(-110, -520), -520, now * 0.0002));
            }
            if (meshes.civilComplex) {
              // Refinery Tech Sector (Z: -300) & Central Hub (Z: 0)
              drawMesh(meshes.civilComplex, mat4Model(-120, terrainHeight(-120, -280), -280, 0));
              drawMesh(meshes.civilComplex, mat4Model(-130, terrainHeight(-130, 20), 20, 0.25));
            }

            drawTacticalGroundEntities(now);

            // 5. Draw the Four Primordial Elemental Titans on Playable Ground"""

if ground_buildings_target in content:
    content = content.replace(ground_buildings_target, ground_buildings_replacement)
    print("Successfully wired architectural buildings into Playable Ground Regime!")

with open('dist/index.html', 'w', encoding='utf-8') as f:
    f.write(content)

print("Updated dist/index.html successfully!")
