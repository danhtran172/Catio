//! A soft solid seen from one side: round bones that melt into each other, found by walking along each line of sight.
//! There is no mesh, so nothing creases or tears, whatever the pose.
//!
//! Space as the viewer sees it: x to the right, y up, z towards the eye.
use crate::cloth::Block;
use std::ops::{Add, Mul, Sub};

#[cfg(target_arch = "x86_64")]
mod wide;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        V(self.0 * k, self.1 * k, self.2 * k)
    }
}
impl V {
    pub fn dot(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> V {
        self * (1.0 / self.len().max(1e-6))
    }
}

/// The library's own `hypot` and `floor` are calls, and far slower than what is needed here.
#[inline(always)]
pub fn hyp(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}
#[inline(always)]
fn below(v: f32) -> i32 {
    let i = v as i32;
    i - (v < i as f32) as i32
}

pub type Rgb = [f32; 3];
pub fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// A turned ellipsoid instead of a round bone.
#[derive(Clone, Copy, Debug)]
pub struct Egg {
    pub axes: [V; 3],
    pub radii: [f32; 3],
}

/// A flat cone with a hollow in front: an ear.
#[derive(Clone, Copy, Debug)]
pub struct Shell {
    /// Where the hollow looks.
    pub front: V,
    /// How much thinner than wide it is.
    pub flat: f32,
}
impl Shell {
    /// How far a point is from what is carved out, which ends before the tip.
    fn cut(&self, x: f32, y: f32, r: f32, h: f32) -> f32 {
        let end = 1.0 - ((h - 0.62) / 0.30).clamp(0.0, 1.0).powi(2);
        oval(x, y - r / self.flat * (1.05 + 0.9 * (1.0 - end)), r * 0.72, r / self.flat * 1.20)
    }
}
/// About how far a point is from an oval, from its distances to the middle and the two half sizes.
fn oval(x: f32, y: f32, a: f32, b: f32) -> f32 {
    let (u, v) = (x / a, y / b);
    let (k0, k1) = (hyp(u, v), hyp(u / a, v / b));
    if k1 < 1e-5 {
        -a.min(b)
    } else {
        k0 * (k0 - 1.0) / k1
    }
}

/// A bone with a round end of its own size on each side.
#[derive(Clone, Copy, Debug)]
pub struct Bone {
    pub a: V,
    pub along: V,
    /// One over the square of its length.
    inv: f32,
    pub ra: f32,
    pub rb: f32,
    /// How softly it melts into what came before it in its limb.
    pub soft: f32,
    /// Limb 0 is the trunk. The others melt into the trunk, but not into each other. See `LOOSE`.
    limb: u8,
    pub part: u8,
    egg: Option<Egg>,
    shell: Option<Shell>,
    /// Something with a shape of its own. Then `egg` says how it lies and how much larger than its model it is.
    block: Option<&'static Block>,
    /// How far that goes from its middle, seen from here: to the side, up, and towards you.
    half: V,
    /// Which stretch of the whole limb it is.
    pub span: (f32, f32),
    /// Nothing ruffles it.
    sleek: bool,
    /// Its length, and how the cone between its ends slants. No length: a ball.
    long: f32,
    slope: f32,
    rise: f32,
}
impl Bone {
    pub fn new(limb: u8, part: u8, a: V, ra: f32, b: V, rb: f32, soft: f32) -> Bone {
        let along = b - a;
        let (long, d) = (along.len(), ra - rb);
        // A ball, or one inside the other.
        let (long, slope) = if long <= d.abs() || long < 0.03 { (0.0, 0.0) } else { (long, d / long) };
        let rise = (1.0 - slope * slope).sqrt();
        Bone { long, slope, rise, a, along, inv: 1.0 / along.dot(along).max(1e-4), ra, rb, soft, limb, part, egg: None, shell: None, block: None, half: V::default(), span: (0.0, 1.0), sleek: false }
    }
    pub fn egg(part: u8, at: V, egg: Egg, soft: f32) -> Bone {
        let r = egg.radii.iter().fold(0.0f32, |m, r| m.max(*r));
        Bone { egg: Some(egg), ..Bone::new(0, part, at, r, at, r, soft) }
    }
    /// A thing from Blender: its origin, its axes, and how much larger than its model it is along them.
    pub fn block(limb: u8, part: u8, b: &'static Block, at: V, axes: [V; 3], by: [f32; 3]) -> Bone {
        // The ball around it says where it can be seen.
        let middle = at + axes[0] * (b.middle.0 * by[0]) + axes[1] * (b.middle.1 * by[1]) + axes[2] * (b.middle.2 * by[2]);
        let r = b.round * by.iter().fold(0.0f32, |m, k| m.max(*k));
        let h = [b.half.0 * by[0], b.half.1 * by[1], b.half.2 * by[2]];
        let half = (0..3).fold(V::default(), |s, i| s + V(axes[i].0.abs(), axes[i].1.abs(), axes[i].2.abs()) * h[i]);
        Bone { egg: Some(Egg { axes, radii: by }), block: Some(b), half, limb, ..Bone::new(limb, part, middle, r, middle, r, 0.01) }
    }
    /// Where a point is in the model.
    fn inner(b: &Block, e: &Egg, q: V) -> V {
        b.middle + V(q.dot(e.axes[0]) / e.radii[0], q.dot(e.axes[1]) / e.radii[1], q.dot(e.axes[2]) / e.radii[2])
    }
    /// Balls that fill it: two at its ends, or one at each point of a thing from Blender.
    #[cfg(test)]
    pub fn balls(&self) -> Vec<(V, f32)> {
        match (self.block, &self.egg) {
            (Some(b), Some(e)) => b.solid().map(|p| p - b.middle).map(|p| (self.a + e.axes[0] * (p.0 * e.radii[0]) + e.axes[1] * (p.1 * e.radii[1]) + e.axes[2] * (p.2 * e.radii[2]), 0.0)).collect(),
            _ => vec![(self.a, self.ra), (self.a + self.along, self.rb)],
        }
    }
    /// Which of its two colours a thing from Blender has there, and how much light gets there.
    pub fn ink(&self, p: V) -> Option<(f32, f32)> {
        let (b, e) = (self.block?, self.egg.as_ref()?);
        Some(b.ink(Bone::inner(b, e, p - self.a)))
    }
    /// The same for one with four of them.
    pub fn inks(&self, p: V) -> Option<([f32; 4], f32)> {
        let (b, e) = (self.block?, self.egg.as_ref()?);
        Some(b.inks(Bone::inner(b, e, p - self.a)))
    }
    pub fn sleek(self) -> Bone {
        Bone { sleek: true, ..self }
    }
    pub fn in_limb(self, limb: u8) -> Bone {
        Bone { limb, ..self }
    }
    pub fn limb(&self) -> u8 {
        self.limb
    }
    pub fn soft(self, soft: f32) -> Bone {
        Bone { soft, ..self }
    }
    pub fn is_egg(&self) -> bool {
        self.egg.is_some()
    }
    /// Cloth over a stretch of it, `by` thicker, and moved a little.
    pub fn cloth(&self, limb: u8, part: u8, from: f32, to: f32, by: f32, shift: V) -> Bone {
        if let Some(e) = self.egg {
            return Bone::egg(part, self.a + shift, Egg { radii: e.radii.map(|r| r + by), ..e }, self.soft).in_limb(limb);
        }
        let at = |s: f32| (self.a + self.along * s + shift, self.ra + (self.rb - self.ra) * s + by);
        let ((a, ra), (b, rb)) = (at(from), at(to));
        Bone::new(limb, part, a, ra, b, rb, self.soft)
    }
    pub fn shell(self, s: Shell) -> Bone {
        Bone { shell: Some(s), ..self }
    }
    pub fn span(self, from: f32, to: f32) -> Bone {
        Bone { span: (from, to), ..self }
    }
    /// In the hollow of an ear: how deep, and how near to its edge.
    pub fn hollow(&self, p: V) -> Option<f32> {
        let s = self.shell?;
        let h = self.part_way(p);
        let q = p - self.axis(p);
        let y = q.dot(s.front);
        Some(s.cut((q - s.front * y).len(), y, self.ra + (self.rb - self.ra) * h, h))
    }
    /// Where a point is on something flat and long: along it, across, and on which side of it, each from -1 to 1.
    pub fn leaf(&self, p: V) -> Option<V> {
        let (e, q) = (self.egg.as_ref()?, p - self.a);
        Some(V(q.dot(e.axes[0]) / e.radii[0], q.dot(e.axes[1]) / e.radii[1], q.dot(e.axes[2]) / e.radii[2]))
    }
    /// How far along the bone a point is, 0 to 1.
    pub fn part_way(&self, p: V) -> f32 {
        ((p - self.a).dot(self.along) * self.inv).clamp(0.0, 1.0)
    }
    /// The point of its axis next to `p`.
    pub fn axis(&self, p: V) -> V {
        self.a + self.along * self.part_way(p)
    }
    pub fn far(&self, p: V) -> f32 {
        let q = p - self.a;
        if let (Some(b), Some(e)) = (self.block, &self.egg) {
            return b.far(Bone::inner(b, e, q)) * e.radii.iter().fold(f32::MAX, |m, r| m.min(*r));
        }
        if let Some(e) = &self.egg {
            let l = [0, 1, 2].map(|i| q.dot(e.axes[i]) / e.radii[i]);
            let k0 = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
            let g = [0, 1, 2].map(|i| l[i] / e.radii[i]);
            let k1 = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
            return if k1 < 1e-5 { -e.radii[0] } else { k0 * (k0 - 1.0) / k1 };
        }
        if let Some(s) = &self.shell {
            let h = (q.dot(self.along) * self.inv).clamp(0.0, 1.0);
            let (r, q) = (self.ra + (self.rb - self.ra) * h, q - self.along * h);
            let y = q.dot(s.front);
            let x = (q - s.front * y).len();
            let out = oval(x, y, r, r / s.flat);
            if out > 2.0 {
                return out;
            }
            // What is carved out, with a round edge.
            return -melt(-out, s.cut(x, y, r, h), 1.1);
        }
        if self.long == 0.0 {
            return if self.ra >= self.rb { q.len() - self.ra } else { (q - self.along).len() - self.rb };
        }
        // Two balls and the cone that touches both: no crease where they meet.
        let y = q.dot(self.along) * self.inv * self.long;
        let x = (q.dot(q) - y * y).max(0.0).sqrt();
        // Where the slanted way to the cone begins.
        let k = y * self.rise - x * self.slope;
        if k < 0.0 {
            hyp(x, y) - self.ra
        } else if k > self.long * self.rise {
            hyp(x, y - self.long) - self.rb
        } else {
            x * self.rise + y * self.slope - self.ra
        }
    }
    /// How far around it others feel it.
    fn reach(&self) -> f32 {
        if (1..LOOSE).contains(&self.limb) && self.ra > 3.0 {
            JOINT
        } else {
            self.soft
        }
    }
    /// How far around it it gets darker. What one wears throws a soft shadow on what is beside it, and that must not end all of a sudden.
    fn shades(&self) -> f32 {
        if self.limb >= CLOTH {
            SHADE
        } else {
            0.0
        }
    }
    /// Not nearer than this to a point of the picture.
    fn flat_far(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (x - self.a.0, y - self.a.1);
        if self.block.is_some() {
            return hyp((dx.abs() - self.half.0).max(0.0), (dy.abs() - self.half.1).max(0.0));
        }
        let l = self.along.0 * self.along.0 + self.along.1 * self.along.1;
        let h = if l < 1e-4 { 0.0 } else { ((dx * self.along.0 + dy * self.along.1) / l).clamp(0.0, 1.0) };
        hyp(dx - self.along.0 * h, dy - self.along.1 * h) - self.ra.max(self.rb)
    }
}

/// The lower of two, with a round corner where they meet.
fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
/// How softly a limb melts into the trunk.
const JOINT: f32 = 5.0;
/// How far around something to wear it gets darker.
const SHADE: f32 = 10.0;
/// Limbs from this one on are no part of the body: they touch it, and do not melt into it.
pub const LOOSE: u8 = 6;
/// How much they shine by themselves.
const GLINT: f32 = 0.3;
/// And from this one on it is something to wear. That does not shine, and has clean seams.
pub const CLOTH: u8 = 9;
/// Over how much of the surface the colour of one bone goes over into that of the next.
fn seam(limb: u8) -> f32 {
    if limb < CLOTH {
        1.6
    } else {
        0.45
    }
}
fn joint(limb: u8) -> f32 {
    if limb < LOOSE {
        JOINT
    } else {
        0.01
    }
}

/// How far a point is from the surface.
pub fn field(bones: &[Bone], p: V) -> f32 {
    felt(bones, p, |_, _| {})
}
/// The same, and `each` hears of every bone and how far it is.
fn felt<'a>(bones: &'a [Bone], p: V, mut each: impl FnMut(&'a Bone, f32)) -> f32 {
    let (mut trunk, mut out, mut limb, mut own) = (1e3f32, 1e3f32, 0u8, 1e3f32);
    for b in bones {
        let d = b.far(p);
        each(b, d);
        if b.limb == 0 {
            trunk = melt(trunk, d, b.soft);
        } else if b.limb == limb {
            own = melt(own, d, b.soft);
        } else {
            if limb != 0 {
                out = out.min(melt(trunk, own, joint(limb)));
            }
            (limb, own) = (b.limb, d);
        }
    }
    if limb != 0 {
        out = out.min(melt(trunk, own, joint(limb)));
    }
    out.min(trunk)
}

fn stir(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h = (h ^ h >> 13).wrapping_mul(0x5bd1_e995);
    h ^ h >> 15
}
fn hash(x: i32, y: i32, z: i32) -> f32 {
    (stir(x, y, z) & 0xffff) as f32 / 65535.0
}
/// Locks of standing hair, about one wide: pointed, each with a place and a length of its own. How high they are here, 0 to 1.
fn locks(q: V) -> f32 {
    let [x, y, z] = [q.0 - 0.5, q.1 - 0.5, q.2 - 0.5].map(below);
    let mut high = 0.0f32;
    for i in 0..8 {
        let (x, y, z) = (x + (i & 1), y + (i >> 1 & 1), z + (i >> 2));
        let h = stir(x, y, z);
        let part = |s: u32| (h >> s & 255) as f32 / 255.0 * 0.7 + 0.15;
        let d = (q - V(x as f32 + part(0), y as f32 + part(8), z as f32 + part(16))).len();
        let long = 0.66 + (h >> 24) as f32 / 750.0;
        high = high.max(long * (1.0 - d / 0.86));
    }
    high
}
/// Smooth chance in space, 0 to 1.
pub fn noise(p: V) -> f32 {
    let [x, y, z] = [p.0, p.1, p.2].map(below);
    let [u, v, w] = [p.0 - x as f32, p.1 - y as f32, p.2 - z as f32].map(|t| t * t * (3.0 - 2.0 * t));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let row = |y, z| l(hash(x, y, z), hash(x + 1, y, z), u);
    l(l(row(y, z), row(y + 1, z), v), l(row(y, z + 1), row(y + 1, z + 1), v), w)
}

/// What covers the solid.
pub trait Skin: Sync {
    /// The colour of `part` at `p`, where the surface looks along `n`.
    fn colour(&self, b: &Bone, p: V) -> Rgb;
    /// Eyes and the like, drawn over the colour; the second says how much it shines by itself.
    fn face(&self, p: V, under: Rgb) -> (Rgb, f32);
    /// Where the hair grows out of the skin whose lock is at `p`, `d` above it, in a space that moves with the body; and how long it is there, 0 to 1.
    /// Two kinds may grow in one place.
    fn comb(&self, _: &Bone, p: V, _: f32) -> [(V, f32); 2] {
        [(p, 0.0); 2]
    }
}

pub struct Scene<'a> {
    /// Ordered by limb.
    pub bones: &'a [Bone],
    /// Dots of the screen to one unit.
    pub scale: f32,
    /// The origin, in dots from the corner of the target.
    pub at: (f32, f32),
    /// How much the surface is ruffled.
    pub fur: f32,
    /// How far the hair stands up, and how much of that at most on each part, 0 to 1. Hair keeps away from parts with 0, but not from those below it.
    pub bristle: f32,
    pub stands: fn(u8) -> f32,
    /// Only these parts show below y = 0.
    pub over_edge: Option<fn(u8) -> bool>,
}
/// Where on the picture one looks, and from which depth on.
type Ray = (f32, f32, f32);
/// The colour found there, and how deep it lies.
type Seen = ([f32; 4], f32);
impl Scene<'_> {
    /// How far around a bone there is something to see.
    fn around(&self, b: &Bone) -> f32 {
        // Where two of them melt together the surface is outside of both, by up to a quarter of how softly they do.
        self.fur + self.bristle * (self.stands)(b.part).max(0.0) + 1.5 / self.scale + b.reach() * 0.25
    }
    /// How far around it it has to be known. Cloth holds down hair that would stand high above it.
    fn felt_from(&self, b: &Bone) -> f32 {
        let held = if b.limb >= CLOTH && self.bristle > 0.05 { self.bristle + 4.0 } else { 0.0 };
        b.reach().max(self.around(b)).max(held)
    }
}
/// Premultiplied blue, green, red, alpha, and where its corner goes.
#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub x: i32,
    pub y: i32,
    pub w: usize,
    pub h: usize,
    pub dots: Vec<u8>,
}

