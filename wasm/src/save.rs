use crate::game::Mode;
use crate::ghost::{self, Pose};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SAVE_VERSION: u32 = 1;

const MIGRATIONS: &[fn(&mut Value)] = &[];

const _: () = assert!(MIGRATIONS.len() as u32 == SAVE_VERSION - 1, "one migration for each version before the current one");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub ghosts: Vec<SavedGhost>,
}

/// The best run of `stage` (from 0) in `mode`, on the course whose
/// `World::fingerprint` is `course`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedGhost {
    pub stage: usize,
    pub mode: Mode,
    pub course: u32,
    #[serde(with = "packed_poses")]
    pub poses: Vec<Pose>,
}

impl Default for SaveData {
    fn default() -> SaveData {
        SaveData { version: SAVE_VERSION, ghosts: Vec::new() }
    }
}

impl SaveData {
    /// The save in `text`, brought up to this version; an empty save when
    /// `text` is not a save; `None`, never to be written over, when a newer
    /// build wrote it or its ghosts cannot be read.
    pub fn from_json(text: &str) -> Option<SaveData> {
        let Ok(mut value) = serde_json::from_str::<Value>(text) else {
            return Some(SaveData::default());
        };
        let Some(version) = value.get("version").and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok()).filter(|&v| v >= 1) else {
            return Some(SaveData::default());
        };
        if version > SAVE_VERSION {
            return None;
        }
        for step in &MIGRATIONS[(version - 1) as usize..] {
            step(&mut value);
        }
        value["version"] = Value::from(SAVE_VERSION);
        serde_json::from_value(value).ok()
    }

    pub fn to_json(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    pub fn ghost(&self, stage: usize, mode: Mode, course: u32) -> Option<&SavedGhost> {
        self.ghosts.iter().find(|g| (g.stage, g.mode, g.course) == (stage, mode, course))
    }

    /// Keeps `run` as the ghost of its stage and mode unless the one kept
    /// there, on the same course, is as fast or faster; true if kept.
    pub fn keep_if_best(&mut self, run: SavedGhost) -> bool {
        if self.ghost(run.stage, run.mode, run.course).is_some_and(|kept| kept.poses.len() <= run.poses.len()) {
            return false;
        }
        self.ghosts.retain(|g| (g.stage, g.mode) != (run.stage, run.mode));
        self.ghosts.push(run);
        true
    }
}

