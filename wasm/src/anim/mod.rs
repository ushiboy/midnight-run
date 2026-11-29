//! Poses face right. Ground animations are anchored at the feet (y = 0 is
//! the floor); the hang and climb at the corner of the ledge held (the wall
//! below x = 0, its top at y = 0).

use pose::{Pose, arm, far_near, flat_footed, leg, lerp};
use raster::{CANVAS_H, CANVAS_W, Frame, rasterize};

pub mod pose;
pub mod raster;
mod sheet_format;

const FEET_ANCHOR: (i32, i32) = (48, 80);
const LEDGE_ANCHOR: (i32, i32) = (48, 48);

static RUNNER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/runner.bin"));

const STAND: Pose = Pose::new(2.0, far_near(flat_footed(-5.0, 0.0), flat_footed(6.0, 3.0)), far_near(arm(-6.0, 12.0), arm(4.0, 14.0)));

const HANG: Pose = Pose::new(0.0, far_near(leg(-6.0, 20.0, 25.0), leg(6.0, 25.0, 30.0)), far_near(arm(0.0, 0.0).to(1.0, -0.5), arm(0.0, 0.0).to(-0.5, -0.5)))
    .unanchored()
    .at(-4.0, 24.5)
    .head(-8.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimId {
    Idle,
    Walk,
    Run,
    Skid,
    Jump,
    Leap,
    Flail,
    Land,
    HardLand,
    Roll,
    Hang,
    Climb,
    Collapse,
    Swing,
    WallSlide,
    WallKick,
    Vault,
}

impl AnimId {
    pub const ALL: [AnimId; 17] = [
        AnimId::Idle,
        AnimId::Walk,
        AnimId::Run,
        AnimId::Skid,
        AnimId::Jump,
        AnimId::Leap,
        AnimId::Flail,
        AnimId::Land,
        AnimId::HardLand,
        AnimId::Roll,
        AnimId::Hang,
        AnimId::Climb,
        AnimId::Collapse,
        AnimId::Swing,
        AnimId::WallSlide,
        AnimId::WallKick,
        AnimId::Vault,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AnimId::Idle => "idle",
            AnimId::Walk => "walk",
            AnimId::Run => "run",
            AnimId::Skid => "skid",
            AnimId::Jump => "jump",
            AnimId::Leap => "leap",
            AnimId::Flail => "flail",
            AnimId::Land => "land",
            AnimId::HardLand => "hard land",
            AnimId::Roll => "roll",
            AnimId::Hang => "hang",
            AnimId::Climb => "climb",
            AnimId::Collapse => "collapse",
            AnimId::Swing => "swing",
            AnimId::WallSlide => "wall slide",
            AnimId::WallKick => "wall kick",
            AnimId::Vault => "vault",
        }
    }

    pub fn anchored_at_ledge(self) -> bool {
        matches!(self, AnimId::Hang | AnimId::Climb | AnimId::Swing)
    }
}

pub struct Bank {
    anims: Vec<Vec<Frame>>,
}

impl Bank {
    pub fn from_sprite_sheet() -> Bank {
        Bank::load(RUNNER)
    }

    pub fn from_poses() -> Bank {
        let anims = AnimId::ALL
            .iter()
            .map(|&id| {
                let anchor = if id.anchored_at_ledge() { LEDGE_ANCHOR } else { FEET_ANCHOR };
                poses(id).iter().map(|p| rasterize(p, anchor)).collect()
            })
            .collect();
        Bank { anims }
    }

    pub fn is_empty(&self, id: AnimId) -> bool {
        self.len(id) == 0
    }

    /// Frame `i` of `id`, clamped to the last one.
    pub fn frame(&self, id: AnimId, i: usize) -> &Frame {
        let frames = &self.anims[id as usize];
        &frames[i.min(frames.len() - 1)]
    }

    pub fn len(&self, id: AnimId) -> usize {
        self.anims[id as usize].len()
    }

