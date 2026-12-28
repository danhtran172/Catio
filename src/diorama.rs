//! The playroom: a little box without a front, modelled from round shapes and lit like a thing on a table. It takes too
//! long to do while the program runs, so `--draw` puts it into `res`, once by day and once by night.
//!
//! x goes to the right, y up, z towards you. The eye looks down as far as it does on the cat, so both fit together.
use crate::cat::ABOVE;
use crate::solid::{blend, noise, Rgb, V};

/// What the picture covers, in units of the interface. The origin is where a cat in the middle of the room has its paws.
pub const LEFT: f32 = -314.0;
pub const WIDE: f32 = 628.0;
pub const TOP: f32 = 262.0;
pub const HIGH: f32 = 300.0;

#[derive(Clone, Copy)]
enum Shape {
    Block(V, f32),
    /// A disc or post: half its height, its radius, and how round its edges are.
    Post(f32, f32, f32),
    Ball(f32),
    Egg(V),
    Stick(V, f32, f32),
}
#[derive(Clone, Copy, PartialEq)]
enum Of {
    Paint(u32),
    /// Shines like glazed clay.
    Glaze(u32),
    Cloth(u32),
    Wall,
    Boards,
    Rug,
    Rope,
    Cushion,
    Chest,
    Sky,
    Lamp,
    Print,
}
#[derive(Clone, Copy)]
struct Thing {
    at: V,
    shape: Shape,
    /// Turned about the upright, then leaned over to the right.
    turn: f32,
    lean: f32,
    of: Of,
}
impl Thing {
    fn new(at: V, shape: Shape, of: Of) -> Thing {
        Thing { at, shape, turn: 0.0, lean: 0.0, of }
    }
    fn inner(&self, p: V) -> V {
        let q = p - self.at;
        let (s, c) = self.turn.sin_cos();
        let q = V(q.0 * c + q.2 * s, q.1, q.2 * c - q.0 * s);
        let (s, c) = self.lean.sin_cos();
        V(q.0 * c - q.1 * s, q.0 * s + q.1 * c, q.2)
    }
    fn far(&self, p: V) -> f32 {
        let q = self.inner(p);
        match self.shape {
            Shape::Block(h, r) => {
                let d = V(q.0.abs() - h.0 + r, q.1.abs() - h.1 + r, q.2.abs() - h.2 + r);
                V(d.0.max(0.0), d.1.max(0.0), d.2.max(0.0)).len() + d.0.max(d.1).max(d.2).min(0.0) - r
            }
            Shape::Post(h, wide, r) => {
                let d = (q.0.hypot(q.2) - wide + r, q.1.abs() - h + r);
                d.0.max(0.0).hypot(d.1.max(0.0)) + d.0.max(d.1).min(0.0) - r
            }
            Shape::Ball(r) => q.len() - r,
            Shape::Egg(e) => {
                let k = V(q.0 / e.0, q.1 / e.1, q.2 / e.2).len();
                let g = V(q.0 / (e.0 * e.0), q.1 / (e.1 * e.1), q.2 / (e.2 * e.2)).len();
                if g < 1e-5 {
                    -e.0.min(e.1).min(e.2)
                } else {
                    k * (k - 1.0) / g
                }
            }
            Shape::Stick(b, r0, r1) => {
                let h = (q.dot(b) / b.dot(b)).clamp(0.0, 1.0);
                (q - b * h).len() - (r0 + (r1 - r0) * h)
            }
        }
    }
    fn reach(&self) -> f32 {
        match self.shape {
            Shape::Block(h, _) => h.len(),
            Shape::Post(h, r, _) => h.hypot(r),
            Shape::Ball(r) => r,
            Shape::Egg(e) => e.0.max(e.1).max(e.2),
            Shape::Stick(b, r0, r1) => b.len() + r0.max(r1),
        }
    }
}

