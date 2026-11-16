# HeavenlyBound device acceptance route

Use this after the source-only preflight. Do one uninterrupted run on each
target device, recording browser/build version, resolution, frame-time p50/p95,
peak memory, network condition and observed input problems. A desktop capture
does not substitute for Android or Quest evidence.

1. Sign in, open Lite through the pause menu, resume, and confirm the session
   remains valid without a token in the URL or browser storage.
2. Start at the globe; zoom to Atlantis and descend. Record load duration,
   terrain/imagery appearance, and any long frame.
3. Walk from the hangar past the Dart into the fortress office. Check forward,
   turn, camera drag, touch controls, slopes, avatar feet and limb animation.
4. Open the office computer. Its remote-browser status must be accurate. If a
   Node worker is configured, test owner input, logout teardown, reconnect and
   a second account's denial. Otherwise it must say unavailable.
5. Visit command and game rooms, enter dungeon floor one, complete both seals,
   challenge the guardian and return. Confirm no duplicate start location.
6. Board the Dart, climb above local terrain, turn, fly around the globe, and
   return to the pad. Check throttle, heading, camera and landing continuity.
7. Repeat the route with a second signed-in account for presence, chat, and
   shared position/state. Record missing or stale data separately from graphics.

Run `python heavenlyBound/scripts/release_preflight.py --browser` first with a
local server on port 8765. Save the JSON report and device measurements with
the build hash. Any change to the avatar asset, shader, terrain or controls
requires repeating the affected device leg before release.

For a device run, add `deviceMetrics=1` to the game URL. A compact **Metrics**
button appears at the top right; expand it, select each route stage and press
**Mark** as you enter it, then press **Save JSON** at the end. The panel is absent
from normal game URLs. Its p50/p95 values are browser main-thread frame
intervals, not GPU timings. `peakJsHeapBytes` is present only when the browser
exposes `performance.memory`; it is not total process or GPU memory. Record
Quest/Android process memory with device tooling when available, along with
network condition, visual defects, controls and build hash. The JSON contains
no account token or authenticated endpoint.
