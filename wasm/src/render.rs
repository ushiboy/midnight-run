use crate::anim::raster::{CANVAS_H, CANVAS_W, Frame};
use crate::assets;
use crate::world::LeftRight;
use std::ops::Range;

pub const SCREEN_W: usize = 256;
pub const SCREEN_H: usize = 224;

/// The runner's sprite palette (index 0 is transparent).
pub const PLAYER_PAL: [Rgb; 16] = [
    to_snes15(0, 0, 0),
    to_snes15(12, 10, 26),
    to_snes15(132, 78, 60),
    to_snes15(196, 128, 96),
    to_snes15(236, 176, 138),
    to_snes15(26, 20, 40),
    to_snes15(58, 44, 74),
    to_snes15(38, 38, 60),
    to_snes15(66, 66, 94),
    to_snes15(104, 106, 140),
    to_snes15(24, 32, 64),
    to_snes15(42, 58, 104),
    to_snes15(70, 90, 148),
    to_snes15(96, 52, 168),
    to_snes15(162, 116, 236),
    to_snes15(232, 232, 244),
];

pub const GHOST_PAL: [Rgb; 16] = tinted(PLAYER_PAL, to_snes15(110, 140, 220));

pub const AURA: Rgb = to_snes15(176, 208, 255);
pub const SPEED_LINE: Rgb = to_snes15(92, 126, 214);

pub const SKY: Rgb = to_snes15(10, 14, 40);
pub const BLOCK: Rgb = to_snes15(44, 54, 104);
pub const BLOCK_TOP: Rgb = to_snes15(116, 132, 206);
pub const BLOCK_EDGE: Rgb = to_snes15(22, 28, 60);
pub const BLOCK_TOP_HIGH: Rgb = to_snes15(228, 238, 255);
pub const BLOCK_TOP_NO_JUMP: Rgb = to_snes15(190, 214, 255);

const HIGH_EDGE_SPAN: i32 = 24;
pub const PIPE: [Rgb; 3] = [to_snes15(28, 34, 78), to_snes15(62, 74, 150), to_snes15(130, 144, 224)];
pub const PIPE_FAR: [Rgb; 3] = [to_snes15(20, 24, 58), to_snes15(44, 52, 110), to_snes15(90, 102, 170)];
pub const PIPE_HOLE: Rgb = to_snes15(8, 8, 20);

pub const BLOCK_TILE_SIZE: i32 = 32;
pub const BLOCK_SLICE_INSET: i32 = 8;

pub struct Screen {
    pub rgba: Vec<u8>,
}

impl Screen {
    pub fn new() -> Screen {
        Screen { rgba: vec![255; SCREEN_W * SCREEN_H * 4] }
    }

    pub fn clear(&mut self, c: Rgb) {
        for px in self.rgba.as_chunks_mut::<4>().0 {
            px[..3].copy_from_slice(&c);
        }
    }

    pub fn darken_to_third(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (xs, ys) = visible(x, y, w, h);
        for yy in ys {
            for xx in xs.clone() {
                for c in self.rgb_mut(xx, yy) {
                    *c /= 3;
                }
            }
        }
    }

    pub fn block(&mut self, x: i32, y: i32, w: i32, h: i32, warn: LeftRight<EdgeDrop>) {
        let (t, b, e) = (tiles(), assets::BLOCK, assets::BLOCK_EDGE as i32);
        let (xs, ys) = visible(x, y, w, h);
        for sy in ys {
            let ty = nine_slice_index(sy - y, h, b.h as i32, e) as usize + b.y;
            for sx in xs.clone() {
                let tx = nine_slice_index(sx - x, w, b.w as i32, e) as usize + b.x;
                let c = t[ty * assets::TILES.w + tx];
                if c != 0 {
                    self.put(sx, sy, assets::TILES.palette[c as usize]);
                }
            }
        }
        self.edge_marks(x, y, w, warn);
    }

