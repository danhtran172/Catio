//! What comes loose in the playroom. Everything has its place; a paw pushes it off, it falls, rolls and lies about, and
//! when the room is opened again it is all back where it belongs. Units of the room: x to the right, y up.
use crate::diorama::{self, LEFT, TOP};
use crate::pen::{bx, ink, Ink, Pen};
use crate::toys;
use crate::world::Spot;
use std::f32::consts::{FRAC_PI_2, PI};
use windows_numerics::Matrix3x2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Prop {
    Portrait,
    Cactus,
    Book0,
    Book1,
    Book2,
    Book3,
    Book4,
    Lamp,
    Ivy,
    Fern,
    /// The box to sit in. It rocks, and stays.
    Carton,
    /// The ball that hangs from the tree.
    Bob,
    Block0,
    Block1,
    /// On top of the other two.
    Block2,
    Bowl,
    /// Gets up again, whatever one does to it.
    Doll,
    /// Large, light, and off at once.
    Ball,
}
pub const COUNT: usize = 18;
use Prop::*;

/// Where it is before anybody touches it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    On(Spot),
    Floor,
    /// By a nail or a string.
    Hung,
}

/// Dots of the sheets for one unit.
pub const FINE: f32 = 2.0;
const SHADE: f32 = 1.0;
const SHEET: f32 = 330.0;
/// How far a shadow reaches beyond the thing: left, up, right, down.
const REACH: (f32, f32, f32, f32) = (34.0, 14.0, 62.0, 52.0);
const GRAVITY: f32 = 900.0;
/// The chest of toys. What falls on it bounces off.
const CHEST: (f32, f32, f32) = (38.0, 102.0, 40.0);

impl Prop {
    pub const ALL: [Prop; COUNT] = [Portrait, Cactus, Book0, Book1, Book2, Book3, Book4, Lamp, Ivy, Fern, Carton, Bob, Block0, Block1, Block2, Bowl, Doll, Ball];
    pub const BOOKS: [Prop; 5] = [Book0, Book1, Book2, Book3, Book4];
    pub const BLOCKS: [Prop; 3] = [Block0, Block1, Block2];

    fn book(self) -> Option<(f32, f32)> {
        let i = Prop::BOOKS.iter().position(|b| *b == self)?;
        Some((37.0 + i as f32 * 6.6, [15.0, 17.5, 13.5, 16.5, 14.5][i] * 1.892))
    }
    /// What of the picture it covers: left, top, width, height.
    pub fn frame(self) -> (f32, f32, f32, f32) {
        if let Some((x, high)) = self.book() {
            return (x - 5.0, 172.0 + high, 10.0, high + 14.0);
        }
        match self {
            Portrait => (164.0, 214.0, 56.0, 51.0),
            Cactus => (-61.0, 165.0, 26.0, 43.0),
            Lamp => (69.0, 194.0, 30.0, 38.0),
            Ivy => (99.0, 195.0, 44.0, 58.0),
            Fern => (-298.0, 132.0, 79.0, 122.0),
            Carton => (-252.0, 66.0, 94.0, 68.0),
            Bob => (222.0, 78.0, 17.0, 24.0),
            Block0 => (1.0, 27.0, 23.0, 26.0),
            Block1 => (15.0, 27.0, 23.0, 26.0),
            Block2 => (7.5, 39.0, 23.0, 26.0),
            Bowl => (-125.0, 17.0, 28.0, 23.0),
            Doll => (108.0, 50.0, 34.0, 54.0),
            _ => (0.0, 0.0, 0.0, 0.0),
        }
    }
    pub fn shade_frame(self) -> (f32, f32, f32, f32) {
        let (x, y, w, h) = self.frame();
        (x - REACH.0, y + REACH.1, w + REACH.0 + REACH.2, h + REACH.1 + REACH.3)
    }
    pub fn cell(self) -> (f32, f32) {
        cells(Prop::frame).0[self as usize]
    }
    pub fn shade_cell(self) -> (f32, f32) {
        cells(Prop::shade_frame).0[self as usize]
    }
    /// The point it turns about when it flies: the middle of what is heavy.
    pub fn home(self) -> (f32, f32) {
        if let Some((x, high)) = self.book() {
            return (x, 163.9 + high / 2.0);
        }
        match self {
            Portrait => (192.0, 188.7),
            Cactus => (-51.0, 135.1),
            Lamp => (84.0, 177.8),
            Ivy => (120.0, 170.2),
            Fern => (-260.0, 33.7),
            Carton => (-205.0, 22.0),
            Bob => (230.4, 61.9),
            Block0 => (12.0, 14.6),
            Block1 => (26.6, 14.6),
            Block2 => (19.0, 26.9),
            Bowl => (-111.0, 4.3),
            Doll => (125.0, 15.9),
            _ => (-150.0, 11.0),
        }
    }
    /// Half as wide and as high as what touches the ground.
    fn half(self) -> (f32, f32) {
        if let Some((_, high)) = self.book() {
            return (3.0, high / 2.0 + 2.9);
        }
        match self {
            Portrait => (24.0, 20.5),
            Cactus => (6.5, 7.0),
            Lamp => (11.0, 11.0),
            Ivy => (9.0, 9.0),
            Fern => (15.5, 16.5),
            Carton => (27.0, 20.0),
            Bob => (4.9, 4.9),
            Block0 | Block1 | Block2 => (6.8, 8.0),
            Bowl => (10.5, 5.0),
            Doll => (12.0, 12.0),
            _ => (11.0, 11.0),
        }
    }
    fn round(self) -> bool {
        matches!(self, Lamp | Bob | Ball)
    }
    /// It has soil in it, and will not keep it.
    pub fn potted(self) -> bool {
        matches!(self, Cactus | Ivy | Fern)
    }
    /// Clay, glass and thin wood do not survive a fall.
    pub fn brittle(self) -> bool {
        matches!(self, Portrait | Cactus | Lamp | Ivy | Fern | Bowl)
    }
    /// What it is made of, and what is in it: for the splinters.
    fn dust(self) -> [u32; 2] {
        match self {
            Portrait => [0xcfe8ee, 0x8a5a33],
            Ivy => [0x3f7f8c, 0x2f6470],
            Lamp => [0xfdf3dc, 0xe9dcc0],
            Bowl => [0xf4f0e6, 0xa4622f],
            _ => [0xf4f0e6, 0xd9d2c2],
        }
    }
    pub fn place(self) -> Place {
        match self {
            Cactus => Place::On(Spot::Sill),
            Lamp | Ivy => Place::On(Spot::Shelf),
            Portrait | Bob => Place::Hung,
            _ if self.book().is_some() => Place::On(Spot::Shelf),
            _ => Place::Floor,
        }
    }
    /// How much pushing it takes until it gives way. A good swipe is about a half.
    fn hold(self) -> f32 {
        match self {
            Cactus => 0.9,
            Portrait => 1.3,
            Lamp | Ivy => 1.0,
            Fern => 1.4,
            Bob => 4.5,
            Carton | Doll => f32::INFINITY,
            Bowl | Block0 | Block1 | Block2 | Ball => 0.0,
            _ => 0.7,
        }
    }
    fn heavy(self) -> f32 {
        match self {
            Fern => 2.6,
            Lamp | Bowl => 1.5,
            Ball => 0.7,
            _ => 1.0,
        }
    }
    /// How far it can roll. The tree and the box stand in the way of what is on the floor.
    fn range(self) -> (f32, f32) {
        match self {
            Fern => (-280.0, -222.0),
            _ => (-160.0, 154.0),
        }
    }
}

