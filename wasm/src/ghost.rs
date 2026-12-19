use crate::anim::AnimId;
use crate::game::pick_frame;
use crate::player::Player;

const PACKED_LEN: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pose {
    pub anim: AnimId,
    pub frame: u8,
    pub x: i16,
    pub y: i16,
    pub flip: bool,
}

impl Pose {
    pub fn of(p: &Player) -> Pose {
        let (anim, frame) = pick_frame(p);
        let (x, y) = if anim.anchored_at_ledge() { (p.grip.x, p.grip.y) } else { (p.x, p.y) };
        Pose { anim, frame: frame as u8, x: x.round() as i16, y: y.round() as i16, flip: p.facing < 0.0 }
    }
}

pub fn pack(poses: &[Pose]) -> Vec<u8> {
    poses.iter().flat_map(packed).collect()
}

/// `None` when the bytes are not whole poses or name an animation this
/// build does not have.
pub fn unpack(bytes: &[u8]) -> Option<Vec<Pose>> {
    let (chunks, rest) = bytes.as_chunks::<PACKED_LEN>();
    if !rest.is_empty() {
        return None;
    }
    chunks.iter().map(unpacked).collect()
}

fn packed(p: &Pose) -> [u8; PACKED_LEN] {
    let anim = p.anim as u8;
    let [x0, x1] = p.x.to_le_bytes();
    let [y0, y1] = p.y.to_le_bytes();
    [anim, p.frame, x0, x1, y0, y1, p.flip as u8]
}

fn unpacked(b: &[u8; PACKED_LEN]) -> Option<Pose> {
    let [anim, frame, x0, x1, y0, y1, flip] = *b;
    Some(Pose { anim: *AnimId::ALL.get(anim as usize)?, frame, x: i16::from_le_bytes([x0, x1]), y: i16::from_le_bytes([y0, y1]), flip: flip != 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn poses_unpack_as_they_were_packed() {
        let poses = vec![Pose { anim: AnimId::Run, frame: 3, x: 1234, y: -20, flip: false }, Pose { anim: AnimId::Climb, frame: 0, x: 12, y: 208, flip: true }];
        assert_eq!(unpack(&pack(&poses)), Some(poses));
    }

    #[test]
    fn poses_with_an_animation_this_build_does_not_have_do_not_unpack() {
        let mut bytes = pack(&[Pose { anim: AnimId::Run, frame: 0, x: 0, y: 0, flip: false }]);
        bytes[0] = AnimId::ALL.len() as u8;
        assert_eq!(unpack(&bytes), None);
    }

    #[test]
    fn a_cut_off_recording_does_not_unpack() {
        let bytes = pack(&[Pose { anim: AnimId::Run, frame: 0, x: 0, y: 0, flip: false }]);
        assert_eq!(unpack(&bytes[..bytes.len() - 1]), None);
    }
}
