//! What is in the toy box. Solids like the cat, lit by the same lamp.
use crate::pen::{ink, Ink, Pen, P};
use crate::solid::{blend, noise, render, Bone, Egg, Rgb, Scene, Skin, V};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toy {
    Yarn,
    Feather,
    Laser,
    Mouse,
    Fish,
    /// Not to play with. Put it behind the cat and wait.
    Cucumber,
}
impl Toy {
    pub const ALL: [Toy; 6] = [Toy::Yarn, Toy::Feather, Toy::Laser, Toy::Mouse, Toy::Fish, Toy::Cucumber];
    /// These follow the pointer. The others are thrown, and roll or run by themselves.
    pub fn led(self) -> bool {
        matches!(self, Toy::Feather | Toy::Laser)
    }
    /// Its radius in units of the cat.
    pub fn radius(self) -> f32 {
        match self {
            Toy::Yarn => 15.0,
            Toy::Feather => 12.0,
            Toy::Laser => 5.0,
            Toy::Mouse => 9.0,
            Toy::Fish => 8.0,
            Toy::Cucumber => 7.0,
        }
    }
    pub fn name(self, vi: bool) -> &'static str {
        match (self, vi) {
            (Toy::Yarn, true) => "Cuộn len",
            (Toy::Yarn, _) => "Yarn",
            (Toy::Feather, true) => "Cần lông vũ",
            (Toy::Feather, _) => "Feather wand",
            (Toy::Laser, true) => "Đèn laser",
            (Toy::Laser, _) => "Laser",
            (Toy::Mouse, true) => "Chuột cót",
            (Toy::Mouse, _) => "Toy mouse",
            (Toy::Fish, true) => "Cá khô",
            (Toy::Fish, _) => "Dried fish",
            (Toy::Cucumber, true) => "Dưa leo",
            (Toy::Cucumber, _) => "Cucumber",
        }
    }
}

/// How a toy is right now.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub t: f32,
    /// Turned by rolling, in radians.
    pub roll: f32,
    /// The mouse turns to the left by way of the front: half a turn is all the way.
    pub turn: f32,
    /// 1 looks right, -1 left.
    pub face: f32,
    pub shadow: f32,
}

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}
struct Cover {
    toy: Toy,
    roll: f32,
}
impl Skin for Cover {
    fn colour(&self, bone: &Bone, p: V) -> Rgb {
        let fuzz = 1.0 + (noise(p * 1.3) - 0.5) * 0.16;
        let c = match (self.toy, bone.part) {
            (Toy::Yarn, _) => {
                let (s, c) = self.roll.sin_cos();
                let q = V(p.0 * c - p.1 * s, p.0 * s + p.1 * c, p.2);
                // Wound first one way, then another.
                let bend = noise(q * 0.13) * 5.0;
                let (u, v) = if q.0 + q.1 * 0.6 > 3.0 {
                    (q.1 * 0.9 - q.0 * 0.45 + bend, 0.0)
                } else if q.1 > q.2 * 0.8 - 6.0 {
                    (q.0 * 0.85 + q.2 * 0.5 + bend, 0.35)
                } else {
                    (q.1 * 0.6 + q.0 * 0.8 - bend, 0.7)
                };
                let strand = (u * 2.1).sin() * 0.5 + 0.5;
                blend(rgb(0xc9861a), rgb(0xffcf52), strand.powf(0.6) * (0.88 + v * 0.17))
            }
            (Toy::Mouse, 1) => rgb(0xf3a9ad),
            (Toy::Mouse, 2) => rgb(0x1e1b20),
            (Toy::Mouse, 3) => rgb(0xe0b040),
            (Toy::Mouse, _) => rgb(0x9b9daf),
            (Toy::Fish, 2) => rgb(0x1e1b20),
            (Toy::Fish, k) => {
                let (s, c) = self.roll.sin_cos();
                let x = p.0 * c - p.1 * s;
                blend(rgb(if k == 1 { 0x3f8f9e } else { 0x63b7c2 }), rgb(0xcdeef0), if k == 0 { ((x * 1.5).sin() * 1.4 - 0.5).clamp(0.0, 0.55) } else { 0.0 })
            }
            (Toy::Cucumber, 1) => rgb(0x9c8a45),
            (Toy::Cucumber, _) => {
                let (s, c) = self.roll.sin_cos();
                let (x, y) = (p.0 * c - p.1 * s, p.0 * s + p.1 * c);
                // Pale stripes along it, which fade in the middle, and a pale end.
                let around = p.2.atan2(y + 2.0 - x * x * 0.011);
                let stripe = ((around * 7.0 + noise(p * 0.25)).sin() * 1.3 - 0.35).clamp(0.0, 1.0);
                let green = blend(rgb(0x2f6b2c), rgb(0x4f9440), noise(p * 0.5));
                let c = blend(green, rgb(0xb9d684), stripe * (0.25 + 0.55 * (x.abs() / 19.0).min(1.0)));
                let c = blend(c, rgb(0xd3df9a), ((x.abs() - 15.0) / 6.0).clamp(0.0, 0.8));
                // Warts.
                blend(c, rgb(0x234f22), ((noise(p * 0.75) - 0.70) * 9.0).clamp(0.0, 0.6))
            }
            (_, k) => {
                let c = [0xf28aa0, 0x5fc0cb, 0xf7c948, 0xf5ead6][k as usize % 4];
                // Barbs on both sides of a quill.
                rgb(c).map(|v| v * (0.9 + 0.16 * ((p.1 * 1.7 + (p.0 * 1.1).abs()) * 1.6).sin()))
            }
        };
        c.map(|v| (v * fuzz).min(1.0))
    }
    fn face(&self, _: V, under: Rgb) -> (Rgb, f32) {
        (under, 0.0)
    }
}

