use std::cell::Cell;
use std::rc::Rc;

use midnight_core::anim::{AnimId, Bank};
use midnight_core::figure::pick_frame;
use midnight_core::game::{self, Mode};
use midnight_core::hud;
use midnight_core::input::{Input, button};
use midnight_core::player::{self, Player, State};
use midnight_core::render::{AURA, Depth, PLAYER_PAL, Placed, Rgb, SCREEN_H, SCREEN_W, SKY, SPEED_LINE, Screen};
use midnight_core::world::{FLOOR_Y, LeftRight, Pipe, Rect, World};

#[path = "common/gif.rs"]
mod gif;
#[path = "common/png.rs"]
mod png;

const GAME_FPS: f32 = 60.0;
const GIF_TICKS_PER_S: f32 = 100.0;

#[derive(Clone, Copy)]
struct Shot {
    id: AnimId,
    i: usize,
    anchor_x: f32,
    anchor_y: f32,
    flip: bool,
    state: State,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    landing: player::Landing,
    aura_strength: f32,
    speed_line_density: f32,
}

type Script = Box<dyn FnMut(&Player, u32) -> u16>;
type Enough = Box<dyn Fn(&Player, usize) -> bool>;

struct Scene {
    name: &'static str,
    about: &'static str,
    world: World,
    start: (f32, f32),
    input: Script,
    starts_when: Box<dyn Fn(&Player) -> bool>,
    frames_before_start: usize,
    stops_when: Enough,
    frames_after_stop: usize,
}

struct Stage<'a> {
    bank: &'a Bank,
    world: &'a World,
    cx: i32,
    cy: i32,
}

struct Area {
    w: usize,
    h: usize,
    x: usize,
    y: usize,
}

struct Opts {
    every: usize,
    from: usize,
    to: usize,
    scale: usize,
    cols: usize,
    fx: bool,
    grid: bool,
    gif: bool,
    slow: u32,
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut o = Opts { every: 1, from: 0, to: usize::MAX, scale: 2, cols: 0, fx: false, grid: true, gif: false, slow: 1 };
    let mut anim: Option<String> = None;
    let mut names = Vec::new();
    let mut i = 0;
    let num = |a: &[String], i: usize| a.get(i).and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
    while i < args.len() {
        match args[i].as_str() {
            "--every" => (o.every, i) = (num(&args, i + 1).max(1), i + 1),
            "--from" => (o.from, i) = (num(&args, i + 1), i + 1),
            "--to" => (o.to, i) = (num(&args, i + 1), i + 1),
            "--frames" => {
                let r = args.get(i + 1).cloned().unwrap_or_default();
                let (a, b) = r.split_once('-').unwrap_or((&r, &r));
                (o.from, o.to) = (a.parse().unwrap_or(0), b.parse().unwrap_or(usize::MAX));
                i += 1;
            }
            "--scale" => (o.scale, i) = (num(&args, i + 1).max(1), i + 1),
            "--cols" => (o.cols, i) = (num(&args, i + 1), i + 1),
            "--slow" => (o.slow, i) = (num(&args, i + 1).max(1) as u32, i + 1),
            "--fx" => o.fx = true,
            "--no-grid" => o.grid = false,
            "--gif" => o.gif = true,
            "--anim" => {
                anim = args.get(i + 1).cloned();
                i += 1;
            }
            "--list" => {
                for s in scenes() {
                    println!("{:10} {}", s.name, s.about);
                }
                println!("\n--anim: {}", AnimId::ALL.iter().map(|a| a.name().replace(' ', "-")).collect::<Vec<_>>().join(", "));
                return;
            }
            _ => names.push(std::mem::take(&mut args[i])),
        }
        i += 1;
    }
    let bank = Bank::from_sprite_sheet();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/motion");
    std::fs::create_dir_all(dir).unwrap();

