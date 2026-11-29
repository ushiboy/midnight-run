//! Turns a pose into a 4bpp sprite frame (palette indices 0..=15, 0 is
//! transparent): limbs as shaded capsules in hoodie, jeans and sneakers, a
//! dark contour where a limb crosses the same cloth, and a dark outline.

use std::ops::Range;

use super::pose::{ArmJ, ELBOW_R, HAND_R, HEAD_R, HEEL_R, HIP_R, KNEE_R, LegJ, Pose, Skeleton, V, v};

pub const CANVAS_W: usize = 96;
pub const CANVAS_H: usize = 96;

pub mod color {
    pub const OUTLINE: u8 = 1;
    pub const SKIN: [u8; 3] = [2, 3, 4];
    pub const HAIR: [u8; 3] = [5, 6, 6];
    pub const HOOD: [u8; 3] = [7, 8, 9];
    pub const JEANS: [u8; 3] = [10, 11, 12];
    pub const SHOE: [u8; 3] = [13, 14, 14];
    pub const SOLE: u8 = 15;
}

pub struct Frame {
    pub px: Vec<u8>,
    pub anchor: (i32, i32),
    pub drawn_x: Range<usize>,
    pub drawn_y: Range<usize>,
}

impl Frame {
    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.px[y * CANVAS_W + x]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mat {
    None,
    Skin,
    Hair,
    Hood,
    Jeans,
    Shoe,
}

impl Mat {
    fn ramp(self) -> [u8; 3] {
        match self {
            Mat::None => [0; 3],
            Mat::Skin => color::SKIN,
            Mat::Hair => color::HAIR,
            Mat::Hood => color::HOOD,
            Mat::Jeans => color::JEANS,
            Mat::Shoe => color::SHOE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DrawLayer {
    None,
    FarArm,
    FarLeg,
    Body,
    Head,
    NearLeg,
    NearArm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shading {
    Round,
    Flat,
}

#[derive(Clone, Copy)]
struct Limb {
    a: V,
    b: V,
    ra: f32,
    rb: f32,
    mat: Mat,
    layer: DrawLayer,
    far: bool,
    sole: Option<V>,
    shading: Shading,
}

impl Limb {
    fn new(a: V, b: V, ra: f32, rb: f32, mat: Mat, layer: DrawLayer) -> Limb {
        Limb { a, b, ra, rb, mat, layer, far: false, sole: None, shading: Shading::Round }
    }

    fn far(self, far: bool) -> Limb {
        Limb { far, ..self }
    }

    fn sole(self, toward: V) -> Limb {
        Limb { sole: Some(toward), ..self }
    }

    fn flat(self) -> Limb {
        Limb { shading: Shading::Flat, ..self }
    }
}

struct Canvas {
    px: Vec<u8>,
    layer: Vec<DrawLayer>,
    mat: Vec<Mat>,
    ox: f32,
    oy: f32,
}

impl Canvas {
    fn body(&mut self, s: &Skeleton) {
        self.disc(s.hip, HIP_R, Mat::Jeans, DrawLayer::Body, false);
        self.capsule(Limb::new(s.hip + s.torso_dir * 1.0, s.shoulder - s.torso_dir * 1.5, 2.8, 2.9, Mat::Hood, DrawLayer::Body));
    }

    fn hood(&mut self, c: V, head_up: V, face: V, shoulder: V) {
        let before = self.px.clone();
        for part in [hood_back(c, head_up, face, shoulder), hood_crown(c, head_up, face), hood_brim(c, head_up, face)] {
            self.capsule(part.flat());
        }
        self.shade_hood_edges(&before, face);
    }

    fn shade_hood_edges(&mut self, before: &[u8], face: V) {
        let back = if face.x >= 0.0 { -1 } else { 1 };
        let px = self.px.clone();
        let empty = |x: i32, y: i32| !(0..CANVAS_W as i32).contains(&x) || !(0..CANVAS_H as i32).contains(&y) || px[y as usize * CANVAS_W + x as usize] == 0;
        for i in 0..CANVAS_W * CANVAS_H {
            if px[i] == before[i] || self.mat[i] != Mat::Hood {
                continue;
            }
            let (x, y) = ((i % CANVAS_W) as i32, (i / CANVAS_W) as i32);
            if empty(x, y - 1) {
                self.px[i] = color::HOOD[2];
            } else if empty(x + back, y) || empty(x, y + 1) {
                self.px[i] = color::HOOD[0];
            }
        }
    }

    fn face_under_hood(&mut self, c: V, head_up: V, face: V) {
        for (i, p) in self.pixels_near_box(c, c, HEAD_R) {
            let d = p - c;
            if d.len() > HEAD_R {
                continue;
            }
            let (u, w) = (d.dot(face), d.dot(head_up));
            if u < -0.3 || w > 0.2 {
                continue;
            }
            let n = d * (1.0 / HEAD_R);
            if u < 0.9 {
                self.set(i, color::HOOD[0], Mat::Hair, DrawLayer::Head);
            } else if w > -0.8 {
                self.set(i, color::SKIN[0], Mat::Skin, DrawLayer::Head);
            } else {
                self.set(i, color::SKIN[tone(n).max(1)], Mat::Skin, DrawLayer::Head);
            }
        }
    }

    fn leg(&mut self, l: &LegJ, layer: DrawLayer, far: bool) {
        self.capsule(Limb::new(l.hip, l.knee, 2.1, KNEE_R, Mat::Jeans, layer).far(far));
        self.capsule(Limb::new(l.knee, l.ankle, KNEE_R, 1.4, Mat::Jeans, layer).far(far));
        let sole = (l.toe - l.heel).norm().rot(90.0);
        self.capsule(Limb::new(l.heel, l.toe, HEEL_R, 1.3, Mat::Shoe, layer).far(far).sole(sole));
    }

    fn arm(&mut self, a: &ArmJ, layer: DrawLayer, far: bool) {
        self.capsule(Limb::new(a.shoulder, a.elbow, 1.6, ELBOW_R, Mat::Hood, layer).far(far));
        self.capsule(Limb::new(a.elbow, a.hand, ELBOW_R, HAND_R, Mat::Hood, layer).far(far));
        self.disc(a.hand, HAND_R, Mat::Skin, layer, far);
    }

    fn disc(&mut self, c: V, r: f32, m: Mat, layer: DrawLayer, far: bool) {
        self.capsule(Limb::new(c, c, r, r, m, layer).far(far));
    }

    fn new(anchor: (i32, i32)) -> Self {
        Canvas {
            px: vec![0; CANVAS_W * CANVAS_H],
            layer: vec![DrawLayer::None; CANVAS_W * CANVAS_H],
            mat: vec![Mat::None; CANVAS_W * CANVAS_H],
            ox: anchor.0 as f32,
            oy: anchor.1 as f32,
        }
    }

    fn capsule(&mut self, limb: Limb) {
        let Limb { a, b, ra, rb, mat: m, layer, far, sole, shading } = limb;
        let ab = b - a;
        let len2 = ab.dot(ab);
        for (i, p) in self.pixels_near_box(a, b, ra.max(rb)) {
            let t = if len2 > 1e-6 { ((p - a).dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let c = a + ab * t;
            let r = ra + (rb - ra) * t;
            let d = p - c;
            if d.len() > r {
                continue;
            }
            let n = d * (1.0 / r.max(0.01));
            let k = if shading == Shading::Flat { 1 } else { tone(n) };
            let k = if far { k.saturating_sub(1) } else { k };
            let mut col = m.ramp()[k];
            if let Some(sn) = sole
                && n.dot(sn) > 0.3
            {
                col = color::SOLE;
            }
            self.set(i, col, m, layer);
        }
    }

    fn pixels_near_box(&self, a: V, b: V, r: f32) -> impl Iterator<Item = (usize, V)> + use<> {
        let (ox, oy) = (self.ox, self.oy);
        let x0 = ((a.x.min(b.x) - r + ox).floor() as i32).max(0);
        let x1 = ((a.x.max(b.x) + r + ox).ceil() as i32).min(CANVAS_W as i32 - 1);
        let y0 = ((a.y.min(b.y) - r + oy).floor() as i32).max(0);
        let y1 = ((a.y.max(b.y) + r + oy).ceil() as i32).min(CANVAS_H as i32 - 1);
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (y as usize * CANVAS_W + x as usize, v(x as f32 + 0.5 - ox, y as f32 + 0.5 - oy))))
    }

    fn set(&mut self, i: usize, c: u8, m: Mat, layer: DrawLayer) {
        self.px[i] = c;
        self.mat[i] = m;
        self.layer[i] = layer;
    }

    fn contours(&mut self) {
        let (px, mat, layer) = (self.px.clone(), self.mat.clone(), self.layer.clone());
        for y in 0..CANVAS_H {
            for x in 0..CANVAS_W {
                let i = y * CANVAS_W + x;
                if mat[i] == Mat::None {
                    continue;
                }
                let over = neighbours(x, y).any(|j| mat[j] == mat[i] && layer[j] > layer[i]);
                if over {
                    let ramp = mat[i].ramp();
                    self.px[i] = if px[i] == ramp[0] { color::OUTLINE } else { ramp[0] };
                }
            }
        }
    }

    fn outline(&mut self) {
        let px = self.px.clone();
        for y in 0..CANVAS_H {
            for x in 0..CANVAS_W {
                let i = y * CANVAS_W + x;
                if px[i] == 0 && neighbours(x, y).any(|j| px[j] != 0) {
                    self.px[i] = color::OUTLINE;
                }
            }
        }
    }
}

pub fn rasterize(pose: &Pose, anchor: (i32, i32)) -> Frame {
    let s = pose.skeleton();
    let mut cv = Canvas::new(anchor);
    cv.arm(&s.arms.far, DrawLayer::FarArm, true);
    cv.leg(&s.legs.far, DrawLayer::FarLeg, true);
    cv.body(&s);
    let face = s.face();
    cv.hood(s.head, s.head_up, face, s.shoulder);
    cv.face_under_hood(s.head, s.head_up, face);
    cv.leg(&s.legs.near, DrawLayer::NearLeg, false);
    cv.arm(&s.arms.near, DrawLayer::NearArm, false);
    cv.contours();
    cv.outline();

    let (mut x0, mut y0, mut x1, mut y1) = (CANVAS_W, CANVAS_H, 0, 0);
    for y in 0..CANVAS_H {
        for x in 0..CANVAS_W {
            if cv.px[y * CANVAS_W + x] != 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x0 > x1 {
        (x0, y0, x1, y1) = (0, 0, 0, 0);
    }
    Frame { px: cv.px, anchor, drawn_x: x0..x1, drawn_y: y0..y1 }
}

fn tone(n: V) -> usize {
    let k = n.dot(light_dir());
    if k > 0.45 {
        2
    } else if k < -0.35 {
        0
    } else {
        1
    }
}

fn light_dir() -> V {
    v(0.45, -0.9).norm()
}

fn hood_back(c: V, head_up: V, face: V, shoulder: V) -> Limb {
    Limb::new(c - face * 1.4 - head_up * 0.6, shoulder - face * 1.5, 2.4, 1.8, Mat::Hood, DrawLayer::Body)
}

fn hood_crown(c: V, head_up: V, face: V) -> Limb {
    Limb::new(c - face * 0.9 + head_up * 0.5, c + face * 0.3 + head_up * 0.6, HEAD_R + 0.2, HEAD_R - 0.2, Mat::Hood, DrawLayer::Body)
}

fn hood_brim(c: V, head_up: V, face: V) -> Limb {
    Limb::new(c + face * 0.6 + head_up * 1.6, c + face * 1.3 + head_up * 1.3, 2.4, 2.3, Mat::Hood, DrawLayer::Body)
}

fn neighbours(x: usize, y: usize) -> impl Iterator<Item = usize> {
    [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].into_iter().filter_map(move |(dx, dy)| {
        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
        ((0..CANVAS_W as i32).contains(&nx) && (0..CANVAS_H as i32).contains(&ny)).then(|| ny as usize * CANVAS_W + nx as usize)
    })
}

#[cfg(test)]
mod tests {
    use super::color;
    use crate::render::PLAYER_PAL;

    fn brightness(i: u8) -> u32 {
        PLAYER_PAL[i as usize].iter().map(|&c| c as u32).sum()
    }

    #[test]
    fn each_ramp_runs_from_shadow_to_light_and_the_outline_is_darkest() {
        for ramp in [color::SKIN, color::HAIR, color::HOOD, color::JEANS, color::SHOE] {
            assert!(ramp.windows(2).all(|w| brightness(w[0]) <= brightness(w[1])), "{ramp:?}");
            assert!(brightness(color::OUTLINE) < brightness(ramp[0]), "{ramp:?}");
        }
    }
}
