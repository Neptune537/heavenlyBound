with open('c:/Users/blue-/projects/heavenlyBound/dist/index.html', 'r', encoding='utf-8') as f:
    html = f.read()

target = '<button class="cam-btn" id="cam-invert-toggle" style="border-color:#ff9900; color:#ffcc66; font-size:8.5px;" onclick="toggleInvertControls()">🎮 CONTROLS: NATURAL</button>'
replacement = target + """
      <!-- 4 Major US Cities Quick-Jump Switcher -->
      <div class="hud-card" id="us-city-quick-jump" style="display:flex; gap:3px; align-items:center; border-color:var(--emerald); padding:2px 6px;">
        <span style="font-size:8.5px; font-weight:900; color:var(--emerald); margin-right:2px;">📍 US CITIES:</span>
        <button class="cam-btn" style="border-color:#00f2fe; color:#9bdfff;" onclick="jumpToCity(-74.01, 40.71, 'SEC-DELTA', 'New York City')">🗽 NYC</button>
        <button class="cam-btn" style="border-color:#ff00e5; color:#ffa8f8;" onclick="jumpToCity(-118.25, 34.05, 'SEC-SIERRA', 'Los Angeles')">🌴 LA</button>
        <button class="cam-btn" style="border-color:#ffae00; color:#ffe259;" onclick="jumpToCity(-87.63, 41.88, 'SEC-CHARLIE', 'Chicago')">🏙️ CHI</button>
        <button class="cam-btn" style="border-color:#00ff9d; color:#a6ffd8; font-weight:900;" onclick="jumpToCity(-95.16, 29.61, 'SEC-ALPHA', 'Houston 77034')">🚀 HOU 77034</button>
      </div>"""

if target in html:
    html = html.replace(target, replacement, 1)
    with open('c:/Users/blue-/projects/heavenlyBound/dist/index.html', 'w', encoding='utf-8') as f:
        f.write(html)
    print('US Cities quick jump added successfully!')
else:
    print('Target not found!')
