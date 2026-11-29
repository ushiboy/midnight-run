//! Position is the middle of the feet in world pixels (y down); one frame
//! is 1/60 s.

use crate::game::Mode;
use crate::input::{Input, button};
pub use crate::sound::{Sound, SoundEvent};
use crate::world::{Edges, Rect, World};

pub const HALF_W: f32 = 6.0;
pub const BODY_H: f32 = 38.0;
pub const RUNNER_HEIGHT: f32 = 40.0;
pub const SAFE_FALL: f32 = RUNNER_HEIGHT * 1.5;
pub const FATAL_FALL: f32 = RUNNER_HEIGHT * 3.0;

pub const GRAVITY: f32 = 0.25;
pub const MAX_FALL_SPEED: f32 = 6.5;
pub const WALK_START: f32 = 0.6;
pub const RUN_ACCEL: f32 = 0.035;
pub const MAX_RUN: f32 = 3.0;
pub const WALK_MAX: f32 = 1.4;
pub const FRICTION: f32 = 0.12;
pub const SKID_MIN: f32 = 1.4;
pub const SKID_DECEL: f32 = 0.16;
pub const JUMP_STAND: f32 = 3.2;
pub const JUMP_RUN: f32 = 4.8;
pub const AIR_ACCEL: f32 = 0.04;
pub const AIR_MIN_LIMIT: f32 = 1.0;
pub const COYOTE_FRAMES: u8 = 6;
pub const BRACE_WINDOW_FRAMES: u16 = 12;
pub const PERFECT_BRACE_FRAMES: u16 = 3;
pub const BRACE_LOCKOUT_FRAMES: u16 = 20;
pub const ROLL_MIN_SPEED: f32 = 1.0;
pub const ROLL_SPEED: f32 = 1.8;
pub const ROLL_FRAMES: u16 = 28;
pub const ABSORB_FRAMES: u16 = 18;
pub const HARD_LAND_FRAMES: u16 = 50;
pub const LAND_FRAMES: u8 = 8;
pub const CLIMB_FRAMES: u16 = 40;
pub const COLLAPSE_FRAMES: u16 = 120;
pub const PIT_FRAMES: u16 = 60;
const PIT_COLLAPSE_FROM_FRAME: u16 = COLLAPSE_FRAMES - PIT_FRAMES;
pub const HANG_DEPTH: f32 = 44.0;
pub const LOW_HOLD_FEET: [f32; 10] = [44.0, 40.0, 33.0, 30.0, 23.0, 20.0, 13.0, 5.0, 0.0, 0.0];
pub const LOW_HOLD_MIN: f32 = 24.0;
pub const VAULT_MIN_SPEED: f32 = 2.4;
pub const VAULT_REACH: f32 = 24.0;
pub const VAULT_MIN: f32 = 16.0;
pub const VAULT_MAX: f32 = 56.0;
pub const VAULT_SPEED_KEPT: f32 = 0.95;
const VAULT_RISE_PART: f32 = 0.55;
pub const FAST_CLIMB_SPEED: f32 = 2.0;
pub const FAST_CLIMB_WINDOW_FRAMES: u16 = 8;
pub const CLIMB_EXIT_FAST: f32 = 2.0;
pub const CLIMB_POP_FROM_FRAME: u16 = CLIMB_FRAMES * 6 / 10;
pub const CLIMB_POP_SPEED: f32 = 2.2;
pub const HANG_PUSH: f32 = 1.4;
pub const CLIMB_END_INSET: f32 = 10.0;
pub const GRAB_FASTEST_RISE: f32 = -1.5;
pub const GRAB_COOLDOWN_FRAMES: u8 = 20;
pub const LOWER_REACH: f32 = 12.0;
pub const LOWER_FRAMES: u16 = 32;
pub const SWING_LENGTH: f32 = 30.0;
pub const SWING_PUMP: f32 = 0.0016;
pub const SWING_PUMP_RANGE: f32 = 0.9;
pub const SWING_DAMP: f32 = 0.997;
pub const SWING_MAX_RAD: f32 = 1.3;
pub const SWING_FULL_RAD: f32 = 1.0;
pub const THROW_VX_AT_REST: f32 = 1.2;
pub const THROW_VX_GAIN: f32 = 2.0;
pub const THROW_VY_AT_REST: f32 = 1.5;
pub const THROW_VY_GAIN: f32 = 2.5;
pub const THROW_BEHIND_SCALE: f32 = 0.6;
pub const PIPE_REACH: f32 = 20.0;
pub const PIPE_COOLDOWN_FRAMES: u8 = 15;
pub const WALL_SLIDE_SPEED: f32 = 0.8;
pub const WALL_GRIP_FRAMES: u16 = 36;
pub const WALL_KICK_VX: f32 = 2.2;
pub const WALL_KICK_VY: f32 = 4.0;
pub const JUMP_BUFFER_FRAMES: u16 = 6;
pub const WALL_LET_GO_FRAMES: u16 = 10;
pub const WALL_COOLDOWN_FRAMES: u8 = 20;
pub const WHOOSH_MIN_W: f32 = 0.03;
pub const WHOOSH_FULL_W: f32 = 0.11;
pub const SCRAPE_EVERY_FRAMES: u32 = 4;
pub const KICK_FRAMES: u8 = 10;

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// 1 facing right, -1 left.
    pub facing: f32,
    pub state: State,
    pub fall_from_y: f32,
    pub takeoff_speed: f32,
    pub grip: Grip,
    pub land_timer: u8,
    /// Where in the stride cycle (0..1).
    pub stride: f32,
    /// Swinging from a pipe: the angle of the body from straight down (rad,
    /// positive with the feet toward +x) and how fast it changes.
    pub swing_a: f32,
    pub swing_w: f32,
    pub wall_side: f32,
    pub kick_timer: u8,
    pub low_hold_from: Option<u16>,
    frames_since_a: u16,
    held_dir: f32,
    away_frames: u16,
    wall_cooldown: u8,
    pub clock: u32,
    pub last_fall: f32,
    pub last_landing: Landing,
    pub sounds: Vec<SoundEvent>,
    pub moves: Vec<Move>,
    thrown_from: Option<f32>,
    coyote: u8,
    frames_since_b: u16,
    mashed: bool,
    pub perfect_roll: bool,
    grab_speed: f32,
    hung_for: u16,
    pub fast_climb: bool,
    pub vault: Vault,
    grab_cooldown: u8,
    start: (f32, f32),
    pub mode: Mode,
}

impl Player {
    pub fn new(world: &World, mode: Mode) -> Player {
        let (x, y) = world.start_feet;
        Player {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            state: State::Ground,
            fall_from_y: y,
            takeoff_speed: 0.0,
            grip: Grip::default(),
            land_timer: 0,
            stride: 0.0,
            swing_a: 0.0,
            swing_w: 0.0,
            wall_side: 1.0,
            kick_timer: 0,
            low_hold_from: None,
            frames_since_a: u16::MAX,
            held_dir: 0.0,
            away_frames: 0,
            wall_cooldown: 0,
            clock: 0,
            last_fall: 0.0,
            last_landing: Landing::None,
            sounds: Vec::new(),
            moves: Vec::new(),
            thrown_from: None,
            coyote: 0,
            frames_since_b: u16::MAX,
            mashed: false,
            perfect_roll: false,
            vault: Vault::default(),
            grab_speed: 0.0,
            hung_for: 0,
            fast_climb: false,
            grab_cooldown: 0,
            start: (x, y),
            mode,
        }
    }

    pub fn braced(&self) -> bool {
        self.frames_since_b <= BRACE_WINDOW_FRAMES
    }

    pub fn perfect_brace(&self) -> bool {
        self.frames_since_b <= PERFECT_BRACE_FRAMES && !self.mashed
    }

    pub fn drop_from_apex(&self) -> f32 {
        if self.state == State::Air { (self.y - self.fall_from_y).max(0.0) } else { 0.0 }
    }

