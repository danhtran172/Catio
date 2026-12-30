//! What the things in the playroom do when you click them. Every one of them has something of its own: it sways, hops or turns, or something flies out of
//! it, and some of them stay as you left them: a lamp that is lit, curtains that are drawn, candles that are out.
//!
//! What moves is taken out of the picture of the room (`decor::Off`) and put on again bent, dot by dot (`bend`). All the rest is drawn over it here.
//! Places are units of the picture of the room, like everywhere in `decor`: x to the right, v up.
use crate::decor::{part, Decor, Off, Offs, Slot, DIAL, FINE, HANDS, SLOTS};
use crate::diorama::{Picture, HIGH, LEFT, TOP, WIDE};
use crate::pen::{bx, ink, Box2, Ink, Pen};
use crate::pose::Act;
use crate::tune::{self, Song};
use crate::coin;
use std::f32::consts::{PI, TAU};
use Slot::*;

/// Nothing flies out of the room.
const ROOM: Box2 = bx(LEFT + 5.0, 5.0 - TOP, WIDE - 10.0, HIGH - 10.0);
/// How far a thing may move out of its frame.
const AIR: f32 = 22.0;
/// The same as far down as the floor goes: before it there is only the edge of it.
const ON_FLOOR: Box2 = bx(ROOM.x, ROOM.y, ROOM.w, 22.0 - ROOM.y);
const INK: u32 = 0x332a2a;
/// How far up in the picture one goes with a step into the room.
const ABOVE_FLOOR: f32 = 0.324;

/// Something that happens right now.
#[derive(Clone, Copy, Debug)]
struct Trick {
    slot: Slot,
    style: usize,
    /// Seconds since the click, and where that was.
    t: f32,
    at: (f32, f32),
    seed: u32,
}
/// How a thing was left. Only as long as it is this one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Left {
    style: usize,
    n: u8,
    was: u8,
}
#[derive(Default)]
pub struct Tricks {
    now: Vec<Trick>,
    left: [Left; SLOTS],
    seed: u32,
    /// Who plays, and for how long already.
    song: Option<(Slot, f32)>,
}

/// How many ways there are to leave it. Most things have one.
fn ways(s: Slot, style: usize) -> u8 {
    match (s, style) {
        (Curtain, 1 | 5 | 6) | (Tree, 6) | (Shelf, 6) | (Corner, 3) => 2,
        (Picture, 3) => 6,
        _ => 1,
    }
}
pub fn sings(s: Slot, style: usize) -> Option<Song> {
    match (s, style) {
        (Shelf, 5) => Some(Song::Radio),
        (Corner, 5) => Some(Song::Waltz),
        _ => None,
    }
}
/// Seconds that it takes.
fn lasts(s: Slot, style: usize) -> f32 {
    match (s, style) {
        (Wall, 0) => 3.4,
        (Wall, 3) => 2.2,
        (Wall, 4) => 2.8,
        (Wall, 5 | 7) => 4.6,
        (Wall, _) => 2.4,
        (Floor, 2) => 4.6,
        (Floor, 4) => 3.2,
        (Floor, 6) => 6.0,
        (Floor, _) => 2.0,
        (Curtain, 1 | 5) => 0.9,
        (Curtain, 0 | 3) => 4.0,
        (Rug, 0 | 4) => 2.6,
        (Rug, 5) => 4.4,
        (Closet, _) => 2.6,
        (Tree, 1) => 3.4,
        (Tree, 4 | 5) => 4.4,
        (Picture, 2 | 3) => 1.4,
        (Picture, 4) => 2.0,
        (Corner, 3) => 1.4,
        (Corner, 6) => 3.8,
        (Shelf, 3) => 4.2,
        _ => 3.0,
    }
}
/// What of it moves by itself meanwhile.
fn moves(s: Slot, style: usize) -> Off {
    if part(s, style).is_some() {
        return Off::Part;
    }
    match (s, style) {
        (Wall | Floor, _) | (Curtain, 6) | (Closet, 0 | 1 | 4 | 6) | (Tree, 1) | (Picture, 2 | 3 | 4) => Off::None,
        _ => Off::All,
    }
}
/// What the cat thinks of it once it is there.
fn answer(s: Slot, style: usize) -> Act {
    match (s, style) {
        (Wall, 4 | 5) | (Tree, 5) | (Curtain, 6) | (Picture, 1 | 3 | 5) => Act::LookUp,
        (Wall, 7) | (Shelf, 3) => Act::Chatter,
        (Wall, _) => Act::Sit,
        (Floor, 4 | 6) | (Curtain, 0 | 3) | (Corner, 0) | (Tree, 4) => Act::Bat,
        (Floor, _) => Act::Sit,
        (Curtain, 4) | (Picture, 6) => Act::Swipe,
        (Curtain, 5) => Act::Startle,
        (Rug, 1 | 5) => Act::Loaf,
        (Rug, 2) => Act::Five,
        (Rug, _) => Act::Roll,
        (Tree, 0 | 3) => Act::Rake,
        (Tree, 6) | (Shelf, 2) => Act::Cheer,
        (Picture, 2) => Act::Proud,
        (Picture, 4) => Act::Shy,
        (Shelf, 4) => Act::Wave,
        (Shelf, 5) => Act::Vibe,
        (Corner, 5) => Act::Dance,
        (Corner, 3) => Act::Blink,
        (Corner, 6) => Act::Pounce,
        _ => Act::Tilt,
    }
}

// Shapes in time.

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Up and down again once, from 0 to 1.
fn hump(t: f32) -> f32 {
    if (0.0..1.0).contains(&t) { (t * PI).sin() } else { 0.0 }
}
/// To and fro, less and less.
fn shake(t: f32, fast: f32, tired: f32) -> f32 {
    if t > 0.0 { (t * fast).sin() * (-t * tired).exp() } else { 0.0 }
}
/// Something that is there from `a` to `b`, and comes and goes softly.
fn during(t: f32, a: f32, b: f32) -> f32 {
    (((t - a) / 0.3).min((b - t) / 0.6)).clamp(0.0, 1.0)
}
/// Any number from 0 to 1, always the same one for the same question.
fn any(seed: u32, i: usize, what: u32) -> f32 {
    let mut n = seed.wrapping_mul(0x9e37_79b1) ^ (i as u32).wrapping_mul(0x85eb_ca6b) ^ what.wrapping_mul(0xc2b2_ae35);
    n ^= n >> 15;
    n = n.wrapping_mul(0x2c1b_3c6d);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297a_2d39);
    ((n ^ n >> 15) >> 8) as f32 / (1u32 << 24) as f32
}

// Bending. Each of these says where in the picture as it is what is seen at `x`, `v` comes from.

type P = (f32, f32);
fn turned((x, v): P, (px, pv): P, a: f32) -> P {
    let ((sin, cos), dx, dv) = (a.sin_cos(), x - px, v - pv);
    (px + dx * cos - dv * sin, pv + dx * sin + dv * cos)
}
fn grown((x, v): P, (px, pv): P, sx: f32, sv: f32) -> P {
    (px + (x - px) / sx, pv + (v - pv) / sv)
}
/// Turned like something that lies on the floor.
fn spun((x, v): P, (px, pv): P, a: f32) -> P {
    let (x, z) = turned((x, (v - pv) / ABOVE_FLOOR), (px, 0.0), a);
    (x, pv + z * ABOVE_FLOOR)
}
/// Things side by side, each turned about a place of its own. `at` has the middle of each, and `half` of the way to the next one belongs to it.
fn hung(p: P, at: impl Iterator<Item = (P, f32)>, half: f32) -> P {
    for (from, a) in at {
        let q = turned(p, from, a);
        if (q.0 - from.0).abs() <= half {
            return q;
        }
    }
    (f32::NAN, 0.0)
}

impl Tricks {
    /// You click it. The answer of the cat.
    pub fn touch(&mut self, slot: Slot, style: usize, at: P) -> Act {
        self.seed = self.seed.wrapping_add(1);
        self.now.retain(|t| t.slot != slot);
        self.now.push(Trick { slot, style, t: 0.0, at, seed: self.seed });
        let l = &mut self.left[slot as usize];
        if l.style != style {
            *l = Left { style, n: 0, was: 0 };
        }
        (l.was, l.n) = (l.n, (l.n + 1) % ways(slot, style));
        if let Some(song) = sings(slot, style) {
            // One of them plays, and clicked again it is quiet.
            if self.song.is_some_and(|s| s.0 == slot) {
                self.hush();
            } else {
                self.song = Some((slot, 0.0));
                tune::play(song);
            }
        }
        answer(slot, style)
    }
    pub fn hush(&mut self) {
        if self.song.take().is_some() {
            tune::stop();
        }
    }
    /// The room goes away, and everything is as it was.
    pub fn end(&mut self) {
        self.hush();
        (self.now, self.left) = (vec![], Default::default());
    }
    pub fn step(&mut self, dt: f32, d: &Decor) {
        self.now.iter_mut().for_each(|t| t.t += dt);
        self.now.retain(|t| t.t < lasts(t.slot, t.style) && d.style(t.slot) == Some(t.style));
        if let Some((slot, t)) = &mut self.song {
            *t += dt;
            let song = d.style(*slot).and_then(|i| sings(*slot, i));
            if song.is_none_or(|s| *t > s.long()) {
                self.hush();
            }
        }
    }
    pub fn moving(&self) -> bool {
        !self.now.is_empty() || self.song.is_some()
    }
    fn trick(&self, s: Slot, d: &Decor) -> Option<&Trick> {
        self.now.iter().find(|t| t.slot == s && d.style(s) == Some(t.style))
    }
    /// How it was left, and how it was before that.
    fn left(&self, s: Slot, d: &Decor) -> (u8, u8) {
        let l = self.left[s as usize];
        if d.style(s) == Some(l.style) { (l.n, l.was) } else { (0, 0) }
    }
    /// From one of two ways to the other: 0 is how it came.
    fn way(&self, s: Slot, d: &Decor, over: f32) -> f32 {
        let (n, was) = self.left(s, d);
        let p = self.trick(s, d).map_or(1.0, |t| ease(t.t / over));
        was as f32 + (n as f32 - was as f32) * p
    }
    fn plays(&self, s: Slot, d: &Decor) -> Option<f32> {
        self.song.filter(|p| p.0 == s && d.style(s).and_then(|i| sings(s, i)).is_some()).map(|p| p.1)
    }
    /// What the room is put together without.
    pub fn offs(&self, d: &Decor) -> Offs {
        Slot::ALL.map(|s| {
            let Some(style) = d.style(s) else { return Off::None };
            let stays = match (s, style) {
                (Curtain, 1 | 5) => self.left(s, d).0 == 1,
                (Tree, 6) | (Shelf, 6) => self.left(s, d).0 == 1,
                _ => self.plays(s, d).is_some(),
            };
            if stays || self.trick(s, d).is_some() { moves(s, style) } else { Off::None }
        })
    }