    let jobs: Vec<(String, World, Vec<Shot>)> = if let Some(a) = anim {
        let Some(&id) = AnimId::ALL.iter().find(|id| id.name().replace(' ', "-") == a) else {
            eprintln!("no animation {a}; --list lists them");
            std::process::exit(1);
        };
        let mut w = World::flat(400.0);
        if id.anchored_at_ledge() {
            w.solids.push(Rect::new(64.0, 104.0, 80.0, FLOOR_Y - 104.0));
        }
        let shots = anim_shots(&bank, id, o.from, o.to);
        (o.from, o.to) = (0, usize::MAX);
        vec![(format!("anim-{a}"), w, shots)]
    } else {
        if names.is_empty() {
            eprintln!("which scene? --list lists them");
            std::process::exit(1);
        }
        let mut all = scenes();
        names
            .iter()
            .map(|n| {
                let Some(s) = all.iter_mut().find(|s| s.name == n) else {
                    eprintln!("no scene {n}; --list lists them");
                    std::process::exit(1);
                };
                let shots = capture(s, o.fx);
                (n.clone(), std::mem::replace(&mut s.world, World::flat(0.0)), shots)
            })
            .collect()
    };

    for (name, world, shots) in jobs {
        let picked: Vec<(usize, Shot)> =
            shots.into_iter().enumerate().filter(|(n, _)| *n >= o.from && *n <= o.to && (n - o.from).is_multiple_of(o.every)).collect();
        println!("{name}: {} frames", picked.len());
        for (n, s) in &picked {
            println!(
                "  {n:3}  {:<14} {:>10} {:<2}  x {:6.1} y {:6.1}  vx {:5.2} vy {:5.2}  last landing {:?}",
                format!("{:?}", s.state),
                s.id.name(),
                s.i,
                s.x,
                s.y,
                s.vx,
                s.vy,
                s.landing
            );
        }
        let only: Vec<Shot> = picked.iter().map(|(_, s)| *s).collect();
        let (x0, y0, x1, y1) = bounds(&bank, &only);
        let (cw, ch) = (((x1 - x0) as usize).min(SCREEN_W), ((y1 - y0) as usize).min(SCREEN_H - 12));
        let fixed = (x1 - x0) as usize <= SCREEN_W;
        let cam = |s: &Shot| -> (i32, i32) {
            let cy = if (y1 - y0) as usize <= SCREEN_H - 12 { y0 } else { s.anchor_y as i32 - ch as i32 + 24 };
            if fixed { (x0, cy) } else { (s.anchor_x as i32 - cw as i32 / 2, cy) }
        };
        let mut screen = Screen::new();

        let cols = if o.cols > 0 { o.cols } else { (2400 / (cw * o.scale + 4)).clamp(1, 16) }.min(picked.len().max(1));
        let rows = picked.len().div_ceil(cols);
        let info = |s: &Shot| format!("{} {}", s.id.name().to_uppercase().replace(' ', ""), s.i);
        let wide = picked.iter().all(|(n, s)| hud::text_width(&n.to_string()) + hud::text_width(&info(s)) + 8 <= cw as i32);
        let (gap, label) = (4usize, if wide { 11usize } else { 20 });
        let (cell_w, cell_h) = (cw * o.scale + gap, (ch + label) * o.scale + gap);
        let (iw, ih) = (cols * cell_w + gap, rows * cell_h + gap);
        let mut img = vec![30u8; iw * ih * 3];
        for (k, (n, s)) in picked.iter().enumerate() {
            let (cx, cy) = cam(s);
            draw_stage(&mut screen, &world, cx, cy);
            if o.grid {
                grid(&mut screen, s.anchor_x.round() as i32 - cx, s.anchor_y.round() as i32 - cy, cw as i32, ch as i32);
            }
            draw_shot(&mut screen, &Stage { bank: &bank, world: &world, cx, cy }, s, 0.0, *n as i32);
            screen.rect(0, ch as i32, cw as i32, label as i32, [8, 10, 24]);
            hud::text(&mut screen, 2, ch as i32 + 2, &n.to_string(), [255, 255, 255]);
            let info = info(s);
            let (ix, iy) = if wide { (cw as i32 - hud::text_width(&info) - 2, ch as i32 + 2) } else { (2, ch as i32 + 11) };
            hud::text(&mut screen, ix, iy, &info, [150, 160, 200]);
            blit(&mut img, iw, &screen, Area { w: cw, h: ch + label, x: gap + (k % cols) * cell_w, y: gap + (k / cols) * cell_h }, o.scale);
        }
        let path = format!("{dir}/{name}.png");
        std::fs::write(&path, png::png(iw, ih, &img)).unwrap();
        println!("{path}");

        if fixed {
            let s0 = &picked[0].1;
            let (cx, cy) = cam(s0);
            draw_stage(&mut screen, &world, cx, cy);
            let step = picked.len().div_ceil(12).max(1);
            let strobe: Vec<&(usize, Shot)> = picked.iter().step_by(step).collect();
            let m = strobe.len();
            for (k, (n, s)) in strobe.iter().enumerate() {
                let fade = if m > 1 { 0.6 * (1.0 - k as f32 / (m - 1) as f32) } else { 0.0 };
                draw_shot(&mut screen, &Stage { bank: &bank, world: &world, cx, cy }, s, fade, *n as i32);
                let _ = n;
            }
            for (n, s) in &strobe {
                let f = bank.frame(s.id, s.i);
                let head = s.anchor_y.round() as i32 + f.drawn_y.start as i32 - f.anchor.1 - cy - 10;
                tag(&mut screen, s.anchor_x.round() as i32 - cx - 3, head.max(0), *n, [255, 255, 255]);
            }
            let mut img = vec![0u8; cw * o.scale * ch * o.scale * 3];
            blit(&mut img, cw * o.scale, &screen, Area { w: cw, h: ch, x: 0, y: 0 }, o.scale);
            let path = format!("{dir}/{name}-strobe.png");
            std::fs::write(&path, png::png(cw * o.scale, ch * o.scale, &img)).unwrap();
            println!("{path} (every {step})");
        }

        if o.gif {
            let mut frames = Vec::new();
            let mut t_cs = 0.0f32;
            for (n, s) in &picked {
                let (cx, cy) = cam(s);
                draw_stage(&mut screen, &world, cx, cy);
                draw_shot(&mut screen, &Stage { bank: &bank, world: &world, cx, cy }, s, 0.0, *n as i32);
                tag(&mut screen, 1, 1, *n, [255, 255, 255]);
                let mut f = vec![0u8; cw * o.scale * ch * o.scale * 3];
                blit(&mut f, cw * o.scale, &screen, Area { w: cw, h: ch, x: 0, y: 0 }, o.scale);
                let next = t_cs + GIF_TICKS_PER_S / GAME_FPS * (o.every as u32 * o.slow) as f32;
                frames.push((f, (next.round() - t_cs.round()) as u16));
                t_cs = next;
            }
            let path = format!("{dir}/{name}.gif");
            std::fs::write(&path, gif::gif(cw * o.scale, ch * o.scale, &frames)).unwrap();
            println!("{path}");
        }
    }
}