    pub fn block_shape(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (xs, ys) = visible(x, y, w, h);
        for sy in ys {
            let ty = nine_slice_index(sy - y, h, BLOCK_TILE_SIZE, BLOCK_SLICE_INSET);
            for sx in xs.clone() {
                self.put(sx, sy, block_tile(nine_slice_index(sx - x, w, BLOCK_TILE_SIZE, BLOCK_SLICE_INSET), ty));
            }
        }
    }

    pub fn pit(&mut self, x: i32, floor_y: i32, w: i32) {
        let depth = SCREEN_H as i32 - floor_y;
        let (xs, ys) = visible(x, floor_y, w, depth);
        for yy in ys {
            let light = 1.0 - 0.75 * (yy - floor_y) as f32 / depth as f32;
            for xx in xs.clone() {
                let threshold = if (xx + yy) % 2 == 0 { 0.25 } else { 0.75 };
                let steps = (light * 4.0).floor() + if (light * 4.0).fract() > threshold { 1.0 } else { 0.0 };
                for c in self.rgb_mut(xx, yy) {
                    *c = (*c as f32 * steps / 4.0) as u8;
                }
            }
        }
    }

    pub fn pipe(&mut self, cx: i32, y: i32, depth: Depth) {
        let front = depth == Depth::InFrontOfRunner;
        let (t, p) = (tiles(), if front { assets::PIPE_FRONT } else { assets::PIPE_BACK });
        let (x0, y0) = (cx - p.anchor.0, y - p.anchor.1);
        let from = if front { y0 } else { 0 };
        for sy in from.max(0)..(y0 + p.h as i32).min(SCREEN_H as i32) {
            let ty = p.y + (sy - y0).max(0) as usize;
            for i in 0..p.w as i32 {
                let c = t[ty * assets::TILES.w + p.x + i as usize];
                if c != 0 {
                    self.put(x0 + i, sy, assets::TILES.palette[c as usize]);
                }
            }
        }
    }

