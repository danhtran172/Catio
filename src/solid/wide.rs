//! Eight lines of sight at once, for processors that can do that. It finds the same as `look`, in a fraction of the time.
use super::*;
use std::arch::x86_64::*;
use std::ops::{BitAnd, Div, Neg};

/// Can this processor do it?
pub fn can() -> bool {
    is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma")
}

// Everything in here only ever runs inside of functions with AVX2, into which all of these melt.
#[derive(Clone, Copy)]
struct F(__m256);
#[inline(always)]
fn of(v: f32) -> F {
    F(unsafe { _mm256_set1_ps(v) })
}
macro_rules! op {
    ($t:ident $f:ident $how:ident) => {
        impl $t for F {
            type Output = F;
            #[inline(always)]
            fn $f(self, o: F) -> F {
                F(unsafe { $how(self.0, o.0) })
            }
        }
    };
}
op!(Add add _mm256_add_ps);
op!(Sub sub _mm256_sub_ps);
op!(Mul mul _mm256_mul_ps);
op!(Div div _mm256_div_ps);
op!(BitAnd bitand _mm256_and_ps);
impl Neg for F {
    type Output = F;
    #[inline(always)]
    fn neg(self) -> F {
        of(0.0) - self
    }
}
impl F {
    #[inline(always)]
    fn new(v: &[f32; 8]) -> F {
        F(unsafe { _mm256_loadu_ps(v.as_ptr()) })
    }
    #[inline(always)]
    fn all(self) -> [f32; 8] {
        let mut v = [0.0; 8];
        unsafe { _mm256_storeu_ps(v.as_mut_ptr(), self.0) };
        v
    }
    #[inline(always)]
    fn min(self, o: F) -> F {
        F(unsafe { _mm256_min_ps(self.0, o.0) })
    }
    #[inline(always)]
    fn max(self, o: F) -> F {
        F(unsafe { _mm256_max_ps(self.0, o.0) })
    }
    #[inline(always)]
    fn part(self) -> F {
        self.max(of(0.0)).min(of(1.0))
    }
    #[inline(always)]
    fn sqrt(self) -> F {
        F(unsafe { _mm256_sqrt_ps(self.0) })
    }
    #[inline(always)]
    fn abs(self) -> F {
        F(unsafe { _mm256_andnot_ps(_mm256_set1_ps(-0.0), self.0) })
    }
    /// Where it is less: a mask.
    #[inline(always)]
    fn below(self, o: F) -> F {
        F(unsafe { _mm256_cmp_ps::<_CMP_LT_OQ>(self.0, o.0) })
    }
    /// Of a mask: this where it is set, and that where it is not.
    #[inline(always)]
    fn pick(self, this: F, that: F) -> F {
        F(unsafe { _mm256_blendv_ps(that.0, this.0, self.0) })
    }
    /// This mask without that one.
    #[inline(always)]
    fn but(self, o: F) -> F {
        F(unsafe { _mm256_andnot_ps(o.0, self.0) })
    }
    #[inline(always)]
    fn any(self) -> bool {
        self.bits() != 0
    }
    #[inline(always)]
    fn bits(self) -> i32 {
        unsafe { _mm256_movemask_ps(self.0) }
    }
}

