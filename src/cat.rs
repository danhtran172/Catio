//! The cat itself: a soft solid built around the skeleton of a pose, seen from a little above. It turns like a thing, not like a drawing: through facing you, from one side to the other.
use crate::breed::{Breed, Coat, Ears};
use crate::pen::{hull, ink, Ink, Pen, P};
use crate::pose::Pose;
use crate::solid::{blend, hyp, noise, render, Bone, Egg, Picture, Rgb, Scene, Shell, Skin, V};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use windows_numerics::Matrix3x2;

/// How far the eye looks down on it.
pub const ABOVE: f32 = 0.33;
/// How far a cat that walks to the right is turned towards you.
pub const ASIDE: f32 = 0.56;

/// Everything there is to know about one picture of a cat.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub breed: &'a Breed,
    pub pose: Pose,
    /// Seconds, for whatever moves by itself.
    pub t: f32,
    /// 1 looks right, -1 left; between them the cat faces you.
    pub face: f32,
    /// Turned further, in radians.
    pub spin: f32,
    /// How dark the shadow is.
    pub shadow: f32,
    /// Hide what is below the ground: the cat is behind an edge.
    pub behind: bool,
    /// The same picture will be asked for again.
    pub keep: bool,
}

// Parts of the body.
const TRUNK: u8 = 0;
const NECK: u8 = 1;
const HEAD: u8 = 2;
const EAR: u8 = 3;
const FRONT: u8 = 4;
const BACK: u8 = 5;
const TAIL: u8 = 6;
const TUFT: u8 = 7;
/// The end of a front leg, and of a back leg.
const PAW: u8 = 8;
const FOOT: u8 = 9;
const EYE: u8 = 10;
/// How far an eye is turned away from the nose, and how large it is.
const ASKEW: f32 = 0.66;
const R: f32 = 6.0;

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}
fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// From the world (x right, y up, z towards you) to what the eye above sees.
fn seen(p: V) -> V {
    let (s, c) = ABOVE.sin_cos();
    V(p.0, p.1 * c - p.2 * s, p.1 * s + p.2 * c)
}

/// A frame of three directions: forward, up, and the cat's right.
#[derive(Clone, Copy)]
struct Frame([V; 3]);
impl Frame {
    /// `way` 0 looks right, a quarter turn looks at you. `dip` lowers the front, `roll` leans to its right.
    fn new(way: f32, dip: f32, roll: f32) -> Frame {
        let ((s, c), (ds, dc), (rs, rc)) = (way.sin_cos(), dip.sin_cos(), roll.sin_cos());
        let f = V(c * dc, -ds, s * dc);
        let (u, r) = (V(c * ds, dc, s * ds), V(-s, 0.0, c));
        Frame([f, u * rc + r * rs, r * rc - u * rs].map(seen))
    }
    fn at(&self, x: f32, y: f32, z: f32) -> V {
        self.0[0] * x + self.0[1] * y + self.0[2] * z
    }
    fn inner(&self, p: V) -> V {
        V(p.dot(self.0[0]), p.dot(self.0[1]), p.dot(self.0[2]))
    }
}

struct Body<'a> {
    l: &'a Look<'a>,
    bones: Vec<Bone>,
    /// The way the trunk looks, and the head.
    trunk: Frame,
    /// Along the back, away from it, and to the side, however the cat lies or sits.
    spine: Frame,
    skull: Frame,
    head: V,
    /// Half the size of the head: forward, up, sideways.
    size: [f32; 3],
    /// Units in one dot, for soft lines.
    dot: f32,
    /// How much of the small things can be seen at this size: nose, toes, pads.
    detail: f32,
    /// Paws whose pads show: their middle, and the way they look, across and up.
    palms: Vec<(V, [V; 3])>,
}

