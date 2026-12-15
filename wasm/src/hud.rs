use crate::course::STAGES;
use crate::game::Record;
use crate::render::{PLAYER_PAL, Rgb, SCREEN_H, SCREEN_W, Screen, to_snes15};

pub const SNES_NTSC_FPS: f32 = 60.0988;
pub const PX_PER_M: f32 = 24.0;

const LABEL: Rgb = to_snes15(132, 160, 232);
const VALUE: Rgb = to_snes15(244, 240, 224);
const BORDER: Rgb = to_snes15(8, 8, 24);
const TITLE: Rgb = to_snes15(236, 92, 84);
const GO: Rgb = to_snes15(248, 212, 96);

const ADVANCE: i32 = 6;

const LIFE_ICON: [[u8; 9]; 8] = [
    [0, 0, 1, 1, 1, 1, 1, 0, 0],
    [0, 1, 9, 9, 9, 9, 8, 1, 0],
    [1, 9, 9, 8, 8, 8, 8, 7, 1],
    [1, 9, 8, 2, 2, 2, 2, 7, 1],
    [1, 9, 8, 3, 3, 4, 3, 7, 1],
    [1, 8, 7, 3, 3, 3, 7, 7, 1],
    [0, 1, 7, 7, 7, 7, 7, 1, 0],
    [0, 0, 1, 1, 1, 1, 1, 0, 0],
];

const GOAL_POST: Rgb = to_snes15(200, 204, 220);
const GOAL_POST_SHADE: Rgb = to_snes15(110, 116, 150);
const GOAL_HEIGHT: i32 = 84;
const GOAL_HALF_WIDTH: i32 = 30;

const TOP: i32 = 6;
const PANEL_ROW_H: i32 = 12;
const PANEL_PAD: i32 = 8;

pub struct Hud {
    pub frames: u32,
    pub metres: u32,
    pub lives: u8,
    pub stage: usize,
    pub panel: Option<Panel>,
    pub countdown_number: Option<u32>,
    pub mode: &'static str,
    pub push_start_frame: Option<u32>,
    pub paused: bool,
    pub go: bool,
    pub flow: u32,
    pub flow_flash: bool,
    pub best_flow: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Title,
    Over(Record),
    Cleared(Record),
    AllCleared { stage_frames: [u32; STAGES] },
}

pub fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'x' => [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '>' => [0x10, 0x08, 0x04, 0x02, 0x04, 0x08, 0x10],
        'm' => [0x00, 0x00, 0x1A, 0x15, 0x15, 0x15, 0x15],
        '\'' => [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
        '"' => [0x0A, 0x0A, 0x14, 0x00, 0x00, 0x00, 0x00],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        '-' => [0x00, 0x00, 0x00, 0x0E, 0x00, 0x00, 0x00],
        _ => [0; 7],
    }
}

pub fn goal_behind_runner(screen: &mut Screen, line_x: i32, ground: i32) {
    const CHECK: [Rgb; 2] = [to_snes15(240, 240, 248), to_snes15(20, 22, 40)];
    let (top, half) = (ground - GOAL_HEIGHT, GOAL_HALF_WIDTH);
    goal_post(screen, line_x - half, ground);
    let (bx, bw, by) = (line_x - half + 2, half * 2 - 4, top + 2);
    screen.rect(bx, by, bw, 18, CHECK[1]);
    for i in 0..bw / 3 {
        for row in [0, 15] {
            screen.rect(bx + i * 3, by + row, 3, 3, CHECK[((i + row / 15) % 2) as usize]);
        }
    }
    text_centred(screen, line_x, by + 5, "GOAL", GO);
    for i in 0..4 {
        screen.rect(line_x - 1, ground - 1 + i, 3, 1, CHECK[(i % 2) as usize]);
    }
}

pub fn goal_before_runner(screen: &mut Screen, line_x: i32, ground: i32) {
    goal_post(screen, line_x + GOAL_HALF_WIDTH, ground);
}

pub fn draw(screen: &mut Screen, hud: &Hud) {
    let mid = SCREEN_W as i32 / 2;
    let stage_name = |n: usize| format!("STAGE {n}");
    let stage_record = |r: Record| vec![(stage_name(hud.stage), LABEL), (format!("{}m {}", r.metres.min(99999), format_time(r.frames)), VALUE)];
    let timed = |label: &str, frames: u32| format!("{label:<9}{}", format_time(frames));
    let shown = match hud.panel {
        Some(Panel::Title) => return title(screen, hud),
        Some(Panel::Over(r)) => Some(("GAME OVER", TITLE, stage_record(r))),
        Some(Panel::Cleared(r)) => Some(("STAGE CLEAR", GO, stage_record(r))),
        Some(Panel::AllCleared { stage_frames }) => {
            let mut body: Vec<_> = stage_frames.iter().enumerate().map(|(i, &f)| (timed(&stage_name(i + 1), f), VALUE)).collect();
            body.push((timed("TOTAL", stage_frames.iter().sum()), GO));
            Some(("ALL CLEAR", GO, body))
        }
        None => None,
    };
    let time = format_time(hud.frames);
    text(screen, 8, TOP, "TIME", LABEL);
    text(screen, 8 + 5 * ADVANCE, TOP, &time, VALUE);

    let dist = format!("{}m", hud.metres.min(99999));
    let dist_right = 174;
    text(screen, 110, TOP, "DIST", LABEL);
    text(screen, dist_right - text_width(&dist), TOP, &dist, VALUE);

    for i in 0..hud.lives as i32 {
        life_icon(screen, SCREEN_W as i32 - 8 - 9 - i * 11, TOP - 1);
    }

    if hud.flow >= 2 {
        let n = format!("x{}", hud.flow);
        text(screen, 8, TOP + 11, "FLOW", GO);
        text(screen, 8 + 5 * ADVANCE, TOP + 11, &n, if hud.flow_flash { VALUE } else { GO });
    }

    if let Some((head, colour, body)) = shown {
        let blank = (String::new(), LABEL);
        let rows: Vec<_> = [(head.to_string(), colour), blank.clone()]
            .into_iter()
            .chain(body)
            .chain([blank, (format!("MAX FLOW x{}", hud.best_flow), GO), (format!("{} MODE", hud.mode), LABEL)])
            .collect();
        panel(screen, &rows, hud.push_start_frame);
    }

    if hud.paused {
        framed_box(screen, mid - 40, 96, 80, 24);
        text_centred(screen, mid, 104, "PAUSE", VALUE);
        return;
    }
    if let Some(n) = hud.countdown_number {
        text_centred(screen, mid, 58, &stage_name(hud.stage), LABEL);
        big_text(screen, mid, 76, &n.to_string(), VALUE, 4);
    } else if hud.go {
        big_text(screen, mid, 80, "GO!", GO, 3);
    }
}