    /// Where a dot of this thing comes from.
    fn bend(&self, s: Slot, d: &Decor, (mx, mv): P) -> Box<dyn Fn(P) -> P + '_> {
        let style = d.style(s).unwrap_or(0);
        let t = self.trick(s, d).map_or(99.0, |t| t.t);
        let all = lasts(s, style);
        // It begins and ends where it always is.
        let env = ((t / 0.3).min((all - t) / 0.7)).clamp(0.0, 1.0);
        match (s, style) {
            (Curtain, 0 | 3) => Box::new(move |(x, v)| {
                let h = ((166.0 - v) / 74.0).clamp(0.0, 1.0);
                (x - h * h.sqrt() * (7.0 * shake(t, 3.6, 0.55) + env * 1.3 * (t * 9.0 + v * 0.11 + x * 0.05).sin()), v)
            }),
            (Curtain, 1) => {
                // The inner edge of each half goes to the middle.
                let edge = 23.0 * (1.0 - self.way(s, d, 0.8)) + 0.2;
                Box::new(move |(x, v)| {
                    let u = x + 30.2;
                    let from = if u.abs() < edge { u * 23.0 / edge } else { u.signum() * (23.0 + (u.abs() - edge) * 27.0 / (50.0 - edge)) };
                    let h = ((166.0 - v) / 74.0).clamp(0.0, 1.0);
                    (from - 30.2 - h * 2.0 * shake(t - 0.3, 9.0, 3.0), v)
                })
            }
            (Curtain, 2) => Box::new(move |(x, v)| {
                let h = ((166.0 - v) / 24.0).clamp(0.0, 1.2);
                (x - h * h * 4.0 * shake(t, 5.0, 0.8), v - h * h * 3.4 * env * (t * 8.0 - x * 0.13).sin())
            }),
            (Curtain, 4) => {
                let from = self.trick(s, d).map_or(-30.0, |t| t.at.0);
                Box::new(move |(x, v)| {
                    if v > 162.6 {
                        return (x, v);
                    }
                    let i = ((x + 75.6) / 5.66).round() as i32;
                    let of = |i: i32| {
                        let at = i as f32 * 5.66 - 75.6;
                        ((at, 164.0), 0.24 * shake(t - (at - from).abs() * 0.011, 5.2, 0.95) * if at < from { -1.0 } else { 1.0 })
                    };
                    hung((x, v), [0, 1, -1, 2, -2, 3, -3].into_iter().map(|j| i + j).filter(|i| (0..17).contains(i)).map(of), 2.83)
                })
            }
            (Curtain, 5) => {
                let k = 1.0 - 0.70 * self.way(s, d, 0.8);
                Box::new(move |(x, v)| {
                    // The hem with its bow and its tassels keeps its shape.
                    let low = 163.0 - 41.0 * k;
                    let swing = 3.0 * shake(t - 0.5, 11.0, 4.0);
                    if v > 163.0 {
                        (x, v)
                    } else if v > low {
                        (x, 163.0 - (163.0 - v) / k)
                    } else {
                        (x - swing * ((low - v) / 10.0).min(1.0), 122.0 - (low - v))
                    }
                })
            }
            (Rug, 0) => Box::new(move |p| spun(p, (mx, mv), 2.0 * TAU * ease(t / 2.5))),
            (Rug, 1) => Box::new(move |(x, v)| (x, v - env * (4.0 + 3.0 * (t * 6.0 - x * 0.09).sin()))),
            (Rug, 2) => Box::new(move |p| {
                let (x, v) = grown(p, (mx, mv - 8.0), 1.0 + 0.05 * shake(t, 11.0, 1.4), 1.0 + 0.16 * shake(t, 11.0, 1.4));
                spun((x, v - 6.0 * hump((t * 2.2) % 1.0) * (-t * 1.2).exp()), (mx, mv), 0.16 * shake(t, 8.0, 1.1))
            }),
            (Rug, 3) => Box::new(move |(x, v)| {
                let k = (x - mx) / 50.0;
                (x, v - env * (5.0 * (t * 6.6).sin().abs() + 6.0 * k * (t * 13.0 - k * 1.2).sin() + 2.0 * k * k))
            }),
            (Rug, 4) => Box::new(move |p| spun(p, (mx, mv), -TAU / 8.0 * 6.0 * ease(t / 2.5))),
            (Rug, 5) => Box::new(move |(x, v)| (x - env * 5.0 * (t * 1.5).sin(), v - ease(env) * (8.0 + 1.6 * (t * 3.0 - x * 0.06).sin()))),
            (Rug, 6) => Box::new(move |(x, v)| spun((x, v - 4.0 * hump((t * 1.8) % 1.0) * (-t).exp()), (mx, mv), 0.12 * shake(t, 9.0, 0.9))),
            (Closet, 2) => Box::new(move |(x, v)| (x - 1.7 * shake(t, 52.0, 2.6) * (v / 60.0).clamp(0.2, 1.0), v)),
            (Closet, 3) => Box::new(move |(x, v)| {
                // Its ears twitch.
                let ear = if v > 131.0 { (v - 131.0) * 0.22 * shake(t, 21.0, 1.6) * (x - mx).signum() } else { 0.0 };
                (x - 0.5 * env * (t * 60.0).sin() - ear, v)
            }),
            (Closet, 5) => Box::new(move |p| grown(p, (mx, 4.0), 1.0 + 0.045 * shake(t, 30.0, 5.0), 1.0 - 0.03 * shake(t, 30.0, 5.0))),
            (Tree, 0) => Box::new(move |(x, v)| (x - 4.2 * shake(t, 8.0, 1.3) * (v / 74.0).clamp(0.0, 1.1).powi(2), v)),
            (Tree, 2) => Box::new(move |(x, v)| {
                let h = ((v - 6.0) / 70.0).clamp(0.0, 1.0);
                (x - env * 7.0 * h * (t * 6.3 - h * 2.4).sin(), v - env * 1.8 * h * (t * 12.6).sin())
            }),
            (Tree, 3) => Box::new(move |(x, v)| {
                let (cx, wait) = if x < 129.5 { (111.6, 0.0) } else { (151.0, 0.12) };
                let k = 0.15 * shake(t - wait, 12.0, 1.5);
                let w = ((v - 4.0) / 24.0).clamp(0.0, 1.0);
                (cx + (x - cx) / (1.0 - k * 0.5 * w), if v > 4.0 { 4.0 + (v - 4.0) / (1.0 + k) } else { v })
            }),
            (Tree, 4) => Box::new(move |(x, v)| {
                let h = ((v - 8.0) / 74.0).clamp(0.0, 1.0);
                (x - h * h * (5.0 * shake(t, 5.0, 0.7) + env * 0.8 * (t * 15.0 + v * 0.3).sin()), v)
            }),
            (Tree, 5) => Box::new(move |(x, v)| {
                let k = ((x - 151.0) / 16.0).clamp(0.0, 1.2);
                (x, v - env * 3.0 * k * (x * 0.42 - t * 13.0).sin())
            }),
            (Picture, 0 | 1) => Box::new(move |p| turned(p, (-132.2, 182.0), if style == 0 { 0.26 } else { 0.07 } * shake(t, 5.4, 0.7))),
            (Picture, 5) => Box::new(move |p| {
                // The upper end of the tail is behind the clock.
                if p.1 > 150.5 { (f32::NAN, 0.0) } else { turned(p, (mx - 1.0, 155.0), 0.62 * env * (t * 5.2).sin()) }
            }),
            (Picture, 6) => Box::new(move |(x, v)| {
                let at = [(-153.0, 172.0), (-139.0, 167.8), (-125.0, 167.8), (-111.0, 172.0)];
                let i = at.iter().position(|a| (x - a.0).abs() <= 7.0);
                // The line itself stays.
                if i.is_none_or(|i| v > at[i].1 + 2.6) {
                    return (x, v);
                }
                let of = |i: usize| (at[i], 0.42 * shake(t - i as f32 * 0.09, 6.4, 0.9));
                hung((x, v), (0..4).map(move |j| (i.unwrap_or(0) + j) % 4).map(of), 7.4)
            }),
            (Shelf, 0) => Box::new(move |(x, v)| {
                let i = if x < 84.0 { ((x - 42.5) / 5.3).floor().clamp(0.0, 6.0) } else { 8.0 };
                (x, v - 8.0 * hump((t - i * 0.13) / 0.42) - 4.0 * hump((t - 1.4 - i * 0.13) / 0.36))
            }),
            (Shelf, 1) => Box::new(move |(x, v)| {
                let i = if x < 66.0 { 0.0 } else if x < 92.0 { 1.0 } else { 2.0 };
                let h = ((v - 127.0) / 20.0).clamp(0.0, 1.0);
                (x - env * 4.6 * h * (t * 7.0 + i * 0.7).sin(), v)
            }),
            (Shelf, 2) => Box::new(move |(x, v)| {
                let (cx, wait) = if x < 88.0 { (72.0, 0.0) } else { (96.0, 0.21) };
                let u = ((t - wait).max(0.0) * 2.4).min(6.0);
                let (up, k) = (hump(u % 1.0), if u < 6.0 { 0.10 * (1.0 - hump(u % 1.0) * 1.8) } else { 0.0 });
                let k = if u > 0.0 { k * env } else { 0.0 };
                (cx + (x - cx) / (1.0 + k * 0.6), 117.0 + (v - 117.0 - 9.0 * up * (1.0 - u / 8.0)) / (1.0 - k))
            }),
            (Shelf, 3) => {
                // Once round and back, and it looks where it swims.
                let a = PI + TAU * 2.0 * ease(t / all);
                let look = -a.cos();
                let look = if look.abs() < 0.22 { 0.22 * if look < 0.0 { -1.0 } else { 1.0 } } else { look.signum() * look.abs().sqrt() };
                let (dx, dv) = (5.6 * a.sin(), 2.2 * (1.0 - (a * 1.5 + PI / 2.0).cos()));
                Box::new(move |(x, v)| (mx + (x - mx - dx) / look, v - dv))
            }
            (Shelf, 4) => Box::new(move |p| turned(p, (49.2, 130.5), env * 0.42 * (0.4 - (t * 8.0).cos()))),
            (Shelf, 5) => {
                let beat = self.plays(s, d).map_or(0.0, |t| (t * PI * Song::Radio.beat()).sin().abs());
                Box::new(move |(x, v)| {
                    if x < 90.0 {
                        grown((x, v), (60.0, 117.0), 1.0 - 0.02 * beat, 1.0 + 0.035 * beat)
                    } else {
                        (x - 2.6 * (beat - 0.5) * ((v - 126.0) / 12.0).clamp(0.0, 1.0), v)
                    }
                })
            }
            (Corner, 0) => Box::new(move |(x, v)| {
                let h = ((v - 40.0) / 60.0).clamp(0.0, 1.0);
                (x - 8.0 * h * h.sqrt() * shake(t, 7.0, 1.1) - env * 0.7 * h * (t * 21.0 + x * 0.3).sin(), v)
            }),
            (Corner, 1) => Box::new(move |p| turned(p, (if (t * 9.0).sin() > 0.0 { 88.0 } else { 40.0 }, 14.0), 0.055 * shake(t, 9.0, 1.4))),
            (Corner, 2) => Box::new(move |p| {
                let k = shake(t, 10.0, 1.7);
                grown(p, (mx, 13.0), 1.0 + 0.10 * k, 1.0 - 0.24 * k)
            }),
            (Corner, 3) => {
                let pull = 6.0 * hump(t / 0.34);
                let a = 0.5 * shake(t - 0.3, 9.0, 2.6);
                Box::new(move |(x, v)| turned((x, v + pull * ((86.0 - v) / 10.0).clamp(0.0, 1.0)), (mx, 84.0), a))
            }
            (Corner, 4) => Box::new(move |(x, v)| {
                let h = ((v - 14.0) / 90.0).clamp(0.0, 1.0);
                (x - 4.0 * h * shake(t, 9.0, 1.2) - env * 0.8 * (1.0 - h) * h * 4.0 * (t * 17.0 + v * 0.2).sin(), v)
            }),
            (Corner, 5) => {
                let beat = self.plays(s, d).map_or(0.0, |t| hump((t * Song::Waltz.beat()) % 1.0));
                Box::new(move |(x, v)| {
                    let h = ((v - 60.0) / 10.0).clamp(0.0, 1.0);
                    let k = 1.0 + 0.045 * beat * h;
                    (78.0 + (x - 78.0) / k, 62.0 + (v - 62.0) / k)
                })
            }
            (Corner, 6) => Box::new(move |p| turned(p, (mx, mv), -TAU * ease(t / 0.8))),
            _ => Box::new(|p| p),
        }
    }
    /// It is not there at all right now: a flame that is out.
    fn out(&self, s: Slot, d: &Decor) -> bool {
        matches!((s, d.style(s)), (Tree | Shelf, Some(6))) && self.way(s, d, 0.5) > 0.5
    }
    /// The thing as it is right now, `k` dots to a unit, and where its left upper corner is from that of the room. `all` is what was taken out.
    pub fn cast(&self, s: Slot, d: &Decor, all: &Picture, k: f32) -> Option<(i32, i32, Picture)> {
        if self.out(s, d) {
            return None;
        }
        let (left, top, wide, high) = s.frame();
        let (w, h, dots) = all;
        // The middle of what there is.
        let inked = |i: usize| dots[i * 4 + 3] > 40;
        let (mut x0, mut x1, mut y0, mut y1) = (*w, 0, *h, 0);
        for i in (0..w * h).filter(|i| inked(*i)) {
            (x0, x1, y0, y1) = (x0.min(i % w), x1.max(i % w), y0.min(i / w), y1.max(i / w));
        }
        let mid = (left + (x0 + x1 + 1) as f32 / 2.0 / FINE, top - (y0 + y1 + 1) as f32 / 2.0 / FINE);
        let bend = self.bend(s, d, mid);
        let (ox, oy) = (((left - AIR - LEFT) * k).floor() as i32, ((TOP - top - AIR) * k).floor() as i32);
        let (tw, th) = (((wide + 2.0 * AIR) * k) as usize, ((high + 2.0 * AIR) * k) as usize);
        let mut out = vec![0u8; tw * th * 4];
        for (i, o) in out.chunks_mut(4).enumerate() {
            let x = LEFT + (ox as f32 + (i % tw) as f32 + 0.5) / k;
            let v = TOP - (oy as f32 + (i / tw) as f32 + 0.5) / k;
            let (x, v) = bend((x, v));
            let (x, y) = ((x - left) * FINE - 0.5, (top - v) * FINE - 0.5);
            if !(x > -1.0 && y > -1.0 && x < *w as f32 && y < *h as f32) {
                continue;
            }
            let (cx, cy) = (x.floor(), y.floor());
            let (fx, fy) = (x - cx, y - cy);
            let (cx, cy) = (cx as i32, cy as i32);
            let mut sum = [0.5f32; 4];
            for (dx, dy, much) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
                let (x, y) = (cx + dx, cy + dy);
                if much > 0.0 && x >= 0 && y >= 0 && x < *w as i32 && y < *h as i32 {
                    let j = (y as usize * w + x as usize) * 4;
                    (0..4).for_each(|c| sum[c] += dots[j + c] as f32 * much);
                }
            }
            (0..4).for_each(|c| o[c] = sum[c] as u8);
        }
        Some((ox, oy, (tw, th, out)))
    }

    /// The wall and the floor, if something happens on them.
    pub fn grounds(&self, d: &Decor) -> impl Iterator<Item = Slot> + '_ {
        let d = *d;
        [Wall, Floor].into_iter().filter(move |s| self.trick(*s, &d).is_some())
    }
    /// What happens on the wall or on the floor, behind all that stands there.
    pub fn ground(&self, pen: &Pen, s: Slot, d: &Decor) {
        let Some(t) = self.trick(s, d).copied() else { return };
        let light = lighter(d.dye(s), 0.55);
        pen.within(if s == Floor { ON_FLOOR } else { ROOM }, |pen| match s {
            Wall => wall(pen, &t, light, d.dye(s)),
            _ => floor(pen, &t, light, d.dye(s)),
        });
    }
    /// All that is over the things, also when nothing moves. `time` is that of the clock, in minutes.
    pub fn over(&self, pen: &Pen, d: &Decor, night: bool, time: f32) {
        pen.within(ROOM, |pen| self.above(pen, d, night, time));
    }
    fn above(&self, pen: &Pen, d: &Decor, night: bool, time: f32) {
        for s in Slot::ROOM.into_iter().filter(|s| !matches!(s, Wall | Floor)) {
            let Some(style) = d.style(s) else { continue };
            self.rests(pen, s, style, d, night, time);
            if let Some(t) = self.trick(s, d) {
                happens(pen, t, d, self.left(s, d));
            }
            if let Some(t) = self.plays(s, d) {
                let from = if s == Shelf { (52.0, 142.0) } else { (52.0, 84.0) };
                notes(pen, from, t, self.seed);
            }
        }
    }
    /// What is there all the time.
    fn rests(&self, pen: &Pen, s: Slot, style: usize, d: &Decor, night: bool, time: f32) {
        let t = self.trick(s, d).map(|t| t.t);
        match (s, style) {
            (Picture, 5) => {
                // Clicked, it goes round once to see whether all is well.
                let more = t.map_or(0.0, |t| 720.0 * ease(t / 1.6));
                let turn = [(time + more) / 720.0, (time + more) / 60.0];
                for ((long, wide), turn) in HANDS.into_iter().zip(turn) {
                    let (sin, cos) = (turn.rem_euclid(1.0) * TAU).sin_cos();
                    stroke(pen, (DIAL.0 - sin, DIAL.1 - cos), (DIAL.0 + sin * long, DIAL.1 + cos * long), wide, ink(INK));
                }
                dot(pen, DIAL, 1.1, ink(0xe8837c));
            }
            (Picture, 3) => {
                let (n, was) = self.left(s, d);
                if n == 0 && t.is_none() {
                    return;
                }
                let on = was as f32 + ((n as f32 - was as f32).rem_euclid(6.0)) * t.map_or(1.0, |t| ease(t / 1.2));
                moon(pen, on.rem_euclid(6.0));
            }
            (Curtain, 6) => {
                let on = self.way(s, d, 0.3);
                for (i, (x, v)) in BULBS.into_iter().enumerate() {
                    // At first they blink, one after another.
                    let blink = t.map_or(1.0, |t| if t < 2.6 { 0.55 + 0.45 * (t * 9.0 - i as f32 * 1.1).sin() } else { 1.0 });
                    let on = on * blink;
                    let c = LIGHTS[i % LIGHTS.len()];
                    pen.haze(x, -v, 11.0, 11.0, Ink(c, on * if night { 0.62 } else { 0.42 }));
                    pen.haze(x, -v, 4.6, 5.0, Ink(0xfffbe8, on * 0.95));
                }
            }
            (Corner, 3) => {
                let on = self.way(s, d, 0.25);
                if on > 0.0 {
                    let on = on * t.map_or(1.0, |t| if (0.08..0.16).contains(&t) { 0.5 } else { 1.0 });
                    let much = if night { 1.0 } else { 0.62 };
                    pen.haze(64.0, -84.0, 78.0, 66.0, Ink(0xffd98a, 0.40 * on * much));
                    pen.haze(64.0, -20.0, 58.0, 17.0, Ink(0xffd98a, 0.46 * on * much));
                    pen.haze(64.0, -88.0, 25.0, 22.0, Ink(0xfff1c0, 0.62 * on));
                }
            }
            (Shelf, 6) | (Tree, 6) => {
                // As long as they burn there is a little light around them.
                if !self.out(s, d) {
                    for (i, (x, v)) in flames(s).into_iter().enumerate() {
                        let r = 9.0 + t.map_or(0.0, |t| (t * 17.0 + i as f32 * 2.0).sin());
                        pen.haze(x, -v, r, r, Ink(0xffd27a, if night { 0.42 } else { 0.2 }));
                    }
                }
            }
            _ => {}
        }
    }
}

