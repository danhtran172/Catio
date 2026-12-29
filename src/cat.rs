//! The cat itself: a soft solid built around the skeleton of a pose, seen from a little above. It turns like a thing, not like a drawing: through facing you, from one side to the other.
use crate::breed::{Coat, Ears, Fur};
use crate::pen::{hull, ink, Ink, Pen, P};
use crate::pose::Pose;
use crate::solid::{blend, hyp, noise, render, Bone, Egg, Picture, Rgb, Scene, Shell, Skin, LOOSE, V};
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
    pub breed: &'a Fur,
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
/// What is not the cat itself: see `Pose::drool`, `loll` and `wheel`.
const DROOL: u8 = 11;
const TONGUE: u8 = 12;
const WHEEL: u8 = 13;
/// So many strokes has the wheel, and it moves on so often in a second.
const STROKES: usize = 8;
const TICKS: f32 = 10.0;
/// How far an eye is turned away from the nose, and how large it is.
const ASKEW: f32 = 0.66;
const R: f32 = 6.0;
const WATER: Rgb = [0.62, 0.86, 0.98];
const SPIT: Rgb = [0.36, 0.62, 0.98];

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
    /// Paws whose pads show: their middle, the way they look, across and up, how much of them shows, and how loose the toes are.
    palms: Vec<(V, [V; 3], f32, f32)>,
}

