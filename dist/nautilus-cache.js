(function (root) {
  'use strict';

  const NAUTMESH_MAGIC = [0x4e, 0x41, 0x55, 0x54, 0x4d, 0x45, 0x53, 0x48]; // "NAUTMESH"
  const NAUTMESH_VERSION = 1;
  const FNV64_OFFSET = 0xcbf29ce484222325n;
  const FNV64_PRIME = 0x0100000001b3n;
  const FNV64_MASK = 0xffffffffffffffffn;

  function fnv1a64Bytes(u8) {
    let hash = FNV64_OFFSET;
    for (let i = 0; i < u8.length; i++) {
      hash ^= BigInt(u8[i]);
      hash = (hash * FNV64_PRIME) & FNV64_MASK;
    }
    return [
      Number(hash & 0xffffffffn),
      Number((hash >> 32n) & 0xffffffffn),
    ];
  }

  function hashKey32(str) {
    let h = 0x811c9dc5;
    for (let i = 0; i < str.length; i++) {
      h ^= str.charCodeAt(i);
      h = Math.imul(h, 0x01000193) >>> 0;
    }
    return h.toString(16).padStart(8, '0');
  }

  function isFloat32Array(v) {
    return v instanceof Float32Array ||
      (ArrayBuffer.isView(v) && Object.prototype.toString.call(v) === '[object Float32Array]');
  }

  function isArrayBuffer(v) {
    return v instanceof ArrayBuffer ||
      Object.prototype.toString.call(v) === '[object ArrayBuffer]';
  }

  function encodeMeshBinary(float32Array) {
    if (!isFloat32Array(float32Array)) {
      throw new TypeError('encodeMeshBinary expects Float32Array');
    }
    const floatCount = float32Array.length;
    const payloadBytes = floatCount * 4;
    const totalBytes = 16 + payloadBytes + 8;
    const buf = new ArrayBuffer(totalBytes);
    const u8 = new Uint8Array(buf);
    const dv = new DataView(buf);

    for (let i = 0; i < 8; i++) u8[i] = NAUTMESH_MAGIC[i];
    dv.setUint32(8, NAUTMESH_VERSION, true);
    dv.setUint32(12, floatCount, true);

    const payloadView = new Uint8Array(
      float32Array.buffer,
      float32Array.byteOffset,
      float32Array.byteLength
    );
    u8.set(payloadView, 16);

    const [lo, hi] = fnv1a64Bytes(u8.subarray(0, 16 + payloadBytes));
    dv.setUint32(16 + payloadBytes, lo, true);
    dv.setUint32(16 + payloadBytes + 4, hi, true);
    return buf;
  }

  function decodeMeshBinary(arrayBuffer) {
    if (!arrayBuffer || arrayBuffer.byteLength < 24) return null;
    const u8 = new Uint8Array(arrayBuffer);
    for (let i = 0; i < 8; i++) {
      if (u8[i] !== NAUTMESH_MAGIC[i]) return null;
    }
    const dv = new DataView(arrayBuffer);
    const version = dv.getUint32(8, true);
    if (version !== NAUTMESH_VERSION) return null;
    const floatCount = dv.getUint32(12, true);
    const payloadBytes = floatCount * 4;
    if (arrayBuffer.byteLength !== 24 + payloadBytes) return null;

    const [lo, hi] = fnv1a64Bytes(u8.subarray(0, 16 + payloadBytes));
    const expectedLo = dv.getUint32(16 + payloadBytes, true);
    const expectedHi = dv.getUint32(16 + payloadBytes + 4, true);
    if (lo !== expectedLo || hi !== expectedHi) return null;

    const alignedCopy = u8.slice(16, 16 + payloadBytes);
    return new Float32Array(alignedCopy.buffer);
  }

  function inferMimeType(url) {
    const clean = String(url || '').split('?')[0].toLowerCase();
    if (clean.endsWith('.png')) return 'image/png';
    if (clean.endsWith('.webp')) return 'image/webp';
    return 'image/jpeg';
  }

  class NautilusClientCache {
    constructor(maxBytes = 128 * 1024 * 1024, opts = {}) {
      this.maxBytes = Math.max(1024, maxBytes);
      this.maxMemBytes = Math.max(1024, opts.memMaxBytes || 32 * 1024 * 1024);
      this.memHot = new Map();
      this.memBytes = 0;
      this.inflight = new Map();
      this._writeQueue = Promise.resolve();
      this.db = null;
      this.opfsDir = opts.opfsDir || null;
      this.ready = false;
      this._idbApi = opts.indexedDB !== undefined ? opts.indexedDB : root.indexedDB;
      this._storageApi =
        opts.storage !== undefined
          ? opts.storage
          : root.navigator && root.navigator.storage;
      this._fetchApi =
        opts.fetch !== undefined
          ? opts.fetch
          : typeof root.fetch === 'function'
            ? root.fetch.bind(root)
            : null;
      this._decoder = new TextDecoder('utf-8');
      this.stats = {
        memHits: 0,
        opfsHits: 0,
        idbHits: 0,
        networkFetches: 0,
        meshHits: 0,
        meshWrites: 0,
        writes: 0,
        evictions: 0,
        bytesOnDisk: 0,
        entryCount: 0,
      };
      this.initPromise = this._init();
    }

    _enqueueWrite(fn) {
      const next = this._writeQueue.then(fn, fn);
      this._writeQueue = next.catch(() => {});
      return next;
    }

    _safeName(key) {
      const prefix = String(key)
        .replace(/[^a-zA-Z0-9._-]/g, '_')
        .slice(0, 72);
      return `${prefix}_${hashKey32(String(key))}.bin`;
    }

    _memGet(key) {
      const buf = this.memHot.get(key);
      if (!buf) return null;
      this.memHot.delete(key);
      this.memHot.set(key, buf);
      return buf;
    }

    _memSet(key, buf) {
      if (!buf || buf.byteLength > this.maxMemBytes) return;
      const existing = this.memHot.get(key);
      if (existing) {
        this.memBytes -= existing.byteLength;
        this.memHot.delete(key);
      }
      while (this.memBytes + buf.byteLength > this.maxMemBytes && this.memHot.size > 0) {
        const oldestKey = this.memHot.keys().next().value;
        const oldestBuf = this.memHot.get(oldestKey);
        this.memBytes -= oldestBuf ? oldestBuf.byteLength : 0;
        this.memHot.delete(oldestKey);
      }
      this.memHot.set(key, buf);
      this.memBytes += buf.byteLength;
    }

    _memDelete(key) {
      const existing = this.memHot.get(key);
      if (existing) {
        this.memBytes -= existing.byteLength;
        this.memHot.delete(key);
      }
    }

    async _init() {
      if (!this.opfsDir) {
        try {
          if (this._storageApi && typeof this._storageApi.getDirectory === 'function') {
            const opfsRoot = await this._storageApi.getDirectory();
            this.opfsDir = await opfsRoot.getDirectoryHandle('nautilus_heavenlybound_v1', {
              create: true,
            });
          }
        } catch (_) {
          this.opfsDir = null;
        }
      }

      if (this._idbApi && typeof this._idbApi.open === 'function') {
        try {
          this.db = await new Promise((resolve) => {
            const req = this._idbApi.open('nautilus_heavenlybound_cache_v1', 1);
            req.onupgradeneeded = () => {
              const db = req.result;
              if (!db.objectStoreNames.contains('entries')) {
                const store = db.createObjectStore('entries', { keyPath: 'key' });
                store.createIndex('lastAccessed', 'lastAccessed', { unique: false });
              }
            };
            req.onsuccess = () => resolve(req.result);
            req.onerror = () => resolve(null);
          });
          if (this.db) {
            await this._recomputeStats();
          }
        } catch (_) {
          this.db = null;
        }
      }
      this.ready = true;
    }

    async _idbGetAllRows() {
      if (!this.db) return [];
      return new Promise((resolve) => {
        try {
          const tx = this.db.transaction('entries', 'readonly');
          const req = tx.objectStore('entries').getAll();
          req.onsuccess = () => resolve(req.result || []);
          req.onerror = () => resolve([]);
        } catch (_) {
          resolve([]);
        }
      });
    }

    async _recomputeStats() {
      const rows = await this._idbGetAllRows();
      this.stats.bytesOnDisk = rows.reduce((sum, r) => sum + (r.byteSize || 0), 0);
      this.stats.entryCount = rows.length;
    }

    async _idbGetRow(key, touch = true) {
      if (!this.db) return null;
      return new Promise((resolve) => {
        try {
          const mode = touch ? 'readwrite' : 'readonly';
          const tx = this.db.transaction('entries', mode);
          const store = tx.objectStore('entries');
          const req = store.get(key);
          req.onsuccess = () => {
            const rec = req.result || null;
            if (rec && touch) {
              rec.lastAccessed = Date.now();
              store.put(rec);
            }
            resolve(rec);
          };
          req.onerror = () => resolve(null);
        } catch (_) {
          resolve(null);
        }
      });
    }

    async _idbPutRow(rec) {
      if (!this.db) return false;
      return new Promise((resolve) => {
        try {
          const tx = this.db.transaction('entries', 'readwrite');
          tx.objectStore('entries').put(rec);
          tx.oncomplete = () => resolve(true);
          tx.onerror = () => resolve(false);
        } catch (_) {
          resolve(false);
        }
      });
    }

    async _idbDeleteRow(key) {
      if (!this.db) return;
      return new Promise((resolve) => {
        try {
          const tx = this.db.transaction('entries', 'readwrite');
          tx.objectStore('entries').delete(key);
          tx.oncomplete = () => resolve();
          tx.onerror = () => resolve();
        } catch (_) {
          resolve();
        }
      });
    }

    async getArrayBuffer(key) {
      await this.initPromise;
      const hot = this._memGet(key);
      if (hot) {
        this.stats.memHits += 1;
        return hot;
      }

      if (this.opfsDir) {
        try {
          const fh = await this.opfsDir.getFileHandle(this._safeName(key), { create: false });
          const file = await fh.getFile();
          const buf = await file.arrayBuffer();
          if (buf && buf.byteLength >= 0) {
            this.stats.opfsHits += 1;
            this._memSet(key, buf);
            if (this.db) {
              this._idbGetRow(key, true).catch(() => {});
            }
            return buf;
          }
        } catch (_) {}
      }

      if (this.db) {
        const rec = await this._idbGetRow(key, true);
        if (rec && isArrayBuffer(rec.blob)) {
          this.stats.idbHits += 1;
          this._memSet(key, rec.blob);
          return rec.blob;
        }
      }
      return null;
    }

    async putArrayBuffer(key, arrayBuffer) {
      if (!isArrayBuffer(arrayBuffer)) return false;
      const byteSize = arrayBuffer.byteLength;
      if (byteSize > this.maxBytes) {
        this._memSet(key, arrayBuffer);
        return false;
      }

      return this._enqueueWrite(async () => {
        await this.initPromise;
        this._memSet(key, arrayBuffer);
        if (!this.opfsDir && !this.db) {
          return false;
        }

        const existing = this.db ? await this._idbGetRow(key, false) : null;
        const prevSize = existing ? (existing.byteSize || 0) : 0;
        const deltaBytes = byteSize - prevSize;
        if (deltaBytes > 0) {
          await this._enforceQuota(deltaBytes, key);
        }

        let storedInOpfs = false;
        if (this.opfsDir) {
          try {
            const fh = await this.opfsDir.getFileHandle(this._safeName(key), { create: true });
            const writable = await fh.createWritable();
            await writable.write(arrayBuffer);
            await writable.close();
            storedInOpfs = true;
          } catch (_) {
            storedInOpfs = false;
          }
        }

        let persisted = storedInOpfs;
        if (this.db) {
          const ok = await this._idbPutRow({
            key,
            byteSize,
            lastAccessed: Date.now(),
            version: 1,
            storage: storedInOpfs ? 'opfs' : 'idb',
            blob: storedInOpfs ? null : arrayBuffer,
          });
          persisted = ok || storedInOpfs;
        }

        if (persisted) {
          if (this.db) {
            this.stats.bytesOnDisk = Math.max(0, this.stats.bytesOnDisk - prevSize + byteSize);
            if (!existing) this.stats.entryCount += 1;
          } else {
            this.stats.bytesOnDisk += byteSize;
            this.stats.entryCount += 1;
          }
          this.stats.writes += 1;
        }
        return persisted;
      });
    }

    async _enforceQuota(incomingIncrease, protectedKey) {
      if (!this.db || this.stats.bytesOnDisk + incomingIncrease <= this.maxBytes) return;
      const rows = await this._idbGetAllRows();
      rows.sort((a, b) => (a.lastAccessed || 0) - (b.lastAccessed || 0));
      for (const rec of rows) {
        if (this.stats.bytesOnDisk + incomingIncrease <= this.maxBytes) break;
        if (rec.key === protectedKey) continue;
        if (this.opfsDir) {
          try {
            await this.opfsDir.removeEntry(this._safeName(rec.key));
          } catch (_) {}
        }
        await this._idbDeleteRow(rec.key);
        this._memDelete(rec.key);
        this.stats.bytesOnDisk = Math.max(0, this.stats.bytesOnDisk - (rec.byteSize || 0));
        this.stats.entryCount = Math.max(0, this.stats.entryCount - 1);
        this.stats.evictions += 1;
      }
    }

    async deleteEntry(key) {
      return this._enqueueWrite(async () => {
        await this.initPromise;
        this._memDelete(key);
        const existing = this.db ? await this._idbGetRow(key, false) : null;
        if (this.opfsDir) {
          try {
            await this.opfsDir.removeEntry(this._safeName(key));
          } catch (_) {}
        }
        if (this.db) {
          await this._idbDeleteRow(key);
          if (existing) {
            this.stats.bytesOnDisk = Math.max(0, this.stats.bytesOnDisk - (existing.byteSize || 0));
            this.stats.entryCount = Math.max(0, this.stats.entryCount - 1);
          }
        }
      });
    }

    async _fetchArrayBufferWithMeta(url, cacheKey = 'v1:' + url) {
      const cached = await this.getArrayBuffer(cacheKey);
      if (cached) {
        return { buffer: cached, fromCache: true };
      }
      if (!this._fetchApi) {
        throw new Error('Fetch API unavailable for ' + url);
      }

      if (this.inflight.has(cacheKey)) {
        const buffer = await this.inflight.get(cacheKey);
        return { buffer, fromCache: false };
      }

      const promise = (async () => {
        const resp = await this._fetchApi(url);
        if (!resp || !resp.ok) {
          throw new Error(`HTTP ${resp ? resp.status : 'error'} fetching ${url}`);
        }
        const ab = await resp.arrayBuffer();
        this.stats.networkFetches += 1;
        this.putArrayBuffer(cacheKey, ab).catch(() => {});
        return ab;
      })();

      this.inflight.set(cacheKey, promise);
      try {
        const buffer = await promise;
        return { buffer, fromCache: false };
      } finally {
        this.inflight.delete(cacheKey);
      }
    }

    async fetchArrayBuffer(url, cacheKey = 'v1:' + url) {
      const res = await this._fetchArrayBufferWithMeta(url, cacheKey);
      return res.buffer;
    }

    async fetchJson(url, cacheKey = 'v1:' + url) {
      const { buffer, fromCache } = await this._fetchArrayBufferWithMeta(url, cacheKey);
      try {
        return JSON.parse(this._decoder.decode(new Uint8Array(buffer)));
      } catch (err) {
        if (!fromCache || !this._fetchApi) throw err;
        await this.deleteEntry(cacheKey);
        const resp = await this._fetchApi(url);
        if (!resp || !resp.ok) throw err;
        const fresh = await resp.arrayBuffer();
        this.stats.networkFetches += 1;
        const parsed = JSON.parse(this._decoder.decode(new Uint8Array(fresh)));
        this.putArrayBuffer(cacheKey, fresh).catch(() => {});
        return parsed;
      }
    }

    async fetchJsonNetworkFirst(url, cacheKey = 'v1:' + url) {
      await this.initPromise;
      if (this._fetchApi) {
        try {
          const resp = await this._fetchApi(url);
          if (resp && resp.ok) {
            const fresh = await resp.arrayBuffer();
            this.stats.networkFetches += 1;
            const parsed = JSON.parse(this._decoder.decode(new Uint8Array(fresh)));
            this.putArrayBuffer(cacheKey, fresh).catch(() => {});
            return parsed;
          }
        } catch (_) {}
      }
      const cached = await this.getArrayBuffer(cacheKey);
      if (cached) {
        return JSON.parse(this._decoder.decode(new Uint8Array(cached)));
      }
      throw new Error('Failed to fetch JSON (network & cache miss): ' + url);
    }

    async fetchImageBlobUrl(url, cacheKey = 'v1:' + url) {
      const { buffer, fromCache } = await this._fetchArrayBufferWithMeta(url, cacheKey);
      if (typeof Blob === 'undefined' || !root.URL || typeof root.URL.createObjectURL !== 'function') {
        return { blobUrl: url, revoke: () => {}, fromCache };
      }
      const blob = new Blob([buffer], { type: inferMimeType(url) });
      const blobUrl = root.URL.createObjectURL(blob);
      return {
        blobUrl,
        fromCache,
        revoke: () => {
          try {
            root.URL.revokeObjectURL(blobUrl);
          } catch (_) {}
        },
      };
    }

    async getCachedMesh(key) {
      const buf = await this.getArrayBuffer(key);
      if (!buf) return null;
      const decoded = decodeMeshBinary(buf);
      if (!decoded) return null;
      this.stats.meshHits += 1;
      return decoded;
    }

    async putCachedMesh(key, float32Array) {
      const encoded = encodeMeshBinary(float32Array);
      return this.putArrayBuffer(key, encoded).then((ok) => {
        if (ok || this.memHot.has(key)) {
          this.stats.meshWrites += 1;
        }
        return ok;
      });
    }

    async clear() {
      await this.initPromise;
      return this._enqueueWrite(async () => {
        this.memHot.clear();
        this.memBytes = 0;
        if (this.opfsDir && typeof this.opfsDir.values === 'function') {
          try {
            for await (const entry of this.opfsDir.values()) {
              try {
                await this.opfsDir.removeEntry(entry.name);
              } catch (_) {}
            }
          } catch (_) {}
        }
        if (this.db) {
          await new Promise((resolve) => {
            try {
              const tx = this.db.transaction('entries', 'readwrite');
              tx.objectStore('entries').clear();
              tx.oncomplete = () => resolve();
              tx.onerror = () => resolve();
            } catch (_) {
              resolve();
            }
          });
        }
        this.stats = {
          memHits: 0,
          opfsHits: 0,
          idbHits: 0,
          networkFetches: 0,
          meshHits: 0,
          meshWrites: 0,
          writes: 0,
          evictions: 0,
          bytesOnDisk: 0,
          entryCount: 0,
        };
      });
    }

    getStats() {
      let backend = 'Memory';
      if (this.opfsDir && this.db) backend = 'OPFS+IDB';
      else if (this.opfsDir) backend = 'OPFS';
      else if (this.db) backend = 'IDB';
      return {
        backend,
        ready: this.ready,
        memHits: this.stats.memHits,
        opfsHits: this.stats.opfsHits,
        idbHits: this.stats.idbHits,
        totalHits: this.stats.memHits + this.stats.opfsHits + this.stats.idbHits,
        networkFetches: this.stats.networkFetches,
        meshHits: this.stats.meshHits,
        meshWrites: this.stats.meshWrites,
        writes: this.stats.writes,
        evictions: this.stats.evictions,
        bytesOnDisk: this.stats.bytesOnDisk,
        maxBytes: this.maxBytes,
        entryCount: this.stats.entryCount,
      };
    }
  }

  NautilusClientCache.encodeMeshBinary = encodeMeshBinary;
  NautilusClientCache.decodeMeshBinary = decodeMeshBinary;
  NautilusClientCache.fnv1a64Bytes = fnv1a64Bytes;

  root.NautilusClientCache = NautilusClientCache;
  if (typeof window !== 'undefined' && typeof document !== 'undefined') {
    root.nautilusCache = new NautilusClientCache(128 * 1024 * 1024);
  }
  if (typeof module !== 'undefined') {
    module.exports = { NautilusClientCache, encodeMeshBinary, decodeMeshBinary, fnv1a64Bytes };
  }
})(globalThis);
