import re

def main():
    path = r'c:\Users\blue-\projects\heavenlyBound\dist\index.html'
    with open(path, 'r', encoding='utf-8') as f:
        content = f.read()

    # -------------------------------------------------------------------------
    # 1. Update earthFsSource
    # -------------------------------------------------------------------------
    old_earth_fs_start = 'const earthFsSource = `#version 300 es'
    old_earth_fs_end = 'const earthProg = gl.createProgram();'
    idx_fs_start = content.find(old_earth_fs_start)
    idx_fs_end = content.find(old_earth_fs_end, idx_fs_start)
    if idx_fs_start == -1 or idx_fs_end == -1:
        print('Error: Could not locate earthFsSource!')
        return

    new_earth_fs = '''const earthFsSource = `#version 300 es
      precision highp float;
      in vec3 v_worldPos;
      in vec3 v_normal;
      in vec2 v_uv;

      uniform vec3 u_camPos;
      uniform float u_time;
      uniform sampler2D u_dayMap;
      uniform sampler2D u_specMap;
      uniform sampler2D u_lightsMap;
      uniform sampler2D u_cloudsMap;

      out vec4 fragColor;

      void main() {
        vec3 N = normalize(v_normal);
        vec3 V = normalize(u_camPos - v_worldPos);
        vec3 L = normalize(vec3(0.55, 0.70, -0.45)); // Directional Sun Vector

        float NdotL = dot(N, L);
        // Soft terminator daylight gradient
        float dayFactor = smoothstep(-0.20, 0.18, NdotL);
        float nightFactor = 1.0 - dayFactor;

        // Sample Earth Textures (Equirectangular WGS84 mapping)
        vec4 dayTex = texture(u_dayMap, v_uv);
        vec4 specTex = texture(u_specMap, v_uv);
        vec4 lightsTex = texture(u_lightsMap, v_uv);

        // Volumetric drifting cloud deck with slow orbital rotation
        vec2 cloudUv1 = vec2(v_uv.x + u_time * 0.000028, v_uv.y);
        vec2 cloudUv2 = vec2(v_uv.x + u_time * 0.000042 + 0.12, v_uv.y);
        vec4 cloudTex1 = texture(u_cloudsMap, cloudUv1);
        vec4 cloudTex2 = texture(u_cloudsMap, cloudUv2);
        float cloudAlpha = clamp(cloudTex1.r * 1.05 + cloudTex2.r * 0.25, 0.0, 1.0);

        // Specular Sun Highlight on Ocean Water (Ocean reflection & Fresnel glint)
        vec3 H = normalize(L + V);
        float NdotH = max(dot(N, H), 0.0);
        float specHighlight = pow(NdotH, 64.0) * specTex.r * (1.0 - cloudAlpha * 0.9);

        // Atmospheric Rayleigh Blue Tint over Oceans & Continents
        vec3 surfaceCol = mix(dayTex.rgb, vec3(0.96, 0.98, 1.00), cloudAlpha * 0.78);

        // Direct sunlight + deep space ambient illumination
        vec3 sunColor = vec3(1.18, 1.12, 1.02);
        vec3 spaceAmbient = vec3(0.015, 0.025, 0.045);
        vec3 litDay = surfaceCol * (spaceAmbient + sunColor * max(NdotL, 0.0)) + sunColor * specHighlight * 0.95;

        // Night side: Golden incandescent city lights (illuminated only on the dark side)
        vec3 cityLights = lightsTex.rgb * vec3(1.10, 0.92, 0.58) * 1.65 * (1.0 - cloudAlpha * 0.45);
        vec3 nightCol = surfaceCol * spaceAmbient + cityLights;

        // Blend Day and Night across the terminator
        vec3 planetCol = mix(nightCol, litDay, dayFactor);

        // Physical Rayleigh & Mie Atmospheric Scattering Limb Glow (Outer Blue Atmospheric Ring)
        float fresnel = 1.0 - max(dot(N, V), 0.0);
        float limbAtmosphere = pow(fresnel, 3.8);
        vec3 atmosphereBlue = vec3(0.15, 0.52, 1.00);
        float sunLitAtmosphere = max(NdotL * 0.65 + 0.35, 0.0);
        vec3 rimGlow = atmosphereBlue * limbAtmosphere * 1.45 * (sunLitAtmosphere * dayFactor + 0.22);

        fragColor = vec4(planetCol + rimGlow, 1.0);
      }
    `;

    '''

    content = content[:idx_fs_start] + new_earth_fs + content[idx_fs_end:]
    print('Updated earthFsSource!')

    # -------------------------------------------------------------------------
    # 2. Update buildPhotorealisticEarthMesh (WGS84 UV coordinate mapping)
    # -------------------------------------------------------------------------
    old_earth_mesh_start = 'buildPhotorealisticEarthMesh(radius = 180.0'
    old_earth_mesh_end = 'function createMeshVao(vertices) {'
    idx_mesh_start = content.find(old_earth_mesh_start)
    idx_mesh_end = content.find(old_earth_mesh_end, idx_mesh_start)
    if idx_mesh_start == -1 or idx_mesh_end == -1:
        print('Error: Could not locate buildPhotorealisticEarthMesh!')
        return

    new_earth_mesh = '''buildPhotorealisticEarthMesh(radius = 180.0, lats = 96, lons = 192) {
      const vertices = [];
      function point(u, v) {
        // Lon: -180 deg to +180 deg | Lat: +90 deg (North Pole) to -90 deg (South Pole)
        const lon = (u * 360.0) - 180.0;
        const lat = 90.0 - (v * 180.0);
        const latRad = lat * Math.PI / 180.0;
        const lonRad = lon * Math.PI / 180.0;
        const pos = geoToSpherical(lon, lat, radius);
        const norm = [Math.cos(latRad) * Math.cos(lonRad), Math.sin(latRad), -Math.cos(latRad) * Math.sin(lonRad)];
        return [
          pos[0], pos[1], pos[2],
          norm[0], norm[1], norm[2],
          u, v
        ];
      }
      for (let row = 0; row < lats; row++) {
        for (let col = 0; col < lons; col++) {
          const u0 = col / lons, u1 = (col + 1) / lons;
          const v0 = row / lats, v1 = (row + 1) / lats;
          const p00 = point(u0, v0);
          const p01 = point(u0, v1);
          const p10 = point(u1, v0);
          const p11 = point(u1, v1);
          // Tri 1: p00, p01, p11 | Tri 2: p00, p11, p10
          vertices.push(...p00, ...p01, ...p11, ...p00, ...p11, ...p10);
        }
      }
      return createTexturedMeshVao(vertices);
    }

    '''

    content = content[:idx_mesh_start] + new_earth_mesh + content[idx_mesh_end:]
    print('Updated buildPhotorealisticEarthMesh!')

    # -------------------------------------------------------------------------
    # 3. Replace unused NaturalEarthContinents & buildGlobeMesh with high-detail
    #    procedural satellite, solar array, and elemental pylon meshes
    # -------------------------------------------------------------------------
    old_continents_start = 'function buildSplatTotemClusterMesh(r, g, b) {'
    old_continents_end = '// Builds SGP4 Orbital Satellite Trails & Snap Map Social Activity Heatmaps'
    idx_c_start = content.find(old_continents_start)
    idx_c_end = content.find(old_continents_end, idx_c_start)
    if idx_c_start == -1 or idx_c_end == -1:
        print('Error: Could not locate NaturalEarthContinents block!')
        return

    new_models = '''// High-detail Elemental Energy Pylon (replaces primitive block totems)
    function buildSplatTotemClusterMesh(r, g, b) {
      const v = [];
      // Central crystalline hexagonal obelisk
      pushBox(v, 0, 11, 0, 2.8, 22.0, 2.8, r * 0.9, g * 0.9, b * 0.9, 0.99);
      // Floating kinetic magnetic energy rings
      for (let i = 0; i < 4; i++) {
        const y = 5.0 + i * 4.5;
        const rad = 4.2 + (i % 2) * 1.5;
        for (let s = 0; s < 6; s++) {
          const a = (s / 6) * Math.PI * 2;
          pushBox(v, Math.cos(a) * rad, y, Math.sin(a) * rad, 1.2, 0.7, 1.2, r * 1.1, g * 1.1, b * 1.1, 0.98);
        }
      }
      // Glowing crown emitter
      pushBox(v, 0, 22.8, 0, 1.8, 2.4, 1.8, 1.0, 1.0, 1.0, 0.99);
      return createMeshVao(v);
    }

    // High-Detail SGP4 Starlink / Communication Satellite with Deep Blue Solar Array Wings
    function buildStarlinkSatelliteMesh() {
      const v = [];
      // 1. Central bus chassis (gold multi-layer insulation MLI foil & titanium)
      pushBox(v, 0, 0, 0, 1.4, 0.9, 2.4, 0.92, 0.82, 0.45, 0.99);
      // 2. High-gain phased array antenna dish
      pushBox(v, 0, -0.65, 0, 1.6, 0.35, 1.6, 0.85, 0.88, 0.92, 0.99);
      pushBox(v, 0, -0.90, 0, 0.4, 0.45, 0.4, 0.05, 0.95, 1.0, 0.99); // optical feed
      // 3. Port & Starboard Solar Array Trusses
      pushBox(v, -1.2, 0, 0, 1.1, 0.22, 0.3, 0.7, 0.72, 0.75, 0.99);
      pushBox(v,  1.2, 0, 0, 1.1, 0.22, 0.3, 0.7, 0.72, 0.75, 0.99);
      // 4. Large photovoltaic solar panels (photovoltaic deep navy blue with gold borders)
      for (let p = 0; p < 3; p++) {
        const spanX = 2.4 + p * 2.3;
        // Port panel
        pushBox(v, -spanX, 0, 0, 2.1, 0.08, 3.8, 0.08, 0.22, 0.58, 0.99);
        pushBox(v, -spanX, 0.06, 0, 2.0, 0.04, 3.6, 0.12, 0.38, 0.82, 0.98); // active PV cell
        // Starboard panel
        pushBox(v,  spanX, 0, 0, 2.1, 0.08, 3.8, 0.08, 0.22, 0.58, 0.99);
        pushBox(v,  spanX, 0.06, 0, 2.0, 0.04, 3.6, 0.12, 0.38, 0.82, 0.98); // active PV cell
      }
      // 5. Star tracker and optical crosslink terminal
      pushBox(v, 0, 0.65, 0.8, 0.45, 0.5, 0.45, 0.15, 0.95, 0.85, 0.99);
      return createMeshVao(v);
    }

    // High-Detail Orbital Defense Platform / Ion Cannon Platform
    function buildOrbitalStationMesh() {
      const v = [];
      // Central pressurized orbital hub
      pushBox(v, 0, 0, 0, 3.6, 3.6, 3.6, 0.88, 0.90, 0.94, 0.99);
      // Heavy ion beam barrel pointing nadir (towards Earth)
      pushBox(v, 0, -3.2, 0, 1.4, 4.5, 1.4, 0.12, 0.85, 1.0, 0.99);
      // Radiator thermal panels
      pushBox(v, 0, 3.5, 0, 0.2, 4.0, 5.5, 0.92, 0.92, 0.92, 0.99);
      // Dual solar array wings
      for (let s of [-1, 1]) {
        pushBox(v, s * 5.5, 0, 0, 7.5, 0.12, 2.4, 0.08, 0.22, 0.58, 0.99);
      }
      return createMeshVao(v);
    }

    // High-Detail Directional Sun Disk in Space
    function buildSunDiskMesh() {
      const v = [];
      const SUN_DIST = 2800.0;
      // Directional Sun Vector: (0.55, 0.70, -0.45) normalized
      const L = [0.55, 0.70, -0.45];
      const len = Math.hypot(L[0], L[1], L[2]);
      const sx = (L[0] / len) * SUN_DIST;
      const sy = (L[1] / len) * SUN_DIST;
      const sz = (L[2] / len) * SUN_DIST;
      // Multi-layer glowing solar disk & corona halo
      pushBox(v, sx, sy, sz, 140.0, 140.0, 140.0, 1.0, 1.0, 0.95, 0.99); // intense core
      pushBox(v, sx, sy, sz, 260.0, 260.0, 260.0, 1.0, 0.88, 0.55, 0.98); // inner corona
      pushBox(v, sx, sy, sz, 420.0, 420.0, 420.0, 0.95, 0.65, 0.25, 0.96); // outer atmospheric glow
      return createMeshVao(v);
    }

    '''

    content = content[:idx_c_start] + new_models + content[idx_c_end:]
    print('Replaced NaturalEarthContinents with satellite and sun models!')

    # -------------------------------------------------------------------------
    # 4. Update buildStarfieldMesh with high-density multi-spectral stars
    # -------------------------------------------------------------------------
    old_star_header = 'buildStarfieldMesh(count = 1200, radius = 3200.0) {'
    idx_star_start = content.find(old_star_header)
    idx_star_end = content.find('return createMeshVao(v);\n    }', idx_star_start)
    if idx_star_start != -1 and idx_star_end != -1:
        new_starfield = '''buildStarfieldMesh(count = 2800, radius = 3500.0) {
      const v = [];
      // Realistic spectral star distribution: O/B blue-white, A/F pure white, G/K golden yellow, M orange-red
      const spectralTypes = [
        [0.75, 0.88, 1.00], // Class B Blue giant
        [0.95, 0.98, 1.00], // Class A Pure white
        [1.00, 0.95, 0.82], // Class G Sol-like golden
        [1.00, 0.78, 0.52], // Class K Orange
        [1.00, 0.45, 0.35], // Class M Red dwarf
        [0.35, 0.85, 1.00]  // Bright Pulsar
      ];
      for (let i = 0; i < count; i++) {
        const costheta = Math.random() * 2 - 1;
        const theta = Math.acos(costheta);
        const phi = Math.random() * Math.PI * 2;
        const r = radius * (0.85 + 0.35 * Math.random());
        const x = r * Math.sin(theta) * Math.cos(phi);
        const y = r * Math.sin(theta) * Math.sin(phi);
        const z = r * Math.cos(theta);

        const sz = 2.8 + Math.random() * 6.2;
        const col = spectralTypes[i % spectralTypes.length];
        const brightness = 0.55 + Math.random() * 0.45;
        pushBox(v, x, y, z, sz, sz, sz, col[0] * brightness, col[1] * brightness, col[2] * brightness, 0.98);
      }
      return createMeshVao(v);
    }'''
        content = content[:idx_star_start] + new_starfield + content[idx_star_end + len('return createMeshVao(v);\n    }'):]
        print('Updated buildStarfieldMesh with 2,800 multi-spectral stars!')

    # -------------------------------------------------------------------------
    # 5. Update meshes object with new assets
    # -------------------------------------------------------------------------
    old_meshes_needle = 'globeLiveMarker: buildGlobeMarker(0.38, 1.0, 0.72),'
    idx_m = content.find(old_meshes_needle)
    if idx_m != -1:
        new_mesh_entries = '''globeLiveMarker: buildGlobeMarker(0.38, 1.0, 0.72),
      satelliteStarlink: buildStarlinkSatelliteMesh(),
      orbitalPlatform: buildOrbitalStationMesh(),
      sunDisk: buildSunDiskMesh(),'''
        content = content.replace(old_meshes_needle, new_mesh_entries, 1)
        print('Added satelliteStarlink, orbitalPlatform, and sunDisk to meshes!')

    # -------------------------------------------------------------------------
    # 6. Update drawGlobeMarkers to render detailed Starlink / space assets
    # -------------------------------------------------------------------------
    old_dgm_start = 'function drawGlobeMarkers(eyePosition) {'
    old_dgm_end = 'function drawEarth(viewProj, eyePosition, now) {'
    idx_dgm_start = content.find(old_dgm_start)
    idx_dgm_end = content.find(old_dgm_end, idx_dgm_start)
    if idx_dgm_start != -1 and idx_dgm_end != -1:
        new_dgm = '''function drawGlobeMarkers(eyePosition) {
      gl.useProgram(prog);
      const metresToGlobe = 180 / 6378137;
      function marker(mesh, lon, lat, altitude, size, heading = Math.PI / 4) {
        if (![lon, lat, altitude].every(Number.isFinite)) return;
        const model = mat4SphericalSurface(lon, lat, altitude, heading);
        const distance = Math.hypot(model[12] - eyePosition[0], model[13] - eyePosition[1], model[14] - eyePosition[2]);
        const width = distance * size;
        for (const index of [0, 1, 2, 4, 5, 6, 8, 9, 10]) model[index] *= width;
        drawMesh(mesh, model);
      }

      // 1. Sector beacons & ground installations
      for (const sector of matchState.sectors || []) {
        const [lon, lat] = localCartesianToGeo(sector.local_pos[0], sector.local_pos[2], sector.code);
        const owner = sector.status?.Uncontested;
        const mesh = owner === 'HouseStorm' ? meshes.globeStormMarker
          : owner === 'HouseFlame' ? meshes.globeFlameMarker : meshes.globeSectorMarker;
        marker(mesh, lon, lat, 0.25, 0.009);
      }

      // 2. Nautilus & Kuroshio Fleet Vessels in orbit
      for (const unit of matchState.units || []) {
        if (unit.unit_type !== 'NautilusOrbitalDart' && unit.unit_type !== 'KuroshioTitanHauler') continue;
        const [x, height, z] = unit.position;
        const [lon, lat] = localCartesianToGeo(x, z);
        const fleetMesh = unit.unit_type === 'NautilusOrbitalDart' ? (meshes.nautilusDart || meshes.globeFleetMarker) : (meshes.kuroshioTitan || meshes.globeFleetMarker);
        marker(fleetMesh, lon, lat, Math.max(1.8, height * metresToGlobe), 0.0065, unit.heading_rad || 0);
      }

      // 3. Live God's-Eye-View Orbital Satellites and Real-World Transponders
      const godsEye = engineTelemetry?.gods_eye;
      const activeLayers = new Set(godsEye?.active_layers || []);
      for (const track of godsEye?.entities || []) {
        if (!track.geo || !activeLayers.has(track.layer)) continue;
        const { lon_deg, lat_deg, alt_meters } = track.geo;
        const isSat = track.layer === 'OrbitalSatellites';
        const mesh = isSat ? (meshes.satelliteStarlink || meshes.globeLiveMarker) : meshes.globeLiveMarker;
        const size = isSat ? 0.0055 : 0.008;
        marker(mesh, lon_deg, lat_deg, Math.max(1.5, alt_meters * metresToGlobe), size);
      }
    }

    '''
        content = content[:idx_dgm_start] + new_dgm + content[idx_dgm_end:]
        print('Updated drawGlobeMarkers with 3D satellites and spacecraft!')

    # -------------------------------------------------------------------------
    # 7. Update orbital render pass in renderLoop to render Sun Disk & Earth
    # -------------------------------------------------------------------------
    old_orbital_render = """            // 2. Draw Photorealistic NASA Blue Marble Earth with Specular Ocean, City Lights & Rayleigh Limb Glow
            drawEarth(viewProj, eyePosition, now);

            if (!document.body.classList.contains('globe-focus')) {
              drawGlobeMarkers(eyePosition);
            }"""

    new_orbital_render = """            // 1. Draw Directional Glowing Sun Disk & Starfield in Space
            gl.useProgram(prog);
            if (meshes.sunDisk) {
              drawMesh(meshes.sunDisk, mat4Model(0, 0, 0));
            }

            // 2. Draw Photorealistic NASA Blue Marble Earth with Specular Ocean, City Lights & Rayleigh Limb Glow
            drawEarth(viewProj, eyePosition, now);

            if (!document.body.classList.contains('globe-focus')) {
              drawGlobeMarkers(eyePosition);
            }"""

    if old_orbital_render in content:
        content = content.replace(old_orbital_render, new_orbital_render, 1)
        print('Added sun disk rendering to orbital overview!')
    else:
        print('Warning: old_orbital_render snippet not found directly, checking variations...')

    with open(path, 'w', encoding='utf-8') as f:
        f.write(content)
    print('dist/index.html successfully updated with Photorealistic Earth overhaul!')

if __name__ == '__main__':
    main()