/// The furniture is made for a cat of the ordinary size, the same as on the bar: this much smaller than it is modelled.
pub const SMALL: f32 = 0.7;
const CHEST_SMALL: f32 = 0.8;
fn shrink(things: &mut [Thing], about: V, k: f32) {
    for t in things {
        t.at = about + (t.at - about) * k;
        t.shape = match t.shape {
            Shape::Block(h, r) => Shape::Block(h * k, r * k),
            Shape::Post(h, r, e) => Shape::Post(h * k, r * k, e * k),
            Shape::Ball(r) => Shape::Ball(r * k),
            Shape::Egg(e) => Shape::Egg(e * k),
            Shape::Stick(b, r0, r1) => Shape::Stick(b * k, r0 * k, r1 * k),
        };
    }
}

/// The hole in the back wall.
const PANE: (V, f32, f32) = (V(-78.0, 152.0, -100.0), 52.0, 41.0);
const SHELF: V = V(82.0, 142.0, -83.0);

pub struct Diorama {
    all: Vec<(Thing, f32)>,
    night: bool,
}

impl Diorama {
    pub fn new(night: bool) -> Diorama {
        use Of::*;
        use Shape::*;
        let mut v: Vec<Thing> = vec![];
        macro_rules! put {
            ($x:expr, $y:expr, $z:expr, $s:expr, $of:expr) => {
                v.push(Thing::new(V($x, $y, $z), $s, $of))
            };
        }
        // The box itself.
        put!(0.0, 118.0, -100.0, Block(V(300.0, 118.0, 6.0), 3.0), Wall);
        for x in [-304.0, 304.0] {
            put!(x, 112.0, -62.0, Block(V(6.0, 124.0, 44.0), 4.0), Paint(0xf2e3c6));
        }
        put!(0.0, -20.0, -15.0, Block(V(310.0, 20.0, 92.0), 5.0), Boards);
        put!(0.0, 238.0, -100.0, Block(V(300.0, 3.5, 8.0), 3.0), Paint(0xf2e3c6));
        put!(0.0, 54.0, -92.0, Block(V(298.0, 2.4, 3.0), 1.6), Paint(0xf2e3c6));
        put!(0.0, 5.0, -92.0, Block(V(298.0, 5.0, 3.0), 1.6), Paint(0xf2e3c6));
        // The window.
        let (w, wx, wy) = PANE;
        put!(w.0, w.1, -109.0, Block(V(wx + 6.0, wy + 6.0, 1.0), 0.0), Sky);
        for s in [-1.0, 1.0] {
            put!(w.0 + s * (wx + 1.0), w.1, -95.0, Block(V(4.0, wy + 5.0, 5.0), 2.0), Paint(0xfbf1dc));
            put!(w.0, w.1 + s * (wy + 1.0), -95.0, Block(V(wx + 5.0, 4.0, 5.0), 2.0), Paint(0xfbf1dc));
        }
        put!(w.0, w.1, -99.0, Block(V(1.9, wy, 2.4), 1.0), Paint(0xfbf1dc));
        put!(w.0, w.1 + 6.0, -99.0, Block(V(wx, 1.9, 2.4), 1.0), Paint(0xfbf1dc));
        put!(w.0, w.1 - wy - 6.0, -86.0, Block(V(wx + 11.0, 3.0, 12.0), 2.0), Paint(0xfbf1dc));
        // Curtains: rolls of cloth side by side, held in the middle.
        for s in [-1.0f32, 1.0] {
            for i in 0..5 {
                let k = i as f32;
                let (top, mid) = (w.0 + s * (wx - 12.0 + k * 6.6), w.0 + s * (wx + 8.0 + k * 2.4));
                put!(top, w.1 + wy + 9.0, -88.0, Stick(V(mid - top, -52.0, 1.0), 4.4, 3.0), Cloth(0xe9785c));
                put!(mid, w.1 + wy - 43.0, -87.0, Stick(V(s * (k - 1.5) * 1.5, -44.0, 0.0), 3.0, 4.4), Cloth(0xe9785c));
            }
            put!(w.0 + s * (wx + 13.0), w.1 + wy - 43.0, -86.0, Block(V(9.5, 2.4, 5.6), 2.2), Cloth(0xf7c948));
        }
        put!(w.0 - wx - 32.0, w.1 + wy + 12.0, -88.0, Stick(V(wx * 2.0 + 64.0, 0.0, 0.0), 2.0, 2.0), Paint(0x8a5a33));
        for s in [-1.0, 1.0] {
            put!(w.0 + s * (wx + 33.0), w.1 + wy + 12.0, -88.0, Ball(4.4), Paint(0x8a5a33));
        }
        // A cactus on the sill.
        put!(w.0 + 27.0, w.1 - wy + 3.0, -84.0, Post(5.0, 6.5, 1.5), Glaze(0xf4f0e6));
        put!(w.0 + 27.0, w.1 - wy + 15.0, -84.0, Egg(V(6.0, 10.0, 6.0)), Paint(0x5f9b5a));
        put!(w.0 + 32.0, w.1 - wy + 14.0, -84.0, Stick(V(5.0, 5.0, 0.0), 2.3, 2.6), Paint(0x5f9b5a));
        put!(w.0 + 27.0, w.1 - wy + 25.5, -83.0, Ball(2.3), Paint(0xf28aa0));

        // The shelf, with books, a lamp and a plant that hangs down.
        let s = SHELF;
        put!(s.0, s.1, s.2, Block(V(56.0, 2.8, 13.0), 1.6), Paint(0xa86f3f));
        for x in [-40.0, 40.0] {
            put!(s.0 + x, s.1 - 6.0, s.2 - 5.0, Block(V(2.0, 6.0, 8.0), 1.4), Paint(0x8a5a33));
        }
        for (i, (h, c)) in [(15.0, 0xe9785c), (17.5, 0xf7c948), (13.5, 0x3f7f8c), (16.5, 0xf4efe2), (14.5, 0x7a5aa0)].into_iter().enumerate() {
            put!(s.0 - 45.0 + i as f32 * 6.6, s.1 + 2.8 + h, s.2, Block(V(3.0, h, 9.0), 1.0), Paint(c));
        }
        put!(s.0 + 2.0, s.1 + 5.0, s.2, Post(2.4, 8.0, 1.5), Paint(0x8a5a33));
        put!(s.0 + 2.0, s.1 + 17.5, s.2, Ball(11.0), Lamp);
        put!(s.0 + 38.0, s.1 + 9.5, s.2, Post(7.0, 9.0, 2.0), Glaze(0x3f7f8c));
        for (x, y, z) in
            [(0.0, 0.0, 0.0), (-6.0, 1.0, 5.0), (6.0, 1.0, 4.0), (10.0, -6.0, 7.0), (12.0, -15.0, 8.0), (13.5, -24.0, 8.0), (-9.0, -5.0, 8.0), (-10.5, -14.0, 9.0), (2.0, 5.0, 2.0), (13.0, -32.0, 8.0)]
        {
            put!(s.0 + 38.0 + x, s.1 + 18.0 + y, s.2 + z, Egg(V(5.2, 4.2, 3.6)), Paint(0x6fae62));
        }
        // A portrait of somebody's paw.
        put!(192.0, 168.0, -92.0, Block(V(24.0, 21.0, 2.4), 1.6), Paint(0x8a5a33));
        put!(192.0, 168.0, -90.4, Block(V(20.0, 17.0, 1.6), 0.6), Print);

        // A plant in the corner.
        let mut leaves: Vec<Thing> = vec![];
        put!(-266.0, 13.0, -66.0, Post(13.0, 16.0, 3.0), Glaze(0xf4f0e6));
        put!(-266.0, 25.0, -66.0, Post(2.4, 17.6, 2.0), Glaze(0xf4f0e6));
        for (i, (x, y)) in [(-14.0, 58.0), (-4.0, 74.0), (9.0, 66.0), (19.0, 46.0), (-22.0, 38.0), (4.0, 50.0)].into_iter().enumerate() {
            let z = [2.0, -6.0, -2.0, 4.0, 5.0, 10.0][i];
            put!(-266.0, 24.0, -66.0, Stick(V(x, y - 14.0, z), 1.3, 0.9), Paint(0x4f8a4c));
            leaves.push(Thing { lean: (x / y).atan(), ..Thing::new(V(-266.0 + x, 24.0 + y - 6.0, -66.0 + z), Egg(V(8.0, 17.0, 3.2)), Paint(if i % 2 == 0 { 0x5f9b5a } else { 0x79b46a })) });
        }

        // Where to lie: a fat round cushion.
        let from = v.len();
        put!(-212.0, 8.0, 0.0, Post(8.2, 52.0, 7.6), Cushion);
        put!(-212.0, 1.8, 0.0, Post(1.8, 54.0, 1.8), Cloth(0xfbf1dc));
        shrink(&mut v[from..], V(-212.0, 0.0, 0.0), SMALL);
        // Where to eat.
        let from = v.len();
        put!(-111.0, 4.6, -4.0, Post(4.6, 15.0, 3.0), Glaze(0xf4f0e6));
        put!(-111.0, 7.6, -4.0, Post(1.8, 12.0, 1.4), Paint(0xa4622f));
        shrink(&mut v[from..], V(-111.0, 0.0, -4.0), SMALL);
        // The rug.
        put!(-22.0, 0.6, 6.0, Post(1.4, 64.0, 1.3), Rug);

        // Where to climb.
        let from = v.len();
        put!(216.0, 3.6, -4.0, Block(V(80.0, 3.6, 42.0), 3.4), Cloth(0x3f7f8c));
        put!(180.0, 30.0, -2.0, Post(26.0, 8.4, 1.0), Rope);
        put!(256.0, 60.0, -6.0, Post(56.0, 9.0, 1.0), Rope);
        put!(180.0, 56.8, 0.0, Post(5.0, 39.0, 4.6), Cloth(0x3f7f8c));
        put!(254.0, 116.8, 0.0, Post(5.0, 41.0, 4.6), Cloth(0x3f7f8c));
        put!(222.0, 112.0, 12.0, Stick(V(0.0, -9.0, 0.0), 0.7, 0.7), Paint(0xf4efe2));
        put!(222.0, 97.0, 12.0, Ball(7.0), Cloth(0xf7c948));

        shrink(&mut v[from..], V(250.0, 0.0, -4.0), SMALL);

        // The chest of toys, open, with what looks out of it.
        let from = v.len();
        let plant = leaves.len();
        for (x, z, hx, hz) in [(0.0, 18.0, 36.0, 3.0), (0.0, -18.0, 36.0, 3.0), (-33.0, 0.0, 3.0, 20.0), (33.0, 0.0, 3.0, 20.0)] {
            put!(70.0 + x, 17.0, -62.0 + z, Block(V(hx, 17.0, hz), 1.8), Chest);
        }
        put!(70.0, 8.0, -62.0, Block(V(33.0, 7.0, 18.0), 0.5), Paint(0x7a3424));
        put!(54.0, 32.0, -60.0, Ball(12.5), Cloth(0xf7c948));
        put!(76.0, 30.0, -58.0, Egg(V(9.0, 9.0, 7.0)), Cloth(0x9a9aa8));
        put!(70.0, 38.0, -57.0, Ball(4.2), Cloth(0xb7b7c4));
        put!(83.0, 38.0, -57.0, Ball(4.2), Cloth(0xb7b7c4));
        put!(92.0, 22.0, -64.0, Stick(V(15.0, 46.0, 0.0), 1.2, 1.0), Paint(0x8a5a33));
        for (x, y, c) in [(-4.0, 6.0, 0xf28aa0), (4.0, 8.0, 0x6fc1c9), (10.0, 3.0, 0xf7c948)] {
            leaves.push(Thing { lean: x * 0.06, ..Thing::new(V(107.0 + x, 70.0 + y, -64.0), Egg(V(3.6, 10.0, 2.4)), Cloth(c)) });
        }
        for t in [&mut v[from..], &mut leaves[plant..]] {
            shrink(t, V(70.0, 0.0, -62.0), CHEST_SMALL);
        }
        v.append(&mut leaves);
        Diorama { all: v.into_iter().map(|t| (t, t.reach())).collect(), night }
    }