fn build<'a>(l: &'a Look<'a>, scale: f32) -> Body<'a> {
    let (p, b) = (&l.pose, l.breed);
    // Which side faces you; the two sides swap their parts while it turns.
    let near = (1.0 + l.face) / 2.0;
    let spin = l.spin + p.spin * l.face;
    let way = PI / 2.0 - l.face * (PI / 2.0 - ASIDE - p.front) + spin;
    let trunk = Frame::new(way, 0.0, 0.0);
    let skull_way = PI / 2.0 - l.face * (0.14 + p.turn * 0.86) * (1.0 - p.front * 0.4) + spin;
    let roll = p.roll * l.face;
    let skull = Frame::new(skull_way, p.nod * 0.42 + p.rot * 0.6, p.head_a * l.face + roll);

    // From the pose, which looks at the cat from the side, into the room.
    let (rs, rc) = p.rot.sin_cos();
    let (os, oc) = roll.sin_cos();
    let place = |x: f32, down: f32, z: f32| {
        // It rolls around its spine, and lies on what is then below.
        let (y, z) = (-down + p.hip_y, z);
        let lies = (-p.hip_y - p.hip_r) * (1.0 - oc).min(1.0);
        let (y, z) = (y * oc - z * os - p.hip_y - lies, z * oc + y * os);
        let (x, y) = (x * rc + (y - 30.0) * rs, 30.0 + (y - 30.0) * rc - x * rs);
        trunk.at(x * p.wide, y * p.high, z * p.wide)
    };

    // Shorter legs lower everything that stands on them.
    let standing = ((-p.hip_y - p.hip_r) / 13.0).clamp(0.0, 1.0);
    let hip_y = p.hip_y + (1.0 - b.legs) * 11.0 * standing;
    let upright = ((-p.chest_y - p.chest_r) / 15.0).clamp(0.0, 1.0);
    let drop = (1.0 - b.legs) * 12.0 * upright;
    let chest_y = p.chest_y + drop;
    let head_y = p.head_y + drop;
    let wool = if b.fluff > 1.0 { 1.5 } else { 0.0 };
    let (hr, cr) = (p.hip_r * b.body + wool, p.chest_r * b.body + wool);
    let head = place(p.head_x, head_y, 0.0);
    let size = [14.2 * (0.6 + b.cheeks * 0.4), 14.4, 16.4 * b.cheeks];

    let mut bones = vec![
        Bone::new(0, TRUNK, place(p.hip_x, hip_y, 0.0), hr, place(p.chest_x, chest_y, 0.0), cr, 6.0),
        Bone::new(0, NECK, place(p.chest_x * 0.9 + p.head_x * 0.1, chest_y - 2.0, 0.0), cr * 0.86, head + skull.at(-3.0, -5.0, 0.0), 11.0 * b.body.min(1.08) + wool, 7.0),
        // The chest comes forward a little.
        Bone::new(0, NECK, place(p.chest_x + 3.6, chest_y + 1.0, 0.0), cr * 0.80, place(p.chest_x + 3.0, chest_y - 4.0, 0.0), cr * 0.74, 6.0),
        Bone::egg(HEAD, head, Egg { axes: skull.0, radii: size }, 7.0),
    ];
    if p.arch > 0.5 {
        let mid = place((p.hip_x + p.chest_x) / 2.0, (hip_y + chest_y) / 2.0 - p.arch, 0.0);
        bones.push(Bone::new(0, TRUNK, mid, 9.5 * b.body, mid, 9.5 * b.body, 9.0));
    }
    let hip = bones[0].a;
    let spine = {
        let along = (place(p.chest_x, chest_y, 0.0) - hip).unit();
        let side = (place(p.hip_x, hip_y, 1.0) - hip).unit();
        let up = V(side.1 * along.2 - side.2 * along.1, side.2 * along.0 - side.0 * along.2, side.0 * along.1 - side.1 * along.0);
        Frame([along, up, side])
    };
    // The same cat at every size it has on the screen, small or large. Only far below that do small things blur.
    let detail = step(0.12, 0.3, scale);
    if detail > 0.0 {
        // The muzzle: two pads, a chin, the nose, and the bridge that leads up between the eyes.
        for (x, y, z, r, soft) in [(0.84, -6.9, 2.8, 4.1, 2.6), (0.84, -6.9, -2.8, 4.1, 2.6), (0.76, -10.0, 0.0, 3.1, 2.6), (0.99, -3.9, 0.0, 1.9, 2.2)] {
            let at = head + skull.at(size[0] * x, y, z);
            bones.push(Bone::new(0, HEAD, at, r, at, r, soft));
        }
        bones.push(Bone::new(0, HEAD, head + skull.at(size[0] * 0.70, 4.0, 0.0), 3.6, head + skull.at(size[0] * 0.90, -3.0, 0.0), 2.4, 4.0));
        // Eyes are round, too: a lens on each side.
        for s in [-1.0f32, 1.0] {
            let (sa, ca) = (s * ASKEW).sin_cos();
            let far = 1.0 / hyp(ca / size[0], sa / size[2]);
            let axes = [skull.at(ca, 0.0, sa), skull.at(0.0, 1.0, 0.0), skull.at(-sa, 0.0, ca)];
            bones.push(Bone::egg(EYE, head + skull.at(ca * (far - 1.0), -0.9, sa * (far - 1.0)), Egg { axes, radii: [2.0, R + 0.5, R + 0.1] }, 1.4).sleek());
        }
    }
    // Cheeks, fuller on some.
    let full = 6.2 + ((b.cheeks - 1.0) * 5.0).max(0.0) + if b.fluff > 1.0 { 1.2 } else { 0.0 };
    for s in [-1.0, 1.0] {
        let at = head + skull.at(3.4, -6.2, s * 9.2 * b.cheeks);
        bones.push(Bone::new(0, HEAD, at, full, at, full, 6.0));
    }
    for (s, lean) in [(-1.0, p.ear_l), (1.0, p.ear_r)] {
        let at = |x: f32, y: f32, z: f32| head + skull.at(x, y, z * s);
        let w = size[2];
        match b.ears {
            // Bent over in the middle, its tip on the forehead.
            Ears::Folded => {
                bones.push(Bone::new(0, EAR, at(-2.0, 9.0, w * 0.60), 5.6, at(1.5, 13.6, w * 0.70), 4.0, 2.5));
                bones.push(Bone::new(0, EAR, at(1.5, 13.6, w * 0.70), 3.8, at(10.0, 9.4, w * 0.66), 1.5, 1.6));
            }
            e => {
                let (tall, wide, thick) = if e == Ears::Large { (22.0, 0.68, 8.3) } else { (18.5, 0.60, 8.2) };
                let (root, out) = (at(-1.0, 7.5, w * wide * if e == Ears::Large { 0.78 } else { 0.86 }), (0.14 + lean * 0.9).sin() * tall);
                let tip = at(-1.5 - lean * 7.0, 8.5 + tall * (0.14 + lean * 0.9).cos(), w * wide + out);
                // It looks ahead and a little aside, and with a bent ear further aside.
                let (sa, ca) = (0.34 + lean.max(0.0) * 0.8).sin_cos();
                let (way, front) = ((tip - root).unit(), skull.at(ca, 0.12, sa * s));
                let front = (front - way * front.dot(way)).unit();
                bones.push(Bone::new(0, EAR, root, thick, tip, 1.2, 4.0).shell(Shell { front, flat: 2.0 }).sleek());
                if e == Ears::Tufted {
                    bones.push(Bone::new(0, TUFT, tip, 0.9, tip + skull.at(-1.0, 5.0, s * 1.4), 0.3, 0.8).sleek());
                }
            }
        }
    }

    let mut palms = vec![];
    let k = p.legs;
    let girth = 0.6 + b.body * 0.4;
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        // This side does what the pose says of the near or of the far side.
        let w = if s > 0.0 { near } else { 1.0 - near };
        let of = |n: f32, f: f32| f + (n - f) * w;
        for (part, from, ra, x, y, wide) in [
            (FRONT, (p.chest_x + 1.0, chest_y + 4.0, 5.8 * b.body), 7.3, of(p.fn_x, p.ff_x), of(p.fn_y, p.ff_y), p.spread),
            (BACK, (p.hip_x - 0.5, hip_y + 3.0, (6.4 + (p.hip_r - 14.0).max(0.0) * 1.5) * b.body), 9.0, of(p.bn_x, p.bf_x), of(p.bn_y, p.bf_y), p.hind),
        ] {
            let r = 4.9 * girth;
            let mut foot = (x, y - r + 0.3, wide * girth);
            if y < -8.0 {
                // Lifted paws of short legs stay close to the body.
                let short = 0.55 + b.legs * 0.45;
                foot = (from.0 + (foot.0 - from.0) * short, from.1 + (foot.1 - from.1) * short, foot.2);
            }
            // Only a lifted paw reaches out to the side.
            foot.2 = if y < -20.0 { foot.2 } else { foot.2.min(if part == FRONT && p.spread > 20.0 { 5.5 } else { 14.0 } * girth) };
            let hide = |v: f32, home: f32| home + (v - home) * k;
            let foot = (hide(foot.0, from.0), hide(foot.1, from.1), hide(foot.2, from.2));
            let knee = place(from.0, from.1, from.2 * s);
            let ankle = place(foot.0, foot.1, foot.2 * s);
            let droop = if y > -14.0 { (-y * 0.34).min(2.4) } else { 0.0 } * k;
            let toe = place(foot.0 + if part == FRONT { 2.8 } else { 3.6 } * k, foot.1 + 0.2 * k + droop, foot.2 * s);
            let limb = 1 + i as u8 * 2 + (part == BACK) as u8;
            // Elbows and heels point backwards, on a leg that has room for them.
            let long = hyp(foot.0 - from.0, foot.1 - from.1);
            let (bent, back, thick) = if part == FRONT { (0.52, 1.0, 5.0) } else { (0.60, 3.0, 5.3) };
            // A leg that is drawn up bends, and its paw hangs down.
            let tucked = if y < -0.3 && y > -14.0 { (19.5 - long).clamp(0.0, 9.0) * 0.45 } else { 0.0 };
            let back = (back + tucked) * step(8.0, 18.0, long) * k;
            let mid = |a: f32, b: f32| a + (b - a) * bent;
            let joint = place(mid(from.0, foot.0) - back, mid(from.1, foot.1), mid(from.2, foot.2) * s);
            bones.push(Bone::new(limb, part, knee, ra * b.body * (0.5 + 0.5 * k), joint, thick * girth, 1.0).span(0.0, bent));
            bones.push(Bone::new(limb, part, joint, thick * girth, ankle, r * 0.86, 1.6).span(bent, 1.0));
            bones.push(Bone::new(limb, if part == FRONT { PAW } else { FOOT }, ankle, r * 0.95, toe, r * 0.96, 2.0));
            if detail > 0.0 && k > 0.5 {
                // Three round toes: in front of a paw that stands, on top of one that is held up.
                let up = y < -20.0;
                for (z, more) in [(-2.9, 0.0), (0.0, 0.9), (2.9, 0.0)] {
                    let (dx, dy) = if up { (2.4, -2.5 - more) } else { (if part == FRONT { 5.2 } else { 6.0 } + more, 1.5) };
                    let at = place(foot.0 + dx * girth, foot.1 + dy * girth + droop * 1.4, foot.2 * s + z * girth);
                    bones.push(Bone::new(limb, if part == FRONT { PAW } else { FOOT }, at, 2.45 * girth, at, 2.45 * girth, 0.7));
                }
                let [forward, up, right] = trunk.0;
                if y < -20.0 {
                    palms.push(((ankle + toe) * 0.5, [forward, right, up]));
                } else if p.roll.cos() < 0.07 {
                    // On its back they point at the ceiling, and a little at you.
                    palms.push(((ankle + toe) * 0.5, [(up * 0.5 + V(0.0, 0.0, 0.9)).unit(), V(1.0, 0.0, 0.0), V(0.0, 1.0, 0.0)]));
                }
            }
        }
    }

    // The tail: along its angles, or round the body and in front of it.
    let n = 11;
    let long = p.tail_l * if b.tail > 1.6 { 0.92 } else { 1.0 };
    let thick = |s: f32| match b.tail {
        x if x > 1.6 => 2.6 + x * 1.9 * (s * PI * 0.86).sin().max(0.0).powf(0.8),
        // Wide where it grows out of the back, round at its end.
        x => (3.6 - s * 1.5 + (1.0 - s * 7.0).max(0.0) * 1.6) * x.powf(0.8),
    };
    let mut at = (p.hip_x - hr * 0.66, (hip_y - hr * 0.3 + p.tail_at - 3.5).min(-3.5), 0.0);
    let mut last: Option<(V, f32)> = None;
    if p.tail_l > 4.0 {
        for i in 0..=n {
            let s = i as f32 / n as f32;
            let r = thick(s);
            let turn = PI * (1.0 - s * 0.95);
            let ring = ((p.hip_x + p.chest_x) / 2.0 + turn.cos() * (hr + 9.0), -r, turn.sin() * (hr + 3.5) * l.face);
            let f = p.tail_front;
            let q = (at.0 + (ring.0 - at.0) * f, at.1 + (ring.1 - at.1) * f, at.2 + (ring.2 - at.2) * f);
            let q = place(q.0, q.1, q.2);
            if let Some((was, wr)) = last {
                bones.push(Bone::new(5, TAIL, was, wr, q, r, 0.12));
            }
            last = Some((q, r));
            let wave = (l.t * 2.6 - s * 2.4).sin() * p.wag;
            let a = p.tail_a + p.bend * s + p.curl * s * s + wave * s * 0.6;
            let d = long / n as f32;
            at = (at.0 + a.cos() * d, at.1 + a.sin() * d, at.2 + wave * d * s * 1.3);
            // A tail lies on the floor, not in it, and there it curls round.
            if !l.behind && at.1 > -r {
                at.2 += (at.1 + r).min(d * 0.8) * 0.8 * l.face;
                at.1 = -r;
            }
        }
    }
    Body { l, bones, trunk, spine, skull, head, size, dot: 1.0 / scale, detail, palms }
}