/// Paint a toy with its middle at the origin.
pub fn paint(pen: &Pen, toy: Toy, how: &Play) {
    let r = toy.radius();
    let flip = if how.face < 0.0 { -1.0 } else { 1.0 };
    let ball = |limb: u8, part: u8, at: V, r: f32| Bone::new(limb, part, at, r, at, r, 1.0);
    let egg = |limb: u8, part: u8, at: V, radii: [f32; 3], a: f32| {
        let (s, c) = a.sin_cos();
        Bone::egg(part, at, Egg { axes: [V(c, s, 0.0), V(-s, c, 0.0), V(0.0, 0.0, 1.0)], radii }, 2.0).in_limb(limb)
    };
    let mut bones = vec![];
    match toy {
        Toy::Laser => {
            pen.haze(0.0, 0.0, 15.0, 15.0, Ink(0xff2a3a, 0.55 * (0.85 + 0.15 * (how.t * 23.0).sin())));
            pen.oval(0.0, 0.0, 3.6, 3.6, ink(0xff3b48));
            pen.oval(0.0, 0.0, 1.9, 1.9, ink(0xffe3e3));
            return;
        }
        Toy::Yarn => {
            pen.haze(r * 0.3, r * 0.95, r * 1.35, r * 0.34, Ink(0x000000, 0.32 * how.shadow));
            // The loose end lies behind it.
            let thread: Vec<P> = (0..7).map(|i| i as f32 / 6.0).map(|k| (-flip * (r * 0.5 + k * r * 1.9), r * 0.88 + (k * 7.0).sin() * r * 0.12)).collect();
            pen.line(&thread, r * 0.17, ink(0xc9861a));
            pen.line(&thread, r * 0.10, ink(0xf3bb3c));
            bones.push(ball(0, 0, V::default(), r));
        }
        Toy::Mouse => {
            let ((ts, tc), (rs, rc)) = (how.turn.sin_cos(), how.roll.sin_cos());
            pen.haze(1.0, r * 0.95, 11.0 + 8.0 * tc.abs(), 3.6, Ink(0x000000, 0.34 * how.shadow));
            // Its nose up or down first, and then round.
            let v = |x: f32, y: f32, z: f32| {
                let (x, y) = (x * rc - y * rs, x * rs + y * rc);
                V(x * tc - z * ts, y, z * tc + x * ts)
            };
            let body = Egg { axes: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)], radii: [13.0, 8.4, 8.0] };
            bones.push(Bone::egg(0, v(0.0, -0.4, 0.0), body, 2.0).in_limb(0));
            bones.push(ball(0, 0, v(9.0, -2.4, 0.0), 5.0));
            bones.push(ball(1, 1, v(14.4, -2.6, 0.0), 1.7));
            for (i, z) in [(2, 5.0), (3, -5.0)] {
                let at = v(5.4, 7.4, z);
                bones.push(Bone::new(i, 0, at, 4.4, at + v(-1.2, 1.0, 0.0), 4.0, 1.0));
                // The pink of it can be seen from the front and from the side.
                bones.push(ball(i + 2, 1, at + V(0.8 * tc, 0.2, 2.4 * ts.max(tc.abs())), 2.9));
            }
            for z in [4.6, -4.6] {
                bones.push(ball(6, 2, v(10.2, 1.0, z), 1.35));
            }
            let sway = |i: f32| (how.t * 1.5 - i).sin() * i * 0.55;
            for i in 0..4 {
                let k = i as f32;
                bones.push(Bone::new(7, 1, v(-11.0 - k * 5.0, -4.6 + sway(k), 0.0), 1.2, v(-16.0 - k * 5.0, -4.6 + sway(k + 1.0), 0.0), 1.0, 0.4));
            }
            // The key that winds it up.
            let (s, c) = how.t.sin_cos();
            bones.push(Bone::new(8, 3, v(-3.0, 7.0, 0.0), 1.0, v(-3.0, 13.0, 0.0), 1.0, 0.4));
            for k in [-3.2, 3.2] {
                bones.push(ball(8, 3, v(-3.0 + k * c, 14.6, k * s), 2.6));
            }
        }
        Toy::Fish => {
            pen.haze(1.0, r * 0.9, 17.0, 3.4, Ink(0x000000, 0.32 * how.shadow));
            let (s, c) = how.roll.sin_cos();
            let at = |x: f32, y: f32, z: f32| V(x * c + y * s, y * c - x * s, z);
            bones.push(egg(0, 0, V::default(), [13.5, 7.2, 4.6], -how.roll));
            for k in [-1.0, 1.0] {
                bones.push(Bone::new(1 + (k > 0.0) as u8, 1, at(-11.0, 0.0, 0.0), 2.0, at(-19.0, k * 6.0, 0.0), 2.5, 1.0));
            }
            bones.push(Bone::new(3, 1, at(-3.0, 5.0, 0.0), 2.4, at(-5.0, 9.4, 0.0), 1.0, 1.0));
            bones.push(ball(4, 2, at(8.0, 1.6, 3.6), 1.4));
        }
        Toy::Cucumber => {
            pen.haze(1.0, r * 0.95, 25.0, 3.8, Ink(0x000000, 0.34 * how.shadow));
            let (s, c) = how.roll.sin_cos();
            // Bent a little, both ends up.
            let at = |x: f32| V(x * c + (x * x * 0.011 - 2.0) * s, (x * x * 0.011 - 2.0) * c - x * s, 0.0);
            let thick = |x: f32| 6.9 - (x / 19.0).powi(2) * 1.5;
            for i in 0..6 {
                let (a, b) = (-18.0 + i as f32 * 6.0, -12.0 + i as f32 * 6.0);
                bones.push(Bone::new(0, 0, at(a), thick(a), at(b), thick(b), 1.0));
            }
            bones.push(Bone::new(1, 1, at(-23.0), 1.7, at(-27.0), 1.2, 0.6));
        }
        Toy::Feather => {
            let sway = (how.t * 5.0).sin() * 0.09 + how.roll;
            for (i, (a, long)) in [(-0.42f32, 21.0f32), (0.38, 21.0), (0.0, 25.0)].into_iter().enumerate() {
                let a = a + sway;
                let d = V(a.sin(), -a.cos(), 0.0);
                bones.push(egg(i as u8 + 1, i as u8, d * (long * 0.55) + V(0.0, 6.0, i as f32 * 1.4), [3.7, long * 0.5, 1.5], a));
            }
            bones.push(ball(5, 2, V(0.0, 7.0, 3.0), 3.4));
        }
    }
    let (scale, x, y) = pen.place();
    let p = render(&Scene { bones: &bones, scale, at: (x, y), fur: 0.0, bristle: 0.0, stands: |_| 0.0, over_edge: None }, &Cover { toy, roll: how.roll });
    pen.dots(p.x, p.y, p.w, p.h, &p.dots);
}

