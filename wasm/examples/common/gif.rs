use std::collections::HashMap;

const GLOBAL_TABLE_256: u8 = 0xF7;
const EXTENSION: u8 = 0x21;
const APPLICATION_EXT: u8 = 0xFF;
const GRAPHIC_CONTROL_EXT: u8 = 0xF9;
const IMAGE_SEPARATOR: u8 = 0x2C;
const TRAILER: u8 = 0x3B;
const MIN_CODE_SIZE: u8 = 8;

/// An animated GIF of RGB frames `w`×`h`, each shown for its delay in
/// hundredths of a second, looping forever. Up to 256 colours in all (any
/// beyond the first 256 seen are drawn as the nearest of those).
pub fn gif(w: usize, h: usize, frames: &[(Vec<u8>, u16)]) -> Vec<u8> {
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut index: HashMap<[u8; 3], u8> = HashMap::new();
    let mut indexed = Vec::with_capacity(frames.len());
    for (rgb, _) in frames {
        let px: Vec<u8> = rgb
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&c| {
                if let Some(&i) = index.get(&c) {
                    return i;
                }
                if palette.len() < 256 {
                    palette.push(c);
                    index.insert(c, (palette.len() - 1) as u8);
                    return (palette.len() - 1) as u8;
                }
                nearest(&palette, c)
            })
            .collect();
        indexed.push(px);
    }
    palette.resize(256, [0, 0, 0]);

    let mut out = Vec::new();
    logical_screen(&mut out, w, h, &palette);
    netscape_loop(&mut out);
    for (px, (_, delay)) in indexed.iter().zip(frames) {
        graphic_control(&mut out, *delay);
        image_descriptor(&mut out, w, h);
        out.push(MIN_CODE_SIZE);
        for block in lzw(px).chunks(255) {
            out.push(block.len() as u8);
            out.extend_from_slice(block);
        }
        out.push(0);
    }
    out.push(TRAILER);
    out
}

fn logical_screen(out: &mut Vec<u8>, w: usize, h: usize, palette: &[[u8; 3]]) {
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&(w as u16).to_le_bytes());
    out.extend_from_slice(&(h as u16).to_le_bytes());
    out.extend_from_slice(&[GLOBAL_TABLE_256, 0, 0]);
    for c in palette {
        out.extend_from_slice(c);
    }
}

fn netscape_loop(out: &mut Vec<u8>) {
    out.extend_from_slice(&[EXTENSION, APPLICATION_EXT, 0x0B]);
    out.extend_from_slice(b"NETSCAPE2.0");
    out.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);
}

fn graphic_control(out: &mut Vec<u8>, delay: u16) {
    out.extend_from_slice(&[EXTENSION, GRAPHIC_CONTROL_EXT, 0x04, 0x00]);
    out.extend_from_slice(&delay.to_le_bytes());
    out.extend_from_slice(&[0x00, 0x00]);
}

fn image_descriptor(out: &mut Vec<u8>, w: usize, h: usize) {
    out.push(IMAGE_SEPARATOR);
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(w as u16).to_le_bytes());
    out.extend_from_slice(&(h as u16).to_le_bytes());
    out.push(0);
}

fn nearest(palette: &[[u8; 3]], c: [u8; 3]) -> u8 {
    let d = |p: &[u8; 3]| (0..3).map(|i| (p[i] as i32 - c[i] as i32).pow(2)).sum::<i32>();
    palette.iter().enumerate().min_by_key(|(_, p)| d(p)).map(|(i, _)| i as u8).unwrap_or(0)
}

fn lzw(px: &[u8]) -> Vec<u8> {
    const CLEAR: u16 = 256;
    const END: u16 = 257;
    const MAX_CODES: u16 = 4096;
    let mut out = Vec::new();
    let (mut acc, mut nbits) = (0u32, 0u32);
    let mut width = 9u32;
    let mut emit = |code: u16, width: u32, out: &mut Vec<u8>| {
        acc |= (code as u32) << nbits;
        nbits += width;
        while nbits >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            nbits -= 8;
        }
    };
    let mut dict: HashMap<(u16, u8), u16> = HashMap::new();
    let mut next = 258u16;
    emit(CLEAR, width, &mut out);
    let mut cur: Option<u16> = None;
    for &b in px {
        let Some(c) = cur else {
            cur = Some(b as u16);
            continue;
        };
        if let Some(&code) = dict.get(&(c, b)) {
            cur = Some(code);
            continue;
        }
        emit(c, width, &mut out);
        if next == MAX_CODES {
            emit(CLEAR, width, &mut out);
            dict.clear();
            next = 258;
            width = 9;
        } else {
            // Wider codes from when the decoder's table (an entry behind
            // this one) reaches the width's last code.
            if next == (1 << width) && width < 12 {
                width += 1;
            }
            dict.insert((c, b), next);
            next += 1;
        }
        cur = Some(b as u16);
    }
    if let Some(c) = cur {
        emit(c, width, &mut out);
    }
    emit(END, width, &mut out);
    if nbits > 0 {
        out.push(acc as u8);
    }
    out
}
