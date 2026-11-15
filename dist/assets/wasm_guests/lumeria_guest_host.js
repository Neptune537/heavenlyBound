/**
 * Lumeria Guest WASM Host Loader & Runtime Driver
 * ===============================================
 * Conforms to Kuroshio Guest ABI specifications:
 * - Shared PackedTelemetryFrame at linear memory byte 0 (64 bytes, #[repr(C)])
 *   - rel_x, rel_y, rel_z, heading_rad, pitch_rad, bank_rad, speed_mps, hp_ratio (Float32[0..7])
 *   - flags_bitmask, sequence_num (Uint32[8..9])
 * - ABI Exports:
 *   - memory: WebAssembly.Memory
 *   - next_seq_nonce(i32) -> i32
 *   - compute_aoi_dist_sq(f32, f32) -> f32
 *   - fnv_mix(i32, i32) -> i32
 *   - on_skill_check(dc: u8, advantage: u8, proficiency: u8) -> u8 (optional)
 */

class LumeriaGuestHost {
  constructor(manifestPath = 'assets/wasm_guests/app.manifest.json') {
    this.manifestPath = manifestPath;
    this.manifest = null;
    this.instance = null;
    this.memory = null;
    this.isLoaded = false;
  }

  async load() {
    try {
      const manifestRes = await fetch(this.manifestPath);
      if (!manifestRes.ok) {
        console.warn(`[LumeriaHost] Manifest not found at ${this.manifestPath}.`);
        return false;
      }
      this.manifest = await manifestRes.json();

      const wasmRes = await fetch(this.manifest.wasmEntry);
      if (!wasmRes.ok) {
        console.warn(`[LumeriaHost] Guest WASM binary not yet present at ${this.manifest.wasmEntry}.`);
        return false;
      }
      const wasmBytes = await wasmRes.arrayBuffer();

      const importObject = {
        env: {
          abort: () => console.error('[LumeriaGuest] Abort invoked'),
        }
      };

      const { instance } = await WebAssembly.instantiate(wasmBytes, importObject);
      this.instance = instance;
      this.memory = instance.exports.memory || new WebAssembly.Memory({ initial: 2, maximum: 10 });
      this.isLoaded = true;
      console.log(`[LumeriaHost] Successfully initialized guest WASM: ${this.manifest.name} (v${this.manifest.version})`);
      return true;
    } catch (err) {
      console.warn('[LumeriaHost] Guest load error or awaiting drop-in:', err.message);
      return false;
    }
  }

  /**
   * Writes the 64-byte PackedTelemetryFrame into linear memory byte 0
   */
  writeTelemetryFrame(frame) {
    if (!this.memory) return;
    const buf = this.memory.buffer;
    const f32View = new Float32Array(buf, 0, 8);
    const u32View = new Uint32Array(buf, 32, 2);

    f32View[0] = frame.rel_x || 0.0;
    f32View[1] = frame.rel_y || 0.0;
    f32View[2] = frame.rel_z || 0.0;
    f32View[3] = frame.heading_rad || 0.0;
    f32View[4] = frame.pitch_rad || 0.0;
    f32View[5] = frame.bank_rad || 0.0;
    f32View[6] = frame.speed_mps || 0.0;
    f32View[7] = frame.hp_ratio !== undefined ? frame.hp_ratio : 1.0;

    u32View[0] = frame.flags_bitmask || 0;
    u32View[1] = frame.sequence_num || 0;
  }

  /**
   * Calls guest next_seq_nonce(i32) -> i32
   */
  nextSeqNonce(seq) {
    if (!this.instance?.exports.next_seq_nonce) return seq + 1;
    return this.instance.exports.next_seq_nonce(seq);
  }

  /**
   * Calls guest compute_aoi_dist_sq(f32, f32) -> f32
   */
  computeAoiDistSq(dx, dz) {
    if (!this.instance?.exports.compute_aoi_dist_sq) return dx * dx + dz * dz;
    return this.instance.exports.compute_aoi_dist_sq(dx, dz);
  }

  /**
   * Calls guest fnv_mix(i32, i32) -> i32
   */
  fnvMix(h, val) {
    if (!this.instance?.exports.fnv_mix) return (h ^ val) * 16777619;
    return this.instance.exports.fnv_mix(h, val);
  }

  /**
   * Calls optional on_skill_check(u8, u8, u8) -> u8
   */
  onSkillCheck(dc, advantage = 0, proficiency = 0) {
    if (this.instance?.exports.on_skill_check) {
      return this.instance.exports.on_skill_check(dc, advantage, proficiency);
    }
    const roll = Math.floor(Math.random() * 20) + 1;
    return (roll + proficiency) >= dc ? 1 : 0;
  }
}

window.LumeriaGuestHost = LumeriaGuestHost;
