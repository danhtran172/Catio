//! What a cat can stand on: the floor and the tops of the islands. Pixels of the desktop; down is positive.
use crate::props::{Seen, COUNT};

use crate::icons::Icon;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Island {
    pub x0: f32,
    pub x1: f32,
    pub top: f32,
    /// From where to where its top is flat, between the round corners.
    pub flat: (f32, f32),
}
impl Island {
    /// With square corners.
    pub fn new(x0: f32, x1: f32, top: f32) -> Island {
        Island { x0, x1, top, flat: (x0, x1) }
    }
}

/// Where a cat can sit in the playroom besides the floor and the tree: higher up at the back wall, or in something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Sill,
    Shelf,
    /// What the curtains hang from.
    Rod,
    /// Among the toys.
    Chest,
    /// The box.
    Carton,
    /// On top of the wardrobe.
    Closet,
    /// The beanbag.
    Pouf,
}
impl Spot {
    /// Only its head looks out.
    pub fn deep(self) -> bool {
        matches!(self, Spot::Chest | Spot::Carton)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub spot: Spot,
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
}

/// The playroom while it stands on the bar. What it holds is part of the ground, like the islands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Den {
    pub x0: f32,
    pub x1: f32,
    /// Where it likes to be: in the middle of the rug.
    pub bed: f32,
    /// The window and the chest, and what is only there with a tree: the post to scratch, and the ball that hangs from it.
    pub pane: f32,
    pub chest: f32,
    pub post: Option<f32>,
    pub bob: Option<f32>,
    pub perches: [Option<Perch>; 6],
    /// What can be pushed around, in pixels of the desktop.
    pub loose: [Option<Seen>; COUNT],
}
impl Den {
    pub fn perch(&self, spot: Spot) -> Option<Perch> {
        self.perches.iter().flatten().copied().find(|p| p.spot == spot)
    }
}

/// The corner of the cat, with its cushion. See `nest`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nest {
    /// Its middle, half its width, and how much higher one stands on it.
    pub x: f32,
    pub half: f32,
    pub lift: f32,
    /// Half as wide as all that it needs.
    pub ends: f32,
    /// The island below it that is there only for this.
    pub own: Option<Island>,
    /// Whether it is there. The place stays the same.
    pub up: bool,
    /// How far it gives way right now.
    pub sink: f32,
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
    pub nest: Option<Nest>,
    /// The apps on the bar, to hide behind.
    pub icons: Vec<Icon>,
}

