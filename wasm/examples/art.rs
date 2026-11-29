use midnight_core::anim::raster::{CANVAS_H, CANVAS_W};
use midnight_core::anim::{AnimId, Bank};
use midnight_core::backdrop::Backdrop;
use midnight_core::render::{BLOCK_SLICE_INSET, BLOCK_TILE_SIZE, Depth, PLAYER_PAL, Rgb, SCREEN_W, Screen};

#[path = "common/png.rs"]
mod png;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");

const KEY: Rgb = [255, 0, 255];

struct Palette(Vec<Rgb>);

impl Palette {
    fn index(&mut self, c: Rgb) -> u8 {
        if let Some(i) = self.0.iter().skip(1).position(|&p| p == c) {
            return i as u8 + 1;
        }
        self.0.push(c);
        assert!(self.0.len() <= 256, "more than 255 colours");
        (self.0.len() - 1) as u8
    }
}

fn main() {
    std::fs::create_dir_all(DIR).unwrap();
    runner();
    tiles();
    backdrop();
}

fn runner() {
    let bank = Bank::from_poses();
    let cols = AnimId::ALL.iter().map(|&id| bank.len(id)).max().unwrap_or(1);
    let (w, h) = (cols * CANVAS_W, AnimId::ALL.len() * CANVAS_H);
    let mut idx = vec![0u8; w * h];
    let mut anims = Vec::new();
    for (row, &id) in AnimId::ALL.iter().enumerate() {
        let n = bank.len(id);
        for i in 0..n {
            let f = bank.frame(id, i);
            for y in 0..CANVAS_H {
                for x in 0..CANVAS_W {
                    idx[(row * CANVAS_H + y) * w + i * CANVAS_W + x] = f.at(x, y);
                }
            }
        }
        let (ox, oy) = bank.frame(id, 0).anchor;
        anims.push(format!("    {{ \"name\": \"{}\", \"frames\": {n}, \"origin\": [{ox}, {oy}] }}", id.name()));
    }
    write("runner.png", &png::png_indexed(w, h, &idx, &PLAYER_PAL, true));
    write("runner.json", format!("{{\n  \"cell\": [{CANVAS_W}, {CANVAS_H}],\n  \"anims\": [\n{}\n  ]\n}}\n", anims.join(",\n")).as_bytes());
}

fn tiles() {
    const BLOCK: usize = BLOCK_TILE_SIZE as usize;
    let mut s = Screen::new();
    s.clear(KEY);
    s.block_shape(0, 0, BLOCK as i32, BLOCK as i32);
    let block = cut(&s, 0, 0, BLOCK, BLOCK);

    let (px, py) = (40usize, 60usize);
    let mut parts = Vec::new();
    for depth in [Depth::BehindRunner, Depth::InFrontOfRunner] {
        s.clear(KEY);
        s.pipe_shape(px as i32, py as i32, depth);
        let (x0, mut y0, x1, y1) = drawn(&s);
        if depth == Depth::BehindRunner {
            y0 = py - 16;
        }
        parts.push((cut(&s, x0, y0, x1 - x0, y1 - y0), x1 - x0, y1 - y0, (px - x0, py - y0)));
    }

    let w = BLOCK + 1 + parts[0].1 + 1 + parts[1].1;
    let h = BLOCK.max(parts[0].2).max(parts[1].2);
    let mut idx = vec![0u8; w * h];
    let mut pal = Palette(vec![[0, 0, 0]]);
    let mut place = |px: &[Option<Rgb>], pw: usize, at: usize, idx: &mut Vec<u8>| {
        for (i, c) in px.iter().enumerate() {
            if let Some(c) = c {
                idx[(i / pw) * w + at + i % pw] = pal.index(*c);
            }
        }
    };
    place(&block, BLOCK, 0, &mut idx);
    let back_x = BLOCK + 1;
    place(&parts[0].0, parts[0].1, back_x, &mut idx);
    let front_x = back_x + parts[0].1 + 1;
    place(&parts[1].0, parts[1].1, front_x, &mut idx);
    write("tiles.png", &png::png_indexed(w, h, &idx, &pal.0, true));
    let part = |x: usize, (_, w, h, (ax, ay)): &(Vec<Option<Rgb>>, usize, usize, (usize, usize))| {
        format!("{{ \"x\": {x}, \"y\": 0, \"w\": {w}, \"h\": {h}, \"anchor\": [{ax}, {ay}] }}")
    };
    write(
        "tiles.json",
        format!(
            "{{\n  \"image\": \"tiles.png\",\n  \"block\": {{ \"x\": 0, \"y\": 0, \"w\": {BLOCK}, \"h\": {BLOCK}, \"anchor\": [0, 0], \"edge\": {BLOCK_SLICE_INSET} }},\n  \"pipe_back\": {},\n  \"pipe_front\": {}\n}}\n",
            part(back_x, &parts[0]),
            part(front_x, &parts[1])
        )
        .as_bytes(),
    );
}

fn cut(s: &Screen, x: usize, y: usize, w: usize, h: usize) -> Vec<Option<Rgb>> {
    let mut out = Vec::with_capacity(w * h);
    for yy in y..y + h {
        for xx in x..x + w {
            let i = (yy * SCREEN_W + xx) * 4;
            let c = [s.rgba[i], s.rgba[i + 1], s.rgba[i + 2]];
            out.push((c != KEY).then_some(c));
        }
    }
    out
}

fn drawn(s: &Screen) -> (usize, usize, usize, usize) {
    let mut b = (usize::MAX, usize::MAX, 0, 0);
    for (i, px) in s.rgba.as_chunks::<4>().0.iter().enumerate() {
        if px[..3] != KEY {
            let (x, y) = (i % SCREEN_W, i / SCREEN_W);
            b = (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1));
        }
    }
    b
}

fn backdrop() {
    let b = Backdrop::bake();
    let mut pal = Palette(vec![[0, 0, 0]]);
    let sky: Vec<u8> = b.sky.iter().map(|&c| pal.index(c)).collect();
    write("sky.png", &png::png_indexed(SCREEN_W, b.sky.len() / SCREEN_W, &sky, &pal.0, false));
    let mut layers = Vec::new();
    for (l, name) in b.layers.iter().zip(["far", "near"]) {
        write(&format!("{name}.png"), &png::png_indexed(l.w, l.h, &l.px, &l.pal, true));
        let beacons: Vec<String> = l.beacons.iter().map(|b| format!("[{}, {}, {}]", b.x, b.y, b.phase_frames)).collect();
        layers.push(format!(
            "    {{ \"name\": \"{name}\", \"image\": \"{name}.png\", \"scroll\": {}, \"top\": {}, \"beacons\": [{}] }}",
            l.parallax,
            l.screen_top,
            beacons.join(", ")
        ));
    }
    let stars: Vec<String> =
        b.stars.iter().map(|s| format!("[{}, {}, {}, {}]", s.x, s.y, s.size as u8, s.twinkle_phase.map_or("null".into(), |t| t.to_string()))).collect();
    write(
        "backdrop.json",
        format!("{{\n  \"sky\": \"sky.png\",\n  \"layers\": [\n{}\n  ],\n  \"stars\": [{}]\n}}\n", layers.join(",\n"), stars.join(", ")).as_bytes(),
    );
}

fn write(name: &str, data: &[u8]) {
    std::fs::write(format!("{DIR}/{name}"), data).unwrap();
    println!("{DIR}/{name}");
}
