//! The cushion in the cat's own corner. It is there while the cat is near, on whatever the corner has: an island of Smooth,
//! the taskbar of Windows, or the floor. Where Smooth has no island, one comes up below it.
use crate::layer::Layer;
use crate::life::{self, Habits};
use crate::pen::{bx, ink, Ink, Studio};
use crate::sheet;
use crate::sys;
use crate::world::{under, Island, Nest, World};
use std::rc::Rc;
use windows::core::*;

const CUSHION: &[u8] = include_bytes!("../res/bed.png");
/// In units of the cat: half as wide as the cushion, its height, and the row of its picture where it is widest.
const HALF: f32 = 46.0;
const HIGH: f32 = 32.4;
const MIDDLE: f32 = 10.0;
/// The edge of the bar sags below it: half as wide as the hollow, how deep that is, and where all of it ends.
const HOLLOW: f32 = 44.0;
const DEEP: f32 = 13.0;
const ENDS: f32 = 48.0;
/// The far side of the cushion looks over the edge, but only a little. The near side goes down into the bar.
const FAR_SIDE: f32 = 0.5;
/// How far below its middle the paws are.
const PAWS: f32 = 4.0;
/// In units of the interface: what Smooth keeps free around its islands.
const MARGIN: f32 = 8.0;
/// The cat is near, and it is gone.
const NEAR: f32 = 260.0;
const FAR: f32 = 330.0;
/// Seconds to come up, and to go.
const GROWS: f32 = 0.45;
const SINKS: f32 = 0.25;

/// An island of its own in the corner, if nothing is there. `had`: there was one, so do not give up at every touch.
fn pill(w: &World, h: &Habits, had: bool) -> Option<Island> {
    let k = w.k;
    // Panels are not a measure for it.
    let plain = || w.islands.iter().filter(|i| w.floor - i.top < 110.0 * k);
    if w.islands.is_empty() {
        return None;
    }
    let half = (ENDS * h.s + 17.0 * k).max(39.0 * k);
    let (x0, x1) = if h.home_right { (w.right - MARGIN * k - 2.0 * half, w.right - MARGIN * k) } else { (w.left + MARGIN * k, w.left + MARGIN * k + 2.0 * half) };
    let gap = if had { 2.0 } else { 20.0 } * k;
    if w.islands.iter().any(|i| i.x1 > x0 - gap && i.x0 < x1 + gap) {
        return None;
    }
    let mid = (x0 + x1) / 2.0;
    let top = plain().min_by(|a, b| ((a.x0 + a.x1) / 2.0 - mid).abs().total_cmp(&((b.x0 + b.x1) / 2.0 - mid).abs())).map_or(w.floor - 50.0 * k, |i| i.top);
    Some(Island { flat: (x0 + 12.0 * k, x1 - 12.0 * k), ..Island::new(x0, x1, top) })
}
/// Where its lower side is. All islands have the same middle.
fn foot(w: &World, top: f32) -> f32 {
    let highest = w.islands.iter().filter(|i| w.floor - i.top < 110.0 * w.k).map(|i| i.top).fold(top, f32::min);
    highest + w.floor - MARGIN * w.k - top
}
/// The place for this screen. It is the home of the cat, whether the cushion is there or not.
pub fn plan(w: &World, h: &Habits, had: bool) -> Option<Nest> {
    let high = w.floor - w.top;
    if high < (w.bottom - w.top) / 2.0 {
        // The bar is at the top, and there is nothing to lie on below it.
        return None;
    }
    let own = pill(w, h, had);
    let (x, ends) = match own {
        Some(p) => ((p.x0 + p.x1) / 2.0, ENDS * h.s),
        None => {
            // Where the cat would sit, but far enough from the round end for the whole hollow.
            let x = life::home(&World { nest: None, den: None, ..w.clone() }, h);
            let g = w.grounds();
            let flat = g[under(&g, x)].flat;
            let (a, b) = (flat.0.max(w.left), flat.1.min(w.right));
            let ends = (ENDS * h.s).min((b - a) / 2.0 - 4.0 * w.k).max((HOLLOW + 3.0) * h.s);
            let far = ends + 6.0 * w.k;
            (if b - a > 2.0 * far { x.clamp(a + far, b - far) } else { (a + b) / 2.0 }, ends)
        }
    };
    // At the end of the screen there is nothing to sink into, so it lies on top.
    let flat = own.is_none() && w.islands.is_empty() && w.floor >= w.bottom;
    let lift = if flat { DEEP - PAWS } else { -PAWS };
    Some(Nest { x, half: HALF * h.s, lift: lift * h.s, ends, own, up: false, sink: 0.0 })
}

