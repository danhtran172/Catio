//! Who drops by: small animals that the cat can chase. They come by themselves and always get away.
use crate::life::Dice;
use crate::pen::{ink, Ink, Pen};
use crate::solid::{blend, noise, render, Bone, Egg, Rgb, Scene, Skin, V};
use crate::world::{under, Ground, World};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Mouse,
    Butterfly,
    /// Only at night.
    Firefly,
    Bird,
    Ladybug,
    /// Soap bubbles, a whole swarm.
    Bubbles,
}
/// What the cat makes of somebody who drops by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Manner {
    /// After it!
    Hunts,
    /// It would rather keep its distance.
    Wary,
    Fond,
    /// Together, or at least it thinks so.
    Plays,
}
impl Kind {
    /// The three ways in which it may go.
    pub fn manners(self) -> [Manner; 3] {
        match self {
            // Runs from the mouse, or sits down with it, nose to nose.
            Kind::Mouse => [Manner::Hunts, Manner::Wary, Manner::Fond],
            // Lets it sit on its nose, or turns after it until it falls over.
            Kind::Butterfly => [Manner::Hunts, Manner::Fond, Manner::Plays],
            // Lies down and dreams, or dances.
            Kind::Firefly => [Manner::Hunts, Manner::Fond, Manner::Plays],
            // Only chatters at it, or sings along.
            Kind::Bird => [Manner::Hunts, Manner::Wary, Manner::Plays],
            // Backs away from it, or puts its chin down, and up it climbs.
            Kind::Ladybug => [Manner::Hunts, Manner::Wary, Manner::Fond],
            // Jumps whenever one bursts, or waits for one with its nose.
            Kind::Bubbles => [Manner::Hunts, Manner::Wary, Manner::Fond],
        }
    }
    pub const ALL: [Kind; 6] = [Kind::Mouse, Kind::Butterfly, Kind::Firefly, Kind::Bird, Kind::Ladybug, Kind::Bubbles];
    pub fn flies(self) -> bool {
        matches!(self, Kind::Butterfly | Kind::Firefly | Kind::Bubbles)
    }
}

/// One of them, in pixels of the desktop. `y` is where the feet are, or the middle of what flies.
#[derive(Clone, Debug)]
pub struct Guest {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub way: f32,
    pub age: f32,
    /// Counts steps, or beats of the wings.
    pub stride: f32,
    vx: f32,
    vy: f32,
    /// It stops for so long.
    pub rest: f32,
    /// Between the paws of the cat, or on its nose.
    pub held: f32,
    /// It has been on the nose.
    pub sat: bool,
    /// How often it has slipped away.
    pub dodged: u32,
    /// On its way out.
    pub off: bool,
    pub gone: bool,
    /// From 0 to 1: how much of it is there.
    pub there: f32,
    /// Bubbles: where, seen from `x`, `y`, and how large. Without a size it has burst.
    pub swarm: Vec<(f32, f32, f32)>,
    /// How far from here it may go.
    ends: (f32, f32),
    indoors: bool,
}

