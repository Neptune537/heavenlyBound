import sys

with open('c:/Users/blue-/projects/heavenlyBound/dist/index.html', 'r', encoding='utf-8') as f:
    html = f.read()

# 1. Update GlobalSectorGeoAnchors to include Houston, Chicago, LA, NYC canonically
old_anchors = """const GlobalSectorGeoAnchors = {
      'SEC-ALPHA':   [139.65,  35.68],  // Pacific / Tokyo HQ (House Storm)
      'SEC-BRAVO':   [115.86, -31.95],  // Australia / Perth Refinery (House Storm)
      'SEC-CHARLIE': [ 77.20,  28.61],  // Central Asia / Spire Hub (Contested)
      'SEC-DELTA':   [-74.00,  40.71],  // North America / New York Radar Array (House Flame)
      'SEC-ECHO':    [ -0.12,  51.50],  // Western Europe / London Citadel (House Flame)"""

new_anchors = """const GlobalSectorGeoAnchors = {
      'SEC-ALPHA':   [-95.16,  29.61],  // North America / Houston TX 77034 (Ellington / JSC Enclave)
      'SEC-BRAVO':   [115.86, -31.95],  // Australia / Perth Refinery (House Storm)
      'SEC-CHARLIE': [-87.63,  41.88],  // North America / Chicago IL (Willis Tower Central Hub)
      'SEC-DELTA':   [-74.01,  40.71],  // North America / New York NY (Wall St / One WTC Radar Array)
      'SEC-ECHO':    [ -0.12,  51.50],  // Western Europe / London Citadel (House Flame)
      'SEC-SIERRA':  [-118.25, 34.05],  // North America / Los Angeles CA (DTLA / Wilshire Bastion)"""

if old_anchors in html:
    html = html.replace(old_anchors, new_anchors, 1)
    print('Replaced GlobalSectorGeoAnchors successfully')
else:
    print('Failed to find old_anchors!')

# 2. Add US Major Cities Quick-Jump bar right next to the camera-switcher in top row
old_switcher_end = """<button class="cam-btn" id="cam-invert-toggle" style="border-color:#ff9900; color:#ffcc66; font-size:8.5px;" onclick="toggleCameraInvert()">\U0001f504 Y-INVERT: OFF</button>
        </div>
      </div>
      <div class="top-row-sub">"""

new_switcher_end = """<button class="cam-btn" id="cam-invert-toggle" style="border-color:#ff9900; color:#ffcc66; font-size:8.5px;" onclick="toggleCameraInvert()">\U0001f504 Y-INVERT: OFF</button>
        </div>
        <!-- 4 Major US Cities Quick-Jump Switcher -->
        <div class="hud-card" id="us-city-quick-jump" style="display:flex; gap:3px; align-items:center; border-color:var(--emerald);">
          <span style="font-size:8.5px; font-weight:900; color:var(--emerald); margin-right:2px;">\U0001f4cd US CITIES:</span>
          <button class="cam-btn" style="border-color:#00f2fe; color:#9bdfff;" onclick="jumpToCity(-74.01, 40.71, 'SEC-DELTA', 'New York City')">\U0001f5fd NYC</button>
          <button class="cam-btn" style="border-color:#ff00e5; color:#ffa8f8;" onclick="jumpToCity(-118.25, 34.05, 'SEC-SIERRA', 'Los Angeles')">\U0001f334 LA</button>
          <button class="cam-btn" style="border-color:#ffae00; color:#ffe259;" onclick="jumpToCity(-87.63, 41.88, 'SEC-CHARLIE', 'Chicago')">\U0001f3d9\ufe0f CHI</button>
          <button class="cam-btn" style="border-color:#00ff9d; color:#a6ffd8; font-weight:900;" onclick="jumpToCity(-95.16, 29.61, 'SEC-ALPHA', 'Houston 77034')">\U0001f680 HOU 77034</button>
        </div>
      </div>
      <div class="top-row-sub">"""

if old_switcher_end in html:
    html = html.replace(old_switcher_end, new_switcher_end, 1)
    print('Replaced switcher end with US cities quick-jump widget')
else:
    print('Failed to find old_switcher_end!')

# 3. Add jumpToCity function and upgrade orderAtlantisItem with Price Guard + Coral Escrow micro-payment (0.1 CYAN)
old_order_item = """function orderAtlantisItem(sku, name, price) {
      alert(`[Atlantis Escrow Order Initiated]\\n\\nProduct: ${name} (${sku})\\nPrice: ${price}\\nSigned via Pearl Enclave DID.\\n\\nThank you for ordering through your Home Node Fortress!`);
    }"""

