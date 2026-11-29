//! Pose skeletons of the runner seen from the side, facing right (+x); facing
//! left is the mirrored sprite. Units are pixels, y down.

use std::ops::{Add, Mul, Sub};

pub const THIGH: f32 = 9.0;
pub const SHIN: f32 = 9.0;
pub const FOOT: f32 = 3.5;
pub const HEEL: f32 = 1.0;
pub const HIP_TO_SHOULDER: f32 = 11.5;
pub const HIP_R: f32 = 2.6;
pub const KNEE_R: f32 = 1.8;
pub const HEEL_R: f32 = 1.5;
pub const ELBOW_R: f32 = 1.4;
pub const HAND_R: f32 = 1.2;
pub const HIP_TO_NECK: f32 = 12.5;
pub const NECK_TO_HEAD_CENTRE: f32 = 4.8;
pub const HEAD_R: f32 = 3.4;
pub const UPPER_ARM: f32 = 7.0;
pub const FOREARM: f32 = 6.5;

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub hip: V,
    /// Forward lean of the torso from upright.
    pub torso: f32,
    /// Head tilt relative to the torso (positive looks down).
    pub head: f32,
    pub legs: FarNear<Leg>,
    pub arms: FarNear<Arm>,
    /// Whole body turned clockwise about its middle (a forward roll).
    pub spin: f32,
    /// How much the lowest point is pulled onto y = 0 (1: standing on it).
    pub ground: f32,
    /// Raised by this much after that (a running stride's flight).
    pub lift: f32,
    /// The whole body swung about the origin (the hands on a pipe) by this
    /// much, the feet going forward.
    pub swing: f32,
}

impl Pose {
    pub const fn new(torso: f32, legs: FarNear<Leg>, arms: FarNear<Arm>) -> Pose {
        Pose { hip: v(0.0, -19.0), torso, head: 0.0, legs, arms, spin: 0.0, ground: 1.0, lift: 0.0, swing: 0.0 }
    }

    pub const fn unanchored(mut self) -> Pose {
        self.ground = 0.0;
        self
    }

    pub const fn at(mut self, x: f32, y: f32) -> Pose {
        self.hip = v(x, y);
        self
    }

    pub const fn head(mut self, deg: f32) -> Pose {
        self.head = deg;
        self
    }

    pub const fn spin(mut self, deg: f32) -> Pose {
        self.spin = deg;
        self
    }

    pub const fn swing(mut self, deg: f32) -> Pose {
        self.swing = deg;
        self
    }

    pub const fn lift(mut self, px: f32) -> Pose {
        self.lift = px;
        self
    }

    pub fn limbs_swapped(&self) -> Pose {
        Pose { legs: self.legs.swapped(), arms: self.arms.swapped(), ..*self }
    }

    pub fn skeleton(&self) -> Skeleton {
        let td = up(self.torso);
        let hip = self.hip;
        let shoulder = self.shoulder();
        let neck = hip + td * HIP_TO_NECK;
        let head_up = up(self.torso + self.head);
        let head = neck + head_up * NECK_TO_HEAD_CENTRE;
        let legs = self.legs.map(|l| {
            let (knee, ankle) = match l.ankle_target {
                Some(t) => two_bone_ik(hip, t, THIGH, SHIN, v(1.0, -0.4)),
                None => {
                    let knee = hip + down(l.thigh) * THIGH;
                    (knee, knee + down(l.thigh - l.knee) * SHIN)
                }
            };
            let fd = down(angle_of(ankle - knee) + 90.0 - l.foot);
            LegJ { hip, knee, ankle, toe: ankle + fd * FOOT, heel: ankle - fd * HEEL }
        });
        let arms = self.arms.map(|a| {
            let (elbow, hand) = match a.hand_target {
                Some(t) => two_bone_ik(shoulder, t, UPPER_ARM, FOREARM, elbow_hint(t - shoulder)),
                None => {
                    let ua = self.torso + a.upper;
                    let elbow = shoulder + down(ua) * UPPER_ARM;
                    (elbow, elbow + down(ua + a.elbow) * FOREARM)
                }
            };
            ArmJ { shoulder, elbow, hand }
        });
        let mut s = Skeleton { hip, shoulder, neck, head, head_up, torso_dir: td, legs, arms };
        if self.spin != 0.0 {
            let pivot = hip + td * 6.0;
            let spin = self.spin;
            s.map(|p| pivot + (p - pivot).rot(spin));
            s.head_up = s.head_up.rot(spin);
            s.torso_dir = s.torso_dir.rot(spin);
        }
        if self.swing != 0.0 {
            let r = -self.swing;
            s.map(|p| p.rot(r));
            s.head_up = s.head_up.rot(r);
            s.torso_dir = s.torso_dir.rot(r);
        }
        let dy = -s.lowest_drawn_y() * self.ground - self.lift;
        s.map(|p| p + v(0.0, dy));
        s
    }

