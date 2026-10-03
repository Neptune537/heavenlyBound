// src/input_marshaler.rs
//! Input Command Marshaling with Bitmasked Packets for Sub-Millisecond Latency.

use bytemuck::{Pod, Zeroable};

pub const INPUT_BUTTON_FORWARD: u32     = 1 << 0; // W
pub const INPUT_BUTTON_BACKWARD: u32    = 1 << 1; // S
pub const INPUT_BUTTON_LEFT: u32        = 1 << 2; // A
pub const INPUT_BUTTON_RIGHT: u32       = 1 << 3; // D
pub const INPUT_BUTTON_JUMP: u32        = 1 << 4; // Space
pub const INPUT_BUTTON_CROUCH: u32      = 1 << 5; // C
pub const INPUT_BUTTON_FIRE: u32        = 1 << 6; // Left Click
pub const INPUT_BUTTON_AIM: u32         = 1 << 7; // Right Click
pub const INPUT_BUTTON_PERSPECTIVE: u32 = 1 << 8; // V (Tether toggle)

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct BitmaskedInputPacket {
    pub timestamp_ms: u64,   // 8 bytes (offset 0)
    pub button_bitmask: u32, // 4 bytes (offset 8)
    pub mouse_delta_x: f32,  // 4 bytes (offset 12)
    pub mouse_delta_y: f32,  // 4 bytes (offset 16)
    pub analog_move_x: f32,  // 4 bytes (offset 20)
    pub analog_move_y: f32,  // 4 bytes (offset 24)
    pub _pad: u32,           // 4 bytes (offset 28) -> total 32 bytes (aligned)
}

impl BitmaskedInputPacket {
    #[inline(always)]
    pub fn is_pressed(&self, button_mask: u32) -> bool {
        (self.button_bitmask & button_mask) != 0
    }

    #[inline(always)]
    pub fn set_pressed(&mut self, button_mask: u32, pressed: bool) {
        if pressed {
            self.button_bitmask |= button_mask;
        } else {
            self.button_bitmask &= !button_mask;
        }
    }
}
