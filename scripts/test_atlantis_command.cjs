const assert = require('node:assert/strict');
const { randomFillSync } = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const dist = path.join(__dirname, '../dist');
const html = fs.readFileSync(path.join(dist, 'index.html'), 'utf8');
const moduleBytes = new WebAssembly.Module(fs.readFileSync(path.join(dist, 'lemuria_leptos_client.wasm')));
const imports = {};
let wasm;
for (const { module, name } of WebAssembly.Module.imports(moduleBytes)) {
  (imports[module] ??= {})[name] = (ptr, len) => {
    if (name.includes('getRandomValues')) randomFillSync(new Uint8Array(wasm.memory.buffer, ptr, len));
    return 1;
  };
}
wasm = new WebAssembly.Instance(moduleBytes, imports).exports;
wasm.lemuria_wasm_init();

function element() {
  return {
    hidden: true,
    style: {},
    clientWidth: 1280,
    clientHeight: 900,
    handlers: {},
    addEventListener(name, fn) { this.handlers[name] = fn; },
    setPointerCapture() {},
    setAttribute() {},
    getBoundingClientRect() { return { left: 0, top: 0 }; },
    getContext() { return new Proxy({}, { get: () => () => {} }); }
  };
}
const elements = new Map();
const worldDraws = [];
const player = { x: 0, z: -35 };
const context = vm.createContext({
  atlantisGround: true, footmanPos: player,
  atlantisDungeonFloor: 0,
  atlantisDart: null, ATLANTIS_DART_PAD: { x: 20, z: 12 },
  xrSession: null, xrStarting: false, warehouseApproach: null, homeFlight: null,
  pendingBuildingCode: null, ionCannonArmed: false,
  wasmExports: wasm, wasmMemory: wasm.memory, TextEncoder,
  window: element(),
  document: { getElementById(id) {
    if (!elements.has(id)) elements.set(id, element());
    return elements.get(id);
  } },
  setGlobeFocus() {}, setTacticalPanel() {}, nearAtlantisDart: () => false, updateAtlantisDartHud() {},
  terrainHeight: (x, z) => 10 + x * 0.01 + z * 0.01,
  meshes: new Proxy({}, { get: (_, name) => name }),
  mat4Model: (...args) => args,
  mat4ModelArticulated: (...args) => args,
  drawMesh: (mesh, position) => worldDraws.push({ mesh, position }),
  drawArticulatedCharacter() {},
  readSnapshotFromWasm() {
    const bytes = new Uint8Array(wasm.memory.buffer, wasm.lemuria_wasm_snapshot_ptr(), wasm.lemuria_wasm_snapshot_len());
    context.matchState = JSON.parse(new TextDecoder().decode(bytes)).tactical_match;
  }
});
const evaluate = source => vm.runInContext(source, context);
const extract = name => html.match(new RegExp('    function ' + name + '\\([\\s\\S]*?\\n    }'))[0];
for (const name of ['interactAtlantisFortress', 'selectBuildingPlacement', 'drawTacticalGroundEntities']) evaluate(extract(name));
evaluate(html.slice(html.indexOf("    const tacticalMap = document.getElementById('tactical-map')"),
  html.indexOf('    const minimapCanvas')));
context.readSnapshotFromWasm();
const tank = context.matchState.units.find(u => u.faction === context.matchState.player_faction &&
  u.unit_type === 'HeavyTankPaladin' && u.position[0] > 0);
const initialCount = context.matchState.buildings.length;

context.interactAtlantisFortress();
const map = elements.get('tactical-map');
assert.equal(map.hidden, false);
function click(x, z) {
  const p = context.tacticalScreenPoint(x, z);
  const event = { button: 0, pointerId: 1, clientX: p.x, clientY: p.y };
  map.handlers.pointerdown(event);
  map.handlers.pointerup(event);
}
click(tank.position[0], tank.position[2]);
click(60, 52);
assert.match(elements.get('tactical-map-status').textContent, /Move order sent to 1 unit/);
const ordered = context.matchState.units.find(unit => unit.id === tank.id);
assert.ok(Math.abs(ordered.target_position[0] - (60 - 21)) < 0.01, 'WASM assigns the first formation slot');
assert.ok(Math.abs(ordered.target_position[2] - 52) < 0.01);

context.selectBuildingPlacement(1, 'Fusion Reactor');
click(0, -28);
assert.equal(context.matchState.buildings.length, initialCount);
click(40, 28);
assert.equal(context.matchState.buildings.length, initialCount, 'construction leaves room around the hangar');
click(50, 33);
assert.equal(context.matchState.buildings.length, initialCount + 1);
context.setTacticalMap(false);
assert.equal(map.hidden, true);
assert.deepEqual(player, { x: 0, z: -35 });
for (let i = 0; i < 90; i++) wasm.lemuria_wasm_tick(1 / 60);
context.readSnapshotFromWasm();
const moving = context.matchState.units.find(unit => unit.id === tank.id);
assert.notDeepEqual(moving.position, tank.position);
context.drawTacticalGroundEntities(1000);
function wasDrawnAt(x, z, y = context.terrainHeight(x, z)) {
  return worldDraws.some(({position: [px, py, pz]}) =>
    Math.abs(px - x) < 0.01 && Math.abs(pz - z) < 0.01 && Math.abs(py - y) < 0.2);
}
assert.ok(wasDrawnAt(50, 33), 'The structure must render on Atlantis terrain');
assert.ok(wasDrawnAt(moving.position[0], moving.position[2]), 'The ordered unit must render at its new position');
const unassigned = context.matchState.units.find(unit => unit.health > 0 && unit.id !== moving.id &&
  Math.hypot(unit.position[0] - moving.position[0], unit.position[2] - moving.position[2]) > 3);
assert.ok(unassigned && !wasDrawnAt(unassigned.position[0], unassigned.position[2]),
  'Unassigned sector units must not appear beside the Home Node player');
console.log('Atlantis command table, order, construction, return, and shared ground draw passed against shipped WASM.');
