use crate::anim::{AnimId, Bank};
use crate::backdrop::Backdrop;
use crate::course::STAGES;
use crate::ghost::Pose;
use crate::hud::{self, Hud, Panel};
use crate::input::{Input, button};
use crate::player::{self, Player, State};
use crate::render::{AURA, Depth, EdgeDrop, GHOST_PAL, PLAYER_PAL, Placed, SCREEN_W, SPEED_LINE, Screen};
use crate::save::{SaveData, SavedGhost};
use crate::sound::Sound;
use crate::world::{FLOOR_Y, LeftRight, World};
use serde::{Deserialize, Serialize};

pub const FLOW_MIN_SPEED: f32 = 2.0;
pub const FLOW_GRACE_FRAMES: u16 = 12;
pub const STREAK_SPEED: f32 = 2.85;
pub const STREAK_FLOW: u32 = 3;
pub const STREAK_FRAMES: u8 = 8;
pub const STREAK_FULL_DENSITY: f32 = 0.5;
pub const AURA_FRAMES: u16 = 28;

pub const LIVES: u8 = 3;

const FLOW_NOTES: u32 = 13;
pub const OVER_WAIT_FRAMES: u32 = 60;

pub const COUNT_STEP_FRAMES: u32 = 60;
pub const COUNTDOWN_FRAMES: u32 = COUNT_STEP_FRAMES * 3;
const GO_FRAMES: u32 = 45;
const CAMERA_LEAD: f32 = 24.0;
const CAMERA_LEAD_AT_FULL_SPEED: f32 = 40.0;
const FLOW_FLASH_FRAMES: u16 = 12;

const SWING_FRAME_FIRST_DEG: f32 = -60.0;
const SWING_FRAME_STEP_DEG: f32 = 15.0;
const SWING_FRAMES: usize = 9;

pub struct Game {
    stage: usize,
    pub world: World,
    edge_drops: Vec<LeftRight<EdgeDrop>>,
    pub player: Player,
    bank: Bank,
    backdrop: Backdrop,
    screen: Screen,
    frame: u32,
    cam_x: f32,
    prev: u16,
    sounds: Vec<SoundCue>,
    pub lives: u8,
    pub time: u32,
    stage_frames: [u32; STAGES],
    pub best_x: f32,
    pub phase: Phase,
    pub go: u32,
    pub mode: Mode,
    pub paused: bool,
    pub record: Record,
    pub flow: u32,
    pub best_flow: u32,
    flow_flash: u16,
    slow: u16,
    pub streak: u8,
    pub aura: u16,
    readable_save: Option<SaveData>,
    ghost: Vec<Pose>,
    recording: Vec<Pose>,
    save_out: Option<String>,
}

impl Game {
    pub fn new(save_json: Option<&str>) -> Game {
        let world = World::course(0);
        let player = Player::new(&world, Mode::default());
        let best_x = player.x;
        let mut g = Game {
            stage: 0,
            edge_drops: edge_drops(&world),
            world,
            player,
            bank: Bank::from_sprite_sheet(),
            backdrop: Backdrop::new(),
            screen: Screen::new(),
            frame: 0,
            cam_x: 0.0,
            prev: 0,
            sounds: Vec::new(),
            lives: LIVES,
            time: 0,
            stage_frames: [0; STAGES],
            best_x,
            phase: Phase::Title,
            go: 0,
            record: Record::default(),
            flow: 0,
            best_flow: 0,
            flow_flash: 0,
            slow: 0,
            streak: 0,
            aura: 0,
            mode: Mode::default(),
            paused: false,
            readable_save: save_json.map_or_else(|| Some(SaveData::default()), SaveData::from_json),
            ghost: Vec::new(),
            recording: Vec::new(),
            save_out: None,
        };
        g.cam_x = g.camera_target();
        g
    }

    pub fn settle_camera(&mut self) {
        self.cam_x = self.camera_target();
    }

