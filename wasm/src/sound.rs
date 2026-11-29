use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sound {
    Step = 1,
    Jump = 2,
    Land = 3,
    LandHeavy = 4,
    Roll = 5,
    Skid = 6,
    Thud = 7,
    Grab = 8,
    Clang = 9,
    Scrape = 10,
    Whoosh = 11,
    Count = 12,
    Go = 13,
    Start = 14,
    Flow = 15,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundEvent {
    pub kind: Sound,
    /// How hard (0..=1).
    pub strength: f32,
}