#[derive(Clone, Copy)]
struct V8(F, F, F);
#[inline(always)]
fn same(v: V) -> V8 {
    V8(of(v.0), of(v.1), of(v.2))
}
impl V8 {
    #[inline(always)]
    fn dot(self, o: V8) -> F {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    #[inline(always)]
    fn plus(self, o: V8) -> V8 {
        V8(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
    #[inline(always)]
    fn less(self, o: V8) -> V8 {
        V8(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    #[inline(always)]
    fn times(self, k: F) -> V8 {
        V8(self.0 * k, self.1 * k, self.2 * k)
    }
    #[inline(always)]
    fn len(self) -> F {
        self.dot(self).sqrt()
    }
}

#[inline(always)]
fn hyp8(x: F, y: F) -> F {
    (x * x + y * y).sqrt()
}
#[inline(always)]
fn melt8(a: F, b: F, k: f32) -> F {
    let h = (of(k) - (a - b).abs()).max(of(0.0));
    a.min(b) - h * h * of(0.25 / k)
}
#[inline(always)]
fn oval8(x: F, y: F, a: F, b: F) -> F {
    let (u, v) = (x / a, y / b);
    let (k0, k1) = (hyp8(u, v), hyp8(u / a, v / b));
    k1.below(of(1e-5)).pick(-a.min(b), k0 * (k0 - of(1.0)) / k1)
}

/// `Block::far`.
#[target_feature(enable = "avx2,fma")]
fn block8(b: &Block, p: V8) -> F {
    let per = 1.0 / b.step;
    // The first of two points on each side, how far it is on the way to the next, and how far outside.
    let axis = |v: F, lo: f32, n: usize| {
        let q = (v - of(lo)) * of(per);
        let c = q.max(of(0.0)).min(of((n - 1) as f32));
        let first = _mm256_min_epi32(_mm256_cvttps_epi32(c.0), _mm256_set1_epi32(n as i32 - 2));
        (first, c - F(_mm256_cvtepi32_ps(first)), q - c)
    };
    let ((x, u, ox), (y, v, oy), (z, w, oz)) = (axis(p.0, b.lo.0, b.n[0]), axis(p.1, b.lo.1, b.n[1]), axis(p.2, b.lo.2, b.n[2]));
    let row = _mm256_set1_epi32(b.n[0] as i32);
    let side = _mm256_set1_epi32((b.n[0] * b.n[1]) as i32);
    let at = _mm256_add_epi32(x, _mm256_add_epi32(_mm256_mullo_epi32(y, row), _mm256_mullo_epi32(z, side)));
    // Two neighbours are read at once: each is half as wide as what is fetched. `far` has one more at its end for that.
    let two = |i: __m256i| {
        let g = unsafe { _mm256_i32gather_epi32::<2>(b.far.as_ptr().cast(), i) };
        let (a, c) = (F(_mm256_cvtepi32_ps(_mm256_srai_epi32::<16>(_mm256_slli_epi32::<16>(g)))), F(_mm256_cvtepi32_ps(_mm256_srai_epi32::<16>(g))));
        a + (c - a) * u
    };
    let four = |i: __m256i| {
        let a = two(i);
        a + (two(_mm256_add_epi32(i, row)) - a) * v
    };
    let a = four(at);
    let d = (a + (four(_mm256_add_epi32(at, side)) - a) * w) * of(crate::cloth::FAR / 32767.0);
    let out = V8(ox, oy, oz).len() * of(b.step);
    d.max(out).min(d + out).max(d - out)
}

/// `Bone::far`.
#[inline(always)]
fn far8(b: &Bone, p: V8) -> F {
    let q = p.less(same(b.a));
    if let (Some(k), Some(e)) = (b.block, &b.egg) {
        let l = |i: usize, m: f32| q.dot(same(e.axes[i])) * of(1.0 / e.radii[i]) + of(m);
        let far = unsafe { block8(k, V8(l(0, k.middle.0), l(1, k.middle.1), l(2, k.middle.2))) };
        return far * of(e.radii.iter().fold(f32::MAX, |m, r| m.min(*r)));
    }
    if let Some(e) = &b.egg {
        let l = |i: usize| q.dot(same(e.axes[i])) * of(1.0 / e.radii[i]);
        let l = V8(l(0), l(1), l(2));
        let g = V8(l.0 * of(1.0 / e.radii[0]), l.1 * of(1.0 / e.radii[1]), l.2 * of(1.0 / e.radii[2]));
        let (k0, k1) = (l.len(), g.len());
        return k1.below(of(1e-5)).pick(of(-e.radii[0]), k0 * (k0 - of(1.0)) / k1);
    }
    let along = same(b.along);
    if let Some(s) = &b.shell {
        let h = (q.dot(along) * of(b.inv)).part();
        let (r, q) = (of(b.ra) + of(b.rb - b.ra) * h, q.less(along.times(h)));
        let front = same(s.front);
        let y = q.dot(front);
        let x = q.less(front.times(y)).len();
        let thin = r * of(1.0 / s.flat);
        let out = oval8(x, y, r, thin);
        let near = out.below(of(2.0));
        if !near.any() {
            return out;
        }
        let end = ((h - of(0.62)) * of(1.0 / 0.30)).part();
        let cut = oval8(x, y - thin * (of(1.05) + of(0.9) * end * end), r * of(0.72), thin * of(1.20));
        return near.pick(-melt8(-out, cut, 1.1), out);
    }
    if b.long == 0.0 {
        return if b.ra >= b.rb { q.len() - of(b.ra) } else { q.less(along).len() - of(b.rb) };
    }
    let y = q.dot(along) * of(b.inv * b.long);
    let x2 = (q.dot(q) - y * y).max(of(0.0));
    let x = x2.sqrt();
    let k = y * of(b.rise) - x * of(b.slope);
    let (first, last) = (k.below(of(0.0)), of(b.long * b.rise).below(k));
    let side = x * of(b.rise) + y * of(b.slope) - of(b.ra);
    if !(first.any() || last.any()) {
        return side;
    }
    let over = y - of(b.long);
    first.pick((x2 + y * y).sqrt() - of(b.ra), last.pick((x2 + over * over).sqrt() - of(b.rb), side))
}

/// `field`.
#[target_feature(enable = "avx2,fma")]
fn field8(bones: &[&Bone], p: V8) -> F {
    let (mut trunk, mut out, mut limb, mut own) = (of(1e3), of(1e3), 0u8, of(1e3));
    for b in bones {
        let d = far8(b, p);
        if b.limb == 0 {
            trunk = melt8(trunk, d, b.soft);
        } else if b.limb == limb {
            own = melt8(own, d, b.soft);
        } else {
            if limb != 0 {
                out = out.min(melt8(trunk, own, joint(limb)));
            }
            (limb, own) = (b.limb, d);
        }
    }
    if limb != 0 {
        out = out.min(melt8(trunk, own, joint(limb)));
    }
    out.min(trunk)
}

/// `noise`.
#[target_feature(enable = "avx2,fma")]
fn noise8(p: V8) -> F {
    {
        let one = _mm256_set1_epi32(1);
        // A corner of the cell, how far into it this is, and what the numbers of both corners are multiplied to.
        let axis = |v: F, by: u32| {
            let low = _mm256_floor_ps(v.0);
            let t = v - F(low);
            let (i, by) = (_mm256_cvttps_epi32(low), _mm256_set1_epi32(by as i32));
            ([_mm256_mullo_epi32(i, by), _mm256_mullo_epi32(_mm256_add_epi32(i, one), by)], t * t * (of(3.0) - of(2.0) * t))
        };
        let ((x, u), (y, v), (z, w)) = (axis(p.0, 0x8da6_b343), axis(p.1, 0xd816_3841), axis(p.2, 0xcb1a_b31f));
        let hash = |x: __m256i, yz: __m256i| {
            let h = _mm256_xor_si256(x, yz);
            let h = _mm256_mullo_epi32(_mm256_xor_si256(h, _mm256_srli_epi32::<13>(h)), _mm256_set1_epi32(0x5bd1_e995));
            let h = _mm256_and_si256(_mm256_xor_si256(h, _mm256_srli_epi32::<15>(h)), _mm256_set1_epi32(0xffff));
            F(_mm256_cvtepi32_ps(h)) * of(1.0 / 65535.0)
        };
        let row = |yz: __m256i| {
            let a = hash(x[0], yz);
            a + (hash(x[1], yz) - a) * u
        };
        let side = |z: __m256i| {
            let a = row(_mm256_xor_si256(y[0], z));
            a + (row(_mm256_xor_si256(y[1], z)) - a) * v
        };
        let a = side(z[0]);
        a + (side(z[1]) - a) * w
    }
}

/// The surface with its fur, as `solid` in `look`.
#[target_feature(enable = "avx2,fma")]
fn solid8(bones: &[&Bone], sleek: &[&Bone], fur: f32, fuzzy: bool, p: V8) -> F {
    let d = field8(bones, p);
    if fuzzy {
        let near = d.below(of(fur * 2.0));
        if near.any() {
            let bare = sleek.iter().fold(of(3.0), |m, b| m.min(far8(b, p))).max(of(0.0)) * of(1.0 / 3.0);
            let rough = noise8(p.times(of(0.45))) * of(0.7) + noise8(p.times(of(0.95))) * of(0.3) - of(0.5);
            return near.pick(d + bare * rough * of(fur * 1.6), d);
        }
    }
    d
}

/// What is on the way: all of it, what is sleek, and that and what only takes light away.
pub type Line<'a> = [Vec<&'a Bone>; 3];
/// Up to eight looks. `line` is only lent, so that not every look needs a new one.
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "avx2,fma")]
pub fn look8<'a, S: Skin>(all: &'a [Bone], s: &Scene, skin: &S, rays: &[Ray], fine: f32, [line, sleek, dark]: &mut Line<'a>, out: &mut Vec<Seen>) {
    let nothing = ([0.0; 4], f32::MIN);
    let n = rays.len();
    let mut at = [[0.0f32; 8]; 3];
    for i in 0..8 {
        let r = rays[i.min(n - 1)];
        (at[0][i], at[1][i], at[2][i]) = r;
    }
    let (x, y, from) = (F::new(&at[0]), F::new(&at[1]), F::new(&at[2]));
    line.clear();
    sleek.clear();
    dark.clear();
    let mut hit = of(0.0);
    let (mut top, mut low) = (of(f32::MIN), of(f32::MAX));
    for b in all {
        // `Bone::flat_far`.
        let (dx, dy) = (x - of(b.a.0), y - of(b.a.1));
        let boxed = b.block.is_some();
        let l = b.along.0 * b.along.0 + b.along.1 * b.along.1;
        let h = if l < 1e-4 { of(0.0) } else { ((dx * of(b.along.0) + dy * of(b.along.1)) * of(1.0 / l)).part() };
        let (beside, thick) = if boxed {
            (hyp8((dx.abs() - of(b.half.0)).max(of(0.0)), (dy.abs() - of(b.half.1)).max(of(0.0))), 0.0)
        } else {
            (hyp8(dx - of(b.along.0) * h, dy - of(b.along.1) * h), b.ra.max(b.rb))
        };
        let d = beside - of(thick);
        let around = s.around(b);
        let felt = d.below(of(b.reach().max(around)));
        if !felt.any() {
            if d.below(of(b.shades())).any() {
                dark.push(b);
            }
            continue;
        }
        dark.push(b);
        line.push(b);
        if b.sleek {
            sleek.push(b);
        }
        let (a, c, r) = (b.a.2, b.a.2 + b.along.2, (if boxed { b.half.2 } else { thick }) + s.fur + 0.5);
        // Over its middle it is as high as it is thick, and lower beside it. What melts together stands out a little.
        let high = if boxed { of(r) } else { (of((r + 2.0) * (r + 2.0)) - beside * beside).max(of(9.0)).sqrt().min(of(r)) };
        top = felt.pick(top.max(of(a.max(c)) + high), top);
        low = felt.pick(low.min(of(a.min(c) - r)), low);
        let close = d.below(of(around));
        hit = F(_mm256_or_ps(hit.0, close.0));
    }
    if !hit.any() {
        return out.extend(std::iter::repeat_n(nothing, n));
    }
    let fuzzy = s.fur * s.scale > 0.25;
    let close = 0.12 / fine.max(0.5);
    let least = of(close.max(0.06) * 1.5);
    let top = top.min(from);
    let (mut z, mut best, mut at) = (top, of(f32::MAX), top);
    let mut goes = hit;
    for _ in 0..140 {
        goes = goes.but(z.below(low));
        if !goes.any() {
            break;
        }
        let d = solid8(line, sleek, s.fur, fuzzy, V8(x, y, z));
        let better = goes & d.below(best);
        (best, at) = (better.pick(d, best), better.pick(z, at));
        goes = goes.but(d.below(of(close)));
        z = goes.pick(z - (d * of(0.9)).max(least), z);
    }
    let found = best.below(of(close));
    if found.any() {
        for _ in 0..2 {
            at = found.pick(at - solid8(line, sleek, s.fur, fuzzy, V8(x, y, at)) * of(0.8), at);
        }
    }
    let alpha = hit & found.pick(of(1.0), (of(0.75) - best * of(fine)).part());
    if !of(0.0).below(alpha).any() {
        return out.extend(std::iter::repeat_n(nothing, n));
    }
    let p = V8(x, y, at);
    let mut way = V8(of(0.0), of(0.0), of(0.0));
    for k in [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)] {
        way = way.plus(same(k).times(field8(line, p.plus(same(k * 0.35)))));
    }
    let way = way.times(of(1.0) / way.len().max(of(1e-6)));
    let open = (field8(dark, p.plus(way.times(of(5.0)))) * of(1.0 / 5.0)).part().all();
    let (alpha, z) = (alpha.all(), at.all());
    let way = [way.0.all(), way.1.all(), way.2.all()];