/// A stretch to walk on. Together they reach from one side of the screen to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub island: bool,
    /// The part of it that is flat.
    pub flat: (f32, f32),
}
impl Ground {
    /// The place nearest to `x` where a cat that reaches so far to each side lies well, or the middle if it is too narrow.
    pub fn seat(&self, x: f32, half: f32) -> f32 {
        let mid = (self.flat.0 + self.flat.1) / 2.0;
        x.clamp((self.flat.0 + half).min(mid), (self.flat.1 - half).max(mid))
    }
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
    /// How high it is there without the cushion.
    pub fn bare(&self, x: f32) -> f32 {
        let g = self.without_cushion();
        g[under(&g, x)].y
    }
    pub fn grounds(&self) -> Vec<Ground> {
        let mut out = self.without_cushion();
        if let Some(n) = self.nest.filter(|n| n.up) {
            // The cushion is a piece of its own on what it lies on. The flat part is that of the whole.
            let i = under(&out, n.x);
            let g = out[i];
            let (a, b) = ((n.x - n.half).max(g.x0), (n.x + n.half).min(g.x1));
            let give = if n.own.is_some() { 0.0 } else { n.sink.clamp(-1.0, 0.15 * n.half) };
            let pieces = [Ground { x1: a, ..g }, Ground { x0: a, x1: b, y: g.y - n.lift + give, ..g }, Ground { x0: b, ..g }];
            out.splice(i..=i, pieces.into_iter().filter(|g| g.x1 > g.x0));
        }
        out
    }
    fn without_cushion(&self) -> Vec<Ground> {
        let mut out: Vec<Ground> = vec![];
        let mut x = self.left;
        let floor = |x0, x1| Ground { x0, x1, y: self.floor, island: false, flat: (x0, x1) };
        let mut isles = self.islands.clone();
        if let Some((n, own)) = self.nest.filter(|n| n.up).and_then(|n| Some((n, n.own?))) {
            isles.push(Island { top: own.top + n.sink, ..own });
            isles.sort_by(|a, b| a.x0.total_cmp(&b.x0));
        }
        for i in &isles {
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
            out.push(Ground { x0: begin, x1: i.x1, y: i.top, island: true, flat: (i.flat.0.max(i.x0), i.flat.1.min(i.x1)) });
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
    // So much lower than the top is still flat for a paw.
    let slack = (least / 9).max(1);
    let island = |b: &Rect| {
        let x = (b.0 + b.2) / 2;
        let mut pile = vec![*b];
        while let Some(up) = boxes.iter().find(|u| u.3 == pile[pile.len() - 1].1 && u.0 <= x && x < u.2 && u.1 < u.3) {
            pile.push(*up);
        }
        let top = pile[pile.len() - 1].1;
        let flat = pile.iter().filter(|p| p.1 <= top + slack).fold((i32::MAX, i32::MIN), |f, p| (f.0.min(p.0), f.1.max(p.2)));
        Island { x0: b.0 as f32, x1: b.2 as f32, top: top as f32, flat: (flat.0 as f32, flat.1 as f32) }
    };
    row.iter().map(island).filter(|i| at as f32 - i.top >= least as f32).collect()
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
        nest: None,
        icons: vec![],
        islands: vec![Island::new(332.0, 713.0, 1032.0), Island::new(722.0, 1023.0, 1022.0), Island::new(1032.0, 1178.0, 1032.0)],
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
        assert_eq!(w.grounds(), [Ground { x0: 0.0, x1: 1920.0, y: 1080.0, island: false, flat: (0.0, 1920.0) }]);
    }
    #[test]
    fn the_room_takes_the_place_of_islands() {
        let mut w = sample();
        let den = Den { x0: 600.0, x1: 1178.0, bed: 700.0, ..Den::default() };
        w.furnish(den, &[Island::new(600.0, 900.0, 980.0), Island::new(900.0, 1178.0, 900.0)]);
        assert_eq!(w.islands.iter().map(|i| (i.x0, i.x1, i.top)).collect::<Vec<_>>(), [(332.0, 600.0, 1032.0), (600.0, 900.0, 980.0), (900.0, 1178.0, 900.0)]);
        assert!(w.indoors(700.0) && !w.indoors(599.0));
        let g = w.grounds();
        assert!(g.windows(2).all(|w| w[0].x1 == w[1].x0));
    }
    #[test]
    fn an_island_in_the_corner_reaches_the_side() {
        let w = World { islands: vec![Island::new(1890.0, 1912.0, 1032.0)], ..sample() };
        let g = w.grounds();
        assert_eq!((g.len(), g[1].x0, g[1].x1), (2, 1890.0, 1920.0));
    }
    #[test]
    fn a_seat_is_flat() {
        let g = Ground { x0: 1600.0, x1: 1920.0, y: 1016.0, island: true, flat: (1617.0, 1892.0) };
        assert_eq!([1500.0, 1700.0, 1919.0].map(|x| g.seat(x, 30.0)), [1647.0, 1700.0, 1862.0]);
        assert_eq!(g.seat(1919.0, 300.0), 1754.5);
    }
    #[test]
    fn islands_are_found_and_floating_panels_are_not() {
        // Two islands with rounded tops, and a panel above the first one.
        let boxes = [(100, 500, 300, 900), (110, 1000, 290, 1004), (104, 1004, 296, 1040), (100, 1040, 300, 1080), (320, 990, 480, 1004), (320, 1004, 480, 1040), (320, 1040, 480, 1080)];
        assert_eq!(islands(&boxes, 1060, 10), [Island { flat: (110.0, 290.0), ..Island::new(100.0, 300.0, 1000.0) }, Island::new(320.0, 480.0, 990.0)]);
        // The thread at the edge that calls a hidden bar back is no island.
        assert_eq!(islands(&[(0, 1078, 1920, 1080)], 1079, 10), []);
    }
}