    pub fn step(&mut self, buttons: u16) {
        let input = Input::new(buttons, self.prev);
        self.prev = buttons;
        let start = input.pressed(button::START);
        if self.phase == Phase::Title {
            self.frame = self.frame.wrapping_add(1);
            self.idle();
            let i = Mode::TITLE_MENU.iter().position(|&m| m == self.mode).unwrap_or(0);
            let j = if input.pressed(button::UP) {
                i.saturating_sub(1)
            } else if input.pressed(button::DOWN) {
                (i + 1).min(Mode::TITLE_MENU.len() - 1)
            } else {
                i
            };
            if j != i {
                self.mode = Mode::TITLE_MENU[j];
                self.cue(Sound::Count, 0.5);
            }
            if input.pressed(button::START | button::A) {
                self.count_in(0);
            }
            return;
        }
        if !matches!(self.phase, Phase::Over { .. } | Phase::Cleared { .. }) && start {
            self.paused = !self.paused;
            self.cue(Sound::Start, 1.0);
            return;
        }
        if self.paused {
            return;
        }
        self.frame = self.frame.wrapping_add(1);
        match self.phase {
            Phase::Over { frames } | Phase::Cleared { frames } => {
                let ready = self.waits_for_start();
                if let Phase::Over { .. } = self.phase {
                    self.phase = Phase::Over { frames: frames.saturating_add(1) };
                } else {
                    self.phase = Phase::Cleared { frames: frames.saturating_add(1) };
                    self.idle();
                    self.fade_effects();
                }
                if ready && start {
                    if let Some(Panel::Cleared(_)) = self.panel() {
                        self.count_in(self.stage + 1);
                    } else {
                        self.back_to_title();
                    }
                }
                return;
            }
            Phase::Countdown { frames_left } => {
                self.count_down(frames_left);
                return;
            }
            Phase::Title | Phase::Running => {}
        }
        self.go = self.go.saturating_sub(1);
        let was_down = matches!(self.player.state, State::Collapse(_));
        if let State::Collapse(t) = self.player.state
            && t + 1 >= player::COLLAPSE_FRAMES
            && self.lives == 0
        {
            self.phase = Phase::Over { frames: 0 };
            return;
        }
        self.player.update(&self.world, &input);
        let down = matches!(self.player.state, State::Collapse(_));
        if down && !was_down {
            self.lives = self.lives.saturating_sub(1);
        } else if was_down && !down {
            self.best_x = self.player.x;
            self.time = 0;
            self.phase = Phase::COUNT_FROM_THREE;
            self.break_flow();
        } else {
            self.time = self.time.saturating_add(1);
            self.recording.push(Pose::of(&self.player));
        }
        self.best_x = self.best_x.max(self.player.x);
        let now = Record { metres: self.metres(), frames: self.time };
        if now > self.record {
            self.record = now;
        }
        if self.player.x >= self.world.goal_x && !down {
            self.phase = Phase::Cleared { frames: 0 };
            self.stage_frames[self.stage] = self.time;
            self.keep_if_best();
            self.cue(Sound::Go, 1.0);
        }
        self.keep_flow(down);
        self.follow_camera();
        let pan = self.screen_pan();
        for e in std::mem::take(&mut self.player.sounds) {
            self.cue_at(e.kind, e.strength, pan, 0);
        }
    }

    pub fn streaking(&self) -> bool {
        let fast = self.player.vx.abs();
        fast >= STREAK_SPEED || self.flow >= STREAK_FLOW && fast >= FLOW_MIN_SPEED
    }

    pub fn take_sounds(&mut self) -> Vec<SoundCue> {
        std::mem::take(&mut self.sounds)
    }

    pub fn render(&mut self) {
        let cam = self.cam_x.round() as i32;
        self.backdrop.draw(&mut self.screen, self.cam_x.round(), self.frame);
        for pit in self.world.pits() {
            self.screen.pit(pit.start as i32 - cam, FLOOR_Y as i32, (pit.end - pit.start) as i32);
        }
        let hints = self.mode.marks_high_edges();
        for (s, &warn) in self.world.solids.iter().zip(&self.edge_drops) {
            let warn = if hints { warn } else { LeftRight::default() };
            self.screen.block(s.x as i32 - cam, s.y as i32, s.w as i32, s.h as i32, warn);
        }
        self.draw_pipes(cam, Depth::BehindRunner);
        let goal_x = self.world.goal_x.is_finite().then(|| self.world.goal_x.round() as i32 - cam);
        if let Some(x) = goal_x {
            hud::goal_behind_runner(&mut self.screen, x, FLOOR_Y as i32);
        }
        if let Some(ghost) = self.ghost_pose() {
            self.screen.half_sprite(placed(&self.bank, ghost, cam), &GHOST_PAL);
        }
        let placed = placed(&self.bank, Pose::of(&self.player), cam);
        if self.streak > 0 && !matches!(self.phase, Phase::Over { .. }) {
            let density = STREAK_FULL_DENSITY * self.streak as f32 / STREAK_FRAMES as f32;
            self.screen.speed_lines(placed, SPEED_LINE, density, self.frame as i32);
        }
        if self.aura > 0 {
            let k = self.aura as f32 / AURA_FRAMES as f32;
            self.screen.aura(placed, AURA, k, self.frame as i32);
        }
        self.screen.sprite(placed, &PLAYER_PAL);
        self.draw_pipes(cam, Depth::InFrontOfRunner);
        if let Some(x) = goal_x {
            hud::goal_before_runner(&mut self.screen, x, FLOOR_Y as i32);
        }
        let hud = Hud {
            frames: self.time,
            metres: self.metres(),
            lives: self.lives,
            stage: self.stage + 1,
            panel: self.panel(),
            push_start_frame: self.waits_for_start().then_some(self.frame),
            mode: self.mode.name(),
            paused: self.paused,
            countdown_number: self.countdown_number(),
            go: self.go > 0,
            flow: self.flow,
            flow_flash: self.flow_flash > 0,
            best_flow: self.best_flow,
        };
        hud::draw(&mut self.screen, &hud);
    }

    pub fn metres(&self) -> u32 {
        ((self.best_x.min(self.world.goal_x) - self.world.start_feet.0).max(0.0) / hud::PX_PER_M).round() as u32
    }

