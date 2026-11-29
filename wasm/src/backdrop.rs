use crate::assets;
pub use crate::assets::{Beacon, Star, StarSize};
use crate::render::{Rgb, SCREEN_H, SCREEN_W, Screen, to_snes15};

pub const FAR_SCROLL: f32 = 0.2;
pub const NEAR_SCROLL: f32 = 0.45;

const HORIZON: i32 = 212;

const MOON: Moon = Moon { cx: 196.0, cy: 42.0, r: 12.0 };

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

const SKY_STOPS: [(f32, Rgb); 5] = [(0.0, [6, 8, 30]), (70.0, [14, 20, 70]), (130.0, [26, 36, 112]), (180.0, [44, 46, 140]), (212.0, [70, 52, 150])];

const BEACON: Rgb = to_snes15(255, 60, 60);

mod far_pal {
    pub const BODY: u8 = 1;
    pub const EDGE: u8 = 2;
    pub const WIN: u8 = 3;
    pub const WIN_LIT: u8 = 4;
}

mod near_pal {
    pub const BODY: u8 = 1;
    pub const BODY2: u8 = 2;
    pub const SHADE: u8 = 3;
    pub const SHADE2: u8 = 4;
    pub const LIT: u8 = 5;
    pub const LIT2: u8 = 6;
    pub const ROOF: u8 = 7;
    pub const BAND: u8 = 8;
    pub const WIN_OFF: u8 = 9;
    pub const FRAME: u8 = 10;
    pub const SILL: u8 = 11;
    pub const WIN: u8 = 12;
    pub const WIN_DIM: u8 = 13;
    pub const WARM: u8 = 14;
    pub const WARM_DIM: u8 = 15;
    pub const STEEL: u8 = 16;
    pub const STEEL_L: u8 = 17;
    pub const AC: u8 = 18;
}

const STAR: [Rgb; 3] = [to_snes15(90, 110, 190), to_snes15(170, 190, 240), to_snes15(240, 244, 255)];

pub struct Backdrop {
    pub sky: Vec<Rgb>,
    pub stars: Vec<Star>,
    pub layers: Vec<Layer>,
}

impl Backdrop {
    pub fn new() -> Backdrop {
        let sky = assets::SKY.unpack().iter().map(|&i| assets::SKY.palette[i as usize]).collect();
        let stars = assets::STARS.to_vec();
        let layers = assets::LAYERS
            .iter()
            .map(|l| Layer {
                w: l.image.w,
                h: l.image.h,
                screen_top: l.screen_top,
                px: l.image.unpack(),
                pal: l.image.palette.to_vec(),
                parallax: l.parallax,
                beacons: l.beacons.to_vec(),
            })
            .collect();
        Backdrop { sky, stars, layers }
    }

    pub fn bake() -> Backdrop {
        let mut rng = Rng(0x6d1d_2a4f);
        let mut sky = Vec::with_capacity(SCREEN_W * SCREEN_H);
        for y in 0..SCREEN_H as i32 {
            for x in 0..SCREEN_W as i32 {
                sky.push(sky_at(x, y));
            }
        }
        paint_moon(&mut sky);
        let stars = make_stars(&mut rng);
        let (mut far, mut near) = (make_far(&mut rng), make_near(&mut rng));
        let below = (SCREEN_H as i32 - HORIZON) as usize;
        far.extend_down(below);
        near.extend_down(below);
        Backdrop { sky, stars, layers: vec![far, near] }
    }

    /// Draws the whole backdrop (it covers the screen), the camera at `cam`.
    pub fn draw(&self, screen: &mut Screen, cam: f32, frame: u32) {
        for y in 0..SCREEN_H as i32 {
            for x in 0..SCREEN_W as i32 {
                screen.put(x, y, self.sky[y as usize * SCREEN_W + x as usize]);
            }
        }
        for s in &self.stars {
            let dim = s.twinkle_phase.is_some_and(|p| (frame + p) % 150 < 20);
            let shown = if dim { s.size.dimmer() } else { s.size };
            screen.put(s.x, s.y, STAR[shown as usize]);
            if s.size == StarSize::Bright && !dim {
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    screen.put(s.x + dx, s.y + dy, STAR[0]);
                }
            }
        }
        for l in &self.layers {
            l.draw(screen, cam, frame);
        }
    }
}

impl Default for Backdrop {
    fn default() -> Self {
        Self::new()
    }
}

struct Moon {
    cx: f32,
    cy: f32,
    r: f32,
}

struct Rng(u32);

impl Rng {
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next() % (hi - lo + 1) as u32) as i32
    }

    fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }

    fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1 << 24) as f32
    }

    fn next(&mut self) -> u32 {
        let mut s = self.0;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.0 = s;
        s
    }
}