    pub fn pipe_shape(&mut self, cx: i32, y: i32, depth: Depth) {
        const R_DOWN: f32 = 2.5;
        const R_END: f32 = 4.0;
        const R_HOLE: f32 = 2.4;
        let (fx, fy) = (cx as f32 + 0.5, y as f32 + 0.5);
        let bend = fy - 4.0;
        if depth == Depth::BehindRunner {
            self.rect(cx - 2, 0, 5, bend as i32, PIPE_FAR[0]);
            self.rect(cx - 1, 0, 3, bend as i32, PIPE_FAR[1]);
            self.rect(cx, 0, 1, bend as i32 - 1, PIPE_FAR[2]);
            self.disc(fx, bend, R_DOWN + 0.8, |dx, dy| if dx + dy < -1.0 { PIPE_FAR[2] } else { PIPE_FAR[1] }, PIPE_FAR[0]);
            return;
        }
        for i in 0..=8 {
            let t = i as f32 / 8.0;
            let r = R_DOWN + 0.8 + (R_END - R_DOWN - 0.8) * t;
            let cy = bend + (fy - bend) * t;
            self.disc(fx, cy, r, |dx, _| if dx < -0.4 * r { PIPE[2] } else { PIPE[1] }, PIPE[0]);
        }
        let (x0, y0) = ((fx - R_END - 1.0) as i32, (fy - R_END - 1.0) as i32);
        for py in y0..=(fy + R_END + 1.0) as i32 {
            for px in x0..=(fx + R_END + 1.0) as i32 {
                let (dx, dy) = (px as f32 + 0.5 - fx, py as f32 + 0.5 - fy);
                let d = dx.hypot(dy);
                let c = if d > R_END {
                    continue;
                } else if d > R_END - 0.9 {
                    PIPE[0]
                } else if d > R_HOLE {
                    if dx + dy < -1.5 { PIPE[2] } else { PIPE[1] }
                } else if d > R_HOLE - 0.9 && dy > 0.5 {
                    PIPE_FAR[1]
                } else {
                    PIPE_HOLE
                };
                self.put(px, py, c);
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        let (xs, ys) = visible(x, y, w, h);
        for yy in ys {
            for xx in xs.clone() {
                self.rgb_mut(xx, yy).copy_from_slice(&c);
            }
        }
    }

    /// A sprite's outline lit up: every pixel touching its shape (corners
    /// too), solid while `strength` (1 → 0) is high, then every other one,
    /// then a scattered few as it fades; `tick` makes the last of it
    /// shimmer.
    pub fn aura(&mut self, at: Placed, c: Rgb, strength: f32, tick: i32) {
        let f = at.frame;
        let (x0, x1, y0, y1) = (f.drawn_x.start, f.drawn_x.end, f.drawn_y.start, f.drawn_y.end);
        for cy in y0 as i32 - 1..=y1 as i32 {
            for cx in x0 as i32 - 1..=x1 as i32 {
                if at.solid(cx, cy) || !(-1..=1).any(|dy| (-1..=1).any(|dx| at.solid(cx + dx, cy + dy))) {
                    continue;
                }
                let (sx, sy) = at.on_screen(cx, cy);
                let checker = (sx + sy + tick / 2).rem_euclid(2) == 0;
                let shimmer = (sx * 3 + (sy + tick / 2) * 5).rem_euclid(7);
                if strength > 0.6 || checker && (strength > 0.3 || shimmer < 3) {
                    self.put(sx, sy, c);
                }
            }
        }
    }

    /// Speed lines streaming off behind a sprite: short dashes flowing back
    /// from its shape (behind whichever way it faces), thinning with the
    /// distance, and none higher than the shoulders, leaving the head
    /// clear. `density` (0..1) is how many; `tick` makes them flow.
    pub fn speed_lines(&mut self, at: Placed, c: Rgb, density: f32, tick: i32) {
        const GAP: i32 = 2;
        const REACH: i32 = 14;
        const SHOULDERS_BELOW_TOP: i32 = 9;
        let top = at.frame.drawn_y.start as i32 + SHOULDERS_BELOW_TOP;
        self.around(at, 3, 1, REACH, |s, d, (cx, cy), (sx, sy)| {
            if d < GAP || cy < top {
                return;
            }
            let far = 1.0 - (d - GAP) as f32 / (REACH - GAP + 1) as f32;
            if (cy * 5 + ((cx + tick * 2) / 3) * 7).rem_euclid(9) < (density * far * 6.0).round() as i32 {
                s.put(sx, sy, c);
            }
        });
    }

    pub fn sprite(&mut self, at: Placed, pal: &[Rgb; 16]) {
        self.paint(at, |_, c| pal[c as usize]);
    }

    pub fn half_sprite(&mut self, at: Placed, pal: &[Rgb; 16]) {
        self.paint(at, |behind, c| half(behind, pal[c as usize]));
    }

    pub fn put(&mut self, x: i32, y: i32, c: Rgb) {
        self.put_with(x, y, |_| c);
    }

    fn put_with(&mut self, x: i32, y: i32, colour: impl Fn(Rgb) -> Rgb) {
        if (0..SCREEN_W as i32).contains(&x) && (0..SCREEN_H as i32).contains(&y) {
            let px = self.rgb_mut(x, y);
            let behind = [px[0], px[1], px[2]];
            px.copy_from_slice(&colour(behind));
        }
    }

    fn paint(&mut self, at: Placed, colour: impl Fn(Rgb, u8) -> Rgb) {
        let f = at.frame;
        for cy in f.drawn_y.clone() {
            for cx in f.drawn_x.clone() {
                let c = f.at(cx, cy);
                if c == 0 {
                    continue;
                }
                let (sx, sy) = at.on_screen(cx as i32, cy as i32);
                self.put_with(sx, sy, |behind| colour(behind, c));
            }
        }
    }

    fn rgb_mut(&mut self, x: i32, y: i32) -> &mut [u8] {
        let i = (y as usize * SCREEN_W + x as usize) * 4;
        &mut self.rgba[i..i + 3]
    }

    fn edge_marks(&mut self, x: i32, y: i32, w: i32, warn: LeftRight<EdgeDrop>) {
        for (from_left, drop) in [(true, warn.left), (false, warn.right)] {
            let span = match drop {
                EdgeDrop::Safe => continue,
                EdgeDrop::NoJump => HIGH_EDGE_SPAN * 2 / 3,
                EdgeDrop::Deadly => HIGH_EDGE_SPAN,
            };
            for i in 0..span.min(w) {
                let px = if from_left { x + i } else { x + w - 1 - i };
                for row in 0..2 {
                    let on = match drop {
                        EdgeDrop::Deadly => {
                            let fade = i * 4 / span;
                            fade == 0 || (fade < 4 && (px + row) % (fade + 1) == 0)
                        }
                        _ => (px + row) % 2 == 0 && i < span - (i % 3),
                    };
                    if on {
                        self.put(px, y + row, if drop == EdgeDrop::Deadly { BLOCK_TOP_HIGH } else { BLOCK_TOP_NO_JUMP });
                    }
                }
            }
        }
    }

    fn disc(&mut self, cx: f32, cy: f32, r: f32, inside: impl Fn(f32, f32) -> Rgb, edge: Rgb) {
        for py in (cy - r - 1.0) as i32..=(cy + r + 1.0) as i32 {
            for px in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let d = dx.hypot(dy);
                if d <= r {
                    self.put(px, py, if d > r - 0.9 { edge } else { inside(dx, dy) });
                }
            }
        }
    }

    fn around(&mut self, at: Placed, up: i32, back: i32, reach: i32, mut each: impl FnMut(&mut Screen, i32, (i32, i32), (i32, i32))) {
        let f = at.frame;
        let (x0, x1, y0, y1) = (f.drawn_x.start, f.drawn_x.end, f.drawn_y.start, f.drawn_y.end);
        let cost = |dx: i32, dy: i32| (if dx > 0 { dx * back } else { -dx * 4 }) + if dy > 0 { dy * up } else { -dy * 4 };
        for cy in y0 as i32 - reach / up..y1 as i32 + reach / 4 {
            for cx in x0 as i32 - reach / back..x1 as i32 + reach / 4 {
                if at.solid(cx, cy) {
                    continue;
                }
                let mut best = i32::MAX;
                for dy in -reach / 4..=reach / up {
                    for dx in -reach / 4..=reach / back {
                        let c = cost(dx, dy);
                        if c < best && c <= reach && at.solid(cx + dx, cy + dy) {
                            best = c;
                        }
                    }
                }
                if best != i32::MAX {
                    each(self, best, (cx, cy), at.on_screen(cx, cy));
                }
            }
        }
    }
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EdgeDrop {
    #[default]
    Safe,
    NoJump,
    Deadly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    BehindRunner,
    InFrontOfRunner,
}

/// A sprite frame with its anchor at screen (x, y); `flip` mirrors it
/// about the anchor.
#[derive(Clone, Copy)]
pub struct Placed<'a> {
    pub frame: &'a Frame,
    pub x: i32,
    pub y: i32,
    pub flip: bool,
}

impl Placed<'_> {
    fn solid(&self, cx: i32, cy: i32) -> bool {
        (0..CANVAS_W as i32).contains(&cx) && (0..CANVAS_H as i32).contains(&cy) && self.frame.at(cx as usize, cy as usize) != 0
    }

