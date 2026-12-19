use crate::anim::AnimId;
use crate::player::{self, Player, State};

const SWING_FRAME_FIRST_DEG: f32 = -60.0;
const SWING_FRAME_STEP_DEG: f32 = 15.0;
const SWING_FRAMES: usize = 9;

const PACKED_LEN: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Figure {
    pub anim: AnimId,
    pub frame: u8,
    pub x: i16,
    pub y: i16,
    pub flip: bool,
}

impl Figure {
    pub fn of(p: &Player) -> Figure {
        let (anim, frame) = pick_frame(p);
        let (x, y) = if anim.anchored_at_ledge() { (p.grip.x, p.grip.y) } else { (p.x, p.y) };
        Figure { anim, frame: frame as u8, x: x.round() as i16, y: y.round() as i16, flip: p.facing < 0.0 }
    }
}

pub fn pick_frame(p: &Player) -> (AnimId, usize) {
    let speed = p.vx.abs();
    match p.state {
        State::Ground if p.land_timer > 0 => (AnimId::Land, if p.land_timer > player::LAND_FRAMES / 2 { 1 } else { 0 }),
        State::Ground if speed < 0.05 => (AnimId::Idle, (p.clock / 15) as usize % 8),
        State::Ground if speed < player::WALK_MAX => (AnimId::Walk, (p.stride * 8.0) as usize % 8),
        State::Ground => (AnimId::Run, (p.stride * 8.0) as usize % 8),
        State::Skid => (AnimId::Skid, 0),
        State::Air if p.kick_timer > 0 => (AnimId::WallKick, 0),
        State::WallSlide(t) => (AnimId::WallSlide, if t + 12 >= player::WALL_GRIP_FRAMES { 1 } else { 0 }),
        State::Air => {
            if p.drop_from_apex() > player::SAFE_FALL && p.vy > 0.0 {
                return (AnimId::Flail, (p.clock / 6) as usize % 2);
            }
            let id = if p.takeoff_speed > 1.6 { AnimId::Leap } else { AnimId::Jump };
            let t = ((p.vy + 4.0) / 8.0).clamp(0.0, 1.0);
            (id, (t * 4.0).round() as usize)
        }
        State::Roll(t) => (AnimId::Roll, t as usize * 8 / player::ROLL_FRAMES as usize),
        State::Absorb(t) => (
            AnimId::Land,
            if t < 6 {
                2
            } else if t < 12 {
                1
            } else {
                0
            },
        ),
        State::HardLand(t) => (
            AnimId::HardLand,
            if t < 30 {
                0
            } else if t < 42 {
                1
            } else {
                2
            },
        ),
        State::Hang => match p.low_hold_from {
            Some(from) => (AnimId::Climb, (from * 10 / player::CLIMB_FRAMES) as usize),
            None => (AnimId::Hang, (p.clock / 16) as usize % 4),
        },
        State::Climb(t) => (AnimId::Climb, t as usize * 10 / player::CLIMB_FRAMES as usize),
        State::LowerToHang(t) => (AnimId::Climb, 9 - (t as usize * 10 / player::LOWER_FRAMES as usize).min(9)),
        State::Swing => {
            let local = p.swing_a.to_degrees() * p.facing;
            let step = ((local - SWING_FRAME_FIRST_DEG) / SWING_FRAME_STEP_DEG).round();
            (AnimId::Swing, step.clamp(0.0, (SWING_FRAMES - 1) as f32) as usize)
        }
        State::Collapse(t) => (AnimId::Collapse, (t as usize / 6).min(3)),
        State::Vault(t) => (AnimId::Vault, (t as usize * 5 / p.vault.frames.max(1) as usize).min(4)),
    }
}

pub fn pack(figures: &[Figure]) -> Vec<u8> {
    figures.iter().flat_map(packed).collect()
}

/// `None` when the bytes are not whole figures or name an animation this
/// build does not have.
pub fn unpack(bytes: &[u8]) -> Option<Vec<Figure>> {
    let (chunks, rest) = bytes.as_chunks::<PACKED_LEN>();
    if !rest.is_empty() {
        return None;
    }
    chunks.iter().map(unpacked).collect()
}

fn packed(f: &Figure) -> [u8; PACKED_LEN] {
    let anim = f.anim as u8;
    let [x0, x1] = f.x.to_le_bytes();
    let [y0, y1] = f.y.to_le_bytes();
    [anim, f.frame, x0, x1, y0, y1, f.flip as u8]
}

fn unpacked(b: &[u8; PACKED_LEN]) -> Option<Figure> {
    let [anim, frame, x0, x1, y0, y1, flip] = *b;
    Some(Figure { anim: *AnimId::ALL.get(anim as usize)?, frame, x: i16::from_le_bytes([x0, x1]), y: i16::from_le_bytes([y0, y1]), flip: flip != 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::Bank;

    const SAVED_ANIM_ORDER: [AnimId; 17] = [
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

    #[test]
    fn the_swing_frames_picked_are_the_ones_drawn() {
        assert_eq!(Bank::from_sprite_sheet().len(AnimId::Swing), SWING_FRAMES);
    }

    #[test]
    fn saved_ghosts_name_the_animations_they_were_saved_with() {
        assert_eq!(
            &AnimId::ALL[..],
            &SAVED_ANIM_ORDER[..],
            "AnimId::ALL changed, so kept ghosts would show other animations or not read in an older build: raise SAVE_VERSION with a migration (/save-version), then update this list"
        );
    }

    #[test]
    fn an_animation_packs_as_its_place_in_the_list() {
        for (i, &anim) in AnimId::ALL.iter().enumerate() {
            assert_eq!(anim as usize, i, "{}", anim.name());
        }
    }

    #[test]
    fn figures_unpack_as_they_were_packed() {
        let figures =
            vec![Figure { anim: AnimId::Run, frame: 3, x: 1234, y: -20, flip: false }, Figure { anim: AnimId::Climb, frame: 0, x: 12, y: 208, flip: true }];
        assert_eq!(unpack(&pack(&figures)), Some(figures));
    }

    #[test]
    fn figures_with_an_animation_this_build_does_not_have_do_not_unpack() {
        let mut bytes = pack(&[Figure { anim: AnimId::Run, frame: 0, x: 0, y: 0, flip: false }]);
        bytes[0] = AnimId::ALL.len() as u8;
        assert_eq!(unpack(&bytes), None);
    }

    #[test]
    fn a_cut_off_recording_does_not_unpack() {
        let bytes = pack(&[Figure { anim: AnimId::Run, frame: 0, x: 0, y: 0, flip: false }]);
        assert_eq!(unpack(&bytes[..bytes.len() - 1]), None);
    }
}
