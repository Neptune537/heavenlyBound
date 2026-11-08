import sys

with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'r', encoding='utf-8') as f:
    html = f.read()

# 1. Update Compass Ribbon & Radar Canvas in updateHudAndTelemetry()
tactical_hud_update = """
      // =========================================================================
      // UPDATE WARZONE COMPASS RIBBON & CIRCULAR MINIMAP RADAR (Images 1 & 2)
      // =========================================================================
      if (cameraRegime === 'fps') {
        // Calculate heading in degrees (0 to 360)
        let deg = Math.floor(((fpsYaw * 180.0 / Math.PI) % 360 + 360) % 360);
        const headingNumEl = document.getElementById('compass-heading-num');
        if (headingNumEl) headingNumEl.textContent = deg;

        // Render dynamic compass bearing tape
        const tapeEl = document.getElementById('compass-tape-inner');
        if (tapeEl) {
          // Generate 12 cardinal and degree markings centered around current heading
          let tapeHtml = '';
          for (let offset = -140; offset <= 140; offset += 15) {
            let markDeg = (deg + offset + 360) % 360;
            let label = markDeg.toString();
            if (markDeg === 0 || markDeg === 360) label = 'N';
            else if (markDeg === 45) label = 'NE';
            else if (markDeg === 90) label = 'E';
            else if (markDeg === 135) label = 'SE';
            else if (markDeg === 180) label = 'S';
            else if (markDeg === 225) label = 'SW';
            else if (markDeg === 270) label = 'W';
            else if (markDeg === 315) label = 'NW';

            const isCardinal = ['N','NE','E','SE','S','SW','W','NW'].includes(label);
            const style = isCardinal ? 'color:#ffffff; font-weight:900; margin:0 14px;' : 'color:#94a3b8; font-size:9px; margin:0 12px;';
            tapeHtml += `<span style="${style}">${label}</span>`;
          }
          tapeEl.innerHTML = tapeHtml;
        }

        // Render circular Warzone Radar Minimap with Player Cone
        const rCanvas = document.getElementById('fps-radar-canvas');
        if (rCanvas) {
          const rCtx = rCanvas.getContext('2d');
          const rw = rCanvas.width, rh = rCanvas.height;
          const rcx = rw * 0.5, rcy = rh * 0.5;

          rCtx.clearRect(0, 0, rw, rh);

          // Dark radar background with range rings
          rCtx.fillStyle = 'rgba(10, 20, 32, 0.95)';
          rCtx.beginPath(); rCtx.arc(rcx, rcy, rcx - 2, 0, Math.PI * 2); rCtx.fill();

          // Concentric tactical range rings
          rCtx.strokeStyle = 'rgba(0, 242, 254, 0.22)';
          rCtx.lineWidth = 1;
          for (const r of [rcx * 0.35, rcx * 0.70]) {
            rCtx.beginPath(); rCtx.arc(rcx, rcy, r, 0, Math.PI * 2); rCtx.stroke();
          }

          // Rotating radar sweep line
          const sweepAngle = (now * 0.002) % (Math.PI * 2);
          rCtx.strokeStyle = 'rgba(0, 255, 157, 0.45)';
          rCtx.lineWidth = 1.5;
          rCtx.beginPath();
          rCtx.moveTo(rcx, rcy);
          rCtx.lineTo(rcx + Math.cos(sweepAngle) * (rcx - 4), rcy + Math.sin(sweepAngle) * (rcy - 4));
          rCtx.stroke();

          // Plot surrounding units / teammates on radar relative to player orientation
          const radarScale = (rcx - 14) / 450.0;
          for (const u of (matchState.units || [])) {
            const dx = u.position[0] - footmanPos.x;
            const dz = u.position[2] - footmanPos.z;
            // Rotate by negative player yaw to align top of radar with forward view
            const rx = dx * Math.cos(-fpsYaw) - dz * Math.sin(-fpsYaw);
            const rz = dx * Math.sin(-fpsYaw) + dz * Math.cos(-fpsYaw);

            const px = rcx + rx * radarScale;
            const py = rcy - rz * radarScale; // Z forward is up on radar

            if (Math.hypot(px - rcx, py - rcy) < rcx - 6) {
              rCtx.fillStyle = (u.faction === 'HouseStorm') ? '#00f2fe' : '#ef4444';
              rCtx.beginPath();
              rCtx.arc(px, py, 3.2, 0, Math.PI * 2);
              rCtx.fill();
            }
          }

          // Player indicator: Green directional arrow / FOV cone at center
          rCtx.fillStyle = '#22c55e';
          rCtx.beginPath();
          rCtx.moveTo(rcx, rcy - 6);
          rCtx.lineTo(rcx - 4, rcy + 4);
          rCtx.lineTo(rcx + 4, rcy + 4);
          rCtx.closePath();
          rCtx.fill();

          // FOV vision cone
          rCtx.fillStyle = 'rgba(34, 197, 94, 0.15)';
          rCtx.beginPath();
          rCtx.moveTo(rcx, rcy);
          rCtx.arc(rcx, rcy, rcx * 0.45, -Math.PI / 2 - 0.42, -Math.PI / 2 + 0.42);
          rCtx.closePath();
          rCtx.fill();
        }
      }
"""