pub struct Layer {
    pub w: usize,
    pub h: usize,
    pub screen_top: i32,
    pub px: Vec<u8>,
    pub pal: Vec<Rgb>,
    pub parallax: f32,
    pub beacons: Vec<Beacon>,
}

impl Layer {
    fn new(w: usize, h: usize, parallax: f32, pal: Vec<Rgb>) -> Layer {
        Layer { w, h, screen_top: HORIZON - h as i32, px: vec![0; w * h], pal, parallax, beacons: Vec::new() }
    }

    fn extend_down(&mut self, rows: usize) {
        let w = self.w;
        for y in self.h..self.h + rows {
            let from = (y - rows) * w;
            self.px.extend_from_within(from..from + w);
        }
        self.h += rows;
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    fn set(&mut self, x: i32, y: i32, c: u8) {
        let x = x.rem_euclid(self.w as i32) as usize;
        if (0..self.h as i32).contains(&y) {
            self.px[y as usize * self.w + x] = c;
        }
    }

    fn draw(&self, screen: &mut Screen, cam: f32, frame: u32) {
        let off = (cam * self.parallax).round() as i32;
        for sy in self.screen_top.max(0)..(self.screen_top + self.h as i32).min(SCREEN_H as i32) {
            let ly = sy - self.screen_top;
            for sx in 0..SCREEN_W as i32 {
                let c = self.get(sx + off, ly);
                if c != 0 {
                    screen.put(sx, sy, self.pal[c as usize]);
                }
            }
        }
        for &Beacon { x: bx, y: by, phase_frames: phase } in &self.beacons {
            if (frame + phase) % 90 < 45 {
                let sx = (bx - off).rem_euclid(self.w as i32);
                if sx < SCREEN_W as i32 {
                    screen.put(sx, self.screen_top + by, BEACON);
                }
            }
        }
    }

    fn get(&self, x: i32, y: i32) -> u8 {
        let x = x.rem_euclid(self.w as i32) as usize;
        if (0..self.h as i32).contains(&y) { self.px[y as usize * self.w + x] } else { 0 }
    }
}

fn sky_at(x: i32, y: i32) -> Rgb {
    const BANDS: f32 = 3.0;
    let yf = y as f32;
    let i = SKY_STOPS.iter().rposition(|&(at, _)| at <= yf).unwrap_or(0).min(SKY_STOPS.len() - 2);
    let ((y0, c0), (y1, c1)) = (SKY_STOPS[i], SKY_STOPS[i + 1]);
    let t = ((yf - y0) / (y1 - y0)).clamp(0.0, 1.0) * BANDS;
    let step = t.floor() + if t.fract() > dither(x, y) { 1.0 } else { 0.0 };
    lerp(c0, c1, (step / BANDS).min(1.0))
}

fn make_stars(rng: &mut Rng) -> Vec<Star> {
    let mut stars = Vec::new();
    while stars.len() < 90 {
        let (x, y) = (rng.range(0, SCREEN_W as i32 - 1), rng.range(2, 150));
        if (x as f32 - MOON.cx).hypot(y as f32 - MOON.cy) < MOON.r + 8.0 || rng.chance(y as f32 / 170.0) {
            continue;
        }
        let r = rng.f();
        let size = if r < 0.06 {
            StarSize::Bright
        } else if r < 0.35 {
            StarSize::Mid
        } else {
            StarSize::Dim
        };
        let twinkle_phase = rng.chance(0.3).then(|| rng.next() % 150);
        stars.push(Star { x, y, size, twinkle_phase });
    }
    stars
}

fn paint_moon(sky: &mut [Rgb]) {
    let Moon { cx: mx, cy: my, r } = MOON;
    let face = [to_snes15(252, 240, 206), to_snes15(232, 218, 182), to_snes15(212, 196, 160)];
    let glow = r + 7.0;
    for y in (my - glow) as i32..=(my + glow) as i32 {
        for x in (mx - glow) as i32..=(mx + glow) as i32 {
            let (dx, dy) = (x as f32 + 0.5 - mx, y as f32 + 0.5 - my);
            let d = dx.hypot(dy);
            let i = y as usize * SCREEN_W + x as usize;
            if d <= r {
                let sea = [(-3.5, -2.5, 3.2), (3.0, 1.0, 2.6), (-1.0, 4.0, 2.2), (4.5, -4.0, 1.6)]
                    .iter()
                    .any(|&(sx, sy, sr)| (dx - sx).hypot(dy - sy) < sr + dither(x, y) - 0.5);
                sky[i] = if d > r - 1.0 {
                    face[1]
                } else if sea {
                    face[2]
                } else {
                    face[0]
                };
            } else if d <= glow {
                let t = 1.0 - (d - r) / (glow - r);
                let lift = if t * t > dither(x, y) * 0.9 { 0.28 * t + 0.08 } else { 0.0 };
                sky[i] = lerp(sky[i], face[0], lift);
            }
        }
    }
}

fn dither(x: i32, y: i32) -> f32 {
    (BAYER[(y & 3) as usize][(x & 3) as usize] as f32 + 0.5) / 16.0
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    let c = [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])];
    to_snes15(c[0], c[1], c[2])
}

