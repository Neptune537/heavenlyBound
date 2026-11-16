/**
 * Lumeria Guest WASM Host Loader & Runtime Driver (Dual Game-Loop Edition)
 * =======================================================================
 * Supports auto-discovery of dropped guest modules:
 * - Reads app.manifest.json or scans dropped module entries
 * - 64-byte #[repr(C)] PackedTelemetryFrame written at linear memory byte 0 before on_update:
 *   - f32[0..7] (bytes 0..31): [rel_x, rel_y, rel_z, heading_rad, pitch_rad, bank_rad, speed_mps, hp_ratio]
 *   - u32[8..9] (bytes 32..39): [flags_bitmask, sequence_num] (bit 0 = flight mode, bit 1 = VTOL active)
 * - Guest Exports automatically wired into both loops:
 *   - on_init() — called once when viewport mounts
 *   - on_update(delta_seconds: f32) (or tick) — called per frame in Open World 3D loop
 *   - on_tactical_tick(delta_seconds: f32) — called per frame in Tactical Battlemap loop (falls back to on_update)
 *   - on_combat_turn(round: u32, turn_index: u32) — called when turns advance in Tactical Battlemap combat
 *   - on_input(event_code: i32, arg0: f32, arg1: f32) — optional event dispatch
 *   - on_dispose() — called on unmount
 *   - ABI math/hash utilities: next_seq_nonce, compute_aoi_dist_sq, fnv_mix, on_skill_check
 */

class LumeriaGuestHost {
  constructor(manifestPath = 'assets/wasm_guests/app.manifest.json') {
    this.manifestPath = manifestPath;
    this.manifest = null;
    this.instance = null;
    this.memory = null;
    this.isLoaded = false;
    this.sequenceNum = 0;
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
        console.warn(`[LumeriaHost] Guest WASM binary not yet present at ${this.manifest.wasmEntry}. Ready for drop-in.`);
        return false;
      }
      const wasmBytes = await wasmRes.arrayBuffer();

      const importObject = {
        env: {
          abort: () => console.error('[LumeriaGuest] Abort invoked'),
          sinf: Math.sin,
          cosf: Math.cos,
          sqrtf: Math.sqrt,
          log_str: (ptr, len) => {
            if (!this.memory) return;
            const bytes = new Uint8Array(this.memory.buffer, ptr, len);
            console.log('[LumeriaGuestLog]', new TextDecoder().decode(bytes));
          }
        }
      };

      const { instance } = await WebAssembly.instantiate(wasmBytes, importObject);
      this.instance = instance;
      this.memory = instance.exports.memory || null;
      this.isLoaded = true;
      console.log(`[LumeriaHost] Successfully initialized guest WASM: ${this.manifest.name} (v${this.manifest.version})`);