fn scenes() -> Vec<Scene> {
    let top = |h: f32| FLOOR_Y - h;
    let mut s = Vec::new();

    s.push(Scene {
        name: "run",
        about: "two strides at full speed",
        world: stage(vec![]),
        start: (48.0, FLOOR_Y),
        input: Box::new(|_, _| button::RIGHT),
        starts_when: Box::new(|p| p.vx >= player::MAX_RUN - 0.001),
        frames_before_start: 0,
        stops_when: Box::new(|_, n| n >= 22),
        frames_after_stop: 0,
    });
    s.push(Scene {
        name: "skid",
        about: "turning round from full speed",
        world: stage(vec![]),
        start: (48.0, FLOOR_Y),
        input: Box::new(|p, _| if p.vx >= player::MAX_RUN - 0.001 || p.facing < 0.0 || p.state == State::Skid { button::LEFT } else { button::RIGHT }),
        starts_when: Box::new(|p| p.state == State::Skid),
        frames_before_start: 4,
        stops_when: Box::new(|p, _| p.facing < 0.0 && p.vx < -1.0),
        frames_after_stop: 6,
    });
    s.push(Scene {
        name: "jump",
        about: "a standing jump",
        world: stage(vec![]),
        start: (100.0, FLOOR_Y),
        input: Box::new(|_, t| if t == 10 { button::A } else { 0 }),
        starts_when: Box::new(|p| p.state == State::Air),
        frames_before_start: 2,
        stops_when: Box::new(|p, n| n > 2 && landed(p)),
        frames_after_stop: 6,
    });
    s.push(Scene {
        name: "leap",
        about: "a running jump at full speed",
        world: stage(vec![]),
        start: (48.0, FLOOR_Y),
        input: Box::new(|p, _| button::RIGHT | if p.vx >= player::MAX_RUN - 0.001 && p.state == State::Ground { button::A } else { 0 }),
        starts_when: Box::new(|p| p.state == State::Air),
        frames_before_start: 2,
        stops_when: Box::new(|p, n| n > 2 && p.state == State::Ground),
        frames_after_stop: 6,
    });
    s.push(Scene {
        name: "vault",
        about: "a vault over a 40 high block at full speed",
        world: stage(vec![wall(600.0, 40.0, 40.0)]),
        start: (48.0, FLOOR_Y),
        input: Box::new(|p, _| {
            button::RIGHT | if p.state == State::Ground && (0.0..=20.0).contains(&(600.0 - (p.x + player::HALF_W))) { button::A } else { 0 }
        }),
        starts_when: Box::new(|p| matches!(p.state, State::Vault(_))),
        frames_before_start: 6,
        stops_when: Box::new(|p, _| p.x > 690.0 && p.state == State::Ground),
        frames_after_stop: 4,
    });
    s.push(Scene {
        name: "climb",
        about: "a standing jump to a 64 high ledge and the climb up",
        world: stage(vec![wall(200.0, 64.0, 120.0)]),
        start: (150.0, FLOOR_Y),
        input: Box::new(|p, t| match p.state {
            State::Hang | State::Climb(_) => button::UP,
            _ if t == 30 => button::A | button::RIGHT,
            _ if t < 30 => button::RIGHT,
            _ => 0,
        }),
        starts_when: Box::new(|p| p.state == State::Air),
        frames_before_start: 2,
        stops_when: Box::new(|p, n| n > 2 && p.state == State::Ground),
        frames_after_stop: 10,
    });
    let fast = |pop: bool| -> Script {
        Box::new(move |p, _| match p.state {
            State::Hang => button::UP,
            State::Climb(t) if pop && t >= player::CLIMB_POP_FROM_FRAME => button::A,
            State::Climb(_) => 0,
            State::Ground if p.y < FLOOR_Y => 0,
            State::Ground if 500.0 - (p.x + player::HALF_W) <= 96.0 && p.vx > 2.9 => button::RIGHT | button::A,
            _ => button::RIGHT,
        })
    };
    s.push(Scene {
        name: "fastclimb",
        about: "a 64 high ledge caught at a run: the fast climb",
        world: stage(vec![wall(500.0, 64.0, 200.0)]),
        start: (48.0, FLOOR_Y),
        input: fast(false),
        starts_when: Box::new(|p| p.state == State::Air),
        frames_before_start: 2,
        stops_when: Box::new(|p, n| n > 2 && p.state == State::Ground),
        frames_after_stop: 10,
    });
    s.push(Scene {
        name: "pop",
        about: "the fast climb popped over the top with A",
        world: stage(vec![wall(500.0, 64.0, 200.0)]),
        start: (48.0, FLOOR_Y),
        input: fast(true),
        starts_when: Box::new(|p| p.state == State::Air),
        frames_before_start: 2,
        stops_when: Box::new(|p, n| n > 2 && p.state == State::Ground),
        frames_after_stop: 10,
    });
    s.push(Scene {
        name: "reach",
        about: "Up against a 32 high block: hands on it, up it",
        world: stage(vec![wall(200.0, 32.0, 120.0)]),
        start: (150.0, FLOOR_Y),
        input: Box::new(|p, t| match p.state {
            State::Hang | State::Climb(_) => button::UP,
            _ if p.x + player::HALF_W < 199.5 && t < 60 => button::RIGHT,
            _ if t % 2 == 0 => button::UP,
            _ => 0,
        }),
        starts_when: Box::new(|p| p.state == State::Hang),
        frames_before_start: 4,
        stops_when: Box::new(|p, n| n > 2 && p.state == State::Ground),
        frames_after_stop: 10,
    });
    {
        let hung = Rc::new(Cell::new(0u32));
        let h = hung.clone();
        let w = stage(vec![wall(100.0, 136.0, 160.0)]);
        let mut brace = brace_at(8.0);
        s.push(Scene {
            name: "lower",
            about: "Down at the edge of a 136 high tower, hanging, letting go, a breakfall",
            world: w,
            start: (220.0, top(136.0)),
            input: Box::new(move |p, t| match p.state {
                State::Ground if p.y < FLOOR_Y && p.x < 250.0 => button::RIGHT,
                State::Ground if p.y < FLOOR_Y => {
                    if t % 2 == 0 {
                        button::DOWN
                    } else {
                        0
                    }
                }
                State::Hang => {
                    h.set(h.get() + 1);
                    if h.get() == 20 { button::DOWN } else { 0 }
                }
                _ => brace(p, t) & !button::RIGHT,
            }),
            starts_when: Box::new(|p| matches!(p.state, State::LowerToHang(_))),
            frames_before_start: 4,
            stops_when: Box::new(|p, n| n > 2 && p.y == FLOOR_Y && p.state == State::Ground),
            frames_after_stop: 8,
        });
        let _ = hung;
    }
    for (name, about, ahead) in [
        ("roll", "off an 80 high roof at full speed, B in good time: the roll", Some(8.0)),
        ("perfect", "off an 80 high roof at full speed, B at the last moment: the perfect roll", Some(2.0)),
        ("hardland", "off an 80 high roof at full speed, no B", None),
    ] {
        let w = stage(vec![wall(0.0, 80.0, 300.0)]);
        let mut brace = ahead.map(brace_at);
        s.push(Scene {
            name,
            about,
            world: w,
            start: (60.0, top(80.0)),
            input: Box::new(move |p, t| match brace.as_mut() {
                Some(b) => b(p, t),
                None => button::RIGHT,
            }),
            starts_when: Box::new(|p| p.state == State::Air),
            frames_before_start: 2,
            stops_when: Box::new(|p, n| n > 2 && p.y == FLOOR_Y && p.state == State::Ground && p.land_timer == 0),
            frames_after_stop: 8,
        });
    }
    {
        let w = stage(vec![wall(0.0, 80.0, 300.0)]);
        let mut brace = brace_at(8.0);
        s.push(Scene {
            name: "absorb",
            about: "stepping slowly off an 80 high roof, B in good time: the crouch",
            world: w,
            start: (302.0, top(80.0)),
            input: Box::new(move |p, t| if p.state == State::Ground && p.y < FLOOR_Y { button::RIGHT } else { brace(p, t) & !button::RIGHT }),
            starts_when: Box::new(|p| p.state == State::Air),
            frames_before_start: 2,
            stops_when: Box::new(|p, n| n > 2 && p.y == FLOOR_Y && p.state == State::Ground),
            frames_after_stop: 8,
        });
    }
    s.push(Scene {
        name: "collapse",
        about: "walking off a 136 high tower",
        world: stage(vec![wall(0.0, 136.0, 300.0)]),
        start: (290.0, top(136.0)),
        input: Box::new(|p, _| if p.state == State::Ground { button::RIGHT } else { 0 }),
        starts_when: Box::new(|p| p.state == State::Air),
        frames_before_start: 2,
        stops_when: Box::new(|p, _| matches!(p.state, State::Collapse(t) if t >= 40)),
        frames_after_stop: 0,
    });
    {
        let peak = Rc::new(Cell::new(0.0f32));
        let (pk, pk2) = (peak.clone(), peak.clone());
        let mut brace = brace_at(8.0);
        let mut w = stage(vec![]);
        w.pipes.push(Pipe { x: 130.0, y: FLOOR_Y - player::HANG_DEPTH - 12.0 });
        s.push(Scene {
            name: "swing",
            about: "jumping to a pipe, the swing at its biggest, and the throw",
            world: w,
            start: (130.0, FLOOR_Y),
            input: Box::new(move |p, t| {
                if p.state != State::Swing {
                    if p.state == State::Air && pk.get() >= 0.9 {
                        return brace(p, t) & !button::RIGHT;
                    }
                    return if t == 5 { button::A } else { 0 };
                }
                pk.set(pk.get().max(p.swing_a));
                if pk.get() >= 0.9 && p.swing_w > 0.0 && p.swing_a >= 0.4 {
                    button::A
                } else if p.swing_w >= 0.0 {
                    button::RIGHT
                } else {
                    button::LEFT
                }
            }),
            starts_when: Box::new(move |p| p.state == State::Air && pk2.get() >= 0.9),
            frames_before_start: 60,
            stops_when: Box::new(|p, n| n > 2 && p.state == State::Ground),
            frames_after_stop: 8,
        });
    }
    {
        let kicks = Rc::new(Cell::new(0u32));
        let k = kicks.clone();
        s.push(Scene {
            name: "wallkick",
            about: "kicking up between two walls 48 apart",
            world: stage(vec![wall(52.0, 160.0, 100.0), wall(200.0, 160.0, 100.0)]),
            start: (194.0 - player::HALF_W + 6.0, FLOOR_Y),
            input: Box::new(move |p, t| match p.state {
                State::Ground if p.y >= FLOOR_Y => {
                    if t == 10 {
                        button::A | button::RIGHT
                    } else {
                        button::RIGHT
                    }
                }
                State::WallSlide(n) if n >= 2 && k.get() < 3 => {
                    if n % 2 == 0 {
                        k.set(k.get() + 1);
                        (if p.wall_side > 0.0 { button::LEFT } else { button::RIGHT }) | button::A
                    } else {
                        0
                    }
                }
                State::Air if p.kick_timer > 0 => {
                    if p.vx > 0.0 {
                        button::RIGHT
                    } else {
                        button::LEFT
                    }
                }
                _ => 0,
            }),
            starts_when: Box::new(|p| p.state == State::Air),
            frames_before_start: 2,
            stops_when: Box::new(move |p, n| n > 70 || (n > 10 && p.state == State::Ground)),
            frames_after_stop: 0,
        });
        let _ = kicks;
    }
    s
}