impl Guest {
    /// It turns up somewhere near the cat at `x`. `s` is the scale of the cat.
    pub fn new(kind: Kind, x: f32, w: &World, s: f32, dice: &mut Dice) -> Guest {
        let room = w.room();
        let ends = room.map_or((w.left, w.right), |d| (d.x0, d.x1));
        // From the side where there is more room.
        let side = if x - ends.0 > ends.1 - x { -1.0 } else { 1.0 };
        let far = match kind {
            Kind::Bird => dice.between(210.0, 300.0),
            Kind::Ladybug => 110.0,
            _ => 460.0,
        } * s;
        let g = w.grounds();
        let mut at = x + side * far;
        if let Some(d) = room {
            // Out of the box, or in through the window.
            at = if kind.flies() { d.pane } else { d.chest };
        }
        let at = at.clamp(ends.0 + 8.0 * s, ends.1 - 8.0 * s);
        let ground = g[under(&g, at)].y;
        let y = match kind {
            Kind::Mouse | Kind::Ladybug => ground,
            Kind::Bird => ground - 260.0 * s,
            _ => ground - 170.0 * s,
        };
        let swarm = if kind == Kind::Bubbles { (0..8).map(|_| (dice.between(-90.0, 90.0) * s, dice.between(-60.0, 50.0) * s, dice.between(6.0, 13.0))).collect() } else { vec![] };
        let way = if at > x { -1.0 } else { 1.0 };
        Guest { kind, x: at, y, way, age: 0.0, stride: 0.0, vx: 0.0, vy: 0.0, rest: 0.0, held: 0.0, sat: false, dodged: 0, off: false, gone: false, there: 0.0, swarm, ends, indoors: room.is_some() }
    }
    /// It has had enough.
    pub fn flee(&mut self, from: f32) {
        self.off = true;
        (self.held, self.rest) = (0.0, 0.0);
        self.way = if self.x < from { -1.0 } else { 1.0 };
    }
    /// It slips through between the paws, and runs the other way.
    pub fn dodge(&mut self, s: f32) {
        self.dodged += 1;
        self.way = -self.way;
        self.vy = -330.0 * s;
        self.held = 0.0;
        self.rest = 0.0;
    }
    /// The bubble that is nearest to `x` comes down to there, by so much.
    pub fn sink(&mut self, x: f32, to: (f32, f32), by: f32) {
        let (gx, gy) = (self.x, self.y);
        let near = |b: &(f32, f32, f32)| (gx + b.0 - x).abs();
        if let Some(b) = self.swarm.iter_mut().filter(|b| b.2 > 0.0).min_by(|a, b| near(a).total_cmp(&near(b))) {
            let (dx, dy) = (to.0 - gx - b.0, to.1 - gy - b.1);
            let k = by / dx.hypot(dy).max(by);
            (b.0, b.1) = (b.0 + dx * k, b.1 + dy * k);
        }
    }
    /// The middle of it, or of the nearest bubble.
    pub fn target(&self, x: f32) -> (f32, f32) {
        let left = self.swarm.iter().filter(|b| b.2 > 0.0).min_by(|a, b| (self.x + a.0 - x).abs().total_cmp(&(self.x + b.0 - x).abs()));
        left.map_or((self.x, self.y), |b| (self.x + b.0, self.y + b.1))
    }
    /// Bursts the bubbles that are this close. Where the last one was.
    pub fn burst(&mut self, x: f32, y: f32, s: f32) -> Option<(f32, f32)> {
        let (gx, gy) = (self.x, self.y);
        let mut at = None;
        for b in self.swarm.iter_mut().filter(|b| b.2 > 0.0) {
            if (gx + b.0 - x).hypot(gy + b.1 - y) < (b.2 + 13.0) * s {
                b.2 = 0.0;
                at = Some((gx + b.0, gy + b.1));
            }
        }
        at
    }