    // Whose colour it is, bone by bone. Only few of them are near enough.
    // What is loose keeps its colour to itself, and has none where it is below the skin.
    let split = line.partition_point(|b| b.limb < LOOSE);
    let on_loose = if split < line.len() { field8(&line[split..], p).below(field8(&line[..split], p)).bits() } else { 0 };
    let (mut body, mut loose) = (of(f32::MAX), of(f32::MAX));
    let mut far = [of(0.0); 128];
    let few = line.len().min(far.len());
    for (b, to) in line.iter().zip(&mut far) {
        *to = far8(b, p);
    }
    // As in `look`: bones of one thing that have melted together are as near as its surface.
    let mut i = split.min(few);
    while i < few {
        let end = i + line[i..few].partition_point(|b| b.limb == line[i].limb);
        let least = far[i..end].iter().fold(of(f32::MAX), |m, d| m.min(*d));
        let high = least - line[i..end].iter().zip(&far[i..end]).fold(of(1e3), |d, (b, far)| melt8(d, *far, b.soft));
        far[i..end].iter_mut().for_each(|d| *d = *d - high);
        i = end;
    }
    for (b, to) in line.iter().zip(&far) {
        let of_its_kind = if b.limb < LOOSE { &mut body } else { &mut loose };
        *of_its_kind = of_its_kind.min(*to);
    }
    let mut c = [([0.0f32; 3], 0.0f32, 0.0f32); 8];
    for (b, d) in line[..few].iter().zip(&far) {
        let w = of(1.0) - (*d - if b.limb < LOOSE { body } else { loose }) * of(1.0 / seam(b.limb));
        let mut bits = of(0.22).below(w).bits() & if b.limb < LOOSE { !on_loose } else { on_loose };
        let w = w.all();
        while bits != 0 {
            let i = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            if i < n && alpha[i] > 0.0 {
                let own = skin.colour(b, V(rays[i].0, rays[i].1, z[i]));
                let w = w[i] * w[i];
                (0..3).for_each(|k| c[i].0[k] += own[k] * w);
                c[i].1 += w;
                c[i].2 += if b.limb < CLOTH { GLINT * w } else { 0.0 };
            }
        }
    }
    for i in 0..n {
        out.push(if alpha[i] > 0.0 {
            let p = V(rays[i].0, rays[i].1, z[i]);
            let (all, glow) = (c[i].1.max(1e-4), c[i].2);
            let c = c[i].0.map(|v| v / all);
            let (c, glow) = if on_loose >> i & 1 == 1 { (c, glow / all) } else { skin.face(p, c) };
            (light(c, glow, V(way[0][i], way[1][i], way[2][i]), open[i], alpha[i]), z[i])
        } else {
            nothing
        });
    }
}