pub fn render(s: &Scene, skin: &impl Skin) -> Picture {
    #[cfg(target_arch = "x86_64")]
    let wide = wide::can();
    #[cfg(not(target_arch = "x86_64"))]
    let wide = false;
    render_as(s, skin, wide)
}
/// With many looks at once, or one by one.
pub fn render_as(s: &Scene, skin: &impl Skin, wide: bool) -> Picture {
    if s.bones.is_empty() {
        return Picture { w: 1, h: 1, dots: vec![0; 4], ..Picture::default() };
    }
    // Hair that stands is looked at one by one.
    let wide = wide && s.bristle <= 0.05;
    // Hair stands only where there is any.
    let around = |b: &Bone| s.around(b);
    let reach = s.bones.iter().map(around).fold(0.0, f32::max);
    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for b in s.bones {
        for (p, r) in [(b.a, b.ra), (b.a + b.along, b.rb)] {
            lo = (lo.0.min(p.0 - r), lo.1.min(p.1 - r));
            hi = (hi.0.max(p.0 + r), hi.1.max(p.1 + r));
        }
    }
    let x0 = (s.at.0 + (lo.0 - reach) * s.scale).floor() as i32;
    let y0 = (s.at.1 - (hi.1 + reach) * s.scale).floor() as i32;
    let w = ((s.at.0 + (hi.0 + reach) * s.scale).ceil() as i32 - x0).clamp(1, 4000) as usize;
    let h = ((s.at.1 - (lo.1 - reach) * s.scale).ceil() as i32 - y0).clamp(1, 4000) as usize;
    let mut dots = vec![0u8; w * h * 4];
    // Edges get a few looks at each dot, also where one thing lies on another: nothing is jagged, at no size.
    // No two of them are above or beside each other, so that an edge that is nearly straight goes over just as softly.
    let fine = s.scale * 2.0;
    let few = [(0.375, 0.125), (0.875, 0.375), (0.125, 0.625), (0.625, 0.875)];
    let many = [(0.5625, 0.0625), (0.1875, 0.1875), (0.8125, 0.3125), (0.4375, 0.4375), (0.0625, 0.5625), (0.6875, 0.6875), (0.3125, 0.8125), (0.9375, 0.9375)];
    // Where only the colour changes, and in small pictures, a few will do.
    let looks = |edge: bool| if edge && s.scale >= 1.3 { &many[..] } else { &few[..] };
    // Squares about as large as a paw: few bones matter to each of them.
    let tile = ((s.scale * 12.0).round() as usize).clamp(4, 16);
    let strips: Vec<_> = dots.chunks_mut(w * 4 * tile).enumerate().collect();
    // A large picture is worth a few threads.
    let hands = if w * h > if s.bristle > 0.05 { 6_000 } else { 30_000 } { 4 } else { 1 };
    let strip = |(row, dots): (usize, &mut [u8])| {
        let (mut near, mut paws, mut line, mut dark): (Vec<Bone>, Vec<Bone>, Vec<Bone>, Vec<Bone>) = (vec![], vec![], vec![], vec![]);
        let (mut rays, mut seen): (Vec<Ray>, Vec<Seen>) = (vec![], vec![]);
        let ty = row * tile;
        let high = tile.min(h - ty);
        // What one look at the middle of each dot finds, with one row more above and below.
        let mut middle = vec![([0.0f32; 4], f32::MIN); w * (high + 2)];
        for pass in 0..2 {
            for tx in (0..w).step_by(tile) {
                let broad = tile.min(w - tx);
                let (first, rows) = if pass == 0 { (-1i32, high as i32 + 1) } else { (0, high as i32) };
                // In the second pass only what differs from its neighbours is looked at again.
                // Between hairs everything differs a little, and nobody sees it.
                let much = if s.bristle > 0.05 { 0.24 } else { 0.085 };
                let rough = |x: usize, y: i32| {
                    let at = |x: usize, y: i32| middle[(y + 1) as usize * w + x];
                    let c = at(x, y);
                    let around = [at(x.saturating_sub(1), y), at((x + 1).min(w - 1), y), at(x, y - 1), at(x, y + 1)];
                    let differs = around.iter().any(|o| (0..4).any(|i| (c.0[i] - o.0[i]).abs() > if i == 3 { 0.02 } else { much }));
                    // An edge is where it ends, or where one thing is before another.
                    differs.then(|| around.iter().any(|o| (c.0[3] - o.0[3]).abs() > 0.02 || (c.1 - o.1).abs() > 0.5 + 1.0 / s.scale))
                };
                let again: Vec<(usize, i32, bool)> = if pass == 0 { vec![] } else { (first..rows).flat_map(|y| (tx..tx + broad).map(move |x| (x, y))).filter_map(|(x, y)| Some((x, y, rough(x, y)?))).collect() };
                if pass == 0 || !again.is_empty() {
                    let (cx, cy) = ((x0 as f32 + tx as f32 + tile as f32 / 2.0 - s.at.0) / s.scale, -(y0 as f32 + ty as f32 + tile as f32 / 2.0 - s.at.1) / s.scale);
                    let half = (tile as f32 * 0.71 + 1.0) / s.scale;
                    near.clear();
                    near.extend(s.bones.iter().filter(|b| b.flat_far(cx, cy) < half + s.felt_from(b).max(b.shades())));
                    paws.clear();
                    if let Some(f) = s.over_edge {
                        paws.extend(near.iter().filter(|b| f(b.part)));
                    }
                }
                // From where on the picture, and from which depth on.
                let ray = |x: usize, y: i32, dx: f32, dy: f32, from: f32| ((x0 as f32 + x as f32 + dx - s.at.0) / s.scale, -(y0 as f32 + ty as f32 + y as f32 + dy - s.at.1) / s.scale, from);
                rays.clear();
                seen.clear();
                if pass == 0 {
                    if near.is_empty() {
                        continue;
                    }
                    rays.extend((first..rows).flat_map(|y| (tx..tx + broad).map(move |x| (x, y))).map(|(x, y)| ray(x, y, 0.5, 0.5, f32::MAX)));
                } else {
                    for &(x, y, edge) in &again {
                        // Nothing here is much nearer than what lies around it.
                        let from = (0..3).flat_map(|dy| (x.saturating_sub(1)..(x + 2).min(w)).map(move |x| (dy, x))).fold(f32::MIN, |m, (dy, x)| m.max(middle[(y as usize + dy) * w + x].1))
                            + 1.5
                            + 0.8 / s.scale;
                        rays.extend(looks(edge).iter().map(|(dx, dy)| ray(x, y, *dx, *dy, from)));
                    }
                }
                let below = |py: f32| s.over_edge.is_some() && py < 0.0;
                let mut see = |(px, py, from): (f32, f32, f32)| {
                    let bones = if below(py) { &paws } else { &near };
                    line.clear();
                    dark.clear();
                    let mut hit = false;
                    for b in bones {
                        let d = b.flat_far(px, py);
                        let reach = around(b);
                        hit |= d < reach;
                        if d < s.felt_from(b) {
                            line.push(*b);
                        }
                        if d < s.felt_from(b).max(b.shades()) {
                            dark.push(*b);
                        }
                    }
                    if hit {
                        look(&line, &dark, s, skin, px, py, fine, from)
                    } else {
                        ([0.0; 4], f32::MIN)
                    }
                };
                if wide {
                    #[cfg(target_arch = "x86_64")]
                    {
                        let (mut line, mut i) = (Default::default(), 0);
                        while i < rays.len() {
                            // Those above an edge and those below it do not see the same.
                            let low = below(rays[i].1);
                            let n = rays[i..].iter().take(8).take_while(|r| below(r.1) == low).count();
                            // Whoever says `wide` has asked the processor.
                            unsafe { wide::look8(if low { &paws } else { &near }, s, skin, &rays[i..i + n], fine, &mut line, &mut seen) };
                            i += n;
                        }
                    }
                } else {
                    seen.extend(rays.iter().map(|r| see(*r)));
                }
                if pass == 0 {
                    for (i, c) in seen.iter().enumerate() {
                        middle[i / broad * w + tx + i % broad] = *c;
                    }
                    continue;
                }
                let (mut finer, mut rest) = (again.iter().peekable(), &seen[..]);
                for y in 0..high {
                    for x in tx..tx + broad {
                        let mut c = middle[(y + 1) * w + x].0;
                        if let Some(f) = finer.next_if(|f| (f.0, f.1) == (x, y as i32)) {
                            let (all, others) = rest.split_at(looks(f.2).len());
                            rest = others;
                            c = [0, 1, 2, 3].map(|i| all.iter().map(|f| f.0[i]).sum::<f32>() / all.len() as f32);
                        }
                        let i = (y * w + x) * 4;
                        for (to, from) in [2, 1, 0, 3].into_iter().enumerate() {
                            dots[i + to] = (c[from] * 255.0 + 0.5) as u8;
                        }
                    }
                }
            }
        }
    };
    if hands == 1 {
        strips.into_iter().for_each(strip);
    } else {
        let mut shares: Vec<Vec<_>> = (0..hands).map(|_| vec![]).collect();
        strips.into_iter().for_each(|s| shares[s.0 % hands].push(s));
        std::thread::scope(|t| {
            for share in shares {
                t.spawn(|| share.into_iter().for_each(&strip));
            }
        });
    }
    Picture { x: x0, y: y0, w, h, dots }
}