    /// `cat` is where its paws are, `after` whether it comes for this one.
    pub fn step(&mut self, dt: f32, g: &[Ground], cat: (f32, f32), after: bool, s: f32, dice: &mut Dice) {
        self.age += dt;
        self.there = if self.off && (self.kind != Kind::Mouse || self.indoors) { self.there - dt * 1.1 } else { (self.there + dt * 3.0).min(1.0) };
        if self.there <= 0.0 {
            self.gone = true;
            return;
        }
        let ground = g[under(g, self.x)].y;
        let d = self.x - cat.0;
        match self.kind {
            Kind::Mouse => self.scurry(dt, ground, d, after, s, dice),
            Kind::Ladybug if !self.off && self.held > 0.0 => {
                // On the head of the cat, which sees to it where that is.
                self.held -= dt;
                self.stride += dt * 0.6;
                self.off = self.held <= 0.0;
            }
            Kind::Ladybug if !self.off => {
                self.rest -= dt;
                if self.rest < 0.0 {
                    self.x += self.way * 17.0 * s * dt;
                    self.stride += dt * 3.0;
                    if self.rest < -2.6 {
                        self.rest = dice.between(0.3, 1.2);
                    }
                }
                self.y = ground;
                self.off = self.age > 22.0;
            }
            Kind::Bird if !self.off => {
                self.rest -= dt;
                if self.y < ground - 1.0 && self.vy >= 0.0 && self.age < 4.0 && self.dodged == 0 {
                    // Down it comes.
                    self.y += (ground - self.y).min(170.0 * s) * (1.0 - (-dt * 3.4).exp()) + 14.0 * s * dt;
                    self.x += self.way * 46.0 * s * dt;
                    self.stride += dt * 9.0;
                    self.y = self.y.min(ground);
                } else {
                    // Hops about and pecks.
                    self.dodged = 1;
                    self.vy += 900.0 * s * dt;
                    self.y += self.vy * dt;
                    if self.y >= ground {
                        (self.y, self.vy) = (ground, 0.0);
                    } else {
                        self.x += self.way * 60.0 * s * dt;
                    }
                    if self.rest < 0.0 && self.vy == 0.0 {
                        self.rest = dice.between(0.5, 1.5);
                        if dice.roll() < 0.35 {
                            self.way = -self.way;
                        }
                        self.vy = -150.0 * s;
                    }
                }
                self.off = self.age > 20.0;
            }
            Kind::Bubbles if !self.off => {
                self.x += (self.way * 24.0 + (self.age * 0.7).sin() * 16.0) * s * dt;
                self.y += ((cat.1 - 96.0 * s - self.y) * 0.35 + (self.age * 1.3).sin() * 12.0 * s) * dt;
                for (i, b) in self.swarm.iter_mut().enumerate() {
                    let a = self.age * (0.7 + i as f32 * 0.09) + i as f32 * 2.0;
                    b.0 += a.cos() * 9.0 * s * dt;
                    b.1 += (a * 1.3).sin() * 11.0 * s * dt;
                }
                self.off = self.age > 18.0 || self.swarm.iter().all(|b| b.2 <= 0.0);
            }
            Kind::Butterfly | Kind::Firefly if !self.off && self.held > 0.0 => {
                // On the nose: `x` and `y` are set by the cat.
                self.held -= dt;
                self.stride += dt * 1.2;
                if self.held <= 0.0 {
                    self.vy = -120.0 * s;
                }
            }
            Kind::Butterfly | Kind::Firefly if !self.off => {
                self.stride += dt * 7.0;
                let a = self.age;
                let to = (cat.0 + ((a * 0.83).sin() * 74.0 + (a * 2.1).sin() * 22.0) * s, cat.1 - (100.0 + (a * 1.27).sin() * 34.0 + (a * 3.7).sin() * 10.0) * s);
                self.vx += ((to.0 - self.x) * 5.0 - self.vx * 3.2) * dt;
                self.vy += ((to.1 - self.y) * 5.0 - self.vy * 3.2) * dt;
                (self.vx, self.vy) = (self.vx.clamp(-190.0 * s, 190.0 * s), self.vy.clamp(-190.0 * s, 190.0 * s));
                self.x += self.vx * dt;
                self.y = (self.y + self.vy * dt).min(ground - 12.0 * s);
                if self.vx.abs() > 8.0 * s {
                    self.way = self.vx.signum();
                }
                self.off = a > 21.0;
            }
            _ => {
                // Up and away.
                self.stride += dt * 10.0;
                self.vx += (self.way * 210.0 * s - self.vx) * dt * 3.0;
                self.vy += (-200.0 * s - self.vy) * dt * 4.0;
                self.x += self.vx * dt;
                self.y += self.vy * dt;
            }
        }
        if self.kind != Kind::Mouse || self.indoors {
            self.x = self.x.clamp(self.ends.0 + 6.0 * s, self.ends.1 - 6.0 * s);
        }
    }