fn make_far(rng: &mut Rng) -> Layer {
    let pal = vec![[0; 3], to_snes15(22, 28, 78), to_snes15(32, 40, 100), to_snes15(44, 58, 130), to_snes15(130, 160, 240)];
    let mut l = Layer::new(512, 130, FAR_SCROLL, pal);
    let mut x = 0;
    while x < l.w as i32 {
        let w = rng.range(10, 30);
        let h = rng.range(36, 118);
        let top = l.h as i32 - h;
        l.rect(x, top, w, h, far_pal::BODY);
        if rng.chance(0.3) && w > 14 {
            let sw = w / 2;
            l.rect(x + (w - sw) / 2, top - 8, sw, 8, far_pal::BODY);
        }
        l.rect(x + w - 1, top, 1, h, far_pal::EDGE);
        for wy in (top + 3..l.h as i32 - 4).step_by(4) {
            for wx in (x + 2..x + w - 2).step_by(3) {
                if rng.chance(0.1) {
                    l.set(wx, wy, if rng.chance(0.25) { far_pal::WIN_LIT } else { far_pal::WIN });
                }
            }
        }
        if rng.chance(0.25) {
            let mh = rng.range(6, 16);
            let mx = x + w / 2;
            l.rect(mx, top - mh, 1, mh, far_pal::BODY);
            l.beacons.push(Beacon { x: mx, y: top - mh - 1, phase_frames: rng.next() % 90 });
        }
        x += w + rng.range(0, 3);
    }
    let base = l.h as i32 - 40;
    for y in base..l.h as i32 {
        for x in 0..l.w as i32 {
            if l.get(x, y) == 0 {
                l.set(x, y, far_pal::BODY);
            }
        }
    }
    l
}

fn make_near(rng: &mut Rng) -> Layer {
    let pal = vec![
        [0; 3],
        to_snes15(24, 32, 90),
        to_snes15(28, 36, 98),
        to_snes15(18, 24, 72),
        to_snes15(21, 28, 80),
        to_snes15(42, 56, 130),
        to_snes15(52, 68, 148),
        to_snes15(60, 78, 160),
        to_snes15(20, 27, 78),
        to_snes15(14, 19, 56),
        to_snes15(34, 44, 112),
        to_snes15(46, 60, 136),
        to_snes15(160, 214, 255),
        to_snes15(96, 140, 210),
        to_snes15(255, 214, 150),
        to_snes15(200, 150, 100),
        to_snes15(40, 48, 110),
        to_snes15(62, 76, 150),
        to_snes15(34, 42, 104),
    ];
    let mut l = Layer::new(768, 110, NEAR_SCROLL, pal);
    let mut x = 0;
    let mut n = 0;
    while x < l.w as i32 - 20 {
        let w = rng.range(22, 54).min(l.w as i32 - x);
        let h = rng.range(40, 100);
        let warm = rng.chance(0.3);
        let gap = rng.range(2, 10);
        let top = building(&mut l, rng, x, w, h, warm);
        match n % 6 {
            1 if w > 24 => water_tower(&mut l, x + w / 2 - 6, top),
            3 => lattice_mast(&mut l, rng, x + w / 2, top),
            0 | 2 | 4 | 5 => {
                if rng.chance(0.6) {
                    stair_house(&mut l, rng, x, w, top);
                }
                air_conditioners(&mut l, rng, x, w, top);
                if rng.chance(0.5) {
                    let bx = x + rng.range(3, w - 4);
                    l.beacons.push(Beacon { x: bx, y: top - 1, phase_frames: rng.next() % 90 });
                }
            }
            _ => {}
        }
        n += 1;
        x += w + gap;
    }
    l
}