/// The bulbs on the curtain, and their colours.
#[rustfmt::skip]
const BULBS: [P; 22] = [(-71.4, 112.3), (-71.7, 123.7), (-77.0, 134.4), (-71.6, 145.3), (-71.8, 155.4), (-73.1, 160.5), (-62.7, 153.6), (-52.0, 149.1), (-41.3, 149.5), (-31.5, 155.6), (-29.8, 159.8),
    (-30.2, 159.8), (-28.5, 155.6), (-18.7, 149.5), (-8.0, 149.1), (2.7, 153.6), (13.1, 160.5), (11.8, 155.4), (11.6, 145.3), (17.0, 134.4), (11.7, 123.7), (11.4, 112.3)];
const LIGHTS: [u32; 5] = [0xffd66b, 0xff9d8a, 0x9ee0d0, 0xfff0b8, 0xc7b4f2];
const PARTY: [u32; 6] = [0xf28aa0, 0xffd66b, 0x6fc1c9, 0x9bc96b, 0x9a7bd0, 0xf08a4b];
const PETALS: [u32; 3] = [0xffc4d6, 0xf9a3bf, 0xffe3ec];

fn flames(s: Slot) -> [P; 3] {
    if s == Shelf { [(49.5, 135.0), (58.5, 144.8), (66.4, 131.0)] } else { [(141.0, 80.0), (150.0, 80.6), (159.0, 80.0)] }
}

