//! A soft solid seen from one side: round bones that melt into each other, found by walking along each line of sight.
//! There is no mesh, so nothing creases or tears, whatever the pose.
//!
//! Space as the viewer sees it: x to the right, y up, z towards the eye.
use std::ops::{Add, Mul, Sub};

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
    along: V,
    /// One over the square of its length.
    inv: f32,
    pub ra: f32,
    pub rb: f32,
    /// How softly it melts into what came before it in its limb.
    soft: f32,
    /// Limb 0 is the trunk. The others melt into the trunk, but not into each other.
    limb: u8,
    pub part: u8,
    egg: Option<Egg>,
    shell: Option<Shell>,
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
        Bone { long, slope, rise, a, along, inv: 1.0 / along.dot(along).max(1e-4), ra, rb, soft, limb, part, egg: None, shell: None, span: (0.0, 1.0), sleek: false }
    }
    pub fn egg(part: u8, at: V, egg: Egg, soft: f32) -> Bone {
        let r = egg.radii.iter().fold(0.0f32, |m, r| m.max(*r));
        Bone { egg: Some(egg), ..Bone::new(0, part, at, r, at, r, soft) }
    }
    pub fn sleek(self) -> Bone {
        Bone { sleek: true, ..self }
    }
    pub fn in_limb(self, limb: u8) -> Bone {
        Bone { limb, ..self }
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
        if self.limb > 0 && self.ra > 3.0 {
            JOINT
        } else {
            self.soft
        }
    }
    /// Not nearer than this to a point of the picture.
    fn flat_far(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (x - self.a.0, y - self.a.1);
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

fn field(bones: &[Bone], p: V) -> f32 {
    let (mut trunk, mut out, mut limb, mut own) = (1e3f32, 1e3f32, 0u8, 1e3f32);
    for b in bones {
        let d = b.far(p);
        if b.limb == 0 {
            trunk = melt(trunk, d, b.soft);
        } else if b.limb == limb {
            own = melt(own, d, b.soft);
        } else {
            if limb != 0 {
                out = out.min(melt(trunk, own, JOINT));
            }
            (limb, own) = (b.limb, d);
        }
    }
    if limb != 0 {
        out = out.min(melt(trunk, own, JOINT));
    }
    out.min(trunk)
}

fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h = (h ^ h >> 13).wrapping_mul(0x5bd1_e995);
    ((h ^ h >> 15) & 0xffff) as f32 / 65535.0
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
    /// Only these parts show below y = 0.
    pub over_edge: Option<fn(u8) -> bool>,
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
    let reach = s.fur + 1.5 / s.scale;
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
    // Small pictures get four looks at each dot.
    let n = if s.scale < 1.3 { 2 } else { 1 };
    let fine = s.scale * n as f32;
    // Squares about as large as a paw: few bones matter to each of them.
    let tile = ((s.scale * 12.0).round() as usize).clamp(4, 16);
    let strips: Vec<_> = dots.chunks_mut(w * 4 * tile).enumerate().collect();
    // A large picture is worth a few threads.
    let hands = if w * h > 30_000 { 4 } else { 1 };
    let strip = |(row, dots): (usize, &mut [u8])| {
        let (mut near, mut paws, mut line): (Vec<Bone>, Vec<Bone>, Vec<Bone>) = (vec![], vec![], vec![]);
        let ty = row * tile;
        let high = tile.min(h - ty);
        // What one look at the middle of each dot finds, with one row more above and below.
        let mut middle = vec![([0.0f32; 4], f32::MIN); w * (high + 2)];
        for pass in 0..2 {
            for tx in (0..w).step_by(tile) {
                let wide = tile.min(w - tx);
                let (first, rows) = if pass == 0 { (-1i32, high as i32 + 1) } else { (0, high as i32) };
                // In the second pass only what differs from its neighbours is looked at again.
                let rough = |x: usize, y: i32| {
                    let at = |x: usize, y: i32| middle[(y + 1) as usize * w + x];
                    let c = at(x, y);
                    [at(x.saturating_sub(1), y), at((x + 1).min(w - 1), y), at(x, y - 1), at(x, y + 1)].iter().any(|o| (0..4).any(|i| (c.0[i] - o.0[i]).abs() > if i == 3 { 0.02 } else { 0.085 }))
                };
                let again: Vec<(usize, i32)> = if pass == 0 { vec![] } else { (first..rows).flat_map(|y| (tx..tx + wide).map(move |x| (x, y))).filter(|p| n == 2 && rough(p.0, p.1)).collect() };
                if pass == 0 || !again.is_empty() {
                    let (cx, cy) = ((x0 as f32 + tx as f32 + tile as f32 / 2.0 - s.at.0) / s.scale, -(y0 as f32 + ty as f32 + tile as f32 / 2.0 - s.at.1) / s.scale);
                    let half = (tile as f32 * 0.71 + 1.0) / s.scale;
                    near.clear();
                    near.extend(s.bones.iter().filter(|b| b.flat_far(cx, cy) < half + b.reach().max(reach)));
                    paws.clear();
                    if let Some(f) = s.over_edge {
                        paws.extend(near.iter().filter(|b| f(b.part)));
                    }
                }
                let mut see = |x: usize, y: i32, dx: f32, dy: f32, from: f32| {
                    let px = (x0 as f32 + x as f32 + dx - s.at.0) / s.scale;
                    let py = -(y0 as f32 + ty as f32 + y as f32 + dy - s.at.1) / s.scale;
                    let bones = if s.over_edge.is_some() && py < 0.0 { &paws } else { &near };
                    line.clear();
                    let mut hit = false;
                    for b in bones {
                        let d = b.flat_far(px, py);
                        hit |= d < reach;
                        if d < b.reach().max(reach) {
                            line.push(*b);
                        }
                    }
                    if hit {
                        look(&line, s, skin, px, py, fine, from)
                    } else {
                        ([0.0; 4], f32::MIN)
                    }
                };
                if pass == 0 {
                    if !near.is_empty() {
                        for y in first..rows {
                            for x in tx..tx + wide {
                                middle[(y + 1) as usize * w + x] = see(x, y, 0.5, 0.5, f32::MAX);
                            }
                        }
                    }
                    continue;
                }
                for y in 0..high {
                    for x in tx..tx + wide {
                        let mut c = middle[(y + 1) * w + x].0;
                        if again.contains(&(x, y as i32)) {
                            // Nothing here is much nearer than what lies around it.
                            let from =
                                (0..3).flat_map(|dy| (x.saturating_sub(1)..(x + 2).min(w)).map(move |x| (dy, x))).fold(f32::MIN, |m, (dy, x)| m.max(middle[(y + dy) * w + x].1)) + 1.5 + 0.8 / s.scale;
                            let four = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)].map(|(dx, dy)| see(x, y as i32, dx, dy, from).0);
                            c = [0, 1, 2, 3].map(|i| four.iter().map(|f| f[i]).sum::<f32>() / 4.0);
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

/// One line of sight, from this depth on: premultiplied red, green, blue, alpha, and the depth where it ends.
fn look(bones: &[Bone], s: &Scene, skin: &impl Skin, x: f32, y: f32, fine: f32, from: f32) -> ([f32; 4], f32) {
    let (mut top, mut low) = (f32::MIN, f32::MAX);
    for b in bones {
        let (a, c, r) = (b.a.2, b.a.2 + b.along.2, b.ra.max(b.rb) + s.fur + 0.5);
        top = top.max(a.max(c) + r);
        low = low.min(a.min(c) - r);
    }
    let fuzzy = s.fur * s.scale > 0.25;
    let solid = |p: V| {
        let d = field(bones, p);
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
        z -= (d * 0.9).max(least);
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
    let n = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)].iter().fold(V::default(), |n, k| n + *k * field(bones, p + *k * e)).unit();

    // Neighbouring parts share the colour where they meet.
    let nearest = bones.iter().map(|b| b.far(p)).fold(f32::MAX, f32::min);
    let (mut c, mut all) = ([0.0; 3], 0.0);
    for b in bones {
        let w = 1.0 - (b.far(p) - nearest) / 1.6;
        if w > 0.22 {
            let own = skin.colour(b, p);
            (0..3).for_each(|i| c[i] += own[i] * w * w);
            all += w * w;
        }
    }
    let c = c.map(|v| v / all.max(1e-4));
    let (c, glow) = skin.face(p, c);

    // A big soft lamp up on the left, and less light where parts meet.
    let lamp = n.dot(V(-0.46, 0.72, 0.52));
    let open = (field(bones, p + n * 5.0) / 5.0).clamp(0.0, 1.0);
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
    ([c[0], c[1], c[2], alpha], at)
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
        render(&Scene { bones: &bones, scale: 2.0, at: (50.0, 80.0), fur: 0.0, over_edge: None }, &Red)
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
    }
}
