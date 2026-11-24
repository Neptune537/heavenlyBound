const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const dist = path.join(__dirname, '../dist');
const {
  NautilusClientCache,
  encodeMeshBinary,
  decodeMeshBinary,
} = require(path.join(dist, 'nautilus-cache.js'));

function createMockOpfs(files = new Map()) {
  const dir = {
    async getFileHandle(name, opts = {}) {
      if (!files.has(name)) {
        if (!opts.create) throw new Error('NotFoundError: ' + name);
        files.set(name, new ArrayBuffer(0));
      }
      return {
        async getFile() {
          const data = files.get(name);
          if (!data) throw new Error('NotFoundError: ' + name);
          return {
            async arrayBuffer() {
              return data.slice(0);
            },
          };
        },
        async createWritable() {
          let pending = new ArrayBuffer(0);
          return {
            async write(chunk) {
              if (chunk instanceof ArrayBuffer) {
                pending = chunk.slice(0);
              } else if (ArrayBuffer.isView(chunk)) {
                pending = chunk.buffer.slice(chunk.byteOffset, chunk.byteOffset + chunk.byteLength);
              } else {
                throw new TypeError('Unsupported chunk type');
              }
            },
            async close() {
              files.set(name, pending);
            },
          };
        },
      };
    },
    async removeEntry(name) {
      files.delete(name);
    },
    async *values() {
      for (const name of Array.from(files.keys())) {
        yield { name };
      }
    },
  };

  return {
    files,
    dir,
    storage: {
      async getDirectory() {
        return {
          async getDirectoryHandle() {
            return dir;
          },
        };
      },
    },
  };
}

function createMockIndexedDb(rows = new Map()) {
  function fireAsync(fn) {
    queueMicrotask(fn);
  }
  return {
    rows,
    indexedDB: {
      open() {
        const openReq = {};
        fireAsync(() => {
          let hasStore = rows.size > 0;
          const db = {
            objectStoreNames: {
              contains: () => hasStore,
            },
            createObjectStore() {
              hasStore = true;
              return { createIndex() {} };
            },
            transaction() {
              let pendingOps = 0;
              let txCompleteFired = false;
              const tx = {
                objectStore() {
                  return {
                    get(key) {
                      pendingOps++;
                      const r = {};
                      fireAsync(() => {
                        const row = rows.get(key);
                        r.result = row ? { ...row } : undefined;
                        if (r.onsuccess) r.onsuccess();
                        finishOp();
                      });
                      return r;
                    },
                    put(rec) {
                      pendingOps++;
                      const r = {};
                      fireAsync(() => {
                        rows.set(rec.key, {
                          ...rec,
                          blob: rec.blob instanceof ArrayBuffer ? rec.blob.slice(0) : rec.blob,
                        });
                        r.result = rec.key;
                        if (r.onsuccess) r.onsuccess();
                        finishOp();
                      });
                      return r;
                    },
                    delete(key) {
                      pendingOps++;
                      const r = {};
                      fireAsync(() => {
                        rows.delete(key);
                        if (r.onsuccess) r.onsuccess();
                        finishOp();
                      });
                      return r;
                    },
                    clear() {
                      pendingOps++;
                      const r = {};
                      fireAsync(() => {
                        rows.clear();
                        if (r.onsuccess) r.onsuccess();
                        finishOp();
                      });
                      return r;
                    },
                    getAll() {
                      pendingOps++;
                      const r = {};
                      fireAsync(() => {
                        r.result = Array.from(rows.values(), (row) => ({ ...row }));
                        if (r.onsuccess) r.onsuccess();
                        finishOp();
                      });
                      return r;
                    },
                  };
                },
              };
              function finishOp() {
                pendingOps--;
                if (pendingOps === 0 && !txCompleteFired) {
                  txCompleteFired = true;
                  fireAsync(() => {
                    if (tx.oncomplete) tx.oncomplete();
                  });
                }
              }
              return tx;
            },
          };
          openReq.result = db;
          if (!hasStore && openReq.onupgradeneeded) openReq.onupgradeneeded();
          if (openReq.onsuccess) openReq.onsuccess();
        });
        return openReq;
      },
    },
  };
}