// Drawing. Everything here is upright, so v becomes less than nothing.

fn lighter(c: u32, much: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |all, s| {
        let v = (c >> s & 255) as f32;
        all | ((v + (255.0 - v) * much) as u32) << s
    })
}
fn darker(c: u32, much: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |all, s| all | (((c >> s & 255) as f32 * (1.0 - much)) as u32) << s)
}
fn dot(pen: &Pen, (x, v): P, r: f32, c: Ink) {
    pen.oval(x, -v, r, r, c);
}
fn stroke(pen: &Pen, a: P, b: P, w: f32, c: Ink) {
    pen.line(&[(a.0, -a.1), (b.0, -b.1)], w, c);
}
/// A shape around `at`, turned and resized.
fn shape(pen: &Pen, at: P, k: f32, turn: f32, pts: &[P], c: Ink) {
    let (sin, cos) = turn.sin_cos();
    let all: Vec<P> = pts.iter().map(|(x, v)| (at.0 + (x * cos + v * sin) * k, -at.1 - (v * cos - x * sin) * k)).collect();
    pen.fill(&all, c);
}
fn star(pen: &Pen, at: P, r: f32, turn: f32, points: usize, thin: f32, c: Ink) {
    let pts: Vec<P> = (0..points * 2)
        .map(|i| {
            let (a, r) = (i as f32 * PI / points as f32, if i % 2 == 0 { 1.0 } else { thin });
            (a.sin() * r, a.cos() * r)
        })
        .collect();
    shape(pen, at, r, turn, &pts, c);
}
/// A gleam with four points.
fn spark(pen: &Pen, at: P, r: f32, dense: f32) {
    if dense > 0.01 && r > 0.05 {
        star(pen, at, r, 0.0, 4, 0.22, Ink(0xfffbe8, dense));
    }
}
fn heart(pen: &Pen, at: P, r: f32, turn: f32, c: Ink) {
    let pts: Vec<P> = (0..28)
        .map(|i| {
            let a = i as f32 / 28.0 * TAU;
            (a.sin().powi(3), (13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) / 16.0)
        })
        .collect();
    shape(pen, at, r, turn, &pts, c);
}
/// A petal, or a leaf if it is thin and green.
fn petal(pen: &Pen, at: P, r: f32, turn: f32, flat: f32, c: Ink) {
    let pts: Vec<P> = (0..16)
        .map(|i| {
            let a = i as f32 / 16.0 * TAU;
            (a.sin() * flat * (1.0 + 0.3 * a.cos()), a.cos())
        })
        .collect();
    shape(pen, at, r, turn, &pts, c);
}
fn bubble(pen: &Pen, (x, v): P, r: f32, dense: f32) {
    pen.oval(x, -v, r, r, Ink(0xffffff, 0.16 * dense));
    pen.edge(&ring((x, -v), r, r), 0.55, Ink(0xffffff, 0.8 * dense));
    pen.oval(x - r * 0.35, -v - r * 0.38, r * 0.24, r * 0.2, Ink(0xffffff, 0.9 * dense));
}
fn ring((x, y): P, rx: f32, ry: f32) -> Vec<P> {
    (0..40).map(|i| (i as f32 / 40.0 * TAU).sin_cos()).map(|(s, c)| (x + s * rx, y + c * ry)).collect()
}
/// The print of a paw. `flat` is how high it is for its width: less on the floor.
fn print(pen: &Pen, (x, v): P, r: f32, turn: f32, flat: f32, c: Ink) {
    let (sin, cos) = turn.sin_cos();
    for (px, pv, rx, rv) in [(0.0, -0.32, 0.62, 0.5), (-0.74, 0.28, 0.24, 0.3), (-0.27, 0.68, 0.25, 0.32), (0.27, 0.68, 0.25, 0.32), (0.74, 0.28, 0.24, 0.3)] {
        pen.oval(x + (px * cos + pv * sin) * r, -v - (pv * cos - px * sin) * r * flat, rx * r, rv * r * flat, c);
    }
}
fn notes(pen: &Pen, from: P, t: f32, seed: u32) {
    let every = 0.42;
    let last = (t / every) as i32;
    for i in (last - 6).max(0)..=last {
        let age = t - i as f32 * every;
        let a = |n| any(seed, i as usize, n);
        let dense = during(age, 0.0, 2.6);
        let at = (from.0 - 6.0 + (a(1) - 0.7) * 26.0 * (age / 2.6).sqrt() + 3.0 * (age * 3.0 + a(2) * 6.0).sin(), from.1 + age * 15.0);
        note(pen, at, 0.9 + 0.35 * a(3), 0.25 * (age * 2.6 + a(4) * 6.0).sin(), i % 3 == 0, Ink(PARTY[(a(5) * 5.99) as usize], dense));
    }
}
fn note(pen: &Pen, (x, v): P, k: f32, lean: f32, two: bool, c: Ink) {
    let q = |dx: f32, dv: f32| (x + (dx + dv * lean) * k, v + dv * k);
    let head = |dx: f32| {
        let (x, v) = q(dx, 0.0);
        pen.oval(x, -v, 2.2 * k, 1.7 * k, c);
    };
    head(0.0);
    stroke(pen, q(1.8, 0.4), q(1.8, 9.0), 0.9 * k, c);
    if two {
        head(6.6);
        stroke(pen, q(8.4, 0.4), q(8.4, 9.8), 0.9 * k, c);
        stroke(pen, q(1.8, 8.8), q(8.4, 9.6), 1.9 * k, c);
    } else {
        stroke(pen, q(1.8, 9.0), q(4.8, 5.6), 1.2 * k, c);
    }
}
fn cloudlet(pen: &Pen, (x, v): P, k: f32, c: Ink) {
    // One shape, so that nothing in it is twice as dense.
    let puffs = [(-10.0, 0.0, 4.6), (-3.6, 3.4, 6.6), (4.6, 2.2, 5.8), (10.8, 0.0, 4.0)].map(|(a, b, r)| (x + a * k, -v - b * k, r * k));
    pen.fill(&crate::pen::hull(&puffs, 40), c);
}
/// Out from one place in all directions, and down again.
fn burst(at: P, i: usize, seed: u32, t: f32, far: f32, up: f32) -> P {
    let a = any(seed, i, 1) * TAU;
    let r = far * (0.35 + 0.65 * any(seed, i, 2));
    (at.0 + a.sin() * r * (1.0 - (-t * 2.2).exp()), at.1 + (a.cos() * 0.5 + 0.6) * up * t - 34.0 * t * t)
}
/// The moon in the picture, from a sickle to full and back, in six steps.
fn moon(pen: &Pen, on: f32) {
    let (x, v, r) = (-130.0, 164.4, 8.4);
    pen.oval(x, -v, r + 1.5, r + 1.5, ink(0x222d60));
    // How much of it is lit, and from which side.
    let lit = [0.18, 0.5, 0.8, 1.0, 0.8, 0.5, 0.18];
    let i = on as usize;
    let much = lit[i] + (lit[i + 1] - lit[i]) * (on - i as f32);
    let side = if on <= 3.0 { -1.0 } else { 1.0 };
    let n = 24;
    let outer = (0..=n).map(|i| (i as f32 / n as f32 * PI).sin_cos()).map(|(s, c)| (x + side * s * r, -v - c * r));
    let inner = (0..=n).rev().map(|i| (i as f32 / n as f32 * PI).sin_cos()).map(|(s, c)| (x + side * s * r * (1.0 - 2.0 * much), -v - c * r));
    pen.haze(x, -v, r * 1.7, r * 1.7, Ink(0xffe9a8, 0.22 * much));
    pen.fill(&outer.chain(inner).collect::<Vec<_>>(), ink(0xffe08a));
}

