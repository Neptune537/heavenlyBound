const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const html = fs.readFileSync(path.join(__dirname, '../dist/index.html'), 'utf8');
const elements = new Map();
const context = vm.createContext({
  ATLANTIS_FLIGHT_CEILING: 100_000, atlantisDart: null, atlantisGround: true,
  atlantisSurface: { dartPad: { x: 20, z: 12, deck: 10 } },
  footmanPos: { x: 0, y: 10, z: 0 }, footmanHeading: 0,
  atlantisCameraYaw: 0, atlantisCameraPitch: 0, lastAtlantisRoom: '',
  camPos: { x: 30, y: 12, z: 17 }, camLook: { x: 30, y: 11, z: 12 },
  xrSession: null, xrStarting: false, tacticalMapOpen: false, keysDown: {},
  terrainHeight: () => 10,
  document: { body: { classList: { toggle() {} } }, getElementById(id) {
    if (!elements.has(id)) elements.set(id, {});
    return elements.get(id);
  } }
});
const start = html.indexOf('    function nearAtlantisDart()');
const end = html.indexOf('    function buildPlayableSectorTerrainMesh(', start);
vm.runInContext(html.slice(start, end), context);
const advance = (keys, frames) => {
  context.keysDown = keys;
  for (let i = 0; i < frames; i++) {
    context.updateAtlantisDartFlight(1 / 60);
    for (const n of [...Object.values(context.camPos), ...Object.values(context.camLook)]) assert.ok(Number.isFinite(n));
  }
};

context.interactAtlantisDart();
assert.equal(context.atlantisDart, null, 'boarding requires proximity');
context.footmanPos.x = 30;
context.footmanPos.z = 12;
context.interactAtlantisDart();
const ship = context.atlantisDart;
assert.ok(ship);
advance({ w: true }, 180);
assert.ok(ship.z < -5 && ship.altitude >= 12 && ship.altitude < 20, 'W lifts off and moves forward');
const forwardZ = ship.z;
advance({ s: true }, 120);
assert.ok(ship.z > forwardZ, 'S moves backward');
advance({ ' ': true }, 2400);
assert.equal(ship.altitude, 100_000);
assert.ok(ship.reachedSpace);
const beforeTurn = { x: ship.x, z: ship.z };
advance({ d: true }, 70);
assert.ok(ship.heading > 1.5 && ship.heading < 1.65, 'D turns the nose right');
assert.ok(Math.hypot(ship.x - beforeTurn.x, ship.z - beforeTurn.z) < 1, 'turning by itself does not strafe');
advance({ w: true }, 60);
assert.ok(ship.x > beforeTurn.x + 1000 && Math.abs(ship.z - beforeTurn.z) < 100, 'forward follows the new heading');
context.interactAtlantisDart();
assert.equal(context.atlantisDart, ship, 'airborne exit is blocked');
advance({ c: true }, 2400);
assert.ok(ship.altitude >= 12 && ship.altitude < 100_000, 'manual descent stops away from the pad');
assert.doesNotMatch(elements.get('home-flight-status').textContent, /Edge of space/);
context.toggleAtlantisDartReturn();
assert.ok(ship.returning);
advance({ c: true, arrowleft: true }, 60);
assert.equal(ship.returning, true, 'held flight controls cannot cancel the return');
context.toggleAtlantisDartReturn();
assert.equal(ship.returning, false, 'pilot can take back control explicitly');
context.toggleAtlantisDartReturn();
advance({}, 3600);
assert.equal(ship.altitude, 0);
assert.equal(ship.x, 0);
assert.equal(ship.z, 0);
context.interactAtlantisDart();
assert.equal(context.atlantisDart, null);
assert.deepEqual(context.footmanPos, { x: 30, y: 10, z: 12 });

const ridgeReturn = { x: 30, z: 0, altitude: 12, vx: 0, vy: 0, vz: 0, heading: 0, returning: true };
let peak = ridgeReturn.altitude;
for (let i = 0; i < 3600; i++) {
  context.stepAtlantisDart(ridgeReturn, { lift: 0, turn: 0, throttle: 0 }, 1 / 60, x => x >= 15 && x <= 28 ? 28 : 4);
  peak = Math.max(peak, ridgeReturn.altitude);
}
assert.ok(peak >= 28, 'return climbs above terrain that blocks a low approach');
assert.equal(ridgeReturn.altitude, 0);
assert.equal(ridgeReturn.x, 0);

