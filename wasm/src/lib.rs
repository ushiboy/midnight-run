#![deny(clippy::unwrap_used, clippy::expect_used)]

use wasm_bindgen::prelude::*;

pub mod anim;
pub mod assets;
pub mod backdrop;
pub mod course;
pub mod figure;
pub mod game;
pub mod hud;
pub mod input;
pub mod player;
pub mod render;
pub mod save;
pub mod sound;
pub mod world;

const SOUND_CUE_LEN: usize = 4;

#[wasm_bindgen]
pub struct GameHandle {
    game: game::Game,
}

#[wasm_bindgen]
impl GameHandle {
    #[wasm_bindgen(constructor)]
    pub fn new(save_json: Option<String>) -> GameHandle {
        console_error_panic_hook::set_once();
        GameHandle { game: game::Game::new(save_json.as_deref()) }
    }

    /// The JSON for the page to keep, once, after a stage is cleared in a
    /// new best time.
    #[wasm_bindgen(js_name = takeSave)]
    pub fn take_save(&mut self) -> Option<String> {
        self.game.take_save()
    }

    pub fn render(&mut self) {
        self.game.render();
    }

    /// Pointer to the 256x224 RGBA frame in wasm memory.
    pub fn frame_ptr(&self) -> *const u8 {
        self.game.rgba().as_ptr()
    }

    /// Sounds to play since the last call, as `sound_cue_len()` values each:
    /// kind, strength 0..1, pan -1..1, scale step (`Game::take_sounds`).
    pub fn take_sounds(&mut self) -> Vec<f32> {
        self.game.take_sounds().iter().flat_map(cue_values).collect()
    }

    /// Advance one frame with the given SNES joypad word.
    pub fn step(&mut self, buttons: u16) {
        self.game.step(buttons);
    }

    pub fn status(&self) -> Status {
        let p = &self.game.player;
        Status { vx: p.vx, vy: p.vy, drop_from_apex: p.drop_from_apex(), last_fall: p.last_fall, x: p.x, y: p.y, can_breakfall: p.braced() }
    }

    pub fn state_label(&self) -> String {
        self.game.player.state.label().to_string()
    }

    pub fn landing_label(&self) -> String {
        self.game.player.last_landing.label().to_string()
    }
}

#[wasm_bindgen]
#[derive(Clone, Copy)]
pub struct Status {
    #[wasm_bindgen(readonly)]
    pub vx: f32,
    #[wasm_bindgen(readonly)]
    pub vy: f32,
    #[wasm_bindgen(readonly, js_name = dropFromApex)]
    pub drop_from_apex: f32,
    #[wasm_bindgen(readonly, js_name = lastFall)]
    pub last_fall: f32,
    #[wasm_bindgen(readonly)]
    pub x: f32,
    #[wasm_bindgen(readonly)]
    pub y: f32,
    #[wasm_bindgen(readonly, js_name = canBreakfall)]
    pub can_breakfall: bool,
}

#[wasm_bindgen]
pub fn sound_cue_len() -> u32 {
    SOUND_CUE_LEN as u32
}

#[wasm_bindgen]
pub fn screen_width() -> u32 {
    render::SCREEN_W as u32
}

#[wasm_bindgen]
pub fn screen_height() -> u32 {
    render::SCREEN_H as u32
}

fn cue_values(c: &game::SoundCue) -> [f32; SOUND_CUE_LEN] {
    [c.kind as u8 as f32, c.strength, c.pan, c.scale_step as f32]
}