    pub fn update(&mut self, world: &World, input: &Input) {
        self.clock = self.clock.wrapping_add(1);
        self.frames_since_b = self.frames_since_b.saturating_add(1);
        if input.pressed(button::B) {
            self.mashed = self.frames_since_b < BRACE_LOCKOUT_FRAMES;
            self.frames_since_b = 0;
        }
        self.grab_cooldown = self.grab_cooldown.saturating_sub(1);
        self.wall_cooldown = self.wall_cooldown.saturating_sub(1);
        self.kick_timer = self.kick_timer.saturating_sub(1);
        self.frames_since_a = self.frames_since_a.saturating_add(1);
        self.held_dir = input.dir_x();
        if input.pressed(button::A) {
            self.frames_since_a = 0;
        }
        match self.state {
            State::Ground | State::Skid => self.update_ground(world, input),
            State::Air => self.update_air(world, input),
            State::Roll(t) => {
                if !self.perfect_roll {
                    self.vx *= 0.985;
                }
                let _ = self.move_x(world);
                if !world.supported(self.x, self.y, HALF_W) {
                    self.leave_ground();
                } else {
                    self.state = next_frame(t, ROLL_FRAMES).map_or(State::Ground, State::Roll);
                }
            }
            State::Absorb(t) => {
                self.vx = 0.0;
                self.state = next_frame(t, ABSORB_FRAMES).map_or(State::Ground, State::Absorb);
            }
            State::HardLand(t) => {
                self.vx = 0.0;
                self.state = next_frame(t, HARD_LAND_FRAMES).map_or(State::Ground, State::HardLand);
            }
            State::Hang => self.update_hang(world, input),
            State::Vault(t) => self.update_vault(world, t),
            State::Swing => self.update_swing(input),
            State::WallSlide(t) => self.update_wall(world, input, t),
            State::Climb(t) => {
                let next = t + if self.fast_climb { 2 } else { 1 };
                let pop = t >= CLIMB_POP_FROM_FRAME && input.pressed(button::A);
                if next >= CLIMB_FRAMES || pop {
                    self.x = self.grip.x + self.facing * CLIMB_END_INSET;
                    self.y = self.grip.y;
                    let run_on = if self.fast_climb { CLIMB_EXIT_FAST } else { 0.0 };
                    self.vx = self.facing * if pop { run_on.max(CLIMB_POP_SPEED) } else { run_on };
                    self.state = State::Ground;
                    self.sound(Sound::Step, if pop { 0.6 } else { 0.3 });
                    if pop {
                        self.moves.push(Move::Pop);
                    } else if self.fast_climb {
                        self.moves.push(Move::FastClimb);
                    }
                } else {
                    self.state = State::Climb(next);
                }
            }
            State::LowerToHang(t) => match next_frame(t, LOWER_FRAMES) {
                Some(t) => self.state = State::LowerToHang(t),
                None => self.hang_from(self.grip),
            },
            State::Collapse(t) => match next_frame(t, COLLAPSE_FRAMES) {
                Some(t) => self.state = State::Collapse(t),
                None => self.respawn(),
            },
        }
        if self.fell_into_pit(world) {
            self.drop_out_of_sight();
        }
    }

    fn fell_into_pit(&self, world: &World) -> bool {
        self.state == State::Air && self.y > world.height + RUNNER_HEIGHT
    }

    fn drop_out_of_sight(&mut self) {
        self.vx = 0.0;
        self.vy = 0.0;
        self.state = State::Collapse(PIT_COLLAPSE_FROM_FRAME);
        self.last_landing = Landing::Fatal;
        self.sound(Sound::Thud, 0.3);
    }

    fn respawn(&mut self) {
        self.thrown_from = None;
        (self.x, self.y) = self.start;
        self.vx = 0.0;
        self.vy = 0.0;
        self.facing = 1.0;
        self.state = State::Ground;
        self.land_timer = 0;
    }

    fn update_ground(&mut self, world: &World, input: &Input) {
        if self.state == State::Ground && input.pressed(button::DOWN) && self.try_lower(world) {
            return;
        }
        if self.state == State::Ground && input.pressed(button::UP) && self.try_reach_up(world) {
            return;
        }
        let d = input.dir_x();
        self.land_timer = self.land_timer.saturating_sub(1);
        if self.state == State::Skid {
            let s = (self.vx.abs() - SKID_DECEL).max(0.0);
            self.vx = self.vx.signum() * s;
            if s < 0.2 {
                self.vx = 0.0;
                if d != 0.0 {
                    self.facing = d;
                }
                self.state = State::Ground;
            }
        } else if d != 0.0 {
            if self.vx.abs() < 0.01 || d == self.facing {
                self.facing = d;
                let s = self.vx.abs().max(WALK_START) + RUN_ACCEL;
                self.vx = d * s.min(MAX_RUN);
            } else if self.vx.abs() > SKID_MIN {
                self.state = State::Skid;
                self.sound(Sound::Skid, self.vx.abs() / MAX_RUN);
            } else {
                self.facing = d;
                self.vx = 0.0;
            }
        } else {
            let s = (self.vx.abs() - FRICTION).max(0.0);
            self.vx = self.vx.signum() * s;
        }

        if input.pressed(button::A) {
            if self.state == State::Ground && self.try_vault(world) {
                return;
            }
            self.jump();
            self.air_motion(world);
            return;
        }
        let _ = self.move_x(world);
        let speed = self.vx.abs();
        let cycle = if speed < WALK_MAX { 32.0 } else { 44.0 + 34.0 * ((speed - WALK_MAX) / (MAX_RUN - WALK_MAX)) };
        let next = self.stride + speed / cycle;
        if speed > 0.05 && (self.stride * 2.0).floor() != (next * 2.0).floor() {
            self.sound(Sound::Step, 0.35 + 0.65 * speed / MAX_RUN);
        }
        self.stride = next.fract();
        if !world.supported(self.x, self.y, HALF_W) {
            self.leave_ground();
        }
    }

    fn update_air(&mut self, world: &World, input: &Input) {
        if self.coyote > 0 {
            self.coyote -= 1;
            if input.pressed(button::A) {
                self.jump();
            }
        }
        let d = input.dir_x();
        if d != 0.0 {
            let lim = self.takeoff_speed.max(AIR_MIN_LIMIT);
            self.vx = (self.vx + d * AIR_ACCEL).clamp(-lim, lim);
        }
        self.air_motion(world);
    }

    fn jump(&mut self) {
        let k = (self.vx.abs() / MAX_RUN).clamp(0.0, 1.0);
        self.vy = -(JUMP_STAND + (JUMP_RUN - JUMP_STAND) * k);
        self.sound(Sound::Jump, 0.4 + 0.6 * k);
        self.take_off();
        self.land_timer = 0;
    }

    fn update_wall(&mut self, world: &World, input: &Input, t: u16) {
        let side = self.wall_side;
        self.away_frames = if input.dir_x() == -side { self.away_frames + 1 } else { 0 };
        if self.kick_if_asked(side) {
            self.air_motion(world);
            return;
        }
        if input.pressed(button::DOWN) || self.away_frames > WALL_LET_GO_FRAMES || t + 1 >= WALL_GRIP_FRAMES {
            self.leave_wall();
            return;
        }
        self.vx = 0.0;
        self.vy = (self.vy + GRAVITY).min(WALL_SLIDE_SPEED);
        if self.move_y(world) {
            self.land();
            return;
        }
        if self.vy > 0.0 {
            self.fall_from_y = self.y;
            if self.vy > 0.1 && self.clock.is_multiple_of(SCRAPE_EVERY_FRAMES) {
                self.sound(Sound::Scrape, self.vy / WALL_SLIDE_SPEED);
            }
        } else {
            self.fall_from_y = self.fall_from_y.min(self.y);
        }
        self.try_grab(world);
        if self.state != State::WallSlide(t) {
            return;
        }
        if !self.wall_beside(world, side) {
            self.state = State::Air;
            return;
        }
        self.state = State::WallSlide(t + 1);
    }

    fn air_motion(&mut self, world: &World) {
        self.vy = (self.vy + GRAVITY).min(MAX_FALL_SPEED);
        let hit = self.move_x(world);
        let landed = self.move_y(world);
        self.fall_from_y = self.fall_from_y.min(self.y);
        if landed {
            self.land();
        } else {
            self.try_grab(world);
            if let Some(side) = hit
                && self.state == State::Air
            {
                self.try_cling(world, side);
            }
        }
    }

    fn try_cling(&mut self, world: &World, side: f32) {
        if self.wall_cooldown > 0 || !self.wall_beside(world, side) || world.supported(self.x, self.y, HALF_W) {
            return;
        }
        self.wall_side = side;
        self.facing = side;
        self.away_frames = 0;
        self.state = State::WallSlide(0);
        self.thrown_from = None;
        self.takeoff_speed = 0.0;
        self.sound(Sound::Grab, 0.3 + 0.2 * self.vx.abs().max(self.vy.abs()));
        self.kick_if_asked(side);
    }

    fn wall_beside(&self, world: &World, side: f32) -> bool {
        world.solid_at(self.x + side * (HALF_W + 0.5), self.y - BODY_H * 0.6)
    }