/// Colours of an island from above: its edge, its upper and its lower end.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Skin(u32, u32, u32);
const DARK: Skin = Skin(0x363b36, 0x0f150f, 0x0b120c);
const LIGHT: Skin = Skin(0xffffff, 0xf4f6f4, 0xe9edea);
/// Smooth paints its islands in the colours of the wallpaper, and so does Windows its bar. So ask what is there, beside the
/// place of the cushion. `None`: nothing to ask.
fn skin(w: &World, n: &Nest) -> Option<Skin> {
    let k = w.k;
    let wide = 24.0;
    let part = n.ends + 2.0 * k;
    // The flat part beside the cushion that is the longest, of what it lies on or of the largest island.
    let beside = |a: f32, b: f32| {
        let (l, r) = ((n.x - part).min(b) - a, b - (n.x + part).max(a));
        if l > r {
            (a, l)
        } else {
            (b - wide, r)
        }
    };
    let flat = |i: &&Island| w.floor - i.top < 110.0 * k;
    let island = match n.own {
        Some(_) => w.islands.iter().filter(flat).max_by(|a, b| (a.flat.1 - a.flat.0).total_cmp(&(b.flat.1 - b.flat.0))),
        None => w.islands.iter().find(|i| n.x >= i.x0 && n.x <= i.x1),
    };
    let ((x, room), top, foot) = match island {
        Some(i) => (beside(i.flat.0 + 2.0 * k, i.flat.1 - 2.0 * k), i.top, foot(w, i.top)),
        None if w.islands.is_empty() && w.floor < w.bottom => (beside(w.left, w.right), w.floor, w.bottom),
        None => return None,
    };
    if room < wide {
        return None;
    }
    let row = |y: f32| sys::seen(x as i32, y as i32, wide as i32);
    let (above, below) = (row(top + 4.0 * k)?, row(foot - 4.0 * k)?);
    let parts = |c: u32| [16, 8, 0].map(|b| (c >> b & 255) as i32);
    let rim = if island.is_some() {
        // The rim of an island is thin glass, and what is behind it shows. It is this much lighter than the rest.
        parts(above).map(|v| v + (255 - v) * 16 / 100).into_iter().fold(0, |a, v| a << 8 | v as u32)
    } else {
        // The bar of Windows may have a line at the top, or none.
        let line = row(top)?;
        if parts(line).iter().zip(parts(above)).all(|(a, b)| (a - b).abs() < 50) {
            line
        } else {
            above
        }
    };
    Some(Skin(rim, above, below))
}

/// How far the edge of the bar sags at `x`, as a part of all of it. It leaves the straight edge without a corner.
fn sag(x: f32) -> f32 {
    (1.0 - (x / HOLLOW).powi(2)).max(0.0).powf(1.5)
}
/// The cushion in its hollow: nothing of it below the edge that sags, and the closer to that, the more it turns into the bar.
/// `mid` is the row of the result where it is widest, `deep` the depth of the hollow in dots.
fn sunk(w: usize, h: usize, dots: &[u8], rows: usize, mid: f32, deep: f32, around: u32) -> Vec<u8> {
    let around = [around & 255, around >> 8 & 255, around >> 16 & 255].map(|v| v as f32);
    // One unit in dots.
    let size = w as f32 / (HALF * 2.0);
    let mut out = vec![0; w * rows * 4];
    for (i, d) in out.chunks_mut(4).enumerate() {
        let (col, y) = (i % w, (i / w) as f32 + 0.5 - mid);
        let x = (col as f32 + 0.5 - w as f32 / 2.0) / size;
        // The picture shows it from further above than it is seen here.
        let from = MIDDLE * size + y / if y < 0.0 { FAR_SIDE } else { 1.25 } - 0.5;
        let part = from - from.floor();
        let of = |row: f32, c: usize| if row < 0.0 || row as usize >= h { 0.0 } else { dots[(row as usize * w + col) * 4 + c] as f32 };
        let dot = [0, 1, 2, 3].map(|c| of(from.floor(), c) * (1.0 - part) + of(from.floor() + 1.0, c) * part);
        let left = sag(x) * deep - y;
        let seen = if y > 0.0 { (left + 0.5).clamp(0.0, 1.0) } else { 1.0 };
        let near = (1.0 - left / (deep * 0.8).max(0.1)).clamp(0.0, 1.0) * ((y / size + 3.0) / 6.0).clamp(0.0, 1.0);
        let mix = 0.05 + 0.80 * near.powf(1.6);
        for c in 0..3 {
            d[c] = ((dot[c] * (1.0 - mix) + around[c] * dot[3] / 255.0 * mix) * seen) as u8;
        }
        d[3] = (dot[3] * seen) as u8;
    }
    out
}