    fn load(data: &[u8]) -> Bank {
        let sheet = sheet_format::read(data);
        assert_eq!(sheet.len(), AnimId::ALL.len(), "the sprite sheet has {} animations", sheet.len());
        let anims = AnimId::ALL
            .iter()
            .zip(sheet)
            .map(|(id, a)| {
                assert_eq!(a.name, id.name(), "the sprite sheet's animations are out of order");
                let anchor = (a.origin.0 as i32, a.origin.1 as i32);
                a.frames
                    .into_iter()
                    .map(|f| {
                        let (x0, y0, x1, y1) = (f.bbox.0 as usize, f.bbox.1 as usize, f.bbox.2 as usize, f.bbox.3 as usize);
                        let w = x1 - x0;
                        let mut px = vec![0u8; CANVAS_W * CANVAS_H];
                        for (k, &v) in f.px.iter().enumerate() {
                            px[(y0 + k / w) * CANVAS_W + x0 + k % w] = v;
                        }
                        Frame { px, anchor, drawn_x: x0..x1, drawn_y: y0..y1 }
                    })
                    .collect()
            })
            .collect();
        Bank { anims }
    }
}

#[derive(Clone, Copy)]
struct Key {
    at: f32,
    pose: Pose,
}

fn poses(id: AnimId) -> Vec<Pose> {
    match id {
        AnimId::Idle => {
            let inhale = Pose::new(3.0, far_near(flat_footed(-5.0, 2.0), flat_footed(6.0, 5.0)), far_near(arm(-5.0, 14.0), arm(5.0, 16.0))).head(-2.0);
            cycle(&[STAND, inhale], 8)
        }
        AnimId::Walk => {
            let contact = Pose::new(4.0, far_near(leg(-22.0, 12.0, 25.0), leg(24.0, 4.0, -12.0)), far_near(arm(22.0, 20.0), arm(-24.0, 18.0)));
            let passing = Pose::new(5.0, far_near(leg(14.0, 45.0, 12.0), flat_footed(2.0, 8.0)), far_near(arm(2.0, 16.0), arm(-2.0, 14.0)));
            cycle(&[contact, passing, contact.limbs_swapped(), passing.limbs_swapped()], 8)
        }
        AnimId::Run => {
            let strike = Pose::new(14.0, far_near(leg(-28.0, 75.0, 35.0), leg(28.0, 18.0, -5.0)), far_near(arm(42.0, 90.0), arm(-105.0, 100.0)));
            let load = Pose::new(14.0, far_near(leg(15.0, 115.0, 25.0), flat_footed(8.0, 32.0)), far_near(arm(15.0, 88.0), arm(-70.0, 90.0)));
            let push = Pose::new(16.0, far_near(leg(55.0, 95.0, 10.0), leg(-30.0, 8.0, 40.0)), far_near(arm(-60.0, 85.0), arm(12.0, 88.0)));
            let flight = Pose::new(15.0, far_near(leg(50.0, 55.0, 0.0), leg(-38.0, 55.0, 35.0)), far_near(arm(-92.0, 95.0), arm(38.0, 90.0))).lift(2.0);
            let half = [strike, load, push, flight];
            let mut keys = half.to_vec();
            keys.extend(half.iter().map(Pose::limbs_swapped));
            keys
        }
        AnimId::Skid => {
            vec![Pose::new(-14.0, far_near(flat_footed(-4.0, 45.0), leg(38.0, 6.0, -20.0)), far_near(arm(-30.0, 30.0), arm(55.0, 40.0))).head(-6.0)]
        }
        AnimId::Jump => {
            let keys = [
                Pose::new(2.0, far_near(leg(-5.0, 20.0, 40.0), leg(15.0, 30.0, 30.0)), far_near(arm(150.0, 20.0), arm(165.0, 15.0))),
                Pose::new(6.0, far_near(leg(30.0, 70.0, 20.0), leg(45.0, 80.0, 15.0)), far_near(arm(110.0, 30.0), arm(120.0, 25.0))),
                Pose::new(12.0, far_near(leg(55.0, 100.0, 10.0), leg(70.0, 110.0, 5.0)), far_near(arm(70.0, 60.0), arm(80.0, 50.0))),
                Pose::new(8.0, far_near(leg(25.0, 50.0, 15.0), leg(40.0, 55.0, 10.0)), far_near(arm(70.0, 30.0), arm(90.0, 25.0))),
                Pose::new(6.0, far_near(leg(10.0, 25.0, 10.0), leg(22.0, 30.0, 5.0)), far_near(arm(60.0, 25.0), arm(80.0, 20.0))),
            ];
            keys.map(Pose::unanchored).to_vec()
        }
        AnimId::Leap => {
            let keys = [
                Pose::new(18.0, far_near(leg(-40.0, 35.0, 45.0), leg(65.0, 40.0, 0.0)), far_near(arm(70.0, 60.0), arm(-50.0, 60.0))).at(0.0, -20.0),
                Pose::new(16.0, far_near(leg(-30.0, 60.0, 40.0), leg(70.0, 60.0, 5.0)), far_near(arm(80.0, 50.0), arm(-30.0, 70.0))).at(0.0, -20.0),
                Pose::new(14.0, far_near(leg(-5.0, 90.0, 30.0), leg(65.0, 75.0, 10.0)), far_near(arm(85.0, 50.0), arm(20.0, 80.0))).at(0.0, -20.0),
                Pose::new(12.0, far_near(leg(30.0, 80.0, 15.0), leg(55.0, 55.0, 5.0)), far_near(arm(75.0, 40.0), arm(55.0, 50.0))),
                Pose::new(10.0, far_near(leg(30.0, 45.0, 5.0), leg(40.0, 35.0, 0.0)), far_near(arm(65.0, 30.0), arm(70.0, 30.0))),
            ];
            keys.map(Pose::unanchored).to_vec()
        }
        AnimId::Flail => {
            vec![
                Pose::new(-6.0, far_near(leg(-10.0, 40.0, 20.0), leg(35.0, 70.0, 10.0)), far_near(arm(150.0, 30.0), arm(100.0, 10.0))).head(-10.0).unanchored(),
                Pose::new(-6.0, far_near(leg(30.0, 70.0, 10.0), leg(-5.0, 35.0, 20.0)), far_near(arm(100.0, 20.0), arm(170.0, 30.0))).head(-10.0).unanchored(),
            ]
        }
        AnimId::Land => vec![
            Pose::new(18.0, far_near(flat_footed(30.0, 55.0), flat_footed(40.0, 60.0)), far_near(arm(30.0, 40.0), arm(45.0, 35.0))),
            Pose::new(35.0, far_near(flat_footed(55.0, 105.0), flat_footed(65.0, 110.0)), far_near(arm(45.0, 40.0), arm(55.0, 35.0))).head(-10.0),
            Pose::new(45.0, far_near(flat_footed(70.0, 130.0), flat_footed(80.0, 135.0)), far_near(arm(30.0, 30.0), arm(40.0, 25.0))).head(-15.0),
        ],
        AnimId::HardLand => vec![
            Pose::new(65.0, far_near(flat_footed(75.0, 135.0), flat_footed(85.0, 140.0)), far_near(arm(-50.0, 5.0), arm(-40.0, 5.0))).head(-5.0),
            Pose::new(50.0, far_near(flat_footed(65.0, 120.0), flat_footed(75.0, 125.0)), far_near(arm(-20.0, 20.0), arm(-10.0, 20.0))),
            Pose::new(18.0, far_near(flat_footed(30.0, 55.0), flat_footed(40.0, 60.0)), far_near(arm(10.0, 30.0), arm(20.0, 30.0))),
        ],
        AnimId::Roll => {
            let tuck = Pose::new(40.0, far_near(leg(95.0, 140.0, 10.0), leg(105.0, 145.0, 10.0)), far_near(arm(-10.0, 90.0), arm(0.0, 90.0))).head(30.0);
            (0..8).map(|i| tuck.spin(i as f32 * 45.0)).collect()
        }
        AnimId::Hang => (0..4)
            .map(|i| {
                let s = [0.0, 4.0, 0.0, -4.0][i];
                let mut p = HANG;
                p.legs.far.thigh += s;
                p.legs.near.thigh += s * 0.7;
                p.legs.near.knee += s.abs();
                p
            })
            .collect(),
        AnimId::Climb => {
            let pull = Pose::new(
                8.0,
                far_near(leg(0.0, 0.0, 20.0).to(-4.0, 30.0), leg(0.0, 0.0, 10.0).to(-3.5, 19.0)),
                far_near(arm(0.0, 0.0).to(1.0, -0.5), arm(0.0, 0.0).to(-0.5, -0.5)),
            )
            .unanchored()
            .at(-5.0, 12.0);
            let over = Pose::new(
                50.0,
                far_near(leg(0.0, 0.0, 20.0).to(-4.0, 21.0), leg(0.0, 0.0, 10.0).to(2.0, -1.5)),
                far_near(arm(0.0, 0.0).to(3.0, -0.5), arm(0.0, 0.0).to(1.0, -0.5)),
            )
            .unanchored()
            .at(-2.0, 3.0)
            .head(10.0);
            let knee = Pose::new(
                45.0,
                far_near(leg(0.0, 0.0, 20.0).to(-3.5, 9.0), leg(0.0, 0.0, 10.0).to(6.0, -1.5)),
                far_near(arm(0.0, 0.0).to(8.0, -0.5), arm(0.0, 0.0).to(6.0, -0.5)),
            )
            .unanchored()
            .at(3.0, -5.0);
            let rise =
                Pose::new(30.0, far_near(leg(0.0, 0.0, 10.0).to(4.0, -3.0), leg(0.0, 0.0, 0.0).to(10.0, -1.5)), far_near(arm(20.0, 30.0), arm(30.0, 30.0)))
                    .unanchored()
                    .at(8.0, -12.0);
            let stand = STAND.at(10.0, -19.0);
            eased_timeline(&[key(0.0, HANG), key(0.3, pull), key(0.5, over), key(0.7, knee), key(0.85, rise), key(1.0, stand)], 10)
        }
        AnimId::Swing => {
            let base =
                Pose::new(0.0, far_near(leg(-4.0, 15.0, 25.0), leg(6.0, 20.0, 30.0)), far_near(arm(0.0, 0.0).to(-0.5, -0.5), arm(0.0, 0.0).to(0.5, -0.5)))
                    .unanchored()
                    .at(-0.5, 24.5)
                    .head(-5.0);
            (0..9)
                .map(|i| {
                    let a = -60.0 + 15.0 * i as f32;
                    let mut p = base.swing(a);
                    if a > 0.0 {
                        p.legs.far.thigh += a * 0.6;
                        p.legs.near.thigh += a * 0.7;
                        p.legs.far.knee += a * 0.3;
                        p.legs.near.knee += a * 0.2;
                    } else {
                        p.legs.far.thigh += a * 0.3;
                        p.legs.near.thigh += a * 0.2;
                        p.legs.far.knee -= a * 0.8;
                        p.legs.near.knee -= a * 0.6;
                        p.torso += a * 0.1;
                    }
                    p
                })
                .collect()
        }
        AnimId::Vault => {
            let plant = Pose::new(
                42.0,
                far_near(leg(70.0, 105.0, 10.0), leg(25.0, 70.0, 20.0)),
                far_near(arm(0.0, 0.0).to(19.0, -29.0), arm(0.0, 0.0).to(17.0, -30.0)),
            )
            .unanchored()
            .at(0.0, -16.0)
            .head(-12.0);
            let over =
                Pose::new(38.0, far_near(leg(100.0, 125.0, 0.0), leg(85.0, 110.0, 0.0)), far_near(arm(0.0, 0.0).to(4.0, -0.5), arm(0.0, 0.0).to(7.0, -0.5)))
                    .at(-2.0, -11.0)
                    .head(-10.0);
            let reach = Pose::new(14.0, far_near(leg(35.0, 55.0, 10.0), leg(-15.0, 30.0, 30.0)), far_near(arm(40.0, 60.0), arm(-50.0, 70.0)));
            eased_timeline(&[key(0.0, plant), key(0.55, over), key(1.0, reach)], 5)
        }
        AnimId::WallSlide => vec![
            Pose::new(5.0, far_near(leg(10.0, 30.0, 30.0), leg(55.0, 75.0, 0.0)), far_near(arm(110.0, 30.0), arm(140.0, 20.0)))
                .unanchored()
                .at(-1.0, -19.0)
                .head(-10.0),
            Pose::new(2.0, far_near(leg(0.0, 10.0, 30.0), leg(20.0, 20.0, 20.0)), far_near(arm(150.0, 10.0), arm(165.0, 5.0)))
                .unanchored()
                .at(-1.0, -19.0)
                .head(-15.0),
        ],
        AnimId::WallKick => {
            vec![Pose::new(20.0, far_near(leg(60.0, 80.0, 10.0), leg(-45.0, 15.0, 45.0)), far_near(arm(-40.0, 40.0), arm(70.0, 40.0))).unanchored().head(-10.0)]
        }
        AnimId::Collapse => {
            let lying = Pose::new(0.0, far_near(leg(-5.0, 10.0, 30.0), leg(5.0, 15.0, 30.0)), far_near(arm(160.0, 10.0), arm(140.0, 20.0)));
            vec![
                Pose::new(65.0, far_near(flat_footed(75.0, 135.0), flat_footed(85.0, 140.0)), far_near(arm(-50.0, 5.0), arm(-40.0, 5.0))),
                Pose::new(50.0, far_near(flat_footed(65.0, 120.0), flat_footed(75.0, 125.0)), far_near(arm(60.0, 20.0), arm(80.0, 20.0))).spin(25.0),
                Pose::new(30.0, far_near(leg(20.0, 40.0, 10.0), leg(30.0, 50.0, 10.0)), far_near(arm(120.0, 20.0), arm(140.0, 20.0))).spin(55.0),
                lying.spin(85.0),
            ]
        }
    }
}

