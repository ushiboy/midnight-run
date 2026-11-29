use std::io::Write;

const LEN_BASE: [u32; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_EXTRA: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u32; 30] =
    [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DIST_EXTRA: [u32; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

/// Bits out least significant first, as deflate packs them.
struct Bits {
    out: Vec<u8>,
    acc: u64,
    n: u32,
}

impl Bits {
    fn fixed_litlen(&mut self, s: u32) {
        match s {
            0..=143 => self.code(0x30 + s, 8),
            144..=255 => self.code(0x190 + s - 144, 9),
            256..=279 => self.code(s - 256, 7),
            _ => self.code(0xC0 + s - 280, 8),
        }
    }

    /// A Huffman code: sent most significant bit first.
    fn code(&mut self, v: u32, n: u32) {
        let mut r = 0;
        for i in 0..n {
            r |= ((v >> i) & 1) << (n - 1 - i);
        }
        self.put(r, n);
    }

    fn put(&mut self, v: u32, n: u32) {
        self.acc |= (v as u64) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
}

#[allow(dead_code)]
pub fn png(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for row in rgb.chunks_exact(w * 3) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let z = zlib(&raw);

    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::new();
    ihdr.write_all(&(w as u32).to_be_bytes()).unwrap();
    ihdr.write_all(&(h as u32).to_be_bytes()).unwrap();
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// A PNG of palette indices (4 bits a pixel up to 16 colours, else 8), index
/// 0 transparent if `clear`: the format a pixel editor keeps a sprite sheet
/// or a tileset in.
#[allow(dead_code)]
pub fn png_indexed(w: usize, h: usize, idx: &[u8], palette: &[[u8; 3]], clear: bool) -> Vec<u8> {
    assert!(palette.len() <= 256, "{} colours", palette.len());
    let depth = if palette.len() <= 16 { 4 } else { 8 };
    let mut raw = Vec::with_capacity((w + 1) * h);
    for row in idx.chunks_exact(w) {
        raw.push(0);
        if depth == 8 {
            raw.extend_from_slice(row);
        } else {
            for pair in row.chunks(2) {
                raw.push(pair[0] << 4 | pair.get(1).copied().unwrap_or(0));
            }
        }
    }
    let z = zlib(&raw);

    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::new();
    ihdr.write_all(&(w as u32).to_be_bytes()).unwrap();
    ihdr.write_all(&(h as u32).to_be_bytes()).unwrap();
    ihdr.extend_from_slice(&[depth, 3, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"PLTE", &palette.concat());
    if clear {
        chunk(&mut out, b"tRNS", &[0]);
    }
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = 0xffff_ffffu32;
    for &x in kind.iter().chain(data) {
        crc ^= x as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn zlib(raw: &[u8]) -> Vec<u8> {
    let mut z = vec![0x78, 0x01];
    z.extend_from_slice(&deflate(raw));
    z.extend_from_slice(&adler32(raw).to_be_bytes());
    z
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn deflate(data: &[u8]) -> Vec<u8> {
    const WINDOW: usize = 32768;
    const BFINAL: u32 = 1;
    const BTYPE_FIXED: u32 = 1;
    let mut bits = Bits { out: Vec::new(), acc: 0, n: 0 };
    bits.put(BFINAL, 1);
    bits.put(BTYPE_FIXED, 2);
    let mut head = vec![usize::MAX; 1 << 16];
    let hash = |i: usize| ((data[i] as usize) << 8 ^ (data[i + 1] as usize) << 4 ^ data[i + 2] as usize) & 0xFFFF;
    let mut i = 0;
    while i < data.len() {
        let mut best = (0usize, 0usize);
        if i + 3 <= data.len() {
            let h = hash(i);
            let j = head[h];
            head[h] = i;
            if j != usize::MAX && i - j <= WINDOW {
                let max = (data.len() - i).min(258);
                let mut n = 0;
                while n < max && data[j + n] == data[i + n] {
                    n += 1;
                }
                if n >= 3 {
                    best = (n, i - j);
                }
            }
        }
        if best.0 >= 3 {
            let (len, dist) = best;
            let k = LEN_BASE.iter().rposition(|&b| b as usize <= len).unwrap();
            bits.fixed_litlen(257 + k as u32);
            bits.put(len as u32 - LEN_BASE[k], LEN_EXTRA[k]);
            let d = DIST_BASE.iter().rposition(|&b| b as usize <= dist).unwrap();
            bits.code(d as u32, 5);
            bits.put(dist as u32 - DIST_BASE[d], DIST_EXTRA[d]);
            for p in i + 1..(i + len).min(data.len().saturating_sub(2)) {
                head[hash(p)] = p;
            }
            i += len;
        } else {
            bits.fixed_litlen(data[i] as u32);
            i += 1;
        }
    }
    bits.fixed_litlen(256);
    if bits.n > 0 {
        bits.out.push(bits.acc as u8);
    }
    bits.out
}