/// One line of sight, from this depth on: premultiplied red, green, blue, alpha, and the depth where it ends. `dark` is what takes light away there: `bones` and more.
#[allow(clippy::too_many_arguments)]
fn look(bones: &[Bone], dark: &[Bone], s: &Scene, skin: &impl Skin, x: f32, y: f32, fine: f32, from: f32) -> ([f32; 4], f32) {
    let (mut top, mut low) = (f32::MIN, f32::MAX);
    for b in bones {
        let (a, c, r) = (b.a.2, b.a.2 + b.along.2, (if b.block.is_some() { b.half.2 } else { b.ra.max(b.rb) }) + s.fur + s.bristle * (s.stands)(b.part).max(0.0) + 0.5);
        top = top.max(a.max(c) + r);
        low = low.min(a.min(c) - r);
    }
    let fuzzy = s.fur * s.scale > 0.25;
    let bristles = s.bristle > 0.05;
    // Any nearer and it would be seen as an edge.
    let clear = 0.8 / fine + 0.1;
    // The skin; the locks on it; how long they are here; how high they stand; and how far it is to the skin they grow from.
    let hairy = |p: V| {
        let (mut up, mut flat, mut beside, mut own) = (99.0f32, 99.0f32, 99.0f32, None);
        let d = felt(bones, p, |b, far| {
            let stands = (s.stands)(b.part);
            if stands == 0.0 {
                // Cloth holds it down, and a little around it as well.
                flat = flat.min(if b.limb < CLOTH { far } else { far - 3.0 });
            } else if stands < 0.0 {
                beside = beside.min(far);
            } else if far < up {
                (up, own) = (far, Some(b));
            }
        });
        // Shorter and shorter towards a face or a paw, without an edge.
        let there = ((flat - up) / 8.0 + 0.3).clamp(0.0, 1.0);
        let there = there * there * (3.0 - 2.0 * there);
        // An ear that lies on the back is no skin for the hair of the back.
        let base = up + (d - up) * ((beside - up) / 4.0).clamp(0.0, 1.0);
        let Some(b) = own.filter(|b| there > 0.0 && base < s.bristle * (s.stands)(b.part) + 0.5) else { return (d, d, 0.0, 0.0, d) };
        let kinds = skin.comb(b, p, base.max(0.0)).map(|k| (k.0, k.1 * there));
        let long = kinds[0].1.max(kinds[1].1);
        // Above the longest of them there is nothing to look for.
        let high = if long < 0.02 {
            0.0
        } else if base > s.bristle * long + clear {
            long
        } else {
            kinds.iter().filter(|k| k.1 > 0.02).map(|k| k.1 * locks(k.0)).fold(0.0, f32::max)
        };
        let top = base - s.bristle * high;
        if top < d {
            (d, top, long, s.bristle * high, base)
        } else {
            (d, d, if beside < up { 0.0 } else { long }, 0.0, base)
        }
    };
    let solid = |p: V| {
        let d = if bristles { hairy(p).1 } else { field(bones, p) };
        if fuzzy && d < s.fur * 2.0 {
            let bare = bones.iter().filter(|b| b.sleek).map(|b| b.far(p)).fold(3.0, f32::min).max(0.0) / 3.0;
            d + bare * s.fur * (noise(p * 0.45) * 0.7 + noise(p * 0.95) * 0.3 - 0.5) * 1.6
        } else {
            d
        }
    };
    let top = top.min(from);
    let (mut z, mut best, mut at) = (top, f32::MAX, top);
    let hit = 0.12 / fine.max(0.5);
    let least = hit.max(0.06) * 1.5;
    // Enough steps to slip past an edge and still find what is behind it.
    for _ in 0..140 {
        if z < low {
            break;
        }
        let d = solid(V(x, y, z));
        if d < best {
            (best, at) = (d, z);
        }
        if d < hit {
            break;
        }
        // Between steep locks the way is not as free as it looks.
        let free = if bristles && d < s.bristle * 0.7 { 0.5 } else { 0.9 };
        z -= (d * free).max(least);
    }
    if best < hit {
        // The steps are coarse; the surface is not.
        for _ in 0..2 {
            at -= solid(V(x, y, at)) * 0.8;
        }
    }
    let alpha = if best < hit { 1.0 } else { (0.75 - best * fine).clamp(0.0, 1.0) };
    if alpha <= 0.0 {
        return ([0.0; 4], f32::MIN);
    }
    let p = V(x, y, at);
    let e = 0.35;
    let sides = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)];
    let n = if bristles {
        // Each lock catches the light a little; all of them together still look like one round body.
        let (skin, locks) = sides.iter().fold((V::default(), V::default()), |n, k| {
            let (d, h, ..) = hairy(p + *k * e);
            (n.0 + *k * d, n.1 + *k * h)
        });
        (skin.unit() * 0.62 + locks.unit() * 0.38).unit()
    } else {
        sides.iter().fold(V::default(), |n, k| n + *k * field(bones, p + *k * e)).unit()
    };

    // Neighbouring parts share the colour where they meet. The tip of a hair is far from its skin, and still not a part of the ear beside it.
    let hair = if bristles { hairy(p) } else { (0.0, 0.0, 0.0, 0.0, 0.0) };
    let far = |b: &Bone| b.far(p) - if (s.stands)(b.part) > 0.0 { hair.3 } else { 0.0 };
    // But what is loose keeps its colour to itself, and has none where it is below the skin.
    let (body, loose) = bones.split_at(bones.partition_point(|b| b.limb < LOOSE));
    let on_loose = !loose.is_empty() && field(loose, p) < field(body, p);
    let bones_here = if on_loose { loose } else { body };
    // Where bones of a thing have melted together, its surface is higher than any of them: a button on it is no nearer than they are.
    let mut fars: Vec<f32> = bones_here.iter().map(far).collect();
    if on_loose {
        let mut i = 0;
        for own in bones_here.chunk_by(|a, b| a.limb == b.limb) {
            let of = &mut fars[i..i + own.len()];
            let least = of.iter().copied().fold(f32::MAX, f32::min);
            let high = least - own.iter().zip(&*of).fold(1e3, |d, (b, far)| melt(d, *far, b.soft));
            of.iter_mut().for_each(|d| *d -= high);
            i += own.len();
        }
    }
    let nearest = fars.iter().copied().fold(f32::MAX, f32::min);
    let (mut c, mut all, mut glow) = ([0.0; 3], 0.0, 0.0);
    for (b, far) in bones_here.iter().zip(&fars) {
        let w = 1.0 - (far - nearest) / seam(b.limb);
        if w > 0.22 {
            let own = skin.colour(b, p);
            (0..3).for_each(|i| c[i] += own[i] * w * w);
            all += w * w;
            glow += if b.limb < CLOTH { GLINT * w * w } else { 0.0 };
        }
    }
    let c = c.map(|v| v / all.max(1e-4));
    // Down between the locks it is dark, and their tips are light: the less, the flatter they lie.
    let c = if bristles {
        let (_, _, long, _, d) = hair;
        let high = s.bristle * long;
        let tip = (d / high.max(0.5)).clamp(0.0, 1.0);
        c.map(|v| v * (1.0 + (long * 2.2).min(1.0) * (high / 2.6).min(1.0) * (-0.24 + 0.46 * tip)))
    } else {
        c
    };
    let (c, glow) = if on_loose { (c, glow / all.max(1e-4)) } else { skin.face(p, c) };
    let open = (field(dark, p + n * 5.0) / 5.0).clamp(0.0, 1.0);
    (light(c, glow, n, open, alpha), at)
}
/// A big soft lamp up on the left, and less light where parts meet.
fn light(c: Rgb, glow: f32, n: V, open: f32, alpha: f32) -> [f32; 4] {
    let lamp = n.dot(V(-0.46, 0.72, 0.52));
    let day = (0.5 + 0.5 * lamp).powi(2) * (0.55 + 0.45 * open);
    let shade = 0.70 + 0.40 * day;
    // Dark fur would drown in a dark bar: there the light creeps around its outline.
    let dark = (1.0 - (c[0] + c[1] + c[2]) * 0.62).clamp(0.0, 1.0);
    let rim = (1.0 - n.2.max(0.0)).powi(2) * (0.45 + 0.55 * n.dot(V(-0.35, 0.9, 0.2)).max(0.0));
    let gloss = (0.085 + 0.10 * dark) * day * day + (0.04 + 0.34 * dark) * rim * (0.35 + 0.65 * open);
    let c = [0, 1, 2].map(|i| {
        let lit = (c[i] * shade + gloss * (1.0 - c[i] * 0.6)).min(1.0);
        (lit + (c[i] - lit) * glow) * alpha
    });
    [c[0], c[1], c[2], alpha]
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Red;
    impl Skin for Red {
        fn colour(&self, _: &Bone, _: V) -> Rgb {
            [1.0, 0.0, 0.0]
        }
        fn face(&self, _: V, c: Rgb) -> (Rgb, f32) {
            (c, 1.0)
        }
    }
    fn ball() -> Picture {
        let bones = [Bone::new(0, 0, V(0.0, 10.0, 0.0), 10.0, V(0.0, 10.0, 0.0), 10.0, 1.0)];
        render(&Scene { bones: &bones, scale: 2.0, at: (50.0, 80.0), fur: 0.0, bristle: 0.0, stands: |_| 0.0, over_edge: None }, &Red)
    }
    #[test]
    fn a_ball_is_round() {
        let p = ball();
        let dot = |x: i32, y: i32| {
            let i = ((y - p.y) as usize * p.w + (x - p.x) as usize) * 4;
            [p.dots[i], p.dots[i + 1], p.dots[i + 2], p.dots[i + 3]]
        };
        // Its middle is 10 units above the origin.
        assert_eq!(dot(50, 60), [0, 0, 255, 255]);
        assert_eq!(dot(p.x, p.y)[3], 0);
        let area = p.dots.chunks(4).filter(|d| d[3] > 127).count() as f32;
        let round = std::f32::consts::PI * 20.0 * 20.0;
        assert!((area / round - 1.0).abs() < 0.04, "{area} {round}");
    }
    #[test]
    fn limbs_do_not_melt_into_each_other() {
        let at = |x: f32| V(x, 0.0, 0.0);
        let leg = |limb, x| Bone::new(limb, 0, at(x), 4.0, at(x), 4.0, 3.0);
        assert!(field(&[leg(1, -5.0), leg(2, 5.0)], at(0.0)) > 0.9);
        assert!(field(&[leg(0, -5.0), leg(1, 5.0)], at(0.0)) < 0.1);
        // What is loose does not even melt into the trunk.
        assert!(field(&[leg(0, -5.0), leg(LOOSE, 5.0)], at(0.0)) > 0.9);
    }
}