/// A ball for the beach, striped, with its middle at the origin. `light` is 1 by day.
pub fn beach(pen: &Pen, r: f32, roll: f32, light: f32) {
    struct Stripes(f32, f32, f32);
    impl Skin for Stripes {
        fn colour(&self, _: &Bone, p: V) -> Rgb {
            let (s, c) = self.0.sin_cos();
            // The poles lie to the side, a little towards you.
            let q = V(p.0 * c - p.1 * s, p.0 * s + p.1 * c, p.2);
            let pole = V(0.22, 0.42, 0.88);
            let up = q.dot(pole) / self.1;
            let a = q.dot(V(0.97, 0.0, -0.243)).atan2(q.dot(V(-0.102, 0.907, -0.408)));
            let c = match ((a / TAU + 0.5) * 6.0) as usize % 6 {
                _ if up.abs() > 0.955 => 0xfff6e2,
                0 => 0xe9785c,
                2 => 0x3f9fa8,
                4 => 0xf7c948,
                _ => 0xfff6e2,
            };
            rgb(c).map(|v| v * self.2)
        }
        fn face(&self, _: V, under: Rgb) -> (Rgb, f32) {
            (under, 0.0)
        }
    }
    let bones = [Bone::new(0, 0, V::default(), r, V::default(), r, 1.0)];
    let (scale, x, y) = pen.place();
    let p = render(&Scene { bones: &bones, scale, at: (x, y), fur: 0.0, bristle: 0.0, stands: |_| 0.0, over_edge: None }, &Stripes(roll, r, light));
    pen.dots(p.x, p.y, p.w, p.h, &p.dots);
}

/// The wand in your hand at `hand`, and the string to the feathers at the origin.
pub fn wand(pen: &Pen, hand: P) {
    let sag = ((hand.0 * 0.5) + 4.0, hand.1 * 0.45);
    pen.line(&[hand, sag, (0.0, -7.0)], 0.9, ink(0xf5ead6));
    let end = (hand.0 + 46.0, hand.1 + 30.0);
    pen.line(&[hand, end], 3.0, ink(0x6d4527));
    pen.line(&[hand, end], 1.6, ink(0xb67a45));
}

/// Half turns that bring a lying fish to rest on its belly.
pub fn level(roll: f32) -> f32 {
    ((roll + PI).rem_euclid(TAU)) - PI
}