const rangeFlight = { x: 0, z: 0, altitude: 20, vx: 0, vy: 0, vz: 0, heading: 0, returning: false };
let crossedWithAssist = false;
for (let i = 0; i < 3600; i++) {
  context.stepAtlantisDart(rangeFlight, { lift: 0, turn: 0, throttle: 1 }, 1 / 60, () => 4);
  crossedWithAssist ||= rangeFlight.crossingTerrainEdge;
}
assert.ok(crossedWithAssist && rangeFlight.z < -720 && rangeFlight.altitude >= 120,
  'holding forward climbs over the terrain edge without hitting a horizontal limit');
for (let i = 0; i < 1200; i++) {
  context.stepAtlantisDart(rangeFlight, { lift: -1, turn: 0, throttle: 0 }, 1 / 60, () => 4);
}
assert.equal(rangeFlight.altitude, 120, 'descent outside loaded terrain stops at safe altitude');

const equator = [1, 0, 0];
let pathAroundEarth = { normal: equator, forward: context.dartForward(equator, Math.PI / 2) };
let maximumDistance = 0;
for (let i = 0; i < 1440; i++) {
  pathAroundEarth = context.dartAdvance(pathAroundEarth.normal, pathAroundEarth.forward, Math.PI / 720);
  maximumDistance = Math.max(maximumDistance, context.dartSurfaceDistance(equator, pathAroundEarth.normal));
}
assert.ok(maximumDistance > 20_000_000 && maximumDistance < 20_020_000);
assert.ok(context.dartSurfaceDistance(equator, pathAroundEarth.normal) < 0.01, 'one loop returns to the starting longitude');
const northbound = context.dartAdvance(equator, context.dartForward(equator, 0), Math.PI / 2 + 0.01);
assert.ok(northbound.normal[0] < 0 && northbound.forward.every(Number.isFinite), 'crossing a pole preserves heading');

const longReturn = { x: 0, z: 0, altitude: 30_000, vx: 0, vy: 0, vz: 0, heading: 0,
  homeNormal: equator, distanceFlown: 0, returning: true,
  global: { normal: [-1, 0, 0], forward: [0, 0, 1], speed: 0 } };
const neutral = { lift: 0, turn: 0, throttle: 0 };
for (let i = 0; i < 35_000 && longReturn.altitude > 0; i++) {
  context.stepAtlantisDart(longReturn, neutral, longReturn.global ? 0.25 : 1 / 60, () => 4);
}
assert.equal(longReturn.global, null, 'antipodal return rejoins the Atlantis terrain');
assert.deepEqual([longReturn.x, longReturn.altitude, longReturn.z], [0, 0, 0]);
assert.ok(longReturn.distanceFlown > 20_000_000, 'travel accumulates independently of distance home');
const listeners = new Map();
context.canvas = {
  clientHeight: 900,
  setPointerCapture() {},
  addEventListener(name, handler) { listeners.set('canvas:' + name, handler); }
};
context.window = { addEventListener(name, handler) { listeners.set('window:' + name, handler); } };
context.interactAtlantisDart();
const pointerStart = html.indexOf('    let invertControls');
const pointerEnd = html.indexOf('    // Tactical Keyboard Shortcuts', pointerStart);
vm.runInContext(html.slice(pointerStart, pointerEnd), context);
const firstYaw = context.atlantisDart.cameraYaw;
const down = {button:0,isPrimary:true,pointerId:1,clientX:100,clientY:100};
listeners.get('canvas:pointerdown')(down);
listeners.get('canvas:lostpointercapture')?.(down);
listeners.get('window:pointermove')({...down,buttons:1,clientX:200});
assert.notEqual(context.atlantisDart.cameraYaw,firstYaw,'drag survives capture loss while the mouse button is held');
listeners.get('window:pointermove')({...down,buttons:0,clientX:250});
assert.equal(context.atlantisDart.cameraDrag,null,'drag stops when the button is released outside the canvas');