pub fn text_width(s: &str) -> i32 {
    s.chars().count() as i32 * ADVANCE - 1
}

pub fn text(screen: &mut Screen, x: i32, y: i32, s: &str, c: Rgb) {
    bordered_text(screen, x, y, s, c, 1, 1);
}

pub fn format_time(frames: u32) -> String {
    let cs = ((frames as f32 * 100.0 / SNES_NTSC_FPS) as u32).min(9 * 6000 + 5999);
    format!("{}'{:02}\"{:02}", cs / 6000, cs / 100 % 60, cs % 100)
}

fn title(screen: &mut Screen, hud: &Hud) {
    let mid = SCREEN_W as i32 / 2;
    big_text(screen, mid, 44, "MIDNIGHT", VALUE, 3);
    big_text(screen, mid, 74, "RUN", GO, 3);
    for (i, name) in crate::game::Mode::TITLE_MENU.map(|m| m.name()).into_iter().enumerate() {
        let y = 116 + i as i32 * 14;
        let x = mid - 20;
        let on = name == hud.mode;
        if on {
            text(screen, x - 12, y, ">", GO);
        }
        text(screen, x, y, name, if on { GO } else { LABEL });
    }
    push_start(screen, 160, hud.push_start_frame);
}

fn text_centred(screen: &mut Screen, cx: i32, y: i32, s: &str, c: Rgb) {
    text(screen, cx - text_width(s) / 2, y, s, c);
}

fn big_text(screen: &mut Screen, cx: i32, y: i32, s: &str, c: Rgb, k: i32) {
    bordered_text(screen, cx - text_width(s) * k / 2, y, s, c, k, 2);
}

fn bordered_text(screen: &mut Screen, x: i32, y: i32, s: &str, c: Rgb, k: i32, edge: i32) {
    for pass in 0..2 {
        for (i, ch) in s.chars().enumerate() {
            let gx = x + i as i32 * ADVANCE * k;
            for (row, bits) in glyph(ch).iter().enumerate() {
                for col in 0..5 {
                    if bits & (0x10 >> col) == 0 {
                        continue;
                    }
                    let (px, py) = (gx + col * k, y + row as i32 * k);
                    if pass == 0 {
                        screen.rect(px - edge, py - edge, k + edge * 2, k + edge * 2, BORDER);
                    } else {
                        screen.rect(px, py, k, k, c);
                    }
                }
            }
        }
    }
}

fn life_icon(screen: &mut Screen, x: i32, y: i32) {
    for (row, line) in LIFE_ICON.iter().enumerate() {
        for (col, &c) in line.iter().enumerate() {
            if c != 0 {
                screen.put(x + col as i32, y + row as i32, PLAYER_PAL[c as usize]);
            }
        }
    }
}

fn panel(screen: &mut Screen, rows: &[(String, Rgb)], push_start_frame: Option<u32>) {
    let h = rows.len() as i32 * PANEL_ROW_H + 2 * PANEL_PAD;
    let top = (SCREEN_H as i32 - h) / 2;
    framed_box(screen, 64, top, SCREEN_W as i32 - 128, h);
    for (i, (s, c)) in rows.iter().enumerate() {
        text_centred(screen, SCREEN_W as i32 / 2, top + PANEL_PAD + 2 + i as i32 * PANEL_ROW_H, s, *c);
    }
    push_start(screen, top + h + PANEL_PAD, push_start_frame);
}

fn push_start(screen: &mut Screen, y: i32, frame: Option<u32>) {
    if frame.is_some_and(|f| f % 60 < 40) {
        text_centred(screen, SCREEN_W as i32 / 2, y, "PUSH START", VALUE);
    }
}

fn framed_box(screen: &mut Screen, x: i32, y: i32, w: i32, h: i32) {
    screen.darken_to_third(x, y, w, h);
    screen.rect(x, y, w, 1, LABEL);
    screen.rect(x, y + h - 1, w, 1, LABEL);
}

fn goal_post(screen: &mut Screen, x: i32, ground: i32) {
    let top = ground - GOAL_HEIGHT;
    screen.rect(x - 2, top, 4, ground - top, GOAL_POST);
    screen.rect(x + 1, top, 1, ground - top, GOAL_POST_SHADE);
    screen.rect(x - 3, top - 2, 6, 2, GOAL_POST_SHADE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_reads_minutes_seconds_and_hundredths() {
        assert_eq!(format_time(0), "0'00\"00");
        assert_eq!(format_time(3697), "1'01\"51");
        assert_eq!(format_time(u32::MAX / 200), "9'59\"99");
    }
}
