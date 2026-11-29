//! SNES joypad bit layout (16-bit auto-read), shared with the page
//! (`src/game/input.ts`).

use wasm_bindgen::prelude::*;

pub mod button {
    use super::JoypadButton;

    pub const B: u16 = JoypadButton::B as u16;
    pub const Y: u16 = JoypadButton::Y as u16;
    pub const SELECT: u16 = JoypadButton::Select as u16;
    pub const START: u16 = JoypadButton::Start as u16;
    pub const UP: u16 = JoypadButton::Up as u16;
    pub const DOWN: u16 = JoypadButton::Down as u16;
    pub const LEFT: u16 = JoypadButton::Left as u16;
    pub const RIGHT: u16 = JoypadButton::Right as u16;
    pub const A: u16 = JoypadButton::A as u16;
    pub const X: u16 = JoypadButton::X as u16;
    pub const L: u16 = JoypadButton::L as u16;
    pub const R: u16 = JoypadButton::R as u16;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub held: u16,
    pub pressed: u16,
}

impl Input {
    pub fn new(now: u16, prev: u16) -> Self {
        Input { held: now, pressed: now & !prev }
    }

    pub fn pressed(&self, b: u16) -> bool {
        self.pressed & b != 0
    }

    /// -1 (left), 0 or 1 (right); both at once cancel out.
    pub fn dir_x(&self) -> f32 {
        (self.held(button::RIGHT) as i32 - self.held(button::LEFT) as i32) as f32
    }

    pub fn held(&self, b: u16) -> bool {
        self.held & b != 0
    }
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoypadButton {
    B = 0x8000,
    Y = 0x4000,
    Select = 0x2000,
    Start = 0x1000,
    Up = 0x0800,
    Down = 0x0400,
    Left = 0x0200,
    Right = 0x0100,
    A = 0x0080,
    X = 0x0040,
    L = 0x0020,
    R = 0x0010,
}