/// Behind all that stands before the wall.
fn wall(pen: &Pen, t: &Trick, light: u32, own: u32) {
    let (at, seed, t, style) = (t.at, t.seed, t.t, t.style);
    let far = |x: f32, v: f32| (x - at.0).hypot(v - at.1);
    match style {
        0 => {
            // From where you clicked to the nearer side, always a left one and a right one.
            let way = if at.0 < 0.0 { 1.0 } else { -1.0 };
            for i in 0..13 {
                let age = t - i as f32 * 0.13;
                let side = if i % 2 == 0 { 3.4 } else { -3.4 };
                let x = at.0 + way * i as f32 * 14.0;
                print(pen, (x, at.1 + side + 3.0 * (i as f32 * 0.7).sin()), 6.2, way * 1.45, 1.0, Ink(light, 0.9 * during(age, 0.0, 1.9)));
            }
        }
        1 => {
            for i in -8..9 {
                let x = i as f32 * 26.0 + 10.0;
                let age = t - (x - at.0).abs() * 0.004;
                let h = (age * 8.0 + i as f32).sin().abs() * during(age, 0.0, 1.9);
                pen.round_box(bx(x - 6.0, -52.0 - 96.0 * h, 12.0, 96.0 * h), 6.0, Ink(light, 0.5));
            }
        }
        2 => {
            for row in 0..16 {
                for col in -13..13 {
                    let (x, v) = (col as f32 * 16.0 + 4.0 - (row % 2) as f32 * 8.0, 48.0 + row as f32 * 9.46);
                    let age = t - far(x, v) * 0.009 - any(seed, (row * 40 + col + 13) as usize, 1) * 0.2;
                    if (0.0..0.5).contains(&age) {
                        let k = age / 0.5;
                        pen.edge(&ring((x, -v), 2.0 + 5.0 * k, 2.0 + 5.0 * k), 1.6 * (1.0 - k) + 0.2, Ink(light, 1.0 - k));
                        for i in 0..5 {
                            let a = i as f32 * TAU / 5.0 + row as f32;
                            dot(pen, (x + a.sin() * (3.0 + 6.0 * k), v + a.cos() * (3.0 + 6.0 * k)), 0.8 * (1.0 - k), Ink(light, 1.0 - k));
                        }
                    }
                }
            }
        }
        3 => {
            for i in 0..5 {
                let r = (t - i as f32 * 0.22) * 95.0;
                if r > 0.0 {
                    let dense = (1.0 - r / 170.0).clamp(0.0, 1.0) * 0.8;
                    pen.edge(&ring((at.0, -at.1), r, r), 2.4, Ink(light, dense));
                    pen.edge(&ring((at.0, -at.1), r + 2.2, r + 2.2), 1.6, Ink(darker(own, 0.35), dense * 0.35));
                }
            }
        }
        4 => {
            for i in 0..4 {
                let a = |n| any(seed, i, n);
                let k = (t - i as f32 * 0.42) / 0.85;
                if (0.0..1.0).contains(&k) {
                    let (x, v) = (-170.0 + a(1) * 230.0, 188.0 - a(2) * 34.0);
                    let q = |k: f32| (x + 128.0 * k, v - 58.0 * k);
                    let dense = hump(k).sqrt();
                    for j in 0..14 {
                        let b = k - j as f32 * 0.022;
                        dot(pen, q(b), 1.9 - j as f32 * 0.12, Ink(0xfff3c4, dense * (1.0 - j as f32 / 14.0)));
                    }
                    star(pen, q(k), 5.0, k * 5.0, 5, 0.46, Ink(0xfff3c4, dense));
                }
            }
            for i in 0..26 {
                let a = |n: u32| any(seed, i, 10 + n);
                spark(pen, (-180.0 + a(1) * 360.0, 52.0 + a(2) * 138.0), 4.0 * hump((t - a(3) * 1.6) / 0.9), 0.95);
            }
        }
        5 => {
            for i in 0..5 {
                let a = |n| any(seed, i, n);
                let x = -190.0 + i as f32 * 82.0 + a(1) * 30.0 + t * (12.0 + 8.0 * a(2));
                let v = 128.0 + a(3) * 52.0;
                let dense = during(t, 0.0, 4.5) * 0.94;
                for j in 0..5 {
                    let k = (t * 1.5 + a(20 + j) - 0.9).max(0.0);
                    let fall = k % 1.0;
                    if k > 0.0 && t < 4.0 {
                        let (x, v) = (x - 9.0 + j as f32 * 4.4, v - 6.0 - fall * 44.0);
                        stroke(pen, (x, v), (x - 0.8, v - 4.4), 1.0, Ink(0xe6f4ff, 0.8 * dense * hump(fall)));
                    }
                }
                cloudlet(pen, (x, v), 1.2 + 0.5 * a(4), Ink(0xffffff, dense));
            }
        }
        6 => {
            for col in -21..22 {
                for row in 0..18 {
                    let (x, v) = (col as f32 * 9.0 + 2.0, 46.0 + row as f32 * 8.5);
                    let k = (t - far(x, v) * 0.0075) / 0.55;
                    if (0.0..1.0).contains(&k) && (col + row) % 2 == 0 {
                        // It turns about its middle.
                        let w = (k * PI).cos().abs() * 4.5;
                        pen.round_box(bx(x - w, -v - 4.25, w * 2.0, 8.5), 0.8, Ink(if k < 0.5 { light } else { darker(own, 0.1) }, hump(k)));
                    }
                }
            }
        }
        _ => {
            // All of them to the side you did not click.
            let way = if at.0 < 0.0 { 1.0 } else { -1.0 };
            for i in 0..16 {
                let a = |n| any(seed, i, n);
                let x = -way * (235.0 + a(1) * 90.0) + way * t * (108.0 + a(2) * 34.0);
                let v = at.1.clamp(80.0, 160.0) + (a(3) - 0.5) * 74.0 + 4.0 * (t * 3.0 + a(4) * 6.0).sin();
                let (k, wag) = (0.8 + 0.5 * a(5), (t * 15.0 + a(6) * 6.0).sin() * 0.3);
                let c = ink(if i % 4 == 0 { 0xf08a4b } else { lighter(own, 0.72) });
                shape(pen, (x - way * 7.4 * k, v), k, 0.0, &[(0.0, 0.0), (-way * 5.0, 3.6 + wag * 5.0), (-way * 3.6, wag * 6.0), (-way * 5.0, -3.6 + wag * 5.0)], c);
                pen.oval(x, -v, 8.0 * k, 4.4 * k, c);
                dot(pen, (x + way * 4.4 * k, v + 1.0 * k), 0.95 * k, ink(INK));
            }
            for i in 0..14 {
                let a = |n: u32| any(seed, i, 30 + n);
                let age = t - a(1) * 2.4;
                bubble(pen, (-150.0 + a(2) * 300.0 + 3.0 * (age * 4.0).sin(), 60.0 + a(3) * 60.0 + age * 34.0), 1.6 + 2.0 * a(4), during(age, 0.0, 1.8));
            }
        }
    }
}
/// A place on the floor in the picture: `z` goes into the room.
fn lies(x: f32, z: f32) -> P {
    (x, z * ABOVE_FLOOR)
}
fn floor(pen: &Pen, t: &Trick, light: u32, own: u32) {
    let (at, seed, t, style) = ((t.at.0, t.at.1 / ABOVE_FLOOR), t.seed, t.t, t.style);
    let far = |x: f32, z: f32| (x - at.0).hypot(z - at.1);
    let slab = |x0: f32, x1: f32, z0: f32, z1: f32, up: f32, c: Ink| {
        let q = |x, z| (lies(x, z).0, -lies(x, z).1 - up);
        pen.fill(&[q(x0, z0), q(x1, z0), q(x1, z1), q(x0, z1)], c);
    };
    match style {
        0 => {
            for row in -4..6 {
                for col in -4..4 {
                    let x0 = col as f32 * 118.0 - row as f32 * 71.0;
                    let x0 = x0 + ((-190.0 - x0) / 118.0).ceil().max(0.0) * 118.0;
                    let (x0, x1, z0) = (x0.max(-184.0), (x0 + 116.0).min(184.0), row as f32 * 15.0);
                    let k = (t - far((x0 + x1) / 2.0, z0 + 7.0) * 0.0075) / 0.34;
                    if x1 > x0 + 4.0 && (0.0..1.0).contains(&k) && col >= -1 {
                        let up = 5.0 * hump(k);
                        slab(x0, x1, z0 + 0.6, z0 + 14.4, 0.0, Ink(darker(own, 0.7), 0.5));
                        slab(x0, x1, z0 + 0.6, z0 + 14.4, up, ink(lighter(own, 0.16)));
                        slab(x0, x1, z0 + 0.6, z0 + 2.6, up, ink(darker(own, 0.25)));
                    }
                }
            }
        }
        1 => {
            for col in -8..8 {
                for row in -3..4 {
                    let (x, z) = (col as f32 * 24.0, row as f32 * 24.0);
                    let k = (t - far(x + 12.0, z + 12.0) * 0.007) / 0.75;
                    let dense = hump(k);
                    if dense > 0.0 {
                        slab(x + 1.0, x + 23.0, z + 1.0, z + 23.0, 0.0, Ink(light, 0.75 * dense));
                        let (sx, sv) = lies(x + 17.0, z + 17.0);
                        spark(pen, (sx, sv), 6.0 * dense, dense);
                    }
                }
            }
        }
        2 => {
            for i in 0..9 {
                let a = i as f32 * 0.9;
                let (x, z) = (at.0 + (i as f32 - 1.0) * 15.0 * if at.0 > 0.0 { -1.0 } else { 1.0 }, at.1 + if i % 2 == 0 { 9.0 } else { -9.0 } + 5.0 * a.sin());
                let way = if at.0 > 0.0 { -1.35 } else { 1.35 };
                let age = t - i as f32 * 0.16;
                print(pen, lies(x, z), 8.0, way, 0.45, Ink(darker(own, 0.5), 0.62 * during(age, 0.0, 3.0)));
            }
        }
        3 => {
            for col in -8..8 {
                for row in -6..8 {
                    let x = col as f32 * 24.0;
                    let k = (t - far(x + 12.0, row as f32 * 13.0) * 0.0075) / 0.6;
                    if (0.0..1.0).contains(&k) {
                        // Each of them leans like the board below it.
                        let up = if col % 2 == 0 { 1.0 } else { -1.0 };
                        let z = |x: f32, r: f32| (r * 13.0) - up * (x - 0.5) * 24.0;
                        let q = |u: f32, r: f32| {
                            let p = lies(x + u * 24.0, z(u, r));
                            (p.0, -p.1)
                        };
                        let r = row as f32;
                        pen.fill(&[q(0.03, r + 0.06), q(0.97, r + 0.06), q(0.97, r + 0.94), q(0.03, r + 0.94)], Ink(light, 0.72 * hump(k)));
                    }
                }
            }
        }
        4 | 5 => {
            for i in 0..if style == 4 { 26 } else { 44 } {
                let a = |n| any(seed, i, n);
                if style == 4 {
                    // Round and round, and up.
                    let age = t - a(1) * 0.7;
                    let (turn, r) = (age * (2.6 + a(2)) + a(3) * TAU, 8.0 + 26.0 * a(4) + age * 6.0);
                    let (x, v) = lies(at.0 + turn.sin() * r, at.1 + turn.cos() * r);
                    petal(pen, (x, v + age * (18.0 + 14.0 * a(5))), 4.2, turn * 1.4, 0.42, Ink([0x6f9f4e, 0x8fb85e, 0x5b8a4a][i % 3], during(age, 0.0, 2.2)));
                } else {
                    let k = (t - a(1) * 0.25) / (0.75 + 0.5 * a(2));
                    if (0.0..1.0).contains(&k) {
                        let (turn, r) = (a(3) * TAU, (14.0 + 62.0 * a(4)) * (0.35 + 0.65 * k));
                        let (x, v) = lies(at.0 + turn.sin() * r, at.1 + turn.cos() * r * 0.8);
                        let c = [0xf08a4b, 0x6fc1c9, 0xe9c46a, 0x5b7f8f, 0xe98a96, 0xffffff][i % 6];
                        shape(pen, (x, v + (20.0 + 26.0 * a(5)) * hump(k)), 2.6 + 1.6 * a(6), k * 9.0 + turn, &[(-1.0, -0.6), (0.7, -0.8), (1.0, 0.4), (-0.3, 0.9)], ink(c));
                    }
                }
            }
        }
        _ => {
            for i in 0..13 {
                let a = |n| any(seed, i, n);
                let (turn, r) = (i as f32 * 2.4, 9.0 * (i as f32).sqrt());
                let (x, z) = (at.0 + turn.sin() * r * 1.5, (at.1 + turn.cos() * r).clamp(-52.0, 60.0));
                let age = t - i as f32 * 0.09;
                let up = ease(age / 0.5) * (1.0 - ease((t - 5.2) / 0.7));
                if up > 0.0 {
                    let (x, v) = lies(x, z);
                    let sway = 1.4 * (t * 2.0 + turn).sin();
                    let top = (x + sway * up, v + (9.0 + 7.0 * a(1)) * up);
                    stroke(pen, (x, v), top, 1.2, ink(0x4d8a3c));
                    petal(pen, (x + 2.0, v + 3.0 * up), 3.0 * up, 1.0, 0.45, ink(0x5f9f48));
                    for j in 0..5 {
                        let b = j as f32 * TAU / 5.0 + turn;
                        dot(pen, (top.0 + b.sin() * 2.5 * up, top.1 + b.cos() * 2.5 * up), 1.9 * up, ink([0xffffff, 0xf9a3bf, 0xffd66b, 0xc7b4f2][i % 4]));
                    }
                    dot(pen, top, 1.6 * up, ink(if i % 4 == 2 { 0xe98a3c } else { 0xffd03c }));
                }
            }
            let fly = during(t, 1.0, 6.0);
            let (x, v) = lies(at.0, at.1);
            butterfly(pen, (x + 34.0 * (t * 1.1).sin(), v + 32.0 + 9.0 * (t * 2.7).sin()), 1.0, t, Ink(0xf7a24b, fly));
        }
    }
}
fn butterfly(pen: &Pen, (x, v): P, k: f32, t: f32, c: Ink) {
    let open = 0.35 + 0.65 * (t * 13.0).sin().abs();
    for s in [-1.0, 1.0] {
        pen.oval(x + s * 3.3 * open * k, -v - 1.8 * k, 3.4 * open * k, 3.6 * k, c);
        pen.oval(x + s * 2.6 * open * k, -v + 2.4 * k, 2.4 * open * k, 2.6 * k, Ink(lighter(c.0, 0.4), c.1));
    }
    pen.oval(x, -v, 0.8 * k, 3.6 * k, Ink(INK, c.1));
}

