//! What should not stand where a cat is: a glass of water, a plant in its pot. It gets pushed until it falls, and then it is in pieces.
use crate::life::Dice;
use crate::pen::{ink, Ink, Pen, P};
use crate::solid::{blend, noise, render, Bone, Egg, Rgb, Scene, Skin, V};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ware {
    Glass,
    Plant,
}
impl Ware {
    pub const ALL: [Ware; 2] = [Ware::Glass, Ware::Plant];
    /// Half its width at the height of a paw, and its height, in units of the cat.
    pub fn size(self) -> (f32, f32) {
        match self {
            Ware::Glass => (9.0, 32.0),
            Ware::Plant => (11.0, 22.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Stands,
    Falls,
    Broken,
}

/// A piece of it, seen from where it broke, in units of the cat.
#[derive(Clone, Copy, Debug)]
struct Piece {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    a: f32,
    va: f32,
    size: f32,
    /// 0 is a shard, 1 a drop of water or a crumb of soil.
    kind: u8,
}

/// In pixels of the desktop: `y` is where it stands.
#[derive(Clone, Debug)]
pub struct Item {
    pub kind: Ware,
    pub x: f32,
    pub y: f32,
    /// The way it will go.
    pub way: f32,
    pub stage: Stage,
    /// Seconds in this stage.
    pub age: f32,
    tilt: f32,
    spin: f32,
    vx: f32,
    vy: f32,
    /// Where it comes down. Over the edge that is lower than where it stood.
    floor: f32,
    over: bool,
    /// It still sways from the last push.
    sway: f32,
    /// From 0 to 1: how much of it is there.
    pub there: f32,
    /// On its way out, without having been broken.
    pub off: bool,
    pieces: Vec<Piece>,
}
/// So long the pieces lie there.
const LIES: f32 = 9.0;

impl Item {
    pub fn new(kind: Ware, x: f32, y: f32, way: f32) -> Item {
        Item { kind, x, y, way, stage: Stage::Stands, age: 0.0, tilt: 0.0, spin: 0.0, vx: 0.0, vy: 0.0, floor: y, over: false, sway: 0.0, there: 0.0, off: false, pieces: vec![] }
    }
    pub fn gone(&self) -> bool {
        self.there <= 0.0 && self.age > 0.1
    }
    /// It still matters to the cat.
    pub fn whole(&self) -> bool {
        self.stage != Stage::Broken && !self.off
    }
    pub fn moving(&self) -> bool {
        self.there < 1.0 || self.sway > 0.02 || self.stage == Stage::Falls || (self.stage == Stage::Broken && self.age < 1.6)
    }
    /// A paw is there now. What is in its way moves on.
    pub fn shove(&mut self, paw: f32, s: f32) {
        let to = paw + self.way * self.kind.size().0 * s;
        if self.stage == Stage::Stands && (to - self.x) * self.way > 0.0 {
            self.sway = (self.sway + (to - self.x).abs() / s * 0.05).min(1.0);
            self.x = to;
        }
    }
    /// Over it goes, down to `floor`. `hard` 1 is a gentle push.
    pub fn topple(&mut self, floor: f32, hard: f32, s: f32) {
        self.over = floor - self.y > 6.0 * s;
        (self.stage, self.age, self.floor) = (Stage::Falls, 0.0, floor);
        (self.spin, self.vx) = (self.way * if self.over { 5.5 } else { 1.5 } * hard, self.way * 34.0 * s * hard);
        self.vy = if self.over { -110.0 * s } else { 0.0 };
    }
    /// True in the moment in which it breaks.
    pub fn step(&mut self, dt: f32, s: f32, dice: &mut Dice) -> bool {
        self.age += dt;
        let fades = self.off || (self.stage == Stage::Broken && self.age > LIES);
        self.there = if fades { self.there - dt * 1.4 } else { (self.there + dt * 5.0).min(1.0) };
        self.sway *= (-dt * 4.5).exp();
        for p in &mut self.pieces {
            p.vy += 900.0 * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.a += p.va * dt;
            if p.y > 0.0 {
                // It jumps once or twice, and slides.
                p.y = 0.0;
                p.vy *= if p.kind == 0 { -0.32 } else { 0.0 };
                p.vx *= if p.kind == 0 { 0.55 } else { 0.0 };
                p.va *= 0.3;
                if p.vy.abs() < 40.0 {
                    (p.vx, p.vy, p.va) = (0.0, 0.0, 0.0);
                }
            }
        }
        if self.stage != Stage::Falls {
            return false;
        }
        self.x += self.vx * dt;
        let down = if self.over {
            self.vy += 1500.0 * s * dt;
            self.y += self.vy * dt;
            self.tilt += self.spin * dt;
            self.y >= self.floor
        } else {
            // Slowly at first, and then there is no stopping it.
            self.spin += self.way * (2.0 + self.tilt.abs() * 26.0) * dt;
            self.tilt += self.spin * dt;
            self.tilt.abs() > 1.42
        };
        if down {
            self.shatter(s, dice);
        }
        down
    }
    fn shatter(&mut self, s: f32, dice: &mut Dice) {
        let high = self.kind.size().1;
        // Lying down, its middle is not where it stood.
        self.x += if self.over { 0.0 } else { self.way * high * 0.5 * s };
        (self.stage, self.age, self.y) = (Stage::Broken, 0.0, self.floor);
        for i in 0..26 {
            let kind = (i >= 11) as u8;
            let out = dice.between(-1.0, 1.0);
            self.pieces.push(Piece {
                x: out * 9.0,
                y: -dice.between(1.0, 9.0),
                vx: out * dice.between(40.0, 120.0) + self.way * 24.0,
                vy: -dice.between(60.0, if kind == 0 { 230.0 } else { 300.0 }),
                a: dice.between(0.0, TAU),
                va: dice.between(-14.0, 14.0),
                size: if kind == 0 { dice.between(4.4, 8.4) } else { dice.between(1.1, 2.4) },
                kind,
            });
        }
    }
}

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}
struct Clay;
impl Skin for Clay {
    fn colour(&self, bone: &Bone, p: V) -> Rgb {
        let c = match bone.part {
            0 => blend(rgb(0xc8643c), rgb(0xe08a5c), noise(p * 0.35)),
            1 => blend(rgb(0x3d2a20), rgb(0x6b4b38), noise(p * 1.1)),
            2 => blend(rgb(0x3f8a45), rgb(0x86c65c), (noise(p * 0.3) * 0.7 + (p.1 * 0.9).sin() * 0.12 + 0.1).clamp(0.0, 1.0)),
            _ => blend(rgb(0xf39ab4), rgb(0xffd9e2), noise(p * 0.6)),
        };
        c.map(|v| (v * (1.0 + (noise(p * 1.3) - 0.5) * 0.12)).min(1.0))
    }
    fn face(&self, _: V, under: Rgb) -> (Rgb, f32) {
        (under, 0.0)
    }
}
/// A leaf, or a petal, from `at` this way.
fn leaf(limb: u8, part: u8, at: V, a: f32, z: f32, long: f32, wide: f32) -> Bone {
    let (s, c) = a.sin_cos();
    let up = V(s, c, z).unit();
    let side = V(c, -s, 0.0);
    let thin = V(side.1 * up.2 - side.2 * up.1, side.2 * up.0 - side.0 * up.2, side.0 * up.1 - side.1 * up.0).unit();
    Bone::egg(part, at + up * long, Egg { axes: [side, up, thin], radii: [wide, long, 1.7] }, 0.8).in_limb(limb)
}
/// The green part of it, leaning by `a` around `root`.
fn green(root: V, a: f32) -> Vec<Bone> {
    // Once it lies there, nothing grows into the ground.
    let bent = |q: f32| if root.1 < 6.0 { q.clamp(-1.45, 1.45) } else { q };
    let mut out: Vec<Bone> = [(-1.05f32, 0.2f32, 9.0f32), (1.0, 0.25, 9.5), (-0.5, -0.2, 11.5), (0.55, -0.2, 11.0), (0.02, 0.35, 10.0)]
        .iter()
        .enumerate()
        .map(|(i, (lean, z, long))| leaf(i as u8 + 1, 2, root, bent(lean + a), *z, *long, long * 0.42))
        .collect();
    let (s, c) = (a - 0.08).sin_cos();
    let top = root + V(s * 25.0, c * 25.0, 2.0);
    out.push(Bone::new(7, 2, root, 1.0, top, 0.9, 0.4));
    out.extend((0..5).map(|i| leaf(8 + i as u8, 3, top + V(0.0, 0.0, 1.5), i as f32 * TAU / 5.0 + a, 0.25, 3.3, 2.5)));
    out.push(Bone::new(14, 1, top + V(0.0, 0.0, 3.6), 1.7, top + V(0.0, 0.0, 3.7), 1.7, 0.4));
    out
}
fn solid(pen: &Pen, bones: &[Bone]) {
    let (scale, x, y) = pen.place();
    let p = render(&Scene { bones, scale, at: (x, y), fur: 0.0, bristle: 0.0, stands: |_| 0.0, over_edge: None }, &Clay);
    pen.dots(p.x, p.y, p.w, p.h, &p.dots);
}

/// Paint it where it stands, at the origin.
pub fn paint(pen: &Pen, i: &Item) {
    if i.stage == Stage::Broken {
        return pieces(pen, i);
    }
    let (half, high) = i.kind.size();
    let grown = 0.6 + 0.4 * (i.there * PI * 0.62).sin() / (PI * 0.62).sin();
    let a = i.tilt + (i.age * 24.0).sin() * i.sway * 0.09;
    let (s, c) = a.sin_cos();
    // Around the edge it tips over, or around its middle in the air.
    let foot = if i.over { (0.0, -high / 2.0) } else { (a.signum() * half * 0.75, 0.0) };
    let at = |x: f32, y: f32| ((foot.0 + (x - foot.0) * c - (y - foot.1) * s) * grown, (foot.1 + (x - foot.0) * s + (y - foot.1) * c) * grown);
    if !i.over {
        pen.haze(2.0, -0.4, half * 1.7, 3.6, Ink(0x000000, 0.32 * i.there));
    }
    match i.kind {
        Ware::Glass => {
            let ring = |y: f32, r: f32, from: f32, to: f32| (0..=14).map(move |k| from + (to - from) * k as f32 / 14.0).map(move |q| (q.cos() * r, y + q.sin() * r * 0.3));
            let wide = |y: f32| 7.4 - y / high * 2.4;
            let cup = |top: f32, thin: f32| -> Vec<P> { ring(-1.6 - thin, wide(0.0) - thin, 0.0, PI).chain(ring(top, wide(top) - thin, PI, TAU)).map(|p| at(p.0, p.1)).collect() };
            let round = |y: f32, thin: f32| -> Vec<P> { ring(y, wide(y) - thin, 0.0, TAU).map(|p| at(p.0, p.1)).collect() };
            // The water stays level for a while.
            let level = -high * 0.66 + s.abs() * 6.0;
            pen.fill(&cup(-high, 0.0), Ink(0xd9efff, 0.42));
            pen.fill(&cup(level, 1.0), Ink(0x3fa4e8, 0.66));
            pen.fill(&round(level, 1.0), Ink(0xb4e4ff, 0.92));
            pen.edge(&cup(-high, 0.0), 1.5, Ink(0x4f7f9f, 0.80));
            pen.edge(&round(-high, 0.0), 1.5, Ink(0x4f7f9f, 0.80));
            pen.edge(&round(-high, 0.3), 0.8, Ink(0xffffff, 0.95));
            pen.line(&[at(-5.6, -high * 0.84), at(-4.6, -high * 0.2)], 1.7, Ink(0xffffff, 0.80));
            pen.line(&[at(5.8, -high * 0.8), at(5.3, -high * 0.5)], 1.0, Ink(0xffffff, 0.55));
        }
        Ware::Plant => {
            // Seen from a little above, like the cat.
            let v = |x: f32, y: f32| {
                let p = at(x, -y);
                V(p.0, -p.1, 0.0)
            };
            let axes = {
                let (us, uc) = 0.33f32.sin_cos();
                [V(c, -s, 0.0), V(s * uc, c * uc, us), V(-s * us, -c * us, uc)]
            };
            let disc = |part: u8, y: f32, r: f32, h: f32| Bone::egg(part, v(0.0, y), Egg { axes, radii: [r * grown, h * grown, r * grown] }, 1.2);
            let mut bones = vec![Bone::new(0, 0, v(0.0, 8.0), 7.6 * grown, v(0.0, 13.0), 9.6 * grown, 1.0), disc(0, 3.0, 7.8, 3.0), disc(0, 18.6, 12.4, 2.7), disc(1, 20.6, 10.2, 1.7).in_limb(15)];
            if grown > 0.9 {
                bones.extend(green(v(0.0, 21.0), a));
            }
            solid(pen, &bones);
        }
    }
}
fn pieces(pen: &Pen, i: &Item) {
    let glass = i.kind == Ware::Glass;
    let spread = 1.0 - (-i.age * 5.0).exp();
    if glass {
        let wide = 10.0 + 25.0 * spread;
        pen.oval(0.0, -0.6, wide, 3.6, Ink(0x2f8fd0, 0.42));
        pen.oval(i.way * 3.0, -0.9, wide * 0.82, 2.6, Ink(0x8fd2f8, 0.55));
        pen.oval(-wide * 0.35, -1.5, wide * 0.22, 0.7, Ink(0xffffff, 0.75));
    } else {
        pen.haze(1.0, -0.4, 26.0, 3.8, Ink(0x000000, 0.30));
        let mut bones = vec![Bone::egg(1, V(0.0, 1.0, 0.0), Egg { axes: [V(1.0, 0.0, 0.0), V(0.0, 1.0, 0.0), V(0.0, 0.0, 1.0)], radii: [9.0 + 9.0 * spread, 5.0 - spread, 6.0] }, 1.0)];
        // It lies there, and the leaves hang.
        bones.extend(green(V(i.way * 3.0, 4.6, 1.0), i.way * (1.18 + 0.1 * (i.age * 9.0).sin() * (-i.age * 3.0).exp())));
        solid(pen, &bones);
    }
    for p in &i.pieces {
        if p.kind == 1 {
            let c = if glass { Ink(0x5bb6ee, 0.85) } else { ink(0x4a3427) };
            // Drops that have landed belong to the puddle.
            if !glass || p.y < 0.0 {
                pen.oval(p.x, p.y - p.size * 0.6, p.size, p.size * 0.9, c);
            }
            continue;
        }
        // Three or four corners, flat on the ground in the end.
        let n = 3 + (p.size * 10.0) as usize % 2;
        let flat = if p.y >= 0.0 { 0.55 } else { 1.0 };
        let shape: Vec<P> = (0..n)
            .map(|k| {
                let q = p.a + k as f32 * TAU / n as f32 + (k as f32 * 2.3 + p.size).sin() * 0.35;
                let r = p.size * (0.8 + 0.3 * (k as f32 * 1.7 + p.size * 3.0).cos());
                (p.x + q.cos() * r, p.y - p.size * 0.42 + q.sin() * r * flat)
            })
            .collect();
        if glass {
            pen.fill(&shape, Ink(0xd4eeff, 0.72));
            pen.edge(&shape, 1.0, Ink(0x5b8cac, 0.85));
            pen.line(&shape[..2], 0.8, Ink(0xffffff, 0.95));
        } else {
            pen.fill(&shape, ink(if n == 3 { 0xd4774b } else { 0xbf5d38 }));
            pen.edge(&shape, 0.9, ink(0x8f4327));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_falls_and_breaks_and_is_gone() {
        for kind in Ware::ALL {
            for (way, floor) in [(1.0, 500.0), (-1.0, 500.0), (1.0, 548.0)] {
                let mut dice = Dice::new(4);
                let mut i = Item::new(kind, 100.0, 500.0, way);
                for _ in 0..60 {
                    assert!(!i.step(1.0 / 60.0, 0.6, &mut dice));
                }
                assert!(i.whole() && i.there == 1.0);
                // A paw that comes from the wrong side, or does not reach it, moves nothing.
                i.shove(100.0 - way * 30.0, 0.6);
                assert_eq!(i.x, 100.0);
                i.shove(100.0, 0.6);
                assert!((i.x - 100.0) * way > 4.0);
                i.topple(floor, 1.0, 0.6);
                let broke = (0..240).filter(|_| i.step(1.0 / 60.0, 0.6, &mut dice)).count();
                assert_eq!((broke, i.stage, i.y), (1, Stage::Broken, floor), "{kind:?} {way} {floor}");
                assert!(!i.whole() && i.pieces.iter().all(|p| p.y == 0.0 && p.x.abs() < 95.0));
                (0..600).for_each(|_| {
                    i.step(1.0 / 60.0, 0.6, &mut dice);
                });
                assert!(i.gone());
            }
        }
    }
}
