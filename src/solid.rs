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
}
impl Bone {
    pub fn new(limb: u8, part: u8, a: V, ra: f32, b: V, rb: f32, soft: f32) -> Bone {
        let along = b - a;
        Bone { a, along, inv: 1.0 / along.dot(along).max(1e-4), ra, rb, soft, limb, part, egg: None }
    }
    pub fn egg(part: u8, at: V, egg: Egg, soft: f32) -> Bone {
        let r = egg.radii.iter().fold(0.0f32, |m, r| m.max(*r));
        Bone { egg: Some(egg), ..Bone::new(0, part, at, r, at, r, soft) }
    }
    pub fn in_limb(self, limb: u8) -> Bone {
        Bone { limb, ..self }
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
        let h = (q.dot(self.along) * self.inv).clamp(0.0, 1.0);
        (q - self.along * h).len() - (self.ra + (self.rb - self.ra) * h)
    }
    /// Not nearer than this to a point of the picture.
    fn flat_far(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (x - self.a.0, y - self.a.1);
        let l = self.along.0 * self.along.0 + self.along.1 * self.along.1;
        let h = if l < 1e-4 { 0.0 } else { ((dx * self.along.0 + dy * self.along.1) / l).clamp(0.0, 1.0) };
        (dx - self.along.0 * h).hypot(dy - self.along.1 * h) - self.ra.max(self.rb)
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
    let f = [p.0.floor(), p.1.floor(), p.2.floor()];
    let [u, v, w] = [p.0 - f[0], p.1 - f[1], p.2 - f[2]].map(|t| t * t * (3.0 - 2.0 * t));
    let [x, y, z] = f.map(|v| v as i32);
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
    let tile = ((s.scale * 5.0).round() as usize).clamp(2, 12);
    let strips: Vec<_> = dots.chunks_mut(w * 4 * tile).enumerate().collect();
    // A large picture is worth a few threads.
    let hands = if w * h > 30_000 { 4 } else { 1 };
    let strip = |(row, dots): (usize, &mut [u8])| {
        let (mut near, mut paws): (Vec<Bone>, Vec<Bone>) = (vec![], vec![]);
        let ty = row * tile;
        for tx in (0..w).step_by(tile) {
            let mid = |t: usize, o: i32, at: f32| (o as f32 + t as f32 + tile as f32 / 2.0 - at) / s.scale;
            let (cx, cy) = (mid(tx, x0, s.at.0), -mid(ty, y0, s.at.1));
            let half = tile as f32 * 0.71 / s.scale;
            near.clear();
            near.extend(s.bones.iter().filter(|b| b.flat_far(cx, cy) < half + reach.max(JOINT)));
            if near.is_empty() {
                continue;
            }
            paws.clear();
            if let Some(f) = s.over_edge {
                paws.extend(near.iter().filter(|b| f(b.part)));
            }
            for y in ty..(ty + tile).min(h) {
                for x in tx..(tx + tile).min(w) {
                    let at = |k: usize| {
                        let o = |i: usize| (i as f32 + 0.5) / n as f32;
                        let px = (x0 as f32 + x as f32 + o(k % n) - s.at.0) / s.scale;
                        let py = -(y0 as f32 + y as f32 + o(k / n) - s.at.1) / s.scale;
                        let bones = if s.over_edge.is_some() && py < 0.0 { &paws } else { &near };
                        look(bones, s, skin, px, py, fine)
                    };
                    let add = |a: [f32; 4], b: [f32; 4]| [0, 1, 2, 3].map(|i| a[i] + b[i]);
                    let mut sum = at(0);
                    let mut looks = 1;
                    if n == 2 {
                        // Two corners that agree speak for the other two.
                        let other = at(3);
                        let same = (0..4).all(|i| (sum[i] - other[i]).abs() < 0.035);
                        (sum, looks) = (add(sum, other), 2);
                        if !same {
                            (sum, looks) = (add(add(sum, at(1)), at(2)), 4);
                        }
                    }
                    let i = ((y - ty) * w + x) * 4;
                    let k = 255.0 / looks as f32;
                    for (to, from) in [2, 1, 0, 3].into_iter().enumerate() {
                        dots[i + to] = (sum[from] * k + 0.5) as u8;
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

/// One line of sight: premultiplied red, green, blue, alpha.
fn look(bones: &[Bone], s: &Scene, skin: &impl Skin, x: f32, y: f32, fine: f32) -> [f32; 4] {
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
            d + s.fur * (noise(p * 0.45) * 0.7 + noise(p * 0.95) * 0.3 - 0.5) * 1.6
        } else {
            d
        }
    };
    let (mut z, mut best, mut at) = (top, f32::MAX, top);
    let hit = 0.12 / fine.max(0.5);
    for _ in 0..56 {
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
        z -= (d * 0.86).max(0.06);
    }
    let alpha = if best < hit { 1.0 } else { (0.75 - best * fine).clamp(0.0, 1.0) };
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let p = V(x, y, at);
    let e = 0.35;
    let n = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)].iter().fold(V::default(), |n, k| n + *k * field(bones, p + *k * e)).unit();

    // Neighbouring parts share the colour where they meet.
    let nearest = bones.iter().map(|b| b.far(p)).fold(f32::MAX, f32::min);
    let (mut c, mut all) = ([0.0; 3], 0.0);
    for b in bones {
        let w = (1.0 - (b.far(p) - nearest) / 1.6).max(0.0);
        if w > 0.0 {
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