/// What flies out of the things, and over them.
fn happens(pen: &Pen, trick: &Trick, d: &Decor, (left, _): (u8, u8)) {
    let (seed, t, s, style) = (trick.seed, trick.t, trick.slot, trick.style);
    let own = d.dye(s);
    let gone = 1.0 - ease((t - lasts(s, style) + 0.7) / 0.7);
    match (s, style) {
        (Curtain, 0 | 3) => {
            for i in 0..14 {
                let a = |n| any(seed, i, n);
                let age = t - a(1) * 1.8;
                let p = (-34.0 + a(2) * 30.0 + age * (16.0 + 22.0 * a(3)) * if i % 2 == 0 { 1.0 } else { -1.0 }, 148.0 - a(4) * 24.0 - age * 26.0 + 4.0 * (age * 5.0).sin());
                let dense = during(age, 0.0, 2.2);
                if style == 0 {
                    petal(pen, p, 4.0, age * 3.0 + a(5) * 6.0, 0.5, Ink([0xd9853b, 0xc9a13c, 0x8fae4a][i % 3], dense));
                } else {
                    petal(pen, p, 3.4, age * 3.0 + a(5) * 6.0, 0.8, Ink(PETALS[i % 3], dense));
                }
            }
        }
        (Curtain, 2) => (0..6).for_each(|i| spark(pen, (-76.0 + i as f32 * 19.0, 140.0 - 5.0 * any(seed, i, 1)), 5.0 * hump((t - i as f32 * 0.16) / 0.8), 0.9)),
        (Curtain, 4) => {
            for i in 0..9 {
                let k = (t - 0.1 - i as f32 * 0.13) / 0.6;
                spark(pen, (-74.0 + any(seed, i, 1) * 88.0, 104.0 + any(seed, i, 2) * 50.0), 4.4 * hump(k), 1.0);
            }
        }
        (Rug, 1) => (0..14).for_each(|i| {
            let a = |n| any(seed, i, n);
            spark(pen, (-80.0 + a(1) * 120.0, -10.0 + a(2) * 30.0), 4.6 * hump((t - a(3) * 2.2) / 0.7), 1.0);
        }),
        (Rug, 0) => {
            // Lines of the wind around it.
            for i in 0..3 {
                let a = t * 7.0 + i as f32 * TAU / 3.0;
                let pts: Vec<P> = (0..9).map(|j| a - j as f32 * 0.11).map(|a| (-20.0 + a.sin() * 52.0, -a.cos() * 17.0)).collect();
                pen.line(&pts, 1.6, Ink(0xffffff, 0.6 * hump(t / 2.5)));
            }
        }
        (Rug, 2) => (0..7).for_each(|i| {
            let k = (t - i as f32 * 0.13) / 1.5;
            let (x, v) = (-20.0 + (i as f32 - 3.0) * 17.0, 8.0 + 34.0 * k + 4.0 * any(seed, i, 1));
            print(pen, (x, v), 5.0, 0.25 * (i as f32 - 3.0), 1.0, Ink(own, 0.9 * hump(k)));
        }),
        (Rug, 3) => (0..16).for_each(|i| {
            let k = (t - any(seed, i, 5) * 1.6) / 0.8;
            if (0.0..1.0).contains(&k) {
                let from = (if i % 2 == 0 { -58.0 } else { 26.0 }, 4.0);
                petal(pen, burst(from, i, seed, k * 0.9, 24.0, 62.0), 2.3, 0.0, 0.62, Ink(0x8fd0ea, 0.95 * gone));
            }
        }),
        (Rug, 4) => (0..22).for_each(|i| {
            let a = |n| any(seed, i, n);
            let (age, turn) = (t - a(1) * 0.9, t * 3.0 + a(2) * TAU);
            let r = 26.0 + 16.0 * a(3) + age * 8.0;
            petal(pen, (-20.0 + turn.sin() * r, turn.cos() * r * 0.34 + age * 24.0), 4.4, turn * 1.3, 0.62, Ink(if i % 3 == 0 { lighter(own, 0.6) } else { lighter(own, 0.2) }, during(age, 0.0, 1.7)));
        }),
        (Rug, 5) => (0..16).for_each(|i| {
            let a = |n| any(seed, i, n);
            let k = (t * 1.6 + a(1)) % 1.0;
            let x = -62.0 + a(2) * 84.0;
            petal(pen, (x, -6.0 - k * 13.0), 2.0, 0.0, 0.55, Ink(0x9ad4ee, during(t, 0.5, 4.0) * hump(k)));
        }),
        (Rug, 6) => (0..12).for_each(|i| {
            let k = t - i as f32 * 0.09;
            if (0.0..1.15).contains(&k) {
                let p = burst((-50.0 + 60.0 * any(seed, i, 8), 2.0), i, seed, k, 46.0, 78.0);
                petal(pen, p, 2.8, k * 9.0 + i as f32, 0.55, Ink(INK, ((1.15 - k) * 4.0).min(1.0)));
            }
        }),
        (Closet, 0) => (0..5).for_each(|i| {
            let a = |n| any(seed, i, n);
            let age = t - i as f32 * 0.14;
            let p = (-134.0 + (a(1) - 0.3) * 60.0 * age + 8.0 * (age * 5.0 + a(2) * 6.0).sin(), 62.0 + a(3) * 20.0 + age * 36.0 + 5.0 * (age * 7.0).sin());
            butterfly(pen, p, 0.8 + 0.3 * a(4), age + a(5), Ink([0xe9d8b4, 0xf7a24b, 0xa9cfee][i % 3], during(age, 0.0, 2.2)));
        }),
        (Closet, 1) => {
            pen.haze(-132.0, -66.0, 62.0, 78.0, Ink(0xfff0b8, 0.75 * hump(t / 1.7)));
            (0..9).for_each(|i| spark(pen, (-164.0 + any(seed, i, 1) * 64.0, 24.0 + any(seed, i, 2) * 90.0), 6.0 * hump((t - i as f32 * 0.12) / 0.7), 1.0));
        }
        (Closet, 2) => (0..6).for_each(|i| {
            // It creaks.
            let k = (t - (i / 2) as f32 * 0.2) / 0.5;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let (x, v) = (-132.0 + side * (47.0 + 3.0 * (i / 2) as f32), 96.0 - 26.0 * (i / 2) as f32);
            stroke(pen, (x, v), (x + side * 7.0, v + 3.0), 1.8, Ink(0xfff3dc, hump(k)));
        }),
        (Closet, 3) => hearts(pen, (-132.0, 88.0), seed, t, 34.0),
        (Closet, 4) => {
            // Out, round, and away to the window.
            let k = t / 2.4;
            let p = (-130.0 + 150.0 * k * k + 12.0 * (t * 3.0).sin(), 90.0 + 74.0 * k - 26.0 * hump(k));
            bird(pen, p, t, during(t, 0.0, 2.5));
        }
        (Closet, 5) => {
            for i in 0..10 {
                let a = i as f32 / 10.0 * TAU + 0.2;
                let r = 50.0 + 26.0 * ease(t / 0.25);
                let q = |r: f32| (-132.0 + a.sin() * r * 0.8, 64.0 + a.cos() * r);
                stroke(pen, q(r), q(r + 9.0), 2.6, Ink(0xffd66b, 1.0 - ease(t / 0.6)));
            }
        }
        (Closet, 6) => {
            for i in 0..34 {
                let a = |n| any(seed, i, n);
                let age = t - a(1) * 1.3;
                let p = (-176.0 + a(2) * 88.0 + 2.0 * (age * 4.0 + i as f32).sin(), 134.0 - age * (46.0 + 30.0 * a(3)));
                let dense = during(age, 0.0, 1.5) * (0.6 + 0.4 * (age * 14.0 + i as f32).sin());
                star(pen, p, 1.6 + 1.6 * a(4), age * 2.0, 4, 0.3, Ink(if i % 3 == 0 { 0xfff3c4 } else { 0xf2c14a }, dense));
            }
        }
        (Tree, 0) => (0..6).for_each(|i| {
            let k = (t - 0.05 * i as f32) / 0.7;
            let p = burst((if i % 2 == 0 { 112.0 } else { 151.0 }, if i % 2 == 0 { 34.0 } else { 74.0 }), i, seed, k.clamp(0.0, 1.0) * 0.7, 26.0, 40.0);
            petal(pen, p, 2.6, k * 5.0, 0.35, Ink(lighter(own, 0.5), hump(k)));
        }),
        (Tree, 1) => {
            // Two eyes in the dark. They look to one side, to the other, and blink.
            let there = during(t, 0.3, 3.3);
            let look = 1.3 * (t * 2.4).sin().clamp(-0.6, 0.6);
            let shut = [1.1, 1.35, 2.5].iter().map(|b| 1.0 - ((t - b).abs() / 0.09).min(1.0)).fold(0.0, f32::max);
            for x in [133.0, 143.0] {
                pen.oval(x, -12.5, 3.6, 4.0 * (1.0 - 0.92 * shut), Ink(0xf7e27a, there));
                pen.oval(x + look, -12.5, 1.2, 3.2 * (1.0 - 0.96 * shut), Ink(0x1c1512, there));
            }
        }
        (Tree, 2) => (0..5).for_each(|i| {
            let (age, a) = (t - i as f32 * 0.5, any(seed, i, 1));
            note(pen, (118.0 + i as f32 * 10.0 + 3.0 * (age * 4.0).sin(), 66.0 + age * 22.0), 0.9 + 0.3 * a, 0.2 * (age * 3.0).sin(), i % 2 == 0, Ink(PARTY[i], during(age, 0.0, 1.5)));
        }),
        (Tree, 3) => (0..26).for_each(|i| {
            let a = |n| any(seed, i, n);
            let age = t - a(1) * 1.1;
            let (x, v) = if i % 3 == 0 { (111.0 + (a(2) - 0.5) * 30.0, 26.0) } else { (150.0 + (a(2) - 0.5) * 42.0, 60.0) };
            let p = (x + 5.0 * (age * 2.6 + a(3) * 6.0).sin(), v + age * (10.0 + 18.0 * a(4)));
            pen.haze(p.0, -p.1, 3.2, 3.2, Ink(0xfff3c4, 0.95 * during(age, 0.0, 1.9)));
        }),
        (Tree, 4) => (0..40).for_each(|i| {
            let a = |n| any(seed, i, n);
            let age = t - a(1) * 1.9;
            let v = 76.0 - a(2) * 16.0 - age * (24.0 + 10.0 * a(3));
            // On the floor they stay for a moment.
            let low = -6.0 + 14.0 * a(4);
            let fall = v > low;
            let p = (122.0 + a(5) * 52.0 - age * 11.0 + if fall { 5.0 * (age * 3.0 + a(6) * 6.0).sin() } else { 0.0 }, v.max(low));
            petal(pen, p, 3.3, if fall { age * 2.6 + a(6) * 6.0 } else { 1.4 }, if fall { 0.7 } else { 0.5 }, Ink([lighter(own, 0.45), own, lighter(own, 0.7)][i % 3], during(age, 0.0, 2.5)));
        }),
        (Tree, 5) => (0..4).for_each(|i| {
            let (age, a) = (t - 0.3 - i as f32 * 0.75, |n: u32| any(seed, i, 50 + n));
            let to = (106.0 + a(1) * 58.0, 128.0 + a(2) * 44.0);
            if (0.0..0.45).contains(&age) {
                // Up it goes.
                let k = ease(age / 0.45);
                let p = (150.0 + (to.0 - 150.0) * k, 78.0 + (to.1 - 78.0) * k);
                (0..5).for_each(|j| dot(pen, (p.0, p.1 - j as f32 * 2.6), 1.9 - j as f32 * 0.26, Ink(0xfff3c4, 1.0 - j as f32 * 0.18)));
            } else if age >= 0.45 {
                let k = (age - 0.45) / 1.1;
                let c = PARTY[(a(3) * 5.99) as usize];
                pen.haze(to.0, -to.1, 30.0, 30.0, Ink(c, 0.7 * (1.0 - k * 3.0).max(0.0)));
                for j in 0..18 {
                    let (sin, cos) = (j as f32 / 18.0 * TAU).sin_cos();
                    let r = 31.0 * (1.0 - (-k * 3.4).exp()) * if j % 2 == 0 { 1.0 } else { 0.62 };
                    dot(pen, (to.0 + sin * r, to.1 + cos * r - 13.0 * k * k), 2.6 * (1.0 - k).max(0.0), Ink(if j % 2 == 0 { c } else { 0xfff3c4 }, (1.6 - 1.6 * k).clamp(0.0, 1.0)));
                }
            }
        }),
        (Tree, 6) | (Shelf, 6) => {
            for (j, (x, v)) in flames(s).into_iter().enumerate() {
                if left == 1 {
                    // Out: a thread of smoke from each.
                    for i in 0..9 {
                        let age = t - 0.25 - i as f32 * 0.09 - j as f32 * 0.06;
                        let p = (x + 2.6 * (age * 3.2 + j as f32).sin() * age, v - 3.0 + age * 18.0);
                        pen.haze(p.0, -p.1, 2.0 + age * 2.4, 2.0 + age * 2.4, Ink(0xe9e4e0, 0.6 * during(age, 0.0, 1.6)));
                    }
                } else {
                    pen.haze(x, -v, 20.0, 20.0, Ink(0xffe08a, 0.8 * hump(t / 0.8)));
                    spark(pen, (x, v + 1.0), 9.0 * hump((t - 0.1) / 0.6), 1.0);
                }
            }
            if s == Tree && left == 0 {
                confetti(pen, (148.0, 84.0), seed, t - 0.2, 34);
            } else if s == Tree {
                // Somebody blows from the left.
                (0..3).for_each(|i| {
                    let k = (t - i as f32 * 0.05) / 0.45;
                    let (x, v) = (108.0 + 34.0 * k, 78.0 + 3.0 * i as f32);
                    stroke(pen, (x, v), (x + 12.0, v + 0.5), 1.5, Ink(0xffffff, 0.8 * hump(k)));
                });
            }
        }
        (Picture, 0) => (0..3).for_each(|i| {
            let k = (t - 0.2 - i as f32 * 0.28) / 1.3;
            print(pen, (-150.0 + 18.0 * i as f32, 146.0 - 16.0 * k), 4.0, 0.3 * (i as f32 - 1.0), 1.0, Ink(0xd66a4a, 0.9 * hump(k)));
        }),
        (Picture, 1) => (0..15).for_each(|i| {
            let a = |n| any(seed, i, n);
            let age = t - a(1) * 1.7;
            bubble(pen, (-150.0 + a(2) * 38.0 + 3.0 * (age * 4.0 + a(3) * 6.0).sin(), 156.0 + age * 23.0), 1.2 + 2.3 * a(4), during(age, 0.0, 1.5));
        }),
        (Picture, 2) => {
            // A band of light runs over the glass.
            let (cx, cv, r) = (-132.2, 163.5, 10.6);
            for (wide, late) in [(5.0, 0.0), (1.8, 6.4)] {
                let o = -r - 8.0 + (2.0 * r + 16.0) * ease(t / 0.8) - late;
                let end = |o: f32| (r * r - o.clamp(-r, r).powi(2)).sqrt();
                let q = |o: f32, h: f32| {
                    let o = o.clamp(-r, r);
                    (cx + (o + h) * 0.7071, -cv + (o - h) * 0.7071 * -1.0)
                };
                let (a, b) = (o - wide / 2.0, o + wide / 2.0);
                pen.fill(&[q(a, end(a)), q(b, end(b)), q(b, -end(b)), q(a, -end(a))], Ink(0xffffff, 0.8));
            }
            spark(pen, (-124.0, 172.0), 9.0 * hump((t - 0.55) / 0.7), 1.0);
        }
        (Picture, 4) => {
            // One eye.
            let k = during(t, 0.15, 1.1);
            if k > 0.05 {
                pen.oval(-128.5, -162.0, 1.7, 2.0, Ink(0xe79a53, (k * 3.0).min(1.0)));
                let pts: Vec<P> = (0..7).map(|i| i as f32 / 6.0 * PI).map(|a| (-128.5 - a.cos() * 1.7, -161.4 - a.sin() * 1.3)).collect();
                pen.line(&pts, 0.8, Ink(INK, (k * 3.0).min(1.0)));
                spark(pen, (-124.6, 165.6), 4.4 * hump((t - 0.35) / 0.6), 1.0);
            }
            hearts(pen, (-130.0, 172.0), seed, t - 0.4, 15.0);
        }
        (Picture, 6) => {
            // Somebody takes one more.
            let k = 1.0 - ease(t / 0.4);
            pen.haze(-132.0, -160.0, 50.0, 40.0, Ink(0xffffff, 0.95 * k));
        }
        (Shelf, 0) => (0..7).for_each(|i| {
            let k = (t - 0.35 - i as f32 * 0.13) / 0.6;
            pen.haze(45.0 + i as f32 * 5.3, -118.0, 5.0 + 5.0 * k.max(0.0), 2.6, Ink(0xfff3dc, 0.55 * hump(k)));
        }),
        (Shelf, 1) => (0..3).for_each(|i| {
            // Each of them blooms.
            let (x, v) = [(53.0, 146.0), (79.5, 140.0), (107.0, 146.0)][i];
            let k = ease((t - 0.3 - i as f32 * 0.25) / 0.5) * gone;
            let x = x + 4.6 * (t * 7.0 + i as f32 * 0.7).sin() * ((t / 0.3).min((3.0 - t) / 0.7)).clamp(0.0, 1.0);
            for j in 0..6 {
                let b = j as f32 * TAU / 6.0;
                petal(pen, (x + b.sin() * 3.0 * k, v + b.cos() * 3.0 * k), 2.8 * k, b, 0.6, ink([0xf9a3bf, 0xffd66b, 0xf08a4b][i]));
            }
            dot(pen, (x, v), 1.6 * k, ink(0xfff3c4));
        }),
        (Shelf, 2) => hearts(pen, (76.0, 146.0), seed, t, 24.0),
        (Shelf, 3) => (0..9).for_each(|i| {
            let a = |n| any(seed, i, n);
            let age = t - a(1) * 2.4;
            let v = 124.0 + age * 17.0;
            // In the water, and a little above it.
            bubble(pen, (50.0 + a(2) * 15.0 + (age * 5.0).sin(), v), 0.8 + 1.0 * a(3), during(age, 0.0, 1.6));
        }),
        (Shelf, 4) => (0..9).for_each(|i| {
            let a = |n| any(seed, i, n);
            let k = (t - 0.2 - i as f32 * 0.17) / 0.95;
            if (0.0..1.0).contains(&k) {
                let p = (70.0 + (a(1) - 0.3) * 60.0 * k, 146.0 + 30.0 * k - 96.0 * k * k);
                coin::one(pen, p.0, -p.1, 4.2 * ((1.0 - k) * 6.0).min(1.0));
            }
        }),
        (Corner, 0) => (0..5).for_each(|i| {
            let a = |n| any(seed, i, n);
            let age = t - 0.15 - a(1) * 0.7;
            let v = (88.0 - 22.0 * a(2) - age * 32.0).max(8.0 + 8.0 * a(3));
            petal(pen, (40.0 + a(4) * 46.0 + 6.0 * (age * 3.0 + a(5) * 6.0).sin(), v), 5.0, age * 2.0 + a(5) * 6.0, 0.45, Ink([0x6fae55, 0x8cc46c][i % 2], during(age, 0.0, 2.6)));
        }),
        (Corner, 1) => (0..6).for_each(|i| {
            let k = (t - 0.1 * i as f32) / 0.7;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            pen.haze(64.0 + side * (28.0 + 14.0 * k.max(0.0)), -16.0 - 4.0 * any(seed, i, 1), 6.0, 4.0, Ink(0xe9d8bc, 0.6 * hump(k)));
        }),
        (Corner, 2) => (0..4).for_each(|i| {
            let k = (t - 0.04) / 0.5;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            pen.haze(64.0 + side * (30.0 + 12.0 * k.max(0.0)), -14.0 - 5.0 * (i / 2) as f32, 8.0, 4.0, Ink(0xfff3dc, 0.6 * hump(k)));
        }),
        (Corner, 3) => {
            if left == 1 {
                (0..8).for_each(|i| {
                    let a = i as f32 / 8.0 * TAU;
                    let q = |r: f32| (64.0 + a.sin() * r, 88.0 + a.cos() * r);
                    let r = 30.0 + 10.0 * ease(t / 0.5);
                    stroke(pen, q(r), q(r + 6.0), 1.8, Ink(0xffe9a8, hump((t - 0.05) / 0.6)));
                });
            }
        }
        (Corner, 4) => (0..9).for_each(|i| {
            // Fireflies around it.
            let a = |n| any(seed, i, n);
            let age = t - a(1) * 0.8;
            let p = (64.0 + (a(2) - 0.5) * 78.0 + 6.0 * (age * 2.0 + a(3) * 6.0).sin(), 34.0 + a(4) * 66.0 + 5.0 * (age * 2.6 + a(5) * 6.0).cos());
            let on = during(age, 0.0, 2.1) * (0.6 + 0.4 * (age * 6.0 + a(6) * 6.0).sin());
            pen.haze(p.0, -p.1, 5.0, 5.0, Ink(0xffe98a, 0.8 * on));
            dot(pen, p, 0.9, Ink(0xfffbe0, on));
        }),
        (Corner, 6) => {
            let u = t - 0.75;
            if u > 0.0 {
                // It drops out, hops, and rolls to the rug.
                let c = [0xe8505b, 0xf7c948, 0x5fb0e0, 0x7cc47f, 0xf28ac0, 0xf08a4b, 0x9a7bd0, 0xffffff][(any(seed, 0, 1) * 7.99) as usize];
                let x = 64.0 - 62.0 * (1.0 - (-u * 0.95).exp());
                let v = 6.0 + 35.0 * (u * 5.2).cos().abs() * (-u * 1.35).exp();
                let dense = 1.0 - ease((t - 3.2) / 0.6);
                pen.haze(x, 0.5, 7.0, 2.6, Ink(0x000000, 0.30 * dense));
                dot(pen, (x, v), 4.4, Ink(darker(c, 0.18), dense));
                pen.oval(x - 0.4, -v - 0.5, 3.8, 3.8, Ink(c, dense));
                pen.oval(x - 1.5, -v - 1.8, 1.2, 0.9, Ink(0xffffff, 0.9 * dense));
            }
        }
        _ => {}
    }
}
fn hearts(pen: &Pen, (x, v): P, seed: u32, t: f32, wide: f32) {
    for i in 0..7 {
        let a = |n| any(seed, i, n);
        let age = t - i as f32 * 0.2;
        let p = (x + (a(1) - 0.5) * 2.0 * wide + 3.0 * (age * 3.0 + a(2) * 6.0).sin(), v + age * 24.0);
        heart(pen, p, 3.4 + 1.8 * a(3), 0.2 * (age * 4.0).sin(), Ink([0xf0708a, 0xf9a3bf, 0xe8505b][i % 3], during(age, 0.0, 1.5)));
    }
}
fn confetti(pen: &Pen, from: P, seed: u32, t: f32, n: usize) {
    if t <= 0.0 {
        return;
    }
    for i in 0..n {
        let a = |k| any(seed, i, k);
        let p = burst(from, i, seed, t, 52.0, 76.0);
        let k = 0.4 + 0.6 * (t * 9.0 + a(4) * 6.0).sin().abs();
        shape(pen, p, 2.4, t * 4.0 + a(5) * 6.0, &[(-0.6, -k), (0.6, -k), (0.6, k), (-0.6, k)], Ink(PARTY[i % 6], ((2.4 - t) * 2.0).clamp(0.0, 1.0)));
    }
}
fn bird(pen: &Pen, (x, v): P, t: f32, dense: f32) {
    let c = Ink(0x6fb7d8, dense);
    let flap = (t * 19.0).sin();
    shape(pen, (x - 6.0, v), 1.0, 0.0, &[(0.0, 1.6), (-6.4, 3.0), (-6.0, -0.6), (0.0, -1.6)], c);
    pen.oval(x, -v, 7.0, 4.8, c);
    pen.oval(x + 1.0, -v + 1.4, 4.6, 3.0, Ink(0xf7e7cf, dense));
    dot(pen, (x + 6.0, v + 3.6), 3.9, c);
    shape(pen, (x + 9.2, v + 3.4), 1.0, 0.0, &[(0.0, 1.2), (4.0, 0.0), (0.0, -1.2)], Ink(0xf2a23a, dense));
    dot(pen, (x + 7.2, v + 4.4), 0.8, Ink(INK, dense));
    shape(pen, (x - 1.0, v + 1.6), 1.0, 0.0, &[(-3.4, 0.0), (3.4, 0.0), (-2.0, 9.0 * flap), (-5.0, 7.4 * flap)], Ink(0x4f97bd, dense));
}