/// Bands across something, `u` along it: 1 on a stripe.
fn bands(u: f32, wide: f32) -> f32 {
    let d = (u - u.floor() - 0.5).abs();
    // One that has run out leaves no thin line behind.
    (1.0 - step(wide * 0.5 - 0.09, wide * 0.5 + 0.09, d)) * step(0.05, 0.16, wide)
}
/// Rosettes: rings around points strewn over the surface.
fn rosettes(p: V) -> f32 {
    let warp = noise(p * 0.21) * 2.6;
    let q = V(p.0 + warp, p.1 - warp, p.2);
    let cell = 6.4;
    let g = V((q.0 / cell).round(), (q.1 / cell).round(), (q.2 / cell).round());
    let mut near = f32::MAX;
    for (i, j) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 0), (0, 1), (1, -1), (1, 0), (1, 1)] {
        let c = V(g.0 + i as f32, g.1 + j as f32, 0.0);
        let shift = V(noise(c * 7.3) - 0.5, noise(c * 5.1 + V(9.0, 3.0, 1.0)) - 0.5, 0.0) * 0.9;
        let m = (c + shift) * cell;
        near = near.min(hyp(q.0 - m.0, q.1 - m.1));
    }
    step(0.7, 1.3, near) * (1.0 - step(2.0, 2.7, near)) + (1.0 - step(0.3, 0.9, near)) * 0.35
}

