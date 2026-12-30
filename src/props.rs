//! What can be pushed about in the playroom: a doll that always gets up again, a large light ball, and the one that hangs from the tree.
//! None of them breaks, and none leaves the room. Units of the room: x to the right, y up.
use crate::diorama::{LEFT, TOP};
use crate::pen::{bx, Ink, Pen};
use crate::toys;
use windows_numerics::Matrix3x2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Prop {
    /// Gets up again, whatever one does to it.
    Doll,
    /// The ball that hangs from the tree.
    Bob,
    /// Large, light, and off at once.
    Ball,
}
pub const COUNT: usize = 3;
use Prop::*;

/// Dots of the sheets for one unit.
pub const FINE: f32 = 2.0;
const SHADE: f32 = 1.0;
const SHEET: f32 = 200.0;
/// How far a shadow reaches beyond the thing: left, up, right, down.
const REACH: (f32, f32, f32, f32) = (34.0, 14.0, 62.0, 52.0);
const GRAVITY: f32 = 900.0;
/// Between the walls.
const ROOM: (f32, f32) = (-172.0, 172.0);

impl Prop {
    pub const ALL: [Prop; COUNT] = [Doll, Bob, Ball];
    /// Those on the sheets. The ball is painted while it rolls.
    pub const DRAWN: [Prop; 2] = [Doll, Bob];

    /// What the picture of it covers: left, top, width, height.
    pub fn frame(self) -> (f32, f32, f32, f32) {
        match self {
            Doll => (17.0, 50.0, 34.0, 54.0),
            Bob => (128.5, 66.0, 17.0, 26.0),
            Ball => (0.0, 0.0, 0.0, 0.0),
        }
    }
    pub fn shade_frame(self) -> (f32, f32, f32, f32) {
        let (x, y, w, h) = self.frame();
        (x - REACH.0, y + REACH.1, w + REACH.0 + REACH.2, h + REACH.1 + REACH.3)
    }
    pub fn cell(self) -> (f32, f32) {
        cell(self, Prop::frame)
    }
    pub fn shade_cell(self) -> (f32, f32) {
        cell(self, Prop::shade_frame)
    }
    /// Its middle, before anybody touches it.
    pub fn home(self) -> (f32, f32) {
        match self {
            Doll => (34.0, 15.9),
            Bob => (137.0, 47.9),
            Ball => (-78.0, 11.0),
        }
    }
    fn half(self) -> (f32, f32) {
        match self {
            Doll => (12.0, 12.0),
            Bob => (4.9, 4.9),
            Ball => (11.0, 11.0),
        }
    }
}
/// Side by side on one sheet.
fn cell(p: Prop, of: fn(Prop) -> (f32, f32, f32, f32)) -> (f32, f32) {
    (2.0 + Prop::DRAWN.iter().take_while(|q| **q != p).map(|q| of(*q).2 + 2.0).sum::<f32>(), 2.0)
}
fn size(of: fn(Prop) -> (f32, f32, f32, f32)) -> (f32, f32) {
    (Prop::DRAWN.iter().map(|p| of(*p).2 + 2.0).sum::<f32>().max(SHEET - 2.0) + 2.0, Prop::DRAWN.iter().map(|p| of(*p).3).fold(0.0, f32::max) + 4.0)
}
pub fn sheet() -> (f32, f32) {
    size(Prop::frame)
}
pub fn shade_sheet() -> (f32, f32) {
    size(Prop::shade_frame)
}

/// The two sheets, and how bright it is there.
pub struct Sheets {
    pub loose: crate::diorama::Picture,
    pub shades: crate::diorama::Picture,
    pub light: f32,
}

#[derive(Clone, Copy, Debug)]
struct Body {
    /// Its middle, how fast it moves, how far it is turned (to the right), and how fast.
    at: (f32, f32),
    v: (f32, f32),
    turn: f32,
    spin: f32,
    /// How much of its first shadow is left: that one was painted for its first place.
    shade: f32,
    /// Seconds until the next push counts.
    hit: f32,
    still: bool,
}
/// One of them as the cat sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub what: Prop,
    pub at: (f32, f32),
    pub half: (f32, f32),
}

pub struct Props {
    all: [Body; COUNT],
    /// There is a tree for it to hang from.
    pub bob: bool,
    /// Something stands on the floor from here on to the right.
    pub end: f32,
    seed: u32,
}
impl Props {
    pub fn new() -> Props {
        let all = Prop::ALL.map(|p| Body { at: p.home(), v: (0.0, 0.0), turn: 0.0, spin: 0.0, shade: 1.0, hit: 0.0, still: true });
        Props { all, bob: true, end: ROOM.1, seed: 77 }
    }
    fn chance(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (self.seed >> 16 & 1023) as f32 / 1023.0
    }
    fn there(&self) -> impl Iterator<Item = Prop> + use<> {
        let bob = self.bob;
        Prop::ALL.into_iter().filter(move |p| bob || *p != Bob)
    }
    pub fn moving(&self) -> bool {
        self.all.iter().any(|b| !b.still)
    }
    #[cfg(test)]
    pub fn touched(&self, p: Prop) -> bool {
        !self.all[p as usize].still || self.all[p as usize].at != p.home()
    }
    pub fn seen(&self) -> [Option<Seen>; COUNT] {
        Prop::ALL.map(|p| (self.bob || p != Bob).then(|| Seen { what: p, at: self.all[p as usize].at, half: p.half() }))
    }

