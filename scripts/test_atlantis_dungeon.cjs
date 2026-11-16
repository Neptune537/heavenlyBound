const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const html = fs.readFileSync(path.join(__dirname, '../dist/index.html'), 'utf8');
const extract = name => {
  const match = html.match(new RegExp('    function ' + name + '\\([\\s\\S]*?\\n    }'));
  assert(match, `${name} exists`);
  return match[0];
};
const status = { textContent: '' };
let saves = 0;
const context = vm.createContext({
  ATLANTIS_DUNGEON_MAX_FLOORS: 100,
  atlantisDungeonFloor: 0,
  footmanPos: { x: 0, z: -42 },
  lastAtlantisRoom: undefined,
  dungeonProgress: { left: false, right: false, guardian: false },
  saveDungeonProgress: () => saves++,
  submitCombatIntent: () => Promise.resolve(null),
  wasmExports: { lemuria_wasm_roll_squad_dice: sides => { assert.equal(sides, 20); return 9; } },
  document: { getElementById: () => status },
  pushBox: (vertices, ...args) => vertices.push(...args),
  createMeshVao: vertices => ({ count: vertices.length }),
  nearAtlantisDart: () => false,
});
vm.runInContext(`${extract('buildAtlantisDungeon')}\n${extract('interactAtlantisFortress')}`, context);
const dungeon = context.buildAtlantisDungeon(30);
context.atlantisSurface = { dungeon };
assert.equal(dungeon.maxFloors, 100);
assert(dungeon.mesh.count > 0);
assert.equal(dungeon.heightAt(0, -44), 30);
assert.equal(dungeon.heightAt(0, -66), 22);
assert.equal(dungeon.heightAt(0, -90), 22);
assert.equal(dungeon.clearPath(0, -47, 0, -85, .3), 1, 'tunnel reaches floor one');
assert(dungeon.clearPath(0, -60, 5, -60, .3) < 1, 'tunnel wall blocks lateral escape');
assert(dungeon.clearPath(0, -83, -9, -83, .3) === 1, 'left alcove is reachable');
assert(dungeon.clearPath(0, -83, 9, -83, .3) === 1, 'right alcove is reachable');
context.interactAtlantisFortress();
assert.equal(context.atlantisDungeonFloor, 1);
assert.equal(context.footmanPos.z, -47);
assert.match(status.textContent, /floor 1 \/ 100/);
context.footmanPos.z = -96;
context.interactAtlantisFortress();
assert.equal(context.dungeonProgress.guardian, false, 'guardian requires both seals');
for (const [key, x] of [['left', -9], ['right', 9]]) {
  context.footmanPos.x = x; context.footmanPos.z = -83;
  context.interactAtlantisFortress();
  assert.equal(context.dungeonProgress[key], true);
}
context.footmanPos.x = 0; context.footmanPos.z = -96;
context.interactAtlantisFortress();
assert.equal(context.dungeonProgress.guardian, true);
assert.equal(saves, 3, 'seals and sigil save once each');
context.footmanPos.z = -47;
context.interactAtlantisFortress();
assert.equal(context.atlantisDungeonFloor, 0);
assert.equal(context.footmanPos.z, -40);
console.log('Atlantis dungeon gate, connected rooms, seal objective, guardian, save and return passed.');
