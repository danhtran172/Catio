//! What a cat can stand on: the floor and the tops of the islands. Pixels of the desktop; down is positive.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Island {
    pub x0: f32,
    pub x1: f32,
    pub top: f32,
}

/// The playroom while it stands on the bar. What it holds is part of the ground, like the islands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Den {
    pub x0: f32,
    pub x1: f32,
    /// The middle of the cushion.
    pub bed: f32,
    /// The post to scratch, the bowl, the window, the chest, and the ball that hangs from the tree.
    pub post: f32,
    pub bowl: f32,
    pub pane: f32,
    pub chest: f32,
    pub bob: f32,
}

/// One screen.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub floor: f32,
    /// The lower level, in front of the bar: the end of the screen.
    pub base: f32,
    /// Where the screen ends.
    pub bottom: f32,
    /// From left to right.
    pub islands: Vec<Island>,
    /// Pixels in a unit of the interface.
    pub k: f32,
    /// Something is full screen here.
    pub covered: bool,
    pub den: Option<Den>,
}

/// A stretch to walk on. Together they reach from one side of the screen to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub island: bool,
}

/// `left, top, right, bottom`.
pub type Rect = (i32, i32, i32, i32);

/// Gaps up to this wide, in units of the interface, are stepped over.
const GAP: f32 = 40.0;

impl World {
    /// Put the playroom there: `pieces` side by side from one end of it to the other. Islands behind it cannot be stood on.
    pub fn furnish(&mut self, den: Den, pieces: &[Island]) {
        let least = 12.0 * self.k;
        let mut all: Vec<Island> = vec![];
        for i in &self.islands {
            all.extend([Island { x1: i.x1.min(den.x0), ..*i }, Island { x0: i.x0.max(den.x1), ..*i }].into_iter().filter(|i| i.x1 - i.x0 > least));
        }
        all.extend_from_slice(pieces);
        all.sort_by(|a, b| a.x0.total_cmp(&b.x0));
        (self.islands, self.den) = (all, Some(den));
    }
    pub fn indoors(&self, x: f32) -> bool {
        self.den.is_some_and(|d| x >= d.x0 && x <= d.x1)
    }
    /// The room, while it stands.
    pub fn room(&self) -> Option<Den> {
        self.den
    }
    /// Is there anything to climb up from below?
    pub fn deep(&self) -> bool {
        let least = 14.0 * self.k;
        self.base - self.floor > least || self.islands.iter().any(|i| self.base - i.top > least)
    }
    pub fn grounds(&self) -> Vec<Ground> {
        let mut out: Vec<Ground> = vec![];
        let mut x = self.left;
        let floor = |x0, x1| Ground { x0, x1, y: self.floor, island: false };
        for i in &self.islands {
            let gap = i.x0 - x;
            let begin = match out.last_mut() {
                // A narrow gap belongs half to each side.
                Some(g) if g.island && gap <= GAP * self.k => {
                    g.x1 += gap / 2.0;
                    g.x1
                }
                _ if gap <= GAP * self.k => x,
                _ => {
                    out.push(floor(x, i.x0));
                    i.x0
                }
            };
            out.push(Ground { x0: begin, x1: i.x1, y: i.top, island: true });
            x = i.x1;
        }
        match out.last_mut() {
            Some(g) if self.right - x <= GAP * self.k => g.x1 = self.right,
            _ => out.push(floor(x, self.right)),
        }
        out
    }
}

pub fn under(g: &[Ground], x: f32) -> usize {
    g.iter().position(|g| x < g.x1).unwrap_or(g.len().saturating_sub(1))
}

/// Finds the islands of Smooth in the places where its window takes clicks. They reach down to the edge of the screen,
/// unlike panels that float above them. `at` is a line that crosses all of them.
pub fn islands(boxes: &[Rect], at: i32, least: i32) -> Vec<Island> {
    let mut row: Vec<Rect> = boxes.iter().copied().filter(|b| b.1 <= at && at < b.3).collect();
    row.sort_by_key(|b| b.0);
    let top = |b: &Rect| {
        let x = (b.0 + b.2) / 2;
        let mut y = b.1;
        while let Some(up) = boxes.iter().find(|u| u.3 == y && u.0 <= x && x < u.2 && u.1 < y) {
            y = up.1;
        }
        y
    };
    row.iter().map(|b| Island { x0: b.0 as f32, x1: b.2 as f32, top: top(b) as f32 }).filter(|i| at as f32 - i.top >= least as f32).collect()
}

pub fn sample() -> World {
    World {
        left: 0.0,
        right: 1920.0,
        top: 0.0,
        floor: 1080.0,
        base: 1080.0,
        bottom: 1080.0,
        k: 1.25,
        covered: false,
        den: None,
        islands: vec![Island { x0: 332.0, x1: 713.0, top: 1032.0 }, Island { x0: 722.0, x1: 1023.0, top: 1022.0 }, Island { x0: 1032.0, x1: 1178.0, top: 1032.0 }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_has_no_holes() {
        let g = sample().grounds();
        assert_eq!(g.iter().map(|g| g.island).collect::<Vec<_>>(), [false, true, true, true, false]);
        assert_eq!((g[0].x0, g[4].x1), (0.0, 1920.0));
        assert!(g.windows(2).all(|w| w[0].x1 == w[1].x0));
        assert_eq!([10.0, 332.0, 1000.0, 1919.0, 5000.0].map(|x| under(&g, x)), [0, 1, 2, 4, 4]);
    }
    #[test]
    fn a_bare_screen_is_all_floor() {
        let w = World { islands: vec![], ..sample() };
        assert_eq!(w.grounds(), [Ground { x0: 0.0, x1: 1920.0, y: 1080.0, island: false }]);
    }
    #[test]
    fn the_room_takes_the_place_of_islands() {
        let mut w = sample();
        let den = Den { x0: 600.0, x1: 1178.0, bed: 700.0, ..Den::default() };
        w.furnish(den, &[Island { x0: 600.0, x1: 900.0, top: 980.0 }, Island { x0: 900.0, x1: 1178.0, top: 900.0 }]);
        assert_eq!(w.islands.iter().map(|i| (i.x0, i.x1, i.top)).collect::<Vec<_>>(), [(332.0, 600.0, 1032.0), (600.0, 900.0, 980.0), (900.0, 1178.0, 900.0)]);
        assert!(w.indoors(700.0) && !w.indoors(599.0));
        let g = w.grounds();
        assert!(g.windows(2).all(|w| w[0].x1 == w[1].x0));
    }
    #[test]
    fn an_island_in_the_corner_reaches_the_side() {
        let w = World { islands: vec![Island { x0: 1890.0, x1: 1912.0, top: 1032.0 }], ..sample() };
        let g = w.grounds();
        assert_eq!((g.len(), g[1].x0, g[1].x1), (2, 1890.0, 1920.0));
    }
    #[test]
    fn islands_are_found_and_floating_panels_are_not() {
        // Two islands with rounded tops, and a panel above the first one.
        let boxes = [(100, 500, 300, 900), (110, 1000, 290, 1004), (104, 1004, 296, 1040), (100, 1040, 300, 1080), (320, 990, 480, 1004), (320, 1004, 480, 1040), (320, 1040, 480, 1080)];
        assert_eq!(islands(&boxes, 1060, 10), [Island { x0: 100.0, x1: 300.0, top: 1000.0 }, Island { x0: 320.0, x1: 480.0, top: 990.0 }]);
        // The thread at the edge that calls a hidden bar back is no island.
        assert_eq!(islands(&[(0, 1078, 1920, 1080)], 1079, 10), []);
    }
}
