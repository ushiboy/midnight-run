use midnight_core::anim::raster::{CANVAS_H, CANVAS_W};
use midnight_core::anim::{AnimId, Bank};
use midnight_core::render::{PLAYER_PAL, SKY};
use png::png;

#[path = "common/png.rs"]
mod png;

fn main() {
    let mut scale = 4usize;
    let mut only = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--scale" {
            scale = args.next().and_then(|s| s.parse().ok()).unwrap_or(4);
        } else {
            only.push(a);
        }
    }
    let bank = Bank::from_sprite_sheet();
    let ids: Vec<AnimId> = AnimId::ALL.into_iter().filter(|id| only.is_empty() || only.iter().any(|o| o == id.name())).collect();
    let cols = ids.iter().map(|&id| bank.len(id)).max().unwrap_or(1);
    let (w, h) = (cols * CANVAS_W * scale, ids.len() * CANVAS_H * scale);
    let mut img = vec![0u8; w * h * 3];
    for (row, &id) in ids.iter().enumerate() {
        for i in 0..bank.len(id) {
            let f = bank.frame(id, i);
            for y in 0..CANVAS_H {
                for x in 0..CANVAS_W {
                    let c = f.at(x, y);
                    let mut rgb = if c == 0 { SKY } else { PLAYER_PAL[c as usize] };
                    if c == 0 && (x as i32 == f.anchor.0 || y as i32 == f.anchor.1) {
                        rgb = [40, 46, 90];
                    }
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = (i * CANVAS_W + x) * scale + sx;
                            let py = (row * CANVAS_H + y) * scale + sy;
                            img[(py * w + px) * 3..][..3].copy_from_slice(&rgb);
                        }
                    }
                }
            }
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/target/charsheet.png");
    std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/target")).unwrap();
    std::fs::write(path, png(w, h, &img)).unwrap();
    let names: Vec<&str> = ids.iter().map(|id| id.name()).collect();
    println!("{path}\nrows: {}", names.join(", "));
}
