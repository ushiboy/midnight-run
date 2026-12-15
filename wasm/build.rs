use sheet_format::{SheetAnim, SheetFrame};
use std::fmt::Write as _;
use std::path::Path;

#[path = "src/anim/sheet_format.rs"]
mod sheet_format;

struct IndexedPng {
    w: usize,
    h: usize,
    idx: Vec<u8>,
    palette: Vec<[u8; 3]>,
}

fn main() {
    course(&Path::new(env!("CARGO_MANIFEST_DIR")).join("course"));
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    stage(&dir);
    let (png, json) = (dir.join("runner.png"), dir.join("runner.json"));
    println!("cargo:rerun-if-changed={}", png.display());
    println!("cargo:rerun-if-changed={}", json.display());
    let bin = Path::new(&std::env::var("OUT_DIR").unwrap()).join("runner.bin");
    if !png.exists() || !json.exists() {
        println!("cargo:warning=assets/runner.png missing: run `pnpm art`");
        write_empty_runner_bin(&bin);
        return;
    }

    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(&json).expect("assets/runner.json")).expect("runner.json is not JSON");
    let cell = &meta["cell"];
    let (cw, ch) = (cell[0].as_u64().unwrap() as usize, cell[1].as_u64().unwrap() as usize);
    let IndexedPng { w, h, idx, .. } = decode_indexed_png(&std::fs::read(&png).expect("assets/runner.png"));

    let anims = meta["anims"].as_array().expect("runner.json: anims");
    let mut sheet = Vec::with_capacity(anims.len());
    for (row, a) in anims.iter().enumerate() {
        let name = a["name"].as_str().unwrap();
        let frames = a["frames"].as_u64().unwrap() as usize;
        let origin = &a["origin"];
        let mut anim = SheetAnim {
            name: name.to_string(),
            origin: (origin[0].as_i64().unwrap() as i16, origin[1].as_i64().unwrap() as i16),
            frames: Vec::with_capacity(frames),
        };
        assert!((row + 1) * ch <= h && frames * cw <= w, "runner.png is too small for {name}");
        for f in 0..frames {
            let at = |x: usize, y: usize| idx[(row * ch + y) * w + f * cw + x];
            let (mut x0, mut y0, mut x1, mut y1) = (cw, ch, 0, 0);
            for y in 0..ch {
                for x in 0..cw {
                    let v = at(x, y);
                    assert!(v < 16, "runner.png: {name} frame {f} uses colour {v} (only 0..=15)");
                    if v != 0 {
                        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                    }
                }
            }
            if x0 > x1 {
                (x0, y0, x1, y1) = (0, 0, 0, 0);
            }
            let px: Vec<u8> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
            anim.frames.push(SheetFrame { bbox: (x0 as u8, y0 as u8, x1 as u8, y1 as u8), px });
        }
        sheet.push(anim);
    }
    std::fs::write(bin, sheet_format::write(&sheet)).unwrap();
}

fn write_empty_runner_bin(bin: &Path) {
    std::fs::write(bin, sheet_format::write(&[])).unwrap();
}

fn course(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut stages = texts(&dir.join("stages"));
    stages.sort_by_key(|p| p.file_stem().unwrap().to_string_lossy().parse::<u32>().expect("stages are named by number: 1.txt, 2.txt, ..."));
    let mut sections = texts(&dir.join("sections"));
    sections.sort();
    let mut rs = String::new();
    for (name, files) in [("STAGES", stages), ("SECTIONS", sections)] {
        writeln!(rs, "pub static {name}: &[(&str, &str)] = &[").unwrap();
        for p in files {
            println!("cargo:rerun-if-changed={}", p.display());
            let name = p.file_stem().unwrap().to_string_lossy();
            writeln!(rs, "    ({name:?}, include_str!({:?})),", p.display().to_string()).unwrap();
        }
        rs.push_str("];\n");
    }
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("course.rs"), rs).unwrap();
}

