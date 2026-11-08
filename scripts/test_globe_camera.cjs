const fs = require('node:fs');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const path = require('node:path');
const html = fs.readFileSync(path.join(__dirname, '../dist/index.html'), 'utf8');
// Parse every inline script, then exercise the actual shipped camera function.
for (const match of html.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/g)) {
  new vm.Script(match[1]);
}
const body = html.match(/    function blendGlobeCamera\([\s\S]*?\n    }/)[0];
const context = vm.createContext({});
vm.runInContext(body, context);
for (const [from, to] of [
  [{ x: 420, y: 0, z: 0 }, { x: -207, y: 0, z: 0 }],
  [{ x: 0, y: 420, z: 0 }, { x: 0, y: -207, z: 0 }],
  [{ x: 420, y: 0, z: 0 }, { x: 207, y: 0, z: 0 }],
  [{ x: 0, y: 0, z: 420 }, { x: 100, y: 100, z: 160 }],
]) {
  for (let i = 0; i <= 100; i++) {
    const p = context.blendGlobeCamera(from, to, i / 100);
    const r = Math.hypot(p.x, p.y, p.z);
    const expected = Math.hypot(...Object.values(from)) * (1 - i / 100)
      + Math.hypot(...Object.values(to)) * i / 100;
    assert.ok(Number.isFinite(r) && r > 180, 'camera must stay outside Earth');
    assert.ok(Math.abs(r - expected) < 1e-8, 'radius must interpolate continuously');
  }
  assert.equal(JSON.stringify(context.blendGlobeCamera(from, to, 0)), JSON.stringify(from));
  assert.equal(JSON.stringify(context.blendGlobeCamera(from, to, 1)), JSON.stringify(to));
}
console.log('Inline scripts parse; camera paths pass same-direction, opposite-side, pole and endpoint checks.');
for (const name of ['geoToSpherical', 'mat4SphericalSurface']) {
  vm.runInContext(html.match(new RegExp('    function ' + name + '\\([\\s\\S]*?\\n    }'))[0], context);
}
for (const lat of [-90, -45, 0, 29.614699, 90]) {
  const surface = context.geoToSpherical(-95.19318, lat);
  const matrix = context.mat4SphericalSurface(-95.19318, lat);
  for (let i = 0; i < 3; i++) assert.ok(Math.abs(matrix[12 + i] - surface[i]) < 1e-5);
  const raised = context.mat4SphericalSurface(-95.19318, lat, 3);
  assert.ok(Math.abs(Math.hypot(...[0, 1, 2].map(i => raised[12 + i] - surface[i])) - 3) < 2e-5);
}
console.log('Surface marker alignment and normal-height offsets pass at equator, Atlantis and poles.');
const wasm = new WebAssembly.Module(fs.readFileSync(path.join(__dirname, '../dist/lemuria_leptos_client.wasm')));
const imports = {};
for (const entry of WebAssembly.Module.imports(wasm)) {
  assert.equal(entry.kind, 'function');
  (imports[entry.module] ??= {})[entry.name] = () => { throw new Error('Unexpected host call'); };
}
const coordinate = new WebAssembly.Instance(wasm, imports).exports.lemuria_wasm_globe_coordinate;
for (const lat of [-90, -45, 0, 29.614699, 90]) {
  const surface = context.geoToSpherical(-95.19318, lat);
  const ground = [0, 1, 2].map(i => coordinate(lat, -95.19318, 0, i));
  ground.forEach((value, i) => assert.ok(Math.abs(value - surface[i]) < 1e-10));
  const orbit = [0, 1, 2].map(i => coordinate(lat, -95.19318, 92000, i));
  assert.ok(Math.abs(Math.hypot(...orbit.map((v, i) => v - ground[i])) - 92000 * 180 / 6378137) < 1e-10);
}
assert.ok(Number.isNaN(coordinate(91, 0, 0, 0)));
console.log('Built WASM and Earth mesh agree; 92km altitude preserves Earth scale at all tested latitudes.');

for (const name of ['createAtlantisTerrainSampler', 'createAtlantisFrame', 'atlantisDescentPose', 'clearAtlantisCameraTerrain', 'mat4LookAt']) {
  vm.runInContext(html.match(new RegExp('    function ' + name + '\\([\\s\\S]*?\\n    }'))[0], context);
}
const anchor = { lat: 29.614699, lon: -95.19318 };
const grid = JSON.parse(fs.readFileSync(path.join(__dirname, '../dist/assets/atlantis-77034-terrain.json')));
const heightAt = context.createAtlantisTerrainSampler(grid, anchor);
const frame = context.createAtlantisFrame(anchor, heightAt(0, 0));
const { position, target, up } = context.atlantisDescentPose(frame, 0);
assert.ok(Math.hypot(...Object.values(frame.toGlobe(target))) < 1e-10);
const globeStart = frame.toGlobe(position);
for (const [index, value] of Object.values(globeStart).entries()) {
  assert.ok(Math.abs(value - coordinate(anchor.lat, anchor.lon, 92_000, index)) < 1e-10);
}
assert.ok(Math.abs(frame.direction(up).y - 1) < 1e-10);
let previousAltitude = Infinity;
for (let i = 0; i <= 1000; i++) {
  const pose = context.atlantisDescentPose(frame, i / 1000);
  assert.ok(pose.position.y <= previousAltitude);
  assert.ok(pose.position.y > heightAt(pose.position.x, pose.position.z) + 0.25);
  previousAltitude = pose.position.y;
  const view = context.mat4LookAt(pose.position, pose.target, pose.up);
  assert.ok(view.every(Number.isFinite));
  assert.ok(Math.abs(Math.hypot(view[0], view[4], view[8]) - 1) < 1e-6);
}
const touchdown = context.atlantisDescentPose(frame, 1);
assert.equal(touchdown.position.z, 5.2);
assert.equal(touchdown.position.y, heightAt(0, 0) + 2.4);
assert.equal(touchdown.target.y, heightAt(0, 0) + 1.8);
console.log('Atlantis descent starts on the globe, clears the DEM and ends at the walking camera pose.');

const walkingTarget = { x: 0, y: 1.8, z: 0 };
const walkingEye = { x: 0, y: 2.4, z: 5.2 };
const ridgeHeight = (_, z) => 3 * Math.max(0, 1 - Math.abs(z - 2.6));
context.clearAtlantisCameraTerrain(walkingEye, walkingTarget, ridgeHeight);
assert.ok((walkingEye.y + walkingTarget.y) / 2 >= ridgeHeight(0, 2.6) + 0.55);
const sunkEye = { ...touchdown.position, y: heightAt(0, 5.2) - 1 };
context.clearAtlantisCameraTerrain(sunkEye, touchdown.target, heightAt);
assert.ok(sunkEye.y >= heightAt(sunkEye.x, sunkEye.z) + 0.55);
console.log('Walking camera clears an intervening ridge and recovers from below the Atlantis DEM.');