    fn kick_if_asked(&mut self, side: f32) -> bool {
        if self.frames_since_a > JUMP_BUFFER_FRAMES || self.held_dir != -side {
            return false;
        }
        self.vx = -side * WALL_KICK_VX;
        self.vy = -WALL_KICK_VY;
        self.facing = -side;
        self.take_off();
        self.frames_since_a = u16::MAX;
        self.wall_cooldown = 6;
        self.kick_timer = KICK_FRAMES;
        self.sound(Sound::Jump, 0.8);
        true
    }

    fn leave_wall(&mut self) {
        self.state = State::Air;
        self.vx = -self.wall_side * 0.5;
        self.takeoff_speed = 0.5;
        self.wall_cooldown = WALL_COOLDOWN_FRAMES;
    }

    fn land(&mut self) {
        self.touch_down();
        if self.last_landing == Landing::Perfect {
            self.moves.push(Move::Perfect);
        }
        self.reached(self.y);
    }

    fn touch_down(&mut self) {
        let fall = self.y - self.fall_from_y;
        self.last_fall = fall;
        self.vy = 0.0;
        if self.vx * self.facing < 0.0 {
            self.vx = 0.0;
        }
        let fatal = fall > FATAL_FALL
            && match self.mode {
                Mode::Easy => false,
                Mode::Normal => !self.braced(),
                Mode::Hard => true,
            };
        if fatal {
            self.vx = 0.0;
            self.state = State::Collapse(0);
            self.last_landing = Landing::Fatal;
            self.sound(Sound::Thud, 1.0);
        } else if fall > SAFE_FALL {
            if self.braced() {
                let perfect = self.perfect_brace();
                if self.vx.abs() >= ROLL_MIN_SPEED {
                    self.vx = self.facing * self.vx.abs().max(ROLL_SPEED);
                    self.state = State::Roll(0);
                    self.perfect_roll = perfect;
                    self.last_landing = if perfect { Landing::Perfect } else { Landing::Roll };
                    self.sound(Sound::Land, if perfect { 0.5 } else { 0.8 });
                    self.sound(Sound::Roll, self.vx.abs() / MAX_RUN);
                } else {
                    self.vx = 0.0;
                    self.state = State::Absorb(if perfect { ABSORB_FRAMES / 2 } else { 0 });
                    self.last_landing = if perfect { Landing::Perfect } else { Landing::Absorb };
                    self.sound(Sound::LandHeavy, 0.6);
                }
            } else {
                self.vx = 0.0;
                self.state = State::HardLand(0);
                self.last_landing = Landing::Hard;
                self.sound(Sound::LandHeavy, 1.0);
            }
        } else {
            self.state = State::Ground;
            self.last_landing = Landing::Soft;
            if fall > 16.0 {
                if self.perfect_brace() {
                    self.last_landing = Landing::Perfect;
                } else {
                    self.land_timer = LAND_FRAMES;
                    self.vx *= 0.85;
                }
            }
            self.sound(Sound::Land, 0.2 + 0.8 * fall / SAFE_FALL);
        }
    }

    fn try_grab(&mut self, world: &World) {
        if self.grab_cooldown > 0 || self.try_pipe(world) || self.vy < GRAB_FASTEST_RISE {
            return;
        }
        let hand_y = self.y - HANG_DEPTH;
        if self.grab_ledge(world, |top| (top - 6.0..=top + 4.0).contains(&hand_y)) {
            self.sound(Sound::Grab, 0.4 + 0.15 * self.vy.abs());
        }
    }

    fn try_vault(&mut self, world: &World) -> bool {
        let speed = self.vx * self.facing;
        if speed < VAULT_MIN_SPEED {
            return false;
        }
        let front = self.x + self.facing * HALF_W;
        for s in &world.solids {
            let face = s.side_met_moving(self.facing);
            let gap = (face - front) * self.facing;
            let h = self.y - s.y;
            if !(0.0..=VAULT_REACH).contains(&gap) || !(VAULT_MIN..=VAULT_MAX).contains(&h) {
                continue;
            }
            let frames = 10 + (h / 8.0) as u16;
            let carry = (speed * frames as f32).max(gap + 2.0 * HALF_W + 2.0);
            let to = (self.x + self.facing * carry, s.y);
            if world.solid_at(face + self.facing * 2.0, s.y - 2.0)
                || !world.box_free(body_at(to.0, to.1))
                || !world.box_free(Edges { left: self.x.min(to.0) - HALF_W, top: s.y - BODY_H, right: self.x.max(to.0) + HALF_W, bottom: s.y - 0.5 })
            {
                continue;
            }
            self.vault = Vault { from: (self.x, self.y), to, frames };
            self.moves.push(Move::Vault);
            self.state = State::Vault(0);
            self.land_timer = 0;
            self.sound(Sound::Grab, 0.3);
            return true;
        }
        false
    }

    fn update_vault(&mut self, world: &World, t: u16) {
        let v = self.vault;
        let k = (t + 1) as f32 / v.frames as f32;
        let rise = smoothstep((k / VAULT_RISE_PART).min(1.0));
        self.x = v.from.0 + (v.to.0 - v.from.0) * k;
        self.y = v.from.1 + (v.to.1 - v.from.1) * rise;
        if t + 1 >= v.frames {
            (self.x, self.y) = v.to;
            self.vx *= VAULT_SPEED_KEPT;
            self.vy = 0.0;
            self.sound(Sound::Step, 0.5);
            if world.supported(self.x, self.y, HALF_W) {
                self.state = State::Ground;
            } else {
                self.leave_ground();
            }
        } else {
            self.state = State::Vault(t + 1);
        }
    }

    fn leave_ground(&mut self) {
        self.state = State::Air;
        self.coyote = COYOTE_FRAMES;
        self.fall_from_y = self.y;
        self.vy = 0.0;
        self.takeoff_speed = self.vx.abs();
        self.land_timer = 0;
    }

    fn try_reach_up(&mut self, world: &World) -> bool {
        let feet_y = self.y;
        if !self.grab_ledge(world, |top| (LOW_HOLD_MIN..HANG_DEPTH).contains(&(feet_y - top))) {
            return false;
        }
        self.sound(Sound::Grab, 0.35);
        true
    }

    fn grab_ledge(&mut self, world: &World, within_reach: impl Fn(f32) -> bool) -> bool {
        let front = self.x + self.facing * HALF_W;
        for s in &world.solids {
            let cx = s.side_met_moving(self.facing);
            let gap = (cx - front) * self.facing;
            if !(-1.0..=3.0).contains(&gap) || !within_reach(s.y) || world.solid_at(cx + self.facing * 2.0, s.y - 2.0) {
                continue;
            }
            if self.hold_grip(world, Grip { x: cx, y: s.y }) {
                return true;
            }
        }
        false
    }

    fn hold_grip(&mut self, world: &World, grip: Grip) -> bool {
        let hx = grip.x - self.facing * (HALF_W + 0.5);
        let room = |depth: f32| world.box_free(body_at(hx, grip.y + depth));
        if room(HANG_DEPTH) {
            self.hang_from(grip);
            return true;
        }
        let depth = world.ground_below(hx, grip.y + 1.0) - grip.y;
        let Some(frame) = LOW_HOLD_FEET.iter().position(|&feet| feet <= depth) else {
            return false;
        };
        if !(LOW_HOLD_MIN..HANG_DEPTH).contains(&depth) || !room(depth) {
            return false;
        }
        self.hang_from(grip);
        self.y = grip.y + depth;
        self.low_hold_from = Some(frame as u16 * (CLIMB_FRAMES / LOW_HOLD_FEET.len() as u16));
        true
    }

    fn try_pipe(&mut self, world: &World) -> bool {
        let hand = self.y - HANG_DEPTH;
        let before = hand - self.vy;
        for b in &world.pipes {
            if (self.x - b.x).abs() > PIPE_REACH {
                continue;
            }
            let crossed = (before - b.y) * (hand - b.y) <= 0.0 || (hand - b.y).abs() <= 3.0;
            if !crossed {
                continue;
            }
            self.grip = Grip { x: b.x, y: b.y };
            self.sound(Sound::Clang, 0.4 + 0.2 * self.vx.hypot(self.vy));
            self.swing_a = ((self.x - b.x) / HANG_DEPTH).clamp(-1.0, 1.0).asin();
            self.swing_w = self.vx / SWING_LENGTH;
            if self.vx.abs() > 0.3 {
                self.facing = self.vx.signum();
            }
            self.place_on_swing();
            self.vx = 0.0;
            self.vy = 0.0;
            self.state = State::Swing;
            self.thrown_from = None;
            self.last_fall = 0.0;
            return true;
        }
        false
    }

