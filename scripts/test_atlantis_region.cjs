const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const region = require('../dist/atlantis-region.js');
const dist = path.join(__dirname, '../dist');
const html = fs.readFileSync(path.join(dist, 'index.html'), 'utf8');
const context = vm.createContext({});
for (const name of ['geoToSpherical', 'createAtlantisFrame', 'createAtlantisTerrainSampler']) {
  vm.runInContext(html.match(new RegExp('    function ' + name + '\\([\\s\\S]*?\\n    }'))[0], context);
}
const root = path.join(dist, 'assets/atlantis-region');
const manifest = JSON.parse(fs.readFileSync(path.join(root, 'manifest.json')));
const grids = manifest.layers.map(layer => JSON.parse(fs.readFileSync(path.join(root, layer.dem))));
const anchor = manifest.anchor;
const surface = context.createAtlantisTerrainSampler(
  JSON.parse(fs.readFileSync(path.join(dist, 'assets/atlantis-77034-terrain.json'))), anchor);
const frame = context.createAtlantisFrame(anchor, surface(0, 0));
for (const point of [{x:0,y:10,z:0},{x:32000,y:4000,z:-32000},{x:-700,y:13,z:700}]) {
  const roundTrip = frame.fromGlobe(frame.toGlobe(point));
  for (const axis of ['x', 'y', 'z']) assert.ok(Math.abs(roundTrip[axis] - point[axis]) < 1e-6);
}
const synthetic = { bounds: [0,0,2,2], width:2, height:2, heights:[10,20,30,40] };
assert.equal(region.sampleGrid(synthetic,.5,1.5),10);
assert.equal(region.sampleGrid(synthetic,1.5,.5),40);
assert.equal(region.sampleGrid(synthetic,1,1),25);
assert.equal(region.edgeWeight([0,0,2,2],0,1,.12),0);
assert.equal(region.edgeWeight([0,0,2,2],1,1,.12),1);
for (const grid of grids) {
  assert.equal(grid.heights.length,257*257);
  assert.ok(grid.heights.every(value => Number.isFinite(value) && value > -100 && value < 1000));
}
const counts = [];
for (const detail of [.25,.5,1]) {
  const mesh = region.makeMesh(detail, anchor, frame, surface, grids, context.geoToSpherical);
  assert.ok(mesh.every(Number.isFinite));
  counts.push(mesh.length / 8);
  let foundCurvature = false;
  for (let i=0;i<mesh.length;i+=8) {
    assert.ok(Math.abs(Math.hypot(mesh[i+3],mesh[i+4],mesh[i+5])-1) < 1e-5);
    if (Math.abs(mesh[i]) > 30000 && mesh[i+1] < -30) foundCurvature = true;
    if (Math.abs(mesh[i]) < 699 && Math.abs(mesh[i+2]) < 699) {
      assert.ok(Math.abs(mesh[i+1] - surface(mesh[i],mesh[i+2])) < 0.02, 'inner terrain agrees with walking elevation');
    }
  }
  assert.ok(foundCurvature,'outer terrain follows Earth curvature');
}
assert.ok(counts[0]<counts[1] && counts[1]<counts[2]);
console.log('Regional source grids, north-up imagery, terrain curvature, local collision alignment and LOD meshes passed.', counts);

(async () => {
  let browserTurn = false;
  const pending = region.makeMeshAsync(0.25, anchor, frame, surface, grids, context.geoToSpherical);
  setTimeout(() => { browserTurn = true; }, 0);
  const actual = await pending;
  const expected = region.makeMesh(0.25, anchor, frame, surface, grids, context.geoToSpherical);
  assert.deepEqual(actual, expected, 'Incremental terrain must preserve exact geometry');
  assert.ok(browserTurn, 'Terrain preparation must let the browser process another task');
  console.log('Incremental terrain preparation yields without changing geometry.');
})().catch(error => { console.error(error); process.exitCode = 1; });