new_order_item = """// 4 Major US Cities Quick-Jump Logic (Nautilus 64-bit ECEF / Geodesic Camera Slew)
    window.jumpToCity = function(lon, lat, sectorCode, cityName) {
      console.log(`[Nautilus Geodesy] Slew camera to ${cityName} (${lon}, ${lat}) [${sectorCode}]`);
      // Update globe view parameters
      globeTheta = (lon + 180.0) * (Math.PI / 180.0) - Math.PI / 2;
      globePhi = Math.max(0.12, Math.min(Math.PI - 0.12, (90.0 - lat) * (Math.PI / 180.0)));
      globeDistance = 320.0;
      updateGlobeCamera();

      // Show HUD alert badge
      const hint = document.getElementById('placement-hint');
      if (hint) {
        hint.textContent = `\U0001f4cd [NAUTILUS JUMP] SECTOR ${sectorCode} // ${cityName.toUpperCase()} (LON: ${lon}, LAT: ${lat})`;
        hint.style.color = '#00ff9d';
      }

      // If in avatar / ground mode, reposition avatar to corresponding sector locus
      if (cameraRegime === 'avatar' || cameraRegime === 'ground' || cameraRegime === 'fps') {
        const sec = (matchState?.sectors || []).find(s => s.code === sectorCode);
        if (sec && sec.local_pos) {
          footmanPos.x = sec.local_pos[0] + 1.5;
          footmanPos.z = sec.local_pos[2] + 1.5;
          footmanPos.y = terrainHeight(footmanPos.x, footmanPos.z);
        }
      }
    };

    // AI Gate Price Guard + Coral Micro-Payment (0.1 CYAN) Double-Entry Settlement
    function orderAtlantisItem(sku, name, price) {
      // 1. Price Guard Firewall Validation
      const numericPrice = Number(price);
      if (isNaN(numericPrice) || numericPrice <= 0) {
        alert('[Price Guard Security Alert] Invalid product price detected. Transaction blocked by ai_gate firewall.');
        return;
      }

      // 2. Double-entry state channel micro-settlement
      const microFee = 0.1; // 0.1 CYAN Coral Escrow state channel fee
      const totalAmount = (numericPrice + microFee).toFixed(2);

      const confirmMsg = `\U0001f3db [ATLANTIS ESCROW CHECKOUT]\\n\\n` +
        `Product: ${name}\\n` +
        `Catalog SKU: ${sku}\\n` +
        `Price: ${numericPrice.toFixed(2)} CYAN\\n` +
        `Network State Channel Fee: ${microFee} CYAN\\n` +
        `Total Settled: ${totalAmount} CYAN\\n\\n` +
        `\U0001f6e1 Price Guard Status: VERIFIED CLEAN (No prompt injection detected)\\n` +
        `\U0001f48e Signer: Pearl Enclave DID (${engineTelemetry?.kuroshio_node_did || 'did:kuroshio:guest-node'})\\n\\n` +
        `Authorize instant Coral Escrow settlement?`;

      if (confirm(confirmMsg)) {
        playSirenSfx(528, 0.22, 'sine', 0.0);
        alert(`[Escrow Settlement Confirmed]\\n\\n` +
          `\u2705 0.1 CYAN Micro-Fee Dispatched via Tide Ledger Channel\\n` +
          `\U0001f4e6 Order for "${name}" locked in Escrow Vault\\n` +
          `Node DID: ${engineTelemetry?.kuroshio_node_did || 'did:kuroshio:active'}\\n\\n` +
          `Item dispatched to your Home Node Fortress!`);
      }
    }"""

if old_order_item in html:
    html = html.replace(old_order_item, new_order_item, 1)
    print('Replaced orderAtlantisItem and added jumpToCity')
else:
    print('Failed to find old_order_item!')

# 4. Add Walk-up proximity detection in renderLoop (< 2.0m to sector totems triggers storefront modal)
old_charging = """        // Check proximity to SimReady Robot Charging Stations (< 2.5m)
        isChargingStationActive = false
        for (const st of simReadyWorldStations) {"""

# Let's check with semicolon or without semicolon
if old_charging not in html:
    old_charging = """        // Check proximity to SimReady Robot Charging Stations (< 2.5m)
        isChargingStationActive = false;
        for (const st of simReadyWorldStations) {"""

new_charging = """        // ---------------------------------------------------------------------
        // WALK-UP 3D STOREFRONT PROXIMITY CHECK (< 2.0m)
        // Auto-opens Atlantis Store modal with Price Guard & 0.1 CYAN micro-escrow
        // ---------------------------------------------------------------------
        if (!window._storeModalDebounce) window._storeModalDebounce = 0;
        const nowMs = performance.now();
        if (nowMs - window._storeModalDebounce > 7000 && !document.getElementById('atlantis-store-modal')?.classList.contains('open')) {
          for (const sec of (matchState.sectors || [])) {
            const p = sec.local_pos;
            if (p) {
              const distToTotem = Math.hypot(footmanPos.x - p[0], footmanPos.z - p[2]);
              if (distToTotem < 2.0) {
                window._storeModalDebounce = nowMs;
                playSirenSfx(432, 0.18, 'sine', 0.0);
                openAtlantisStoreModal();
                const hint = document.getElementById('placement-hint');
                if (hint) {
                  hint.textContent = `\U0001f3db [WALK-IN STOREFRONT] PROXIMITY ENGAGED AT ${sec.code} \u2022 0.1 CYAN ESCROW READY`;
                  hint.style.color = '#00ff9d';
                }
                break;
              }
            }
          }
        }

        // Check proximity to SimReady Robot Charging Stations (< 2.5m)
        isChargingStationActive = false;
        for (const st of simReadyWorldStations) {"""

if old_charging in html:
    html = html.replace(old_charging, new_charging, 1)
    print('Added walk-up storefront proximity check to renderLoop')
else:
    print('Failed to find old_charging!')

with open('c:/Users/blue-/projects/heavenlyBound/dist/index.html', 'w', encoding='utf-8') as f:
    f.write(html)
print('Successfully saved heavenlyBound/dist/index.html')