impl Skin for Body<'_> {
    fn colour(&self, bone: &Bone, p: V) -> Rgb {
        let b = self.l.breed;
        let (base, mark, light) = (rgb(b.base), rgb(b.mark), rgb(b.light));
        let own = bone.part_way(p);
        let r = (bone.ra + (bone.rb - bone.ra) * own).max(0.5);
        // How far down the whole leg.
        let h = bone.span.0 + (bone.span.1 - bone.span.0) * own;
        // Along the back, past its ends as well, and around it from the spine.
        let x = self.spine.inner(p - self.bones[0].a).0;
        let out = self.spine.inner(p - self.bones[0].axis(p));
        let round = out.2.atan2(out.1);
        // Around its ends everything would run together in one point.
        let flank = 1.0 - step(0.55, 0.85, out.0.abs() / out.len().max(0.1));
        let high = round.cos();
        // Around the bone: up and sideways, -1 to 1. On the head: from its middle.
        let q = self.trunk.inner(p - bone.axis(p)) * (1.0 / r);
        let f = self.skull.inner(p - self.head);
        let face = V(f.0 / self.size[0], f.1 / self.size[1], f.2 / self.size[2]);
        let along = h * 26.0;
        // A paw is the end of its leg.
        let (part, h) = match bone.part {
            PAW => (FRONT, 1.0),
            FOOT => (BACK, 1.0),
            EYE => (HEAD, h),
            p => (p, h),
        };
        // A short coat still has a grain.
        let grain = (noise(p * 1.1) - 0.5) * 0.05;
        let muzzle = step(0.1, 0.55, face.0) * (1.0 - step(-0.42, -0.12, face.1 + face.2.abs() * 0.18));
        let bib = step(0.25, 0.7, q.0) * (1.0 - step(-0.1, 0.5, q.1));
        let c = match b.coat {
            Coat::Plain => base,
            Coat::Tabby => {
                let pale = match part {
                    HEAD => muzzle,
                    NECK => bib,
                    TRUNK => (1.0 - step(-0.95, -0.6, high)) * 0.8,
                    FRONT | BACK => step(0.86, 0.97, h) * 0.9,
                    _ => 0.0,
                };
                let stripe = match part {
                    // Rings that run out on the flanks, and a line down the back.
                    TRUNK => {
                        let ring = bands(x * 0.15 + high * 0.25 + noise(V(x * 0.12, round.abs() * 1.6, 3.0)) * 0.55, 0.44 * step(-0.55, 0.45, high));
                        ring.max((1.0 - step(0.10, 0.18, round.abs())) * step(-6.0, 0.0, x))
                    }
                    // Three strokes on the forehead and two on each cheek.
                    HEAD => {
                        let brow = step(0.30, 0.42, face.1) * (1.0 - step(0.92, 1.0, face.1)) * step(-0.95, -0.7, face.0);
                        let strokes = 1.0 - step(0.055, 0.1, [0.0, 0.27, -0.27].iter().fold(f32::MAX, |m, z| m.min((face.2 - z * (0.7 + face.1 * 0.6)).abs())));
                        let side = step(0.72, 0.84, face.2.abs()) * bands(face.1 * 2.6 + face.0 * 0.6 + 0.3, 0.36) * (1.0 - step(0.2, 0.35, face.1));
                        (brow * strokes).max(side)
                    }
                    NECK => 0.0,
                    FRONT | BACK => bands(along * 0.17 + 0.2, 0.42) * step(0.35, 0.5, h) * (1.0 - step(0.80, 0.86, h)) * step(-0.75, -0.2, q.2 * self.side(bone) + 0.4),
                    TAIL => bands(self.tail_way(bone, h) * 6.0, 0.46),
                    _ => 0.0,
                };
                blend(blend(base, light, pale), mark, stripe * (1.0 - pale * 0.8))
            }
            Coat::Spots => {
                let pale = match part {
                    HEAD => muzzle,
                    NECK | TRUNK => (step(0.45, 0.85, q.0) * (1.0 - step(0.0, 0.6, q.1))).max((1.0 - step(-0.95, -0.55, high)) * 0.9),
                    _ => 0.0,
                };
                let spot = match part {
                    TRUNK => rosettes(V(x, round * r, 0.0)) * step(-0.8, -0.4, high) * flank,
                    HEAD => {
                        let brow = step(0.32, 0.45, face.1) * step(-0.3, 0.1, face.0);
                        brow * (1.0 - step(0.05, 0.1, [0.0, 0.3, -0.3].iter().fold(f32::MAX, |m, z| m.min((face.2 - z).abs()))))
                    }
                    FRONT | BACK => step(0.35, 0.5, h) * step(0.62, 0.72, noise(p * 0.45)),
                    TAIL => bands(self.tail_way(bone, h) * 6.0, 0.5),
                    EAR => step(0.55, 0.8, h),
                    _ => 0.0,
                };
                blend(blend(base, light, pale), mark, spot)
            }
            Coat::Calico => {
                // White, with ginger and black put on.
                let (ginger, black) = match part {
                    // The patches do not care which part they lie on: back, flank, or the top of a leg.
                    TRUNK | NECK | FRONT | BACK if part != FRONT && part != BACK || h < 0.62 => {
                        let wave = (noise(p * 0.17) - 0.5) * 0.7;
                        let patch = |at: f32, turn: f32, long: f32, wide: f32| {
                            let d = hyp((x - at) / long, (round - turn) / wide) + wave;
                            1.0 - step(0.94, 1.02, d)
                        };
                        let ginger = patch(-9.0, 0.25, 12.0, 1.15).max(patch(25.0, 1.35, 9.0, 0.85)).max(patch(20.0, -1.0, 8.0, 0.7));
                        (ginger, patch(9.0, 0.75, 9.5, 0.95).max(patch(4.0, -1.3, 11.0, 0.8)))
                    }
                    HEAD => {
                        let top = step(-0.08, 0.02, face.1 + face.0 * -0.15 + (face.2.abs() - 0.5) * 0.35);
                        let split = step(0.12, 0.2, face.2.abs());
                        (top * split * (face.2 > 0.0) as u8 as f32, top * split * (face.2 <= 0.0) as u8 as f32)
                    }
                    EAR => {
                        let s = self.side(bone) > 0.0;
                        (s as u8 as f32, !s as u8 as f32)
                    }
                    TAIL => (0.0, 1.0),
                    _ => (0.0, 0.0),
                };
                blend(blend(base, mark, ginger), light, black)
            }
            Coat::Tuxedo => {
                let white = match part {
                    HEAD => {
                        let blaze = 1.0 - step(0.05, 0.13, face.2.abs() - (0.35 - face.1).max(0.0) * 0.32);
                        (step(0.2, 0.45, face.0) * blaze * (1.0 - step(0.3, 0.5, face.1))).max(muzzle)
                    }
                    NECK | TRUNK => step(0.30, 0.45, q.0 - q.1 * 0.25) * step(0.2, 0.6, if part == TRUNK { h } else { 1.0 }),
                    FRONT => step(0.62, 0.7, h),
                    BACK => step(0.8, 0.86, h),
                    TAIL => step(0.88, 0.9, self.tail_way(bone, h)),
                    _ => 0.0,
                };
                blend(base, light, white)
            }
            Coat::Points => {
                let dark = match part {
                    HEAD => step(0.25, 0.75, face.0) * (1.0 - step(0.35, 0.95, V(0.0, face.1 + 0.18, face.2 * 0.95).len())),
                    EAR | TAIL => 1.0,
                    FRONT | BACK => step(0.35, 0.9, h),
                    _ => 0.0,
                };
                blend(base, mark, dark)
            }
            Coat::Bare => {
                let fold = match part {
                    HEAD => step(0.35, 0.5, face.1) * step(0.0, 0.3, face.0) * bands(face.1 * 5.0 + face.2 * face.2, 0.16),
                    NECK => bands(h * 1.4, 0.13) * step(0.0, 0.3, -q.0),
                    TRUNK => bands(x * 0.22 + high * 0.2, 0.13) * step(0.0, 0.5, high) * flank,
                    _ => 0.0,
                };
                blend(base, mark, fold * 0.7)
            }
        };
        let c = if part == EAR && b.ears != Ears::Folded {
            // The hollow is bare skin, darker down at its root.
            let inner = bone.hollow(p).map_or(0.0, |d| 1.0 - step(0.45, 0.95, d)) * (1.0 - step(0.80, 0.92, h));
            blend(c, rgb(b.ear).map(|v| v * (0.80 + 0.26 * step(0.1, 0.7, h))), inner)
        } else if part == TUFT {
            mark
        } else {
            c
        };
        let mut c = c.map(|v| (v * (1.0 + grain * 1.6) + grain * 0.12).clamp(0.0, 1.0));
        if self.detail > 0.0 && matches!(bone.part, PAW | FOOT) {
            c = self.pads(p, c);
        }
        c
    }

    fn face(&self, p: V, under: Rgb) -> (Rgb, f32) {
        let q = self.skull.inner(p - self.head);
        // Only on the head itself, not on a paw in front of it.
        if q.0 < 1.0 || q.1 > 12.0 || self.bones.iter().filter(|b| matches!(b.part, HEAD | EYE)).all(|b| b.far(p) > 1.9) {
            return (under, 0.0);
        }
        let (o, b) = (&self.l.pose, self.l.breed);
        let soft = (self.dot * 0.75).max(0.12);
        let on = |d: f32| (0.5 - d / (soft * 2.0)).clamp(0.0, 1.0);
        let dark = b.base == 0x17161a || b.coat == Coat::Tuxedo;
        let (iris, black) = (rgb(b.eye), [0.055, 0.05, 0.065]);
        let line = if dark {
            blend(iris, [0.92, 0.88, 0.78], 0.45)
        } else if b.coat == Coat::Points {
            [0.93, 0.87, 0.78]
        } else {
            [0.2, 0.13, 0.12]
        };
        let (mut c, mut glow) = (under, 0.0f32);
        let mut put = |to: Rgb, a: f32, shine: f32| {
            c = blend(c, to, a);
            glow = glow + (shine - glow) * a;
        };
        // An eye is a disc on the side of the head: its own middle, across and up.
        for s in [-1.0f32, 1.0] {
            let (sa, ca) = (s * ASKEW).sin_cos();
            if q.0 * ca + q.2 * sa < 0.0 {
                continue;
            }
            let across = q.2 * ca - q.0 * sa;
            let up = q.1 + 0.9;
            if across.abs() > R * 1.5 || up.abs() > R * 1.6 {
                continue;
            }
            if o.eye < 0.2 {
                // Shut: hanging lashes asleep, a raised bow when delighted.
                let bow = 0.13 * (o.glad * 2.4 - 1.0).clamp(-1.0, 1.0);
                let d = (up + 0.6 - bow * 10.0 + bow * across * across).abs();
                put(line, on(d - 0.95) * on(across.abs() - 4.9), 0.9);
                continue;
            }
            let (x, y) = (across / 0.93, up);
            let r = hyp(x, y);
            // Under a heavy lid.
            let edge = R * (2.6 * o.eye - 1.2) - x * x * 0.10;
            let lid = on(y - edge);
            if o.dizzy > 0.5 {
                let turn = (r / 2.6 - y.atan2(x) / TAU - self.l.t * 1.6).rem_euclid(1.0);
                put(black, on(r - R), 0.6);
                put(iris, on(r - R) * on((turn - 0.5).abs() * 2.6 - 0.62), 1.0);
                continue;
            }
            let hole = R * (0.52 + 0.30 * o.pupil);
            if !dark {
                put(blend(under, [0.12, 0.08, 0.08], 0.55), on(r - R - 0.55) * lid, 0.3);
            }
            // Darker towards its rim and at the top, where the lid throws a shadow.
            let deep = 0.34 * step(R * 0.72, R, r) + 0.14 * (y / R).max(0.0) - 0.12 * (-y / R).max(0.0);
            put(iris.map(|v| (v * (1.0 - deep * self.detail)).min(1.0)), on(r - R) * lid, 1.0);
            put(black, on(r - hole) * on(y - edge + 1.0), 0.7);
            // The edge of the lid, heavier at the top.
            if !dark {
                put(line, on((r - R - 0.1).abs() - 0.32) * step(0.0, 5.0, y) * lid * 0.7, 0.2);
            }
            if o.eye < 0.95 {
                put(line, on((y - edge).abs() - 0.45) * on(r - R - 0.2), 0.5);
            }
            // The lamp in it.
            put([1.0; 3], on(hyp(x + 1.5, y - 1.9) - 1.05) * step(0.4, 0.8, o.eye), 1.0);
            put([1.0; 3], on(hyp(x - 1.7, y + 2.0) - 0.5) * step(0.4, 0.8, o.eye) * self.detail * 0.6, 1.0);
        }
        if self.detail > 0.0 && q.0 > self.size[0] * 0.55 {
            let (x, y) = (q.2.abs(), q.1);
            let nose = rgb(match b.coat {
                _ if dark => 0x8d6069,
                Coat::Points => 0x9a7265,
                Coat::Plain if b.base < 0xa00000 => 0xa87a84,
                Coat::Spots | Coat::Tabby => 0xd8786c,
                _ => 0xe88f94,
            });
            let crease = if dark {
                [0.42, 0.39, 0.43]
            } else if b.coat == Coat::Points {
                [0.62, 0.48, 0.41]
            } else {
                blend(under, [0.24, 0.13, 0.12], 0.72)
            };
            if o.mouth <= 0.04 {
                // From the nose down, and up again on both sides.
                let stem = (x - 0.05).max((y + 6.0).abs() - 1.0);
                let smile = (hyp(x - 1.75, y + 6.6) - 1.75).abs().max(y + 6.6);
                put(crease, on(stem.min(smile) - 0.24) * self.detail * 0.85, 0.2);
            }
            // A small triangle with round corners.
            let y = y + 3.6;
            let tip = (y - 1.0).max(x * 0.72 - (y + 1.75) * 0.70);
            put(nose, on(tip - 0.25) * self.detail, 0.15);
            put([1.0; 3], on(hyp(q.2 + 0.7, y - 0.6) - 0.28) * self.detail * 0.55, 0.6);
        }
        if o.mouth > 0.04 {
            let (x, y) = (q.2, q.1 + 7.6);
            let m = o.mouth.min(1.0);
            let d = (hyp(x / 3.7, y / (1.2 + 3.4 * m)) - 1.0) * 2.6;
            put([0.47, 0.10, 0.16], on(d), 0.7);
            put([0.96, 0.52, 0.56], on(d + 0.5) * on(hyp(x / 2.8, (y + 2.6 * m) / (2.2 * m).max(0.4)) * 2.0 - 2.0), 0.7);
        }
        (c, glow)
    }
}
impl Body<'_> {
    /// The pads below a paw that is held up.
    fn pads(&self, p: V, under: Rgb) -> Rgb {
        let soft = (self.dot * 0.8).max(0.15);
        let on = |d: f32| (0.5 - d / (soft * 2.0)).clamp(0.0, 1.0);
        if let Some((at, [out, right, up])) = self.palms.iter().find(|m| (p - m.0).len() < 9.0) {
            let d = p - *at;
            let (x, y) = (d.dot(*right), d.dot(*up));
            let mut pad = (hyp(x / 2.3, (y + 1.3) / 1.75) - 1.0) * 1.8;
            for (tx, ty) in [(-2.9, 0.7), (-1.05, 2.4), (1.05, 2.4), (2.9, 0.7)] {
                pad = pad.min(hyp(x - tx, (y - ty) * 0.85) - 0.92);
            }
            let pink = if self.l.breed.base < 0x202020 { [0.62, 0.42, 0.46] } else { [0.93, 0.60, 0.61] };
            return blend(under, pink, on(pad) * step(0.1, 0.4, d.dot(*out) / 4.9) * self.detail);
        }
        under
    }
    /// The side of the cat a bone is on.
    fn side(&self, bone: &Bone) -> f32 {
        let from = if bone.part == EAR { self.head } else { self.bones[0].axis(bone.a) };
        let across = if bone.part == EAR { self.skull } else { self.trunk };
        (bone.a - from).dot(across.0[2]).signum()
    }
    /// How far along the whole tail: its bones are the last ones.
    fn tail_way(&self, bone: &Bone, h: f32) -> f32 {
        let first = self.bones.iter().position(|b| b.part == TAIL).unwrap_or(0);
        let i = self.bones.iter().position(|b| b.part == TAIL && b.a == bone.a).unwrap_or(first);
        ((i - first) as f32 + h) / (self.bones.len() - first) as f32
    }
}