    /// A paw comes to `at`, moving to the side `way`. The nearest thing within `reach` gets it.
    pub fn paw(&mut self, at: (f32, f32), way: f32, force: f32, reach: f32) -> Option<Prop> {
        let far = |p: &Prop| {
            let (b, h) = (&self.all[*p as usize], p.half());
            ((b.at.0 - at.0).abs() - h.0).max(0.0).hypot(((b.at.1 - at.1).abs() - h.1).max(0.0))
        };
        let p = self.there().filter(|p| self.all[*p as usize].hit <= 0.0 && far(p) < reach).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        self.push(p, way, force);
        Some(p)
    }
    /// Something heavy lands at `at`. What stands there makes room.
    pub fn thud(&mut self, at: (f32, f32), force: f32) {
        for p in [Doll, Ball] {
            let b = self.all[p as usize];
            let d = b.at.0 - at.0;
            if (b.at.1 - p.half().1 - at.1).abs() < 13.0 && d.abs() < p.half().0 + 12.0 {
                self.push(p, if d < 0.0 { -1.0 } else { 1.0 }, force);
            }
        }
    }
    pub fn push(&mut self, p: Prop, way: f32, force: f32) {
        let luck = self.chance();
        let b = &mut self.all[p as usize];
        (b.hit, b.still) = (0.14, false);
        match p {
            Doll => (b.spin, b.v.0) = (b.spin + way * force * 9.0, b.v.0 + way * force * 34.0),
            // From above: the other way round.
            Bob => b.spin -= way * force * 16.0,
            Ball => b.v = (b.v.0 + way * force * (300.0 + 130.0 * luck), b.v.1 + force * 210.0),
        }
    }

    pub fn step(&mut self, dt: f32) {
        let n = (dt * 120.0).ceil().clamp(1.0, 40.0);
        for _ in 0..n as u32 {
            for p in Prop::ALL {
                if !self.all[p as usize].still {
                    self.one(p, dt / n);
                }
            }
        }
    }
    fn one(&mut self, p: Prop, dt: f32) {
        let half = p.half();
        let (l, r) = (ROOM.0 + half.0, self.end - half.0);
        let b = &mut self.all[p as usize];
        b.hit -= dt;
        let away = (b.at.0 - p.home().0).abs() > 4.0;
        if away {
            b.shade = (b.shade - dt * 7.0).max(0.0);
        }
        b.at.0 += b.v.0 * dt;
        if p != Bob && !(l..=r).contains(&b.at.0) {
            (b.at.0, b.v.0) = (b.at.0.clamp(l, r), -b.v.0 * 0.5);
        }
        if p == Ball {
            b.v.1 -= GRAVITY * dt;
            b.at.1 += b.v.1 * dt;
            let low = p.home().1;
            if b.at.1 <= low {
                (b.at.1, b.v.1) = (low, if b.v.1 < -55.0 { b.v.1 * -0.6 } else { 0.0 });
                b.v.0 *= (-dt * 0.8).exp();
            }
            b.spin = b.v.0 / half.0;
            b.turn += b.spin * dt;
            if b.v.1 == 0.0 && b.at.1 == low && b.v.0.abs() < 2.0 && b.hit <= 0.0 && (!away || b.shade <= 0.0) {
                (b.v, b.spin, b.still) = ((0.0, 0.0), 0.0, true);
            }
            return;
        }
        let (pull, drag) = if p == Doll { (46.0, 1.1) } else { (90.0, 1.0) };
        b.spin -= (b.turn * pull + b.spin * drag) * dt;
        b.turn = (b.turn + b.spin * dt).clamp(-1.25, 1.25);
        b.v.0 *= (-dt * 3.0).exp();
        if b.turn.abs() < 0.004 && b.spin.abs() < 0.02 && b.v.0.abs() < 1.0 && b.hit <= 0.0 && (!away || b.shade <= 0.0) {
            (b.turn, b.spin, b.v.0, b.still) = (0.0, 0.0, 0.0, true);
        }
    }