    fn update_swing(&mut self, input: &Input) {
        let a0 = self.swing_a;
        let d = input.dir_x();
        if d != 0.0 && self.swing_a.abs() < SWING_PUMP_RANGE && (self.swing_w * d > 0.0 || self.swing_w.abs() < 0.002) {
            self.swing_w += d * SWING_PUMP;
        }
        self.swing_w -= GRAVITY / SWING_LENGTH * self.swing_a.sin();
        self.swing_w *= SWING_DAMP;
        self.swing_a += self.swing_w;
        if self.swing_a.abs() > SWING_MAX_RAD {
            self.swing_a = self.swing_a.clamp(-SWING_MAX_RAD, SWING_MAX_RAD);
            self.swing_w = 0.0;
        }
        self.place_on_swing();
        if a0 * self.swing_a < 0.0 && self.swing_w.abs() > WHOOSH_MIN_W {
            self.sound(Sound::Whoosh, self.swing_w.abs() / WHOOSH_FULL_W);
        }
        if input.pressed(button::A) {
            self.let_go_of_pipe(true);
        } else if input.pressed(button::DOWN) {
            self.let_go_of_pipe(false);
        }
    }

    fn place_on_swing(&mut self) {
        let (s, c) = self.swing_a.sin_cos();
        self.x = self.grip.x + s * HANG_DEPTH;
        self.y = self.grip.y + c * HANG_DEPTH;
    }

    fn let_go_of_pipe(&mut self, throw: bool) {
        self.thrown_from = throw.then_some(self.y);
        let (s, c) = self.swing_a.sin_cos();
        let v = SWING_LENGTH * self.swing_w;
        let (mut vx, mut vy) = (v * c, -v * s);
        if throw {
            let dir = if self.swing_w.abs() > 0.005 { self.swing_w.signum() } else { self.facing };
            let mut k = (self.swing_amplitude() / SWING_FULL_RAD).min(1.0);
            if self.swing_a * dir < 0.0 {
                k *= THROW_BEHIND_SCALE;
            }
            vx = dir * (THROW_VX_AT_REST + THROW_VX_GAIN * k);
            vy = -(THROW_VY_AT_REST + THROW_VY_GAIN * k);
        }
        self.vx = vx;
        self.vy = vy;
        if vx.abs() > 0.3 {
            self.facing = vx.signum();
        }
        self.take_off();
        self.grab_cooldown = PIPE_COOLDOWN_FRAMES;
    }

    fn swing_amplitude(&self) -> f32 {
        let c = self.swing_a.cos();
        (c - SWING_LENGTH * self.swing_w * self.swing_w / (2.0 * GRAVITY)).clamp(-1.0, 1.0).acos()
    }

    fn hang_from(&mut self, grip: Grip) {
        self.reached(grip.y);
        self.low_hold_from = None;
        self.hung_for = 0;
        self.grab_speed = if self.state == State::Air { self.takeoff_speed.max(self.vx.abs()) } else { 0.0 };
        self.grip = grip;
        self.x = grip.x - self.facing * (HALF_W + 0.5);
        self.y = grip.y + HANG_DEPTH;
        self.vx = 0.0;
        self.vy = 0.0;
        self.state = State::Hang;
        self.last_fall = 0.0;
    }

    fn reached(&mut self, y: f32) {
        if let Some(from) = self.thrown_from.take()
            && y <= from
            && self.last_landing != Landing::Fatal
        {
            self.moves.push(Move::Throw);
        }
    }

    fn try_lower(&mut self, world: &World) -> bool {
        let Some(s) = world.support_under(self.x, self.y, HALF_W) else {
            return false;
        };
        for dir in [self.facing, -self.facing] {
            let cx = s.side_met_moving(-dir);
            let ahead = (cx - self.x) * dir;
            if !(0.0..=LOWER_REACH).contains(&ahead) || world.solid_at(cx + dir * 2.0, s.y + 2.0) {
                continue;
            }
            let (hx, hy) = (cx + dir * (HALF_W + 0.5), s.y + HANG_DEPTH);
            if !world.box_free(body_at(hx, hy)) {
                continue;
            }
            self.grip = Grip { x: cx, y: s.y };
            self.facing = -dir;
            self.vx = 0.0;
            self.state = State::LowerToHang(0);
            self.sound(Sound::Grab, 0.35);
            return true;
        }
        false
    }

    fn sound(&mut self, kind: Sound, strength: f32) {
        self.sounds.push(SoundEvent { kind, strength: strength.clamp(0.0, 1.0) });
    }

    fn update_hang(&mut self, world: &World, input: &Input) {
        let away = if self.facing > 0.0 { button::LEFT } else { button::RIGHT };
        self.hung_for = self.hung_for.saturating_add(1);
        if input.held(button::UP) && self.can_climb(world) {
            self.fast_climb = self.grab_speed >= FAST_CLIMB_SPEED && self.hung_for <= FAST_CLIMB_WINDOW_FRAMES;
            self.state = State::Climb(self.low_hold_from.unwrap_or(0));
        } else if input.pressed(button::DOWN) || input.pressed(away) {
            self.vx = 0.0;
            if input.pressed(away) {
                self.facing = -self.facing;
                self.vx = self.facing * HANG_PUSH;
            }
            self.vy = 0.0;
            self.take_off();
            self.grab_cooldown = GRAB_COOLDOWN_FRAMES;
        }
    }

    fn take_off(&mut self) {
        self.state = State::Air;
        self.fall_from_y = self.y;
        self.takeoff_speed = self.vx.abs();
        self.coyote = 0;
        self.frames_since_b = u16::MAX;
    }

    fn can_climb(&self, world: &World) -> bool {
        let x = self.grip.x + self.facing * CLIMB_END_INSET;
        world.box_free(body_at(x, self.grip.y))
    }

    fn move_x(&mut self, world: &World) -> Option<f32> {
        let mut hit = None;
        let before = self.x;
        self.x += self.vx;
        if self.x < HALF_W {
            self.x = HALF_W;
            self.vx = 0.0;
        }
        if self.x > world.width - HALF_W {
            self.x = world.width - HALF_W;
            self.vx = 0.0;
        }
        for s in &world.solids {
            let entered = self.body_overlaps(self.x, s) && !self.body_overlaps(before, s);
            if entered {
                if self.vx > 0.0 {
                    self.x = s.x - HALF_W;
                } else if self.vx < 0.0 {
                    self.x = s.right() + HALF_W;
                }
                hit = Some(self.vx.signum());
                self.vx = 0.0;
            }
        }
        hit
    }

    fn body_overlaps(&self, x: f32, s: &Rect) -> bool {
        s.overlaps_interior(body_at(x, self.y))
    }