/// Where the top of the head is, for whatever floats above it.
pub fn crown(l: &Look) -> P {
    let way = PI / 2.0 - l.face * (PI / 2.0 - ASIDE - l.pose.front) + l.spin;
    let (s, c) = way.sin_cos();
    let p = seen(V(l.pose.head_x * c, -l.pose.head_y, l.pose.head_x * s));
    (p.0, -p.1 - 28.0)
}

fn picture(l: &Look, scale: f32, at: P) -> Picture {
    let body = build(l, scale);
    let paw = |part: u8| part == PAW;
    let fur = l.breed.fluff * 0.75;
    render(&Scene { bones: &body.bones, scale, at, fur, over_edge: if l.behind { Some(paw) } else { None } }, &body)
}

thread_local! {
    static KEPT: RefCell<HashMap<Vec<u32>, Rc<Picture>>> = RefCell::default();
}
fn kept(l: &Look, scale: f32, at: P) -> Rc<Picture> {
    if !l.keep {
        return Rc::new(picture(l, scale, at));
    }
    // Everything the picture depends on; where it goes only counts within a dot.
    let mut key: Vec<u32> = l.pose.all().iter().map(|v| v.to_bits()).collect();
    key.extend([l.t, l.face, l.spin, scale, at.0.fract(), at.1.fract()].map(f32::to_bits));
    key.extend(l.breed.id.bytes().map(u32::from));
    KEPT.with_borrow_mut(|k| {
        if k.len() > 60 {
            k.clear();
        }
        k.entry(key).or_insert_with(|| Rc::new(picture(l, scale, (at.0.fract(), at.1.fract())))).clone()
    })
}