type Cells = ([(f32, f32); COUNT], (f32, f32));
/// All of them in rows on one sheet: where each begins, and how large the sheet is.
fn cells(of: fn(Prop) -> (f32, f32, f32, f32)) -> Cells {
    let mut out = [(0.0, 0.0); COUNT];
    let wide = SHEET.max(of(Fern).2 + 4.0);
    let (mut x, mut y, mut row) = (2.0, 2.0, 0.0f32);
    for p in Prop::ALL {
        let (.., w, h) = of(p);
        if x + w + 2.0 > wide {
            (x, y, row) = (2.0, y + row + 2.0, 0.0);
        }
        out[p as usize] = (x, y);
        (x, row) = (x + w + 2.0, row.max(h));
    }
    (out, (wide, y + row + 2.0))
}
pub fn sheet() -> (f32, f32) {
    cells(Prop::frame).1
}
pub fn shade_sheet() -> (f32, f32) {
    cells(Prop::shade_frame).1
}

/// A piece of something that broke.
pub struct Bit {
    pub what: Prop,
    /// Which one, or what the thing held: a plant, a picture, the foot of the lamp.
    pub piece: Option<u8>,
    pub frame: (f32, f32, f32, f32),
    pub cell: (f32, f32),
    mid: (f32, f32),
    half: (f32, f32),
}
/// All pieces there can be, and how large the sheet with them is.
pub fn bits() -> &'static (Vec<Bit>, (f32, f32)) {
    static ALL: std::sync::OnceLock<(Vec<Bit>, (f32, f32))> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut out: Vec<Bit> = vec![];
        for what in Prop::ALL.into_iter().filter(|p| p.brittle()) {
            let core = match what {
                Cactus => Some(((-51.0, 143.0), (6.0, 12.0))),
                Ivy => Some(((121.0, 175.0), (10.0, 11.0))),
                Fern => Some(((-260.0, 76.0), (13.0, 44.0))),
                Lamp => Some(((84.0, 166.0), (8.0, 4.0))),
                Portrait => Some((what.home(), (20.0, 17.0))),
                _ => None,
            };
            if let Some((mid, half)) = core {
                out.push(Bit { what, piece: None, frame: what.frame(), cell: (0.0, 0.0), mid, half });
            }
            let (frame, all) = diorama::pieces(what);
            let size = frame.2 * if what == Portrait { 0.08 } else { 0.17 };
            out.extend(all.into_iter().enumerate().map(|(i, mid)| Bit { what, piece: Some(i as u8), frame, cell: (0.0, 0.0), mid, half: (size, size) }));
        }
        let (mut x, mut y, mut row) = (2.0, 2.0, 0.0f32);
        for b in &mut out {
            let (.., w, h) = b.frame;
            if x + w + 2.0 > SHEET {
                (x, y, row) = (2.0, y + row + 2.0, 0.0);
            }
            b.cell = (x, y);
            (x, row) = (x + w + 2.0, row.max(h));
        }
        (out, (SHEET, y + row + 2.0))
    })
}