fn texts(dir: &Path) -> Vec<std::path::PathBuf> {
    println!("cargo:rerun-if-changed={}", dir.display());
    std::fs::read_dir(dir)
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect())
        .unwrap_or_default()
}

fn stage(dir: &Path) {
    let out = std::env::var("OUT_DIR").unwrap();
    let (tiles, backdrop) = (dir.join("tiles.json"), dir.join("backdrop.json"));
    for p in [&tiles, &backdrop] {
        println!("cargo:rerun-if-changed={}", p.display());
    }
    let mut rs = String::new();
    if !tiles.exists() || !backdrop.exists() {
        println!("cargo:warning=assets/tiles.json or backdrop.json missing: run `pnpm art`");
        rs.push_str(
            "pub static TILES: Image = Image { w: 0, h: 0, palette: &[], packed: &[] };\n\
             pub const BLOCK: Part = Part { x: 0, y: 0, w: 0, h: 0, anchor: (0, 0) };\n\
             pub const BLOCK_EDGE: usize = 0;\n\
             pub const PIPE_BACK: Part = BLOCK;\npub const PIPE_FRONT: Part = BLOCK;\n\
             pub static SKY: Image = Image { w: 0, h: 0, palette: &[], packed: &[] };\n\
             pub static STARS: &[Star] = &[];\n\
             pub static LAYERS: &[SkyLayer] = &[];\n",
        );
        std::fs::write(Path::new(&out).join("assets.rs"), rs).unwrap();
        return;
    }
    let json = |p: &Path| -> serde_json::Value { serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", p.display())) };
    let num = |v: &serde_json::Value| v.as_i64().unwrap_or_else(|| panic!("not a number: {v}"));
    let pack_image_expr = |name: &str| -> String {
        let path = dir.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        let IndexedPng { w, h, idx, palette } = decode_indexed_png(&std::fs::read(&path).unwrap_or_else(|e| panic!("assets/{name}: {e}")));
        let bin = format!("{name}.bin");
        std::fs::write(Path::new(&out).join(&bin), packbits(&idx)).unwrap();
        let pal: Vec<String> = palette.iter().map(|c| format!("[{}, {}, {}]", c[0], c[1], c[2])).collect();
        format!("Image {{ w: {w}, h: {h}, palette: &[{}], packed: include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{bin}\")) }}", pal.join(", "))
    };
    let part = |v: &serde_json::Value| {
        format!(
            "Part {{ x: {}, y: {}, w: {}, h: {}, anchor: ({}, {}) }}",
            num(&v["x"]),
            num(&v["y"]),
            num(&v["w"]),
            num(&v["h"]),
            num(&v["anchor"][0]),
            num(&v["anchor"][1])
        )
    };

    let t = json(&tiles);
    writeln!(rs, "pub static TILES: Image = {};", pack_image_expr(t["image"].as_str().unwrap())).unwrap();
    writeln!(rs, "pub const BLOCK: Part = {};", part(&t["block"])).unwrap();
    writeln!(rs, "pub const BLOCK_EDGE: usize = {};", num(&t["block"]["edge"])).unwrap();
    writeln!(rs, "pub const PIPE_BACK: Part = {};", part(&t["pipe_back"])).unwrap();
    writeln!(rs, "pub const PIPE_FRONT: Part = {};", part(&t["pipe_front"])).unwrap();

    let b = json(&backdrop);
    writeln!(rs, "pub static SKY: Image = {};", pack_image_expr(b["sky"].as_str().unwrap())).unwrap();
    let stars: Vec<String> = b["stars"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let tw = if s[3].is_null() { "None".to_string() } else { format!("Some({})", num(&s[3])) };
            let size = ["StarSize::Dim", "StarSize::Mid", "StarSize::Bright"][num(&s[2]) as usize];
            format!("Star {{ x: {}, y: {}, size: {size}, twinkle_phase: {tw} }}", num(&s[0]), num(&s[1]))
        })
        .collect();
    writeln!(rs, "pub static STARS: &[Star] = &[{}];", stars.join(", ")).unwrap();
    let layers: Vec<String> = b["layers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let beacons: Vec<String> = l["beacons"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| format!("Beacon {{ x: {}, y: {}, phase_frames: {} }}", num(&v[0]), num(&v[1]), num(&v[2])))
                .collect();
            format!(
                "SkyLayer {{ image: {}, parallax: {:?}, screen_top: {}, beacons: &[{}] }}",
                pack_image_expr(l["image"].as_str().unwrap()),
                l["scroll"].as_f64().unwrap() as f32,
                num(&l["top"]),
                beacons.join(", ")
            )
        })
        .collect();
    writeln!(rs, "pub static LAYERS: &[SkyLayer] = &[{}];", layers.join(", ")).unwrap();
    std::fs::write(Path::new(&out).join("assets.rs"), rs).unwrap();
}