    /// The nearest of `among`, and how far it is.
    fn near(&self, among: &[u16], p: V) -> (f32, usize) {
        let mut best = (1e3f32, 0);
        for &i in among {
            let (t, reach) = &self.all[i as usize];
            let stick = matches!(t.shape, Shape::Stick(..));
            if !stick && (p - t.at).len() - reach > best.0 {
                continue;
            }
            let mut d = t.far(p);
            if t.of == Of::Wall {
                let (c, x, y) = PANE;
                d = d.max(-((p.0 - c.0).abs() - x).max((p.1 - c.1).abs() - y));
            }
            if d < best.0 {
                best = (d, i as usize);
            }
        }
        best
    }
    /// How much of a lamp in that direction gets here.
    fn lit(&self, all: &[u16], from: V, way: V, most: f32, soft: f32) -> f32 {
        let (mut t, mut open) = (2.5, 1.0f32);
        for _ in 0..44 {
            let (d, i) = self.near(all, from + way * t);
            // Light comes in through the glass, and out of the lamp.
            if d < 0.05 && !matches!(self.all[i].0.of, Of::Sky | Of::Lamp) {
                return 0.0;
            }
            if !matches!(self.all[i].0.of, Of::Sky | Of::Lamp) {
                open = open.min(soft * d / t);
            }
            t += d.clamp(1.2, 16.0);
            if t > most {
                break;
            }
        }
        open.clamp(0.0, 1.0)
    }

