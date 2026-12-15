use midnight_core::course::{Plan, STAGES};
use midnight_core::hud::{PX_PER_M, glyph};
use midnight_core::world::FLOOR_Y;

#[path = "common/png.rs"]
mod png;

const SHRINK: f32 = 4.0;
const ROW_W: f32 = 4000.0;
const NAMES_H: usize = 22;
const VIEW_H: usize = 56;
const METRES_H: usize = 12;
const ROW_H: usize = NAMES_H + VIEW_H + METRES_H + 4;

const BG: [u8; 3] = [10, 12, 26];
const SKY: [u8; 3] = [16, 20, 44];
const TOP: [u8; 3] = [150, 166, 230];
const BODY: [u8; 3] = [60, 72, 130];
const PIPE: [u8; 3] = [240, 200, 90];
const BORDER: [u8; 3] = [120, 96, 170];
const NAME: [u8; 3] = [220, 210, 255];
const METRE: [u8; 3] = [150, 120, 140];
const PIT: [u8; 3] = [240, 70, 70];

struct Map {
    w: usize,
    h: usize,
    rgb: Vec<u8>,
}

impl Map {
    fn text(&mut self, x: usize, y: usize, s: &str, c: [u8; 3]) {
        for (i, ch) in s.chars().enumerate() {
            for (row, bits) in glyph(ch).iter().enumerate() {
                for col in 0..5 {
                    if bits & (0x10 >> col) != 0 {
                        self.put(x + i * 6 + col, y + row, c);
                    }
                }
            }
        }
    }

    fn put(&mut self, x: usize, y: usize, c: [u8; 3]) {
        if x < self.w && y < self.h {
            self.rgb[(y * self.w + x) * 3..][..3].copy_from_slice(&c);
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut scale = 2usize;
    while let Some(a) = args.next() {
        if a == "--scale" {
            scale = args.next().and_then(|s| s.parse().ok()).unwrap_or(2);
        }
    }
    for stage in 0..STAGES {
        let path = format!("{}/target/coursemap-{}.png", env!("CARGO_MANIFEST_DIR"), stage + 1);
        std::fs::write(&path, map(stage, scale)).unwrap();
        println!("{path}");
    }
}

fn map(stage: usize, scale: usize) -> Vec<u8> {
    let (w, plan) = Plan::course(stage);
    let rows = (w.width / ROW_W).ceil() as usize;
    let iw = (ROW_W / SHRINK) as usize + 8;
    let mut m = Map { w: iw, h: rows * ROW_H, rgb: BG.repeat(iw * rows * ROW_H) };
    let at = |x: f32| (4 + ((x % ROW_W) / SHRINK) as usize, (x / ROW_W) as usize * ROW_H);
    let view = |y: f32| NAMES_H + (y / SHRINK) as usize;

    for row in 0..rows {
        for y in 0..VIEW_H {
            for x in 4..iw - 4 {
                m.put(x, row * ROW_H + NAMES_H + y, SKY);
            }
        }
    }
    let mut ends = vec![[0usize; 2]; rows];
    for (i, section) in plan.sections.iter().enumerate() {
        let (px, top) = at(section.x);
        let row = top / ROW_H;
        let label = format!("{} {}", i + 1, section.name.to_uppercase());
        let line = if ends[row][0] <= px {
            0
        } else if ends[row][1] <= px {
            1
        } else {
            0
        };
        ends[row][line] = px + label.len() * 6 + 4;
        let ly = top + 2 + line * 10;
        let tx = (px + 2).min(iw - 2 - label.len() * 6);
        m.text(tx, ly, &label, NAME);
        for y in ly..top + NAMES_H + VIEW_H {
            m.put(px, y, BORDER);
        }
    }
    for s in &w.solids {
        let mut y = s.y;
        while y < s.bottom() {
            let mut x = s.x;
            while x < s.right() {
                let (px, top) = at(x);
                m.put(px, top + view(y), if y < s.y + SHRINK { TOP } else { BODY });
                x += SHRINK / 2.0;
            }
            y += SHRINK / 2.0;
        }
    }
    for b in &w.pipes {
        let (px, top) = at(b.x);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            m.put(px + dx - 1, top + view(b.y) + dy - 1, PIPE);
        }
    }
    for pit in w.pits() {
        let mut x = pit.start;
        while x < pit.end {
            let (px, top) = at(x);
            for dy in 0..3 {
                m.put(px, top + view(FLOOR_Y) + dy, PIT);
            }
            x += SHRINK;
        }
    }
    let mut metres = 0.0;
    while w.start_feet.0 + metres * PX_PER_M <= w.goal_x + 1.0 {
        let (px, top) = at(w.start_feet.0 + metres * PX_PER_M);
        let y = top + NAMES_H + VIEW_H;
        let big = (metres as u32).is_multiple_of(50);
        for dy in 0..if big { 4 } else { 2 } {
            m.put(px, y + dy, METRE);
        }
        if big {
            m.text(px + 2, y + 3, &format!("{metres}m"), METRE);
        }
        metres += 10.0;
    }
    for (x, c, label) in [(w.start_feet.0, [120, 230, 120], "START"), (w.goal_x, [250, 220, 100], "GOAL")] {
        let (px, top) = at(x);
        for y in top + NAMES_H..top + NAMES_H + VIEW_H {
            m.put(px, y, c);
        }
        m.text(px + 3, top + NAMES_H + 2, label, c);
    }

    let (sw, sh) = (m.w * scale, m.h * scale);
    let mut out = vec![0u8; sw * sh * 3];
    for y in 0..sh {
        for x in 0..sw {
            out[(y * sw + x) * 3..][..3].copy_from_slice(&m.rgb[((y / scale) * m.w + x / scale) * 3..][..3]);
        }
    }
    png::png(sw, sh, &out)
}
