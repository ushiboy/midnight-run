//! The space the runner moves in: solid rectangles in world pixels (y down).

use std::ops::Range;

pub const FLOOR_Y: f32 = 208.0;

pub struct World {
    pub width: f32,
    pub height: f32,
    pub solids: Vec<Rect>,
    pub pipes: Vec<Pipe>,
    pub start_feet: (f32, f32),
    pub goal_x: f32,
}

impl World {
    pub fn flat(width: f32) -> World {
        World {
            width,
            height: 224.0,
            solids: vec![Rect::new(0.0, FLOOR_Y, width, 16.0)],
            pipes: Vec::new(),
            start_feet: (48.0, FLOOR_Y),
            goal_x: f32::INFINITY,
        }
    }

    pub fn test_room() -> World {
        let mut w = World::flat(1300.0);
        w.solids.extend([
            Rect::new(200.0, 192.0, 32.0, 16.0),
            Rect::new(232.0, 128.0, 72.0, 80.0),
            Rect::new(304.0, 72.0, 48.0, 136.0),
            Rect::new(368.0, 192.0, 32.0, 16.0),
            Rect::new(400.0, 136.0, 160.0, 72.0),
            Rect::new(880.0, 112.0, 144.0, 96.0),
            Rect::new(1080.0, 28.0, 32.0, 132.0),
            Rect::new(1160.0, 48.0, 140.0, 160.0),
        ]);
        w.pipes.extend([Pipe { x: 660.0, y: 86.0 }, Pipe { x: 798.0, y: 92.0 }]);
        w
    }

    /// A hash of the layout (FNV-1a over every coordinate) that stays the
    /// same across builds while the layout does.
    pub fn fingerprint(&self) -> u32 {
        const OFFSET_BASIS: u32 = 0x811C_9DC5;
        const PRIME: u32 = 0x0100_0193;
        let rects = self.solids.iter().flat_map(|r| [r.x, r.y, r.w, r.h]);
        let pipes = self.pipes.iter().flat_map(|p| [p.x, p.y]);
        let rest = [self.width, self.height, self.start_feet.0, self.start_feet.1, self.goal_x];
        rest.into_iter().chain(rects).chain(pipes).flat_map(|v| v.to_bits().to_le_bytes()).fold(OFFSET_BASIS, |h, b| (h ^ b as u32).wrapping_mul(PRIME))
    }

    pub fn pits(&self) -> Vec<Range<f32>> {
        let mut floor: Vec<_> = self.solids.iter().filter(|s| s.y == FLOOR_Y).collect();
        floor.sort_by(|a, b| a.x.total_cmp(&b.x));
        floor.windows(2).filter(|f| f[1].x > f[0].right()).map(|f| f[0].right()..f[1].x).collect()
    }

    pub fn dig(&mut self, x0: f32, x1: f32) {
        let mut i = 0;
        while i < self.solids.len() {
            let s = self.solids[i];
            if s.y == FLOOR_Y && s.x < x1 && s.right() > x0 {
                let mut parts = Vec::new();
                if s.x < x0 {
                    parts.push(Rect::new(s.x, s.y, x0 - s.x, s.h));
                }
                if s.right() > x1 {
                    parts.push(Rect::new(x1, s.y, s.right() - x1, s.h));
                }
                let n = parts.len();
                self.solids.splice(i..=i, parts);
                i += n;
            } else {
                i += 1;
            }
        }
    }

    /// For each solid, whether stepping off its left and right edges is a
    /// drop higher than `fall` (nothing beside it to step onto).
    pub fn high_edges(&self, fall: f32) -> Vec<LeftRight<bool>> {
        self.solids
            .iter()
            .map(|s| {
                let high_past = |x: f32| {
                    let open = !self.solid_at(x, s.y - 1.0) && !self.solid_at(x, s.y + 1.0);
                    let drop = self.ground_below(x, s.y) - s.y;
                    let inside = (0.0..self.width).contains(&x);
                    open && inside && drop > fall
                };
                LeftRight { left: high_past(s.x - 1.0), right: high_past(s.right() + 1.0) }
            })
            .collect()
    }

    /// The top of the highest solid under `x` whose top is at or below `y`.
    pub fn ground_below(&self, x: f32, y: f32) -> f32 {
        self.solids.iter().filter(|s| x >= s.x && x < s.right() && s.y >= y - 0.5).map(|s| s.y).fold(f32::INFINITY, f32::min)
    }

    pub fn solid_at(&self, x: f32, y: f32) -> bool {
        self.solids.iter().any(|s| s.contains(x, y))
    }

    pub fn box_free(&self, b: Edges) -> bool {
        b.left >= 0.0 && b.right <= self.width && !self.solids.iter().any(|s| s.overlaps_interior(b))
    }

    pub fn supported(&self, x: f32, y: f32, half_w: f32) -> bool {
        self.support_under(x, y, half_w).is_some()
    }

    pub fn support_under(&self, x: f32, y: f32, half_w: f32) -> Option<&Rect> {
        self.solids.iter().find(|s| x - half_w < s.right() && x + half_w > s.x && (y - s.y).abs() < 0.5)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }

    pub fn side_met_moving(&self, dir: f32) -> f32 {
        if dir > 0.0 { self.x } else { self.right() }
    }

    pub fn overlaps_interior(&self, b: Edges) -> bool {
        b.left < self.right() && b.right > self.x && b.top < self.bottom() && b.bottom > self.y
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edges {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeftRight<T> {
    pub left: T,
    pub right: T,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pipe {
    pub x: f32,
    pub y: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_edges_are_the_drops_higher_than_asked() {
        let mut w = World::flat(1000.0);
        w.solids.push(Rect::new(100.0, FLOOR_Y - 60.0, 50.0, 60.0));
        w.solids.push(Rect::new(150.0, FLOOR_Y - 140.0, 50.0, 140.0));
        let edges = w.high_edges(100.0);
        assert_eq!(edges[0], LeftRight { left: false, right: false }, "the floor");
        assert_eq!(edges[1], LeftRight { left: false, right: false }, "low; the right side is a wall up");
        assert_eq!(edges[2], LeftRight { left: false, right: true }, "onto the low wall, then down to the floor");
    }

    #[test]
    fn moving_a_block_by_a_pixel_changes_the_fingerprint() {
        let laid = |x: f32| {
            let mut w = World::flat(1000.0);
            w.solids.push(Rect::new(x, FLOOR_Y - 40.0, 32.0, 40.0));
            w
        };
        assert_eq!(laid(300.0).fingerprint(), laid(300.0).fingerprint(), "the same layout");
        assert_ne!(laid(300.0).fingerprint(), laid(301.0).fingerprint());
    }

    #[test]
    fn the_fingerprint_of_a_layout_stays_what_saved_ghosts_were_kept_with() {
        let mut w = World::flat(1000.0);
        w.solids.push(Rect::new(300.0, FLOOR_Y - 40.0, 32.0, 40.0));
        w.pipes.push(Pipe { x: 400.0, y: 90.0 });
        w.goal_x = 960.0;
        assert_eq!(w.fingerprint(), 0x6787_F0EC, "a changed fingerprint hides every kept ghost");
    }

    #[test]
    fn moving_a_pipe_by_a_pixel_changes_the_fingerprint() {
        let mut w = World::flat(1000.0);
        w.pipes.push(Pipe { x: 400.0, y: 90.0 });
        let before = w.fingerprint();
        w.pipes[0].y += 1.0;
        assert_ne!(w.fingerprint(), before);
    }
}