      // Invoke on_init if exported
      if (typeof this.instance.exports.on_init === 'function') {
        try {
          this.instance.exports.on_init();
        } catch (e) {
          console.error('[LumeriaHost] on_init error:', e);
        }
      }
      return true;
    } catch (err) {
      console.warn('[LumeriaHost] Guest load error or awaiting drop-in:', err.message);
      return false;
    }
  }

  /**
   * Writes the 64-byte PackedTelemetryFrame into linear memory byte 0
   */
  writeTelemetryFrame(frame = {}) {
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

    let flags = frame.flags_bitmask || 0;
    if (frame.is_flight_mode) flags |= 1;
    if (frame.is_vtol_active) flags |= 2;

    this.sequenceNum++;
    u32View[0] = flags;
    u32View[1] = frame.sequence_num !== undefined ? frame.sequence_num : this.sequenceNum;
  }

  /**
   * Open World 3D Loop update
   */
  onUpdate(deltaSeconds, telemetry = {}) {
    if (!this.isLoaded || !this.instance) return;
    this.writeTelemetryFrame(telemetry);

    if (typeof this.instance.exports.on_update === 'function') {
      try { this.instance.exports.on_update(deltaSeconds); } catch (e) { console.error('[LumeriaHost] on_update error:', e); }
    } else if (typeof this.instance.exports.tick === 'function') {
      try { this.instance.exports.tick(deltaSeconds); } catch (e) { console.error('[LumeriaHost] tick error:', e); }
    }
  }

  /**
   * Tactical Battlemap Loop update
   */
  onTacticalTick(deltaSeconds, telemetry = {}) {
    if (!this.isLoaded || !this.instance) return;
    this.writeTelemetryFrame(telemetry);

    if (typeof this.instance.exports.on_tactical_tick === 'function') {
      try { this.instance.exports.on_tactical_tick(deltaSeconds); } catch (e) { console.error('[LumeriaHost] on_tactical_tick error:', e); }
    } else {
      this.onUpdate(deltaSeconds, telemetry);
    }
  }

  /**
   * Tactical Turn Advance
   */
  onCombatTurn(round, turnIndex) {
    if (!this.isLoaded || !this.instance) return;
    if (typeof this.instance.exports.on_combat_turn === 'function') {
      try { this.instance.exports.on_combat_turn(round, turnIndex); } catch (e) { console.error('[LumeriaHost] on_combat_turn error:', e); }
    }
  }

  /**
   * Event Dispatch
   */
  onInput(eventCode, arg0 = 0.0, arg1 = 0.0) {
    if (!this.isLoaded || !this.instance) return;
    if (typeof this.instance.exports.on_input === 'function') {
      try { return this.instance.exports.on_input(eventCode, arg0, arg1); } catch (e) { console.error('[LumeriaHost] on_input error:', e); }
    }
    return 0;
  }

  /**
   * Unmount / Teardown
   */
  onDispose() {
    if (!this.isLoaded || !this.instance) return;
    if (typeof this.instance.exports.on_dispose === 'function') {
      try { this.instance.exports.on_dispose(); } catch (e) { console.error('[LumeriaHost] on_dispose error:', e); }
    }
  }

  /**
   * Evaluates elemental combo interaction at (x, y)
   */
  onElementInteract(casterElem, tileElem, x, y) {
    if (this.instance?.exports.on_element_interact) {
      return this.instance.exports.on_element_interact(casterElem, tileElem, x, y);
    }
    return casterElem;
  }

  /**
   * Native A* / Dijkstra pathfinding over tactical grid
   */
  onPathfind(startX, startY, targetX, targetY) {
    if (this.instance?.exports.on_pathfind) {
      return this.instance.exports.on_pathfind(startX, startY, targetX, targetY);
    }
    const dx = Math.abs(targetX - startX);
    const dy = Math.abs(targetY - startY);
    return dx + dy;
  }

  /**
   * ABI Utility: next_seq_nonce(i32) -> i32
   */
  nextSeqNonce(seq) {
    if (!this.instance?.exports.next_seq_nonce) return seq + 1;
    return this.instance.exports.next_seq_nonce(seq);
  }

  /**
   * ABI Utility: compute_aoi_dist_sq(f32, f32) -> f32
   */
  computeAoiDistSq(dx, dz) {
    if (!this.instance?.exports.compute_aoi_dist_sq) return dx * dx + dz * dz;
    return this.instance.exports.compute_aoi_dist_sq(dx, dz);
  }

  /**
   * ABI Utility: fnv_mix(i32, i32) -> i32
   */
  fnvMix(h, val) {
    if (!this.instance?.exports.fnv_mix) return (h ^ val) * 16777619;
    return this.instance.exports.fnv_mix(h, val);
  }

  /**
   * ABI Utility: on_skill_check(u8, u8, u8) -> u8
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
window.lumeriaGuest = new LumeriaGuestHost();
document.addEventListener('DOMContentLoaded', () => {
  window.lumeriaGuest.load().catch(err => console.warn('[LumeriaGuest] Initial load notice:', err));
});