    fn on_screen(&self, cx: i32, cy: i32) -> (i32, i32) {
        let (ox, oy) = self.frame.anchor;
        let dx = cx - ox;
        (if self.flip { self.x - dx - 1 } else { self.x + dx }, self.y + cy - oy)
    }
}

pub const fn to_snes15(r: u8, g: u8, b: u8) -> Rgb {
    const fn c(v: u8) -> u8 {
        (v & 0xf8) | (v >> 5)
    }
    [c(r), c(g), c(b)]
}

const fn half(a: Rgb, b: Rgb) -> Rgb {
    const fn mid(a: u8, b: u8) -> u8 {
        ((a as u16 + b as u16) / 2) as u8
    }
    [mid(a[0], b[0]), mid(a[1], b[1]), mid(a[2], b[2])]
}

const fn tinted(pal: [Rgb; 16], tint: Rgb) -> [Rgb; 16] {
    let mut out = pal;
    let mut i = 0;
    while i < pal.len() {
        out[i] = half(pal[i], tint);
        i += 1;
    }
    out
}

fn visible(x: i32, y: i32, w: i32, h: i32) -> (Range<i32>, Range<i32>) {
    (x.max(0)..(x + w).min(SCREEN_W as i32), y.max(0)..(y + h).min(SCREEN_H as i32))
}