if 'UPDATE WARZONE COMPASS RIBBON' not in html:
    target = '      const chainEl = document.getElementById(\'sector-chain-bar\');'
    html = html.replace(target, tactical_hud_update + '\n      ' + target)

# 2. Add SGP4 Satellite Tracks & Snap Map Heatmaps in buildGlobeMesh
# Let's inspect buildGlobeMesh
satellite_mesh_builder = """
    // Builds SGP4 Orbital Satellite Trails & Snap Map Social Activity Heatmaps
    function buildOrbitalSatellitesAndHeatmapsMesh() {
      const v = [];
      const GLOBE_R = 180.0;

      // 1. Satellite SGP4 Orbital Paths (CSS Tianhe Red Trail & Leopard Cyan Trail)
      // CSS (Tianhe) Orbit at ~395 km equivalent altitude (alt = 22.0 above GLOBE_R)
      const cssAlt = GLOBE_R + 18.0;
      const cssInc = 41.5 * (Math.PI / 180.0); // Inclination 41.5 deg
      const numCssPoints = 180;
      for (let i = 0; i < numCssPoints; i++) {
        const t1 = (i / numCssPoints) * Math.PI * 2;
        const t2 = ((i + 1) / numCssPoints) * Math.PI * 2;

        const x1 = Math.cos(t1) * cssAlt;
        const y1 = Math.sin(t1) * Math.sin(cssInc) * cssAlt;
        const z1 = Math.sin(t1) * Math.cos(cssInc) * cssAlt;

        const x2 = Math.cos(t2) * cssAlt;
        const y2 = Math.sin(t2) * Math.sin(cssInc) * cssAlt;
        const z2 = Math.sin(t2) * Math.cos(cssInc) * cssAlt;

        // Draw orbital ribbon segment with red glowing trail
        pushBox(v, (x1+x2)*0.5, (y1+y2)*0.5, (z1+z2)*0.5, 0.85, 0.85, 2.2, 0.98, 0.22, 0.25, 0.98);
      }

      // Leopard Polar Orbit at ~480 km equivalent altitude (alt = 28.0, inclination 82 deg)
      const leoAlt = GLOBE_R + 25.0;
      const leoInc = 82.0 * (Math.PI / 180.0);
      for (let i = 0; i < numCssPoints; i++) {
        const t1 = (i / numCssPoints) * Math.PI * 2;
        const t2 = ((i + 1) / numCssPoints) * Math.PI * 2;

        const x1 = Math.sin(t1) * Math.cos(leoInc) * leoAlt;
        const y1 = Math.sin(t1) * Math.sin(leoInc) * leoAlt;
        const z1 = Math.cos(t1) * leoAlt;

        const x2 = Math.sin(t2) * Math.cos(leoInc) * leoAlt;
        const y2 = Math.sin(t2) * Math.sin(leoInc) * leoAlt;
        const z2 = Math.cos(t2) * leoAlt;

        // Draw cyan glowing orbital segment
        pushBox(v, (x1+x2)*0.5, (y1+y2)*0.5, (z1+z2)*0.5, 0.75, 0.75, 2.2, 0.05, 0.92, 1.0, 0.98);
      }

      // 2. Snap Map Thermal Social Activity Heatmaps (Image 3)
      // High-intensity squad clusters over North America, Europe, East Asia, and South America
      const hotspots = [
        { lon: -74.0, lat: 40.7, r: 12.0, col: [1.0, 0.25, 0.05] },  // NYC Metro (Red Bloom)
        { lon: -118.2, lat: 34.0, r: 10.0, col: [1.0, 0.75, 0.08] }, // Los Angeles (Yellow Bloom)
        { lon: -87.6, lat: 41.8, r: 8.0, col: [0.10, 0.95, 0.45] },  // Chicago (Green Bloom)
        { lon: -0.12, lat: 51.5, r: 11.0, col: [1.0, 0.22, 0.05] },  // London / UK (Red Bloom)
        { lon: 2.35, lat: 48.8, r: 9.0, col: [1.0, 0.80, 0.10] },    // Paris / France (Yellow Bloom)
        { lon: 139.7, lat: 35.6, r: 13.0, col: [1.0, 0.18, 0.08] },  // Tokyo / Japan (Intense Red Bloom)
        { lon: 121.4, lat: 31.2, r: 11.0, col: [1.0, 0.75, 0.08] },  // Shanghai (Yellow Bloom)
        { lon: -43.2, lat: -22.9, r: 8.5, col: [0.15, 0.85, 0.95] }  // Rio de Janeiro (Cyan Bloom)
      ];

      for (const h of hotspots) {
        // Multi-ring concentric thermal halo
        for (let ring = 0; ring < 4; ring++) {
          const ringRad = h.r * (0.35 + ring * 0.28);
          const ringAlt = 1.2 + ring * 0.35;
          const alphaFactor = 1.0 - (ring / 4.0);
          const segs = 18;
          for (let s = 0; s < segs; s++) {
            const a1 = (s / segs) * Math.PI * 2;
            const dLon = (ringRad / (GLOBE_R * Math.cos(h.lat * Math.PI / 180.0))) * (180.0 / Math.PI) * Math.cos(a1);
            const dLat = (ringRad / GLOBE_R) * (180.0 / Math.PI) * Math.sin(a1);
            const pt = geoToSpherical(h.lon + dLon, h.lat + dLat, GLOBE_R + ringAlt);
            pushBox(v, pt[0], pt[1], pt[2], 2.8, 2.8, 2.8, h.col[0], h.col[1], h.col[2], 0.85 * alphaFactor);
          }
        }
      }

      return createMeshVao(v);
    }
"""

