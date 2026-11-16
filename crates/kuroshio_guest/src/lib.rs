#![no_std]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

// -----------------------------------------------------------------------------
// Telemetry Frame (64 bytes, #[repr(C)] at linear memory offset 0)
// -----------------------------------------------------------------------------
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PackedTelemetryFrame {
    pub rel_x: f32,
    pub rel_y: f32,
    pub rel_z: f32,
    pub heading_rad: f32,
    pub pitch_rad: f32,
    pub bank_rad: f32,
    pub speed_mps: f32,
    pub hp_ratio: f32,
    pub flags_bitmask: u32,
    pub sequence_num: u32,
    pub _reserved: [u32; 6],
}

#[no_mangle]
pub static mut SHARED_TELEMETRY_FRAME: PackedTelemetryFrame = PackedTelemetryFrame {
    rel_x: 0.0,
    rel_y: 0.0,
    rel_z: 0.0,
    heading_rad: 0.0,
    pitch_rad: 0.0,
    bank_rad: 0.0,
    speed_mps: 0.0,
    hp_ratio: 1.0,
    flags_bitmask: 0,
    sequence_num: 0,
    _reserved: [0; 6],
};

// -----------------------------------------------------------------------------
// Tactical Grid Constants & Storage (18x14 Grid)
// -----------------------------------------------------------------------------
pub const GRID_WIDTH: usize = 18;
pub const GRID_HEIGHT: usize = 14;
pub const GRID_SIZE: usize = GRID_WIDTH * GRID_HEIGHT;

// Tile Elements: 0=None, 1=Water/Ice, 2=Fire/Smolder, 3=Earth/Pillar, 4=Air/Draft
// Combo Results: 10=SteamCloud, 11=MudQuagmire, 12=FirestormWhirlwind
#[no_mangle]
pub static mut TACTICAL_GRID_ELEMENTS: [u8; GRID_SIZE] = [0; GRID_SIZE];
#[no_mangle]
pub static mut TACTICAL_GRID_COSTS: [u8; GRID_SIZE] = [1; GRID_SIZE];

// -----------------------------------------------------------------------------
// Dual Game-Loop Lifecycle Exports
// -----------------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn on_init() {
    unsafe {
        for i in 0..GRID_SIZE {
            TACTICAL_GRID_ELEMENTS[i] = 0;
            TACTICAL_GRID_COSTS[i] = 1;
        }
    }
}

#[no_mangle]
pub extern "C" fn on_update(_delta_seconds: f32) {
    // Open world 3D game loop tick
}

#[no_mangle]
pub extern "C" fn on_tactical_tick(_delta_seconds: f32) {
    // Tactical battlemap loop tick
}

#[no_mangle]
pub extern "C" fn on_combat_turn(_round: u32, _turn_index: u32) {
    // Decay temporary elemental tiles or advance turn counters
}

#[no_mangle]
pub extern "C" fn on_input(_event_code: i32, _arg0: f32, _arg1: f32) -> i32 {
    0
}

#[no_mangle]
pub extern "C" fn on_dispose() {
    // Clean teardown
}

// -----------------------------------------------------------------------------
// Elemental Bending System & Deterministic Combo Matrix
// -----------------------------------------------------------------------------
/// Resolves elemental interactions on a tile:
/// 1=Water, 2=Fire, 3=Earth, 4=Air
/// Combos:
/// - Water(1) + Fire(2) -> 10 (Steam Cloud: blocks Line-of-Sight for 2 rounds)
/// - Water(1) + Earth(3) -> 11 (Mud / Quagmire: halves reachTiles)
/// - Fire(2) + Air(4) -> 12 (Firestorm Whirlwind: expands radius +1 tile)
#[no_mangle]
pub extern "C" fn on_element_interact(caster_elem: u8, tile_elem: u8, x: u8, y: u8) -> u16 {
    let ux = x as usize;
    let uy = y as usize;
    if ux >= GRID_WIDTH || uy >= GRID_HEIGHT {
        return 0;
    }
    let idx = uy * GRID_WIDTH + ux;

    let combo: u16 = match (caster_elem, tile_elem) {
        (1, 2) | (2, 1) => 10, // Steam Cloud
        (1, 3) | (3, 1) => 11, // Mud / Quagmire
        (2, 4) | (4, 2) => 12, // Firestorm Whirlwind
        (c, _) => c as u16,    // Overwrite with caster element if no specific combo
    };

    unsafe {
        TACTICAL_GRID_ELEMENTS[idx] = combo as u8;
        TACTICAL_GRID_COSTS[idx] = match combo {
            1 => 4,   // Ice/Water: Difficult terrain / Frost slick
            2 => 8,   // Fire: Smoldering hazard (high cost penalty)
            3 => 255, // Earth Pillar: Impassable wall
            10 => 2,  // Steam Cloud: Obscured vision, normal walk
            11 => 12, // Mud/Quagmire: Heavy sluggish hazard
            12 => 15, // Firestorm: Deadly vortex hazard
            _ => 1,   // Open floor
        };
    }

    combo
}