    fn scurry(&mut self, dt: f32, ground: f32, d: f32, after: bool, s: f32, dice: &mut Dice) {
        if self.held > 0.0 {
            // Wriggles, until a paw gives.
            self.held -= dt;
            self.stride += dt * 5.0;
            if self.held <= 0.0 {
                self.flee(self.x - self.way);
                self.vy = -260.0 * s;
            }
            return;
        }
        self.rest -= dt;
        // It is only quick when it has to be.
        let hot = self.off || (after && d.abs() < 210.0 * s);
        // Even then it freezes now and again, and that is when it is caught.
        let grounded = self.vy == 0.0 && (self.y - ground).abs() < 2.0;
        if self.rest > 0.0 && !self.off && grounded {
            return;
        }
        if !self.off && self.rest < -1.4 {
            self.rest = if hot { dice.between(0.5, 0.9) } else { dice.between(0.35, 1.1) };
        }
        let speed = if self.off {
            390.0
        } else if hot {
            (262.0 - self.age * 6.0).max(170.0)
        } else {
            165.0
        } * s;
        let climb = self.y - ground;
        if self.vy != 0.0 || climb < -2.0 {
            // In the air.
            self.vy += 1500.0 * s * dt;
            self.y += self.vy * dt;
            if self.y >= ground && self.vy > 0.0 {
                (self.y, self.vy) = (ground, 0.0);
            }
        } else if climb > 1.5 {
            // Straight up a wall.
            self.y = (self.y - 330.0 * s * dt).max(ground);
            self.stride += dt * 6.0;
            return;
        } else {
            self.y = ground;
        }
        self.x += self.way * speed * dt;
        self.stride += speed * dt / (24.0 * s);
        let (a, b) = self.ends;
        if self.indoors {
            if self.x < a + 16.0 * s || self.x > b - 16.0 * s {
                self.x = self.x.clamp(a + 16.0 * s, b - 16.0 * s);
                self.way = -self.way;
            }
        } else if self.x < a - 40.0 * s || self.x > b + 40.0 * s {
            self.gone = true;
        }
        self.off |= self.age > 26.0;
    }
}

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}
struct Coat(Kind);
impl Skin for Coat {
    fn colour(&self, bone: &Bone, p: V) -> Rgb {
        let fuzz = 1.0 + (noise(p * 1.3) - 0.5) * 0.14;
        let c = match (self.0, bone.part) {
            (_, 9) => rgb(0x1a171c),
            (Kind::Mouse, 1) => rgb(0xf0a4a8),
            (Kind::Mouse, 2) => rgb(0xefe6dc),
            (Kind::Mouse, _) => blend(rgb(0xefe6dc), rgb(0x9a8576), ((p.1 + 6.0) * 0.32).clamp(0.0, 1.0)),
            (Kind::Bird, 1) => rgb(0xf29a3c),
            (Kind::Bird, 2) => rgb(0x3f7fb8),
            (Kind::Bird, _) => blend(rgb(0xfdf0dc), rgb(0x5da3d9), ((p.1 - 9.0) * 0.3).clamp(0.0, 1.0)),
            (Kind::Ladybug, 1) => rgb(0x26222a),
            (Kind::Ladybug, _) => {
                let dot = [(-3.4, 2.0), (1.6, 3.2), (-0.6, -0.4), (4.2, 0.2), (-5.6, -1.2)].iter().any(|d| (p.0 - d.0).hypot((p.1 - 5.0 - d.1) * 1.2) < 1.35);
                rgb(if dot { 0x26222a } else { 0xe5402f })
            }
            (_, 1) => rgb(0x4a3540),
            (_, k) => blend(rgb(if k == 2 { 0xf59ab5 } else { 0xf7b64a }), rgb(0xfff2dc), (noise(p * 0.5) - 0.35).clamp(0.0, 0.5)),
        };
        c.map(|v| (v * fuzz).min(1.0))
    }
    fn face(&self, _: V, under: Rgb) -> (Rgb, f32) {
        (under, 0.0)
    }
}