fn build<'a>(l: &'a Look<'a>, scale: f32) -> Body<'a> {
    let (p, b) = (&l.pose, l.breed);
    // Which side faces you; the two sides swap their parts while it turns.
    let near = (1.0 + l.face) / 2.0;
    let spin = l.spin + p.spin * l.face;
    let way = PI / 2.0 - l.face * (PI / 2.0 - ASIDE - p.front) + spin;
    let trunk = Frame::new(way, 0.0, 0.0);
    let skull_way = PI / 2.0 - l.face * (0.14 + p.turn * 0.86) * (1.0 - p.front * 0.4) + spin + l.face * p.coil * p.head_x;
    let roll = p.roll * l.face;
    let skull = Frame::new(skull_way, p.nod * 0.42 + p.rot * 0.6 + p.flip, p.head_a * l.face + roll);

    // From the pose, which looks at the cat from the side, into the room.
    let (rs, rc) = (p.rot + p.flip).sin_cos();
    let (os, oc) = roll.sin_cos();
    let place = |x: f32, down: f32, z: f32| {
        // It rolls around its spine, and lies on what is then below.
        let (y, z) = (-down + p.hip_y, z);
        let lies = (-p.hip_y - p.hip_r) * (1.0 - oc).min(1.0);
        let (y, z) = (y * oc - z * os - p.hip_y - lies, z * oc + y * os);
        let (x, y) = (x * rc + (y - 30.0) * rs, 30.0 + (y - 30.0) * rc - x * rs);
        let (x, mut z) = (x * p.wide, z * p.wide);
        let mut x = x;
        if p.coil.abs() > 1e-4 {
            // All of it lies on an arc, whose middle is beside the cat.
            let (r, (s, c)) = (1.0 / p.coil, (x * p.coil).sin_cos());
            let out = r - z * l.face;
            (x, z) = (out * s, (r - out * c) * l.face);
        }
        trunk.at(x, y * p.high + p.air, z + p.ring * l.face)
    };

    // Shorter legs lower everything that stands on them.
    let standing = ((-p.hip_y - p.hip_r) / 13.0).clamp(0.0, 1.0);
    let hip_y = p.hip_y + (1.0 - b.legs) * 11.0 * standing;
    let upright = ((-p.chest_y - p.chest_r) / 15.0).clamp(0.0, 1.0);
    let drop = (1.0 - b.legs) * 12.0 * upright;
    let chest_y = p.chest_y + drop;
    let head_y = p.head_y + drop;
    let wool = if b.fluff > 1.0 { 1.5 } else { 0.0 };
    // Standing fur makes all of it larger, the tail most of all.
    let wool = wool + p.puff * (1.1 + b.fluff * 0.5);
    let (hr, cr) = (p.hip_r * b.body + wool, p.chest_r * b.body + wool);
    // Under a humped back the belly is drawn in.
    let slim = 1.0 - 0.22 * (p.arch / 16.0).clamp(0.0, 1.0);
    let head = place(p.head_x, head_y, p.head_z * b.body * (l.face * 2.0).clamp(-1.0, 1.0));
    let size = [14.2 * (0.6 + b.cheeks * 0.4), 14.4, 16.4 * b.cheeks];

    let mut bones = vec![
        Bone::new(0, TRUNK, place(p.hip_x, hip_y, 0.0), hr * slim, place(p.chest_x, chest_y, 0.0), cr * slim, 6.0),
        Bone::new(0, NECK, place(p.chest_x * 0.9 + p.head_x * 0.1, chest_y - 2.0, 0.0), cr * 0.86, head + skull.at(-3.0, -5.0, 0.0), 11.0 * b.body.min(1.08) + wool, 7.0),
        // The chest comes forward a little.
        Bone::new(0, NECK, place(p.chest_x + 3.6, chest_y + 1.0, 0.0), cr * 0.80, place(p.chest_x + 3.0, chest_y - 4.0, 0.0), cr * 0.74, 6.0),
        Bone::egg(HEAD, head, Egg { axes: skull.0, radii: size }, 7.0),
    ];
    let coiled = (p.coil.abs() / 0.04).min(1.0);
    if coiled > 0.02 && p.arch <= 0.5 {
        // It bends in the waist, too.
        let spot = |s: f32| (place(p.hip_x + (p.chest_x - p.hip_x) * s, hip_y + (chest_y - hip_y) * s, 0.0), (hr + (cr - hr) * s) * (0.78 + 0.18 * coiled));
        let ((a, ra), (b, rb)) = (spot(0.3), spot(0.7));
        bones.push(Bone::new(0, TRUNK, a, ra, b, rb, 7.0));
    }
    if p.arch > 0.5 {
        // One bow from the hips to the shoulders.
        let bow = |s: f32| place(p.hip_x + (p.chest_x - p.hip_x) * s, hip_y + (chest_y - hip_y) * s - p.arch * (1.0 - (2.0 * s - 1.0).powi(2)), 0.0);
        let r = |s: f32| (9.8 + 1.4 * (2.0 * s - 1.0).abs()) * b.body + wool * 0.6;
        for (from, to) in [(0.08, 0.36), (0.36, 0.64), (0.64, 0.92)] {
            bones.push(Bone::new(0, TRUNK, bow(from), r(from), bow(to), r(to), 7.0));
        }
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
        // The jaw drops when it opens its mouth.
        let jaw = p.mouth.min(1.0) * (2.4 + 1.6 * p.gape);
        // The muzzle: two pads, a chin, the nose, and the bridge that leads up between the eyes.
        for (x, y, z, r, soft) in [(0.84, -6.9, 2.8, 4.1, 2.6), (0.84, -6.9, -2.8, 4.1, 2.6), (0.76, -10.0 - jaw, 0.0, 3.1, 2.6), (0.99, -3.9, 0.0, 1.9, 2.2)] {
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
            // Up, and then in a bow towards the back of the head.
            Ears::Curled => {
                let (root, bend) = (at(0.0, 7.5, w * 0.50), at(-1.0 - lean * 5.0, 18.6 - lean * 4.0, w * (0.70 + lean * 0.3)));
                let (sa, ca) = 0.40f32.sin_cos();
                let (way, front) = ((bend - root).unit(), skull.at(ca, 0.12, sa * s));
                let front = (front - way * front.dot(way)).unit();
                bones.push(Bone::new(0, EAR, root, 8.6, bend, 3.3, 4.0).shell(Shell { front, flat: 2.0 }).sleek());
                // Thinner and thinner, so that it ends in a point and not in a knob.
                let bow = [(-1.0, 18.8, 0.70, 3.0), (-3.6, 21.4, 0.73, 2.7), (-7.0, 21.8, 0.72, 2.0), (-9.8, 19.8, 0.67, 1.0)];
                for b in bow.windows(2) {
                    let spot = |b: (f32, f32, f32, f32)| at(b.0 - lean * 5.0, b.1 - lean * 4.0, w * (b.2 + lean * 0.3));
                    bones.push(Bone::new(0, EAR, spot(b[0]), b[0].3, spot(b[1]), b[1].3, 1.4).sleek());
                }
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
    // Once it lies on its side or its back no paw carries anything: the toes go loose and the soles show.
    let loose = step(0.06, 0.70, 1.0 - p.roll.cos());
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
            // The toes come out of the fur together with the leg, not after it.
            let grown = step(0.05, 0.45, k);
            if detail > 0.0 && grown > 0.0 {
                // Three round toes: in front of a paw that stands, on top of one that is held up, and round the sole of a loose one.
                let held = step(16.0, 21.0, -y);
                let sole = {
                    // It looks where the leg points, and at you.
                    let points = (place(0.0, 1.0, 0.0) - place(0.0, 0.0, 0.0)).unit();
                    let out = (points * 0.55 + V(0.0, 0.0, 0.9)).unit();
                    let up = V(l.face * if part == FRONT { 0.30 } else { -0.12 }, 1.0, 0.0);
                    let up = (up - out * up.dot(out)).unit();
                    let right = V(up.1 * out.2 - up.2 * out.1, up.2 * out.0 - up.0 * out.2, up.0 * out.1 - up.1 * out.0);
                    [out, right, up]
                };
                let middle = (ankle + toe) * 0.5;
                for (z, more) in [(-2.9, 0.0), (0.0, 0.9), (2.9, 0.0)] {
                    let (ahead, below) = (if part == FRONT { 5.2 } else { 6.0 } + more, 1.5);
                    let (dx, dy) = (ahead + (2.4 - ahead) * held, below + (-2.5 - more - below) * held);
                    let at = place(foot.0 + dx * girth, foot.1 + dy * girth + droop * 1.4, foot.2 * s + z * girth);
                    let lies = middle + (sole[0] * 1.5 + sole[1] * (z * 1.12) + sole[2] * (2.7 + more * 1.5)) * girth;
                    let at = middle + (at + (lies - at) * loose - middle) * grown;
                    let r = 2.45 * girth * (0.5 + 0.5 * grown);
                    bones.push(Bone::new(limb, if part == FRONT { PAW } else { FOOT }, at, r, at, r, 0.7));
                }
                let [forward, up, right] = trunk.0;
                if loose > 0.0 && loose >= held {
                    palms.push((middle, sole, loose * grown, 1.0));
                } else if held > 0.0 {
                    palms.push((middle, [forward, right, up], held * grown, 0.0));
                }
            }
        }
    }

    // The tail: along its angles, or round the body and in front of it.
    let n = 11;
    let long = p.tail_l * b.dock * if b.tail > 1.6 { 0.92 } else { 1.0 };
    let thick = |s: f32| match b.tail {
        // Not much more than a pompom.
        _ if b.dock < 0.6 => 3.4 + 2.6 * (s * PI * 0.8).sin().max(0.0),
        x if x > 1.6 => 2.6 + x * 1.9 * (s * PI * 0.86).sin().max(0.0).powf(0.8),
        // Wide where it grows out of the back, round at its end.
        x => (3.6 - s * 1.5 + (1.0 - s * 7.0).max(0.0) * 1.6) * x.powf(0.8),
    };
    let mut at = (p.hip_x - hr * 0.66, (hip_y - hr * 0.3 + p.tail_at - 3.5).min(-3.5), 0.0);
    let mut last: Option<(V, f32)> = None;
    if p.tail_l > 4.0 {
        for i in 0..=n {
            let s = i as f32 / n as f32;
            // A bottle brush: slim only where it begins. What makes it so thick is hair, and that comes on top.
            let brush = step(0.0, 0.22, s) * (1.0 - 0.35 * step(0.8, 1.0, s));
            let r = thick(s) + p.puff * 2.3 * brush * if b.fluff < 0.05 { 0.15 } else { 1.0 };
            let turn = PI * (1.0 - s * 0.95 * b.dock);
            let ring = ((p.hip_x + p.chest_x) / 2.0 + turn.cos() * (hr + 9.0), -r, turn.sin() * (hr + 3.5) * l.face);
            let f = p.tail_front;
            let q = (at.0 + (ring.0 - at.0) * f, at.1 + (ring.1 - at.1) * f, at.2 + (ring.2 - at.2) * f);
            let q = place(q.0, q.1, q.2);
            if let Some((was, wr)) = last {
                bones.push(Bone::new(5, TAIL, was, wr, q, r, 0.12).span((i - 1) as f32 / n as f32, s));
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
    let jaw = p.mouth.clamp(0.0, 1.0) * (2.4 + 1.6 * p.gape);
    if p.drool > 0.02 {
        // From the lip straight down, whichever way the head is held, with a drop at its end that lags behind.
        let from = head + skull.at(size[0] * 1.02, -8.6 - jaw * 0.6, 0.0);
        let long = 26.0 * p.drool;
        let spot = |s: f32| from + seen(V((l.t * 2.3 - s * 1.6).sin() * 1.1 * s * p.drool, -long * s, 1.4 * s));
        let thin = 1.45 - 0.45 * p.drool;
        for (a, b) in [(0.0, 0.34), (0.34, 0.67), (0.67, 1.0)] {
            bones.push(Bone::new(LOOSE, DROOL, spot(a), if a == 0.0 { 1.7 } else { thin }, spot(b), thin, 0.3).sleek());
        }
        let r = 1.5 + 0.9 * p.drool;
        bones.push(Bone::new(LOOSE, DROOL, spot(1.0), thin, spot(1.0) + seen(V(0.0, -2.0, 0.0)), r, 2.0).sleek());
    }
    if p.loll > 0.02 {
        // Out of the mouth, over the chin and down.
        let long = 2.6 + 5.2 * p.loll;
        let (s, c) = 0.16f32.sin_cos();
        let axes = [skull.at(c, s, 0.0), skull.at(-s, c, 0.0), skull.at(0.0, 0.0, 1.0)];
        let at = head + skull.at(size[0] * 0.98 + 0.9, -7.6 - jaw * 0.55 - long * 0.72, 0.0);
        bones.push(Bone::egg(TONGUE, at, Egg { axes, radii: [1.7, long, 3.0 + 0.5 * p.loll] }, 1.0).in_limb(LOOSE + 1).sleek());
    }
    if p.wheel > 0.02 {
        // It hangs before the forehead and always looks at you.
        let at = head + skull.at(size[0] * 0.7, 11.0, 0.0);
        let at = V(at.0, at.1, head.2 + size[0] + 7.0);
        for i in 0..STROKES {
            let (s, c) = (i as f32 / STROKES as f32 * TAU).sin_cos();
            let spot = |r: f32| at + V(s * r, c * r, 0.0) * p.wheel;
            // Each knows which one it is.
            bones.push(Bone::new(LOOSE + 2, WHEEL, spot(5.0), 1.35 * p.wheel, spot(9.0), 1.35 * p.wheel, 0.05).span(i as f32, i as f32).sleek());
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

/// A patch on the body: `x` along the back and `round` it, both from its middle, and how far it reaches.
fn patch(p: V, x: f32, round: f32, long: f32, wide: f32) -> f32 {
    1.0 - step(0.94, 1.02, hyp(x / long, round / wide) + (noise(p * 0.17) - 0.5) * 0.7)
}

impl Skin for Body<'_> {
    fn colour(&self, bone: &Bone, p: V) -> Rgb {
        match bone.part {
            DROOL => return SPIT,
            TONGUE => {
                // A line down its middle, and darker where it comes out of the mouth.
                let q = self.skull.inner(p - bone.a);
                let groove = (1.0 - step(0.15, 0.6, q.2.abs())) * (1.0 - step(0.45, 0.8, -q.1 / bone.ra));
                return blend([0.90, 0.42, 0.47], [0.66, 0.24, 0.31], (groove * 0.75).max(step(0.2, 1.0, q.1 / bone.ra)));
            }
            WHEEL => {
                // The one whose turn it is is white, and those before it fade.
                let ago = ((self.l.t * TICKS).floor() - bone.span.0).rem_euclid(STROKES as f32) / (STROKES - 1) as f32;
                return blend([1.0; 3], [0.36, 0.36, 0.39], ago);
            }
            _ => {}
        }
        let b = self.l.breed;
        let (base, mark, light) = (rgb(b.base), rgb(b.mark), rgb(b.light));
        let own = bone.part_way(p);
        let r = (bone.ra + (bone.rb - bone.ra) * own).max(0.5);
        // How far down the whole leg.
        let h = bone.span.0 + (bone.span.1 - bone.span.0) * own;
        // Along the back, past its ends as well, and around it from the spine.
        // Only some coats ask for that, and only where they have a pattern.
        let asks = match bone.part {
            TRUNK | NECK => !matches!(b.coat, Coat::Plain | Coat::Van | Coat::Points | Coat::Tuxedo | Coat::Tortie),
            FRONT | BACK | PAW | FOOT => b.coat == Coat::Calico,
            _ => false,
        };
        let (x, round, flank, high) = if asks {
            let out = self.spine.inner(p - self.bones[0].axis(p));
            // Around its ends everything would run together in one point.
            let flank = 1.0 - step(0.55, 0.85, out.0.abs() / out.len().max(0.1));
            (self.spine.inner(p - self.bones[0].a).0, out.2.atan2(out.1), flank, out.1 / hyp(out.1, out.2).max(1e-6))
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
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
                    TAIL => bands(h * 6.0, 0.46),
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
                    TAIL => bands(h * 6.0, 0.5),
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
                    TAIL => step(0.88, 0.9, h),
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
            Coat::Ticked => {
                let pale = match part {
                    HEAD => muzzle,
                    NECK => bib,
                    TRUNK => (1.0 - step(-0.95, -0.45, high)) * 0.9,
                    FRONT | BACK => step(0.0, 0.8, -q.2 * self.side(bone)) * 0.7,
                    _ => 0.0,
                };
                let dark = match part {
                    TRUNK => step(0.1, 1.0, high) * 0.62,
                    NECK => step(0.0, 0.9, -q.0) * 0.4,
                    HEAD => {
                        let brow = step(0.30, 0.45, face.1) * step(-0.4, 0.1, face.0);
                        let strokes = 1.0 - step(0.04, 0.12, [0.0, 0.27, -0.27].iter().fold(f32::MAX, |m, z| m.min((face.2 - z * (0.7 + face.1 * 0.6)).abs())));
                        (brow * strokes * 0.55).max(step(0.3, 1.0, face.1) * 0.35)
                    }
                    TAIL => 0.3 + step(0.72, 0.95, h) * 0.7,
                    EAR => step(0.5, 0.9, h) * 0.8,
                    FRONT | BACK => step(0.93, 1.0, h) * 0.25,
                    _ => 0.0,
                };
                let tick = step(0.42, 0.72, noise(p * 1.7)) * 0.24;
                blend(blend(base, light, pale), mark, (dark + tick) * (1.0 - pale * 0.9))
            }
            Coat::Mitted => {
                let dark = match part {
                    HEAD => step(0.1, 0.6, face.0) * (1.0 - step(0.5, 1.05, V(0.0, face.1 + 0.05, face.2 * 0.85).len())),
                    EAR | TAIL => 1.0,
                    FRONT | BACK => step(0.25, 0.7, h) * 0.8,
                    TRUNK => step(0.2, 1.0, high) * 0.22,
                    _ => 0.0,
                };
                let white = match part {
                    // A V that stands on its head, from the brow down to the chin.
                    HEAD => {
                        let blaze = 1.0 - step(0.05, 0.13, face.2.abs() - (0.32 - face.1).max(0.0) * 0.42);
                        (step(0.15, 0.4, face.0) * blaze).max(muzzle)
                    }
                    NECK => bib,
                    FRONT => step(0.70, 0.78, h),
                    BACK => step(0.62, 0.72, h),
                    _ => 0.0,
                };
                blend(blend(base, mark, dark), light, white)
            }
            Coat::Van => {
                let dyed = match part {
                    HEAD => step(0.04, 0.14, face.1 + face.0 * -0.2) * step(0.13, 0.21, face.2.abs() + (0.1 - face.0).max(0.0)),
                    EAR | TAIL => 1.0,
                    _ => 0.0,
                };
                let ring = if part == TAIL { bands(h * 6.0, 0.4) * 0.35 } else { 0.0 };
                blend(base, mark.map(|v| v * (1.0 - ring)), dyed)
            }
            Coat::Tortie => {
                let within = self.spine.inner(p - self.bones[0].a);
                // Along the body, so that the colours stay where they are when it moves.
                let at = match part {
                    TRUNK | NECK => within,
                    HEAD => V(f.0 + 40.0, f.1, f.2),
                    EAR => V(90.0 + self.side(bone) * 9.0, h * 14.0, 0.0),
                    TAIL => V(h * 46.0, 60.0, q.2 * 3.0),
                    _ => V(along + self.side(bone) * 31.0, q.2 * 4.0, 120.0 + part as f32 * 17.0),
                };
                let n = noise(at * 0.13) * 0.72 + noise(at * 0.36) * 0.28;
                // One half of the face is ginger.
                let n = if part == HEAD { n + 0.16 * (step(-0.05, 0.05, face.2) * 2.0 - 1.0) * step(0.0, 0.4, face.0) } else { n };
                let ginger = step(0.50, 0.60, n);
                blend(blend(base, mark, ginger), light, step(0.70, 0.80, n) * 0.55)
            }
            Coat::Cow => {
                let dark = match part {
                    TRUNK | NECK => {
                        [(-10.0, 0.5, 9.0, 0.95), (12.0, -0.7, 9.5, 0.9), (13.0, 1.5, 6.5, 0.6), (-8.0, -1.6, 7.5, 0.6)].iter().fold(0.0f32, |m, s| m.max(patch(p, x - s.0, round - s.1, s.2, s.3)))
                    }
                    // Like hair with a parting.
                    HEAD => step(0.0, 0.09, face.1 - 0.12 - face.0 * 0.12 + (face.2.abs() - 0.45) * 0.5) * step(0.05, 0.12, face.2.abs()),
                    EAR | TAIL => 1.0,
                    _ => 0.0,
                };
                blend(base, mark, dark)
            }
            Coat::Curly => {
                // Through the whole body, or it would all run together at the chest.
                let v = self.spine.inner(p - self.bones[0].a);
                let wave = match part {
                    TRUNK | NECK => bands(v.0 * 0.20 + (v.1 * 0.62).sin() * 0.34 + (v.2 * 0.5).sin() * 0.2 + noise(v * 0.16) * 1.3, 0.46),
                    HEAD => bands(face.1 * 3.0 + (face.2 * 11.0).sin() * 0.3, 0.42) * step(0.25, 0.4, face.1) * 0.8,
                    FRONT | BACK => bands(along * 0.26 + (q.2 * 3.0).sin() * 0.2, 0.4) * (1.0 - step(0.75, 0.85, h)),
                    TAIL => bands(h * 11.0, 0.42),
                    _ => 0.0,
                };
                let pale = match part {
                    HEAD => muzzle,
                    NECK => bib * 0.6,
                    TRUNK => (1.0 - step(-0.95, -0.55, high)) * 0.7,
                    _ => 0.0,
                };
                blend(blend(base, light, pale), mark, wave * 0.30)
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

    fn comb(&self, bone: &Bone, p: V, d: f32) -> [(V, f32); 2] {
        let axis = bone.axis(p);
        let out = (p - axis).unit();
        if bone.part == TAIL {
            // All around it, and a little towards its tip.
            let h = bone.part_way(p);
            // Its bones know which part of the whole tail they are.
            let way = bone.span.0 + (bone.span.1 - bone.span.0) * h;
            let dir = bone.along.unit();
            let side = (self.trunk.0[2] - dir * self.trunk.0[2].dot(dir)).unit();
            let up = V(dir.1 * side.2 - dir.2 * side.1, dir.2 * side.0 - dir.0 * side.2, dir.0 * side.1 - dir.1 * side.0);
            let long = (0.26 + 0.40 * step(0.05, 0.3, way)) * (1.0 - 0.3 * step(0.8, 1.0, way));
            // Askew, or the locks would stand in rings.
            let (a, b) = (out.dot(side), out.dot(up));
            return [(V((way * self.l.pose.tail_l - d * 0.5) / 2.3 + a * 1.3 + b * 0.9, a * 3.1, b * 3.1 + 60.0), long), (p, 0.0)];
        }
        let (v, o) = (self.spine.inner(p - self.bones[0].a), self.spine.inner(out));
        // Longest in one line from the neck to the tail.
        let ridge = step(0.30, 0.95, o.1);
        let root = v - o * d;
        // On the flanks it lies more than it stands: long thin strokes, swept back.
        let coat = 0.26 * step(-1.0, -0.1, o.1);
        let coat = if bone.part == BACK { coat * 0.8 * (1.0 - step(0.15, 0.55, bone.span.0 + (bone.span.1 - bone.span.0) * bone.part_way(p))) } else { coat };
        let ridge_long = if bone.part == BACK { 0.0 } else { ridge };
        [(V((root.0 + d * 0.35) / 2.8, root.1 / 2.3, root.2 / 1.9), ridge_long), (V((root.0 + d * 2.2) / 5.4, root.1 / 1.7 + 31.0, root.2 / 1.7), coat)]
    }

    fn face(&self, p: V, under: Rgb) -> (Rgb, f32) {
        let q = self.skull.inner(p - self.head);
        // Only on the head itself, not on a paw in front of it.
        if q.0 < 1.0 || q.1 > 12.0 || q.dot(q) > 27.0 * 27.0 || self.bones.iter().filter(|b| matches!(b.part, HEAD | EYE)).all(|b| b.far(p) > 1.9) {
            return (under, 0.0);
        }
        // Nor on what hangs before it. That comes last among the bones.
        if let Some(b) = self.bones.iter().rev().take_while(|b| b.part >= DROOL).find(|b| b.far(p) < 0.4) {
            return (under, if b.part == WHEEL { 0.9 } else { 0.25 });
        }
        let (o, b) = (&self.l.pose, self.l.breed);
        let soft = (self.dot * 0.75).max(0.12);
        let on = |d: f32| (0.5 - d / (soft * 2.0)).clamp(0.0, 1.0);
        let dark = b.dark();
        let black = [0.055, 0.05, 0.065];
        let iris = rgb(if q.2 < 0.0 { b.odd.unwrap_or(b.eye) } else { b.eye });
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
            let (eye, glad) = if s > 0.0 { (o.eye * (1.0 - o.wink), o.glad.max(o.wink)) } else { (o.eye, o.glad) };
            let (x, y) = (across / 0.93, up);
            let r = hyp(x, y);
            // The eye keeps its size, and its lid comes down over it in a soft bow. Straight it would look angry, so only the brow
            // may do that. The eyes sit askew, so the lid droops at the outer end: that is what makes it look mild. Shut, both lids meet: hanging lashes asleep, a raised bow when
            // delighted.
            let open = step(0.2, 0.42, eye);
            let bow = 0.13 * (glad * 2.4 - 1.0).clamp(-1.0, 1.0);
            let meet = bow * 10.0 - 0.6 - bow * across * across;
            let droop = 0.95 * (1.0 - eye) * (1.0 - o.brow.abs().min(1.0));
            let over = |x: f32| R * (2.2 * eye - 0.8) - x * x * 0.10 + (o.brow * 0.5 - droop) * s * x;
            let edge = meet + (over(x) - meet) * open;
            let below = meet - (meet + R * (1.0 - (x / R).powi(2)).max(0.0).sqrt() + 0.8) * open;
            let lid = on(y - edge) * on(below - y);
            if o.dizzy > 0.5 && eye > 0.2 {
                let turn = (r / 2.6 - y.atan2(x) / TAU - self.l.t * 1.6).rem_euclid(1.0);
                put(black, on(r - R), 0.6);
                put(iris, on(r - R) * on((turn - 0.5).abs() * 2.6 - 0.62), 1.0);
                continue;
            }
            let hole = R * (0.52 + 0.30 * o.pupil);
            let gaze = x - o.aside * (R - hole) * 0.95;
            // Rolled up, there is more white than anything else.
            let rolled = step(0.45, 1.0, o.aloft);
            let iris = blend(iris, [0.90, 0.88, 0.87], rolled * 0.85);
            let rise = y - o.aloft * ((R - hole) * 0.95 + rolled * R * 0.55);
            if eye < 0.95 {
                // The lid itself, only just to be seen: a round eye under short fur.
                let much = (1.0 - lid) * (1.0 - 0.7 * glad.clamp(0.0, 1.0) * (1.0 - open));
                let round = 0.03 + 0.11 * step(R * 0.5, R, r);
                put(blend(under, if dark { [0.46, 0.43, 0.48] } else { [0.34, 0.20, 0.18] }, round), on(r - R) * much, 0.1);
                let fold = on((r - R + 0.15).abs() - 0.18) * step(0.5, 3.5, y) * much;
                put(if dark { [0.42, 0.39, 0.43] } else { blend(under, line, 0.45) }, fold * if dark { 0.28 } else { 0.4 }, 0.1);
            }
            if !dark {
                put(blend(under, [0.12, 0.08, 0.08], 0.55), on(r - R - 0.55) * lid, 0.3);
            }
            // Darker towards its rim and at the top, where the lid throws a shadow.
            let deep = 0.34 * step(R * 0.72, R, r) + 0.14 * (y / R).max(0.0) - 0.12 * (-y / R).max(0.0);
            put(iris.map(|v| (v * (1.0 - deep * self.detail)).min(1.0)), on(r - R) * lid, 1.0);
            put(black, on(hyp(gaze, rise) - hole) * on(r - R) * on(y - edge + 1.0) * lid, 0.7);
            // The edge of the lid, heavier at the top.
            if !dark {
                put(line, on((r - R - 0.1).abs() - 0.32) * step(0.0, 5.0, y) * lid * 0.7, 0.2);
            }
            if eye < 0.95 {
                // Lashes, heavier the further down it is.
                put(line, on((y - edge).abs() - 0.95 + 0.5 * open) * on(r - R - 0.2), 0.9 - 0.4 * open);
            }
            // The lamp in it. Without that an eye is dead, so it stays below the lid as long as there is room.
            let lamp = 1.9f32.min(over(-1.5) - 1.5);
            put([1.0; 3], on(hyp(x + 1.5, y - lamp) - 1.05) * step(0.3, 0.5, eye) * lid, 1.0);
            put([1.0; 3], on(hyp(x - 1.7, y + 2.0) - 0.5) * step(0.4, 0.8, eye) * lid * self.detail * 0.6, 1.0);
            if o.tears > 0.04 {
                // Water stands in it, and trembles.
                let full = -R + 5.2 * o.tears + 0.35 * (x * 0.9 + self.l.t * 6.0).sin();
                put(WATER, on(r - R + 0.2) * on(y - full) * 0.62, 0.9);
                put([1.0; 3], on(r - R + 0.4) * on((y - full).abs() - 0.35) * 0.85, 1.0);
            }
        }
        let crease = if dark {
            [0.42, 0.39, 0.43]
        } else if b.coat == Coat::Points {
            [0.62, 0.48, 0.41]
        } else {
            blend(under, [0.24, 0.13, 0.12], 0.72)
        };
        if self.detail > 0.0 && q.0 > self.size[0] * 0.55 {
            let (x, y) = (q.2.abs(), q.1);
            let nose = rgb(match b.coat {
                _ if dark => 0x8d6069,
                Coat::Points => 0x9a7265,
                Coat::Plain if b.base < 0xa00000 => 0xa87a84,
                Coat::Spots | Coat::Tabby | Coat::Ticked => 0xd8786c,
                _ => 0xe88f94,
            });
            // Creases beside a nose that is drawn up.
            let ruck = [(0.0, 0.0), (1.5, 0.35)].iter().map(|r| ((y + 1.3 - r.0 - (x - 1.9) * 0.55).abs() - 0.3).max((x - 2.7 - r.1).abs() - 1.0)).fold(9.0, f32::min);
            put(blend(under, crease, 0.8), on(ruck) * step(0.3, 0.8, o.snarl) * self.detail, 0.1);
            // A small triangle with round corners.
            let y = y + 3.6;
            let tip = (y - 1.0).max(x * 0.72 - (y + 1.75) * 0.70);
            put(nose, on(tip - 0.25) * self.detail, 0.15);
            put([1.0; 3], on(hyp(q.2 + 0.7, y - 0.6) - 0.28) * self.detail * 0.55, 0.6);
        }
        if self.detail > 0.0 && q.0 > self.size[0] * 0.45 {
            // A cat has no lips. Its mouth is a line below two round pads, and when it opens the jaw goes down and the line stays.
            let m = o.mouth.clamp(0.0, 1.0);
            let (glee, gloom) = (o.lips.clamp(0.0, 1.0), (-o.lips).clamp(0.0, 1.0));
            let pad = 1.75 * (1.0 + 0.42 * glee + 0.42 * o.gape + 0.16 * o.snarl + 0.10 * m);
            let x = q.2.abs();
            // Its corners go up when it is happy, and down when it is not.
            let y = q.1 + 6.6 - 0.35 * o.snarl - (glee * 0.055 - gloom * 0.12) * x * x;
            let tall = 1.0 + 0.25 * glee + 0.55 * gloom;
            let arc = hyp(x - pad, y * tall);
            if m > 0.04 {
                let deep = pad * 0.8 + (5.0 + 1.6 * o.gape) * m;
                // Below the pads, and inside of the jaw.
                let inside = ((hyp(x / (pad * 1.96), y / deep) - 1.0) * pad * 1.5).max(pad - arc).max(y);
                put(if dark { [0.21, 0.085, 0.10] } else { [0.25, 0.095, 0.105] }, on(inside), 0.75);
                // The tongue lies at the bottom, and does not reach the edge.
                let lies = (hyp(x / (pad * 1.12), (y + deep * 0.93) / (deep * 0.46)) - 1.0) * pad;
                put([0.86, 0.50, 0.51], on(lies.max(inside + 0.55)) * step(0.12, 0.34, m), 0.55);
                put([0.70, 0.36, 0.39], on((x - 0.16).max(lies + 0.7).max(inside + 0.8)) * step(0.5, 0.8, m) * 0.6, 0.5);
                // Fangs hang from the pads and stand in the jaw. A yawn shows only a little of them.
                let bare = o.snarl.max(0.62 * step(0.72, 0.95, m) * (1.0 - o.gape));
                if bare > 0.05 {
                    let fang = |at: f32, down: f32, long: f32| ((x - at).abs() - 0.78 * (1.0 - down / long)).max(-down - 0.5).max(down - long);
                    let gum = -(1.0 - ((pad * 1.12 - pad) / pad).powi(2)).sqrt() * pad / tall;
                    let upper = fang(pad * 1.12, gum - y, 3.0 * bare * (0.45 + 0.55 * m));
                    let floor = -deep * (1.0 - (0.98f32 / 1.96).powi(2)).sqrt();
                    let lower = fang(pad * 0.98, y - floor, 1.7 * o.snarl * m).max(2.0 - o.snarl * 9.0);
                    put([0.99, 0.975, 0.93], on(upper.min(lower).max(inside - 0.35)), 0.7);
                }
            }
            // From the nose down, and up again on both sides.
            let stem = (x - 0.05).max((q.1 + 6.0).abs() - 1.0);
            let line = stem.min((arc - pad).abs().max(y));
            put(crease, on(line - 0.24) * self.detail * 0.88, 0.2);
        }
        if o.tongue > 0.04 {
            // It hangs over the lip, with a line down its middle.
            let (x, y) = (q.2, q.1 + 7.4);
            let long = 0.8 + 3.4 * o.tongue;
            let d = ((hyp(x / 2.9, (y + long * 0.7) / long) - 1.0) * 2.9).max(y - 0.3);
            put([0.62, 0.30, 0.33], on(d - 0.22) * 0.7, 0.3);
            put([0.91, 0.55, 0.56], on(d), 0.6);
            put([0.74, 0.39, 0.42], on(x.abs() - 0.22) * on(d + 0.7) * self.detail, 0.4);
        }
        if o.tears > 0.3 {
            // Down both cheeks, from the middle of the eye.
            for s in [-1.0f32, 1.0] {
                let (sa, ca) = (s * ASKEW).sin_cos();
                if q.0 * ca + q.2 * sa < 0.0 {
                    continue;
                }
                let (x, y) = (q.2 * ca - q.0 * sa - s * 0.4, q.1 + 0.9 + R * 0.8);
                let run = (o.tears - 0.3) / 0.7 * 11.0;
                let wide = 1.7 + 0.3 * (y * 1.1 + self.l.t * 9.0).sin();
                let d = (x.abs() - wide).max(y).max(-y - run);
                put(WATER, on(d) * 0.8, 0.9);
                put([1.0; 3], on(d + 0.55) * on((x + 0.35).abs() - 0.3) * step(-0.2, 0.5, (y * 0.8 + self.l.t * 7.0).sin()), 1.0);
            }
        }
        (c, glow)
    }
}
impl Body<'_> {
    /// The pads below a paw that is held up.
    fn pads(&self, p: V, under: Rgb) -> Rgb {
        let soft = (self.dot * 0.8).max(0.15);
        let on = |d: f32| (0.5 - d / (soft * 2.0)).clamp(0.0, 1.0);
        // The paw it is on, even where two of them touch.
        let near = self.palms.iter().map(|m| ((p - m.0).len(), m)).filter(|m| m.0 < 9.0).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, (at, [out, right, up], shows, loose))) = near {
            let d = p - *at;
            let (x, y) = (d.dot(*right), d.dot(*up));
            let mut pad = (hyp(x / 2.3, (y + 1.3) / 1.75) - 1.0) * 1.8;
            for (tx, ty) in [(-2.9, 0.7), (-1.05, 2.4), (1.05, 2.4), (2.9, 0.7)] {
                let (tx, ty) = (tx * (1.0 + 0.16 * loose), ty + (1.3 - ty * 0.1) * loose);
                pad = pad.min(hyp(x - tx, (y - ty) * 0.85) - 0.92);
            }
            let pink = if self.l.breed.dark() { [0.62, 0.42, 0.46] } else { [0.93, 0.60, 0.61] };
            return blend(under, pink, on(pad) * step(0.1, 0.4, d.dot(*out) / 4.9) * self.detail * shows);
        }
        under
    }
    /// The side of the cat a bone is on.
    fn side(&self, bone: &Bone) -> f32 {
        let from = if bone.part == EAR { self.head } else { self.bones[0].axis(bone.a) };
        let across = if bone.part == EAR { self.skull } else { self.trunk };
        (bone.a - from).dot(across.0[2]).signum()
    }
}

/// Where the top of the head is, for whatever floats above it.
pub fn crown(l: &Look) -> P {
    let way = PI / 2.0 - l.face * (PI / 2.0 - ASIDE - l.pose.front) + l.spin;
    let (s, c) = way.sin_cos();
    let p = seen(V(l.pose.head_x * c, l.pose.air - l.pose.head_y, l.pose.head_x * s));
    (p.0, -p.1 - 28.0)
}

fn picture(l: &Look, scale: f32, at: P) -> Picture {
    picture_by(l, scale, at, |s, b| render(s, b))
}
fn picture_by(l: &Look, scale: f32, at: P, render: impl Fn(&Scene, &Body) -> Picture) -> Picture {
    let body = build(l, scale);
    let paw = |part: u8| part == PAW;
    // Hair that stands does not curl as well.
    let fur = l.breed.fluff * 0.75 * (1.0 - 0.8 * l.pose.puff.clamp(0.0, 1.0));
    // A bare cat has nothing that could stand up.
    let bristle = if l.breed.fluff < 0.05 { 0.0 } else { l.pose.puff * (10.5 + l.breed.fluff * 1.8) };
    let stands = |part: u8| match part {
        TRUNK | NECK => 1.0,
        TAIL => 0.66,
        BACK => 0.2,
        // Its tip may lie on the back, and leaves no hole in the fur there.
        EAR | TUFT => -1.0,
        _ => 0.0,
    };
    render(&Scene { bones: &body.bones, scale, at, fur, bristle, stands, over_edge: if l.behind { Some(paw) } else { None } }, &body)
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
    let who = std::ptr::from_ref(l.breed) as u64;
    key.extend([who as u32, (who >> 32) as u32]);
    KEPT.with_borrow_mut(|k| {
        if k.len() > 200 {
            k.clear();
        }
        k.entry(key).or_insert_with(|| Rc::new(picture(l, scale, (at.0.fract(), at.1.fract())))).clone()
    })
}

/// Paint a cat with its paws at the origin.
pub fn paint(pen: &Pen, l: &Look) {
    paint_cut(pen, l, None);
}
/// The same, but first something may be taken away from its picture, which comes with its place in the window.
pub fn paint_cut(pen: &Pen, l: &Look, cut: Option<&dyn Fn(&mut Picture)>) {
    let p = &l.pose;
    if l.shadow > 0.0 && !l.behind {
        // The lamp is up on the left.
        let wide = 21.0 + (p.hip_x - p.chest_x).abs() * 0.3;
        // Under it, wherever it is on its round.
        let way = PI / 2.0 - l.face * (PI / 2.0 - ASIDE - p.front) + l.spin + p.spin * l.face;
        let at = seen(V(-way.sin(), 0.0, way.cos()) * (p.ring * l.face));
        pen.haze(7.0 + at.0, -0.5 - at.1, wide * 1.4, 8.5, Ink(0x000000, 0.30 * l.shadow * (1.0 - p.air / 70.0).max(0.0)));
    }
    if p.halo > 0.02 && cut.is_none() && !l.behind {
        halo(pen, l);
    }
    let (scale, x, y) = pen.place();
    let k = kept(l, scale, (x, y));
    if let Some(cut) = cut.filter(|_| !l.keep) {
        let mut k = (*k).clone();
        cut(&mut k);
        return pen.dots(k.x, k.y, k.w, k.h, &k.dots);
    }
    let (dx, dy) = if l.keep { (x.trunc() as i32, y.trunc() as i32) } else { (0, 0) };
    pen.dots(k.x + dx, k.y + dy, k.w, k.h, &k.dots);
}

/// Light that breaks out behind its head: a burst of rays, and one long beam across.
fn halo(pen: &Pen, l: &Look) {
    let (x, y) = crown(l);
    let (x, y, k) = (x - 9.0 * l.face, y + 32.0, l.pose.halo);
    for (r, c, a) in [(52.0, 0x8fc4ff, 0.55), (34.0, 0xdcefff, 0.85)] {
        pen.haze(x, y, r * k, r * k, Ink(c, a * k));
    }
    let ray = |a: f32, long: f32, wide: f32, c: Ink| {
        let (s, c0) = a.sin_cos();
        pen.fill(&[(x - s * wide, y + c0 * wide), (x + c0 * long, y + s * long), (x + s * wide, y - c0 * wide)], c);
    };
    for i in 0..36 {
        // No two are alike, and they breathe.
        let by = (i as f32 * 2.4).sin();
        let a = (i as f32 + by * 0.35) / 36.0 * TAU + l.t * 0.08;
        ray(a, (42.0 + 13.0 * by + 4.0 * (l.t * 5.0 + i as f32 * 1.7).sin()) * k, 1.5, Ink(0xffffff, 0.8 * k));
    }
    for a in [0.0, PI] {
        ray(a, 76.0 * k, 2.6, Ink(0xbfe0ff, 0.8 * k));
        ray(a, 72.0 * k, 1.3, Ink(0xffffff, k));
    }
    pen.haze(x, y, 24.0 * k, 24.0 * k, Ink(0xffffff, k));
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
    use crate::breed::{everyone, find, of, Who};
    use crate::pose::{pose, Act};

    fn look(who: Who, act: Act, t: f32) -> Look<'static> {
        Look { breed: of(who), pose: pose(act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: act == Act::Peek, keep: false }
    }
    /// When it lies down its soles are there as soon as the paws are, and never blink.
    #[test]
    fn soles_come_with_the_paws() {
        for from in [Act::Sit, Act::Loaf, Act::Stand] {
            for to in [Act::Side, Act::Dream, Act::Flop, Act::Upside, Act::Belly] {
                let mut l = look(find("orange", ""), from, 3.0);
                let mut was: Option<Vec<f32>> = None;
                for i in 0..240 {
                    let t = i as f32 / 60.0;
                    let before = l.pose.roll;
                    l.pose = l.pose.toward(&pose(to, t, t), 1.0 - (-to.haste() / 60.0).exp());
                    // Only as fast as the cat turns over.
                    let turned = 0.1 + 2.5 * (l.pose.roll - before).abs();
                    let body = build(&l, 1.0);
                    let mut now: Vec<f32> = body.palms.iter().map(|m| m.2).collect();
                    now.resize(4, 0.0);
                    if let Some(was) = &was {
                        assert!(was.iter().zip(&now).all(|(a, b)| (a - b).abs() < turned), "{from:?} > {to:?} at {t}: {was:?} {now:?}");
                    }
                    // Flop takes its time before it falls over.
                    if t > if to == Act::Flop { 0.7 } else { 0.4 } {
                        assert!(now.iter().all(|a| *a > 0.9), "{from:?} > {to:?} at {t}: {now:?}");
                    }
                    was = Some(now);
                }
            }
        }
    }
    #[test]
    fn every_cat_can_be_seen() {
        for b in everyone() {
            let breed = of(b);
            // Another coat does not change the shape: a few acts are enough for it.
            for act in Act::ALL.iter().copied().step_by(if b.1 == 0 { 1 } else { 16 }) {
                let p = picture(&look(b, act, 0.4), 0.5, (100.3, 120.8));
                let solid = p.dots.chunks(4).filter(|d| d[3] == 255).count();
                // Neither nothing nor a blot.
                assert!((180..6000).contains(&solid), "{} {act:?}: {solid}", breed.id);
                assert!(p.dots.chunks(4).all(|d| d[..3].iter().all(|c| *c <= d[3])), "{} {act:?}", breed.id);
            }
        }
    }
    /// Whatever it does, its body does not swallow its face, not even on the stoutest of them.
    #[test]
    fn its_face_stays_out_of_its_body() {
        for b in everyone().filter(|b| b.1 == 0) {
            for act in Act::ALL.iter().copied() {
                for (i, face) in (0..60).flat_map(|i| [(i, 1.0), (i, -1.0)]) {
                    let l = Look { face, ..look(b, act, i as f32 * 0.1) };
                    let body = build(&l, 1.0);
                    let spot = |x: f32, y: f32, z: f32| (body.head + body.skull.at(x, y, z), body.skull.at(x, 0.0, z).unit());
                    let eye = |s: f32| {
                        let (sa, ca) = (s * ASKEW).sin_cos();
                        let far = 1.0 + 1.0 / hyp(ca / body.size[0], sa / body.size[2]);
                        spot(ca * far, -0.9, sa * far)
                    };
                    // Only what looks at you.
                    for (p, _) in [eye(-1.0), eye(1.0), spot(body.size[0] + 1.8, -3.9, 0.0)].into_iter().filter(|s| s.1 .2 > 0.25) {
                        let out = body.bones.iter().filter(|b| matches!(b.part, TRUNK | NECK)).map(|b| b.far(p)).fold(f32::MAX, f32::min);
                        assert!(out > 0.0, "{} {act:?} {:.1}: {out}", of(b).id, l.t);
                    }
                }
            }
        }
    }
    /// It rolls over the floor, and its ears do not go through it.
    #[test]
    fn it_rolls_on_the_floor_and_not_through_it() {
        let (s, c) = ABOVE.sin_cos();
        for (breed, most) in [("van", 9.0), ("moggy", 9.0), ("devon", 14.0)] {
            for (i, face) in (0..42).flat_map(|i| [(i, 1.0), (i, -1.0)]) {
                let l = Look { face, ..look(find(breed, ""), Act::Roll, i as f32 * 0.05) };
                let low = build(&l, 1.0).bones.iter().flat_map(|b| [(b.a, b.ra), (b.a + b.along, b.rb)]).map(|(p, r)| p.1 * c + p.2 * s - r).fold(f32::MAX, f32::min);
                assert!(low > -most, "{breed} {:.2}: {low}", l.t);
            }
        }
    }
    #[test]
    fn it_runs_after_its_tail_and_not_away_from_it() {
        // Seen from above: where the nose is, where it points, and where the tip of the tail is.
        let at = |act: Act, t: f32, face: f32| {
            let l = Look { face, ..look(find("moggy", "tabby"), act, t) };
            let b = build(&l, 1.0);
            let tip = b.bones.iter().rfind(|b| b.part == TAIL).map(|b| b.a + b.along).unwrap();
            (b.head, b.skull.0[0], tip)
        };
        let flat = |v: V| V(v.0, 0.0, v.2);
        for face in [1.0, -1.0] {
            for (act, from) in [(Act::Spin, 0.8), (Act::Circle, 0.8)] {
                for i in 0..20 {
                    let t = from + i as f32 * 0.1;
                    let ((a, nose, tip), (b, ..)) = (at(act, t, face), at(act, t + 0.02, face));
                    let went = flat(b - a).unit();
                    assert!(went.dot(flat(nose).unit()) > 0.5, "{act:?} {t}: it looks where it does not go");
                    if act == Act::Spin {
                        let gap = tip - a;
                        assert!(went.dot(flat(gap).unit()) > 0.2 && gap.len() < 60.0, "{t}: its tail is not ahead of it");
                    }
                }
            }
        }
    }
    #[test]
    fn standing_fur_makes_it_larger_unless_there_is_none() {
        let dots = |b: &str, puff: f32| {
            let mut l = look(find(b, ""), Act::Arch, 0.6);
            l.pose.puff = puff;
            picture(&l, 0.85, (300.0, 400.0)).dots.chunks(4).filter(|d| d[3] > 127).count() as f32
        };
        for b in ["black", "siamese", "persian"] {
            let more = dots(b, 1.0) / dots(b, 0.0);
            assert!((1.15..1.8).contains(&more), "{b}: {more}");
        }
        let bare = dots("sphynx", 1.0) / dots("sphynx", 0.0);
        assert!(bare < 1.15, "{bare}");
    }
    #[test]
    fn fur_that_has_nearly_lain_down_is_not_patchy() {
        // How much neighbouring dots differ, on the whole body.
        let rough = |b: &str, coat: &str, act: Act, puff: f32| {
            let mut l = look(find(b, coat), act, 0.6);
            l.pose.puff = puff;
            let p = picture(&l, 1.5, (300.0, 400.0));
            let (mut sum, mut n) = (0.0, 0.0f32);
            for row in p.dots.chunks(p.w * 4) {
                for d in row.chunks(4).collect::<Vec<_>>().windows(2).filter(|d| d[0][3] == 255 && d[1][3] == 255) {
                    sum += d[0][1].abs_diff(d[1][1]) as f32;
                    n += 1.0;
                }
            }
            sum / n
        };
        for (b, coat) in [("van", "black"), ("persian", ""), ("orange", "")] {
            for act in [Act::Sit, Act::Walk] {
                let more = rough(b, coat, act, 0.1) / rough(b, coat, act, 0.0);
                assert!(more < 1.12, "{b} {act:?}: {more}");
            }
        }
    }
    /// Many looks at once find what one look after the other finds.
    #[test]
    fn it_looks_the_same_however_it_is_painted() {
        for (i, act) in Act::ALL.iter().enumerate() {
            let all = [("van", "black"), ("persian", ""), ("devon", ""), ("fold", ""), ("bengal", ""), ("moggy", "calico"), ("curl", "")];
            for k in 0..2 {
                let (b, coat) = all[(i + k * 3) % all.len()];
                for scale in [[0.5, 1.6], [0.9, 0.7]][k] {
                    let l = Look { face: if i % 2 == 0 { 1.0 } else { -0.4 }, behind: *act == Act::Peek, ..look(find(b, coat), *act, 0.37) };
                    let (a, b2) = (picture_by(&l, scale, (150.3, 260.7), |s, b| crate::solid::render_as(s, b, false)), picture_by(&l, scale, (150.3, 260.7), |s, b| render(s, b)));
                    assert_eq!((a.x, a.y, a.w, a.h), (b2.x, b2.y, b2.w, b2.h));
                    let off = a.dots.iter().zip(&b2.dots).map(|(a, b)| a.abs_diff(*b) as u32);
                    let (sum, much, n) = off.fold((0, 0, 0), |m, d| (m.0 + d, m.1 + (d > 24) as u32, m.2 + 1));
                    assert!((sum as f32) < n as f32 * 0.35 && (much as f32) < n as f32 * 0.005, "{b} {act:?} {scale}: {sum} {much} of {n}");
                }
            }
        }
    }
    /// `cargo test --profile fast -- --ignored --nocapture how_long`
    #[test]
    #[ignore = "a measurement"]
    fn how_long() {
        for (name, scale) in [("taskbar", 0.5), ("large", 0.85), ("stage", 2.56)] {
            for b in ["black", "orange", "persian", "van", "tortie"] {
                let start = std::time::Instant::now();
                for i in 0..40 {
                    std::hint::black_box(picture(&look(find(b, ""), Act::Walk, i as f32 * 0.1), scale, (300.0, 400.0)));
                }
                let calm = start.elapsed().as_secs_f32() * 25.0;
                let start = std::time::Instant::now();
                for i in 0..40 {
                    std::hint::black_box(picture(&look(find(b, ""), Act::Arch, 0.3 + i as f32 * 0.1), scale, (300.0, 400.0)));
                }
                println!("{name} {b}: {calm:.2} ms, bristling {:.2} ms", start.elapsed().as_secs_f32() * 25.0);
            }
        }
    }
}