    /// Colour, how much it shines, and how much light it gives by itself. May bend the surface a little.
    fn colour(&self, i: usize, p: V, n: &mut V) -> (Rgb, f32, f32) {
        let t = &self.all[i].0;
        let q = t.inner(p);
        let grain = |k: f32| noise(p * k) - 0.5;
        match t.of {
            Of::Paint(c) => (rgb(c).map(|v| v * (1.0 + grain(0.5) * 0.05)), 0.12, 0.0),
            Of::Glaze(c) => (rgb(c), 0.5, 0.0),
            Of::Cloth(c) => {
                // Woven: fine and rough.
                let w = (p.0 * 3.4).sin() * (p.1 * 3.4 + p.2 * 1.2).sin();
                (rgb(c).map(|v| v * (1.0 + w * 0.045 + grain(1.7) * 0.10)), 0.0, 0.0)
            }
            Of::Wall => {
                if p.1 < 54.0 {
                    let u = (p.0 / 25.0).rem_euclid(1.0);
                    let groove = 1.0 - ((u - 0.5).abs() * 25.0 - 11.0).clamp(0.0, 1.0) * 0.30;
                    (rgb(0x4d8580).map(|v| v * groove), 0.12, 0.0)
                } else {
                    let stripe = if (p.0 / 36.0).rem_euclid(1.0) < 0.5 { 1.0 } else { 0.945 };
                    // A small paw here and there.
                    let (gx, gy) = ((p.0 / 36.0).floor(), ((p.1 + (p.0 / 36.0).floor().rem_euclid(2.0) * 22.0) / 44.0).floor());
                    let c = ((gx + 0.5) * 36.0, (gy + 0.5) * 44.0 - gx.rem_euclid(2.0) * 22.0);
                    let paw = print((p.0 - c.0) / 5.0, (p.1 - c.1) / 5.0, 0.1);
                    (blend(rgb(0x93c2b4).map(|v| v * stripe), rgb(0xb9dccd), paw * 0.55), 0.03, 0.0)
                }
            }
            Of::Boards => {
                if n.1 < 0.6 {
                    // The front edge, down to the taskbar.
                    return (rgb(0x8a5a33), 0.05, 0.0);
                }
                let row = (p.2 / 15.0).floor();
                let long = (p.0 + row * 71.0) / 118.0;
                let one = noise(V(long.floor() * 3.7, row * 5.3, 1.0));
                let gap = (((p.2 / 15.0).rem_euclid(1.0) - 0.5).abs() * 15.0 - 7.0).max((((long).rem_euclid(1.0) - 0.5).abs() - 0.4945) * 118.0);
                let veins = noise(V(p.0 * 0.05, p.2 * 0.75, row)) - 0.5 + (noise(V(p.0 * 0.11, p.2 * 2.2, row + 9.0)) - 0.5) * 0.5;
                let c = blend(rgb(0xd99a5b), rgb(0xe8b478), one).map(|v| v * (1.0 + veins * 0.17));
                (blend(c, rgb(0x8a5a33), (gap * 2.0).clamp(0.0, 1.0) * 0.75), 0.22, 0.0)
            }
            Of::Rug => {
                let r = q.0.hypot(q.2);
                let c = match r {
                    r if r > 58.0 => 0xfbf1dc,
                    r if r > 46.0 => 0xe9785c,
                    r if r > 41.0 => 0xfbf1dc,
                    r if r > 25.0 => 0xf7c948,
                    r if r > 20.0 => 0xfbf1dc,
                    _ => 0xe9785c,
                };
                // Braided round and round.
                let braid = (r * 1.9).sin() * 0.10 + (q.2.atan2(q.0) * r * 0.55 + (r * 0.6).floor() * 1.7).sin() * 0.06;
                (rgb(c).map(|v| v * (0.95 + braid)), 0.0, 0.0)
            }
            Of::Rope => {
                let k = q.1 * 1.75 + q.2.atan2(q.0) * 0.5;
                n.1 += k.cos() * 0.75;
                *n = n.unit();
                (rgb(0xe0c79a).map(|v| v * (0.90 + 0.14 * k.sin() + grain(2.2) * 0.16)), 0.0, 0.0)
            }
            Of::Cushion => {
                let r = q.0.hypot(q.2);
                let a = q.2.atan2(q.0);
                // Six quilted parts and a button in the middle.
                let seam = ((a / std::f32::consts::TAU * 8.0).rem_euclid(1.0) - 0.5).abs() * r * 0.785;
                let dent = (1.0 - (seam / 2.2)).clamp(0.0, 1.0);
                let button = r < 4.6;
                let c = if button { rgb(0xfbf1dc) } else { rgb(0xf0b62f) };
                let w = (p.0 * 2.6).sin() * (p.2 * 2.6).sin() * 0.03;
                (c.map(|v| v * (1.0 - if button { 0.0 } else { dent * 0.20 } + w + grain(1.4) * 0.06)), 0.0, 0.0)
            }
            Of::Chest => {
                let front = t.at.2 > -50.0 && n.2 > 0.5;
                let (x, y) = ((p.0 - 70.0) / CHEST_SMALL, p.1 / CHEST_SMALL);
                let c = rgb(0xdc5f45);
                let rim = (y > 29.5) as u8 as f32;
                let paw = if front { print(x / 7.0, (y - 15.0) / 7.0, 0.08) } else { 0.0 };
                (blend(blend(c, rgb(0xf7c948), rim), rgb(0xfbf1dc), paw), 0.2, 0.0)
            }
            Of::Print => (blend(rgb(0xfbf1dc), rgb(0xe9785c), print(q.0 / 9.0, (q.1 + 1.0) / 9.0, 0.06)), 0.1, 0.0),
            Of::Lamp => (rgb(if self.night { 0xffe2a0 } else { 0xfdf3dc }), 0.2, if self.night { 1.0 } else { 0.12 }),
            Of::Sky => {
                let (c, wx, wy) = PANE;
                let (x, y) = ((p.0 - c.0) / wx, (p.1 - c.1) / wy);
                let hill = |k: f32, at: f32, o: f32| ((y - at - (x * k + o).sin() * 0.16) * wy * 1.4 + 0.5).clamp(0.0, 1.0);
                let sky = if self.night { blend(rgb(0x2b3a6b), rgb(0x121a3d), (y * 0.5 + 0.5).clamp(0.0, 1.0)) } else { blend(rgb(0xd8f0f4), rgb(0x7cc4e4), (y * 0.5 + 0.5).clamp(0.0, 1.0)) };
                let mut s = sky;
                if self.night {
                    let d = (p.0 - c.0 + 28.0).hypot(p.1 - c.1 - 20.0);
                    let bite = (p.0 - c.0 + 23.0).hypot(p.1 - c.1 - 23.0);
                    s = blend(s, rgb(0xfff2c4), (9.5 - d).clamp(0.0, 1.0) * (bite - 8.0).clamp(0.0, 1.0));
                    let g = V((p.0 / 9.0).floor(), (p.1 / 9.0).floor(), 4.0);
                    let at = ((g.0 + 0.2 + noise(g * 7.7) * 0.6) * 9.0, (g.1 + 0.2 + noise(g * 5.3) * 0.6) * 9.0);
                    let r = 0.9 * (noise(g * 3.9) - 0.35).max(0.0) * 1.6;
                    s = blend(s, [1.0; 3], ((r - (p.0 - at.0).hypot(p.1 - at.1)) * 2.5 + 0.3).clamp(0.0, 0.9) * (r > 0.0) as u8 as f32);
                } else {
                    for (cx, cy, k) in [(-26.0, 21.0, 1.0), (24.0, 10.0, 0.8)] {
                        let d = [(0.0, 0.0, 7.0), (8.0, -1.5, 5.5), (-8.0, -2.0, 5.0)].iter().map(|b| (p.0 - c.0 - cx - b.0 * k).hypot(p.1 - c.1 - cy - b.1 * k) - b.2 * k).fold(f32::MAX, f32::min);
                        s = blend(s, [1.0; 3], (0.5 - d).clamp(0.0, 0.95));
                    }
                }
                let (far, close) = if self.night { (rgb(0x24406a), rgb(0x1b3550)) } else { (rgb(0x9fd08a), rgb(0x6fae62)) };
                s = blend(far, s, hill(2.6, -0.38, 0.4));
                s = blend(close, s, hill(3.4, -0.66, 2.2));
                (s, 0.0, 1.0)
            }
        }
    }