async function runTests() {
  // 1. NAUTMESH1 round-trip bit-exactness + rejection of magic / truncation / corruption
  const originalFloats = new Float32Array([
    -1.25, 0.0, 3.5, 0.0, 1.0, 0.0, -0.5, 0.25,
    12.5, -42.125, 100.75, 0.57735, 0.57735, 0.57735, 0.125, -0.875,
  ]);
  const encoded = encodeMeshBinary(originalFloats);
  const decoded = decodeMeshBinary(encoded);
  assert.ok(decoded instanceof Float32Array);
  assert.deepEqual(Array.from(decoded), Array.from(originalFloats), 'NAUTMESH1 round-trip must be bit-exact');

  const wrongMagic = encoded.slice(0);
  new Uint8Array(wrongMagic)[0] = 0x58; // 'X'
  assert.equal(decodeMeshBinary(wrongMagic), null, 'wrong magic rejected');

  assert.equal(decodeMeshBinary(encoded.slice(0, encoded.byteLength - 4)), null, 'truncated buffer rejected');

  const bitCorrupted = encoded.slice(0);
  new Uint8Array(bitCorrupted)[20] ^= 0x01;
  assert.equal(decodeMeshBinary(bitCorrupted), null, 'single-bit corruption rejected');

  // 2. NautilusClientCache: cold fetch -> write -> warm OPFS hit, deduplication, LRU eviction, clear
  const opfs = createMockOpfs();
  const idb = createMockIndexedDb();
  let networkCalls = 0;
  const payloads = new Map([
    ['/a.bin', new Uint8Array(600).fill(11)],
    ['/b.bin', new Uint8Array(600).fill(22)],
    ['/c.bin', new Uint8Array(600).fill(33)],
  ]);

  const mockFetch = async (url) => {
    networkCalls += 1;
    await new Promise((r) => setTimeout(r, 15));
    const u8 = payloads.get(url);
    if (!u8) return { ok: false, status: 404 };
    return {
      ok: true,
      status: 200,
      async arrayBuffer() {
        return u8.buffer.slice(u8.byteOffset, u8.byteOffset + u8.byteLength);
      },
    };
  };

  // Max 1400 bytes -> holds 2 x 600B entries, third evicts oldest
  const cache = new NautilusClientCache(1400, {
    storage: opfs.storage,
    indexedDB: idb.indexedDB,
    fetch: mockFetch,
  });
  await cache.initPromise;
  assert.equal(cache.getStats().backend, 'OPFS+IDB');

  // In-flight deduplication: 2 concurrent calls -> 1 network fetch
  const [r1, r2] = await Promise.all([
    cache.fetchArrayBuffer('/a.bin', 'key:a'),
    cache.fetchArrayBuffer('/a.bin', 'key:a'),
  ]);
  assert.equal(networkCalls, 1, 'concurrent calls must share one network fetch');
  assert.deepEqual(Array.from(new Uint8Array(r1)), Array.from(payloads.get('/a.bin')));
  assert.deepEqual(Array.from(new Uint8Array(r2)), Array.from(payloads.get('/a.bin')));

  // Wait briefly for background write
  await cache._writeQueue;
  assert.equal(cache.getStats().writes, 1);
  assert.equal(opfs.files.size, 1);

  // Simulate new session sharing OPFS + IDB (empty memHot) -> OPFS hit with 0 network calls
  const warmSession = new NautilusClientCache(1400, {
    storage: opfs.storage,
    indexedDB: idb.indexedDB,
    fetch: mockFetch,
  });
  await warmSession.initPromise;
  const beforeCalls = networkCalls;
  const fromOpfs = await warmSession.fetchArrayBuffer('/a.bin', 'key:a');
  assert.equal(networkCalls, beforeCalls, 'warm OPFS hit must make zero network calls');
  assert.equal(warmSession.getStats().opfsHits, 1);
  assert.deepEqual(Array.from(new Uint8Array(fromOpfs)), Array.from(payloads.get('/a.bin')));

  // Write b and c -> exceed 1400 byte limit and trigger LRU eviction of a
  await warmSession.putArrayBuffer('key:b', payloads.get('/b.bin').buffer.slice(0));
  await new Promise((r) => setTimeout(r, 5));
  await warmSession.putArrayBuffer('key:c', payloads.get('/c.bin').buffer.slice(0));
  const evictStats = warmSession.getStats();
  assert.ok(evictStats.evictions >= 1, 'exceeding maxBytes must evict oldest entries');
  assert.ok(evictStats.bytesOnDisk <= 1400, 'bytesOnDisk must stay within maxBytes');
  assert.equal(idb.rows.has('key:a'), false, 'oldest key:a must be evicted from IDB');
  assert.equal(idb.rows.has('key:c'), true, 'newest key:c must remain');

  await warmSession.clear();
  assert.equal(warmSession.getStats().bytesOnDisk, 0);
  assert.equal(warmSession.getStats().entryCount, 0);
  assert.equal(opfs.files.size, 0);
  assert.equal(idb.rows.size, 0);

  // 3. AtlantisRegion mesh cache integration: cached NAUTMESH1 equals makeMesh(0.25) bit-for-bit
  const html = fs.readFileSync(path.join(dist, 'index.html'), 'utf8');
  const helperCtx = vm.createContext({});
  for (const name of ['geoToSpherical', 'createAtlantisFrame', 'createAtlantisTerrainSampler']) {
    vm.runInContext(html.match(new RegExp('    function ' + name + '\\([\\s\\S]*?\\n    }'))[0], helperCtx);
  }
  const regionRoot = path.join(dist, 'assets/atlantis-region');
  const manifest = JSON.parse(fs.readFileSync(path.join(regionRoot, 'manifest.json'), 'utf8'));
  const surface = helperCtx.createAtlantisTerrainSampler(
    JSON.parse(fs.readFileSync(path.join(dist, 'assets/atlantis-77034-terrain.json'), 'utf8')),
    manifest.anchor
  );
  const frame = helperCtx.createAtlantisFrame(manifest.anchor, surface(0, 0));

  const regOpfs = createMockOpfs();
  const regIdb = createMockIndexedDb();
  const regionFetch = async (url) => {
    const clean = url.split('?')[0];
    const filePath = path.join(dist, clean);
    const bytes = fs.readFileSync(filePath);
    return {
      ok: true,
      status: 200,
      async arrayBuffer() {
        return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
      },
    };
  };

  function createMockGl(uploadedBuffers) {
    return {
      VERTEX_SHADER: 1,
      FRAGMENT_SHADER: 2,
      COMPILE_STATUS: 3,
      LINK_STATUS: 4,
      ARRAY_BUFFER: 5,
      STATIC_DRAW: 6,
      FLOAT: 7,
      TEXTURE_2D: 8,
      UNPACK_FLIP_Y_WEBGL: 9,
      RGB: 10,
      UNSIGNED_BYTE: 11,
      TEXTURE_MIN_FILTER: 12,
      LINEAR_MIPMAP_LINEAR: 13,
      TEXTURE_MAG_FILTER: 14,
      LINEAR: 15,
      TEXTURE_WRAP_S: 16,
      TEXTURE_WRAP_T: 17,
      CLAMP_TO_EDGE: 18,
      createShader: () => ({}),
      shaderSource() {},
      compileShader() {},
      getShaderParameter: () => true,
      createProgram: () => ({}),
      attachShader() {},
      linkProgram() {},
      deleteShader() {},
      getProgramParameter: () => true,
      getUniformLocation: () => ({}),
      createVertexArray: () => ({}),
      createBuffer: () => ({}),
      bindVertexArray() {},
      bindBuffer() {},
      bufferData(_t, verts) {
        uploadedBuffers.push(new Float32Array(verts));
      },
      enableVertexAttribArray() {},
      vertexAttribPointer() {},
      createTexture: () => ({}),
      bindTexture() {},
      pixelStorei() {},
      texImage2D() {},
      generateMipmap() {},
      texParameteri() {},
    };
  }

  class MockImage {
    set src(v) {
      this._src = v;
    }
    get src() {
      return this._src;
    }
    async decode() {
      return true;
    }
  }

  const coldCache = new NautilusClientCache(128 * 1024 * 1024, {
    storage: regOpfs.storage,
    indexedDB: regIdb.indexedDB,
    fetch: regionFetch,
  });

  const regionCtx = vm.createContext({
    Image: MockImage,
    Blob: globalThis.Blob,
    URL: { createObjectURL: () => 'blob:mock', revokeObjectURL() {} },
    nautilusCache: coldCache,
    fetch: regionFetch,
    performance,
    setTimeout,
    TextDecoder,
  });
  vm.runInContext(fs.readFileSync(path.join(dist, 'atlantis-region.js'), 'utf8'), regionCtx);

  const coldUploaded = [];
  const reg1 = new regionCtx.AtlantisRegion.Region(
    createMockGl(coldUploaded),
    manifest.anchor,
    frame,
    surface,
    helperCtx.geoToSpherical
  );
  await reg1.load();
  await coldCache._writeQueue;
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(coldCache.getStats().meshWrites, 3, 'cold Region.load caches all 3 LOD meshes');

  // Warm session using same OPFS + IDB
  const warmRegCache = new NautilusClientCache(128 * 1024 * 1024, {
    storage: regOpfs.storage,
    indexedDB: regIdb.indexedDB,
    fetch: regionFetch,
  });
  regionCtx.nautilusCache = warmRegCache;
  const warmUploaded = [];
  const reg2 = new regionCtx.AtlantisRegion.Region(
    createMockGl(warmUploaded),
    manifest.anchor,
    frame,
    surface,
    helperCtx.geoToSpherical
  );
  await reg2.load();
  await warmRegCache._writeQueue;

  assert.equal(warmRegCache.getStats().meshHits, 3, 'warm Region.load hits all 3 cached LOD meshes');
  const grids = manifest.layers.map((l) =>
    JSON.parse(fs.readFileSync(path.join(regionRoot, l.dem), 'utf8'))
  );
  const expectedLod0 = regionCtx.AtlantisRegion.makeMesh(
    0.25,
    manifest.anchor,
    frame,
    surface,
    grids,
    helperCtx.geoToSpherical
  );
  assert.deepEqual(
    Array.from(warmUploaded[0]),
    Array.from(expectedLod0),
    'cached NAUTMESH1 LOD0 must match makeMesh(0.25) bit-for-bit'
  );

  console.log('NautilusClientCache (NAUTMESH1, OPFS+IDB LRU, deduplication & AtlantisRegion bit-exact cache) passed.');
}

runTests().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