/// Paint a cat with its paws at the origin.
pub fn paint(pen: &Pen, l: &Look) {
    let p = &l.pose;
    if l.shadow > 0.0 && !l.behind {
        // The lamp is up on the left.
        let wide = 21.0 + (p.hip_x - p.chest_x).abs() * 0.3;
        pen.haze(7.0, -0.5, wide * 1.4, 8.5, Ink(0x000000, 0.30 * l.shadow));
    }
    let (scale, x, y) = pen.place();
    let k = kept(l, scale, (x, y));
    let (dx, dy) = if l.keep { (x.trunc() as i32, y.trunc() as i32) } else { (0, 0) };
    pen.dots(k.x + dx, k.y + dy, k.w, k.h, &k.dots);
}

// What floats around a cat.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bit {
    Z,
    Heart,
    Dust,
    Star,
    /// It sings to itself.
    Note,
    /// Cross with you.
    Huff,
    Drop,
}
/// A small thing in the air: `age` from 0 to 1.
pub fn bit(pen: &Pen, b: Bit, at: P, size: f32, age: f32) {
    let fade = (1.0 - age).min(age * 6.0).clamp(0.0, 1.0);
    match b {
        Bit::Z => {
            let z = [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].map(|p| (at.0 + p.0 * size, at.1 + p.1 * size));
            for (w, c) in [(size * 0.5, Ink(0xffffff, fade)), (size * 0.2, Ink(0x2b2930, fade))] {
                for k in 0..3 {
                    pen.line(&z[k..k + 2], w, c);
                }
            }
        }
        Bit::Heart => {
            let h: Vec<P> = (0..32)
                .map(|i| i as f32 / 32.0 * TAU)
                .map(|a| (a.sin().powi(3), -(13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) / 16.0))
                .map(|p| (at.0 + p.0 * size * 0.6, at.1 + p.1 * size * 0.6))
                .collect();
            pen.fill(&h, Ink(0xf0566d, fade));
        }
        Bit::Dust => pen.oval(at.0, at.1, size * (0.4 + age), size * (0.3 + age * 0.7), Ink(0x9a968f, 0.45 * (1.0 - age))),
        Bit::Star => {
            let s: Vec<P> = (0..10).map(|i| (i as f32 / 10.0 * TAU + age * 5.0, if i % 2 == 0 { 0.6 } else { 0.26 })).map(|(a, r)| (at.0 + a.sin() * size * r, at.1 - a.cos() * size * r)).collect();
            pen.fill(&s, Ink(0xf5c13d, fade));
        }
        Bit::Note => {
            let (x, y) = (at.0 + (age * 7.0).sin() * size * 0.25, at.1);
            for (more, c) in [(size * 0.24, Ink(0xffffff, fade)), (0.0, Ink(0x7a5aa0, fade))] {
                pen.oval(x - size * 0.18, y + size * 0.42, size * 0.26 + more * 0.5, size * 0.2 + more * 0.5, c);
                pen.line(&[(x + size * 0.04, y + size * 0.4), (x + size * 0.04, y - size * 0.5), (x + size * 0.4, y - size * 0.2)], size * 0.14 + more, c);
            }
        }
        Bit::Huff => {
            // Four bent strokes, as in a comic.
            for (w, c) in [(size * 0.36, Ink(0xffffff, fade)), (size * 0.17, Ink(0xe0483e, fade))] {
                for i in 0..4 {
                    let (s, c0) = (i as f32 * TAU / 4.0).sin_cos();
                    let p = [(0.16, 0.6), (0.2, 0.2), (0.6, 0.16)].map(|p| (at.0 + (p.0 * c0 - p.1 * s) * size, at.1 + (p.0 * s + p.1 * c0) * size));
                    pen.line(&p, w, c);
                }
            }
        }
        Bit::Drop => {
            pen.oval(at.0, at.1, size * 0.3, size * 0.36, Ink(0x5fb4e6, fade));
            pen.fill(&[(at.0 - size * 0.27, at.1 - size * 0.12), (at.0, at.1 - size * 0.75), (at.0 + size * 0.27, at.1 - size * 0.12)], Ink(0x5fb4e6, fade));
        }
    }
}

