const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const root = path.resolve(__dirname, '..');
const source = fs.readFileSync(path.join(root, 'dist/index.html'), 'utf8');
const start = source.indexOf('    async function loadGlbMeshVao(');
const end = source.indexOf('    const sirenAudioEl', start);
assert(start > 0 && end > start, 'active GLB loader exists');
const loader = source.slice(start, end);

async function inspect(file) {
  const bytes = fs.readFileSync(path.join(root, 'dist', file));
  let uploaded;
  const context = {
    fetch: async () => ({ ok: true, arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) }),
    decoder: new TextDecoder(),
    setTimeout,
    mat4Ident: () => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
    mat4FromTRS: (t = [0, 0, 0]) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, ...t, 1],
    mat4Multiply: (a, b) => {
      const out = new Array(16).fill(0);
      for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++)
        for (let k = 0; k < 4; k++) out[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k];
      return out;
    },
    createIndexedMeshVao: (vertices, indices, parts) => { uploaded = { vertices, indices, parts }; return uploaded; },
  };
  vm.createContext(context);
  const mesh = await vm.runInContext(`${loader}\nloadGlbMeshVao(${JSON.stringify(file)}, 18, .1, .8, .9)`, context);
  assert.equal(mesh, uploaded);
  assert.equal(mesh.indices.length % 3, 0);
  assert(mesh.vertices.every(Number.isFinite), `${file}: finite vertices`);
  assert(mesh.indices.every(i => Number.isInteger(i) && i >= 0 && i < mesh.vertices.length / 12), `${file}: valid indices`);
  assert(mesh.indices.length > mesh.vertices.length / 12, `${file}: shares vertices`);
  assert.equal(mesh.parts.reduce((sum, part) => sum + part.count, 0), mesh.indices.length, `${file}: material batches cover geometry`);
  return mesh;
}

(async () => {
  const robot = await inspect('assets/models/sentinel_robot.glb');
  assert(robot.indices.length > 600_000, 'large robot retains full triangles');
  const vehicle = await inspect('assets/models/monsters/mecha0.glb');
  assert(vehicle.indices.length > 350_000, 'large vehicle retains full triangles');
  assert(vehicle.parts.some(part => part.imageIndex !== null), 'vehicle retains embedded texture assignment');
  console.log(`GLB geometry intact: robot ${robot.indices.length / 3} triangles, vehicle ${vehicle.indices.length / 3} triangles`);
})().catch(e => { console.error(e); process.exitCode = 1; });