    pub fn panel(&self) -> Option<Panel> {
        match self.phase {
            Phase::Title => Some(Panel::Title),
            Phase::Over { .. } => Some(Panel::Over(self.record)),
            Phase::Cleared { .. } if self.stage + 1 == STAGES => Some(Panel::AllCleared { stage_frames: self.stage_frames }),
            Phase::Cleared { .. } => Some(Panel::Cleared(self.record)),
            Phase::Countdown { .. } | Phase::Running => None,
        }
    }

    pub fn waits_for_start(&self) -> bool {
        match self.phase {
            Phase::Title => true,
            Phase::Over { frames } | Phase::Cleared { frames } => frames >= OVER_WAIT_FRAMES,
            Phase::Countdown { .. } | Phase::Running => false,
        }
    }

    pub fn countdown_number(&self) -> Option<u32> {
        match self.phase {
            Phase::Countdown { frames_left } => Some(frames_left.div_ceil(COUNT_STEP_FRAMES)),
            _ => None,
        }
    }

    pub fn rgba(&self) -> &[u8] {
        &self.screen.rgba
    }

    pub fn enter_stage(&mut self, stage: usize) {
        self.stage = stage;
        self.world = World::course(stage);
        self.edge_drops = edge_drops(&self.world);
        self.player = Player::new(&self.world, self.mode);
        self.best_x = self.player.x;
        self.time = 0;
        self.go = 0;
        self.record = Record::default();
        self.break_flow();
        self.paused = false;
        self.settle_camera();
        let course = self.world.fingerprint();
        self.ghost = self.readable_save.as_ref().and_then(|s| s.ghost(stage, self.mode, course)).map(|g| g.poses.clone()).unwrap_or_default();
    }

    pub fn take_save(&mut self) -> Option<String> {
        self.save_out.take()
    }

    fn back_to_title(&mut self) {
        self.enter_stage(0);
        self.lives = LIVES;
        self.phase = Phase::Title;
        self.best_flow = 0;
    }

    fn count_in(&mut self, stage: usize) {
        self.enter_stage(stage);
        self.phase = Phase::COUNT_FROM_THREE;
        self.cue(Sound::Start, 1.0);
    }

    fn keep_flow(&mut self, down: bool) {
        self.fade_effects();
        for _ in std::mem::take(&mut self.player.moves) {
            self.flow += 1;
            self.best_flow = self.best_flow.max(self.flow);
            self.flow_flash = FLOW_FLASH_FRAMES;
            let step = self.flow.min(FLOW_NOTES) - 1;
            self.cue_at(Sound::Flow, 1.0, 0.0, step);
            self.aura = AURA_FRAMES;
        }
        let p = &self.player;
        self.slow = if p.state == State::Ground && p.vx.abs() < FLOW_MIN_SPEED { self.slow + 1 } else { 0 };
        if down || self.slow > FLOW_GRACE_FRAMES {
            self.flow = 0;
        }
    }

    fn fade_effects(&mut self) {
        self.flow_flash = self.flow_flash.saturating_sub(1);
        self.aura = self.aura.saturating_sub(1);
        self.streak = if self.streaking() { (self.streak + 1).min(STREAK_FRAMES) } else { self.streak.saturating_sub(1) };
    }

    fn break_flow(&mut self) {
        self.flow = 0;
        self.slow = 0;
        self.streak = 0;
        self.aura = 0;
    }

    fn count_down(&mut self, frames_left: u32) {
        if frames_left.is_multiple_of(COUNT_STEP_FRAMES) {
            self.cue(Sound::Count, 1.0);
        }
        let frames_left = frames_left - 1;
        self.phase = if frames_left == 0 { Phase::Running } else { Phase::Countdown { frames_left } };
        self.idle();
        if frames_left == 0 {
            self.cue(Sound::Go, 1.0);
            self.go = GO_FRAMES;
            self.recording = vec![Pose::of(&self.player)];
        }
    }

    fn ghost_pose(&self) -> Option<Pose> {
        match self.phase {
            Phase::Countdown { .. } | Phase::Running => self.ghost.get(self.time as usize).copied(),
            Phase::Title | Phase::Over { .. } | Phase::Cleared { .. } => None,
        }
    }

    fn keep_if_best(&mut self) {
        let course = self.world.fingerprint();
        let run = SavedGhost { stage: self.stage, mode: self.mode, course, poses: std::mem::take(&mut self.recording) };
        if let Some(data) = &mut self.readable_save
            && data.keep_if_best(run)
        {
            self.save_out = data.to_json();
        }
    }

    fn idle(&mut self) {
        self.player.update(&self.world, &Input::new(0, 0));
        self.follow_camera();
        self.player.sounds.clear();
    }

    fn follow_camera(&mut self) {
        self.cam_x += (self.camera_target() - self.cam_x) * 0.1;
    }