fn building(l: &mut Layer, rng: &mut Rng, x: i32, w: i32, h: i32, warm: bool) -> i32 {
    let top = l.h as i32 - h;
    l.rect(x, top, w, h, near_pal::BODY);
    for y in top..l.h as i32 {
        l.set(x + w - 1, y, near_pal::LIT2);
        l.set(x + w - 2, y, near_pal::LIT);
        if (x + y) % 2 == 0 {
            l.set(x + w - 3, y, near_pal::LIT);
        }
        l.set(x, y, near_pal::SHADE);
        l.set(x + 1, y, if y % 2 == 1 { near_pal::SHADE2 } else { near_pal::SHADE });
    }
    l.rect(x, top, w, 1, near_pal::ROOF);
    l.rect(x, top + 1, w, 1, near_pal::LIT);
    l.rect(x + 2, top + 2, w - 4, 1, near_pal::BAND);
    let pitch = if rng.chance(0.5) { 5 } else { 6 };
    let (mut fy, mut floor) = (top + 5, 0);
    while fy < l.h as i32 - 4 {
        if floor % 3 == 2 {
            l.rect(x + 2, fy - 1, w - 4, 1, near_pal::BAND);
        }
        for wx in (x + 4..x + w - 6).step_by(pitch) {
            let lit = rng.chance(0.16).then(|| if warm && rng.chance(0.5) { (near_pal::WARM, near_pal::WARM_DIM) } else { (near_pal::WIN, near_pal::WIN_DIM) });
            l.rect(wx, fy, 3, 3, lit.map_or(near_pal::WIN_OFF, |c| c.0));
            if let Some((_, dim)) = lit {
                l.rect(wx, fy + 2, 2, 1, dim);
            }
            l.rect(wx, fy - 1, 3, 1, near_pal::FRAME);
            l.rect(wx, fy + 3, 3, 1, near_pal::SILL);
        }
        fy += 6;
        floor += 1;
    }
    top
}

fn water_tower(l: &mut Layer, x: i32, top: i32) {
    let base = top - 6;
    for lx in [x + 2, x + 9] {
        l.rect(lx, base, 1, 6, near_pal::STEEL);
    }
    l.rect(x + 2, base + 2, 8, 1, near_pal::STEEL);
    l.rect(x, base - 10, 12, 10, near_pal::BODY2);
    l.rect(x + 10, base - 10, 2, 10, near_pal::LIT);
    for y in (base - 8..base).step_by(3) {
        l.rect(x, y, 10, 1, near_pal::SHADE2);
    }
    for i in 0..4 {
        l.rect(x + i, base - 11 - i, 12 - 2 * i, 1, near_pal::ROOF);
    }
}

fn lattice_mast(l: &mut Layer, rng: &mut Rng, cx: i32, top: i32) {
    let h = rng.range(28, 44);
    for i in 0..h {
        let half = 1 + (h - i) / 7;
        l.set(cx - half, top - i, near_pal::STEEL);
        l.set(cx + half, top - i, near_pal::STEEL_L);
        if i % 5 == 0 {
            l.rect(cx - half, top - i, half * 2 + 1, 1, near_pal::STEEL);
        }
        if i % 5 == 2 {
            l.set(cx, top - i, near_pal::STEEL);
        }
    }
    l.beacons.push(Beacon { x: cx, y: top - h - 1, phase_frames: rng.next() % 90 });
}

fn stair_house(l: &mut Layer, rng: &mut Rng, x: i32, w: i32, top: i32) {
    let sw = rng.range(8, 16.min(w - 8));
    let sx = x + rng.range(3, w - sw - 3);
    let sh = rng.range(6, 9);
    l.rect(sx, top - sh, sw, sh, near_pal::BODY2);
    l.rect(sx, top - sh, sw, 1, near_pal::ROOF);
    l.rect(sx + sw - 1, top - sh, 1, sh, near_pal::LIT);
    l.rect(sx + 2, top - sh + 3, 2, 4, near_pal::WIN_OFF);
}

fn air_conditioners(l: &mut Layer, rng: &mut Rng, x: i32, w: i32, top: i32) {
    for _ in 0..rng.range(1, (w / 14).max(1)) {
        let ax = x + rng.range(3, w - 9);
        l.rect(ax, top - 4, 6, 4, near_pal::AC);
        l.rect(ax, top - 4, 6, 1, near_pal::STEEL_L);
        l.set(ax + 5, top - 3, near_pal::STEEL_L);
        l.rect(ax + 2, top - 2, 2, 1, near_pal::SHADE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backdrop_images_are_what_the_code_makes() {
        let (images, code) = (Backdrop::new(), Backdrop::bake());
        for (cam, frame) in [(0.0, 0), (480.0, 37), (12345.0, 91), (3000.5, 149)] {
            let (mut a, mut b) = (Screen::new(), Screen::new());
            images.draw(&mut a, cam, frame);
            code.draw(&mut b, cam, frame);
            assert!(a.rgba == b.rgba, "the backdrop at {cam} (frame {frame}) differs from the code (run `pnpm art`)");
        }
    }
}
