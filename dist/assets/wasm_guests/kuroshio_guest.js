// ES module glue for kuroshio_guest
let wasm;

export function setWasm(val) {
    wasm = val;
}

export function on_init() {
    wasm.on_init();
}

export function on_update(delta_seconds) {
    wasm.on_update(delta_seconds);
}

export function on_tactical_tick(delta_seconds) {
    wasm.on_tactical_tick(delta_seconds);
}

export function on_combat_turn(round, turn_index) {
    wasm.on_combat_turn(round, turn_index);
}

export function on_input(event_code, arg0, arg1) {
    return wasm.on_input(event_code, arg0, arg1);
}

export function on_dispose() {
    wasm.on_dispose();
}

export function on_element_interact(caster_elem, tile_elem, x, y) {
    return wasm.on_element_interact(caster_elem, tile_elem, x, y);
}

export function on_pathfind(start_x, start_y, target_x, target_y) {
    return wasm.on_pathfind(start_x, start_y, target_x, target_y);
}

export function next_seq_nonce(seq) {
    return wasm.next_seq_nonce(seq);
}

export function compute_aoi_dist_sq(dx, dz) {
    return wasm.compute_aoi_dist_sq(dx, dz);
}

export function fnv_mix(h, val) {
    return wasm.fnv_mix(h, val);
}

export function on_skill_check(dc, advantage, proficiency) {
    return wasm.on_skill_check(dc, advantage, proficiency);
}