// Cockpit camera, attitude, HUD toggle and free-look checks
context.toggleDartViewMode();
assert.equal(context.atlantisDart.cockpitView, true, 'toggleDartViewMode engages cockpit view');
advance({ w: true, ' ': true, d: true }, 45);
assert.ok(context.atlantisDart.cockpitPitch > 0.05, 'climbing pitches cockpit nose up');
assert.ok(context.atlantisDart.cockpitRoll < -0.05, 'turning right banks cockpit roll right');
assert.ok(
  Math.hypot(context.atlantisDart.cockpitUp.x, context.atlantisDart.cockpitUp.z) > 0.05,
  'cockpitUp tilts with banked roll'
);
const cockpitEyeDist = Math.hypot(
  context.camPos.x - (20 + context.atlantisDart.x),
  context.camPos.z - (12 + context.atlantisDart.z)
);
assert.ok(cockpitEyeDist < 3.0, 'cockpit eye stays seated inside the Dart canopy');
listeners.get('canvas:pointerdown')({button:0,isPrimary:true,pointerId:2,clientX:300,clientY:300});
listeners.get('window:pointermove')({button:0,isPrimary:true,pointerId:2,buttons:1,clientX:380,clientY:260});
listeners.get('window:pointerup')({pointerId:2});
assert.ok(context.atlantisDart.cockpitLookYaw < -0.1, 'dragging right in cockpit pans pilot look right');
assert.ok(context.atlantisDart.cockpitLookPitch > 0.05, 'dragging up in cockpit tilts pilot look up');
context.toggleDartViewMode();
assert.equal(context.atlantisDart.cockpitView, false, 'toggleDartViewMode returns to chase camera');

// Chase camera must share cockpit heading alignment, climbing pitch, banked roll & tilted up vector
context.resetAtlantisDartCamera(context.atlantisDart);
assert.equal(context.atlantisDart.cameraYaw, 0, 'chase camera resets straight behind the tail');
advance({ w: true, ' ': true, d: true }, 45);
assert.ok(context.atlantisDart.cockpitPitch > 0.05, 'chase camera tracks upward climb pitch');
assert.ok(context.atlantisDart.cockpitRoll < -0.05, 'chase camera tracks banked right roll');
assert.ok(
  Math.hypot(context.atlantisDart.cockpitUp.x, context.atlantisDart.cockpitUp.z) > 0.05,
  'chase camera tilts up vector with banked roll'
);
const hdg = context.atlantisDart.heading;
const tailToCamX = context.camPos.x - (20 + context.atlantisDart.x);
const tailToCamZ = context.camPos.z - (12 + context.atlantisDart.z);
const fwdX = Math.sin(hdg);
const fwdZ = -Math.cos(hdg);
const tailDot = (tailToCamX * (-fwdX) + tailToCamZ * (-fwdZ)) / Math.hypot(tailToCamX, tailToCamZ);
assert.ok(tailDot > 0.90, `chase camera trails behind aircraft tail along flight heading (dot=${tailDot.toFixed(3)})`);

// Off-pad manual touchdown anywhere inside local terrain (620m radius): flat & sloped hill, exit, reboard, relaunch
context.toggleAtlantisDartReturn();
advance({}, 3600);
assert.equal(context.atlantisDart.grounded, true, 'RTB returns and grounds ship on pad');
advance({ w: true, ' ': true }, 180);
assert.ok(Math.hypot(context.atlantisDart.x, context.atlantisDart.z) > 20 && !context.atlantisDart.grounded);
advance({ c: true }, 900);
assert.equal(context.atlantisDart.grounded, true, 'manual descent (C) touches down away from the pad instead of hovering at 12m');
assert.equal(context.atlantisDart.agl, 0, 'AGL reads 0m on touchdown');
assert.equal(context.atlantisDart.altitude, 0, 'flat off-pad terrain touches down at pad deck level');
assert.ok(Math.hypot(context.atlantisDart.x, context.atlantisDart.z) > 20, 'off-pad touchdown preserves landed coordinates');
assert.equal(elements.get('atlantis-dart-action').hidden, false, 'Exit Dart is enabled when landed on terrain');
assert.equal(elements.get('atlantis-dart-action').textContent, 'Exit Dart');
const landedX = context.atlantisDart.x;
const landedZ = context.atlantisDart.z;
context.interactAtlantisDart();
assert.equal(context.atlantisDart, null, 'pilot exits cleanly onto terrain next to landed Dart');
assert.equal(context.nearAtlantisDart(), true, 'pilot remains within boarding range of landed Dart');
assert.ok(Math.hypot(context.footmanPos.x - (20 + landedX), context.footmanPos.z - (12 + landedZ)) < 12);
context.interactAtlantisDart();
assert.ok(context.atlantisDart && context.atlantisDart.grounded, 're-boards landed Dart at its terrain position');
assert.ok(Math.abs(context.atlantisDart.x - landedX) < 1e-6 && Math.abs(context.atlantisDart.z - landedZ) < 1e-6);
advance({ w: true }, 60);
assert.equal(context.atlantisDart.grounded, false, 'W relaunches off terrain');

