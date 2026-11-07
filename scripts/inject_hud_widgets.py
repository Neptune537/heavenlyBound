import os

html_path = r'c:\Users\blue-\projects\heavenlyBound\dist\index.html'
with open(html_path, 'r', encoding='utf-8') as f:
    text = f.read()

target = '<div class="top-row-sub">'
replacement = '''<div class="top-row-sub">
        <!-- Kuroshio SDK Geodetic Travel Mode Switcher -->
        <div class="travel-mode-switcher hud-card">
          <span style="font-size:8.5px;font-weight:900;color:var(--cyan);margin-right:2px;">🚀 TRAVEL:</span>
          <button id="btn-travel-walk" class="travel-btn active" onclick="setAppTravelMode(0, this)">WALK (5km/h)</button>
          <button id="btn-travel-steed" class="travel-btn" onclick="setAppTravelMode(1, this)">STEED (34km/h)</button>
          <button id="btn-travel-veh" class="travel-btn" onclick="setAppTravelMode(2, this)">ROVER (100km/h)</button>
          <button id="btn-travel-flight" class="travel-btn flight" onclick="setAppTravelMode(3, this)">FLIGHT (540km/h)</button>
        </div>

        <!-- Kuroshio Mesh Verifiable Dice Roll Tray -->
        <div class="dice-tray-widget hud-card">
          <span style="font-size:8.5px;font-weight:900;color:var(--amber);">🎲 D&D:</span>
          <button class="dice-btn" onclick="rollSquadDice(20)">d20</button>
          <button class="dice-btn" onclick="rollSquadDice(100)">d100</button>
          <button class="dice-btn" onclick="rollSquadDice(6)">d6</button>
          <span id="dice-result-display" class="dice-result-badge">ROLL</span>
        </div>

        <!-- Kuroshio WebRTC Squad Mesh Sync Widget -->
        <div class="webrtc-squad-widget hud-card">
          <div id="mesh-p2p-dot" class="squad-status-dot"></div>
          <span id="mesh-p2p-label" style="font-size:8.5px;font-weight:900;color:#00ff9d;">P2P MESH: READY</span>
          <button class="travel-btn" style="font-size:8px;padding:2px 4px;" onclick="toggleWebRtcSquadSync()">SYNC</button>
        </div>'''

if target in text:
    text = text.replace(target, replacement, 1)
    with open(html_path, 'w', encoding='utf-8') as f:
        f.write(text)
    print("SUCCESS: Injected HTML HUD widgets")
else:
    print("ERROR: Target not found")