    fn camera_target(&self) -> f32 {
        let speed = (self.player.vx.abs() / player::MAX_RUN).min(1.0);
        let lead = self.player.facing * (CAMERA_LEAD + CAMERA_LEAD_AT_FULL_SPEED * speed);
        (self.player.x + lead - SCREEN_W as f32 / 2.0).clamp(0.0, self.world.width - SCREEN_W as f32)
    }

    fn screen_pan(&self) -> f32 {
        ((self.player.x - self.cam_x) / SCREEN_W as f32 * 2.0 - 1.0).clamp(-1.0, 1.0)
    }

    fn cue(&mut self, kind: Sound, strength: f32) {
        self.cue_at(kind, strength, 0.0, 0);
    }

    fn cue_at(&mut self, kind: Sound, strength: f32, pan: f32, scale_step: u32) {
        self.sounds.push(SoundCue { kind, strength, pan, scale_step });
    }

    fn draw_pipes(&mut self, cam: i32, depth: Depth) {
        for b in &self.world.pipes {
            self.screen.pipe(b.x.round() as i32 - cam, b.y.round() as i32, depth);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Title,
    Countdown { frames_left: u32 },
    Running,
    Over { frames: u32 },
    Cleared { frames: u32 },
}

impl Phase {
    const COUNT_FROM_THREE: Phase = Phase::Countdown { frames_left: COUNTDOWN_FRAMES };
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub metres: u32,
    pub frames: u32,
}

impl Ord for Record {
    fn cmp(&self, other: &Record) -> std::cmp::Ordering {
        self.metres.cmp(&other.metres).then(other.frames.cmp(&self.frames))
    }
}

impl PartialOrd for Record {
    fn partial_cmp(&self, other: &Record) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// No landing is fatal: from too high, without a breakfall, the runner
    /// only staggers (a hard landing); with one, rolls on.
    Easy,
    /// A breakfall saves any landing, however high; without one, from too
    /// high the runner collapses.
    #[default]
    Normal,
    /// As the rules are: from too high nothing saves the runner. Edges too
    /// high to drop off are not marked.
    Hard,
}

impl Mode {
    pub const TITLE_MENU: [Mode; 3] = [Mode::Easy, Mode::Normal, Mode::Hard];

    pub fn marks_high_edges(self) -> bool {
        self != Mode::Hard
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Easy => "EASY",
            Mode::Normal => "NORMAL",
            Mode::Hard => "HARD",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundCue {
    pub kind: Sound,
    pub strength: f32,
    pub pan: f32,
    pub scale_step: u32,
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

fn placed(bank: &Bank, pose: Pose, cam: i32) -> Placed<'_> {
    Placed { frame: bank.frame(pose.anim, pose.frame as usize), x: pose.x as i32 - cam, y: pose.y as i32, flip: pose.flip }
}

fn edge_drops(world: &World) -> Vec<LeftRight<EdgeDrop>> {
    let deadly = world.high_edges(player::FATAL_FALL);
    let no_jump = world.high_edges(player::FATAL_FALL - player::full_run_jump_height());
    deadly
        .iter()
        .zip(&no_jump)
        .map(|(d, j)| {
            let drop = |deadly: bool, no_jump: bool| {
                if deadly {
                    EdgeDrop::Deadly
                } else if no_jump {
                    EdgeDrop::NoJump
                } else {
                    EdgeDrop::Safe
                }
            };
            LeftRight { left: drop(d.left, j.left), right: drop(d.right, j.right) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::SAVE_VERSION;
    use crate::world::FLOOR_Y;

    fn skip_count(g: &mut Game, buttons: u16) {
        while matches!(g.phase, Phase::Countdown { .. }) {
            g.step(buttons);
        }
    }

    fn from_title() -> Game {
        from_title_with(None, Mode::default())
    }

    fn from_title_with(save: Option<&str>, mode: Mode) -> Game {
        let mut g = Game::new(save);
        g.mode = mode;
        g.step(button::START);
        g.step(0);
        g
    }

    fn started() -> Game {
        let mut g = from_title();
        skip_count(&mut g, 0);
        g
    }

    fn started_with(save: &str, mode: Mode) -> Game {
        let mut g = from_title_with(Some(save), mode);
        skip_count(&mut g, 0);
        g
    }

    fn run_right(g: &mut Game, frames: usize) {
        for _ in 0..frames {
            g.step(button::RIGHT);
        }
    }

    fn fall_to_death(g: &mut Game) {
        let p = &mut g.player;
        (p.x, p.y) = (150.0, FLOOR_Y - 200.0);
        p.fall_from_y = p.y;
        (p.vx, p.vy) = (0.0, 0.0);
        p.state = State::Air;
        while !matches!(g.player.state, State::Collapse(_)) {
            g.step(0);
        }
        for _ in 1..player::COLLAPSE_FRAMES {
            g.step(0);
        }
    }

    fn put_at_goal(g: &mut Game) {
        g.player.x = g.world.goal_x - 2.0;
        g.player.vx = player::MAX_RUN;
    }

    fn reach_goal(g: &mut Game) {
        put_at_goal(g);
        for _ in 0..3 {
            g.step(button::RIGHT);
        }
        assert!(matches!(g.phase, Phase::Cleared { .. }), "cleared on reaching the goal");
    }

    fn wait_out(g: &mut Game) {
        for _ in 0..OVER_WAIT_FRAMES {
            g.step(0);
        }
    }

    fn clear_stage(g: &mut Game) {
        reach_goal(g);
        wait_out(g);
    }

    fn stand_then_clear(g: &mut Game, frames: usize) -> Vec<Pose> {
        let mut poses = vec![Pose::of(&g.player)];
        let mut step = |g: &mut Game, buttons| {
            g.step(buttons);
            if g.time as usize == poses.len() {
                poses.push(Pose::of(&g.player));
            }
        };
        for _ in 0..frames {
            step(g, 0);
        }
        put_at_goal(g);
        while !matches!(g.phase, Phase::Cleared { .. }) {
            step(g, button::RIGHT);
        }
        poses
    }

    fn best_run(frames: usize) -> (String, Vec<Pose>) {
        let mut g = started();
        let poses = stand_then_clear(&mut g, frames);
        (g.take_save().expect("the first clear is kept"), poses)
    }

    fn kept_poses(save: &str) -> Vec<Pose> {
        SaveData::from_json(save).expect("a save").ghosts.into_iter().next().expect("a ghost").poses
    }

    #[test]
    fn the_swing_frames_picked_are_the_ones_drawn() {
        assert_eq!(Bank::from_sprite_sheet().len(AnimId::Swing), SWING_FRAMES);
    }

    #[test]
    fn the_game_waits_on_the_title_until_start() {
        let mut g = Game::new(None);
        let x = g.player.x;
        for _ in 0..200 {
            g.step(button::RIGHT | button::B);
        }
        assert_eq!(g.phase, Phase::Title);
        assert_eq!((g.player.x, g.time), (x, 0));
        g.step(button::START);
        assert_eq!(g.countdown_number(), Some(3));
        g.step(0);
        assert!(matches!(g.phase, Phase::Countdown { frames_left } if frames_left < COUNTDOWN_FRAMES), "counting");
    }

    #[test]
    fn a_starts_the_game_from_the_title_like_start() {
        let mut g = Game::new(None);
        g.step(button::DOWN);
        g.step(button::A);
        assert_eq!(g.countdown_number(), Some(3), "counting down");
        assert_eq!(g.player.mode, Mode::Hard, "in the mode picked");
    }

    #[test]
    fn the_mode_is_picked_on_the_title_and_kept_for_the_next_game() {
        let mut g = Game::new(None);
        assert_eq!(g.mode, Mode::Normal);
        g.step(button::DOWN);
        g.step(0);
        g.step(button::DOWN);
        assert_eq!(g.mode, Mode::Hard);
        g.step(button::UP);
        g.step(0);
        g.step(button::UP);
        g.step(0);
        g.step(button::UP);
        assert_eq!(g.mode, Mode::Easy);
        g.step(button::START);
        assert!(g.phase != Phase::Title && g.player.mode == Mode::Easy);
        g.back_to_title();
        assert_eq!(g.player.mode, Mode::Easy);
        let mut g = started();
        assert_eq!(g.player.mode, Mode::Normal);
        fall_to_death(&mut g);
        g.step(0);
        assert_eq!(g.player.mode, Mode::Normal);
    }

    #[test]
    fn hard_does_not_mark_the_edges_too_high_to_drop_off() {
        let shot = |mode| {
            let mut g = Game::new(None);
            (g.phase, g.mode) = (Phase::Running, mode);
            (g.player.x, g.player.y) = (2640.0, 94.0);
            g.settle_camera();
            g.render();
            g.rgba().to_vec()
        };
        assert!(shot(Mode::Easy) == shot(Mode::Normal));
        assert!(shot(Mode::Hard) != shot(Mode::Normal));
    }

    #[test]
    fn start_pauses_the_run_and_again_carries_on() {
        let mut g = started();
        for _ in 0..30 {
            g.step(button::RIGHT);
        }
        let (x, time, vx) = (g.player.x, g.time, g.player.vx);
        g.step(button::START);
        assert!(g.paused);
        for _ in 0..100 {
            g.step(button::RIGHT | button::A);
        }
        assert_eq!((g.player.x, g.time, g.player.vx), (x, time, vx), "nothing moves");
        g.step(button::START);
        assert!(!g.paused);
        g.step(button::RIGHT);
        assert!(g.player.x > x && g.time == time + 1);
    }

    #[test]
    fn the_count_can_be_paused_too() {
        let mut g = from_title();
        let left = g.phase;
        g.step(button::START);
        for _ in 0..100 {
            g.step(0);
        }
        assert!(g.paused);
        assert_eq!(g.phase, left);
    }

    #[test]
    fn the_run_starts_after_counting_down_three_two_one() {
        let mut g = Game::new(None);
        g.step(button::START);
        g.take_sounds();
        let x = g.player.x;
        let mut seen = Vec::new();
        let mut beeps = 0;
        for _ in 0..COUNTDOWN_FRAMES {
            if seen.last() != g.countdown_number().as_ref() {
                seen.push(g.countdown_number().unwrap());
            }
            g.step(button::RIGHT);
            beeps += g.take_sounds().iter().filter(|c| c.kind == Sound::Count).count();
            assert_eq!((g.player.x, g.time), (x, 0), "nothing moves while counting");
        }
        assert_eq!(seen, [3, 2, 1]);
        assert_eq!(beeps, 3);
        assert_eq!(g.countdown_number(), None);
        g.step(button::RIGHT);
        assert!(g.player.x > x);
        assert_eq!(g.time, 1);
    }

    #[test]
    fn the_record_is_the_furthest_got_in_any_life_and_how_soon() {
        let mut g = started();
        run_right(&mut g, 100);
        let first = g.record;
        assert_eq!(first, Record { metres: g.metres(), frames: g.record.frames });
        assert!(first.metres > 0 && first.frames <= 100);
        fall_to_death(&mut g);
        g.step(0);
        skip_count(&mut g, 0);
        run_right(&mut g, 60);
        assert_eq!(g.record, first);
        let sooner = Record { metres: first.metres, frames: first.frames - 1 };
        assert!(sooner > first && first < sooner);
        assert!(Record { metres: first.metres + 1, frames: 9999 } > first);
    }

    #[test]
    fn reaching_the_goal_clears_the_stage_and_stops_the_clock() {
        let mut g = started();
        g.step(0);
        reach_goal(&mut g);
        let time = g.time;
        let length = ((g.world.goal_x - g.world.start_feet.0) / hud::PX_PER_M).round() as u32;
        assert_eq!(g.metres(), length);
        assert_eq!(g.record, Record { metres: length, frames: time });
        assert_eq!(g.panel(), Some(Panel::Cleared(g.record)));
        wait_out(&mut g);
        assert_eq!(g.time, time, "the clock stops");
    }

    #[test]
    fn start_is_asked_for_only_when_it_would_go_on() {
        let mut g = Game::new(None);
        assert!(g.waits_for_start(), "on the title");
        g.step(button::START);
        g.step(0);
        assert!(!g.waits_for_start(), "counting");
        skip_count(&mut g, 0);
        assert!(!g.waits_for_start(), "running");
        reach_goal(&mut g);
        assert!(!g.waits_for_start(), "the clear shows a while first");
        wait_out(&mut g);
        assert!(g.waits_for_start(), "then asks for Start");
        g.step(button::START);
        assert_eq!(g.countdown_number(), Some(3), "and Start goes on");
    }

    #[test]
    fn start_after_a_stage_clear_counts_down_on_the_next_stage_with_the_lives_left() {
        let mut g = started();
        fall_to_death(&mut g);
        g.step(0);
        skip_count(&mut g, 0);
        let first_goal = g.world.goal_x;
        clear_stage(&mut g);
        g.step(button::START);
        assert!(!g.paused);
        assert_eq!(g.countdown_number(), Some(3), "counting down");
        assert_eq!(g.stage, 1);
        let second_goal = g.world.goal_x;
        assert_ne!(second_goal, first_goal, "on the next stage");
        assert_eq!((g.player.x, g.player.y), g.world.start_feet);
        assert_eq!(g.lives, LIVES - 1);
        assert_eq!((g.metres(), g.time, g.record), (0, 0, Record::default()));
        skip_count(&mut g, 0);
        fall_to_death(&mut g);
        g.step(0);
        assert_eq!((g.stage, g.world.goal_x), (1, second_goal), "a fall starts this stage again");
    }

    #[test]
    fn the_last_clear_shows_every_stage_timed_together_and_start_goes_back_to_the_title() {
        let mut g = started();
        let mut times = [0; STAGES];
        for (stage, time) in times.iter_mut().enumerate() {
            clear_stage(&mut g);
            *time = g.time;
            if stage + 1 < STAGES {
                g.step(button::START);
                skip_count(&mut g, 0);
            }
        }
        assert_eq!(g.panel(), Some(Panel::AllCleared { stage_frames: times }));
        g.step(button::START);
        assert_eq!(g.phase, Phase::Title, "back to the title");
        assert_eq!((g.stage, g.lives), (0, LIVES));
        assert_eq!(g.world.goal_x, World::course(0).goal_x, "from the first stage");
    }

    #[test]
    fn past_the_goal_the_speed_lines_and_the_glow_go_as_the_runner_stops() {
        let mut g = started();
        g.player.x = g.world.goal_x - 40.0;
        g.player.vx = player::MAX_RUN;
        g.player.moves.push(player::Move::Perfect);
        while !matches!(g.phase, Phase::Cleared { .. }) {
            g.step(button::RIGHT);
        }
        assert!(g.streak > 0 && g.aura > 0, "flat out over the line");
        for _ in 0..OVER_WAIT_FRAMES {
            g.step(0);
        }
        assert_eq!(g.player.vx, 0.0, "stopped");
        assert_eq!((g.streak, g.aura), (0, 0));
    }

    #[test]
    fn letting_go_by_the_low_block_at_39_m_does_not_clear_the_stage() {
        let mut g = started();
        let block = *g.world.solids.iter().find(|s| s.h == 40.0).unwrap();
        g.player.x = block.x - 72.0;
        for f in 0..300 {
            let b = match g.player.state {
                State::WallSlide(_) => 0,
                _ => button::RIGHT | if f % 2 == 0 && g.player.x > block.x - 17.0 { button::A } else { 0 },
            };
            g.step(b);
            if g.player.state == State::Hang {
                assert_eq!(g.player.y, FLOOR_Y, "held with the feet on the floor");
            }
            g.step(button::LEFT);
            assert!(!matches!(g.phase, Phase::Cleared { .. }) && g.player.x < block.right() + 100.0, "at {}", g.player.x);
        }
    }

    #[test]
    fn moves_that_keep_the_run_going_count_up_a_flow_until_the_runner_stops() {
        let mut g = started();
        for _ in 0..3 {
            g.player.moves.push(player::Move::Vault);
            g.player.vx = 3.0;
            g.step(button::RIGHT);
        }
        assert_eq!((g.flow, g.best_flow), (3, 3));
        let chimes = g.take_sounds().iter().filter(|c| c.kind == Sound::Flow).count();
        assert_eq!(chimes, 3);
        for _ in 0..FLOW_GRACE_FRAMES {
            g.step(0);
        }
        assert_eq!(g.flow, 3);
        for _ in 0..30 {
            g.step(0);
        }
        assert_eq!((g.flow, g.best_flow), (0, 3));
    }

    #[test]
    fn a_move_that_counts_to_the_flow_makes_the_runner_glow_a_moment() {
        let mut g = started();
        g.player.moves.push(player::Move::Perfect);
        g.step(button::RIGHT);
        assert_eq!(g.flow, 1);
        assert!(g.aura > 0);
        for _ in 0..AURA_FRAMES {
            g.step(button::RIGHT);
        }
        assert_eq!(g.aura, 0);
    }

    #[test]
    fn speed_lines_come_in_flat_out_and_go_when_slowing() {
        let mut g = started();
        assert_eq!(g.streak, 0);
        g.player.vx = player::MAX_RUN;
        for _ in 0..STREAK_FRAMES {
            g.step(button::RIGHT);
        }
        assert_eq!(g.streak, STREAK_FRAMES);
        for _ in 0..60 {
            g.step(0);
        }
        assert_eq!(g.streak, 0);
    }

    #[test]
    fn the_camera_looks_further_ahead_the_faster() {
        let mut g = started();
        g.player.x = 1000.0;
        let standing = g.camera_target();
        g.player.vx = player::MAX_RUN;
        assert!(g.camera_target() > standing + 30.0);
    }

    #[test]
    fn time_runs_and_distance_is_the_furthest_got() {
        let mut g = started();
        for _ in 0..120 {
            g.step(button::RIGHT);
        }
        assert_eq!(g.time, 120);
        let got = g.metres();
        assert!(got > 0);
        for _ in 0..60 {
            g.step(button::LEFT);
        }
        assert_eq!(g.metres(), got);
    }

    #[test]
    fn a_fatal_fall_costs_a_life_and_starts_the_time_and_distance_over() {
        let mut g = started();
        fall_to_death(&mut g);
        assert_eq!(g.lives, LIVES - 1);
        assert!(g.time > 0);
        g.step(0);
        assert_eq!(g.player.state, State::Ground);
        assert_eq!((g.metres(), g.time), (0, 0));
        assert!(!matches!(g.phase, Phase::Over { .. }));
        assert_eq!(g.countdown_number(), Some(3), "counted down again");
        let x = g.player.x;
        skip_count(&mut g, button::RIGHT);
        assert_eq!((g.player.x, g.time), (x, 0));
    }

    #[test]
    fn the_game_is_over_after_the_last_life_and_start_goes_back_to_the_title() {
        let mut g = started();
        for _ in 0..LIVES {
            fall_to_death(&mut g);
            g.step(0);
            skip_count(&mut g, 0);
        }
        assert_eq!(g.lives, 0);
        assert!(matches!(g.phase, Phase::Over { .. }));
        let time = g.time;
        for _ in 0..OVER_WAIT_FRAMES / 2 {
            g.step(0);
            g.step(button::START);
        }
        assert!(matches!(g.phase, Phase::Over { .. }) && !g.paused, "the game over shows a while first");
        assert_eq!(g.time, time, "the clock stops");
        g.step(0);
        g.step(button::START);
        assert!(!matches!(g.phase, Phase::Over { .. }));
        assert_eq!(g.phase, Phase::Title, "back to the title");
        assert_eq!((g.lives, g.time), (LIVES, 0));
        assert_eq!(g.record, Record::default());
        assert_eq!(g.player.state, State::Ground);
        g.step(0);
        g.step(button::START);
        assert_eq!(g.countdown_number(), Some(3), "counted down again");
    }

    #[test]
    fn the_first_clear_of_a_stage_hands_over_a_save_once() {
        let mut g = started();
        let poses = stand_then_clear(&mut g, 20);
        let save = g.take_save().expect("a save to keep");
        assert_eq!(kept_poses(&save), poses, "the run from GO to the goal");
        assert_eq!(g.take_save(), None);
    }

    #[test]
    fn the_best_run_plays_back_frame_for_frame_as_the_ghost() {
        let (save, poses) = best_run(30);
        let mut g = started_with(&save, Mode::Normal);
        while (g.time as usize) < poses.len() {
            assert_eq!(g.ghost_pose(), Some(poses[g.time as usize]), "at {}", g.time);
            g.step(0);
        }
    }

    #[test]
    fn the_ghost_is_gone_once_it_reached_the_goal() {
        let (save, poses) = best_run(30);
        let mut g = started_with(&save, Mode::Normal);
        while (g.time as usize) < poses.len() {
            g.step(0);
        }
        assert_eq!(g.ghost_pose(), None);
    }

    #[test]
    fn the_ghost_stands_where_it_started_through_the_countdown() {
        let (save, poses) = best_run(30);
        let mut g = Game::new(Some(&save));
        assert_eq!(g.ghost_pose(), None, "not on the title");
        g.step(button::START);
        g.step(0);
        assert_eq!(g.ghost_pose(), Some(poses[0]));
    }

    #[test]
    fn no_ghost_shows_on_the_stage_clear() {
        let (save, _) = best_run(30);
        let mut g = started_with(&save, Mode::Normal);
        reach_goal(&mut g);
        assert_eq!(g.ghost_pose(), None);
    }

    #[test]
    fn no_ghost_shows_on_the_game_over() {
        let (save, poses) = best_run(600);
        let mut g = started_with(&save, Mode::Normal);
        for _ in 0..LIVES {
            fall_to_death(&mut g);
            g.step(0);
            skip_count(&mut g, 0);
        }
        assert!(matches!(g.phase, Phase::Over { .. }), "the game is over");
        assert!((g.time as usize) < poses.len(), "the ghost has not run out yet");
        assert_eq!(g.ghost_pose(), None);
    }

    #[test]
    fn each_stage_keeps_its_own_ghost() {
        let (first, _) = best_run(30);
        let mut g = started_with(&first, Mode::Normal);
        clear_stage(&mut g);
        g.step(button::START);
        assert_eq!(g.stage, 1);
        assert_eq!(g.ghost_pose(), None, "the first stage's ghost is not shown on the second");
        skip_count(&mut g, 0);
        stand_then_clear(&mut g, 10);
        let both = SaveData::from_json(&g.take_save().expect("the second stage's first clear is kept")).expect("a save");
        let mut stages: Vec<usize> = both.ghosts.iter().map(|k| k.stage).collect();
        stages.sort_unstable();
        assert_eq!(stages, [0, 1]);
    }

    #[test]
    fn a_faster_clear_replaces_the_ghost_and_a_slower_one_does_not() {
        let (save, _) = best_run(30);
        let mut slower = started_with(&save, Mode::Normal);
        stand_then_clear(&mut slower, 40);
        assert_eq!(slower.take_save(), None);
        let mut faster = started_with(&save, Mode::Normal);
        let poses = stand_then_clear(&mut faster, 10);
        assert_eq!(kept_poses(&faster.take_save().expect("a better time is kept")), poses);
    }

    #[test]
    fn each_mode_keeps_its_own_ghost() {
        let (normal, _) = best_run(30);
        let mut hard = started_with(&normal, Mode::Hard);
        assert_eq!(hard.ghost_pose(), None, "the normal ghost is not shown in hard");
        stand_then_clear(&mut hard, 40);
        let both = hard.take_save().expect("the first hard clear is kept");
        assert!(started_with(&both, Mode::Normal).ghost_pose().is_some(), "the normal ghost is still kept");
        assert!(started_with(&both, Mode::Hard).ghost_pose().is_some());
    }

    #[test]
    fn going_down_starts_the_recording_over() {
        let mut g = started();
        run_right(&mut g, 20);
        fall_to_death(&mut g);
        g.step(0);
        skip_count(&mut g, 0);
        let poses = stand_then_clear(&mut g, 10);
        assert_eq!(kept_poses(&g.take_save().expect("a save")), poses);
    }

    #[test]
    fn a_ghost_run_on_another_layout_of_the_stage_is_not_shown() {
        let (save, _) = best_run(30);
        let mut data = SaveData::from_json(&save).expect("a save");
        data.ghosts[0].course ^= 1;
        assert_eq!(started_with(&data.to_json().expect("written"), Mode::Normal).ghost_pose(), None);
    }

    #[test]
    fn a_save_from_a_newer_build_is_never_written_over() {
        let newer = format!(r#"{{"version":{}}}"#, SAVE_VERSION + 1);
        let mut g = started_with(&newer, Mode::Normal);
        stand_then_clear(&mut g, 10);
        assert_eq!(g.take_save(), None);
    }

    #[test]
    fn an_unreadable_save_is_written_over() {
        let mut g = started_with("nope", Mode::Normal);
        stand_then_clear(&mut g, 10);
        assert!(g.take_save().is_some());
    }
}