/// What a thing says it does, for the label at the pointer.
pub fn says(s: Slot, style: usize, vi: bool) -> &'static str {
    let does = s.styles()[style].does;
    if vi { does.1 } else { does.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::room::Scenery;

    fn every() -> impl Iterator<Item = (Slot, usize)> {
        Slot::ROOM.into_iter().flat_map(|s| (0..s.styles().len()).map(move |i| (s, i)))
    }
    fn with(s: Slot, i: usize) -> Decor {
        let mut d = Decor::default();
        d.put(s, Some(i));
        d
    }
    /// The room as it is at this moment.
    fn seen(art: &mut Scenery, t: &Tricks, d: &Decor) -> Vec<u8> {
        crate::room::compose(art, t, d, 130.0).unwrap()
    }
    #[test]
    fn everything_does_something_and_then_it_is_over() {
        std::thread::scope(|all| {
            for part in 0..6 {
                all.spawn(move || {
                    let art = &mut Scenery::new(false).unwrap();
                    for (s, i) in every().skip(part).step_by(6) {
                        let d = with(s, i);
                        let mut t = Tricks::default();
                        assert!(!t.moving() && t.offs(&d) == [Off::None; SLOTS], "{s:?} {i}");
                        let before = seen(art, &t, &d);
                        let b = s.frame();
                        let at = if s == Wall { (30.0, 100.0) } else if s == Floor { (-120.0, -8.0) } else { (b.0 + b.2 / 2.0, b.1 - b.3 / 2.0) };
                        t.touch(s, i, at);
                        let mut most = 0;
                        while t.now.first().is_some_and(|n| n.t < lasts(s, i) * 0.9) {
                            t.step(0.3, &d);
                            let now = seen(art, &t, &d);
                            most = most.max(now.chunks(4).zip(before.chunks(4)).filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 12)).count());
                        }
                        assert!(most > 250, "{s:?} {i}: only {most}");
                        t.step(60.0, &d);
                        assert!(!t.moving(), "{s:?} {i}");
                        // As often again as there are ways to leave it, and it is as it was.
                        for _ in 1..ways(s, i) {
                            assert!(seen(art, &t, &d) != before, "{s:?} {i} looks the same");
                            t.touch(s, i, at);
                            t.step(60.0, &d);
                        }
                        assert!(seen(art, &t, &d) == before, "{s:?} {i} is not as it was");
                    }
                });
            }
        });
    }
    /// What bends begins and ends where it always is.
    #[test]
    fn nothing_jumps_when_it_begins_or_ends() {
        for (s, i) in every().filter(|(s, i)| moves(*s, *i) != Off::None) {
            let d = with(s, i);
            let mut t = Tricks::default();
            t.touch(s, i, (0.0, 0.0));
            let f = s.frame();
            let mid = (f.0 + f.2 / 2.0, f.1 - f.3 / 2.0);
            for at in [0.0, lasts(s, i) - 0.001] {
                t.now[0].t = at;
                let still = at > 0.0 && ways(s, i) > 1;
                for n in 0..80 {
                    let p = (f.0 + 6.0 + (n % 9) as f32 * (f.2 - 12.0) / 9.0, f.1 - 6.0 - (n / 9) as f32 * (f.3 - 12.0) / 9.0);
                    let q = t.bend(s, &d, mid)(p);
                    assert!(still || (q.0 - p.0).hypot(q.1 - p.1) < 2.2 || q.0.is_nan() || (s, i) == (Rug, 4), "{s:?} {i} at {at}: {p:?} from {q:?}");
                }
            }
        }
    }
    #[test]
    fn one_song_at_a_time() {
        let mut d = with(Shelf, 5);
        d.put(Corner, Some(5));
        let mut t = Tricks::default();
        t.touch(Shelf, 5, (0.0, 0.0));
        assert!(t.plays(Shelf, &d).is_some());
        t.touch(Corner, 5, (0.0, 0.0));
        assert!(t.plays(Corner, &d).is_some() && t.plays(Shelf, &d).is_none());
        // It goes on after the hop, until it ends.
        t.step(8.0, &d);
        assert!(t.now.is_empty() && t.moving() && t.offs(&d)[Corner as usize] == Off::All);
        t.touch(Corner, 5, (0.0, 0.0));
        assert!(t.song.is_none());
        // Whoever is put away is quiet, too.
        t.touch(Shelf, 5, (0.0, 0.0));
        d.put(Shelf, None);
        t.step(0.1, &d);
        assert!(t.song.is_none());
        t.step(8.0, &d);
        assert!(!t.moving());
        t.touch(Corner, 5, (0.0, 0.0));
        t.step(Song::Waltz.long() + 0.1, &d);
        t.end();
        assert!(!t.moving());
    }
    #[test]
    fn another_one_in_its_place_begins_anew() {
        let mut t = Tricks::default();
        t.touch(Corner, 3, (0.0, 0.0));
        t.step(5.0, &with(Corner, 3));
        assert_eq!(t.left(Corner, &with(Corner, 3)), (1, 0));
        assert_eq!(t.left(Corner, &with(Corner, 0)), (0, 0));
        t.touch(Corner, 0, (0.0, 0.0));
        assert_eq!(t.left(Corner, &with(Corner, 3)), (0, 0));
    }
}