    fn ankle_at(&self, l: Leg) -> V {
        l.ankle_target.unwrap_or_else(|| self.hip + down(l.thigh) * THIGH + down(l.thigh - l.knee) * SHIN)
    }

    fn hand_at(&self, a: Arm) -> V {
        let ua = self.torso + a.upper;
        a.hand_target.unwrap_or_else(|| self.shoulder() + down(ua) * UPPER_ARM + down(ua + a.elbow) * FOREARM)
    }

    fn shoulder(&self) -> V {
        self.hip + up(self.torso) * HIP_TO_SHOULDER
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V {
    pub x: f32,
    pub y: f32,
}

impl V {
    pub fn dot(self, o: V) -> f32 {
        self.x * o.x + self.y * o.y
    }

    pub fn norm(self) -> V {
        let l = self.len();
        if l > 1e-6 { self * (1.0 / l) } else { v(0.0, 0.0) }
    }

    pub fn len(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// Rotated clockwise on screen (y down) by `deg`.
    pub fn rot(self, deg: f32) -> V {
        let (s, c) = deg.to_radians().sin_cos();
        v(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    pub fn lerp(self, o: V, t: f32) -> V {
        self + (o - self) * t
    }
}

impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        v(self.x + o.x, self.y + o.y)
    }
}

impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        v(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        v(self.x * k, self.y * k)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Leg {
    /// Thigh angle from straight down, positive forward (world frame).
    pub thigh: f32,
    /// Knee bend (the shin swings back by this much).
    pub knee: f32,
    /// Toes pointed down by this much from square to the shin.
    pub foot: f32,
    pub ankle_target: Option<V>,
}

impl Leg {
    pub const fn to(mut self, x: f32, y: f32) -> Leg {
        self.ankle_target = Some(v(x, y));
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Arm {
    /// Upper arm angle from the torso's down, positive forward.
    pub upper: f32,
    /// Elbow bend (the forearm swings forward by this much).
    pub elbow: f32,
    pub hand_target: Option<V>,
}

impl Arm {
    pub const fn to(mut self, x: f32, y: f32) -> Arm {
        self.hand_target = Some(v(x, y));
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FarNear<T> {
    pub far: T,
    pub near: T,
}

impl<T> FarNear<T> {
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> FarNear<U> {
        FarNear { far: f(self.far), near: f(self.near) }
    }

    fn swapped(self) -> FarNear<T> {
        FarNear { far: self.near, near: self.far }
    }

    fn both(&self) -> [&T; 2] {
        [&self.far, &self.near]
    }

    fn both_mut(&mut self) -> [&mut T; 2] {
        [&mut self.far, &mut self.near]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LegJ {
    pub hip: V,
    pub knee: V,
    pub ankle: V,
    pub toe: V,
    pub heel: V,
}

#[derive(Clone, Copy, Debug)]
pub struct ArmJ {
    pub shoulder: V,
    pub elbow: V,
    pub hand: V,
}

#[derive(Clone, Copy, Debug)]
pub struct Skeleton {
    pub hip: V,
    pub shoulder: V,
    pub neck: V,
    pub head: V,
    pub head_up: V,
    pub torso_dir: V,
    pub legs: FarNear<LegJ>,
    pub arms: FarNear<ArmJ>,
}

impl Skeleton {
    pub fn face(&self) -> V {
        self.head_up.rot(90.0)
    }

    fn map(&mut self, f: impl Fn(V) -> V) {
        for p in [&mut self.hip, &mut self.shoulder, &mut self.neck, &mut self.head] {
            *p = f(*p);
        }
        for l in self.legs.both_mut() {
            for p in [&mut l.hip, &mut l.knee, &mut l.ankle, &mut l.toe, &mut l.heel] {
                *p = f(*p);
            }
        }
        for a in self.arms.both_mut() {
            for p in [&mut a.shoulder, &mut a.elbow, &mut a.hand] {
                *p = f(*p);
            }
        }
    }

    fn lowest_drawn_y(&self) -> f32 {
        let mut low = f32::MIN;
        let mut see = |p: V, r: f32| low = low.max(p.y + r);
        see(self.head, HEAD_R);
        see(self.hip, HIP_R);
        see(self.shoulder, 3.0);
        for l in self.legs.both() {
            see(l.knee, KNEE_R);
            see(l.ankle, 1.5);
            see(l.toe, 1.5);
            see(l.heel, HEEL_R);
        }
        for a in self.arms.both() {
            see(a.elbow, ELBOW_R);
            see(a.hand, HAND_R);
        }
        low
    }
}

/// Unit vector `deg` degrees from straight down, positive toward the front.
pub fn down(deg: f32) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    v(s, c)
}

/// Unit vector `deg` degrees from straight up, positive toward the front.
pub fn up(deg: f32) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    v(s, -c)
}

pub const fn v(x: f32, y: f32) -> V {
    V { x, y }
}

pub const fn leg(thigh: f32, knee: f32, foot: f32) -> Leg {
    Leg { thigh, knee, foot, ankle_target: None }
}

pub const fn flat_footed(thigh: f32, knee: f32) -> Leg {
    Leg { thigh, knee, foot: thigh - knee, ankle_target: None }
}

pub const fn arm(upper: f32, elbow: f32) -> Arm {
    Arm { upper, elbow, hand_target: None }
}

/// Blend of two poses. A limb that reaches for a target in either is blended
/// by where its hand or ankle ends up.
pub fn lerp(a: &Pose, b: &Pose, t: f32) -> Pose {
    let f = |x: f32, y: f32| x + (y - x) * t;
    let reaches = |in_a: bool, in_b: bool| (in_a && t < 1.0) || (in_b && t > 0.0);
    let mut p = Pose {
        hip: a.hip.lerp(b.hip, t),
        torso: f(a.torso, b.torso),
        head: f(a.head, b.head),
        legs: a.legs,
        arms: a.arms,
        spin: f(a.spin, b.spin),
        ground: f(a.ground, b.ground),
        lift: f(a.lift, b.lift),
        swing: f(a.swing, b.swing),
    };
    let blend_leg = |la: Leg, lb: Leg| Leg {
        thigh: f(la.thigh, lb.thigh),
        knee: f(la.knee, lb.knee),
        foot: f(la.foot, lb.foot),
        ankle_target: reaches(la.ankle_target.is_some(), lb.ankle_target.is_some()).then(|| a.ankle_at(la).lerp(b.ankle_at(lb), t)),
    };
    let blend_arm = |aa: Arm, ab: Arm| Arm {
        upper: f(aa.upper, ab.upper),
        elbow: f(aa.elbow, ab.elbow),
        hand_target: reaches(aa.hand_target.is_some(), ab.hand_target.is_some()).then(|| a.hand_at(aa).lerp(b.hand_at(ab), t)),
    };
    p.legs = far_near(blend_leg(a.legs.far, b.legs.far), blend_leg(a.legs.near, b.legs.near));
    p.arms = far_near(blend_arm(a.arms.far, b.arms.far), blend_arm(a.arms.near, b.arms.near));
    p
}

pub const fn far_near<T>(far: T, near: T) -> FarNear<T> {
    FarNear { far, near }
}

fn angle_of(d: V) -> f32 {
    d.x.atan2(d.y).to_degrees()
}

fn elbow_hint(shoulder_to_hand: V) -> V {
    v(-shoulder_to_hand.y, shoulder_to_hand.x)
}

fn two_bone_ik(root: V, target: V, l1: f32, l2: f32, hint: V) -> (V, V) {
    let d = target - root;
    let dist = d.len().clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.01);
    let dir = d.norm();
    let a = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0).acos().to_degrees();
    let j1 = root + dir.rot(a) * l1;
    let j2 = root + dir.rot(-a) * l1;
    let joint = if (j1 - root).dot(hint) >= (j2 - root).dot(hint) { j1 } else { j2 };
    (joint, root + dir * dist)
}
