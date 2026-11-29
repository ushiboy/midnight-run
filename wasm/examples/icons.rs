use midnight_core::anim::raster::{CANVAS_H, CANVAS_W};
use midnight_core::anim::{AnimId, Bank};
use midnight_core::render::{BLOCK, BLOCK_TOP, PLAYER_PAL, to_snes15};

#[path = "common/png.rs"]
mod png;

const N: usize = 64;

fn main() {
    let img = scene();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../public");
    let write = |name: &str, bytes: Vec<u8>| {
        std::fs::write(format!("{dir}/{name}"), bytes).unwrap();
        println!("{dir}/{name}");
    };
    for (name, size) in [("icon-192.png", 192), ("icon-512.png", 512), ("icon-maskable-512.png", 512), ("apple-touch-icon.png", 180)] {
        write(name, png::png(size, size, &scaled(&img, size)));
    }
    write("favicon.ico", ico(48, &png::png(48, 48, &scaled(&img, 48))));
}

fn scene() -> Vec<[u8; 3]> {
    let mut img = vec![[0u8; 3]; N * N];
    let top = to_snes15(8, 10, 32);
    let low = to_snes15(44, 42, 108);
    const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
    for y in 0..N {
        for x in 0..N {
            let t = y as f32 / N as f32 * 4.0;
            let band = t.floor();
            let frac = t - band;
            let k = (band + if frac * 16.0 > BAYER[y % 4][x % 4] { 1.0 } else { 0.0 }) / 4.0;
            img[y * N + x] = [0, 1, 2].map(|c| (top[c] as f32 + (low[c] as f32 - top[c] as f32) * k) as u8);
        }
    }
    let (mx, my, r) = (45.0, 17.0, 9.0);
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 + 0.5 - mx).powi(2) + (y as f32 + 0.5 - my).powi(2)).sqrt();
            if d < r {
                let sea = ((x as f32 - 42.0).powi(2) + (y as f32 - 15.0).powi(2)) < 6.0 || ((x as f32 - 48.0).powi(2) + (y as f32 - 20.0).powi(2)) < 4.0;
                img[y * N + x] = if sea { to_snes15(210, 196, 150) } else { to_snes15(250, 242, 206) };
            } else if d < r + 3.0 && (x + y) % 2 == 0 {
                img[y * N + x] = to_snes15(120, 118, 150);
            }
        }
    }
    for (x, y) in [(8, 6), (20, 12), (30, 4), (14, 24), (58, 34), (4, 34), (26, 30)] {
        img[y * N + x] = to_snes15(220, 224, 255);
    }
    for &(x0, w, h) in &[(0, 10, 22), (52, 12, 18), (44, 8, 12)] {
        for y in N - 8 - h..N - 8 {
            for x in x0..(x0 + w).min(N) {
                let window = (x - x0) % 3 == 1 && (y % 4 == 1) && (x * 7 + y * 3) % 5 != 0;
                img[y * N + x] = if window { to_snes15(150, 190, 250) } else { to_snes15(22, 26, 64) };
            }
        }
    }
    for y in N - 8..N {
        for x in 0..N {
            img[y * N + x] = if y < N - 6 { BLOCK_TOP } else { BLOCK };
        }
    }
    let bank = Bank::from_sprite_sheet();
    let f = bank.frame(AnimId::Idle, 0);
    let (fx, fy) = (31 - f.anchor.0, (N - 8) as i32 - f.anchor.1);
    for y in 0..CANVAS_H {
        for x in 0..CANVAS_W {
            let c = f.at(x, y);
            let (px, py) = (fx + x as i32, fy + y as i32);
            if c != 0 && (0..N as i32).contains(&px) && (0..N as i32).contains(&py) {
                img[py as usize * N + px as usize] = PLAYER_PAL[c as usize];
            }
        }
    }
    img
}

fn scaled(img: &[[u8; 3]], size: usize) -> Vec<u8> {
    let mut out = vec![0u8; size * size * 3];
    for y in 0..size {
        for x in 0..size {
            let p = img[(y * N / size) * N + x * N / size];
            out[(y * size + x) * 3..][..3].copy_from_slice(&p);
        }
    }
    out
}

fn ico(size: usize, png: &[u8]) -> Vec<u8> {
    let mut v = vec![0, 0, 1, 0, 1, 0];
    v.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
    v.extend((png.len() as u32).to_le_bytes());
    v.extend(22u32.to_le_bytes());
    v.extend_from_slice(png);
    v
}
