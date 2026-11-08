import sys, re

# Read index.html
with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'r', encoding='utf-8') as f:
    html = f.read()

# 1. Add Tactical FPS HUD CSS styles before </style>
tactical_css = """
    /* Tactical Verdansk Compass Ribbon & FPS HUD */
    #fps-tactical-compass {
      display: none;
      position: fixed;
      top: 18px;
      left: 50%;
      transform: translateX(-50%);
      width: min(560px, 75vw);
      height: 48px;
      z-index: 100;
      pointer-events: none;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      color: #fff;
      font-family: 'Inter', -apple-system, sans-serif;
    }
    #fps-tactical-compass.active { display: flex; }
    .compass-tape-container {
      position: relative;
      width: 100%;
      height: 24px;
      overflow: hidden;
      mask-image: linear-gradient(to right, transparent, black 18%, black 82%, transparent);
      -webkit-mask-image: linear-gradient(to right, transparent, black 18%, black 82%, transparent);
      border-bottom: 1.5px solid rgba(255, 255, 255, 0.45);
    }
    .compass-tape {
      position: absolute;
      top: 0;
      left: 50%;
      height: 100%;
      display: flex;
      align-items: center;
      font-weight: 700;
      font-size: 11px;
      letter-spacing: 1px;
      transition: transform 0.04s linear;
      will-change: transform;
      text-shadow: 0 1px 3px rgba(0,0,0,0.85);
    }
    .compass-center-reticle {
      position: absolute;
      top: 0;
      left: 50%;
      transform: translateX(-50%);
      width: 2px;
      height: 12px;
      background: #e69138;
      box-shadow: 0 0 6px #e69138;
      z-index: 2;
    }
    .compass-heading-badge {
      font-size: 14px;
      font-weight: 900;
      color: #e69138;
      margin-top: 2px;
      letter-spacing: 0.8px;
      text-shadow: 0 1px 4px rgba(0,0,0,0.9);
    }
    .compass-location-sub {
      font-size: 9.5px;
      font-weight: 800;
      color: #d1a153;
      letter-spacing: 1.5px;
      text-transform: uppercase;
      text-shadow: 0 1px 3px rgba(0,0,0,0.85);
    }

    /* Tactical Circular Minimap Radar (Warzone Style) */
    #fps-circular-radar {
      display: none;
      position: fixed;
      top: 20px;
      left: 24px;
      width: 145px;
      height: 145px;
      z-index: 95;
      pointer-events: none;
      border-radius: 50%;
      border: 2px solid rgba(200, 215, 230, 0.45);
      background: radial-gradient(circle, rgba(14, 25, 38, 0.85) 0%, rgba(5, 12, 20, 0.95) 75%, rgba(2, 6, 12, 0.98) 100%);
      box-shadow: 0 4px 18px rgba(0, 0, 0, 0.65), inset 0 0 20px rgba(0, 242, 254, 0.12);
      overflow: hidden;
    }
    #fps-circular-radar.active { display: block; }
    #fps-circular-radar canvas {
      width: 100%;
      height: 100%;
      border-radius: 50%;
    }
    .radar-time-badge {
      position: absolute;
      bottom: 6px;
      left: 50%;
      transform: translateX(-50%);
      font-size: 9.5px;
      font-weight: 700;
      color: #e0e6ed;
      letter-spacing: 0.5px;
      white-space: nowrap;
      text-shadow: 0 1px 3px rgba(0,0,0,0.8);
    }

    /* Bottom-Right Tactical Weapon & Ammo HUD */
    #fps-tactical-ammo {
      display: none;
      position: fixed;
      bottom: 28px;
      right: 32px;
      z-index: 95;
      pointer-events: none;
      font-family: 'Inter', -apple-system, sans-serif;
      text-align: right;
      color: #fff;
    }
    #fps-tactical-ammo.active { display: flex; flex-direction: column; align-items: flex-end; gap: 4px; }
    .weapon-name-badge {
      font-size: 12px;
      font-weight: 800;
      letter-spacing: 1.5px;
      color: #d8e2ec;
      text-transform: uppercase;
      text-shadow: 0 1px 3px rgba(0,0,0,0.85);
    }
    .ammo-digits-row {
      display: flex;
      align-items: baseline;
      gap: 6px;
      line-height: 1;
    }
    .ammo-clip-count {
      font-size: 34px;
      font-weight: 900;
      color: #ffffff;
      text-shadow: 0 2px 8px rgba(0,0,0,0.85);
    }
    .ammo-reserve-count {
      font-size: 16px;
      font-weight: 700;
      color: #8c9ba5;
    }
    .ammo-tactical-gear {
      display: flex;
      gap: 12px;
      margin-top: 4px;
      font-size: 10px;
      color: #a0b2c6;
      font-weight: 700;
    }

    /* Bottom-Left Warzone Squad Roster HUD */
    #fps-squad-roster {
      display: none;
      position: fixed;
      bottom: 28px;
      left: 28px;
      z-index: 95;
      pointer-events: none;
      flex-direction: column;
      gap: 6px;
      font-family: 'Inter', -apple-system, sans-serif;
    }
    #fps-squad-roster.active { display: flex; }
    .squad-member-card {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 3px 8px;
      background: rgba(10, 18, 28, 0.65);
      border-left: 3px solid #00f2fe;
      border-radius: 0 3px 3px 0;
      font-size: 10.5px;
      color: #e2e8f0;
      backdrop-filter: blur(4px);
    }
    .squad-member-card.self { border-left-color: #22c55e; }
    .squad-member-card .member-name { font-weight: 700; }
    .squad-member-card .member-cash { font-weight: 800; color: #eab308; margin-left: auto; }

    /* Kill / Hit Feedback Overlay (+100 XP / Headshot Marker) */
    #tactical-hit-feedback {
      position: fixed;
      top: 45%;
      left: 50%;
      transform: translate(-50%, -50%) scale(0.9);
      color: #eab308;
      font-weight: 900;
      font-size: 32px;
      pointer-events: none;
      z-index: 105;
      opacity: 0;
      transition: transform 0.15s cubic-bezier(0.18, 0.89, 0.32, 1.28), opacity 0.3s ease;
      text-shadow: 0 0 12px rgba(234, 179, 8, 0.85), 0 2px 4px rgba(0,0,0,0.9);
      letter-spacing: 1.5px;
    }
    #tactical-hit-feedback.show {
      opacity: 1;
      transform: translate(-50%, -50%) scale(1.15);
    }

    /* ADS Optical Scope Reticle Overlay */
    #tactical-ads-scope {
      display: none;
      position: fixed;
      inset: 0;
      pointer-events: none;
      z-index: 90;
      align-items: center;
      justify-content: center;
    }
    #tactical-ads-scope.active { display: flex; }
    .scope-lens {
      position: relative;
      width: min(440px, 60vmin);
      height: min(440px, 60vmin);
      border-radius: 50%;
      border: 22px solid #14171a;
      box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.88), 0 0 35px rgba(0,0,0,0.9), inset 0 0 25px rgba(0, 242, 254, 0.25);
      background: radial-gradient(circle, rgba(20, 35, 45, 0.15) 0%, rgba(10, 20, 30, 0.35) 80%, rgba(5, 10, 18, 0.75) 100%);
      display: flex;
      align-items: center;
      justify-content: center;
    }
    .scope-crosshair-h {
      position: absolute;
      top: 50%;
      left: 12%;
      right: 12%;
      height: 1.5px;
      background: rgba(34, 197, 94, 0.85);
      box-shadow: 0 0 4px #22c55e;
      transform: translateY(-50%);
    }
    .scope-crosshair-v {
      position: absolute;
      left: 50%;
      top: 12%;
      bottom: 12%;
      width: 1.5px;
      background: rgba(34, 197, 94, 0.85);
      box-shadow: 0 0 4px #22c55e;
      transform: translateX(-50%);
    }
    .scope-center-dot {
      width: 5px;
      height: 5px;
      background: #22c55e;
      border-radius: 50%;
      box-shadow: 0 0 8px #22c55e, 0 0 16px #22c55e;
      z-index: 3;
    }
"""