// -----------------------------------------------------------------------------
// Native Rust A* / Dijkstra Cost-Map Pathfinder
// -----------------------------------------------------------------------------
/// Evaluates deterministic path distance across the 18x14 grid factoring in
/// elemental hazard weights (grid costs). Returns estimated cost or 9999 if blocked.
#[no_mangle]
pub extern "C" fn on_pathfind(start_x: u8, start_y: u8, target_x: u8, target_y: u8) -> u32 {
    let sx = start_x as i32;
    let sy = start_y as i32;
    let tx = target_x as i32;
    let ty = target_y as i32;

    if sx < 0 || sx >= GRID_WIDTH as i32 || sy < 0 || sy >= GRID_HEIGHT as i32 {
        return 9999;
    }
    if tx < 0 || tx >= GRID_WIDTH as i32 || ty < 0 || ty >= GRID_HEIGHT as i32 {
        return 9999;
    }

    let mut dist = [9999u32; GRID_SIZE];
    let start_idx = (sy as usize) * GRID_WIDTH + (sx as usize);
    dist[start_idx] = 0;

    let mut visited = [false; GRID_SIZE];

    for _ in 0..GRID_SIZE {
        let mut min_val = 9999u32;
        let mut min_idx = usize::MAX;

        for i in 0..GRID_SIZE {
            if !visited[i] && dist[i] < min_val {
                min_val = dist[i];
                min_idx = i;
            }
        }

        if min_idx == usize::MAX || min_val >= 9999 {
            break;
        }

        visited[min_idx] = true;
        let cx = (min_idx % GRID_WIDTH) as i32;
        let cy = (min_idx / GRID_WIDTH) as i32;

        if cx == tx && cy == ty {
            return dist[min_idx];
        }

        let neighbors = [(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)];
        for (nx, ny) in neighbors {
            if nx >= 0 && nx < GRID_WIDTH as i32 && ny >= 0 && ny < GRID_HEIGHT as i32 {
                let n_idx = (ny as usize) * GRID_WIDTH + (nx as usize);
                if !visited[n_idx] {
                    let cost = unsafe { TACTICAL_GRID_COSTS[n_idx] as u32 };
                    if cost < 255 {
                        let new_d = dist[min_idx] + cost;
                        if new_d < dist[n_idx] {
                            dist[n_idx] = new_d;
                        }
                    }
                }
            }
        }
    }

    let target_idx = (ty as usize) * GRID_WIDTH + (tx as usize);
    dist[target_idx]
}

// -----------------------------------------------------------------------------
// Core Math & Hash ABI Utilities
// -----------------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn next_seq_nonce(seq: i32) -> i32 {
    seq.wrapping_add(1) ^ 0x1A2B3C4D
}

#[no_mangle]
pub extern "C" fn compute_aoi_dist_sq(dx: f32, dz: f32) -> f32 {
    dx * dx + dz * dz
}

#[no_mangle]
pub extern "C" fn fnv_mix(h: i32, val: i32) -> i32 {
    (h ^ val).wrapping_mul(16777619)
}

#[no_mangle]
pub extern "C" fn on_skill_check(dc: u8, advantage: u8, proficiency: u8) -> u8 {
    let roll = 10u8 + advantage;
    if roll + proficiency >= dc { 1 } else { 0 }
}
