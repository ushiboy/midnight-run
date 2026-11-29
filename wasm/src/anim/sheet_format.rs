#![allow(dead_code)]

const MAGIC: &[u8; 4] = b"MRS1";

pub struct SheetFrame {
    pub bbox: (u8, u8, u8, u8),
    pub px: Vec<u8>,
}

pub struct SheetAnim {
    pub name: String,
    pub origin: (i16, i16),
    pub frames: Vec<SheetFrame>,
}

pub fn write(anims: &[SheetAnim]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.push(anims.len() as u8);
    for a in anims {
        out.push(a.name.len() as u8);
        out.extend_from_slice(a.name.as_bytes());
        out.push(a.frames.len() as u8);
        out.extend_from_slice(&a.origin.0.to_le_bytes());
        out.extend_from_slice(&a.origin.1.to_le_bytes());
        for f in &a.frames {
            let (x0, y0, x1, y1) = f.bbox;
            out.extend_from_slice(&[x0, y0, x1, y1]);
            for pair in f.px.chunks(2) {
                out.push(pair[0] << 4 | pair.get(1).copied().unwrap_or(0));
            }
        }
    }
    out
}

pub fn read(data: &[u8]) -> Vec<SheetAnim> {
    let mut at = 0;
    let mut take = |n: usize| {
        let b = &data[at..at + n];
        at += n;
        b
    };
    assert_eq!(take(4), MAGIC, "not a packed sprite sheet");
    let count = take(1)[0] as usize;
    let mut anims = Vec::with_capacity(count);
    for _ in 0..count {
        let n = take(1)[0] as usize;
        let name = String::from_utf8_lossy(take(n)).into_owned();
        let frame_count = take(1)[0] as usize;
        let o = take(4);
        let origin = (i16::from_le_bytes([o[0], o[1]]), i16::from_le_bytes([o[2], o[3]]));
        let mut frames = Vec::with_capacity(frame_count);
        for _ in 0..frame_count {
            let b = take(4);
            let bbox = (b[0], b[1], b[2], b[3]);
            let len = (b[2] - b[0]) as usize * (b[3] - b[1]) as usize;
            let packed = take(len.div_ceil(2));
            let px = (0..len).map(|k| packed[k / 2] >> if k % 2 == 0 { 4 } else { 0 } & 0x0F).collect();
            frames.push(SheetFrame { bbox, px });
        }
        anims.push(SheetAnim { name, origin, frames });
    }
    anims
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_reads_back_as_written() {
        let anims = [SheetAnim { name: "idle".into(), origin: (48, -80), frames: vec![SheetFrame { bbox: (1, 2, 4, 3), px: vec![1, 15, 7] }] }];
        let back = read(&write(&anims));
        assert_eq!((back[0].name.as_str(), back[0].origin, back[0].frames[0].bbox), ("idle", (48, -80), (1, 2, 4, 3)));
        assert_eq!(back[0].frames[0].px, [1, 15, 7]);
        assert!(read(&write(&[])).is_empty());
    }
}