mod packed_poses {
    use super::{Pose, ghost};
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(poses: &[Pose], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&STANDARD.encode(ghost::pack(poses)))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Pose>, D::Error> {
        let text = String::deserialize(d)?;
        let bytes = STANDARD.decode(text).map_err(D::Error::custom)?;
        ghost::unpack(&bytes).ok_or_else(|| D::Error::custom("not poses of this build"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::AnimId;

    const SAMPLES: &[&str] = &[include_str!("save_samples/v1.json")];

    fn ghost(mode: Mode) -> SavedGhost {
        let poses = vec![Pose { anim: AnimId::Run, frame: 3, x: 48, y: 208, flip: false }, Pose { anim: AnimId::Leap, frame: 1, x: 51, y: 190, flip: true }];
        SavedGhost { stage: 1, mode, course: 0xDEAD_BEEF, poses }
    }

    #[test]
    fn there_is_a_sample_save_of_every_version() {
        assert_eq!(SAMPLES.len() as u32, SAVE_VERSION);
    }

    #[test]
    fn a_save_of_any_version_loads_as_the_current_version() {
        for (i, text) in SAMPLES.iter().enumerate() {
            let save = SaveData::from_json(text).unwrap_or_else(|| panic!("version {} sample is read", i + 1));
            assert_eq!(save.version, SAVE_VERSION);
        }
    }

    #[test]
    fn the_version_1_sample_reads_as_the_ghosts_written_in_it() {
        let poses = vec![Pose { anim: AnimId::Idle, frame: 0, x: 48, y: 208, flip: false }, Pose { anim: AnimId::Vault, frame: 5, x: -3, y: -40, flip: true }];
        let ghosts = Mode::TITLE_MENU
            .iter()
            .enumerate()
            .map(|(stage, &mode)| SavedGhost { stage, mode, course: 0x1234_5678 + stage as u32, poses: poses.clone() })
            .collect();
        assert_eq!(SaveData::from_json(SAMPLES[0]), Some(SaveData { version: SAVE_VERSION, ghosts }));
    }

    #[test]
    fn saved_ghosts_name_the_modes_they_were_saved_with() {
        let saved_name = |mode| match mode {
            Mode::Easy => "\"Easy\"",
            Mode::Normal => "\"Normal\"",
            Mode::Hard => "\"Hard\"",
        };
        for mode in Mode::TITLE_MENU {
            assert_eq!(
                serde_json::to_string(&mode).ok().as_deref(),
                Some(saved_name(mode)),
                "Mode changed, so an older build could not read kept ghosts: raise SAVE_VERSION with a migration (/save-version), then update this list"
            );
        }
    }

    #[test]
    fn a_save_reads_back_as_it_was_written() {
        let save = SaveData { version: SAVE_VERSION, ghosts: vec![ghost(Mode::Normal), ghost(Mode::Hard)] };
        assert_eq!(SaveData::from_json(&save.to_json().expect("written")), Some(save));
    }

    #[test]
    fn a_save_from_a_newer_build_is_not_read() {
        let text = format!(r#"{{"version":{},"ghosts":[]}}"#, SAVE_VERSION + 1);
        assert_eq!(SaveData::from_json(&text), None);
    }

    #[test]
    fn a_save_of_this_version_whose_ghosts_cannot_be_read_is_not_read() {
        for ghost in [r#""poses":"!!","mode":"Normal""#, r#""poses":"EQAAAAAAAA==","mode":"Normal""#, r#""poses":"","mode":"Turbo""#] {
            let text = format!(r#"{{"version":{SAVE_VERSION},"ghosts":[{{"stage":0,"course":1,{ghost}}}]}}"#);
            assert_eq!(SaveData::from_json(&text), None, "{text}");
        }
    }

    #[test]
    fn something_that_is_not_a_save_reads_as_an_empty_save() {
        for text in ["nope", "{}", "[]", r#"{"version":0,"ghosts":[]}"#, r#"{"version":"1","ghosts":[]}"#] {
            assert_eq!(SaveData::from_json(text), Some(SaveData::default()), "{text}");
        }
    }

    #[test]
    fn a_ghost_is_found_only_on_its_own_stage_mode_and_course() {
        let save = SaveData { version: SAVE_VERSION, ghosts: vec![ghost(Mode::Normal)] };
        assert!(save.ghost(1, Mode::Normal, 0xDEAD_BEEF).is_some());
        assert!(save.ghost(0, Mode::Normal, 0xDEAD_BEEF).is_none(), "another stage");
        assert!(save.ghost(1, Mode::Hard, 0xDEAD_BEEF).is_none(), "another mode");
        assert!(save.ghost(1, Mode::Normal, 0xDEAD_BEEE).is_none(), "another course");
    }

    #[test]
    fn a_run_no_faster_than_the_kept_one_on_its_course_is_not_kept() {
        for extra_frames in [0, 1] {
            let mut save = SaveData { version: SAVE_VERSION, ghosts: vec![ghost(Mode::Normal)] };
            let mut run = ghost(Mode::Normal);
            run.poses.extend(std::iter::repeat_n(run.poses[1], extra_frames));
            assert!(!save.keep_if_best(run), "{extra_frames} frames slower");
        }
    }

    #[test]
    fn a_run_on_another_course_replaces_the_ghost_kept_there() {
        let mut save = SaveData { version: SAVE_VERSION, ghosts: vec![ghost(Mode::Normal)] };
        let mut relaid = ghost(Mode::Normal);
        relaid.course ^= 1;
        relaid.poses.push(relaid.poses[1]);
        assert!(save.keep_if_best(relaid.clone()));
        assert_eq!(save.ghosts, vec![relaid]);
    }
}