    fn move_y(&mut self, world: &World) -> bool {
        self.y += self.vy;
        let mut landed = false;
        for s in &world.solids {
            if s.overlaps_interior(body_at(self.x, self.y)) {
                if self.vy > 0.0 {
                    self.y = s.y;
                    landed = true;
                } else if self.vy < 0.0 {
                    self.y = s.bottom() + BODY_H;
                    self.vy = 0.0;
                }
            }
        }
        landed
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Ground,
    Skid,
    Air,
    Roll(u16),
    Absorb(u16),
    HardLand(u16),
    Hang,
    Climb(u16),
    Collapse(u16),
    LowerToHang(u16),
    Swing,
    WallSlide(u16),
    Vault(u16),
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::Ground => "ground",
            State::Skid => "skid",
            State::Air => "air",
            State::Roll(_) => "roll",
            State::Absorb(_) => "absorb",
            State::HardLand(_) => "hard land",
            State::Hang => "hang",
            State::Climb(_) => "climb",
            State::Collapse(_) => "collapse",
            State::LowerToHang(_) => "lower to hang",
            State::Swing => "swing",
            State::WallSlide(_) => "wall",
            State::Vault(_) => "vault",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    None,
    Soft,
    Roll,
    Absorb,
    Hard,
    Fatal,
    Perfect,
}

impl Landing {
    pub fn label(self) -> &'static str {
        match self {
            Landing::None => "—",
            Landing::Soft => "soft",
            Landing::Roll => "roll",
            Landing::Absorb => "absorb",
            Landing::Hard => "hard",
            Landing::Fatal => "fatal",
            Landing::Perfect => "perfect",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Vault,
    Perfect,
    FastClimb,
    Pop,
    Throw,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vault {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub frames: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grip {
    pub x: f32,
    pub y: f32,
}

pub fn full_run_jump_height() -> f32 {
    let (mut v, mut rise) = (JUMP_RUN - GRAVITY, 0.0);
    while v > 0.0 {
        rise += v;
        v -= GRAVITY;
    }
    rise
}

fn body_at(x: f32, feet_y: f32) -> Edges {
    Edges { left: x - HALF_W, top: feet_y - BODY_H, right: x + HALF_W, bottom: feet_y }
}

fn next_frame(t: u16, frames: u16) -> Option<u16> {
    (t + 1 < frames).then_some(t + 1)
}

fn smoothstep(u: f32) -> f32 {
    u * u * (3.0 - 2.0 * u)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::raster::Frame;
    use crate::anim::{AnimId, Bank};
    use crate::world::{FLOOR_Y, Rect};

    const SOLE_BELOW_FEET: i32 = 3;

    fn run(p: &mut Player, w: &World, buttons: u16, frames: usize) {
        let mut prev = 0;
        for _ in 0..frames {
            p.update(w, &Input::new(buttons, prev));
            prev = buttons;
        }
    }

    fn press_then_hold(p: &mut Player, w: &World, press: u16, hold: u16, frames: usize) {
        p.update(w, &Input::new(press | hold, 0));
        let mut prev = press | hold;
        for _ in 1..frames {
            p.update(w, &Input::new(hold, prev));
            prev = hold;
        }
    }

    fn jump_height(run_up: usize) -> f32 {
        let w = World::flat(4000.0);
        let mut p = Player::new(&w, Mode::Hard);
        run(&mut p, &w, button::RIGHT, run_up);
        let mut top: f32 = p.y;
        press_then_hold(&mut p, &w, button::A, button::RIGHT, 1);
        while p.state == State::Air {
            run(&mut p, &w, button::RIGHT, 1);
            top = top.min(p.y);
        }
        FLOOR_Y - top
    }

    fn on_tower(h: f32) -> (World, Player) {
        let mut w = World::flat(4000.0);
        w.solids.push(Rect::new(0.0, FLOOR_Y - h, 100.0, h));
        w.start_feet = (90.0, FLOOR_Y - h);
        let p = Player::new(&w, Mode::Hard);
        (w, p)
    }

    fn drop_off(h: f32, brace_at: Option<usize>) -> (Player, Landing) {
        let (w, _) = on_tower(h);
        let frames = {
            let mut p = Player::new(&w, Mode::Hard);
            let mut n = 0;
            while p.last_landing == Landing::None {
                p.update(&w, &Input::new(button::RIGHT, button::RIGHT));
                n += 1;
            }
            n
        };
        let mut p = Player::new(&w, Mode::Hard);
        let mut prev = 0;
        for f in 1..=frames {
            let b = button::RIGHT | if brace_at.is_some_and(|k| frames - f == k) { button::B } else { 0 };
            p.update(&w, &Input::new(b, prev));
            prev = b;
        }
        let landing = p.last_landing;
        (p, landing)
    }

    fn drop_in(mode: Mode, h: f32, brace: bool) -> Landing {
        let (w, _) = on_tower(h);
        let mut p = Player::new(&w, Mode::Hard);
        p.mode = mode;
        let mut prev = 0;
        let mut f = 0;
        while p.last_landing == Landing::None {
            let b = button::RIGHT | if brace && p.vy > 0.0 && f % 4 == 0 { button::B } else { 0 };
            p.update(&w, &Input::new(b, prev));
            prev = b;
            f += 1;
        }
        p.last_landing
    }

    fn by_wall() -> (World, Player) {
        let mut w = World::flat(4000.0);
        w.solids.push(Rect::new(100.0, FLOOR_Y - 70.0, 60.0, 70.0));
        w.start_feet = (100.0 - HALF_W, FLOOR_Y);
        let p = Player::new(&w, Mode::Hard);
        (w, p)
    }

    fn by_low_block() -> (World, Player) {
        let mut w = World::flat(4000.0);
        w.solids.push(Rect::new(100.0, FLOOR_Y - 40.0, 64.0, 40.0));
        w.start_feet = (100.0 - HALF_W, FLOOR_Y);
        let p = Player::new(&w, Mode::Hard);
        (w, p)
    }

    fn run_at_low_block(at: f32) -> (World, Player) {
        let mut w = World::flat(4000.0);
        w.solids.push(Rect::new(400.0, FLOOR_Y - 40.0, 64.0, 40.0));
        let mut p = Player::new(&w, Mode::Hard);
        let mut prev = 0;
        for _ in 0..400 {
            let gap = 400.0 - (p.x + HALF_W);
            let b = button::RIGHT | if p.state == State::Ground && gap <= at { button::A } else { 0 };
            p.update(&w, &Input::new(b, prev));
            prev = b;
            if p.state != State::Ground {
                break;
            }
        }
        (w, p)
    }

    fn run_up_the_wall(at: f32, pop: Option<u16>) -> (usize, f32) {
        let mut w = World::flat(4000.0);
        w.solids.push(Rect::new(400.0, FLOOR_Y - 80.0, 72.0, 80.0));
        let mut p = Player::new(&w, Mode::Hard);
        let mut prev = 0;
        let mut f = 0;
        let mut climbing = 0;
        while !(p.state == State::Ground && p.y < FLOOR_Y) {
            let gap = 400.0 - (p.x + HALF_W);
            let b = match p.state {
                State::Ground if gap <= at => button::RIGHT | button::A,
                State::Hang => button::UP,
                State::Climb(t) => {
                    climbing += 1;
                    if pop.is_some_and(|k| t >= k) && climbing % 2 == 0 { button::A } else { 0 }
                }
                _ => button::RIGHT,
            };
            p.update(&w, &Input::new(b, prev));
            prev = b;
            f += 1;
            assert!(f < 600, "stuck at {}, {} {:?}", p.x, p.y, p.state);
        }
        (f, p.vx)
    }

    fn near_edge(from_edge: f32) -> (World, Player) {
        let (mut w, _) = on_tower(FATAL_FALL + 16.0);
        w.start_feet = (100.0 - from_edge, w.start_feet.1);
        let p = Player::new(&w, Mode::Hard);
        (w, p)
    }

    fn under_bar() -> (World, Player) {
        let mut w = World::flat(4000.0);
        w.pipes.push(crate::world::Pipe { x: 130.0, y: FLOOR_Y - HANG_DEPTH - 12.0 });
        w.start_feet = (130.0, FLOOR_Y);
        let p = Player::new(&w, Mode::Hard);
        (w, p)
    }

    fn pump_and_throw(p: &mut Player, w: &World, amp: f32, at: f32) {
        let mut prev = 0;
        let mut peak: f32 = 0.0;
        for _ in 0..2000 {
            peak = peak.max(p.swing_a);
            let b = if peak >= amp && p.swing_w > 0.0 && p.swing_a >= at {
                button::A
            } else if p.swing_w >= 0.0 {
                button::RIGHT
            } else {
                button::LEFT
            };
            p.update(w, &Input::new(b, prev));
            prev = b;
            if p.state != State::Swing {
                return;
            }
        }
        panic!("never let go");
    }

    fn in_shaft() -> (World, Player) {
        let mut w = World::flat(4000.0);
        w.solids.push(Rect::new(52.0, FLOOR_Y - 160.0, 100.0, 160.0));
        w.solids.push(Rect::new(200.0, FLOOR_Y - 160.0, 100.0, 160.0));
        w.start_feet = (200.0 - HALF_W, FLOOR_Y);
        let p = Player::new(&w, Mode::Hard);
        (w, p)
    }

    fn onto_wall(p: &mut Player, w: &World) {
        press_then_hold(p, w, button::A, button::RIGHT, 2);
        assert!(matches!(p.state, State::WallSlide(_)), "{:?}", p.state);
        while p.vy <= 0.0 {
            run(p, w, 0, 1);
        }
    }

    fn sounds_over(p: &mut Player, w: &World, buttons: u16, frames: usize) -> Vec<SoundEvent> {
        p.sounds.clear();
        run(p, w, buttons, frames);
        std::mem::take(&mut p.sounds)
    }

    fn heard(p: &mut Player) -> Vec<Sound> {
        p.sounds.drain(..).map(|e| e.kind).collect()
    }

    fn drawn(f: &Frame, shift_x: i32) -> Vec<(i32, i32, u8)> {
        let mut px = Vec::new();
        for y in f.drawn_y.clone() {
            for x in f.drawn_x.clone() {
                let c = f.at(x, y);
                if c != 0 {
                    px.push((x as i32 - f.anchor.0 + shift_x, y as i32 - f.anchor.1, c));
                }
            }
        }
        px
    }

    #[test]
    fn the_highest_jump_is_from_a_full_run() {
        let h = jump_height(200);
        assert!((h - full_run_jump_height()).abs() < 0.5, "{h} vs {}", full_run_jump_height());
    }

    #[test]
    fn a_longer_run_up_jumps_higher() {
        assert!(jump_height(90) > jump_height(10));
        assert!(jump_height(10) > jump_height(0) - 0.01);
    }

    #[test]
    fn a_low_drop_needs_no_breakfall() {
        assert_eq!(drop_off(SAFE_FALL - 10.0, None).1, Landing::Soft);
    }

    #[test]
    fn a_high_drop_without_breakfall_is_a_hard_landing() {
        assert_eq!(drop_off(SAFE_FALL + 20.0, None).1, Landing::Hard);
    }

    #[test]
    fn breaking_a_high_drop_while_running_rolls() {
        assert_eq!(drop_off(SAFE_FALL + 20.0, Some(8)).1, Landing::Roll);
    }

    #[test]
    fn a_breakfall_at_the_last_moment_rolls_out_at_full_speed() {
        for (at, want) in [(PERFECT_BRACE_FRAMES as usize, Landing::Perfect), (PERFECT_BRACE_FRAMES as usize + 1, Landing::Roll)] {
            let (mut p, landing) = drop_off(SAFE_FALL + 20.0, Some(at));
            assert_eq!(landing, want, "B {at} before landing");
            let w = on_tower(SAFE_FALL + 20.0).0;
            let speed = p.vx;
            run(&mut p, &w, button::RIGHT, ROLL_FRAMES as usize);
            if want == Landing::Perfect {
                assert!(p.vx >= speed - 0.01, "{speed} -> {}", p.vx);
            } else {
                assert!(p.vx < speed * 0.8, "{speed} -> {}", p.vx);
            }
        }
    }

    #[test]
    fn b_at_the_last_moment_on_a_lower_drop_lands_in_the_stride() {
        let (p, landing) = drop_off(SAFE_FALL - 10.0, Some(2));
        assert_eq!(landing, Landing::Perfect);
        let (q, _) = drop_off(SAFE_FALL - 10.0, None);
        assert!(p.vx > q.vx * 1.15, "{} vs {}", p.vx, q.vx);
    }

    #[test]
    fn mashing_b_breaks_the_fall_but_never_perfectly() {
        let (w, _) = on_tower(SAFE_FALL + 20.0);
        let mut p = Player::new(&w, Mode::Hard);
        let mut prev = 0;
        let mut f = 0;
        while p.last_landing == Landing::None {
            let b = button::RIGHT | if f % 3 == 0 { button::B } else { 0 };
            p.update(&w, &Input::new(b, prev));
            prev = b;
            f += 1;
        }
        assert_eq!(p.last_landing, Landing::Roll);
    }

    #[test]
    fn a_breakfall_pressed_too_early_does_not_count() {
        assert_eq!(drop_off(SAFE_FALL + 20.0, Some(BRACE_WINDOW_FRAMES as usize + 10)).1, Landing::Hard);
    }

    #[test]
    fn a_drop_higher_than_three_times_the_height_cannot_be_broken() {
        let (p, landing) = drop_off(FATAL_FALL + 10.0, Some(3));
        assert_eq!(landing, Landing::Fatal);
        assert!(matches!(p.state, State::Collapse(_)));
    }

    #[test]
    fn from_too_high_easy_only_staggers_normal_needs_a_breakfall_and_hard_collapses() {
        let h = FATAL_FALL + 60.0;
        for (mode, braced, unbraced) in
            [(Mode::Easy, Landing::Roll, Landing::Hard), (Mode::Normal, Landing::Roll, Landing::Fatal), (Mode::Hard, Landing::Fatal, Landing::Fatal)]
        {
            assert_eq!(drop_in(mode, h, true), braced, "{mode:?} braced");
            assert_eq!(drop_in(mode, h, false), unbraced, "{mode:?} not braced");
        }
        for mode in Mode::TITLE_MENU {
            assert_eq!(drop_in(mode, SAFE_FALL + 20.0, false), Landing::Hard, "{mode:?}");
        }
    }

    #[test]
    fn after_collapsing_the_runner_starts_over_from_the_start() {
        let (w, _) = on_tower(FATAL_FALL + 10.0);
        let (mut p, _) = drop_off(FATAL_FALL + 10.0, None);
        run(&mut p, &w, 0, COLLAPSE_FRAMES as usize);
        assert_eq!((p.x, p.y), w.start_feet);
        assert_eq!(p.state, State::Ground);
    }

    #[test]
    fn jumping_up_a_wall_grabs_its_ledge_and_up_climbs_onto_it() {
        let (w, mut p) = by_wall();
        press_then_hold(&mut p, &w, button::A, button::RIGHT, 60);
        assert_eq!(p.state, State::Hang);
        assert_eq!(p.grip, Grip { x: 100.0, y: FLOOR_Y - 70.0 });
        run(&mut p, &w, button::UP, CLIMB_FRAMES as usize + 1);
        assert_eq!(p.state, State::Ground);
        assert_eq!(p.y, FLOOR_Y - 70.0);
        assert!(p.x > 100.0);
    }

    #[test]
    fn a_ledge_too_low_to_hang_from_is_held_with_the_feet_on_the_ground() {
        let (w, mut p) = by_low_block();
        p.y = FLOOR_Y - 20.0;
        p.state = State::Air;
        (p.vx, p.vy) = (1.0, 0.5);
        for _ in 0..60 {
            run(&mut p, &w, button::RIGHT, 1);
            if p.state == State::Hang {
                break;
            }
        }
        assert_eq!(p.state, State::Hang);
        assert_eq!(p.y, FLOOR_Y, "feet on the floor, not in it");
        assert!(p.low_hold_from.is_some_and(|from| from > 0));
        press_then_hold(&mut p, &w, button::LEFT, 0, 3);
        assert_eq!((p.state, p.y), (State::Ground, FLOOR_Y));
        assert!(p.vx < 0.0 && p.x < 100.0 - HALF_W, "at {} going {}", p.x, p.vx);
    }

    #[test]
    fn a_ledge_caught_at_a_run_climbs_fast_and_runs_on() {
        let fast = (20..60).map(|at| run_up_the_wall(at as f32, None)).filter(|&(_, v)| v >= CLIMB_EXIT_FAST - 0.01).count();
        assert!(fast > 0, "no jump distance gave a fast climb");
        println!("fast climbs from {fast} of 40 jump distances");
        let (_, v) = run_up_the_wall(2.0, None);
        assert_eq!(v, 0.0, "clung first: a plain climb");
    }

    #[test]
    fn a_late_in_a_climb_pops_over_the_top_running() {
        let (plain, v0) = run_up_the_wall(2.0, None);
        let (popped, v) = run_up_the_wall(2.0, Some(CLIMB_POP_FROM_FRAME));
        assert!(popped < plain, "{popped} vs {plain}");
        assert!(v >= CLIMB_POP_SPEED && v0 == 0.0);
    }

    #[test]
    fn a_at_a_run_by_a_low_wall_vaults_onto_it_keeping_the_speed() {
        let (w, mut p) = run_at_low_block(12.0);
        assert!(matches!(p.state, State::Vault(_)), "{:?}", p.state);
        let speed = p.vx;
        while matches!(p.state, State::Vault(_)) {
            run(&mut p, &w, button::RIGHT, 1);
        }
        assert_eq!((p.state, p.y), (State::Ground, FLOOR_Y - 40.0));
        assert!(p.vx >= speed * VAULT_SPEED_KEPT - 0.01, "{speed} -> {}", p.vx);
    }

    #[test]
    fn a_too_far_from_the_wall_or_too_slow_is_a_jump() {
        let (_, p) = run_at_low_block(VAULT_REACH + 20.0);
        assert_eq!(p.state, State::Air);
        let (w, mut p) = by_low_block();
        p.x -= 10.0;
        press_then_hold(&mut p, &w, button::A, 0, 1);
        assert_eq!(p.state, State::Air);
    }

    #[test]
    fn up_against_a_low_wall_takes_hold_and_climbs_it_without_a_jump() {
        let (w, mut p) = by_low_block();
        press_then_hold(&mut p, &w, button::UP, button::UP, 2);
        assert!(matches!(p.state, State::Climb(t) if t > 0), "{:?}", p.state);
        run(&mut p, &w, button::UP, CLIMB_FRAMES as usize);
        assert_eq!((p.state, p.y), (State::Ground, FLOOR_Y - 40.0));
        let (w, mut p) = by_wall();
        press_then_hold(&mut p, &w, button::UP, button::UP, 2);
        assert_eq!(p.state, State::Ground);
    }

    #[test]
    fn a_body_stuck_in_something_is_not_thrown_out_its_far_side() {
        let w = World::flat(4000.0);
        let mut p = Player::new(&w, Mode::Hard);
        (p.x, p.y) = (500.0, FLOOR_Y + 4.0);
        p.state = State::Air;
        p.vx = -0.5;
        run(&mut p, &w, button::LEFT, 2);
        assert!((p.x - 500.0).abs() < 5.0, "thrown to {}", p.x);
    }

    #[test]
    fn down_lets_go_of_the_ledge() {
        let (w, mut p) = by_wall();
        press_then_hold(&mut p, &w, button::A, button::RIGHT, 60);
        assert_eq!(p.state, State::Hang);
        press_then_hold(&mut p, &w, button::DOWN, 0, 1);
        assert_eq!(p.state, State::Air);
        run(&mut p, &w, 0, 30);
        assert_eq!(p.state, State::Ground);
    }

    #[test]
    fn turning_round_at_a_run_skids_first() {
        let w = World::flat(4000.0);
        let mut p = Player::new(&w, Mode::Hard);
        run(&mut p, &w, button::RIGHT, 60);
        run(&mut p, &w, button::LEFT, 1);
        assert_eq!(p.state, State::Skid);
        run(&mut p, &w, button::LEFT, 30);
        assert_eq!(p.facing, -1.0);
    }

    #[test]
    fn down_at_an_edge_lowers_into_a_hang_facing_the_wall() {
        let (w, mut p) = near_edge(4.0);
        press_then_hold(&mut p, &w, button::DOWN, 0, LOWER_FRAMES as usize + 1);
        assert_eq!(p.state, State::Hang);
        assert_eq!(p.grip, Grip { x: 100.0, y: w.start_feet.1 });
        assert_eq!(p.facing, -1.0);
    }

    #[test]
    fn down_away_from_an_edge_does_nothing() {
        let (w, mut p) = near_edge(40.0);
        press_then_hold(&mut p, &w, button::DOWN, 0, LOWER_FRAMES as usize + 1);
        assert_eq!(p.state, State::Ground);
    }

    #[test]
    fn hanging_first_makes_a_drop_too_high_to_jump_one_that_can_be_broken() {
        let (w, mut p) = near_edge(4.0);
        press_then_hold(&mut p, &w, button::DOWN, 0, LOWER_FRAMES as usize + 1);
        press_then_hold(&mut p, &w, button::DOWN, 0, 1);
        let mut prev = 0;
        while p.state == State::Air {
            let near = FLOOR_Y - p.y < 20.0 && !p.braced();
            let b = if near { button::B } else { 0 };
            p.update(&w, &Input::new(b, prev));
            prev = b;
        }
        assert!(p.last_fall < FATAL_FALL);
        assert!(matches!(p.last_landing, Landing::Absorb | Landing::Perfect), "{:?}", p.last_landing);
    }

    #[test]
    fn pushing_off_the_wall_from_a_hang_rolls_out_of_the_drop_running() {
        let (w, mut p) = near_edge(4.0);
        press_then_hold(&mut p, &w, button::DOWN, 0, LOWER_FRAMES as usize + 1);
        assert_eq!((p.state, p.facing), (State::Hang, -1.0));
        press_then_hold(&mut p, &w, button::RIGHT, button::RIGHT, 1);
        assert_eq!((p.state, p.facing), (State::Air, 1.0));
        let mut prev = button::RIGHT;
        while p.state == State::Air {
            let b = button::RIGHT | if FLOOR_Y - p.y < 12.0 && !p.braced() { button::B } else { 0 };
            p.update(&w, &Input::new(b, prev));
            prev = b;
        }
        assert!(matches!(p.last_landing, Landing::Roll | Landing::Perfect), "{:?}", p.last_landing);
        assert!(p.vx > 1.0);
    }

    #[test]
    fn jumping_up_to_a_pipe_catches_it() {
        let (w, mut p) = under_bar();
        press_then_hold(&mut p, &w, button::A, 0, 10);
        assert_eq!(p.state, State::Swing);
        assert_eq!((p.grip.x, p.grip.y), (w.pipes[0].x, w.pipes[0].y));
    }

    #[test]
    fn driving_the_swing_the_way_it_goes_swings_it_higher() {
        let (w, mut p) = under_bar();
        press_then_hold(&mut p, &w, button::A, 0, 10);
        let mut prev = 0;
        let mut peak: f32 = 0.0;
        for _ in 0..600 {
            let b = if p.swing_w >= 0.0 { button::RIGHT } else { button::LEFT };
            p.update(&w, &Input::new(b, prev));
            prev = b;
            peak = peak.max(p.swing_a);
        }
        assert!(peak > 0.9, "peak {peak}");
        assert_eq!(p.state, State::Swing);
    }

    #[test]
    fn letting_go_at_the_front_of_the_swing_throws_the_runner_forward_and_up() {
        let (w, mut p) = under_bar();
        press_then_hold(&mut p, &w, button::A, 0, 10);
        let x = p.grip.x;
        pump_and_throw(&mut p, &w, 0.9, 0.4);
        assert_eq!(p.state, State::Air);
        assert!(p.vx > 1.0 && p.vy < 0.0, "vx {} vy {}", p.vx, p.vy);
        run(&mut p, &w, 0, 200);
        assert!(p.x > x + 60.0, "landed at {}", p.x);
        assert!(!p.moves.contains(&Move::Throw), "{:?}", p.moves);
    }

    #[test]
    fn the_pipes_in_the_test_room_swing_across_to_the_far_roof() {
        let w = World::test_room();
        let mut p = Player::new(&w, Mode::Hard);
        (p.x, p.y) = (420.0, 136.0);
        let mut prev = 0;
        while matches!(p.state, State::Ground) {
            let b = button::RIGHT | if p.x >= 550.0 { button::A } else { 0 };
            p.update(&w, &Input::new(b, prev));
            prev = b;
        }
        run(&mut p, &w, button::RIGHT, 80);
        assert_eq!(p.state, State::Swing, "first pipe (at {}, {})", p.x, p.y);
        assert_eq!((p.grip.x, p.grip.y), (w.pipes[0].x, w.pipes[0].y));

        pump_and_throw(&mut p, &w, 0.9, 0.45);
        run(&mut p, &w, button::RIGHT, 80);
        assert_eq!(p.state, State::Swing, "second pipe (at {}, {})", p.x, p.y);
        assert!(!p.moves.contains(&Move::Throw), "{:?}", p.moves);

        pump_and_throw(&mut p, &w, 0.9, 0.45);
        for _ in 0..120 {
            run(&mut p, &w, button::RIGHT, 1);
            if p.state != State::Air {
                break;
            }
        }
        assert!(p.x > 880.0 && (p.y == 112.0 || p.state == State::Hang), "far roof (at {}, {}, {:?})", p.x, p.y, p.state);
        assert_eq!(p.moves.iter().filter(|&&m| m == Move::Throw).count(), 1, "{:?}", p.moves);
    }

    #[test]
    fn jumping_into_a_wall_clings_to_it_and_slides_down_slowly() {
        let (w, mut p) = in_shaft();
        onto_wall(&mut p, &w);
        assert_eq!(p.facing, 1.0);
        run(&mut p, &w, 0, 10);
        assert!(matches!(p.state, State::WallSlide(_)));
        assert!(p.vy > 0.0 && p.vy <= WALL_SLIDE_SPEED);
    }

    #[test]
    fn jump_with_the_other_way_held_kicks_off_the_wall_turning_round() {
        let (w, mut p) = in_shaft();
        onto_wall(&mut p, &w);
        let y = p.y;
        press_then_hold(&mut p, &w, button::A, button::LEFT, 1);
        assert_eq!(p.state, State::Air);
        assert_eq!(p.facing, -1.0);
        assert!(p.vx < 0.0 && p.vy < 0.0);
        let mut top = y;
        for _ in 0..30 {
            run(&mut p, &w, button::LEFT, 1);
            top = top.min(p.y);
        }
        assert!(matches!(p.state, State::WallSlide(_)), "{:?}", p.state);
        assert!(top < y - 20.0, "rose from {y} to {top}");
    }

    #[test]
    fn jump_without_a_direction_does_not_kick_off() {
        let (w, mut p) = in_shaft();
        onto_wall(&mut p, &w);
        press_then_hold(&mut p, &w, button::A, 0, 1);
        assert!(matches!(p.state, State::WallSlide(_)));
    }

    #[test]
    fn the_grip_on_a_wall_runs_out() {
        let (w, mut p) = in_shaft();
        (p.x, p.y) = (200.0 - HALF_W - 2.0, 120.0);
        p.state = State::Air;
        p.vx = 1.0;
        run(&mut p, &w, 0, 3);
        assert!(matches!(p.state, State::WallSlide(_)));
        run(&mut p, &w, 0, WALL_GRIP_FRAMES as usize + 2);
        assert_eq!(p.state, State::Air);
    }

    #[test]
    fn kicking_up_the_gap_in_the_test_room_reaches_the_top() {
        let w = World::test_room();
        let mut p = Player::new(&w, Mode::Hard);
        let tower = w.solids.iter().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
        let (gap_x, top) = (tower.x, tower.y);
        (p.x, p.y) = (gap_x - 20.0, FLOOR_Y);
        let mut prev = 0;
        let mut kicks = 0;
        for _ in 0..900 {
            let b = match p.state {
                State::Ground if p.y == FLOOR_Y => button::RIGHT | if (gap_x - HALF_W - p.x) < 1.0 { button::A } else { 0 },
                State::WallSlide(_) if p.vy > 0.0 => {
                    kicks += 1;
                    button::A | if p.facing > 0.0 { button::LEFT } else { button::RIGHT }
                }
                State::Air => {
                    if p.facing > 0.0 {
                        button::RIGHT
                    } else {
                        button::LEFT
                    }
                }
                State::Hang => button::UP,
                _ => 0,
            };
            p.update(&w, &Input::new(b, prev));
            prev = b;
            if p.state == State::Ground && p.y == top {
                assert!(kicks >= 2, "kicks {kicks}");
                return;
            }
        }
        panic!("never reached the top: at {}, {} {:?}", p.x, p.y, p.state);
    }

    #[test]
    fn running_makes_footsteps_and_faster_ones_are_harder() {
        let w = World::flat(4000.0);
        let mut p = Player::new(&w, Mode::Hard);
        let early = sounds_over(&mut p, &w, button::RIGHT, 30);
        let late = sounds_over(&mut p, &w, button::RIGHT, 60);
        let steps = |v: &[SoundEvent]| v.iter().filter(|e| e.kind == Sound::Step).map(|e| e.strength).collect::<Vec<_>>();
        let (early, late) = (steps(&early), steps(&late));
        assert!(!early.is_empty() && !late.is_empty());
        assert!(late.iter().cloned().fold(0.0, f32::max) > early.iter().cloned().fold(0.0, f32::max));
    }

    #[test]
    fn standing_still_makes_no_sound() {
        let w = World::flat(4000.0);
        let mut p = Player::new(&w, Mode::Hard);
        assert!(sounds_over(&mut p, &w, 0, 120).is_empty());
    }

    #[test]
    fn landings_sound_by_how_they_went() {
        let kinds = |h: f32, brace: Option<usize>| {
            let (mut w, _) = on_tower(h);
            w.start_feet.0 = 90.0;
            let mut p = Player::new(&w, Mode::Hard);
            let mut prev = 0;
            let mut heard = Vec::new();
            while p.last_landing == Landing::None {
                let b = button::RIGHT | if brace.is_some() && p.y > FLOOR_Y - 20.0 && !p.braced() { button::B } else { 0 };
                p.update(&w, &Input::new(b, prev));
                prev = b;
                heard.extend(p.sounds.drain(..).map(|e| e.kind));
            }
            heard
        };
        assert!(kinds(SAFE_FALL - 10.0, None).contains(&Sound::Land));
        assert!(kinds(SAFE_FALL + 20.0, None).contains(&Sound::LandHeavy));
        assert!(kinds(SAFE_FALL + 20.0, Some(0)).contains(&Sound::Roll));
        assert!(kinds(FATAL_FALL + 10.0, None).contains(&Sound::Thud));
    }

    #[test]
    fn jumping_and_skidding_sound() {
        let w = World::flat(4000.0);
        let mut p = Player::new(&w, Mode::Hard);
        run(&mut p, &w, button::RIGHT, 60);
        p.sounds.clear();
        run(&mut p, &w, button::LEFT, 1);
        assert!(p.sounds.iter().any(|e| e.kind == Sound::Skid));
        let heard = {
            p.sounds.clear();
            press_then_hold(&mut p, &w, button::A, 0, 1);
            std::mem::take(&mut p.sounds)
        };
        assert!(heard.iter().any(|e| e.kind == Sound::Jump));
    }

    #[test]
    fn grabbing_a_ledge_or_a_pipe_sounds() {
        let (w, mut p) = by_wall();
        let mut kinds = Vec::new();
        p.update(&w, &Input::new(button::A | button::RIGHT, 0));
        while p.state != State::Hang {
            p.update(&w, &Input::new(button::RIGHT, button::RIGHT));
            kinds.extend(heard(&mut p));
        }
        kinds.extend(heard(&mut p));
        assert!(kinds.contains(&Sound::Grab), "{kinds:?}");

        let (w, mut p) = under_bar();
        press_then_hold(&mut p, &w, button::A, 0, 10);
        assert_eq!(p.state, State::Swing);
        assert!(heard(&mut p).contains(&Sound::Clang));
    }

    #[test]
    fn lowering_over_an_edge_sounds_the_hands_taking_hold() {
        let (w, mut p) = near_edge(4.0);
        press_then_hold(&mut p, &w, button::DOWN, 0, 2);
        assert!(heard(&mut p).contains(&Sound::Grab));
    }

    #[test]
    fn sliding_down_a_wall_scrapes_all_the_way() {
        let (w, mut p) = in_shaft();
        onto_wall(&mut p, &w);
        p.sounds.clear();
        run(&mut p, &w, 0, 24);
        let scrapes = heard(&mut p).iter().filter(|&&k| k == Sound::Scrape).count();
        assert!(scrapes >= 4, "{scrapes} scrapes");
    }

    #[test]
    fn hanging_still_from_a_pipe_is_quiet() {
        let (w, mut p) = under_bar();
        press_then_hold(&mut p, &w, button::A, 0, 10);
        p.sounds.clear();
        run(&mut p, &w, 0, 120);
        assert!(heard(&mut p).is_empty());
    }

    #[test]
    fn a_big_swing_whooshes_past_the_bottom() {
        let (w, mut p) = under_bar();
        press_then_hold(&mut p, &w, button::A, 0, 10);
        let mut prev = 0;
        for _ in 0..600 {
            let b = if p.swing_w >= 0.0 { button::RIGHT } else { button::LEFT };
            p.update(&w, &Input::new(b, prev));
            prev = b;
        }
        p.sounds.clear();
        for _ in 0..90 {
            let b = if p.swing_w >= 0.0 { button::RIGHT } else { button::LEFT };
            p.update(&w, &Input::new(b, prev));
            prev = b;
        }
        let kinds = heard(&mut p);
        let count = |k: Sound| kinds.iter().filter(|&&x| x == k).count();
        assert!(count(Sound::Whoosh) >= 2, "{kinds:?}");
        assert!(kinds.iter().all(|&k| k == Sound::Whoosh), "{kinds:?}");
    }

    #[test]
    fn low_hold_feet_match_the_drawn_climb() {
        let bank = Bank::from_sprite_sheet();
        for (i, &table) in LOW_HOLD_FEET.iter().enumerate() {
            let f = bank.frame(AnimId::Climb, i);
            let feet = (f.drawn_y.end as i32 - f.anchor.1 - SOLE_BELOW_FEET).max(0);
            assert_eq!(table, feet as f32, "climb frame {i}");
        }
    }

    #[test]
    fn the_climb_ends_drawn_where_the_runner_then_stands() {
        let bank = Bank::from_sprite_sheet();
        let last = bank.frame(AnimId::Climb, bank.len(AnimId::Climb) - 1);
        assert_eq!(drawn(last, -(CLIMB_END_INSET as i32)), drawn(bank.frame(AnimId::Idle, 0), 0));
    }

    #[test]
    fn climbing_from_the_floor_the_feet_stay_on_the_wall_face() {
        let bank = Bank::from_sprite_sheet();
        let away = -(HALF_W as i32) - 2;
        let pulled_up = 2;
        for i in pulled_up..bank.len(AnimId::Climb) {
            let below_top = drawn(bank.frame(AnimId::Climb, i), 0).into_iter().filter(|&(_, y, _)| y > 0);
            let outmost = below_top.map(|(x, _, _)| x).min().unwrap_or(0);
            assert!(outmost >= away, "climb frame {i}: drawn {outmost} from the wall");
        }
    }
}