    /// The left upper corner of the room is at `left`, `top` dots.
    pub fn paint(&self, pen: &Pen, a: &Sheets, left: f32, top: f32, k: f32) {
        let spot = |x: f32, y: f32| (left + (x - LEFT) * k, top + (TOP - y) * k);
        let (Some(loose), Some(shades)) = (pen.sheet(a.loose.0, a.loose.1, &a.loose.2), pen.sheet(a.shades.0, a.shades.1, &a.shades.2)) else { return };
        for p in self.there() {
            let b = &self.all[p as usize];
            if p != Ball && b.shade > 0.0 {
                let ((x, y, w, h), c) = (p.shade_frame(), p.shade_cell());
                let at = spot(x, y);
                pen.piece(&shades, bx((c.0 * SHADE).round(), (c.1 * SHADE).round(), w * SHADE, h * SHADE), bx(at.0, at.1, w * k, h * k), b.shade);
            }
            if p == Ball || b.shade < 1.0 {
                let line = p.home().1 - p.half().1;
                let up = (b.at.1 - p.half().1 - line).max(0.0);
                let (x, y) = spot(b.at.0 + 1.5, line + 1.0);
                let wide = p.half().0 * 1.25 + 2.0;
                let dense = 0.34 * (1.0 - up / 70.0).clamp(0.0, 1.0) * if p == Ball { 1.0 } else { 1.0 - b.shade };
                pen.haze(x, y, wide * k, (2.6 + wide * 0.16) * k, Ink(0x000000, dense));
            }
        }
        for p in self.there() {
            let b = &self.all[p as usize];
            let half = p.half();
            // The doll rocks about its foot, the other swings from its string.
            let (pivot, shift) = if p == Doll { (0.0, b.turn * half.0) } else { (-13.0, 0.0) };
            let (x, y) = spot(b.at.0 + shift, b.at.1);
            if p == Ball {
                let (x, y) = spot(b.at.0, b.at.1);
                pen.at(x, y, k, |pen| toys::beach(pen, half.0, b.turn, a.light));
                continue;
            }
            let ((fx, fy, w, h), c, home) = (p.frame(), p.cell(), p.home());
            let (s, co) = b.turn.sin_cos();
            let (s, co) = (s * k, co * k);
            let m = Matrix3x2 { M11: co, M12: s, M21: -s, M22: co, M31: x + pivot * s, M32: y + pivot * k - pivot * co };
            let from = bx((c.0 * FINE).round(), (c.1 * FINE).round(), w * FINE, h * FINE);
            pen.with(m, |pen| pen.piece(&loose, from, bx(fx - home.0, home.1 - fy, w, h), 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(p: &mut Props, secs: f32) {
        for _ in 0..(secs * 60.0) as u32 {
            p.step(1.0 / 60.0);
            for (q, b) in Prop::ALL.iter().zip(&p.all) {
                assert!(b.at.1.is_finite() && b.turn.is_finite() && b.at.0 >= ROOM.0 + q.half().0 && b.at.1 >= q.home().1, "{q:?} {b:?}");
                assert!(*q == Bob || b.at.0 <= p.end - q.half().0 + 0.01, "{q:?} {b:?}");
            }
        }
    }
    #[test]
    fn everything_can_be_moved_and_comes_to_rest() {
        for end in [96.0, ROOM.1] {
            for way in [-1.0, 1.0] {
                for p in Prop::ALL {
                    let mut all = Props { end, ..Props::new() };
                    assert!(!all.moving());
                    for _ in 0..12 {
                        all.push(p, way, 0.5);
                        assert!(all.moving());
                        run(&mut all, 0.4);
                    }
                    run(&mut all, 25.0);
                    assert!(!all.moving(), "{p:?} never rests: {:?}", all.all[p as usize]);
                    // The doll stands, the ball lies on the floor.
                    assert!(all.all[p as usize].at.1 == p.home().1 && (p == Ball || all.all[p as usize].turn == 0.0));
                }
            }
        }
    }
    #[test]
    fn a_paw_gets_what_is_near() {
        let mut all = Props::new();
        assert_eq!(all.paw((0.0, 150.0), 1.0, 0.5, 14.0), None);
        assert_eq!(all.paw((Bob.home().0 - 10.0, Bob.home().1), 1.0, 0.5, 14.0), Some(Bob));
        assert_eq!(all.paw((Ball.home().0 - 15.0, 10.0), 1.0, 0.5, 14.0), Some(Ball));
        // Without a tree nothing hangs from it.
        let mut bare = Props { bob: false, ..Props::new() };
        assert_eq!(bare.paw((Bob.home().0 - 10.0, Bob.home().1), 1.0, 0.5, 14.0), None);
        assert!(bare.seen()[Bob as usize].is_none());
    }
    #[test]
    fn a_leap_shakes_only_what_stands_there() {
        let mut all = Props::new();
        all.thud((-140.0, 0.0), 0.4);
        all.thud((Doll.home().0, 120.0), 0.4);
        assert!(!all.moving());
        all.thud((Doll.home().0 - 8.0, 0.0), 0.4);
        assert!(all.touched(Doll) && !all.touched(Ball));
    }
    #[test]
    fn cells_do_not_overlap() {
        for (of, all) in [(Prop::frame as fn(Prop) -> _, sheet()), (Prop::shade_frame, shade_sheet())] {
            let (a, b) = (cell(Doll, of), cell(Bob, of));
            let ((.., aw, ah), (.., bw, bh)) = (of(Doll), of(Bob));
            assert!(a.0 + aw < b.0 && b.0 + bw <= all.0 && a.1 + ah.max(bh) <= all.1);
        }
    }
}
