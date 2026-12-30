//! The playroom: a little box without a front, modelled from round shapes and lit like a thing on a table. It takes too
//! long to do while the program runs, so `--draw-room` puts it into `res/room`: the bare room, and each thing you can choose for it
//! by itself with its shadow, by day and by night. `decor` puts them together.
//!
//! x goes to the right, y up, z towards you. The eye looks down as far as it does on the cat, so both fit together.
use crate::cat::ABOVE;
use crate::decor::Slot;
use crate::props::{self, Prop};
use crate::solid::{blend, noise, Rgb, V};

/// What the picture covers, in units of the interface. The origin is where a cat in the middle of the room has its paws.
pub const LEFT: f32 = -190.0;
pub const WIDE: f32 = 380.0;
pub const TOP: f32 = 196.0;
pub const HIGH: f32 = 230.0;
/// Where the things are, on the floor or on the wall.
pub const CHEST: V = V(-38.0, 0.0, -56.0);
pub const RUG: V = V(-20.0, 0.0, 4.0);
pub const CLOSET: V = V(-132.0, 0.0, -64.0);
const PICTURE: V = V(-132.0, 146.0, -78.0);
pub const CORNER: V = V(64.0, 0.0, -56.0);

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
    Rope,
    Chest,
    Sky,
    Lamp,
    Print,
    Fish,
    Mirror,
    /// Brown cardboard, with a strip of tape and a paw on the front.
    Carton,
    /// Crumbly.
    Soil,
    // All below take the colour you choose, some of them in stripes. The number says how much lighter or darker they are.
    Wall,
    Boards,
    /// Round and round, in stripes, or all in one.
    Rug(u8),
    Felt(f32),
    Wood(f32),
    Enamel(f32),
    /// A door with slats, and one with a paw carved into it.
    Slats,
    Panel,
    /// Sewn together from segments.
    Seams,
    /// The skin of a cactus.
    Ribs,
    /// Felt, with a round door in front.
    House,
}
#[derive(Clone, Copy)]
struct Thing {
    at: V,
    shape: Shape,
    /// Turned about the upright, then leaned over to the right.
    turn: f32,
    lean: f32,
    of: Of,
    /// The room itself, or what is painted by itself in it.
    part: u8,
}
const FIXED: u8 = 0;
const ITEM: u8 = 1;
impl Thing {
    fn new(at: V, shape: Shape, of: Of) -> Thing {
        Thing { at, shape, turn: 0.0, lean: 0.0, of, part: FIXED }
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
        let d = match self.shape {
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
        };
        if self.of == Of::Soil {
            d + (noise(p * 0.42) - 0.5) * 2.6 + (noise(p * 1.1) - 0.5) * 1.1
        } else {
            d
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

/// Where in the picture one sees it.
pub fn seen_at(p: V) -> (f32, f32) {
    let (s, c) = ABOVE.sin_cos();
    (p.0, p.1 * c - p.2 * s)
}
/// A part of the picture: left, top, width, height.
pub type Frame = (f32, f32, f32, f32);
/// The window: its middle on the front of the wall, half as wide and half as high as its hole.
type Pane = (V, f32, f32);
const PANE: Pane = (V(-30.0, 112.0, -80.0), 34.0, 30.0);
/// The things of the kitchen are lit as they always were.
const ELSEWHERE: Pane = (V(-78.0, 152.0, -100.0), 52.0, 41.0);
const SHELF: V = V(80.0, 100.0, -67.0);
/// What burns at night. It hangs from the ceiling.
const LAMP: V = V(33.0, 146.0, -58.0);

pub struct Diorama {
    all: Vec<(Thing, f32)>,
    night: bool,
    pane: Pane,
}
/// A picture: how large, and premultiplied blue, green, red, alpha.
pub type Picture = (usize, usize, Vec<u8>);

/// What keeps its colour, and what takes the one you choose: both together are the whole.
pub struct Layers {
    pub plain: Picture,
    pub dyed: Picture,
}
impl Layers {
    /// Both on one: as it is, in grey.
    fn whole(self) -> Picture {
        let (w, h, mut dots) = self.plain;
        dots.iter_mut().zip(self.dyed.2).for_each(|(a, b)| *a = a.saturating_add(b));
        (w, h, dots)
    }
}
/// How much light what can be dyed throws back while it is painted. In the middle, so that light and dark both have room.
pub const GREY: f32 = 0.5;

/// Light as it is, to what the screen gets. Bright things bleach softly.
pub fn tone(v: f32) -> f32 {
    let v = v * (1.0 + v * 0.12) / (1.0 + v * 0.34);
    (v * 1.12).clamp(0.0, 1.0).powf(1.0 / 2.2)
}

/// For building: `put!(list; x, y, z, shape, of)`.
macro_rules! put {
    ($v:expr; $x:expr, $y:expr, $z:expr, $s:expr, $of:expr) => {
        $v.push(Thing::new(V($x, $y, $z), $s, $of))
    };
}
/// The room as it always is.
fn shell() -> Vec<Thing> {
    use Of::*;
    use Shape::*;
    let mut v: Vec<Thing> = vec![];
    const TRIM: u32 = 0xf2e3c6;
    put!(v; 0.0, 86.0, -86.0, Block(V(180.0, 88.0, 6.0), 2.0), Wall);
    for x in [-184.0, 184.0] {
        put!(v; x, 82.0, -66.0, Block(V(6.0, 94.0, 25.0), 3.0), Paint(TRIM));
    }
    put!(v; 0.0, -20.0, -13.0, Block(V(189.0, 20.0, 79.0), 4.0), Boards);
    put!(v; 0.0, 172.5, -85.0, Block(V(182.0, 3.4, 8.0), 2.4), Paint(TRIM));
    put!(v; 0.0, 44.0, -77.5, Block(V(179.0, 1.9, 2.6), 1.3), Paint(TRIM));
    put!(v; 0.0, 4.4, -77.5, Block(V(179.0, 4.4, 2.6), 1.3), Paint(TRIM));
    // The window.
    let (w, wx, wy) = PANE;
    put!(v; w.0, w.1, -89.0, Block(V(wx + 6.0, wy + 6.0, 1.0), 0.0), Sky);
    for s in [-1.0, 1.0] {
        put!(v; w.0 + s * (wx + 1.0), w.1, -79.0, Block(V(3.4, wy + 4.4, 3.8), 1.6), Paint(0xfbf1dc));
        put!(v; w.0, w.1 + s * (wy + 1.0), -79.0, Block(V(wx + 4.4, 3.4, 3.8), 1.6), Paint(0xfbf1dc));
    }
    put!(v; w.0, w.1, -81.0, Block(V(1.5, wy, 2.0), 0.8), Paint(0xfbf1dc));
    put!(v; w.0, w.1 + 5.0, -81.0, Block(V(wx, 1.5, 2.0), 0.8), Paint(0xfbf1dc));
    put!(v; w.0, w.1 - wy - 5.0, -70.0, Block(V(wx + 9.0, 2.6, 11.0), 1.7), Paint(0xfbf1dc));
    // What the curtains hang from.
    put!(v; w.0 - wx - 14.0, w.1 + wy + 9.0, -68.0, Stick(V(wx * 2.0 + 28.0, 0.0, 0.0), 1.6, 1.6), Paint(0x8a5a33));
    for s in [-1.0, 1.0] {
        put!(v; w.0 + s * (wx + 15.0), w.1 + wy + 9.0, -68.0, Ball(3.4), Paint(0x8a5a33));
    }
    // The shelf.
    let s = SHELF;
    put!(v; s.0, s.1, s.2, Block(V(42.0, 2.4, 12.0), 1.4), Paint(0xa86f3f));
    for x in [-30.0, 30.0] {
        put!(v; s.0 + x, s.1 - 5.4, s.2 - 5.0, Block(V(1.7, 5.4, 7.0), 1.2), Paint(0x8a5a33));
    }
    // The lamp on its cord.
    let l = LAMP;
    put!(v; l.0, l.1 + 6.0, l.2, Stick(V(0.0, 24.0, 0.0), 0.7, 0.7), Paint(0x5a3a2a));
    put!(v; l.0, l.1 + 7.8, l.2, Post(2.4, 3.2, 1.2), Paint(0x8a5a33));
    put!(v; l.0, l.1, l.2, Ball(7.6), Lamp);
    // The chest of toys, open, with what looks out of it.
    let c = CHEST;
    let from = v.len();
    for (x, z, hx, hz) in [(0.0, 18.0, 36.0, 3.0), (0.0, -18.0, 36.0, 3.0), (-33.0, 0.0, 3.0, 20.0), (33.0, 0.0, 3.0, 20.0)] {
        put!(v; c.0 + x, 17.0, c.2 + z, Block(V(hx, 17.0, hz), 1.8), Chest);
    }
    put!(v; c.0, 8.0, c.2, Block(V(33.0, 7.0, 18.0), 0.5), Paint(0x7a3424));
    put!(v; c.0 - 16.0, 32.0, c.2 + 2.0, Ball(12.5), Cloth(0xf7c948));
    put!(v; c.0 + 6.0, 30.0, c.2 + 4.0, Egg(V(9.0, 9.0, 7.0)), Cloth(0x9a9aa8));
    put!(v; c.0, 38.0, c.2 + 5.0, Ball(4.2), Cloth(0xb7b7c4));
    put!(v; c.0 + 13.0, 38.0, c.2 + 5.0, Ball(4.2), Cloth(0xb7b7c4));
    put!(v; c.0 + 21.0, 22.0, c.2 - 2.0, Stick(V(8.0, 26.0, 0.0), 1.2, 1.0), Paint(0x8a5a33));
    for (x, y, col) in [(-4.0, 6.0, 0xf28aa0), (4.0, 8.0, 0x6fc1c9), (10.0, 3.0, 0xf7c948)] {
        v.push(Thing { lean: x * 0.06, ..Thing::new(V(c.0 + 29.0 + x, 50.0 + y, c.2 - 2.0), Egg(V(3.6, 10.0, 2.4)), Cloth(col)) });
    }
    shrink(&mut v[from..], V(c.0, 0.0, c.2), CHEST_SMALL);
    v
}

/// One thing that you can choose, at its place. `open`: the doors of the wardrobe.
fn piece(slot: Slot, style: usize, open: bool) -> Vec<Thing> {
    let mut v: Vec<Thing> = vec![];
    match slot {
        Slot::Curtain => curtain(&mut v, style),
        Slot::Rug => rug(&mut v, style),
        Slot::Closet => closet(&mut v, style, open),
        Slot::Tree => tree(&mut v, style),
        Slot::Picture => portrait(&mut v, style),
        Slot::Shelf => on_shelf(&mut v, style),
        Slot::Corner => corner(&mut v, style),
        // These two are painted when the room is put together, and the cushion comes from Blender.
        Slot::Wall | Slot::Floor | Slot::Bed => {}
    }
    v
}
/// Rolls of cloth side by side.
fn curtain(v: &mut Vec<Thing>, style: usize) {
    use Of::*;
    use Shape::*;
    let (w, wx, wy) = PANE;
    let top = w.1 + wy + 8.0;
    match style {
        // Held in the middle.
        0 => {
            for s in [-1.0f32, 1.0] {
                for i in 0..5 {
                    let k = i as f32;
                    let (x, mid) = (w.0 + s * (wx - 10.0 + k * 5.4), w.0 + s * (wx + 5.0 + k * 2.0));
                    put!(v; x, top, -68.0, Stick(V(mid - x, -40.0, 1.0), 3.6, 2.5), Felt(1.0));
                    put!(v; mid, top - 40.0, -67.0, Stick(V(s * (k - 1.5) * 1.3, -32.0, 0.0), 2.5, 3.6), Felt(1.0));
                }
                put!(v; w.0 + s * (wx + 9.0), top - 40.0, -66.0, Block(V(7.8, 2.0, 4.6), 1.8), Cloth(0xf7c948));
            }
        }
        // Straight down.
        1 => {
            for s in [-1.0f32, 1.0] {
                for i in 0..5 {
                    let x = w.0 + s * (wx - 8.0 + i as f32 * 5.0);
                    put!(v; x, top, -68.0, Stick(V(0.0, -72.0, 1.0), 3.2, 3.5), Felt(if i % 2 == 0 { 1.0 } else { 0.94 }));
                }
                put!(v; w.0 + s * (wx + 2.0), top - 72.0, -66.6, Block(V(13.4, 2.4, 3.9), 1.8), Cloth(0xfbf1dc));
            }
        }
        // Only a frill above, with scallops.
        _ => {
            for i in 0..17 {
                let x = w.0 - 48.0 + i as f32 * 6.0;
                let long = 15.0 + 4.0 * (i as f32 * std::f32::consts::PI / 4.0).cos().abs();
                put!(v; x, top, -68.0, Stick(V(0.0, -long, 1.0), 3.3, 3.9), Felt(if i % 2 == 0 { 1.0 } else { 0.93 }));
                put!(v; x, top - long - 2.6, -66.6, Ball(2.1), Cloth(0xfbf1dc));
            }
        }
    }
}
fn rug(v: &mut Vec<Thing>, style: usize) {
    use Shape::*;
    let (x, z) = (RUG.0, RUG.2);
    match style {
        0 => put!(v; x, 0.6, z, Post(1.4, 45.0, 1.3), Of::Rug(0)),
        1 => {
            put!(v; x, 0.6, z, Block(V(58.0, 1.4, 31.0), 1.2), Of::Rug(1));
            for s in [-1.0f32, 1.0] {
                for i in 0..16 {
                    put!(v; x + s * 58.0, 0.7, z - 29.0 + i as f32 * 3.87, Stick(V(s * 5.0, 0.0, 0.0), 0.95, 0.7), Of::Cloth(0xfbf1dc));
                }
            }
        }
        _ => {
            put!(v; x, 0.6, z + 13.0, Post(1.4, 27.0, 1.3), Of::Rug(2));
            for (tx, tz, r) in [(-33.0, -9.0, 10.5), (-12.5, -24.0, 11.5), (12.5, -24.0, 11.5), (33.0, -9.0, 10.5)] {
                put!(v; x + tx, 0.6, z + tz, Post(1.4, r, 1.3), Of::Rug(2));
            }
        }
    }
}
/// The wardrobe of the cat. Flat on top: that is the best place of all.
fn closet(v: &mut Vec<Thing>, style: usize, open: bool) {
    use Of::*;
    use Shape::*;
    let c = CLOSET;
    // From where to where the inside reaches, and how thick its walls are.
    let (low, high) = if style == 1 { (16.0, 108.0) } else { (9.0, 104.0) };
    let (mid, tall) = ((low + high) / 2.0, (high - low) / 2.0);
    let half = 37.0;
    put!(v; c.0, mid, c.2 - 11.5, Block(V(half, tall, 1.5), 0.6), Wood(0.62));
    for s in [-1.0f32, 1.0] {
        put!(v; c.0 + s * (half - 1.4), mid, c.2, Block(V(1.7, tall, 13.0), 0.9), Wood(1.0));
    }
    put!(v; c.0, low, c.2, Block(V(half, 1.7, 13.0), 0.9), Wood(1.0));
    put!(v; c.0, high, c.2, Block(V(half, 1.7, 13.0), 0.9), Wood(1.0));
    if style == 1 {
        put!(v; c.0, 110.0, c.2, Block(V(38.5, 2.0, 14.4), 1.8), Wood(1.08));
        for (x, z) in [(-1.0, 10.0), (1.0, 10.0), (-1.0, -9.0), (1.0, -9.0)] {
            put!(v; c.0 + x * 31.0, 16.0, c.2 + z, Stick(V(x * 3.0, -15.2, 0.0), 2.4, 1.4), Paint(0x8a5a33));
        }
    } else {
        // A cornice, and a plinth.
        put!(v; c.0, 106.4, c.2 + 0.4, Block(V(39.6, 1.7, 15.0), 1.2), Wood(0.93));
        put!(v; c.0, 109.7, c.2 + 0.6, Block(V(41.5, 2.3, 16.4), 1.6), Wood(1.06));
        put!(v; c.0, 4.4, c.2 + 0.4, Block(V(39.6, 4.4, 14.6), 1.2), Wood(0.93));
    }
    let front = c.2 + 13.6;
    let door = (half - 0.6) / 2.0;
    for s in [-1.0f32, 1.0] {
        // Closed it covers its half. Open it is turned out about its outer edge.
        let from = v.len();
        let x = c.0 + s * (door + 0.3);
        put!(v; x, mid, front, Block(V(door, tall - 0.6, 1.4), 0.9), if style == 2 { Slats } else { Wood(1.06) });
        match style {
            0 => {
                put!(v; x, mid + tall * 0.42, front + 1.1, Block(V(door - 4.4, tall * 0.42, 1.0), 0.9), Panel);
                put!(v; x, mid - tall * 0.50, front + 1.1, Block(V(door - 4.4, tall * 0.36, 1.0), 0.9), Wood(1.12));
                put!(v; x - s * (door - 3.0), mid - 2.0, front + 3.0, Ball(2.0), Glaze(0xf7c948));
            }
            1 => put!(v; x - s * (door - 3.4), mid + 4.0, front + 2.2, Block(V(1.1, 9.0, 1.2), 1.0), Glaze(0xf7c948)),
            _ => {
                for y in [-1.0, 1.0] {
                    put!(v; x, mid + y * (tall - 3.4), front + 0.8, Block(V(door, 2.8, 1.2), 0.8), Wood(1.06));
                }
                for e in [-1.0, 1.0] {
                    put!(v; x + e * (door - 2.0), mid, front + 0.8, Block(V(2.0, tall - 0.6, 1.2), 0.8), Wood(1.06));
                }
                put!(v; x - s * (door - 2.4), mid, front + 3.4, Ball(1.9), Glaze(0xf7c948));
            }
        }
        if open {
            let hinge = V(c.0 + s * (half - 0.4), 0.0, front);
            let turn = -s * 1.72;
            let (sin, cos) = turn.sin_cos();
            for t in &mut v[from..] {
                let q = t.at - hinge;
                t.at = hinge + V(q.0 * cos - q.2 * sin, q.1, q.2 * cos + q.0 * sin);
                t.turn = turn;
            }
        }
    }
    if !open {
        return;
    }
    // What a cat has to wear.
    let rail = high - 9.0;
    put!(v; c.0 - 34.0, rail, c.2, Stick(V(68.0, 0.0, 0.0), 1.1, 1.1), Glaze(0xd9c08a));
    for (i, (x, col)) in [(-22.0, 0x4f8a5b), (0.0, 0x3a7ca5), (22.0, 0x7b5ea7)].into_iter().enumerate() {
        let x = c.0 + x;
        put!(v; x, rail - 5.0, c.2 + 1.0, Stick(V(0.0, 5.0, 0.0), 0.6, 0.6), Glaze(0xd9c08a));
        put!(v; x, rail - 16.0, c.2 + 1.0, Egg(V(8.6, 11.5, 4.6)), Cloth(col));
        match i {
            // A jumper, a striped top and a cape.
            0 => {
                for s in [-1.0, 1.0] {
                    put!(v; x + s * 6.0, rail - 10.0, c.2 + 2.0, Stick(V(s * 3.2, -10.0, 0.0), 2.8, 2.4), Cloth(col));
                }
                put!(v; x, rail - 26.4, c.2 + 1.0, Block(V(7.6, 1.6, 4.4), 1.4), Cloth(0x6aa577));
            }
            1 => {
                for y in [-9.5, -15.0, -20.5] {
                    let wide = 8.8 * (1.0 - ((y + 16.0) / 13.0f32).powi(2)).max(0.2).sqrt();
                    put!(v; x, rail + y, c.2 + 1.0, Block(V(wide, 1.3, 4.8), 1.2), Cloth(0xfbf1dc));
                }
            }
            _ => {
                for k in 0..4 {
                    put!(v; x - 6.0 + k as f32 * 4.0, rail - 12.0, c.2 + 2.0, Stick(V((k as f32 - 1.5) * 1.4, -20.0, 0.0), 2.4, 3.0), Cloth(col));
                }
                put!(v; x, rail - 7.6, c.2 + 5.0, Ball(1.7), Glaze(0xf7c948));
            }
        }
    }
    let board = low + 20.0;
    put!(v; c.0, board, c.2, Block(V(34.6, 1.3, 11.5), 0.7), Wood(0.95));
    // A beanie, a straw hat and a scarf.
    put!(v; c.0 - 21.0, board + 5.0, c.2 + 3.0, Egg(V(8.6, 8.6, 7.0)), Cloth(0xd9534a));
    put!(v; c.0 - 21.0, board + 2.8, c.2 + 3.0, Post(1.8, 9.2, 1.6), Cloth(0xe67a70));
    put!(v; c.0 - 21.0, board + 14.0, c.2 + 3.0, Ball(2.8), Cloth(0xfbf1dc));
    put!(v; c.0 + 3.0, board + 2.2, c.2 + 3.0, Post(0.9, 11.6, 0.8), Cloth(0xe9c46a));
    put!(v; c.0 + 3.0, board + 5.4, c.2 + 3.0, Egg(V(6.4, 6.0, 6.0)), Cloth(0xe9c46a));
    put!(v; c.0 + 3.0, board + 3.8, c.2 + 3.0, Post(1.0, 6.8, 0.6), Cloth(0xd9534a));
    for (i, col) in [0xe86a92, 0xfbf1dc, 0xe86a92].into_iter().enumerate() {
        put!(v; c.0 + 24.0, board + 2.8 + i as f32 * 2.9, c.2 + 2.0, Block(V(8.0, 1.6, 6.0), 1.5), Cloth(col));
    }
    // And a box for what is small.
    put!(v; c.0 - 14.0, low + 6.6, c.2 + 2.0, Block(V(13.0, 5.0, 8.0), 1.6), Paint(0xf4f0e6));
    put!(v; c.0 + 18.0, low + 5.4, c.2 + 2.0, Block(V(11.0, 3.8, 8.0), 1.6), Paint(0xf7c948));
}
/// Where to climb, and what to scratch.
fn tree(v: &mut Vec<Thing>, style: usize) {
    use Of::*;
    use Shape::*;
    match style {
        0 => {
            put!(v; 138.0, 2.6, -4.0, Block(V(42.0, 2.6, 28.0), 2.4), Felt(0.9));
            put!(v; 114.0, 15.0, -4.0, Post(12.0, 6.0, 0.7), Rope);
            put!(v; 152.0, 36.0, -6.0, Post(33.0, 6.6, 0.7), Rope);
            put!(v; 115.0, 27.0, -2.0, Post(3.6, 23.0, 3.3), Felt(1.0));
            put!(v; 152.0, 69.0, -2.0, Post(3.6, 24.0, 3.3), Felt(1.0));
        }
        // A house with a flat roof.
        1 => {
            put!(v; 138.0, 2.2, -6.0, Block(V(40.0, 2.2, 25.0), 1.8), Felt(0.85));
            put!(v; 138.0, 21.0, -8.0, Block(V(33.0, 18.0, 20.0), 4.0), House);
            put!(v; 138.0, 41.4, -8.0, Block(V(37.5, 2.6, 23.0), 2.4), Felt(1.0));
            for s in [-1.0, 1.0] {
                put!(v; 138.0 + s * 35.4, 20.0, 10.0, Post(18.0, 3.4, 0.6), Rope);
            }
        }
        _ => {
            put!(v; 140.0, 2.6, -6.0, Post(2.6, 25.0, 2.2), Paint(0xd9b48a));
            put!(v; 140.0, 5.0, -6.0, Egg(V(18.0, 3.0, 13.0)), Soil);
            put!(v; 140.0, 12.0, -6.0, Stick(V(0.0, 52.0, 0.0), 10.5, 10.0), Ribs);
            put!(v; 124.0, 32.0, -5.0, Stick(V(7.0, 0.0, 0.0), 5.4, 5.4), Felt(1.0));
            put!(v; 122.0, 32.0, -5.0, Stick(V(0.0, 13.0, 0.0), 5.6, 5.2), Ribs);
            put!(v; 157.0, 24.0, -5.0, Stick(V(-7.0, 0.0, 0.0), 5.0, 5.0), Felt(1.0));
            put!(v; 159.0, 24.0, -5.0, Stick(V(0.0, 16.0, 0.0), 5.2, 4.8), Ribs);
            for a in 0..6 {
                let (s, c) = (a as f32 * 1.047).sin_cos();
                put!(v; 140.0 + c * 5.0, 74.0, -5.0 + s * 4.0, Egg(V(4.4, 2.8, 4.0)), Cloth(0xf28aa0));
            }
            put!(v; 140.0, 76.0, -4.0, Ball(3.0), Cloth(0xf7c948));
        }
    }
}
/// On the wall above the wardrobe.
fn portrait(v: &mut Vec<Thing>, style: usize) {
    use Of::*;
    use Shape::*;
    let p = PICTURE;
    match style {
        2 => {
            for i in 0..28 {
                let (s, c) = (i as f32 / 28.0 * std::f32::consts::TAU).sin_cos();
                put!(v; p.0 + c * 14.6, p.1 + s * 14.6, p.2, Ball(2.7), Wood(1.0));
            }
            put!(v; p.0, p.1, p.2 - 1.6, Egg(V(14.6, 14.6, 1.4)), Mirror);
        }
        _ => {
            put!(v; p.0, p.1, p.2, Block(V(22.0, 14.6, 2.0), 1.4), Wood(1.0));
            put!(v; p.0, p.1, p.2 + 1.3, Block(V(18.6, 11.2, 1.4), 0.5), if style == 0 { Print } else { Fish });
        }
    }
}
fn on_shelf(v: &mut Vec<Thing>, style: usize) {
    use Of::*;
    use Shape::*;
    let (x, y, z) = (SHELF.0, SHELF.1 + 2.4, SHELF.2);
    match style {
        0 => {
            for (i, (h, c)) in [(11.0, None), (13.0, Some(0xf7c948)), (10.0, Some(0xf4efe2)), (12.4, None), (10.8, Some(0x7a6a8f))].into_iter().enumerate() {
                put!(v; x - 35.0 + i as f32 * 5.4, y + h, z, Block(V(2.5, h, 7.6), 0.8), c.map_or(Enamel(1.0), Paint));
            }
            v.push(Thing { lean: 0.32, ..Thing::new(V(x - 4.6, y + 10.6, z), Block(V(2.3, 11.0, 7.4), 0.8), Paint(0x5f9b8a)) });
            put!(v; x + 25.0, y + 6.0, z, Post(6.0, 7.6, 1.7), Enamel(1.0));
            for (dx, dy, dz) in
                [(0.0, 0.0, 0.0), (-5.0, 1.0, 4.0), (5.0, 1.0, 3.4), (8.6, -5.0, 6.0), (10.4, -12.6, 7.0), (11.4, -20.0, 7.0), (-7.6, -4.0, 7.0), (-9.0, -12.0, 8.0), (1.6, 4.4, 1.6), (11.0, -27.0, 7.0)]
            {
                put!(v; x + 25.0 + dx, y + 13.4 + dy, z + dz, Egg(V(4.4, 3.6, 3.1)), Paint(0x6fae62));
            }
        }
        // Three small cactuses.
        1 => {
            for (i, dx) in [-26.0, 0.0, 26.0].into_iter().enumerate() {
                let x = x + dx;
                put!(v; x, y + 4.6, z, Post(4.6, 7.0, 1.4), Enamel(1.0));
                put!(v; x, y + 9.2, z, Post(1.3, 7.8, 1.1), Enamel(1.06));
                match i {
                    0 => {
                        put!(v; x, y + 18.0, z, Egg(V(5.4, 9.6, 5.4)), Paint(0x5f9b5a));
                        put!(v; x + 4.4, y + 16.0, z, Stick(V(4.6, 4.6, 0.0), 2.0, 2.3), Paint(0x5f9b5a));
                        put!(v; x, y + 28.0, z + 1.0, Ball(2.2), Paint(0xf28aa0));
                    }
                    1 => {
                        put!(v; x, y + 14.4, z, Egg(V(7.4, 6.4, 7.4)), Paint(0x79b46a));
                        put!(v; x, y + 21.0, z + 1.0, Ball(2.5), Paint(0xf7c948));
                    }
                    _ => {
                        for (dx, dy) in [(-3.6, 13.0), (3.8, 14.0), (0.0, 17.0)] {
                            put!(v; x, y + 9.0, z, Stick(V(dx, dy, 0.0), 2.2, 3.4), Paint(0x4f8a4c));
                        }
                    }
                }
            }
        }
        // A bear, and a rabbit that leans on it.
        _ => {
            let b = x - 8.0;
            put!(v; b, y + 8.6, z, Egg(V(9.4, 9.0, 7.6)), Felt(1.0));
            put!(v; b, y + 8.0, z + 3.4, Egg(V(6.0, 6.2, 5.2)), Cloth(0xfbf1dc));
            put!(v; b, y + 22.0, z + 1.0, Egg(V(8.4, 7.4, 7.0)), Felt(1.03));
            put!(v; b, y + 20.0, z + 6.6, Egg(V(3.8, 3.0, 2.6)), Cloth(0xfbf1dc));
            put!(v; b, y + 21.2, z + 9.0, Egg(V(1.4, 1.0, 0.8)), Paint(0x33261c));
            for s in [-1.0, 1.0] {
                put!(v; b + s * 6.4, y + 28.0, z, Ball(3.2), Felt(1.0));
                put!(v; b + s * 3.4, y + 23.6, z + 7.4, Ball(1.0), Paint(0x33261c));
                put!(v; b + s * 7.0, y + 12.0, z + 2.0, Stick(V(s * 4.4, -6.0, 3.0), 3.1, 3.0), Felt(0.97));
                put!(v; b + s * 5.6, y + 3.0, z + 5.0, Stick(V(s * 3.4, 0.0, 4.4), 3.3, 3.2), Felt(0.97));
            }
            let r = x + 17.0;
            put!(v; r, y + 6.0, z + 1.0, Egg(V(6.4, 6.4, 5.6)), Cloth(0xf4efe2));
            put!(v; r - 0.6, y + 15.4, z + 2.0, Egg(V(5.8, 5.2, 5.0)), Cloth(0xf4efe2));
            for s in [-1.0, 1.0] {
                put!(v; r - 0.6 + s * 2.6, y + 19.0, z + 1.0, Stick(V(s * 1.8, 9.4, 0.0), 1.9, 1.6), Cloth(0xf4efe2));
                put!(v; r - 0.6 + s * 2.2, y + 16.4, z + 6.6, Ball(0.8), Paint(0x33261c));
            }
            put!(v; r - 0.6, y + 14.8, z + 7.0, Egg(V(0.9, 0.7, 0.6)), Paint(0xf28aa0));
        }
    }
}
fn corner(v: &mut Vec<Thing>, style: usize) {
    use Of::*;
    use Shape::*;
    let c = CORNER;
    match style {
        // A plant.
        0 => {
            put!(v; c.0, 10.6, c.2, Post(10.6, 13.0, 2.4), Enamel(1.0));
            put!(v; c.0, 20.4, c.2, Post(2.0, 14.4, 1.7), Enamel(1.05));
            for (i, (x, y)) in [(-13.0, 44.0), (-4.0, 58.0), (8.0, 51.0), (17.0, 36.0), (-20.0, 30.0), (4.0, 38.0)].into_iter().enumerate() {
                let z = [2.0, -5.0, -2.0, 4.0, 5.0, 9.0][i];
                put!(v; c.0, 19.0, c.2, Stick(V(x, y - 11.0, z), 1.1, 0.8), Paint(0x4f8a4c));
                v.push(Thing { lean: (x / y).atan(), ..Thing::new(V(c.0 + x, 19.0 + y - 5.0, c.2 + z), Egg(V(6.8, 13.6, 2.8)), Paint(if i % 2 == 0 { 0x5f9b5a } else { 0x79b46a })) });
            }
        }
        // A box that somebody forgot to throw away.
        1 => {
            for s in [-1.0f32, 1.0] {
                put!(v; c.0, 14.0, c.2 + s * 15.0, Block(V(27.0, 14.0, 1.1), 0.8), Carton);
                put!(v; c.0 + s * 26.0, 14.0, c.2, Block(V(1.1, 14.0, 15.0), 0.8), Carton);
                v.push(Thing { lean: s * 0.62, ..Thing::new(V(c.0 + s * 33.0, 24.0, c.2), Block(V(8.6, 0.9, 14.0), 0.7), Carton) });
            }
            put!(v; c.0, 1.0, c.2, Block(V(26.0, 1.0, 15.0), 0.5), Paint(0x8f6238));
            put!(v; c.0, 34.0, c.2 - 16.0, Block(V(26.0, 7.0, 0.9), 0.7), Carton);
        }
        // Something soft to sink into.
        _ => {
            put!(v; c.0, 11.0, c.2, Egg(V(31.0, 13.0, 19.0)), Seams);
            put!(v; c.0, 4.4, c.2, Egg(V(33.0, 8.0, 20.0)), Seams);
            put!(v; c.0 - 21.0, 21.0, c.2 - 5.0, Egg(V(11.0, 11.0, 12.0)), Seams);
        }
    }
}
/// What can be pushed about: the doll that always gets up again, and the ball that hangs from the tree.
fn toy(p: Prop) -> Vec<Thing> {
    use Of::*;
    use Shape::*;
    let mut v: Vec<Thing> = vec![];
    match p {
        Prop::Doll => {
            let d = V(34.0, 12.0, -14.0);
            put!(v; d.0, d.1, d.2, Ball(12.0), Glaze(0xe0523f));
            put!(v; d.0, d.1 + 17.0, d.2, Ball(8.6), Glaze(0xe0523f));
            put!(v; d.0, d.1 + 16.4, d.2 + 3.4, Egg(V(6.4, 6.0, 5.8)), Glaze(0xfff0dc));
            for s in [-1.0f32, 1.0] {
                put!(v; d.0 + s * 2.4, d.1 + 17.6, d.2 + 8.7, Egg(V(0.95, 1.3, 0.7)), Paint(0x33261c));
                put!(v; d.0 + s * 4.1, d.1 + 14.7, d.2 + 7.5, Egg(V(1.3, 0.9, 0.7)), Paint(0xf28aa0));
                put!(v; d.0 + s * 6.2, d.1 + 24.2, d.2 - 0.6, Ball(3.2), Glaze(0xe0523f));
            }
            put!(v; d.0, d.1 + 14.9, d.2 + 9.1, Egg(V(0.9, 0.65, 0.6)), Paint(0xe9785c));
            put!(v; d.0, d.1 - 0.2, d.2 + 5.6, Egg(V(7.2, 7.4, 6.8)), Glaze(0xf7c948));
        }
        Prop::Bob => {
            put!(v; 137.0, 66.0, 10.0, Stick(V(0.0, -7.6, 0.0), 0.5, 0.5), Paint(0xf4efe2));
            put!(v; 137.0, 54.0, 10.0, Ball(4.9), Cloth(0xf7c948));
        }
        // It is painted while it rolls.
        Prop::Ball => {}
    }
    v
}

impl Diorama {
    /// `all` with the room round it, in that order: first what is `there`, then the thing itself.
    fn furnished(night: bool, things: Vec<Thing>) -> Diorama {
        let mut v = shell();
        v.extend(things.into_iter().map(|t| Thing { part: ITEM, ..t }));
        Diorama { all: v.into_iter().map(|t| (t, t.reach())).collect(), night, pane: PANE }
    }
    /// The room without anything that can be chosen.
    pub fn room(night: bool, scale: f32, looks: usize) -> Layers {
        Diorama::furnished(night, vec![]).view((LEFT, TOP, WIDE, HIGH), scale, looks, |_| true, |_| true)
    }
    /// One thing by itself, lit where it stands, and the shadow it throws on the room.
    pub fn thing(slot: Slot, style: usize, open: bool, night: bool, scale: f32, looks: usize) -> (Layers, Picture) {
        let d = Diorama::furnished(night, piece(slot, style, open));
        // Whatever stands still may be as dark behind as it is.
        (d.view(slot.frame(), scale, looks, |t| t.part == ITEM, |_| true), d.shade(slot.frame(), scale, looks, 0.85))
    }
    /// What comes loose, each thing by itself in its place on the sheet.
    pub fn loose(night: bool, scale: f32, looks: usize) -> Picture {
        let (w, h) = props::sheet();
        sheet(w, h, scale, Prop::DRAWN.iter().map(|p| (p.cell(), Diorama::furnished(night, toy(*p)).view(p.frame(), scale, looks, |t| t.part == ITEM, |_| true).plain)))
    }
    pub fn shades(night: bool, scale: f32, looks: usize) -> Picture {
        let (w, h) = props::shade_sheet();
        sheet(w, h, scale, Prop::DRAWN.iter().map(|p| (p.shade_cell(), Diorama::furnished(night, toy(*p)).shade(p.shade_frame(), scale, looks, 0.42))))
    }
    /// The shadow of the thing on the room: black, as dense as it is dark there, but never more than `most`.
    fn shade(&self, frame: Frame, scale: f32, looks: usize, most: f32) -> Picture {
        let fixed = |t: &Thing| t.part != ITEM;
        let (w, h, bare) = self.view(frame, scale, looks, fixed, fixed).whole();
        let mut with = self.view(frame, scale, looks, fixed, |_| true).whole().2;
        let sum = |d: &[u8]| d[0] as f32 + d[1] as f32 + d[2] as f32;
        for (i, (d, b)) in with.chunks_mut(4).zip(bare.chunks(4)).enumerate() {
            // Fades towards the ends of the frame, where a long shadow would be cut off.
            let near = |i: usize, n: usize| (i.min(n - 1 - i) as f32 / scale / 10.0).min(1.0);
            let soft = near(i % w, w) * near(i / w, h);
            let dark = ((1.0 - (sum(d) + 1.0) / (sum(b) + 1.0)) * soft * (2.0 - soft)).min(most);
            d.copy_from_slice(&[0, 0, 0, if b[3] > 0 { (dark.clamp(0.0, 1.0) * 255.0) as u8 } else { 0 }]);
        }
        (w, h, with)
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
                let (c, x, y) = self.pane;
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

    /// Colour, how much it shines, and how much light it gives by itself. May bend the surface a little. `true`: it takes your colour.
    fn colour(&self, i: usize, p: V, n: &mut V) -> (Rgb, f32, f32, bool) {
        let t = &self.all[i].0;
        let q = t.inner(p);
        let grain = |k: f32| noise(p * k) - 0.5;
        // Woven: fine and rough.
        let woven = || 1.0 + (p.0 * 3.4).sin() * (p.1 * 3.4 + p.2 * 1.2).sin() * 0.045 + grain(1.7) * 0.10;
        let plain = |c: Rgb, gloss: f32| (c, gloss, 0.0, false);
        // Grey, this much lighter or darker.
        let yours = |k: f32, gloss: f32| ([(GREY * k.max(0.0)).powf(1.0 / 2.2); 3], gloss, 0.0, true);
        let planks = |k: f32| k * (1.0 + (noise(V(q.0 * 0.55, q.1 * 0.045, q.2 * 0.55 + t.at.0)) - 0.5) * 0.34 + (noise(V(q.0 * 1.9, q.1 * 0.09, q.2 * 1.9)) - 0.5) * 0.16);
        match t.of {
            Of::Paint(c) => plain(rgb(c).map(|v| v * (1.0 + grain(0.5) * 0.05)), 0.12),
            Of::Glaze(c) => plain(rgb(c), 0.5),
            Of::Cloth(c) => plain(rgb(c).map(|v| v * woven()), 0.0),
            Of::Felt(k) => yours(k * woven().powf(2.0), 0.0),
            Of::Enamel(k) => yours(k, 0.4),
            Of::Wood(k) => yours(planks(k), 0.16),
            Of::Slats => {
                let (k, front) = ((q.1 / 4.6).rem_euclid(1.0), q.2.abs() > 0.8);
                if front {
                    n.1 += (0.5 - k) * 1.1;
                    *n = n.unit();
                }
                yours(planks(if front && k > 0.86 { 0.42 } else { 0.96 }), 0.12)
            }
            Of::Panel => yours(planks(1.12) * (1.0 + 0.75 * print(q.0 / 7.4, (q.1 + 1.0) / 7.4, 0.08)), 0.16),
            Of::Wall => {
                if p.1 < 44.0 {
                    // Boards up to the rail.
                    let u = (p.0 / 17.0).rem_euclid(1.0);
                    let groove = 1.0 - ((u - 0.5).abs() * 17.0 - 7.2).clamp(0.0, 1.0) * 0.45;
                    yours(0.42 * groove, 0.12)
                } else {
                    yours(1.0 + grain(0.4) * 0.03, 0.02)
                }
            }
            // The front edge, down to the taskbar, is darker.
            Of::Boards => yours(if n.1 < 0.6 { 0.36 } else { 1.0 }, 0.14),
            Of::Rug(kind) => {
                let r = q.0.hypot(q.2);
                // Braided round and round, or along.
                let round = (r * 1.9).sin() * 0.10 + (q.2.atan2(q.0) * r * 0.55 + (r * 0.6).floor() * 1.7).sin() * 0.06;
                let along = (p.2 * 2.4).sin() * 0.08 + (p.0 * 1.6 + (p.2 * 0.76).floor() * 1.7).sin() * 0.06;
                let light = match kind {
                    0 => r > 41.5 || (24.5..28.5).contains(&r),
                    1 => q.0.abs() > 53.0 || (q.0 / 21.2 + 0.5).rem_euclid(1.0) > 0.72,
                    _ => false,
                };
                let braid = if kind == 0 { round } else { along };
                if light {
                    return plain(rgb(0xfbf1dc).map(|v| v * (0.95 + braid)), 0.0);
                }
                let k = match kind {
                    0 if r < 24.5 => 1.35,
                    1 if (q.0 / 21.2 + 0.5).rem_euclid(1.0) > 0.36 => 1.35,
                    2 => 1.1,
                    _ => 1.0,
                };
                yours(k * (0.92 + braid * 2.0), 0.0)
            }
            Of::Seams => {
                let a = q.0.atan2(q.1 + 3.0);
                let seam = ((a / 0.7).rem_euclid(1.0) - 0.5).abs() * 0.7 * q.0.hypot(q.1 + 3.0);
                yours(woven().powf(2.0) * (1.0 - (1.0 - seam / 1.5).clamp(0.0, 1.0) * 0.35), 0.0)
            }
            Of::Ribs => {
                let a = q.0.atan2(q.2);
                let rib = (a * 9.0).cos();
                // Prickles on the ridges, in rows.
                let spine = rib > 0.82 && (((q.1 + (a * 1.43).round() * 3.0) / 6.0).rem_euclid(1.0) - 0.5).abs() < 0.12;
                if spine {
                    return plain(rgb(0xfbf1dc), 0.0);
                }
                yours(woven() * (0.86 + 0.24 * rib), 0.0)
            }
            Of::House => {
                let (x, y) = (q.0, q.1 + 5.0);
                let d = if y > 0.0 { x.hypot(y) - 12.0 } else { x.abs() - 12.0 };
                let front = n.2 > 0.5;
                match d {
                    d if front && d < 0.0 => plain(rgb(0x33241f).map(|v| v * (1.0 + (y + 12.0) * -0.012)), 0.0),
                    d if front && d < 2.4 => plain(rgb(0xfbf1dc).map(|v| v * woven()), 0.0),
                    _ => yours(woven().powf(2.0) * 0.94, 0.0),
                }
            }
            Of::Soil => plain(rgb(0x5e402a).map(|v| v * (1.0 + grain(1.6) * 0.7)), 0.0),
            Of::Rope => {
                let k = q.1 * 1.75 + q.2.atan2(q.0) * 0.5;
                n.1 += k.cos() * 0.75;
                *n = n.unit();
                plain(rgb(0xe0c79a).map(|v| v * (0.90 + 0.14 * k.sin() + grain(2.2) * 0.16)), 0.0)
            }
            Of::Chest => {
                let front = t.at.2 > CHEST.2 + 5.0 && n.2 > 0.5;
                let (x, y) = ((p.0 - CHEST.0) / CHEST_SMALL, p.1 / CHEST_SMALL);
                let rim = (y > 29.5) as u8 as f32;
                let paw = if front { print(x / 7.0, (y - 15.0) / 7.0, 0.08) } else { 0.0 };
                plain(blend(blend(rgb(0xdc5f45), rgb(0xf7c948), rim), rgb(0xfbf1dc), paw), 0.2)
            }
            Of::Carton => {
                let front = t.at.2 > CORNER.2 + 5.0 && n.2 > 0.5;
                let tape = if front { ((q.0 - 13.0).abs() - 3.4).max(4.0 - q.1) } else { 1.0 };
                let paw = if front { print((q.0 + 9.0) / 7.5, (q.1 + 0.5) / 7.5, 0.08) } else { 0.0 };
                if paw > 0.5 || tape < 0.0 {
                    return if tape < 0.0 { plain(rgb(0xe6c58f), 0.1) } else { plain(rgb(0x8f5f35), 0.03) };
                }
                // Ribs of the paper inside.
                let rib = (p.0 * 1.3 + p.2 * 1.3).sin() * 0.02;
                yours(1.0 + rib + grain(0.8) * 0.14, 0.03)
            }
            Of::Print => plain(blend(rgb(0xfbf1dc), rgb(0xe9785c), print(q.0 / 9.0, (q.1 + 1.0) / 9.0, 0.06)), 0.1),
            Of::Fish => {
                // Above a wave, on its way to the right.
                let (x, y) = (q.0, q.1 - 0.8);
                let body = (x / 9.6).hypot(y / 4.8) - 1.0;
                let tail = ((x + 11.6).abs() - 3.2).max(y.abs() - (-(x + 8.6) * 0.95).max(0.0));
                let fin = ((x - 0.5) / 3.6).hypot((y - 4.6) / 2.4) - 1.0;
                let eye = (x - 5.6).hypot(y - 1.0) - 1.0;
                let wave = y + 8.2 + (x * 0.62).sin() * 1.1;
                let c = match () {
                    _ if eye < 0.0 => 0x33261c,
                    _ if body < 0.0 && (x - 1.6 - y * y * 0.06).abs() < 0.6 => 0xfbf1dc,
                    _ if body < 0.0 || tail < 0.0 || fin < 0.0 => 0xe9785c,
                    _ if wave < 0.0 => 0x3f9fa8,
                    _ => 0xe4f1ec,
                };
                plain(rgb(c), 0.1)
            }
            Of::Mirror => {
                let shine = ((q.0 + q.1 * 0.7) * 0.16).sin();
                let c = blend(rgb(0x9cc4cf), rgb(0xe6f4f5), (shine * 2.2).clamp(0.0, 1.0));
                (if self.night { c.map(|v| v * 0.7) } else { c }, 0.3, 0.1, false)
            }
            Of::Lamp => (rgb(if self.night { 0xffe2a0 } else { 0xfdf3dc }), 0.2, if self.night { 1.0 } else { 0.12 }, false),
            Of::Sky => {
                let (c, wx, wy) = self.pane;
                let (x, y) = ((p.0 - c.0) / wx, (p.1 - c.1) / wy);
                // As it was drawn, for a larger window.
                let (ax, ay) = (x * 52.0, y * 46.0);
                let hill = |k: f32, at: f32, o: f32| ((y - at - (x * k + o).sin() * 0.16) * wy * 1.4 + 0.5).clamp(0.0, 1.0);
                let sky = if self.night { blend(rgb(0x2b3a6b), rgb(0x121a3d), (y * 0.5 + 0.5).clamp(0.0, 1.0)) } else { blend(rgb(0xd8f0f4), rgb(0x7cc4e4), (y * 0.5 + 0.5).clamp(0.0, 1.0)) };
                let mut s = sky;
                if self.night {
                    let d = (ax + 28.0).hypot(ay - 26.0);
                    let bite = (ax + 23.0).hypot(ay - 29.0);
                    s = blend(s, rgb(0xfff2c4), (9.5 - d).clamp(0.0, 1.0) * (bite - 8.0).clamp(0.0, 1.0));
                    let g = V((ax / 11.0).floor(), (ay / 11.0).floor(), 4.0);
                    let at = ((g.0 + 0.2 + noise(g * 7.7) * 0.6) * 11.0, (g.1 + 0.2 + noise(g * 5.3) * 0.6) * 11.0);
                    let r = 1.2 * (noise(g * 3.9) - 0.35).max(0.0) * 1.6;
                    s = blend(s, [1.0; 3], ((r - (ax - at.0).hypot(ay - at.1)) * 2.5 + 0.3).clamp(0.0, 0.9) * (r > 0.0) as u8 as f32);
                } else {
                    for (cx, cy, k) in [(-26.0, 25.0, 1.0), (25.0, 14.0, 0.8)] {
                        let d = [(0.0, 0.0, 7.0), (8.0, -1.5, 5.5), (-8.0, -2.0, 5.0)].iter().map(|b| (ax - cx - b.0 * k).hypot(ay - cy - b.1 * k) - b.2 * k).fold(f32::MAX, f32::min);
                        s = blend(s, [1.0; 3], (0.5 - d).clamp(0.0, 0.95));
                    }
                }
                let (far, close) = if self.night { (rgb(0x24406a), rgb(0x1b3550)) } else { (rgb(0x9fd08a), rgb(0x6fae62)) };
                s = blend(far, s, hill(2.6, -0.38, 0.4));
                s = blend(close, s, hill(3.4, -0.66, 2.2));
                (s, 0.0, 1.0, false)
            }
        }
    }

    /// Premultiplied red, green, blue, alpha of one line of sight, and whether it takes your colour.
    fn look(&self, x: f32, y: f32, here: &[u16], all: &[u16]) -> ([f32; 4], bool) {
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
        let Some(i) = hit else { return ([0.0; 4], false) };
        let p = from + eye * t;
        let e = 0.12;
        let mut n = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)].iter().fold(V::default(), |n, k| n + *k * self.near(all, p + *k * e).0).unit();
        let (c, gloss, own, yours) = self.colour(i, p, &mut n);
        let c = c.map(|v| v.clamp(0.0, 1.0).powf(2.2));
        if own >= 1.0 {
            let k = if self.night { 1.0 } else { 0.98 };
            return ([c[0].powf(1.0 / 2.2) * k, c[1].powf(1.0 / 2.2) * k, c[2].powf(1.0 / 2.2) * k, 1.0], false);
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
            let (mid, wide, high) = self.pane;
            let w = p + sun * ((mid.2 - p.2) / sun.2);
            let (dx, dy) = ((w.0 - mid.0).abs(), w.1 - mid.1);
            let soft = |d: f32| (0.5 + d / 5.0).clamp(0.0, 1.0);
            soft(wide - dx) * soft(high - dy.abs()) * soft(dx - 2.5) * soft((dy - high * 0.146).abs() - 2.5)
        } * (p.2 > self.pane.0 .2 + 14.0) as u8 as f32;
        let sunny = if through > 0.01 { through * n.dot(sun).max(0.0) * self.lit(all, out, sun, 260.0, 14.0) } else { 0.0 };
        if self.night {
            add([0.10, 0.13, 0.26], open * (0.6 + 0.4 * high));
            add([0.12, 0.16, 0.30], n.dot(key).max(0.0) * self.lit(all, out, key, 300.0, 7.0));
            add([0.30, 0.42, 0.85], sunny * 0.75);
            let to = LAMP - p;
            let d = to.len();
            let l = to * (1.0 / d);
            let near = if d < 12.0 { 1.0 } else { self.lit(all, out, l, d - 10.0, 9.0) };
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
        let v = [0, 1, 2].map(|i| tone(c[i] * light[i] + spark * gloss * 0.5 + own * c[i]));
        ([v[0], v[1], v[2], 1.0], yours)
    }

    /// A part of it, `left, top, width, height`: what can be seen, and what throws shadows.
    fn view(&self, (left, top, wide, high): Frame, scale: f32, looks: usize, seen: impl Fn(&Thing) -> bool, there: impl Fn(&Thing) -> bool) -> Layers {
        let (w, h) = ((wide * scale).round() as usize, (high * scale).round() as usize);
        // What keeps its colour and what does not, in turns.
        let mut dots = vec![0u8; w * h * 8];
        let pick = |of: &dyn Fn(&Thing) -> bool| -> Vec<u16> { (0..self.all.len() as u16).filter(|i| of(&self.all[*i as usize].0)).collect() };
        let (seen, all) = (pick(&seen), pick(&there));
        const TILE: usize = 16;
        let strips = std::sync::Mutex::new(dots.chunks_mut(w * 8 * TILE).enumerate());
        let next = || strips.lock().ok().and_then(|mut s| s.next());
        let work = || {
            while let Some((row, dots)) = next() {
                for tx in (0..w).step_by(TILE) {
                    let mid = |t: usize| (t as f32 + TILE as f32 / 2.0) / scale;
                    let (cx, cy) = (left + mid(tx), top - mid(row * TILE));
                    let half = TILE as f32 * 0.71 / scale;
                    let (s, c) = ABOVE.sin_cos();
                    let here: Vec<u16> = seen
                        .iter()
                        .copied()
                        .filter(|i| {
                            let (t, r) = &self.all[*i as usize];
                            (t.at.0 - cx).hypot(t.at.1 * c - t.at.2 * s - cy) < r + half
                        })
                        .collect();
                    if here.is_empty() {
                        continue;
                    }
                    for y in 0..dots.len() / (w * 8) {
                        for x in tx..(tx + TILE).min(w) {
                            let mut sum = [0.0f32; 8];
                            for k in 0..looks * looks {
                                let o = |i: usize| (i as f32 + 0.5) / looks as f32;
                                let (v, yours) = self.look(left + (x as f32 + o(k % looks)) / scale, top - ((row * TILE + y) as f32 + o(k / looks)) / scale, &here, &all);
                                (0..4).for_each(|i| sum[i + yours as usize * 4] += v[i]);
                            }
                            let i = (y * w + x) * 8;
                            for (to, from) in [2, 1, 0, 3, 6, 5, 4, 7].into_iter().enumerate() {
                                dots[i + to] = (sum[from] / (looks * looks) as f32 * 255.0 + 0.5) as u8;
                            }
                        }
                    }
                }
            }
        };
        let hands = std::thread::available_parallelism().map_or(4, |n| (n.get() - 1).clamp(1, 12));
        std::thread::scope(|t| (0..hands).for_each(|_| drop(t.spawn(work))));
        let half = |from: usize| (w, h, dots.chunks(8).flat_map(|d| d[from..from + 4].iter().copied()).collect());
        Layers { plain: half(0), dyed: half(4) }
    }
}
/// Pictures side by side on one sheet, each at its cell.
pub fn sheet(wide: f32, high: f32, scale: f32, all: impl Iterator<Item = ((f32, f32), Picture)>) -> Picture {
    let (w, h) = ((wide * scale).ceil() as usize, (high * scale).ceil() as usize);
    let mut dots = vec![0u8; w * h * 4];
    for ((x, y), (pw, ph, from)) in all {
        let (x, y) = ((x * scale).round() as usize, (y * scale).round() as usize);
        for row in 0..ph.min(h - y) {
            let n = pw.min(w - x) * 4;
            let to = ((y + row) * w + x) * 4;
            dots[to..to + n].copy_from_slice(&from[row * pw * 4..row * pw * 4 + n]);
        }
    }
    (w, h, dots)
}

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}
/// The print of a paw, about two units high, 1 inside.
pub fn print(x: f32, y: f32, soft: f32) -> f32 {
    let mut d = (x / 0.62).hypot((y + 0.38) / 0.50) - 1.0;
    for (tx, ty) in [(-0.74, 0.16), (-0.28, 0.58), (0.28, 0.58), (0.74, 0.16)] {
        d = d.min(((x - tx) / 0.21).hypot((y - ty) / 0.29) - 1.0);
    }
    (0.5 - d * 0.4 / soft).clamp(0.0, 1.0)
}

/// One thing of the kitchen, cut out.
fn single(name: &str, scale: f32, looks: usize) -> Picture {
    use Of::*;
    use Shape::*;
    let mut v: Vec<Thing> = vec![];
    macro_rules! put {
        ($x:expr, $y:expr, $z:expr, $s:expr, $of:expr) => {
            v.push(Thing::new(V($x, $y, $z), $s, $of))
        };
    }
    let mut frame = (-22.0, 36.0, 44.0, 44.0);
    match name {
        "water" => {
            put!(0.0, 12.0, 0.0, Post(12.0, 10.0, 4.0), Glaze(0x6fc1c9));
            put!(0.0, 23.0, 0.0, Post(1.4, 8.6, 1.0), Glaze(0xbfeaf2));
            put!(-8.0, 20.0, 0.0, Stick(V(-6.0, 5.0, 0.0), 2.6, 1.8), Glaze(0x6fc1c9));
            for i in 0..8 {
                let a = -1.4 + i as f32 * 0.35;
                put!(10.0 + a.cos() * 6.0, 13.0 + a.sin() * 7.0, 0.0, Ball(1.7), Glaze(0x3f9fa8));
            }
        }
        "brush" => {
            put!(4.0, 19.0, 0.0, Block(V(12.0, 3.0, 5.0), 2.6), Paint(0xe9785c));
            put!(-8.0, 19.0, 0.0, Stick(V(-11.0, 7.0, 0.0), 2.6, 3.0), Paint(0xe9785c));
            for x in 0..8 {
                for z in [-2.5, 2.5] {
                    put!(-5.0 + x as f32 * 2.6, 16.0, z, Stick(V(0.0, -7.0, 0.0), 0.6, 0.5), Paint(0xfbf1dc));
                }
            }
        }
        "fridge" => {
            put!(0.0, 42.0, 0.0, Block(V(23.0, 39.0, 16.0), 6.0), Glaze(0xe9785c));
            put!(0.0, 25.0, 16.0, Block(V(21.0, 20.5, 2.4), 2.2), Glaze(0xef8a6f));
            put!(0.0, 62.5, 16.0, Block(V(21.0, 15.6, 2.4), 2.2), Glaze(0xef8a6f));
            for (y, h) in [(35.0, 6.5), (55.0, 5.5)] {
                put!(-15.5, y, 21.0, Block(V(1.6, h, 1.8), 1.4), Paint(0xfbf1dc));
            }
            for x in [-16.0, 16.0] {
                put!(x, 2.0, 8.0, Post(2.4, 3.4, 1.0), Paint(0x5a3a2a));
            }
            put!(6.0, 64.0, 18.6, Block(V(8.0, 8.6, 0.8), 0.4), Print);
            frame = (-34.0, 90.0, 68.0, 96.0);
        }
        "stove" => {
            put!(0.0, 21.0, 0.0, Block(V(24.0, 18.0, 16.0), 5.0), Glaze(0xfbf1dc));
            put!(0.0, 39.6, 0.0, Block(V(25.0, 1.8, 17.0), 1.6), Glaze(0x3f7f8c));
            put!(0.0, 17.0, 16.0, Block(V(18.0, 10.5, 2.0), 2.4), Glaze(0x3f7f8c));
            put!(0.0, 17.0, 17.6, Block(V(13.5, 7.0, 1.4), 2.0), Paint(0xf0b62f));
            put!(0.0, 30.4, 17.6, Block(V(14.0, 1.2, 1.4), 1.0), Paint(0xfbf1dc));
            for x in [-15.0, -5.0, 5.0, 15.0] {
                put!(x, 35.0, 16.0, Ball(2.0), Paint(0xe9785c));
            }
            for x in [-17.0, 17.0] {
                put!(x, 2.0, 8.0, Post(2.4, 3.0, 1.0), Paint(0x5a3a2a));
            }
            put!(0.0, 48.0, 0.0, Post(7.0, 13.0, 3.0), Glaze(0xe9785c));
            put!(0.0, 56.0, 0.0, Post(1.6, 13.6, 1.4), Glaze(0xef8a6f));
            put!(0.0, 59.0, 0.0, Ball(2.4), Paint(0xfbf1dc));
            for s in [-1.0, 1.0] {
                put!(s * 13.0, 50.0, 0.0, Stick(V(s * 4.0, 0.6, 0.0), 1.8, 1.6), Paint(0x5a3a2a));
            }
            frame = (-34.0, 90.0, 68.0, 96.0);
        }
        _ => {}
    }
    let d = Diorama { all: v.into_iter().map(|t| (t, t.reach())).collect(), night: false, pane: ELSEWHERE };
    d.view(frame, scale, looks, |_| true, |_| true).plain
}
/// The pictures for `goods` that do not come from Blender, four dots to a unit: into `res/kitchen` with them.
pub fn goods(dir: &str) -> windows::core::Result<()> {
    let _ = std::fs::create_dir_all(dir);
    for n in ["fridge", "stove", "water", "brush"] {
        let (w, h, d) = single(n, 4.0, 3);
        crate::sheet::png(&format!("{dir}/{n}.png"), w as u32, h as u32, 1.0, None, |pen| pen.dots(0, 0, w, h, &d))?;
    }
    Ok(())
}
