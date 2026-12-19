use crate::world::{FLOOR_Y, Pipe, Rect, World};

mod files {
    include!(concat!(env!("OUT_DIR"), "/course.rs"));
}

pub const STAGES: usize = files::STAGES.len();

pub const CELL: f32 = 8.0;

const PAST_THE_GOAL: f32 = 400.0;

const ROWS: usize = (FLOOR_Y / CELL) as usize;

#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub sections: Vec<PlacedSection>,
}

impl Plan {
    /// Stage `stage` (from 0, below `STAGES`), as the world to run and where
    /// its sections went.
    pub fn course(stage: usize) -> (World, Plan) {
        let mut w = World::flat(f32::INFINITY);
        match lay_out(&mut w, files::STAGES[stage], files::SECTIONS) {
            Ok(plan) => {
                w.width = w.goal_x + PAST_THE_GOAL;
                w.dig(w.width, f32::INFINITY);
                (w, plan)
            }
            Err(e) => panic!("wasm/course/{e}"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct PlacedSection {
    pub name: String,
    pub x: f32,
    pub width: f32,
}

impl World {
    pub fn course(stage: usize) -> World {
        Plan::course(stage).0
    }
}

fn lay_out(w: &mut World, (stage, text): (&str, &str), sections: &[(&str, &str)]) -> Result<Plan, String> {
    let mut x = 0.0;
    let mut plan = Plan::default();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let at = |e: String| format!("stages/{stage}.txt:{}: {e}", i + 1);
        if let Some(n) = line.strip_prefix("run ") {
            x += n.trim().parse::<f32>().map_err(|_| at(format!("not a length: {n}")))?;
        } else {
            let (_, text) = sections.iter().find(|(name, _)| *name == line).ok_or_else(|| at(format!("no section {line}")))?;
            let width = section(w, x, text).map_err(|e| format!("sections/{line}.txt:{e}"))?;
            plan.sections.push(PlacedSection { name: line.to_string(), x, width });
            x += width;
        }
    }
    w.goal_x = x;
    Ok(plan)
}

fn section(w: &mut World, x: f32, text: &str) -> Result<f32, String> {
    let mut rows: Vec<(usize, &str)> = Vec::new();
    let mut floor = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim_end();
        if line.starts_with("//") {
            continue;
        }
        if line.contains('=') && line.bytes().all(|c| c == b'=' || c == b' ') {
            floor = Some((i, line.len()));
            let mut c = 0;
            let bytes = line.as_bytes();
            while c < bytes.len() {
                if bytes[c] == b' ' {
                    let from = c;
                    while bytes[c] == b' ' {
                        c += 1;
                    }
                    w.dig(x + from as f32 * CELL, x + c as f32 * CELL);
                } else {
                    c += 1;
                }
            }
            break;
        }
        rows.push((i, line));
    }
    while rows.first().is_some_and(|(_, l)| l.trim().is_empty()) {
        rows.remove(0);
    }
    let (floor_line, cols) = floor.ok_or("no floor (a line of =) under the drawing")?;
    if rows.len() > ROWS {
        return Err(format!("{}: {} lines above the floor (at most {ROWS})", floor_line + 1, rows.len()));
    }
    let top = ROWS - rows.len();
    let mut grid = vec![vec![false; ROWS]; cols];
    for (r, &(i, line)) in rows.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            let err = |what: &str| Err(format!("{}:{}: {what}", i + 1, c + 1));
            if c >= cols {
                if ch != ' ' {
                    return err("past the end of the floor");
                }
                continue;
            }
            match ch {
                '#' => grid[c][top + r] = true,
                'P' => w.pipes.push(Pipe { x: x + (c as f32 + 0.5) * CELL, y: ((top + r) as f32 + 0.5) * CELL }),
                ' ' | '.' => {}
                _ => return err(&format!("unknown {ch:?} (# solid, P pipe, space or . nothing)")),
            }
        }
    }
    let runs = |col: &Vec<bool>| {
        let mut out = Vec::new();
        let mut r = 0;
        while r < ROWS {
            if col[r] {
                let from = r;
                while r < ROWS && col[r] {
                    r += 1;
                }
                out.push((from, r - from));
            } else {
                r += 1;
            }
        }
        out
    };
    let mut c = 0;
    while c < cols {
        let here = runs(&grid[c]);
        let mut end = c + 1;
        while end < cols && runs(&grid[end]) == here {
            end += 1;
        }
        for (r, n) in here {
            w.solids.push(Rect::new(x + c as f32 * CELL, r as f32 * CELL, (end - c) as f32 * CELL, n as f32 * CELL));
        }
        c = end;
    }
    Ok(cols as f32 * CELL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Mode;
    use crate::input::{Input, button};
    use crate::player::{HALF_W, Landing, MAX_RUN, Move, Player, SAFE_FALL, State, VAULT_MAX, VAULT_MIN_SPEED};

    const ABOVE_RUN_UP: f32 = 200.0;
    const ABOVE_MIN_LEAD_FRAMES: usize = 40;

    struct Bot {
        prev: u16,
        kicking: bool,
        back_to: Option<f32>,
        peak: f32,
        tick: u32,
    }

    impl Bot {
        fn new() -> Bot {
            Bot { prev: 0, kicking: false, back_to: None, peak: 0.0, tick: 0 }
        }

        fn tap(&self, b: u16) -> u16 {
            if self.tick.is_multiple_of(2) { b } else { 0 }
        }

        fn buttons(&mut self, p: &Player, w: &World) -> u16 {
            self.tick += 1;
            if p.state != State::Swing {
                self.peak = 0.0;
            }
            match p.state {
                State::Ground => {
                    self.kicking = false;
                    self.on_ground(p, w)
                }
                State::Air => {
                    let dir = if self.kicking && p.facing < 0.0 { button::LEFT } else { button::RIGHT };
                    let brace = if p.vy > 0.0 && p.drop_from_apex() > SAFE_FALL - 20.0 { self.tap(button::B) } else { 0 };
                    dir | brace
                }
                State::WallSlide(_) => {
                    let side = p.wall_side;
                    let other = w.solids.iter().any(|s| {
                        let face = s.side_met_moving(-side);
                        (face - p.x) * -side > 0.0 && (face - p.x).abs() < 70.0 && s.y < p.y - 20.0 && s.bottom() > p.y - 30.0
                    });
                    if other && p.vy > 0.0 {
                        self.kicking = true;
                        button::A | if side > 0.0 { button::LEFT } else { button::RIGHT }
                    } else {
                        0
                    }
                }
                State::Hang => {
                    if p.facing > 0.0 {
                        button::UP
                    } else {
                        self.tap(button::DOWN)
                    }
                }
                State::Swing => {
                    self.peak = self.peak.max(p.swing_a);
                    if self.peak >= 0.9 && p.swing_w > 0.0 && p.swing_a >= 0.45 {
                        button::A
                    } else if p.swing_w >= 0.0 {
                        button::RIGHT
                    } else {
                        button::LEFT
                    }
                }
                _ => button::RIGHT,
            }
        }

        fn on_ground(&mut self, p: &Player, w: &World) -> u16 {
            if let Some(x) = self.back_to {
                if p.x > x {
                    return button::LEFT;
                }
                self.back_to = None;
            }
            let front = p.x + HALF_W;
            let wall = w.solids.iter().filter(|s| s.x >= front - 1.0 && s.y < p.y - 0.5 && s.bottom() > p.y - 38.0).min_by(|a, b| a.x.total_cmp(&b.x));
            let under = w.solids.iter().find(|s| (s.y - p.y).abs() < 0.5 && p.x - HALF_W < s.right() && p.x + HALF_W > s.x);
            let edge = under.map(|s| s.right()).unwrap_or(f32::INFINITY);
            let speed = p.vx.max(0.0);

            if let Some(s) = wall.filter(|s| s.x <= edge + 1.0) {
                let (dist, h) = (s.x - front, p.y - s.y);
                if h <= 28.0 {
                    return button::RIGHT | if dist < 24.0 { self.tap(button::A) } else { 0 };
                }
                if h <= VAULT_MAX && speed >= VAULT_MIN_SPEED + 0.05 {
                    return button::RIGHT | if dist < 14.0 { self.tap(button::A) } else { 0 };
                }
                if h <= 90.0 {
                    let need = if h < 44.0 { 2.6 } else { ((h - 60.0) / 28.0).clamp(0.0, 1.0) * 2.6 };
                    if dist < 14.0 && speed + 0.05 < need {
                        let behind = w
                            .solids
                            .iter()
                            .filter(|o| o.right() <= p.x - HALF_W + 1.0 && o.y < p.y - 0.5 && o.bottom() > p.y - 38.0)
                            .map(|o| o.right() + HALF_W + 2.0)
                            .fold(f32::NEG_INFINITY, f32::max);
                        self.back_to = Some((s.x - 150.0).max(behind));
                        return button::LEFT;
                    }
                    return button::RIGHT | if dist < 14.0 { self.tap(button::A) } else { 0 };
                }
                return button::RIGHT | if dist < 1.0 { self.tap(button::A) } else { 0 };
            }

            let to_edge = edge - p.x;
            if to_edge < 40.0 {
                let pipe = w.pipes.iter().any(|b| b.x > edge && b.x < edge + 160.0 && b.y < p.y);
                let roof = w.solids.iter().any(|s| s.x >= edge + 1.0 && s.x < edge + 130.0 && (s.y - p.y).abs() < 1.0);
                let up = w.solids.iter().any(|s| s.x >= edge + 1.0 && s.x < edge + 60.0 && (1.0..=44.0).contains(&(p.y - s.y)));
                if pipe || roof || up {
                    return button::RIGHT | if to_edge < 10.0 { self.tap(button::A) } else { 0 };
                }
                let drop = w.ground_below(edge + HALF_W + 4.0, p.y) - p.y;
                if drop > 110.0 {
                    return if to_edge < 10.0 {
                        self.tap(button::DOWN)
                    } else if speed > 1.0 {
                        0
                    } else {
                        button::RIGHT
                    };
                }
            }
            button::RIGHT
        }
    }

    #[derive(Debug, Default)]
    struct MoveCounts {
        lowered: u32,
        pipes_caught: u32,
        wall_kicks: u32,
        climbs: u32,
        breakfalls: u32,
        hard_landings: u32,
    }

    impl MoveCounts {
        fn every_skill_used(&self) -> bool {
            [self.lowered, self.pipes_caught, self.wall_kicks, self.climbs, self.breakfalls].iter().all(|&n| n > 0)
        }
    }

    fn stages() -> impl Iterator<Item = (World, Plan)> {
        (0..STAGES).map(Plan::course)
    }

    #[test]
    fn every_stage_fits_the_coordinates_a_ghost_keeps() {
        for (i, (w, _)) in stages().enumerate() {
            assert!(w.width <= i16::MAX as f32, "stage {} is {} wide", i + 1, w.width);
        }
    }

    fn first_stage_with(has: impl Fn(&World) -> bool) -> World {
        stages().map(|(w, _)| w).find(|w| has(w)).expect("a stage with it")
    }

    fn drive(p: &mut Player, w: &World, bot: &mut Bot, frames: usize, mut with: impl FnMut(&Player, u16) -> u16, done: impl Fn(&Player) -> bool) -> bool {
        for _ in 0..frames {
            let b = with(p, bot.buttons(p, w));
            p.update(w, &Input::new(b, bot.prev));
            bot.prev = b;
            assert!(p.last_landing != Landing::Fatal, "fell to death from {} at {}", p.last_fall, p.x);
            if done(p) {
                return true;
            }
        }
        false
    }

    fn splits(w: &World) -> Vec<(f32, f32)> {
        let slab = |s: &&Rect| s.h == 16.0 && s.y == FLOOR_Y - 64.0;
        let mut out: Vec<(f32, f32)> = Vec::new();
        for s in w.solids.iter().filter(slab) {
            match out.last_mut() {
                Some(last) if s.x - last.1 < 100.0 => last.1 = s.right(),
                _ => out.push((s.x - 72.0, s.right())),
            }
        }
        out
    }

    fn through_split(w: &World, (start, end): (f32, f32), below: bool) -> usize {
        let mut p = Player::new(w, Mode::Hard);
        (p.x, p.y, p.vx) = if below { (start + 60.0, FLOOR_Y, MAX_RUN) } else { (start - ABOVE_RUN_UP, FLOOR_Y, MAX_RUN) };
        let mut bot = Bot::new();
        for f in 0..3000 {
            let b = bot.buttons(&p, w);
            let was = p.state;
            p.update(w, &Input::new(b, bot.prev));
            bot.prev = b;
            if std::env::var("SPLIT_TRACE").is_ok() && std::mem::discriminant(&was) != std::mem::discriminant(&p.state) {
                println!("  {f} {:?} x={:.0} y={:.0} vx={:.2}", p.state, p.x, p.y, p.vx);
            }
            assert!(p.last_landing != Landing::Fatal, "fell to death at {}", p.x);
            if p.x > end + 40.0 && p.state == State::Ground && p.y == FLOOR_Y {
                return f;
            }
        }
        panic!("never through the split ({}): at {}, {} {:?}", if below { "below" } else { "above" }, p.x, p.y, p.state);
    }

    #[test]
    fn a_section_is_read_column_by_column_standing_on_its_floor() {
        let mut w = World::flat(1000.0);
        let text = "// a note\n  P\n#   ..\n## ###\n=======\n";
        assert_eq!(section(&mut w, 100.0, text), Ok(7.0 * CELL));
        let row = |r: f32| r * CELL;
        assert_eq!(
            w.solids[1..],
            [
                Rect::new(100.0, FLOOR_Y - row(2.0), CELL, row(2.0)),
                Rect::new(100.0 + CELL, FLOOR_Y - row(1.0), CELL, row(1.0)),
                Rect::new(100.0 + 3.0 * CELL, FLOOR_Y - row(1.0), 3.0 * CELL, row(1.0)),
            ]
        );
        assert_eq!(w.pipes, [Pipe { x: 100.0 + 2.5 * CELL, y: FLOOR_Y - 2.5 * CELL }]);
    }

    #[test]
    fn something_off_the_ground_is_a_block_of_its_own() {
        let mut w = World::flat(1000.0);
        section(&mut w, 0.0, "##\n  \n##\n==\n").unwrap();
        assert_eq!(w.solids[1..], [Rect::new(0.0, FLOOR_Y - 3.0 * CELL, 2.0 * CELL, CELL), Rect::new(0.0, FLOOR_Y - CELL, 2.0 * CELL, CELL)]);
    }

    #[test]
    fn a_mistake_in_the_course_says_where() {
        let mut w = World::flat(1000.0);
        assert_eq!(section(&mut w, 0.0, "#\n"), Err("no floor (a line of =) under the drawing".into()));
        assert_eq!(section(&mut w, 0.0, "// x\n #x\n===\n"), Err("2:3: unknown 'x' (# solid, P pipe, space or . nothing)".into()));
        assert_eq!(section(&mut w, 0.0, "####\n==\n"), Err("1:3: past the end of the floor".into()));
        let sections = [("a", "#\n=\n")];
        assert!(lay_out(&mut w, ("1", "// x\nrun 8\na\n"), &sections).is_ok_and(|p| p.sections == [PlacedSection { name: "a".into(), x: 8.0, width: CELL }]));
        assert_eq!(lay_out(&mut w, ("2", "a\nrun x\n"), &sections), Err("stages/2.txt:2: not a length: x".into()));
        assert_eq!(lay_out(&mut w, ("1", "// b\nb\n"), &sections), Err("stages/1.txt:2: no section b".into()));
    }

    #[test]
    fn the_goal_is_where_the_stage_ends() {
        let mut w = World::flat(f32::INFINITY);
        lay_out(&mut w, ("1", "run 8\na\nrun 16\n"), &[("a", "#\n=\n")]).unwrap();
        assert_eq!(w.goal_x, 8.0 + CELL + 16.0);
    }

    #[test]
    fn every_pit_is_cleared_by_running_and_jumping_without_a_breakfall() {
        for (w, plan) in stages() {
            pits_in_the_stage_are_cleared(&w, &plan);
        }
    }

    fn pits_in_the_stage_are_cleared(w: &World, plan: &Plan) {
        let pit = |x: f32| w.ground_below(x, 0.0).is_infinite();
        let mut runs = Vec::new();
        for PlacedSection { name, x, width } in &plan.sections {
            if name.contains("gaps") {
                let first = w.solids.iter().filter(|s| s.x >= *x && s.y < FLOOR_Y).min_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
                runs.push(((first.x + HALF_W + 1.0, first.y), x + width));
            } else if name.starts_with("pit") {
                runs.push((((x - 120.0).max(w.start_feet.0), FLOOR_Y), x + width + 40.0));
            }
        }
        for ((sx, sy), to) in runs {
            let mut p = Player::new(w, Mode::Hard);
            (p.x, p.y) = (sx, sy);
            let mut prev = 0;
            for frame in 0..600 {
                let ahead = p.x + HALF_W + 8.0;
                let jump = p.state == State::Ground && pit(ahead) && !pit(p.x);
                let b = button::RIGHT | if jump && frame % 2 == 0 { button::A } else { 0 };
                p.update(w, &Input::new(b, prev));
                prev = b;
                assert!(p.last_landing != Landing::Fatal, "fell down a pit at {:.0} (from {sx:.0})", p.x);
                if p.x > to {
                    break;
                }
            }
            assert!(p.x > to, "from {sx:.0} got only to {:.0}", p.x);
        }
    }

    #[test]
    fn every_section_is_in_a_stage() {
        for (name, _) in files::SECTIONS {
            assert!(files::STAGES.iter().any(|(_, stage)| stage.lines().any(|l| l.trim() == *name)), "sections/{name}.txt is in no stage");
        }
    }

    #[test]
    fn the_floor_runs_to_past_the_goal_broken_only_by_pits() {
        for (w, _) in stages() {
            let floor: Vec<_> = w.solids.iter().filter(|s| s.y == FLOOR_Y).collect();
            assert_eq!((floor[0].x, floor[0].y), (0.0, FLOOR_Y));
            assert!(floor.last().unwrap().right() >= w.width && w.width > w.goal_x);
            let last = w.solids.iter().filter(|s| s.y < FLOOR_Y).map(|s| s.right()).fold(0.0, f32::max);
            assert!(last < w.goal_x - 100.0 && last > w.goal_x - 400.0, "last obstacle ends {} before the goal", w.goal_x - last);
        }
    }

    #[test]
    fn every_stage_can_be_run_to_the_goal_without_a_fall_and_together_they_use_every_skill() {
        let mut moves = MoveCounts::default();
        for (stage, (w, _)) in stages().enumerate() {
            let frames = run_to_the_goal(&w, &mut moves);
            println!("stage {} goal in {frames} frames", stage + 1);
        }
        println!("{moves:?}");
        assert!(moves.every_skill_used(), "{moves:?}");
    }

    fn run_to_the_goal(w: &World, moves: &mut MoveCounts) -> usize {
        let pipes_before = moves.pipes_caught;
        let mut p = Player::new(w, Mode::Hard);
        let mut bot = Bot::new();
        let mut last_x = p.x;
        let mut stuck = 0;
        let mut was = p.state;
        for frame in 0..60 * 60 * 15 {
            let b = bot.buttons(&p, w);
            p.update(w, &Input::new(b, bot.prev));
            bot.prev = b;
            if std::env::var("BOT_TRACE").is_ok_and(|v| (p.x - v.parse::<f32>().unwrap()).abs() < 80.0) {
                println!("{frame} b={b:04x} x={:.1} y={:.1} vx={:.2} vy={:.2} {:?}", p.x, p.y, p.vx, p.vy, p.state);
            }
            match p.state {
                State::LowerToHang(0) => moves.lowered += 1,
                State::Swing if was != State::Swing => moves.pipes_caught += 1,
                State::Air if p.kick_timer > 0 && matches!(was, State::WallSlide(_)) => moves.wall_kicks += 1,
                State::Climb(0) => moves.climbs += 1,
                State::Roll(0) | State::Absorb(0) => moves.breakfalls += 1,
                State::HardLand(0) => moves.hard_landings += 1,
                _ => {}
            }
            was = p.state;
            assert!(p.last_landing != Landing::Fatal, "fell to death at {}, {} (frame {frame})", p.x, p.y);
            if p.x >= w.goal_x {
                assert_eq!((moves.pipes_caught - pipes_before) as usize, w.pipes.len());
                let throws = p.moves.iter().filter(|&&m| m == Move::Throw).count();
                let rows = if w.pipes.is_empty() { 0 } else { 1 + w.pipes.windows(2).filter(|b| b[1].x - b[0].x > 200.0).count() };
                assert_eq!(throws, rows, "throws counted");
                return frame;
            }
            if p.x > last_x + 1.0 {
                last_x = p.x;
                stuck = 0;
            } else {
                stuck += 1;
                assert!(stuck < 60 * 20, "stuck at {}, {} {:?}", p.x, p.y, p.state);
            }
        }
        panic!("never got to the goal: at {}, {}", p.x, p.y);
    }

    #[test]
    #[allow(clippy::needless_range_loop)]
    fn letting_go_of_a_pipe_at_any_time_is_never_fatal_and_only_the_pipes_cross() {
        let w = first_stage_with(|w| !w.pipes.is_empty());
        let first = w.pipes[0];
        let far = *w.solids.iter().find(|s| s.x > w.pipes[1].x && s.y < FLOOR_Y).unwrap();
        let mut over = [0; 2];
        for pipe in 0..2 {
            for release in 1..=70 {
                let mut p = Player::new(&w, Mode::Hard);
                (p.x, p.y) = (first.x - 250.0, FLOOR_Y - 72.0);
                let mut bot = Bot::new();
                let (mut caught, swung, mut was) = (0, std::cell::Cell::new(0), p.state);
                let let_go = drive(
                    &mut p,
                    &w,
                    &mut bot,
                    2000,
                    |p, b| {
                        if p.state == State::Swing && was != State::Swing {
                            caught += 1;
                        }
                        was = p.state;
                        if p.state != State::Swing || caught != pipe + 1 {
                            return b;
                        }
                        swung.set(swung.get() + 1);
                        if swung.get() == release {
                            button::A
                        } else if p.swing_w >= 0.0 {
                            button::RIGHT
                        } else {
                            button::LEFT
                        }
                    },
                    |p| swung.get() >= release && p.state != State::Swing,
                );
                assert!(let_go);
                let on = drive(&mut p, &w, &mut bot, 900, |_, b| b, |p| p.y == far.y && p.state == State::Ground);
                if on {
                    over[pipe] += 1;
                } else {
                    assert!(p.y > far.y, "pipe {pipe} let go after {release}: at {}, {} {:?}", p.x, p.y, p.state);
                }
            }
        }
        println!("over the far roof, of 70 releases: {over:?}");
    }

    #[test]
    fn the_far_roof_past_the_pipes_cannot_be_climbed_from_below() {
        let w = first_stage_with(|w| !w.pipes.is_empty());
        let far = *w.solids.iter().find(|s| s.x > w.pipes[1].x && s.y < FLOOR_Y).unwrap();
        for start in [40.0, 80.0, 160.0, 300.0] {
            for at in 0..40 {
                let mut p = Player::new(&w, Mode::Hard);
                (p.x, p.y) = (far.x - start, FLOOR_Y - 24.0);
                let mut prev = 0;
                for _ in 0..400 {
                    let near = far.x - HALF_W - p.x <= at as f32;
                    let b = match p.state {
                        State::Hang => button::UP,
                        State::Ground if near => button::RIGHT | button::A,
                        _ => button::RIGHT,
                    };
                    p.update(&w, &Input::new(b, prev));
                    prev = b;
                    assert!(p.y > far.y, "climbed up from {start} back, jumping {at} out");
                }
            }
        }
    }

    #[test]
    fn after_missing_the_pipes_the_roof_before_them_can_be_climbed_back_onto() {
        let w = first_stage_with(|w| !w.pipes.is_empty());
        let first = w.pipes[0];
        let roof = *w.solids.iter().find(|s| s.h == 72.0 && s.right() < first.x && s.right() > first.x - 200.0).unwrap();
        let mut p = Player::new(&w, Mode::Hard);
        (p.x, p.y, p.facing) = (roof.right() + 60.0, FLOOR_Y - 24.0, -1.0);
        let mut prev = 0;
        for f in 0..400 {
            let b = match p.state {
                State::Hang => button::UP,
                State::Ground if p.x - HALF_W - roof.right() < 2.0 && f % 2 == 0 => button::LEFT | button::A,
                _ => button::LEFT,
            };
            p.update(&w, &Input::new(b, prev));
            prev = b;
            if p.state == State::Ground && p.y == roof.y {
                return;
            }
        }
        panic!("never got back up: at {}, {} {:?}", p.x, p.y, p.state);
    }

    #[test]
    fn both_ways_through_a_split_are_open_and_above_is_faster() {
        let mut seen = 0;
        for (w, _) in stages() {
            for sp in splits(&w) {
                let (above, below) = (through_split(&w, sp, false), through_split(&w, sp, true));
                let run_up_frames = (ABOVE_RUN_UP / MAX_RUN).ceil() as usize;
                assert!(above + ABOVE_MIN_LEAD_FRAMES < below + run_up_frames, "above {above} frames, below {below}");
                println!("split at {}: above {above}, below {below} frames", sp.0);
                seen += 1;
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn missing_a_kick_up_the_shaft_is_never_fatal() {
        let is_pillar = |s: &&Rect| s.bottom() < FLOOR_Y && s.h > 100.0;
        let w = first_stage_with(|w| w.solids.iter().any(|s| is_pillar(&s)));
        let pillar = *w.solids.iter().find(is_pillar).unwrap();
        let tower = w.solids.iter().find(|s| s.x == pillar.x + 80.0).unwrap();
        for skip in 1..10 {
            let mut p = Player::new(&w, Mode::Hard);
            (p.x, p.y) = (pillar.x - 60.0, FLOOR_Y);
            let mut bot = Bot::new();
            let (mut clings, mut was) = (0, p.state);
            let up = drive(
                &mut p,
                &w,
                &mut bot,
                3000,
                |p, b| {
                    let on_wall = matches!(p.state, State::WallSlide(_));
                    if on_wall && !matches!(was, State::WallSlide(_)) {
                        clings += 1;
                    }
                    was = p.state;
                    if on_wall && clings == skip { 0 } else { b }
                },
                |p| p.y == tower.y && p.state == State::Ground,
            );
            assert!(up, "missed kick {skip}: stuck at {}, {} {:?}", p.x, p.y, p.state);
        }
    }
}
