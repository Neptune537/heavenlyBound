/* tslint:disable */
/* eslint-disable */
export function on_init(): void;
export function on_update(delta_seconds: number): void;
export function on_tactical_tick(delta_seconds: number): void;
export function on_combat_turn(round: number, turn_index: number): void;
export function on_input(event_code: number, arg0: number, arg1: number): number;
export function on_dispose(): void;
export function on_element_interact(caster_elem: number, tile_elem: number, x: number, y: number): number;
export function on_pathfind(start_x: number, start_y: number, target_x: number, target_y: number): number;
export function next_seq_nonce(seq: number): number;
export function compute_aoi_dist_sq(dx: number, dz: number): number;
export function fnv_mix(h: number, val: number): number;
export function on_skill_check(dc: number, advantage?: number, proficiency?: number): number;
