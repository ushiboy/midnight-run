use midnight_core::game::{COUNT_STEP_FRAMES, Game, Mode, OVER_WAIT_FRAMES, Phase, Record};
use midnight_core::player::{Grip, HANG_DEPTH, State};
use midnight_core::render::{SCREEN_H, SCREEN_W};

#[path = "common/png.rs"]
mod png;

fn main() {
    let mut game = Game::new(None);
    game.phase = Phase::Running;
    let mut scale = 3usize;
    let mut args = std::env::args().skip(1);
    let num = |a: Option<String>| a.and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--at" => {
                game.player.x = num(args.next());
                game.player.y = num(args.next());
            }
            "--swing" => {
                let b = game.world.pipes[num(args.next()) as usize];
                let deg = num(args.next());
                let x = b.x;
                let p = &mut game.player;
                p.grip = Grip { x, y: b.y };
                p.state = State::Swing;
                p.swing_a = deg.to_radians();
                p.x = x + p.swing_a.sin() * HANG_DEPTH;
                p.y = p.grip.y + p.swing_a.cos() * HANG_DEPTH;
            }
            "--hud" => {
                game.time = num(args.next()) as u32;
                game.best_x = game.world.start_feet.0 + num(args.next()) * midnight_core::hud::PX_PER_M;
                game.lives = num(args.next()) as u8;
            }
            "--stage" => game.enter_stage(num(args.next()) as usize - 1),
            "--over" => game.phase = Phase::Over { frames: OVER_WAIT_FRAMES },
            "--count" => game.phase = Phase::Countdown { frames_left: num(args.next()) as u32 * COUNT_STEP_FRAMES },
            "--go" => game.go = 1,
            "--clear" => game.phase = Phase::Cleared { frames: OVER_WAIT_FRAMES },
            "--title" => game.phase = Phase::Title,
            "--mode" => {
                let name = args.next().unwrap_or_default().to_uppercase();
                game.mode = *Mode::TITLE_MENU.iter().find(|m| m.name() == name).expect("--mode easy, normal or hard");
            }
            "--pause" => game.paused = true,
            "--scale" => scale = num(args.next()) as usize,
            _ => {}
        }
    }
    game.record = Record { metres: game.metres(), frames: game.time };
    game.settle_camera();
    game.render();
    let rgba = game.rgba();
    let (w, h) = (SCREEN_W * scale, SCREEN_H * scale);
    let mut img = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let i = ((y / scale) * SCREEN_W + x / scale) * 4;
            img[(y * w + x) * 3..][..3].copy_from_slice(&rgba[i..i + 3]);
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/target/snapshot.png");
    std::fs::write(path, png::png(w, h, &img)).unwrap();
    println!("{path}");
}