/// The two sheets, and whether it is bright, dusky (a lamp at night) or dark there.
pub struct Sheets {
    pub loose: crate::diorama::Picture,
    pub shades: crate::diorama::Picture,
    /// One for each of `bits`.
    pub bits: Vec<crate::diorama::Picture>,
    pub light: f32,
}

#[derive(Clone, Copy, Debug)]
struct Body {
    /// Its middle, how fast it moves, how far it is turned (to the right), and how fast.
    at: (f32, f32),
    v: (f32, f32),
    turn: f32,
    spin: f32,
    /// In its place it only rocks.
    rock: f32,
    rocks: f32,
    hold: f32,
    loose: bool,
    /// The line it lies on in the end.
    floor: f32,
    /// How much of its first shadow is left.
    shade: f32,
    /// Seconds until the next push counts.
    hit: f32,
    crashed: bool,
    bounced: bool,
    still: bool,
    /// Only its pieces are left.
    broken: bool,
}
/// A piece that lies or flies about: which of `bits` it is.
#[derive(Clone, Copy, Debug)]
struct Shard {
    bit: usize,
    at: (f32, f32),
    v: (f32, f32),
    turn: f32,
    spin: f32,
    floor: f32,
    still: bool,
}
impl Shard {
    fn step(&mut self, dt: f32) {
        let b = &bits().0[self.bit];
        self.v.1 -= GRAVITY * dt;
        self.at = (self.at.0 + self.v.0 * dt, self.at.1 + self.v.1 * dt);
        self.turn += self.spin * dt;
        let (l, r) = match b.what {
            Fern => (-284.0, -150.0),
            Portrait => (150.0, 285.0),
            _ => (-168.0, 156.0),
        };
        if !(l + b.half.0..r - b.half.0).contains(&self.at.0) {
            self.at.0 = self.at.0.clamp(l + b.half.0, r - b.half.0);
            (self.v.0, self.spin) = (-self.v.0 * 0.4, -self.spin * 0.5);
        }
        let high = if b.piece.is_some() { b.half.1 } else { self.turn.cos().abs() * b.half.1 + self.turn.sin().abs() * b.half.0 };
        if self.at.1 > self.floor + high {
            return;
        }
        self.at.1 = self.floor + high;
        self.v.1 = if self.v.1 < -70.0 { self.v.1 * -0.32 } else { 0.0 };
        self.v.0 *= (-dt * 7.0).exp();
        if b.piece.is_some() {
            // It lies as it falls.
            self.spin *= (-dt * 11.0).exp();
        } else {
            let to = match b.what {
                Portrait | Lamp => (self.turn / PI).round() * PI,
                _ => ((self.turn - FRAC_PI_2) / PI).round() * PI + FRAC_PI_2,
            };
            self.spin += ((to - self.turn) * 130.0 - self.spin * 13.0) * dt;
            if (to - self.turn).abs() < 0.01 && self.spin.abs() < 0.1 {
                (self.turn, self.spin) = (to, 0.0);
            }
        }
        if self.v.1 == 0.0 && self.v.0.abs() < 2.0 && self.spin.abs() < 0.12 {
            (self.v, self.spin, self.still) = ((0.0, 0.0), 0.0, true);
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Crumb {
    at: (f32, f32),
    v: (f32, f32),
    floor: f32,
    size: f32,
    /// Its colour, and how a splinter lies. Soil is round.
    c: u32,
    turn: Option<f32>,
}
/// Something that can be heard: it fell, or came down on the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum News {
    Fell(Prop, f32, f32),
    Crash(Prop, f32, f32),
}
/// One of them as the cat sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub what: Prop,
    pub at: (f32, f32),
    pub half: (f32, f32),
    /// `None` when it lies on the floor.
    pub on: Option<Place>,
}

pub struct Props {
    all: [Body; COUNT],
    crumbs: Vec<Crumb>,
    shards: Vec<Shard>,
    pub news: Vec<News>,
    /// The lamp is broken.
    pub dark: bool,
    seed: u32,
}
impl Props {
    pub fn new() -> Props {
        let all = Prop::ALL.map(|p| {
            let (at, half) = (p.home(), p.half());
            Body {
                at,
                v: (0.0, 0.0),
                turn: 0.0,
                spin: 0.0,
                rock: 0.0,
                rocks: 0.0,
                // The bowl slides away a few times, and then it has had enough.
                hold: if p == Bowl { 1.7 } else { p.hold() },
                loose: false,
                floor: if p == Block2 {
                    Block0.home().1 - half.1
                } else if p.place() == Place::Floor {
                    at.1 - half.1
                } else {
                    2.0 + (p as u8 as f32 * 2.7) % 8.0
                },
                shade: 1.0,
                hit: 0.0,
                crashed: false,
                bounced: false,
                still: true,
                broken: false,
            }
        });
        Props { all, crumbs: vec![], shards: vec![], news: vec![], dark: false, seed: 77 }
    }
    fn chance(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (self.seed >> 16 & 1023) as f32 / 1023.0
    }
    pub fn moving(&self) -> bool {
        self.all.iter().any(|b| !b.still) || self.shards.iter().any(|s| !s.still)
    }
    #[cfg(test)]
    pub fn touched(&self, p: Prop) -> bool {
        !self.all[p as usize].still || self.all[p as usize].loose
    }
    /// All that is still in one piece.
    pub fn seen(&self) -> [Option<Seen>; COUNT] {
        Prop::ALL.map(|p| {
            let b = &self.all[p as usize];
            (!b.broken).then(|| Seen { what: p, at: b.at, half: p.half(), on: (!b.loose).then(|| p.place()) })
        })
    }