/// Paint it with its feet, or its middle, at the origin. `s` is the scale, `t` seconds.
pub fn paint(pen: &Pen, g: &Guest, s: f32, t: f32) {
    let f = g.way;
    let v = |x: f32, y: f32, z: f32| V(x * f, y, z);
    let ball = |limb: u8, part: u8, at: V, r: f32| Bone::new(limb, part, at, r, at, r, 1.0);
    let egg = |limb: u8, part: u8, at: V, radii: [f32; 3], a: f32| {
        let (sa, ca) = (a * f).sin_cos();
        Bone::egg(part, at, Egg { axes: [V(ca, sa, 0.0), V(-sa, ca, 0.0), V(0.0, 0.0, 1.0)], radii }, 1.6).in_limb(limb)
    };
    // Low things have a shadow; what is in the air has none here.
    let mut bones = vec![];
    match g.kind {
        Kind::Mouse => {
            pen.haze(0.0, -0.5, 15.0, 3.0, Ink(0x000000, 0.3));
            let wriggle = if g.held > 0.0 { (t * 31.0).sin() * 1.6 } else { 0.0 };
            let a = g.stride * TAU;
            let bob = (a * 2.0).sin().abs() * 0.8;
            bones.push(egg(0, 0, v(-2.0, 7.2 + bob, wriggle), [9.6, 6.6, 6.2], 0.0));
            bones.push(Bone::new(0, 0, v(5.0, 6.8 + bob, wriggle), 4.9, v(9.4, 5.6 + bob, wriggle), 3.0, 2.0));
            bones.push(ball(1, 1, v(12.4, 5.7 + bob, wriggle), 1.15));
            for (i, z) in [(2, 4.4), (3, -3.6)] {
                let at = v(2.4, 12.6 + bob, z);
                bones.push(ball(i, 0, at, 3.5));
                bones.push(ball(i + 2, 1, at + v(0.9, 0.0, 1.9), 2.3));
            }
            bones.push(ball(6, 9, v(8.2, 8.2 + bob, 3.0), 1.05));
            for (i, (x, z, o)) in [(5.0, 3.0, 0.0), (4.0, -3.0, 0.5), (-7.0, 3.6, 0.5), (-8.0, -3.6, 0.0)].into_iter().enumerate() {
                let b = a + o * TAU;
                let still = if g.rest > 0.0 && !g.off { 0.0 } else { 1.0 };
                let at = v(x + b.cos() * 3.0 * still, 1.4 + b.sin().max(0.0) * 2.2 * still, z);
                bones.push(Bone::new(7 + i as u8, 1, at, 1.4, at + v(1.6, 0.0, 0.0), 1.3, 0.6));
            }
            let sway = |i: f32| (t * 11.0 - i * 1.2).sin() * i * 0.7;
            for i in 0..5 {
                let k = i as f32;
                bones.push(Bone::new(12, 1, v(-10.5 - k * 3.6, 5.0 + sway(k) + k * 0.7, 0.0), 1.1 - k * 0.12, v(-14.1 - k * 3.6, 5.7 + sway(k + 1.0) + k * 0.7, 0.0), 0.98 - k * 0.12, 0.3));
            }
        }
        Kind::Bird => {
            let air = g.off || g.age < 4.0 && g.dodged == 0;
            if !air {
                pen.haze(0.0, -0.5, 10.0, 2.4, Ink(0x000000, 0.28));
            }
            // Pecks while it rests.
            let peck = if !air && g.rest > 0.25 { (t * 9.0).sin().max(0.0) } else { 0.0 };
            bones.push(egg(0, 0, v(-1.0, 9.0, 0.0), [9.0, 6.8, 6.4], 0.35 - peck * 0.5));
            let head = v(6.4 + peck * 2.0, 15.6 - peck * 8.0, 0.0);
            bones.push(ball(0, 0, head, 5.2));
            bones.push(Bone::new(1, 1, head + v(4.4, -0.6, 0.0), 1.7, head + v(8.2, -1.4 - peck * 2.0, 0.0), 0.4, 0.4));
            bones.push(ball(2, 9, head + v(2.2, 1.2, 4.0), 1.15));
            bones.push(Bone::new(3, 2, v(-8.0, 9.5, 0.0), 2.2, v(-17.0, 12.0, 0.0), 1.7, 1.2));
            let beat = if air { (g.stride * TAU * 0.5).sin() } else { -0.9 };
            for (i, z) in [(4u8, 1.0f32), (5, -1.0)] {
                if air {
                    bones.push(Bone::new(i, 2, v(0.0, 11.0, z * 4.0), 2.6, v(-5.0, 11.0 + beat * 13.0, z * 13.0), 1.3, 1.0));
                } else {
                    bones.push(egg(i, 2, v(-2.6, 9.4, z * 5.2), [7.4, 4.0, 1.9], 0.3));
                }
            }
            for (i, z) in [(6u8, 2.4f32), (7, -2.4)] {
                let foot = if air { v(-5.0, 3.0, z) } else { v(1.0, 0.7, z) };
                bones.push(Bone::new(i, 1, v(-0.5, 4.0, z), 0.8, foot, 0.8, 0.4));
            }
        }
        Kind::Ladybug => {
            pen.haze(0.0, -0.3, 8.5, 2.0, Ink(0x000000, 0.3));
            let lift = if g.off { 0.5 } else { 0.0 };
            bones.push(egg(0, 0, v(-0.6, 4.4, 0.0), [7.6, 5.2 - lift, 6.0], 0.0));
            bones.push(ball(1, 1, v(6.6, 3.6, 0.0), 2.9));
            for (i, (x, z)) in [(-4.0, 5.0), (0.0, 5.4), (4.0, 5.0)].into_iter().enumerate() {
                let q = (g.stride * TAU + i as f32 * 2.1).sin() * 0.9;
                bones.push(Bone::new(2 + i as u8, 1, v(x, 2.0, z), 0.7, v(x + q, 0.5, z + 1.6), 0.6, 0.3));
            }
            for z in [-1.4, 1.4] {
                bones.push(Bone::new(6, 1, v(8.2, 5.4, z), 0.45, v(11.0, 8.4, z * 1.6), 0.6, 0.2));
            }
            if g.off {
                for z in [-1.0f32, 1.0] {
                    let b = (t * 60.0).sin() * 3.0;
                    bones.push(egg(8, 2, v(-3.0, 11.0 + b, z * 5.0), [4.2, 5.5, 0.8], 0.7));
                }
            }
        }
        Kind::Butterfly => {
            // The wings clap over its back.
            let open = 0.25 + 0.75 * (0.5 + 0.5 * (g.stride * TAU * 0.5).sin());
            for (i, z) in [(1u8, 1.0f32), (2, -1.0)] {
                let a = z * open * 1.25;
                let (sa, ca) = a.sin_cos();
                let out = V(0.0, ca, sa);
                for (part, x, long, wide) in [(2, 2.4f32, 8.6f32, 5.4f32), (3, -3.4, 6.2, 4.4)] {
                    let lean = if part == 2 { 0.35 } else { -0.45 };
                    let up = (out + V(lean * f, 0.0, 0.0)).unit();
                    let thin = V(0.0, -sa, ca);
                    let fore = V(up.1 * thin.2 - up.2 * thin.1, up.2 * thin.0 - up.0 * thin.2, up.0 * thin.1 - up.1 * thin.0).unit();
                    bones.push(Bone::egg(part, v(x, 0.0, 0.0) + up * long * 0.9, Egg { axes: [fore, up, thin], radii: [wide, long, 0.9] }, 0.8).in_limb(i));
                }
            }
            bones.push(Bone::new(3, 1, v(-5.0, -0.6, 0.0), 1.1, v(5.0, 0.4, 0.0), 1.5, 0.4));
            for z in [-0.8, 0.8] {
                bones.push(Bone::new(4, 1, v(5.6, 1.0, z), 0.4, v(9.0, 5.0, z * 2.6), 0.6, 0.2));
            }
        }
        Kind::Firefly => {
            let glow = 0.55 + 0.45 * (t * 2.3).sin() * (t * 0.9).cos();
            pen.haze(0.0, 0.0, 26.0, 26.0, Ink(0xd8ff6a, 0.42 * glow));
            pen.haze(0.0, 0.0, 11.0, 11.0, Ink(0xf4ffb0, 0.85 * glow));
            pen.oval(0.0, 0.0, 2.6, 2.6, Ink(0xfdffe0, 0.6 + 0.4 * glow));
            pen.oval(2.4 * f, -1.0, 1.5, 1.2, ink(0x3a3428));
            return;
        }
        Kind::Bubbles => {
            for (i, b) in g.swarm.iter().enumerate().filter(|b| b.1 .2 > 0.0) {
                let (x, y, r) = (b.0 / s, b.1 / s, b.2);
                let wob = 1.0 + (t * 3.0 + i as f32).sin() * 0.05;
                let (rx, ry) = (r * wob, r / wob);
                pen.oval(x, y, rx, ry, Ink(0xbfe6ff, 0.55));
                pen.oval(x, y, rx - 1.1, ry - 1.1, Ink(0xf3fbff, 0.38));
                pen.haze(x + r * 0.35, y + r * 0.4, r * 0.7, r * 0.6, Ink([0xff9fd0, 0xa9f0c0, 0xffe08a][i % 3], 0.45));
                pen.oval(x - r * 0.38, y - r * 0.42, r * 0.24, r * 0.17, Ink(0xffffff, 0.95));
                pen.oval(x + r * 0.42, y + r * 0.46, r * 0.1, r * 0.08, Ink(0xffffff, 0.8));
            }
            return;
        }
    }
    let (scale, x, y) = pen.place();
    let p = render(&Scene { bones: &bones, scale, at: (x, y), fur: 0.0, bristle: 0.0, stands: |_| 0.0, over_edge: None }, &Coat(g.kind));
    pen.dots(p.x, p.y, p.w, p.h, &p.dots);
}