fn wall(x: f32, h: f32, w: f32) -> Rect {
    Rect::new(x, FLOOR_Y - h, w, h)
}

fn stage(solids: Vec<Rect>) -> World {
    let mut w = World::flat(3000.0);
    w.solids.extend(solids);
    w
}

fn landed(p: &Player) -> bool {
    p.state == State::Ground && p.land_timer == 0
}

fn brace_at(ahead: f32) -> impl FnMut(&Player, u32) -> u16 {
    let mut done = false;
    move |p, _| {
        let mut b = button::RIGHT;
        if p.state == State::Air && p.vy > 0.0 && !done && FLOOR_Y - p.y <= p.vy * ahead {
            b |= button::B;
            done = true;
        }
        b
    }
}

fn capture(scene: &mut Scene, fx: bool) -> Vec<Shot> {
    let w = &scene.world;
    let mut p = Player::new(w, Mode::Hard);
    (p.x, p.y) = scene.start;
    let mut prev = 0u16;
    let mut kept: Vec<Shot> = Vec::new();
    let mut started: Option<usize> = None;
    let mut ending: Option<usize> = None;
    let (mut aura, mut lines) = (0u16, 0u8);
    for t in 0..20_000u32 {
        let b = (scene.input)(&p, t);
        p.update(w, &Input::new(b, prev));
        prev = b;
        if !std::mem::take(&mut p.moves).is_empty() {
            aura = game::AURA_FRAMES;
        } else {
            aura = aura.saturating_sub(1);
        }
        lines = if p.vx.abs() >= game::STREAK_SPEED { (lines + 1).min(game::STREAK_FRAMES) } else { lines.saturating_sub(1) };
        let (id, i) = pick_frame(&p);
        let (ax, ay) = if id.anchored_at_ledge() { (p.grip.x, p.grip.y) } else { (p.x, p.y) };
        kept.push(Shot {
            id,
            i,
            anchor_x: ax,
            anchor_y: ay,
            flip: p.facing < 0.0,
            state: p.state,
            x: p.x,
            y: p.y,
            vx: p.vx,
            vy: p.vy,
            landing: p.last_landing,
            aura_strength: if fx { aura as f32 / game::AURA_FRAMES as f32 } else { 0.0 },
            speed_line_density: if fx { lines as f32 / game::STREAK_FRAMES as f32 * game::STREAK_FULL_DENSITY } else { 0.0 },
        });
        match started {
            None => {
                if (scene.starts_when)(&p) {
                    started = Some(kept.len() - 1);
                } else if kept.len() > scene.frames_before_start + 1 {
                    kept.remove(0);
                }
            }
            Some(s) => {
                let n = kept.len() - 1 - s;
                if ending.is_none() && (scene.stops_when)(&p, n) {
                    ending = Some(kept.len());
                }
                if ending.is_some_and(|e| kept.len() >= e + scene.frames_after_stop) {
                    return kept;
                }
            }
        }
    }
    panic!("{}: never {}", scene.name, if started.is_some() { "ended" } else { "started" });
}