    /// Premultiplied red, green, blue, alpha of one line of sight.
    fn look(&self, x: f32, y: f32, here: &[u16], all: &[u16]) -> [f32; 4] {
        let (s, c) = ABOVE.sin_cos();
        let (up, eye) = (V(0.0, c, -s), V(0.0, s, c));
        let from = V(x, 0.0, 0.0) + up * y;
        let (mut t, mut hit) = (330.0f32, None);
        for _ in 0..150 {
            let (d, i) = self.near(here, from + eye * t);
            if d < 0.04 {
                hit = Some(i);
                break;
            }
            t -= d * 0.92;
            if t < -330.0 {
                break;
            }
        }
        let Some(i) = hit else { return [0.0; 4] };
        let p = from + eye * t;
        let e = 0.12;
        let mut n = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)].iter().fold(V::default(), |n, k| n + *k * self.near(all, p + *k * e).0).unit();
        let (c, gloss, own) = self.colour(i, p, &mut n);
        let c = c.map(|v| v.clamp(0.0, 1.0).powf(2.2));
        if own >= 1.0 {
            let k = if self.night { 1.0 } else { 0.98 };
            return [c[0].powf(1.0 / 2.2) * k, c[1].powf(1.0 / 2.2) * k, c[2].powf(1.0 / 2.2) * k, 1.0];
        }
        // How open the place is.
        let mut open = 0.0;
        for (d, w) in [(2.0f32, 0.30), (6.0, 0.28), (14.0, 0.24), (28.0, 0.18)] {
            open += (self.near(all, p + n * d).0 / d).clamp(0.0, 1.0) * w;
        }
        let out = p + n * 0.6;
        let mut light = [0.0f32; 3];
        let mut add = |c: Rgb, k: f32| (0..3).for_each(|i| light[i] += c[i] * k);
        let high = 0.5 + 0.5 * n.1;
        let key = V(-0.42, 0.74, 0.62).unit();
        let shine = |l: V| (n.dot((l + eye).unit()).max(0.0)).powi(36);
        let mut spark = 0.0;
        // The sun or the moon comes in through the window and lies on the floor.
        let sun = V(-0.32, 0.98, -0.62).unit();
        let through = {
            let k = (PANE.0 .2 - p.2) / sun.2;
            let w = p + sun * k;
            let (dx, dy) = ((w.0 - PANE.0 .0).abs(), w.1 - PANE.0 .1);
            let soft = |d: f32| (0.5 + d / 5.0).clamp(0.0, 1.0);
            soft(PANE.1 - dx) * soft(PANE.2 - dy.abs()) * soft(dx - 2.5) * soft((dy - 6.0).abs() - 2.5)
        } * (p.2 > -86.0) as u8 as f32;
        let sunny = if through > 0.01 { through * n.dot(sun).max(0.0) * self.lit(all, out, sun, 260.0, 14.0) } else { 0.0 };
        if self.night {
            add([0.10, 0.13, 0.26], open * (0.6 + 0.4 * high));
            add([0.12, 0.16, 0.30], n.dot(key).max(0.0) * self.lit(all, out, key, 300.0, 7.0));
            add([0.30, 0.42, 0.85], sunny * 0.75);
            let to = SHELF + V(2.0, 17.5, 10.0) - p;
            let d = to.len();
            let l = to * (1.0 / d);
            let near = if d < 14.0 { 1.0 } else { self.lit(all, out, l, d - 12.0, 9.0) };
            let k = 1.0 / (1.0 + (d / 125.0).powi(2));
            add([1.45, 0.92, 0.42], k * (0.25 + 0.75 * n.dot(l).max(0.0)) * near + k * 0.16 * open);
            spark += shine(l) * near * k;
        } else {
            add([0.50, 0.55, 0.60], open * (0.55 + 0.45 * high));
            // Light that comes back from the floor.
            add([0.20, 0.13, 0.07], open * (1.0 - high) * (1.0 - p.1 / 200.0).max(0.0));
            let l = n.dot(key).max(0.0) * self.lit(all, out, key, 300.0, 7.0);
            add([0.72, 0.65, 0.54], l);
            add([1.0, 0.78, 0.42], sunny * 0.85);
            spark += shine(key) * l;
        }
        let v = [0, 1, 2].map(|i| {
            let v = c[i] * light[i] + spark * gloss * 0.5 + own * c[i];
            // Bright things bleach softly.
            let v = v * (1.0 + v * 0.12) / (1.0 + v * 0.34);
            (v * 1.12).clamp(0.0, 1.0).powf(1.0 / 2.2)
        });
        [v[0], v[1], v[2], 1.0]
    }

    /// Premultiplied blue, green, red, alpha of the whole room.
    pub fn picture(&self, scale: f32, looks: usize) -> (usize, usize, Vec<u8>) {
        let (w, h) = ((WIDE * scale).round() as usize, (HIGH * scale).round() as usize);
        let mut dots = vec![0u8; w * h * 4];
        let all: Vec<u16> = (0..self.all.len() as u16).collect();
        const TILE: usize = 16;
        let strips = std::sync::Mutex::new(dots.chunks_mut(w * 4 * TILE).enumerate());
        let next = || strips.lock().ok().and_then(|mut s| s.next());
        let work = || {
            while let Some((row, dots)) = next() {
                for tx in (0..w).step_by(TILE) {
                    let mid = |t: usize| (t as f32 + TILE as f32 / 2.0) / scale;
                    let (cx, cy) = (LEFT + mid(tx), TOP - mid(row * TILE));
                    let half = TILE as f32 * 0.71 / scale;
                    let (s, c) = ABOVE.sin_cos();
                    let here: Vec<u16> = all
                        .iter()
                        .copied()
                        .filter(|i| {
                            let (t, r) = &self.all[*i as usize];
                            (t.at.0 - cx).hypot(t.at.1 * c - t.at.2 * s - cy) < r + half
                        })
                        .collect();
                    for y in 0..dots.len() / (w * 4) {
                        for x in tx..(tx + TILE).min(w) {
                            let mut sum = [0.0f32; 4];
                            for k in 0..looks * looks {
                                let o = |i: usize| (i as f32 + 0.5) / looks as f32;
                                let v = self.look(LEFT + (x as f32 + o(k % looks)) / scale, TOP - ((row * TILE + y) as f32 + o(k / looks)) / scale, &here, &all);
                                (0..4).for_each(|i| sum[i] += v[i]);
                            }
                            let i = (y * w + x) * 4;
                            for (to, from) in [2, 1, 0, 3].into_iter().enumerate() {
                                dots[i + to] = (sum[from] / (looks * looks) as f32 * 255.0 + 0.5) as u8;
                            }
                        }
                    }
                }
            }
        };
        std::thread::scope(|t| (0..4).for_each(|_| drop(t.spawn(work))));
        (w, h, dots)
    }
}

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}
/// The print of a paw, about two units high, 1 inside.
fn print(x: f32, y: f32, soft: f32) -> f32 {
    let mut d = (x / 0.62).hypot((y + 0.38) / 0.50) - 1.0;
    for (tx, ty) in [(-0.74, 0.16), (-0.28, 0.58), (0.28, 0.58), (0.74, 0.16)] {
        d = d.min(((x - tx) / 0.21).hypot((y - ty) / 0.29) - 1.0);
    }
    (0.5 - d * 0.4 / soft).clamp(0.0, 1.0)
}