if 'buildOrbitalSatellitesAndHeatmapsMesh' not in html:
    target = '    function buildTitanColossusMesh(r, g, b) {'
    html = html.replace(target, satellite_mesh_builder + '\n    ' + target)

    # Add to meshes object
    html = html.replace('tacticalRifle: buildTacticalRifleMesh(),',
                        'tacticalRifle: buildTacticalRifleMesh(),\n      orbitalSgp4AndHeatmaps: buildOrbitalSatellitesAndHeatmapsMesh(),')

    # Draw in globe render pass
    draw_target = 'drawMesh(meshes.nautilusGlobe, mat4Model(0, 0, 0, now * 0.00012, 1.0, 1.0, 1.0));'
    draw_replacement = """drawMesh(meshes.nautilusGlobe, mat4Model(0, 0, 0, now * 0.00012, 1.0, 1.0, 1.0));
          if (meshes.orbitalSgp4AndHeatmaps) {
            drawMesh(meshes.orbitalSgp4AndHeatmaps, mat4Model(0, 0, 0, now * 0.00012, 1.0, 1.0, 1.0));
          }"""
    html = html.replace(draw_target, draw_replacement)

with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'w', encoding='utf-8') as f:
    f.write(html)

print('Compass, radar, satellite orbits, and thermal heatmaps injected.')