    /// A paw comes to `at`, moving to the side `way`. The nearest thing within `reach` gets it.
    pub fn paw(&mut self, at: (f32, f32), way: f32, force: f32, reach: f32) -> Option<Prop> {
        for i in 0..self.shards.len() {
            let luck = self.chance();
            let s = &mut self.shards[i];
            if (s.at.0 - at.0).hypot(s.at.1 - at.1) < reach + 2.0 {
                let light = if bits().0[s.bit].piece.is_some() { 1.0 } else { 0.4 };
                s.v = (s.v.0 + way * force * light * (110.0 + 130.0 * luck), s.v.1 + force * light * 130.0 * luck);
                (s.spin, s.still) = (s.spin + way * force * light * 9.0, false);
            }
        }
        let far = |p: &Prop| {
            let (b, h) = (&self.all[*p as usize], p.half());
            // The leaves count, too.
            let up = if p.potted() && !b.loose { h.1 * 1.6 } else { h.1 };
            ((b.at.0 - at.0).abs() - h.0).max(0.0).hypot(((b.at.1 - at.1).abs() - up).max(0.0))
        };
        // Of two that it touches, the one right below the paw.
        let near = |p: &Prop| far(p) + (self.all[*p as usize].at.0 - at.0).abs() * 0.1;
        let p = Prop::ALL.into_iter().filter(|p| !self.all[*p as usize].broken && self.all[*p as usize].hit <= 0.0 && far(p) < reach).min_by(|a, b| near(a).total_cmp(&near(b)))?;
        self.push(p, way, force);
        Some(p)
    }
    /// Something heavy lands at `at`. What stands there jumps, and what is right below it makes room.
    pub fn thud(&mut self, at: (f32, f32), force: f32) {
        for p in Prop::ALL {
            let b = self.all[p as usize];
            let bottom = if b.loose { b.floor } else { b.at.1 - p.half().1 };
            let d = b.at.0 - at.0;
            if b.broken || (bottom - at.1).abs() > 13.0 || d.abs() > p.half().0 + 30.0 || p.place() == Place::Hung && !b.loose {
                continue;
            }
            let way = if d < 0.0 { -1.0 } else { 1.0 };
            if d.abs() < p.half().0 + 7.0 && p != Carton {
                self.push(p, way, force);
            } else {
                let b = &mut self.all[p as usize];
                (b.rocks, b.still) = (b.rocks + way * force * 1.6, false);
            }
        }
    }
    pub fn push(&mut self, p: Prop, way: f32, force: f32) {
        let luck = self.chance();
        let b = &mut self.all[p as usize];
        if b.broken {
            return;
        }
        (b.hit, b.still) = (0.14, false);
        let f = force / p.heavy();
        if b.loose || p.hold() == 0.0 {
            b.loose = true;
            b.v.0 += way * f * (210.0 + 90.0 * luck);
            b.v.1 += f * if p == Bowl { 40.0 } else { 150.0 };
            b.spin += way * f * 7.0;
            if p == Bowl {
                b.hold -= force;
                if b.hold <= 0.0 {
                    // Up in the air with it.
                    (b.v.1, b.spin) = (b.v.1.max(230.0), way * 5.0);
                }
            }
            return;
        }
        b.hold -= force;
        b.rocks += way
            * force
            * match p {
                Doll => 9.0,
                // From above: the other way round.
                Bob => -16.0,
                Portrait => -5.0,
                Carton => 1.6,
                _ => 4.5,
            };
        if p == Doll {
            b.v.0 += way * force * 34.0;
        } else if matches!(p.place(), Place::On(_)) {
            b.at.0 += way * force * 2.0;
        }
        if b.hold <= 0.0 {
            b.loose = true;
            // There is a wall on the other side of the plant.
            let way = if p == Fern { 1.0 } else { way };
            (b.turn, b.rock, b.rocks) = (b.turn + b.rock, 0.0, 0.0);
            (b.v, b.spin) = match p {
                Fern => ((way * 26.0, 20.0), way * 3.6),
                Portrait => ((way * 18.0, 0.0), way * 0.9),
                Bob => ((way * 90.0, 40.0), way * 8.0),
                _ => ((way * (22.0 + 40.0 * luck), 70.0), way * (2.2 + 3.0 * luck)),
            };
            self.news.push(News::Fell(p, b.at.0, b.at.1));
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
            self.shards.iter_mut().filter(|s| !s.still).for_each(|s| s.step(dt / n));
            for c in &mut self.crumbs {
                if c.at.1 > c.floor {
                    c.v.1 -= GRAVITY * dt / n;
                    c.at = (c.at.0 + c.v.0 * dt / n, (c.at.1 + c.v.1 * dt / n).max(c.floor));
                }
            }
        }
    }
    fn one(&mut self, p: Prop, dt: f32) {
        let half = p.half();
        let b = &mut self.all[p as usize];
        b.hit -= dt;
        let away = b.loose || (b.at.0 - p.home().0).abs() > 4.0;
        if away {
            b.shade = (b.shade - dt * 7.0).max(0.0);
        }
        if !b.loose {
            let (pull, drag) = match p {
                Doll => (46.0, 1.1),
                Bob => (90.0, 1.0),
                Portrait => (60.0, 1.9),
                _ => (300.0, 9.0),
            };
            b.rocks -= (b.rock * pull + b.rocks * drag) * dt;
            b.rock = (b.rock + b.rocks * dt).clamp(-1.25, 1.25);
            b.at.0 += b.v.0 * dt;
            b.v.0 *= (-dt * 3.0).exp();
            let (l, r) = p.range();
            if p == Doll && !(l + half.0..r - half.0).contains(&b.at.0) {
                (b.at.0, b.v.0) = (b.at.0.clamp(l + half.0, r - half.0), -b.v.0 * 0.5);
            }
            if b.rock.abs() < 0.004 && b.rocks.abs() < 0.02 && b.v.0.abs() < 1.0 && b.hit <= 0.0 && (!away || b.shade <= 0.0) {
                (b.rock, b.rocks, b.v.0, b.still) = (0.0, 0.0, 0.0, true);
            }
            return;
        }
        b.v.1 -= GRAVITY * dt;
        b.at = (b.at.0 + b.v.0 * dt, b.at.1 + b.v.1 * dt);
        b.turn += b.spin * dt;
        let high = if p.round() { half.1 } else { b.turn.cos().abs() * half.1 + b.turn.sin().abs() * half.0 };
        // Off the chest, to the nearer side.
        if !b.bounced && b.v.1 < 0.0 && (CHEST.0..CHEST.1).contains(&b.at.0) && b.at.1 - high < CHEST.2 && b.at.1 > CHEST.2 {
            let way = if b.at.0 < (CHEST.0 + CHEST.1) / 2.0 { -1.0 } else { 1.0 };
            (b.bounced, b.v, b.spin) = (true, (way * 85.0, 130.0), way * 5.0);
        }
        // Hung or set higher up, it can come down anywhere between the walls; on the floor it has less room.
        let (l, r) = if p == Portrait { (150.0, 285.0) } else { p.range() };
        let wide = if p.round() { half.0 } else { half.0.min(half.1) };
        if b.at.0 < l + wide || b.at.0 > r - wide {
            b.at.0 = b.at.0.clamp(l + wide, r - wide);
            (b.v.0, b.spin) = (-b.v.0 * 0.45, -b.spin * 0.5);
        }
        let low = b.floor + high;
        let mut crash = None;
        if b.at.1 <= low {
            b.at.1 = low;
            let speed = -b.v.1;
            // The large pot does not fall far. It breaks when it lies down.
            if p.brittle() && if p == Fern { b.turn.abs() > 1.0 } else { speed > 120.0 } {
                return self.shatter(p, speed);
            }
            if speed > 150.0 && !b.crashed {
                b.crashed = true;
                crash = Some((b.at.0, b.floor));
            }
            b.v.1 = if speed > 55.0 { speed * if p == Ball { 0.6 } else { 0.3 } } else { 0.0 };
            if p.round() {
                b.v.0 *= (-dt * if p == Lamp { 1.6 } else { 0.8 }).exp();
                b.spin = b.v.0 / half.0;
            } else {
                b.v.0 *= (-dt * 5.0).exp();
                // It tips over to the side it leans to.
                let to = match p {
                    Block0 | Block1 | Block2 => (b.turn / FRAC_PI_2).round() * FRAC_PI_2,
                    Bowl => 0.0,
                    Portrait => (b.turn / PI).round() * PI,
                    _ => ((b.turn - FRAC_PI_2) / PI).round() * PI + FRAC_PI_2,
                };
                b.spin += ((to - b.turn) * 130.0 - b.spin * 13.0) * dt;
                if (to - b.turn).abs() < 0.01 && b.spin.abs() < 0.1 {
                    (b.turn, b.spin) = (to, 0.0);
                }
            }
            if b.v.1 == 0.0 && b.v.0.abs() < 2.0 && b.spin.abs() < 0.2 && b.shade <= 0.0 && b.hit <= 0.0 && (p.round() || b.spin == 0.0) {
                (b.v, b.spin, b.still) = ((0.0, 0.0), 0.0, true);
            }
        }
        if let Some((x, y)) = crash {
            self.news.push(News::Crash(p, x, y));
        }
        // Without its neighbours below it the block on top comes down.
        if p == Block0 || p == Block1 {
            let top = &self.all[Block2 as usize];
            let gone = (self.all[p as usize].at.0 - p.home().0).abs() > 5.0;
            if !top.loose && gone {
                self.push(Block2, if p == Block0 { -1.0 } else { 1.0 }, 0.18);
            }
        }
    }