fn decode_indexed_png(png: &[u8]) -> IndexedPng {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
    let (mut w, mut h, mut depth) = (0, 0, 0);
    let mut z = Vec::new();
    let mut palette = Vec::new();
    let mut at = 8;
    while at + 8 <= png.len() {
        let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        let kind = &png[at + 4..at + 8];
        let data = &png[at + 8..at + 8 + len];
        match kind {
            b"IHDR" => {
                w = u32::from_be_bytes(data[0..4].try_into().unwrap()) as usize;
                h = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
                depth = data[8] as usize;
                assert_eq!(data[9], 3, "the image must be an indexed (palette) PNG");
                assert_eq!(data[12], 0, "the image must not be interlaced");
            }
            b"IDAT" => z.extend_from_slice(data),
            b"PLTE" => palette = data.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(),
            _ => {}
        }
        at += 12 + len;
    }
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&z).expect("broken image data");
    let stride = (w * depth).div_ceil(8);
    let bpp = depth.div_ceil(8).max(1);
    let mut rows = vec![0u8; stride * h];
    for y in 0..h {
        let line = &raw[y * (stride + 1)..(y + 1) * (stride + 1)];
        let filter = line[0];
        for x in 0..stride {
            let a = if x >= bpp { rows[y * stride + x - bpp] } else { 0 };
            let b = if y > 0 { rows[(y - 1) * stride + x] } else { 0 };
            let c = if x >= bpp && y > 0 { rows[(y - 1) * stride + x - bpp] } else { 0 };
            let v = line[1 + x];
            rows[y * stride + x] = match filter {
                0 => v,
                1 => v.wrapping_add(a),
                2 => v.wrapping_add(b),
                3 => v.wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => {
                    let p = a as i16 + b as i16 - c as i16;
                    let (pa, pb, pc) = ((p - a as i16).abs(), (p - b as i16).abs(), (p - c as i16).abs());
                    v.wrapping_add(if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    })
                }
                f => panic!("unknown PNG filter {f}"),
            };
        }
    }
    let mut idx = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let bit = x * depth;
            let byte = rows[y * stride + bit / 8];
            idx.push(byte >> (8 - depth - bit % 8) & ((1u16 << depth) - 1) as u8);
        }
    }
    IndexedPng { w, h, idx, palette }
}

fn packbits(px: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < px.len() {
        let mut run = 1;
        while i + run < px.len() && px[i + run] == px[i] && run < 129 {
            run += 1;
        }
        if run >= 3 {
            out.extend_from_slice(&[(257 - run) as u8, px[i]]);
            i += run;
            continue;
        }
        let start = i;
        i += literal_run_len(&px[start..]);
        out.push((i - start - 1) as u8);
        out.extend_from_slice(&px[start..i]);
    }
    out
}

fn literal_run_len(px: &[u8]) -> usize {
    let mut n = 0;
    while n < px.len() && n < 128 && !(n + 2 < px.len() && px[n] == px[n + 1] && px[n] == px[n + 2]) {
        n += 1;
    }
    n
}