// Elevated terrain touchdown (hill at y=13.5 vs pad.deck=10 => altitude=3.5, agl=0)
const hillCtx = vm.createContext({
  ATLANTIS_FLIGHT_CEILING: 100_000, atlantisDart: null, atlantisGround: true,
  atlantisSurface: { dartPad: { x: 20, z: 12, deck: 10 } },
  footmanPos: { x: 30, y: 10, z: 12 }, footmanHeading: 0,
  atlantisCameraYaw: 0, atlantisCameraPitch: 0, lastAtlantisRoom: '',
  camPos: { x: 30, y: 12, z: 17 }, camLook: { x: 30, y: 11, z: 12 },
  xrSession: null, xrStarting: false, tacticalMapOpen: false, keysDown: {},
  terrainHeight: (wx, wz) => (wz < -20 ? 13.5 : 10),
  document: { body: { classList: { toggle() {} } }, getElementById(id) {
    if (!elements.has(id)) elements.set(id, {});
    return elements.get(id);
  } }
});
vm.runInContext(html.slice(start, end), hillCtx);
hillCtx.interactAtlantisDart();
hillCtx.keysDown = { w: true, ' ': true };
for (let i = 0; i < 240; i++) hillCtx.updateAtlantisDartFlight(1 / 60);
hillCtx.keysDown = { c: true };
for (let i = 0; i < 900; i++) hillCtx.updateAtlantisDartFlight(1 / 60);
assert.equal(hillCtx.atlantisDart.grounded, true, 'ship touches down on elevated hill');
assert.equal(hillCtx.atlantisDart.agl, 0);
assert.ok(Math.abs(hillCtx.atlantisDart.altitude - 3.5) < 1e-6, `landed altitude matches hill offset (got ${hillCtx.atlantisDart.altitude})`);

const meshCtx = vm.createContext({ createMeshVao: v => v });
const pushBoxStart = html.indexOf('    function pushBox(');
const pushBoxEnd = html.indexOf('    function createAtlantisTerrainSampler(', pushBoxStart);
const dartModelStart = html.indexOf('    function buildDartFlightModel(');
const dartModelEnd = html.indexOf('    function buildProceduralKuroshioTitan(', dartModelStart);
assert.ok(pushBoxStart > 0 && pushBoxEnd > pushBoxStart, 'pushBox slice found');
assert.ok(dartModelStart > 0 && dartModelEnd > dartModelStart, 'buildDartFlightModel slice found');
vm.runInContext(html.slice(pushBoxStart, pushBoxEnd) + '\n' + html.slice(dartModelStart, dartModelEnd), meshCtx);
const dartModel = meshCtx.buildDartFlightModel();
assert.ok(dartModel.cockpit.length >= 100 && dartModel.cockpit.length % 10 === 0, 'cockpit mesh vertices built');
for (let i = 0; i < dartModel.cockpit.length; i += 10) {
  const vx = dartModel.cockpit[i];
  const vy = dartModel.cockpit[i + 1];
  const vz = dartModel.cockpit[i + 2];
  assert.equal(
    vz < -1.70 && Math.abs(vx) < 0.55 && vy > 1.15 && vy < 1.70,
    false,
    `cockpit vertex blocked central forward windshield sightline: (${vx.toFixed(3)}, ${vy.toFixed(3)}, ${vz.toFixed(3)})`
  );
  const eyeClearance = Math.hypot(vx, vy - 1.35, vz + 1.55);
  assert.ok(
    eyeClearance >= 0.40,
    `cockpit vertex too close to pilot eye: (${vx.toFixed(3)}, ${vy.toFixed(3)}, ${vz.toFixed(3)}) d=${eyeClearance.toFixed(3)}`
  );
}

console.log('Dart controls, terrain handoff, circumnavigation, polar flight, cockpit view and antipodal return passed.');