/// From 0 to 1, a little too far and back.
fn spring(p: f32) -> f32 {
    if p >= 1.0 {
        1.0
    } else {
        1.0 - (-6.0 * p).exp() * (9.0 * p).cos() * (1.0 - p)
    }
}

pub struct Bed {
    layer: Layer,
    near: bool,
    /// Seconds since the cat went away.
    left: f32,
    /// How much of it is there, and which way that goes.
    grown: f32,
    /// It gives way when the cat lands.
    sink: f32,
    speed: f32,
    skin: Skin,
    /// Seconds until it looks at the colours again.
    stale: f32,
    /// What was painted last, and where.
    at: Option<(Nest, f32, Skin)>,
    /// What is on the screen: it outlives the place for a moment.
    shown: Option<(Nest, f32)>,
    /// The cushion in the size it had last.
    art: (u32, u32, Vec<u8>),
}
impl Bed {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Bed> {
        let mut layer = Layer::new(studio, class, w!("Bed"))?;
        layer.let_through(true);
        Ok(Bed { layer, near: false, left: 0.0, grown: 0.0, sink: 0.0, speed: 0.0, skin: DARK, stale: 0.0, at: None, shown: None, art: (0, 0, vec![]) })
    }
    /// Before the cat turns up there.
    pub fn expect(&mut self) {
        self.near = true;
    }
    pub fn raise(&self) {
        if self.at.is_some() {
            self.layer.raise();
        }
    }
    pub fn hide(&mut self) {
        self.layer.hide();
        self.at = None;
    }
    /// No longer there at all.
    pub fn away(&mut self) {
        self.hide();
        (self.near, self.grown, self.shown, self.sink, self.speed) = (false, 0.0, None, 0.0, 0.0);
    }
    pub fn moving(&self) -> bool {
        self.at.is_some() && (self.sink.abs() > 0.2 || self.speed.abs() > 4.0) || self.grown > 0.0 && self.grown < 1.0
    }
    /// The cat came down here, `hard` from 0 to 1. True if nobody else has to give way.
    pub fn touch(&mut self, w: &World, x: f32, hard: f32) -> bool {
        let Some(n) = w.nest.filter(|n| n.up) else { return false };
        let on = n.own.map_or((x - n.x).abs() <= n.half + 4.0, |p| x >= p.x0 && x <= p.x1);
        if on {
            self.speed += hard * 130.0 * w.k;
        }
        on && n.own.is_some()
    }
    /// Find the place on this screen.
    pub fn look(&mut self, w: &mut World, h: &Habits, wanted: bool) {
        let had = self.shown.is_some_and(|s| s.0.own.is_some());
        w.nest = if wanted { plan(w, h, had) } else { None };
        if let Some(n) = &mut w.nest {
            (n.up, n.sink) = (self.near, self.sink);
        }
    }
    /// Let time go by. `x` is where the cat is.
    pub fn frame(&mut self, dt: f32, x: f32, w: &mut World) {
        let was = self.near;
        match w.nest.map(|n| (n.x - x).abs() / w.k) {
            Some(d) if d < NEAR => (self.near, self.left) = (true, 0.0),
            Some(d) if d < FAR => self.left = 0.0,
            Some(_) => {
                self.left += dt;
                self.near &= self.left < 1.0;
            }
            None => self.near = false,
        }
        // A spring, in small steps.
        for _ in 0..4 {
            let t = (dt / 4.0).min(0.02);
            self.speed += (-self.sink * 420.0 - self.speed * 13.0) * t;
            self.sink += self.speed * t;
        }
        if self.sink.abs() < 0.05 && self.speed.abs() < 1.0 {
            (self.sink, self.speed) = (0.0, 0.0);
        }
        if let Some(n) = &mut w.nest {
            (n.up, n.sink) = (self.near, self.sink);
        }
        let there = w.nest.filter(|n| n.up).map(|n| {
            let under = w.bare(n.x);
            (n, under)
        });
        let moved = |a: &(Nest, f32), b: &(Nest, f32)| (a.0.x - b.0.x).abs() > 3.0 * w.k || a.0.own.is_some() != b.0.own.is_some() || (a.1 - b.1).abs() > 3.0 * w.k;
        // First the old one goes, then the new one comes.
        let going = match (&self.shown, &there) {
            (Some(a), Some(b)) => moved(a, b),
            (Some(_), None) => true,
            _ => false,
        };
        if going {
            self.grown -= dt / SINKS;
            if self.grown <= 0.0 {
                (self.grown, self.shown) = (0.0, None);
                self.hide();
            }
        } else if there.is_some() {
            if self.shown.is_none() || !was {
                self.stale = 0.0;
            }
            self.stale -= dt;
            if let Some((n, _)) = there.filter(|_| self.stale <= 0.0) {
                self.stale = 4.0;
                self.skin = skin(w, &n).unwrap_or(if sys::dark() { DARK } else { LIGHT });
            }
            self.shown = there;
            self.grown = (self.grown + dt / GROWS).min(1.0);
        }
        let Some((n, under)) = self.shown else { return };
        let up = if going { 1.0 - (1.0 - self.grown.max(0.0)).powi(2) } else { spring(self.grown) };
        let now = (Nest { sink: (self.sink * 4.0).round() / 4.0, up: true, ..n }, up, self.skin);
        if self.at == Some(now) {
            return;
        }
        let low = n.own.map_or(under, |p| foot(w, p.top));
        if self.paint(&now.0, under, low, up, w.k).is_ok() {
            self.at = Some(now);
        }
    }
    fn paint(&mut self, n: &Nest, under: f32, foot: f32, up: f32, k: f32) -> Result<()> {
        let s = n.half / HALF;
        // An island comes up with the cushion in it. Without one, the bar sags where it lies.
        let (size, slide) = if n.own.is_some() { (s, (1.0 - up) * (foot - under + HIGH * s + MARGIN * k)) } else { (s * up.max(0.05), 0.0) };
        // On its own island all of it goes down, elsewhere only the hollow gets deeper.
        let (all, only) = if n.own.is_some() { (n.sink, 0.0) } else { (0.0, n.sink.clamp(-s, 7.0 * s)) };
        let (w, h) = ((HALF * 2.0 * size).round().max(1.0) as u32, (HIGH * size).round().max(1.0) as u32);
        if (self.art.0, self.art.1) != (w, h) {
            self.art = (w, h, sheet::picture(CUSHION, w, h)?);
        }
        let rim = 8.0 * k;
        let half = n.own.map_or(n.ends * 1.2, |p| (p.x1 - p.x0) / 2.0);
        let (wide, head) = (2.0 * (half + rim), (HIGH * s + rim).round());
        let (x, y) = ((n.x - wide / 2.0).round(), (under - head + slide + all).round());
        let skin = self.skin;
        let deep = DEEP * size + only;
        // Where it is widest: at the edge, or above it if it cannot sink.
        let middle = head - ((n.lift + PAWS * s) * size / s).round();
        let above = (MIDDLE * FAR_SIDE * size + 2.0).ceil();
        let rows = (above + deep + 2.0).ceil() as usize;
        let dots = sunk(w as usize, h as usize, &self.art.2, rows, above, deep, skin.1);
        let own = n.own.is_some();
        self.layer.show(x as i32, y as i32, wide as i32 + 1, (head + (foot - under).max(deep) + rim) as i32 + 1, |pen| {
            if own {
                let r = bx(rim, head, wide - 2.0 * rim, foot - under);
                for i in 0..5 {
                    let g = (5 - i) as f32 * 1.4 * k;
                    pen.round_box(bx(r.x - g, r.y - g + 2.0 * k, r.w + 2.0 * g, r.h + 2.0 * g), r.h / 2.0 + g, Ink(0x000000, 0.03));
                }
                let whole = r.h / 2.0;
                pen.shade(r, whole, ink(skin.1), ink(skin.2));
                pen.round_edge(bx(r.x + 0.5, r.y + 0.5, r.w - 1.0, r.h - 1.0), whole - 0.5, 1.0, Ink(skin.0, 0.9));
            }
            pen.dots(((wide - w as f32) / 2.0).round() as i32, (middle - above) as i32, w as usize, rows, &dots);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::Mood;
    use crate::world::sample;

    const H: Habits = Habits { s: 0.5, home_right: true, mood: Mood::Normal, hunts: false, kind: 1, guests: false, hides: true };

    #[test]
    fn a_free_corner_gets_an_island() {
        // Both corners of this one are free.
        let w = sample();
        for home_right in [true, false] {
            let h = Habits { home_right, ..H };
            let n = plan(&w, &h, false).unwrap();
            let p = n.own.unwrap();
            assert!(p.x0 >= w.left + 9.9 && p.x1 <= w.right - 9.9 && p.top == 1032.0, "{p:?}");
            assert_eq!(n.x, (p.x0 + p.x1) / 2.0);
            // The cushion lies on the flat part, and so does the cat.
            assert!(n.x - n.half >= p.flat.0 - 0.1 && n.x + n.half <= p.flat.1 + 0.1);
        }
        // Like the others: the highest one goes from 1022 to 1070, so this one ends at 1060.
        assert_eq!(foot(&w, 1032.0), 1060.0);
    }
    #[test]
    fn a_taken_corner_keeps_its_island() {
        let mut w = sample();
        w.islands.push(Island { flat: (1617.0, 1892.0), ..Island::new(1603.0, 1907.0, 1032.0) });
        let n = plan(&w, &H, false).unwrap();
        assert!(n.own.is_none() && n.x + n.ends < 1892.0 - 5.0 && n.x > 1840.0);
        w.nest = Some(Nest { up: true, ..n });
        assert_eq!(w.grounds()[crate::world::under(&w.grounds(), n.x)].y, 1032.0 - n.lift);
        // On a short one it is in the middle.
        let short = World { islands: vec![Island { flat: (1828.0, 1884.0), ..Island::new(1814.0, 1898.0, 1032.0) }], ..sample() };
        let m = plan(&short, &H, false).unwrap();
        assert!(m.x == 1856.0 && m.x + m.ends <= 1884.0 && m.ends > HOLLOW * H.s, "{m:?}");
        // One that comes close takes the place, but does not chase it away at the first touch.
        let near = |x1: f32| World { islands: vec![Island::new(1200.0, x1, 1032.0)], ..sample() };
        let x0 = plan(&sample(), &H, false).unwrap().own.unwrap().x0;
        let at = |x1: f32, had| plan(&near(x1), &H, had).unwrap().own.is_some();
        assert!(!at(x0 - 10.0, false) && at(x0 - 10.0, true) && !at(x0, true) && at(x0 - 40.0, false));
    }
    #[test]
    fn the_cushion_lies_in_it() {
        // White all over, in a hollow of 13 below row 10.
        let (w, h) = (92, 33);
        let d = sunk(w, h, &vec![255; w * h * 4], 26, 10.0, 13.0, 0);
        let at = |x: usize, y: usize| d[(y * w + x) * 4 + 3];
        // Little of it is above the edge, nothing below the hollow, which gets flat towards its ends.
        assert!(at(46, 3) == 0 && at(46, 7) == 255 && at(46, 21) == 255 && at(46, 24) == 0);
        assert!(at(10, 14) == 0 && at(84, 14) == 0 && at(30, 14) == 255);
        // Down there it is nearly the bar.
        let light = |y: usize| d[(y * w + 46) * 4];
        assert!(light(8) > 200 && light(8) > light(16) && light(16) > light(21) && light(21) < 90);
    }
    #[test]
    fn every_taskbar_has_one() {
        let w = World { islands: vec![], floor: 1020.0, ..sample() };
        let n = plan(&w, &H, false).unwrap();
        assert!(n.own.is_none() && n.x + n.ends < w.right && n.x > w.right - 60.0);
        assert!(n.lift < 0.0);
        // At the end of the screen it is not cut off.
        assert!(plan(&World { islands: vec![], ..sample() }, &H, false).unwrap().lift > 0.0);
        // Not under a bar at the top.
        assert_eq!(plan(&World { islands: vec![], floor: 60.0, base: 60.0, ..sample() }, &H, false), None);
    }
}