fn anim_shots(bank: &Bank, id: AnimId, from: usize, to: usize) -> Vec<Shot> {
    (from..=to.min(bank.len(id) - 1))
        .map(|i| Shot {
            id,
            i,
            anchor_x: 64.0,
            anchor_y: if id.anchored_at_ledge() { 104.0 } else { FLOOR_Y },
            flip: false,
            state: State::Ground,
            x: 64.0,
            y: FLOOR_Y,
            vx: 0.0,
            vy: 0.0,
            landing: player::Landing::None,
            aura_strength: 0.0,
            speed_line_density: 0.0,
        })
        .collect()
}

fn bounds(bank: &Bank, shots: &[Shot]) -> (i32, i32, i32, i32) {
    let mut b = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for s in shots {
        let f = bank.frame(s.id, s.i);
        let (x0, x1, y0, y1) = (f.drawn_x.start, f.drawn_x.end, f.drawn_y.start, f.drawn_y.end);
        let (ox, oy) = f.anchor;
        let (ax, ay) = (s.anchor_x.round() as i32, s.anchor_y.round() as i32);
        let (l, r) = if s.flip { (ax - (x1 as i32 - ox), ax - (x0 as i32 - ox)) } else { (ax + x0 as i32 - ox, ax + x1 as i32 - ox) };
        b.0 = b.0.min(l);
        b.2 = b.2.max(r);
        b.1 = b.1.min(ay + y0 as i32 - oy);
        b.3 = b.3.max(ay + y1 as i32 - oy);
    }
    (b.0 - 10, b.1 - 10, b.2 + 10, b.3.max(FLOOR_Y as i32) + 8)
}