fn nine_slice_index(i: i32, n: i32, size: i32, inset: i32) -> i32 {
    if n < 2 * inset {
        if i < (n + 1) / 2 { i } else { size - (n - i) }
    } else if i < inset {
        i
    } else if i >= n - inset {
        size - (n - i)
    } else {
        inset + (i - inset).rem_euclid(size - 2 * inset)
    }
}

fn block_tile(x: i32, y: i32) -> Rgb {
    const BODY_D: Rgb = to_snes15(36, 44, 90);
    const BODY_L: Rgb = to_snes15(54, 66, 124);
    const SEAM: Rgb = to_snes15(28, 34, 72);
    const TOP_HI: Rgb = to_snes15(150, 168, 236);
    const LIT: Rgb = to_snes15(84, 100, 172);
    const UNDER: Rgb = to_snes15(18, 22, 50);
    let (px, py) = ((x - BLOCK_SLICE_INSET).rem_euclid(16), (y - BLOCK_SLICE_INSET).rem_euclid(16));
    match (x, y) {
        (0, _) => BLOCK_EDGE,
        (_, 0) if x % 16 == 0 => BLOCK_TOP,
        (_, 0) => TOP_HI,
        (_, 1) => BLOCK_TOP,
        (_, 2) => LIT,
        (_, 3) => BODY_L,
        (_, 4) => UNDER,
        (_, 5) => SEAM,
        (1, _) => BODY_D,
        _ if x == BLOCK_TILE_SIZE - 1 => LIT,
        _ if x == BLOCK_TILE_SIZE - 2 => BODY_L,
        _ if px == 0 || py == 0 => SEAM,
        _ if px == 1 || py == 1 => BODY_L,
        _ if py > 11 && (x + y) % 2 == 0 => BODY_D,
        _ => BLOCK,
    }
}

fn tiles() -> &'static [u8] {
    static TILES: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    TILES.get_or_init(|| assets::TILES.unpack())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tileset_draws_blocks_and_pipes_as_the_code_does() {
        let blocks = [(10, 20, 40, 64), (-30, 100, 160, 16), (200, 180, 120, 52), (5, 5, 12, 10), (60, -8, 33, 23), (0, 208, 3000, 16)];
        for (x, y, w, h) in blocks {
            let (mut a, mut b) = (Screen::new(), Screen::new());
            a.block(x, y, w, h, LeftRight::default());
            b.block_shape(x, y, w, h);
            assert!(a.rgba == b.rgba, "block {x},{y} {w}x{h} differs from the code (run `pnpm art`)");
        }
        for (cx, y) in [(40, 86), (128, 92), (2, 10), (253, 220), (100, 3)] {
            for depth in [Depth::BehindRunner, Depth::InFrontOfRunner] {
                let (mut a, mut b) = (Screen::new(), Screen::new());
                a.pipe(cx, y, depth);
                b.pipe_shape(cx, y, depth);
                assert!(a.rgba == b.rgba, "pipe at {cx},{y} ({depth:?}) differs from the code (run `pnpm art`)");
            }
        }
    }
}