if '#fps-tactical-compass' not in html:
    html = html.replace('  </style>', tactical_css + '\n  </style>')

# 2. Add Tactical HUD DOM Elements right after <body>
tactical_dom = """
  <!-- WARZONE TACTICAL FPS COMPASS RIBBON (Image 1 & 2 Match) -->
  <div id="fps-tactical-compass">
    <div class="compass-tape-container">
      <div class="compass-center-reticle"></div>
      <div class="compass-tape" id="compass-tape-inner"></div>
    </div>
    <div class="compass-heading-badge" id="compass-heading-num">75</div>
    <div class="compass-location-sub" id="compass-location-name">VERDANSK INTERNATIONAL AIRPORT</div>
  </div>

  <!-- WARZONE CIRCULAR RADAR MINIMAP (Image 1 & 2 Match) -->
  <div id="fps-circular-radar">
    <canvas id="fps-radar-canvas" width="145" height="145"></canvas>
    <div class="radar-time-badge">⏱ 18:02</div>
  </div>

  <!-- SQUAD ROSTER HUD (Image 1 & 2 Match) -->
  <div id="fps-squad-roster">
    <div class="squad-member-card">
      <span style="color:#22c55e; font-size:12px;">●</span>
      <span class="member-name">VarukerS</span>
      <span class="member-cash">$86,000</span>
    </div>
    <div class="squad-member-card">
      <span style="color:#eab308; font-size:12px;">★</span>
      <span class="member-name">Kaggann</span>
      <span class="member-cash">$57,800</span>
    </div>
    <div class="squad-member-card">
      <span style="color:#38bdf8; font-size:12px;">▲</span>
      <span class="member-name">CaptionBarbosa</span>
      <span class="member-cash">$58,700</span>
    </div>
    <div class="squad-member-card self">
      <span style="color:#00ff9d; font-size:12px;">◆</span>
      <span class="member-name">YOU (Host)</span>
      <span class="member-cash" id="fps-player-cash">$202,500</span>
    </div>
  </div>

  <!-- WEAPON / AMMO HUD (Image 1 & 2 Match) -->
  <div id="fps-tactical-ammo">
    <div class="weapon-name-badge">M4A1 TACTICAL CARBINE // 5.56x45mm NATO</div>
    <div class="ammo-digits-row">
      <span class="ammo-clip-count" id="ammo-clip-val">20</span>
      <span class="ammo-reserve-count">/ <span id="ammo-reserve-val">148</span></span>
    </div>
    <div class="ammo-tactical-gear">
      <span>[LMB] FIRE</span>
      <span>[RMB] ADS ZOOM</span>
      <span>[V] TOGGLE GLOBE</span>
      <span>💣 2</span>
      <span>🛡 100%</span>
    </div>
  </div>

  <!-- KILL / HIT FEEDBACK OVERLAY (+100 XP / Headshot Marker) -->
  <div id="tactical-hit-feedback">+100 HEADSHOT</div>

  <!-- ADS OPTICAL SCOPE OVERLAY -->
  <div id="tactical-ads-scope">
    <div class="scope-lens">
      <div class="scope-crosshair-h"></div>
      <div class="scope-crosshair-v"></div>
      <div class="scope-center-dot"></div>
    </div>
  </div>
"""

if 'id="fps-tactical-compass"' not in html:
    html = html.replace('<body>\n  <canvas id="nautilus-viewport"></canvas>', '<body>\n' + tactical_dom + '\n  <canvas id="nautilus-viewport"></canvas>')

# 3. Add FPS / Tactical Mode Button in camera switcher
cam_btn_snippet = """        <button class="cam-btn" id="cam-fps" style="border-color:#e69138; color:#f6ad55; font-weight:900;" onclick="setCameraRegime('fps')">🎯 BOOTS-ON-GROUND FPS (ADS)</button>"""
if 'id="cam-fps"' not in html:
    html = html.replace(
      '<button class="cam-btn globe-btn active" id="cam-globe" onclick="setCameraRegime(\'globe\')">',
      cam_btn_snippet + '\n        <button class="cam-btn globe-btn active" id="cam-globe" onclick="setCameraRegime(\'globe\')">'
    )

with open(r'C:\Users\blue-\projects\heavenlyBound\dist\index.html', 'w', encoding='utf-8') as f:
    f.write(html)

print('DOM and CSS injection step completed.')