fn draw_stage(s: &mut Screen, w: &World, cx: i32, cy: i32) {
    s.clear(SKY);
    for r in &w.solids {
        s.block(r.x as i32 - cx, r.y as i32 - cy, r.w as i32, r.h as i32, LeftRight::default());
    }
    for b in &w.pipes {
        s.pipe(b.x as i32 - cx, b.y as i32 - cy, Depth::BehindRunner);
    }
}

fn draw_shot(s: &mut Screen, stage: &Stage, shot: &Shot, fade: f32, tick: i32) {
    let Stage { bank, world: w, cx, cy } = *stage;
    let f = bank.frame(shot.id, shot.i);
    let (x, y) = (shot.anchor_x.round() as i32 - cx, shot.anchor_y.round() as i32 - cy);
    if shot.speed_line_density > 0.0 {
        s.speed_lines(Placed { frame: f, x, y, flip: shot.flip }, SPEED_LINE, shot.speed_line_density, tick);
    }
    if shot.aura_strength > 0.0 {
        s.aura(Placed { frame: f, x, y, flip: shot.flip }, AURA, shot.aura_strength, tick);
    }
    let mut pal = PLAYER_PAL;
    for c in pal.iter_mut().skip(1) {
        *c = mix(*c, SKY, fade);
    }
    s.sprite(Placed { frame: f, x, y, flip: shot.flip }, &pal);
    for b in &w.pipes {
        s.pipe(b.x as i32 - cx, b.y as i32 - cy, Depth::InFrontOfRunner);
    }
}