/// A speech bubble whose tail points down to `at`.
pub fn bubble(pen: &Pen, at: P, text: &str, grown: f32) {
    let g = grown.clamp(0.01, 1.2);
    pen.with(Matrix3x2::scale(g, g) * Matrix3x2::translation(at.0, at.1), |pen| {
        let w = 9.0 + text.chars().count() as f32 * 5.0;
        let shape = hull(&[(-w * 0.55, -16.0, 7.5), (w * 0.55, -16.0, 7.5), (0.0, -16.0, 8.6)], 48);
        let tip = [(-3.5, -10.0), (0.0, -1.0), (4.0, -10.0)];
        for (w, c) in [(5.6, 0xffffff), (1.9, 0x1c1b20)] {
            pen.edge(&shape, w, ink(c));
            pen.edge(&tip, w, ink(c));
        }
        pen.fill(&shape, ink(0xffffff));
        pen.fill(&tip, ink(0xffffff));
        pen.text(text, crate::pen::bx(-60.0, -26.0, 120.0, 20.0), "Segoe Print", 9.0, 700, crate::pen::Align::Center, ink(0x1c1b20));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breed::BREEDS;
    use crate::pose::{pose, Act};

    fn look(breed: usize, act: Act, t: f32) -> Look<'static> {
        Look { breed: &BREEDS[breed], pose: pose(act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: act == Act::Peek, keep: false }
    }
    #[test]
    fn every_cat_can_be_seen() {
        for (b, breed) in BREEDS.iter().enumerate() {
            for act in Act::ALL.iter().copied() {
                let p = picture(&look(b, act, 0.4), 0.5, (100.3, 120.8));
                let solid = p.dots.chunks(4).filter(|d| d[3] == 255).count();
                // Neither nothing nor a blot.
                assert!((180..6000).contains(&solid), "{} {act:?}: {solid}", breed.id);
                assert!(p.dots.chunks(4).all(|d| d[..3].iter().all(|c| *c <= d[3])), "{} {act:?}", breed.id);
            }
        }
    }
    /// `cargo test --profile fast -- --ignored --nocapture how_long`
    #[test]
    #[ignore = "a measurement"]
    fn how_long() {
        for (name, scale) in [("taskbar", 0.5), ("large", 0.85), ("stage", 2.56)] {
            for b in [0, 1, 8] {
                let start = std::time::Instant::now();
                for i in 0..40 {
                    std::hint::black_box(picture(&look(b, Act::Walk, i as f32 * 0.1), scale, (300.0, 400.0)));
                }
                println!("{name} {}: {:.2} ms", BREEDS[b].id, start.elapsed().as_secs_f32() * 25.0);
            }
        }
    }
}