fn cycle(keys: &[Pose], n: usize) -> Vec<Pose> {
    (0..n)
        .map(|i| {
            let t = i as f32 * keys.len() as f32 / n as f32;
            let k = t.floor() as usize;
            lerp(&keys[k % keys.len()], &keys[(k + 1) % keys.len()], t.fract())
        })
        .collect()
}

const fn key(at: f32, pose: Pose) -> Key {
    Key { at, pose }
}

fn eased_timeline(keys: &[Key], n: usize) -> Vec<Pose> {
    (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32;
            let k = keys.windows(2).position(|w| t <= w[1].at).unwrap_or(keys.len() - 2);
            let (a, b) = (keys[k], keys[k + 1]);
            let u = ((t - a.at) / (b.at - a.at)).clamp(0.0, 1.0);
            lerp(&a.pose, &b.pose, smoothstep(u))
        })
        .collect()
}

fn smoothstep(u: f32) -> f32 {
    u * u * (3.0 - 2.0 * u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sprite_sheet_is_what_the_poses_draw() {
        let (sheet, baked) = (Bank::from_sprite_sheet(), Bank::from_poses());
        for id in AnimId::ALL {
            assert_eq!(sheet.len(id), baked.len(id), "{}: frame count differs (run `pnpm art`)", id.name());
            for i in 0..baked.len(id) {
                let (a, b) = (sheet.frame(id, i), baked.frame(id, i));
                assert!(
                    a.px == b.px && a.anchor == b.anchor && a.drawn_x == b.drawn_x && a.drawn_y == b.drawn_y,
                    "{} frame {i} differs from the poses (run `pnpm art`)",
                    id.name()
                );
            }
        }
    }
}