fn grid(s: &mut Screen, ax: i32, ay: i32, w: i32, h: i32) {
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x - ax, y - ay);
            let on_axis = dx == 0 || dy == 0;
            if on_axis && (dx + dy).rem_euclid(2) == 0 {
                put_blend(s, x, y, [120, 140, 210], 0.55);
            } else if (dx.rem_euclid(8) == 0 || dy.rem_euclid(8) == 0) && (dx + dy).rem_euclid(2) == 0 {
                put_blend(s, x, y, [90, 104, 170], 0.3);
            }
        }
    }
}

fn put_blend(s: &mut Screen, x: i32, y: i32, c: Rgb, a: f32) {
    if !(0..SCREEN_W as i32).contains(&x) || !(0..SCREEN_H as i32).contains(&y) {
        return;
    }
    let i = (y as usize * SCREEN_W + x as usize) * 4;
    let now = [s.rgba[i], s.rgba[i + 1], s.rgba[i + 2]];
    s.put(x, y, mix(now, c, a));
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8;
    [m(0), m(1), m(2)]
}

fn blit(img: &mut [u8], iw: usize, s: &Screen, area: Area, scale: usize) {
    let Area { w, h, x, y } = area;
    for py in 0..h * scale {
        for px in 0..w * scale {
            let i = ((py / scale) * SCREEN_W + px / scale) * 4;
            let o = ((y + py) * iw + x + px) * 3;
            img[o..o + 3].copy_from_slice(&s.rgba[i..i + 3]);
        }
    }
}

fn tag(s: &mut Screen, x: i32, y: i32, n: usize, c: Rgb) {
    let t = n.to_string();
    let w = t.len() as i32 * 6 + 1;
    s.rect(x, y, w, 9, [8, 10, 24]);
    hud::text(s, x + 1, y + 1, &t, c);
}
