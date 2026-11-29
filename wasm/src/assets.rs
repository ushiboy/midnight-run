include!(concat!(env!("OUT_DIR"), "/assets.rs"));

pub struct Image {
    pub w: usize,
    pub h: usize,
    pub palette: &'static [[u8; 3]],
    packed: &'static [u8],
}

impl Image {
    /// One palette index a pixel, row by row.
    pub fn unpack(&self) -> Vec<u8> {
        unpack_packbits(self.packed, self.w * self.h)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub anchor: (i32, i32),
}

pub struct SkyLayer {
    pub image: Image,
    pub parallax: f32,
    pub screen_top: i32,
    pub beacons: &'static [Beacon],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beacon {
    pub x: i32,
    pub y: i32,
    pub phase_frames: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StarSize {
    Dim,
    Mid,
    Bright,
}

impl StarSize {
    pub fn dimmer(self) -> StarSize {
        match self {
            StarSize::Bright => StarSize::Mid,
            StarSize::Mid | StarSize::Dim => StarSize::Dim,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Star {
    pub x: i32,
    pub y: i32,
    pub size: StarSize,
    pub twinkle_phase: Option<u32>,
}

fn unpack_packbits(data: &[u8], n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    while i < data.len() {
        let c = data[i] as usize;
        if c < 128 {
            out.extend_from_slice(&data[i + 1..i + 2 + c]);
            i += 2 + c;
        } else {
            out.extend(std::iter::repeat_n(data[i + 1], 257 - c));
            i += 2;
        }
    }
    out.resize(n, 0);
    out
}