    /// All its pieces fly apart from where they were in it.
    fn shatter(&mut self, p: Prop, speed: f32) {
        let b = self.all[p as usize];
        let (home, (s, c)) = (p.home(), b.turn.sin_cos());
        let hard = (speed / 420.0).clamp(0.45, 1.0);
        for (bit, of) in bits().0.iter().enumerate().filter(|x| x.1.what == p) {
            let (x, y) = (of.mid.0 - home.0, of.mid.1 - home.1);
            let (x, y) = (x * c + y * s, y * c - x * s);
            let away = x.hypot(y).max(1.0);
            let light = if of.piece.is_some() { 1.0 } else { 0.35 };
            let fast = (90.0 + 110.0 * self.chance()) * hard * light;
            let v = (b.v.0 * 0.5 + x / away * fast + (self.chance() - 0.5) * 60.0 * light, (70.0 + 130.0 * self.chance()) * hard * light + y / away * fast * 0.4);
            let floor = if of.piece.is_some() { (b.floor - 5.0 + self.chance() * 9.0).max(-4.0) } else { b.floor };
            let spin = if of.piece.is_some() { (self.chance() - 0.5) * 22.0 } else { b.spin * 0.5 };
            self.shards.push(Shard { bit, at: (b.at.0 + x, (b.at.1 + y).max(floor)), v, turn: b.turn, spin, floor, still: false });
        }
        let mut bits: Vec<(u32, bool)> = (0..if p == Fern { 18 } else { 12 }).map(|i| (p.dust()[(i % 3 == 2) as usize], true)).collect();
        if p.potted() {
            bits.extend((0..if p == Fern { 26 } else { 14 }).map(|i| (if i % 3 == 0 { 0x4a3120 } else { 0x5e402a }, false)));
        }
        for (c, sharp) in bits {
            let v = ((self.chance() - 0.5) * 260.0 * hard, 50.0 + self.chance() * 170.0 * hard);
            let turn = sharp.then(|| self.chance() * 6.0);
            let at = (b.at.0 + (self.chance() - 0.5) * p.half().0, b.floor + 6.0);
            let crumb = Crumb { at, v, floor: b.floor - 5.0 + self.chance() * 9.0, size: 0.8 + self.chance() * 1.4, c, turn };
            self.crumbs.push(crumb);
        }
        self.dark |= p == Lamp;
        self.news.push(News::Crash(p, b.at.0, b.floor));
        let b = &mut self.all[p as usize];
        (b.broken, b.still, b.shade, b.v) = (true, true, 0.0, (0.0, 0.0));
    }

