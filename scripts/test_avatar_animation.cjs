const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
require('../dist/avatar-animation.js');

const math = globalThis.AvatarAnimation._test;
function openModel(filename) {
  const model = fs.readFileSync(path.join(__dirname, '../dist/assets/models', filename));
  const jsonLength = model.readUInt32LE(12);
  return { model, gltf: JSON.parse(model.toString('utf8', 20, 20 + jsonLength)),
    binaryStart: 20 + jsonLength + 8 };
}
function accessor(asset, index) {
  const { model, gltf, binaryStart } = asset;
  const spec = gltf.accessors[index];
  const view = gltf.bufferViews[spec.bufferView];
  const count = spec.type === 'SCALAR' ? 1 : spec.type === 'VEC4' ? 4 : 3;
  const offset = binaryStart + (view.byteOffset || 0) + (spec.byteOffset || 0);
  const out = new Float32Array(spec.count * count);
  for (let i = 0; i < out.length; i++) out[i] = model.readFloatLE(offset + i * 4);
  return out;
}
function track(asset, clipName, nodeName, kind) {
  const { gltf } = asset;
  const animation = gltf.animations.find(item => item.name === clipName);
  const channel = animation.channels.find(item =>
    gltf.nodes[item.target.node].name === nodeName && item.target.path === kind);
  const sampler = animation.samplers[channel.sampler];
  return { times: accessor(asset, sampler.input), values: accessor(asset, sampler.output),
    components: kind === 'rotation' ? 4 : 3, path: kind };
}
const sentinel = openModel('sentinel_robot.glb');
const runLeg = track(sentinel, 'Run', 'thigh.L', 'rotation');
assert.ok(runLeg.times.length > 100, 'Run must contain a moving leg track');
const a = math.sample(runLeg, 0.4), b = math.sample(runLeg, 0.9);
assert.ok(a.some((value, i) => Math.abs(value - b[i]) > 0.01), 'Run must change the leg pose');
const bind = math.trs([2, 3, 4], [0, 0, 0, 1], [2, 2, 2]);
const roundTrip = math.multiply(bind, math.invert(bind));
roundTrip.forEach((value, index) =>
  assert.ok(Math.abs(value - (index % 5 === 0 ? 1 : 0)) < 1e-5));
assert.ok(sentinel.gltf.animations.some(item => item.name === 'standing'));
const civilian = openModel('originals/wayfarer_civilian_v1.glb');
assert.ok(civilian.model.length < 1_000_000, 'Default avatar exceeds its lightweight asset budget');
assert.deepEqual(civilian.gltf.animations.map(item => item.name), ['standing', 'Walk', 'Run']);
const walkLeg = track(civilian, 'Walk', 'LeftUpLeg', 'rotation');
assert.ok(walkLeg.times.length >= 4, 'Default avatar Walk needs moving keyframes');
const first = math.sample(walkLeg, 0.1), second = math.sample(walkLeg, 0.3);
assert.ok(first.some((value, i) => Math.abs(value - second[i]) > 0.05),
  'Default avatar Walk must move the leg');
console.log('Robot and original civilian animation tracks and transform math passed.');
const owned = openModel('originals/owned_humanoid_lod0.glb');
assert.ok(owned.model.length < 10_000_000, 'Optimized owned avatar exceeds 10 MB');
assert.equal(owned.gltf.skins?.[0]?.joints?.length, 22);
assert.deepEqual(new Set(owned.gltf.animations.map(item => item.name)),
  new Set(['standing', 'Walk', 'Run', 'Cast', 'TurnLeft', 'TurnRight']));
const ownedMesh = owned.gltf.meshes.find(mesh => mesh.primitives.some(part =>
  part.attributes.JOINTS_0 !== undefined && part.attributes.WEIGHTS_0 !== undefined));
assert.ok(ownedMesh, 'Owned avatar lost skin weights');
const triangleCount = ownedMesh.primitives.reduce((sum, part) =>
  sum + owned.gltf.accessors[part.indices].count / 3, 0);
assert.ok(triangleCount < 70_000, 'Optimized avatar exceeds triangle budget');
const ownedWalk = track(owned, 'Walk', 'LeftUpLeg', 'rotation');
assert.ok(ownedWalk.times.length >= 4, 'Owned Walk clip needs moving keyframes');
assert.ok(math.sample(ownedWalk, 0.1).some((value, i) =>
  Math.abs(value - math.sample(ownedWalk, 0.3)[i]) > 0.05),
  'Owned Walk clip must move the leg');
for (const clip of ['Cast', 'TurnLeft', 'TurnRight']) {
  const arm = track(owned, clip, 'RightArm', 'rotation');
  assert.ok(arm.times.length >= 3, `${clip} needs a timed arm gesture`);
  assert.ok(math.sample(arm, 0.08).some((value, i) =>
    Math.abs(value - math.sample(arm, 0.28)[i]) > 0.02),
  `${clip} must visibly change the arm pose`);
}
console.log('Optimized owned avatar skin, budget and movement passed.');