    /// The left upper corner of the room is at `left`, `top` dots.
    pub fn paint(&self, pen: &Pen, a: &Sheets, left: f32, top: f32, k: f32) {
        let spot = |x: f32, y: f32| (left + (x - LEFT) * k, top + (TOP - y) * k);
        let (Some(loose), Some(shades)) = (pen.sheet(a.loose.0, a.loose.1, &a.loose.2), pen.sheet(a.shades.0, a.shades.1, &a.shades.2)) else { return };
        let (cells, shaded) = (cells(Prop::frame).0, cells(Prop::shade_frame).0);
        for p in Prop::ALL.into_iter().filter(|p| !self.all[*p as usize].broken) {
            let b = &self.all[p as usize];
            if p != Ball && b.shade > 0.0 {
                let ((x, y, w, h), c) = (p.shade_frame(), shaded[p as usize]);
                let at = spot(x, y);
                let from = bx(c.0.mul_add(SHADE, 0.0).round(), (c.1 * SHADE).round(), w * SHADE, h * SHADE);
                pen.piece(&shades, from, bx(at.0, at.1, w * k, h * k), b.shade);
            }
            if p == Ball || b.shade < 1.0 {
                let line = if b.loose || p == Ball { b.floor } else { b.at.1 - p.half().1 };
                let up = (b.at.1 - p.half().1.min(p.half().0) - line).max(0.0);
                let (x, y) = spot(b.at.0 + 1.5, line + 1.0);
                let wide = (b.turn.cos().abs() * p.half().0 + b.turn.sin().abs() * p.half().1) * 1.25 + 2.0;
                let dense = 0.34 * (1.0 - up / 70.0).clamp(0.0, 1.0) * if p == Ball { 1.0 } else { 1.0 - b.shade };
                pen.haze(x, y, wide * k, (2.6 + wide * 0.16) * k, Ink(0x000000, dense));
            }
        }
        for s in &self.shards {
            let half = bits().0[s.bit].half;
            let up = (s.at.1 - half.1 - s.floor).max(0.0);
            let (x, y) = spot(s.at.0 + 1.0, s.floor + 0.6);
            pen.haze(x, y, (half.0 * 1.3 + 1.0) * k, (1.6 + half.0 * 0.2) * k, Ink(0x000000, 0.34 * (1.0 - up / 50.0).clamp(0.0, 1.0)));
        }
        for c in &self.crumbs {
            let (x, y) = spot(c.at.0, c.at.1);
            let dim = |c: u32| [16, 8, 0].iter().fold(0, |sum, s| sum | (((c >> s & 255) as f32 * a.light.min(0.94)) as u32) << s);
            let r = c.size * k;
            match c.turn {
                None => pen.oval(x, y, r * 1.2, r, ink(dim(c.c))),
                Some(t) => {
                    // Splinters, with a little light on the edge.
                    let p = |a: f32, l: f32| (x + (t + a).cos() * r * l, y + (t + a).sin() * r * l * 0.7);
                    pen.fill(&[p(0.0, 2.0), p(2.3, 1.2), p(4.0, 1.4)], ink(dim(c.c)));
                }
            }
        }
        // What lies nearer comes later. Pieces come after what is whole.
        let mut order: Vec<(f32, Result<Prop, &Shard>)> = Prop::ALL
            .into_iter()
            .filter(|p| !self.all[*p as usize].broken)
            .map(|p| (if self.all[p as usize].loose || p.place() == Place::Floor { self.all[p as usize].floor } else { 1e3 }, Ok(p)))
            .collect();
        order.extend(self.shards.iter().map(|s| (s.floor, Err(s))));
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, p) in order {
            let p = match p {
                Ok(p) => p,
                Err(s) => {
                    let of = &bits().0[s.bit];
                    let (w, h, dots) = &a.bits[s.bit];
                    let Some(picture) = pen.sheet(*w, *h, dots) else { continue };
                    let ((x, y), (sin, cos)) = (spot(s.at.0, s.at.1), s.turn.sin_cos());
                    let m = Matrix3x2 { M11: cos * k, M12: sin * k, M21: -sin * k, M22: cos * k, M31: x, M32: y };
                    let to = bx(of.frame.0 - of.mid.0, of.mid.1 - of.frame.1, of.frame.2, of.frame.3);
                    pen.with(m, |pen| pen.piece(&picture, bx(0.0, 0.0, *w as f32, *h as f32), to, 1.0));
                    continue;
                }
            };
            let b = &self.all[p as usize];
            let half = p.half();
            // Rolls about its middle, rocks about its foot, or swings from its nail.
            let (pivot, shift) = match p {
                _ if b.loose => (0.0, 0.0),
                Doll => (0.0, b.rock * half.0),
                Portrait => (-half.1 - 1.0, 0.0),
                Bob => (-9.9, 0.0),
                _ => (half.1, 0.0),
            };
            let (x, y) = spot(b.at.0 + shift, b.at.1);
            if p == Ball {
                pen.at(x, y, k, |pen| toys::beach(pen, half.0, b.turn, a.light));
                continue;
            }
            let ((fx, fy, w, h), c, home) = (p.frame(), cells[p as usize], p.home());
            let (s, co) = (b.turn + b.rock).sin_cos();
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
            assert!(p.all.iter().all(|b| b.at.0.is_finite() && b.at.1.is_finite() && b.turn.is_finite() && b.at.0.abs() < 300.0 && b.at.1 > 0.0));
            assert!(p.shards.iter().all(|s| s.at.0.abs() < 290.0 && s.at.1 > -6.0 && s.turn.is_finite()));
        }
    }
    #[test]
    fn everything_can_be_moved_and_comes_to_rest() {
        for way in [-1.0, 1.0] {
            for p in Prop::ALL {
                let mut all = Props::new();
                assert!(!all.moving());
                for _ in 0..12 {
                    all.push(p, way, 0.5);
                    assert!(all.moving() || all.all[p as usize].broken);
                    run(&mut all, 0.4);
                }
                run(&mut all, 14.0);
                let b = &all.all[p as usize];
                assert!(!all.moving(), "{p:?} never rests: {b:?}");
                assert_eq!(b.loose, !matches!(p, Carton | Doll), "{p:?}");
                assert_eq!(b.broken, p.brittle(), "{p:?}");
                assert_eq!(all.shards.is_empty(), !p.brittle());
                if b.loose && !b.broken {
                    assert!(b.at.1 - p.half().0.max(p.half().1) <= b.floor + 0.1, "{p:?} hangs in the air: {b:?}");
                }
            }
        }
    }
    #[test]
    fn a_shelf_can_be_cleared_with_paws_alone() {
        let mut all = Props::new();
        for _ in 0..60 {
            if let Some(p) = all.seen().into_iter().flatten().find(|s| s.on == Some(Place::On(Spot::Shelf))) {
                all.paw((p.at.0 - 14.0, p.at.1), 1.0, 0.4, 14.0);
            }
            run(&mut all, 0.3);
        }
        run(&mut all, 8.0);
        assert!(all.seen().iter().flatten().all(|s| s.on != Some(Place::On(Spot::Shelf))));
        assert!(all.dark && !all.crumbs.is_empty());
        let crashed = all.news.iter().filter(|n| matches!(n, News::Crash(..))).count();
        assert!(crashed >= 7, "{crashed}");
    }
    #[test]
    fn the_tower_comes_down_from_below() {
        let mut all = Props::new();
        all.paw((0.0, 12.0), 1.0, 0.5, 10.0);
        run(&mut all, 5.0);
        assert!(Prop::BLOCKS.iter().filter(|b| all.all[**b as usize].loose).count() >= 2);
        assert!(all.all[Block2 as usize].at.1 < 20.0);
    }
    #[test]
    fn a_leap_shakes_only_what_stands_there() {
        let mut all = Props::new();
        all.thud((-95.0, 128.0), 0.4);
        assert!(!all.all[Cactus as usize].loose && all.all[Ball as usize].still);
        all.thud((-75.0, 128.0), 0.4);
        assert!(!all.all[Cactus as usize].still);
    }
    #[test]
    fn one_can_still_kick_the_pieces() {
        let mut all = Props::new();
        (0..4).for_each(|_| all.push(Cactus, 1.0, 0.5));
        run(&mut all, 6.0);
        assert!(!all.moving() && all.all[Cactus as usize].broken && all.seen()[Cactus as usize].is_none());
        let was: Vec<f32> = all.shards.iter().map(|s| s.at.0).collect();
        assert!(was.len() > 5 && all.shards.iter().filter(|s| (s.at.0 - was[0]).abs() > 5.0).count() > 2, "{was:?}");
        assert!(all.crumbs.iter().all(|c| c.at.1 <= c.floor));
        all.paw((was[2], 5.0), 1.0, 0.5, 14.0);
        run(&mut all, 16.0);
        let now: Vec<f32> = all.shards.iter().map(|s| s.at.0).collect();
        assert!(!all.moving() && now.iter().zip(&was).any(|(s, w)| *s > w + 4.0), "{was:?} {now:?} {:?}", all.shards);
        // The next time the room opens it is whole.
        assert!(Props::new().seen().iter().all(|s| s.is_some()));
    }
    #[test]
    fn cells_do_not_overlap() {
        let (all, size) = bits();
        for (i, a) in all.iter().enumerate() {
            assert!(a.cell.0 + a.frame.2 <= size.0 && a.cell.1 + a.frame.3 <= size.1);
            assert!(all[..i].iter().all(|b| a.cell.1 > b.cell.1 || a.cell.0 >= b.cell.0 + b.frame.2), "{:?} {:?}", a.what, a.piece);
        }
        for of in [Prop::frame as fn(Prop) -> _, Prop::shade_frame] {
            let (c, size) = cells(of);
            for (i, a) in Prop::ALL.iter().enumerate() {
                let (.., w, h) = of(*a);
                assert!(c[i].0 + w <= size.0 && c[i].1 + h <= size.1);
                for (j, b) in Prop::ALL.iter().enumerate().skip(i + 1) {
                    let (.., bw, bh) = of(*b);
                    assert!(c[i].0 + w <= c[j].0 || c[j].0 + bw <= c[i].0 || c[i].1 + h <= c[j].1 || c[j].1 + bh <= c[i].1, "{a:?} {b:?}");
                }
            }
        }
    }
}
