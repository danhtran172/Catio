//! The paw on the bar, where everything you do for the cat begins.
use crate::layer::Layer;
use crate::pen::{bx, hull, ink, Ink, Pen, Studio};
use crate::sheet;
use crate::sys;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;

/// One place on the bar, and the picture of the paw in it.
const SPOT: f32 = 36.0;
const LARGE: f32 = 20.0;
/// How much of it can be seen while nobody needs it, and when the pointer or its card is there.
const FAINT: f32 = 0.38;
const CLEAR: f32 = 0.92;
/// It asked for something, and has not got it yet.
pub const ASKS: u32 = 0xe9785c;
/// The paw of the cat that is only there to try things out.
const TEST: u32 = 0xf0a63a;

/// The place for the paw: its left side, so that nothing of what is `taken`, from left to right, is in the way.
fn place(left: f32, right: f32, taken: &[(f32, f32)], k: f32) -> f32 {
    let (need, gap) = (SPOT * k, 4.0 * k);
    let mut all: Vec<(f32, f32)> = taken.iter().copied().filter(|t| t.1 > left && t.0 < right).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut free = vec![];
    let mut from = left;
    for (a, b) in all.into_iter().chain([(right, right)]) {
        if a - from >= need + 2.0 * gap {
            free.push((from, a));
        }
        from = from.max(b);
    }
    match free[..] {
        // Everything is on the left, and there may be more of it soon: beside the clock nothing moves.
        [(a, b)] if a > left && b < right => b - gap - need,
        [(a, _), ..] => a + if a > left { gap } else { 8.0 * k },
        [] => left + gap,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    x: i32,
    y: i32,
    k: f32,
    over: bool,
    open: bool,
    /// It waits for something.
    asks: bool,
    dark: bool,
}
pub struct Paw {
    layer: Layer,
    /// Where it is, in pixels: its left side, and the middle of the bar.
    at: Option<(f32, f32)>,
    k: f32,
    dark: bool,
    stale: f32,
    shown: Option<View>,
}
impl Paw {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Paw> {
        Ok(Paw { layer: Layer::new(studio, class, w!("Catio paw"))?, at: None, k: 1.0, dark: true, stale: 0.0, shown: None })
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.layer.hwnd.0 as isize
    }
    #[cfg(test)]
    pub fn window(&self) -> windows::Win32::Foundation::HWND {
        self.layer.hwnd
    }
    /// Also while it cannot be seen: it comes up where it was left, and that must not be behind the bar.
    pub fn raise(&self) {
        self.layer.raise();
    }
    pub fn hide(&mut self) {
        self.layer.hide();
        self.shown = None;
    }
    /// Find the place. `w` is without the playroom, whose floor would pass for an island. `taken`: the buttons of the bar.
    pub fn look(&mut self, w: &World, taken: &[(f32, f32)]) {
        self.k = w.k;
        let mut all = taken.to_vec();
        all.extend(w.islands.iter().map(|i| (i.x0, i.x1)));
        all.extend(w.nest.filter(|n| n.own.is_some()).map(|n| (n.x - n.half, n.x + n.half)));
        let mid = match w.islands.iter().find(|i| w.floor - i.top < 110.0 * w.k) {
            Some(i) => (i.top + crate::nest::foot(w, i.top)) / 2.0,
            None if w.bottom - w.floor > 20.0 * w.k => (w.floor + w.bottom) / 2.0,
            None => w.bottom - 26.0 * w.k,
        };
        let mut x = place(w.left, w.right, &all, w.k);
        if crate::config::testing() {
            // The paw of your own cat is there.
            all.push((x, x + SPOT * w.k));
            x = place(w.left, w.right, &all, w.k);
        }
        self.at = Some((x, mid));
    }
    /// In pixels: the middle of the paw, and what a card over it has to keep clear of.
    pub fn area(&self) -> Option<(f32, f32, f32, f32)> {
        let (x, y) = self.at?;
        let s = SPOT * self.k;
        Some((x, y - s * 0.5, x + s, y + s * 0.5))
    }
    /// Is the pointer there, whatever lies in front of it? That may well be the cat.
    pub fn over(&self) -> bool {
        let p = sys::pointer();
        let (x, y) = (p.0 as f32, p.1 as f32);
        self.shown.and(self.area()).is_some_and(|a| (a.0..a.2).contains(&x) && (a.1..a.3).contains(&y))
    }
    /// Something bright is around it for now. That is not the colour of the bar.
    pub fn keeps(&mut self) {
        self.stale = 4.0;
    }
    #[cfg(test)]
    pub fn dark(&self) -> bool {
        self.dark
    }
    /// `open`: its card is. `asks`: the cat waits for something.
    pub fn frame(&mut self, dt: f32, open: bool, asks: bool) {
        let Some((x, y)) = self.at else { return };
        self.stale -= dt;
        if self.stale <= 0.0 {
            self.stale = 4.0;
            // Dark on a light bar and light on a dark one, whatever paints it: look right beside it.
            let c = sys::seen((x - 3.0 * self.k) as i32, (y - 15.0 * self.k) as i32, 2);
            self.dark = c.map_or_else(sys::dark, |c| (c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255) < 1275);
        }
        let s = SPOT * self.k;
        let view = View { x: x.round() as i32, y: (y - s / 2.0).round() as i32, k: self.k, over: self.over(), open, asks, dark: self.dark };
        if self.shown == Some(view) {
            return;
        }
        let done = self.layer.show(view.x, view.y, s.ceil() as i32, s.ceil() as i32, |pen| pen.at(0.0, 0.0, self.k, |pen| paint(pen, &view)));
        self.shown = done.is_ok().then_some(view);
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let of = |over, open, asks, dark| View { x: 0, y: 0, k: 1.0, over, open, asks, dark };
        for (dark, back) in [(true, 0x1c1f24), (false, 0xe6eaee)] {
            sheet::png(&format!("{dir}/paw-{}.png", if dark { "dark" } else { "light" }), 420, 144, 3.0, Some(back), |pen| {
                for (i, v) in [of(false, false, false, dark), of(true, false, false, dark), of(false, true, true, dark)].iter().enumerate() {
                    pen.at(8.0 + 44.0 * i as f32, 6.0, 1.0, |pen| paint(pen, v));
                }
            })?;
        }
        Ok(())
    }
}

/// A paw, `size` high, around `x`, `y`.
pub fn mark(pen: &Pen, x: f32, y: f32, size: f32, c: Ink) {
    let u = size / 18.0;
    pen.fill(&hull(&[(x, y + 1.6 * u, 3.4 * u), (x - 2.8 * u, y + 5.0 * u, 2.9 * u), (x + 2.8 * u, y + 5.0 * u, 2.9 * u)], 40), c);
    for (dx, dy, r) in [(-7.2, -0.8, 2.1), (-2.8, -5.8, 2.3), (2.8, -5.8, 2.3), (7.2, -0.8, 2.1)] {
        pen.oval(x + dx * u, y + dy * u, r * u, r * 1.3 * u, c);
    }
}
fn paint(pen: &Pen, v: &View) {
    let c = if v.dark { 0xffffff } else { 0x1b1b1b };
    // Almost nothing, but enough to be clicked. Under the pointer the bar lights up, as it does for its own buttons.
    let (back, front) = if v.over || v.open { (0.10, CLEAR) } else { (0.006, FAINT) };
    pen.round_box(bx(1.0, 1.0, SPOT - 2.0, SPOT - 2.0), 5.0, Ink(c, back));
    mark(pen, SPOT / 2.0, SPOT / 2.0 + 0.4, LARGE, if crate::config::testing() { Ink(TEST, CLEAR) } else { Ink(c, front) });
    if v.asks {
        pen.oval(SPOT - 8.0, 8.5, 3.4, 3.4, ink(ASKS));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stands_where_nothing_else_does() {
        let at = |taken: &[(f32, f32)]| place(0.0, 1920.0, taken, 1.0);
        let tray = (1690.0, 1920.0);
        // The buttons in the middle.
        assert_eq!(at(&[(700.0, 1200.0), tray]), 8.0);
        // With the widgets on the left.
        assert_eq!(at(&[(700.0, 1200.0), (4.0, 160.0), tray]), 164.0);
        // The buttons on the left.
        let x = at(&[(0.0, 45.0), (45.0, 90.0), (90.0, 600.0), tray]);
        assert_eq!(x, 1690.0 - 4.0 - 36.0);
        // No room at all, or nobody knows.
        assert_eq!((at(&[(0.0, 1920.0)]), at(&[])), (4.0, 8.0));
        for taken in [vec![(700.0, 1200.0), tray], vec![(4.0, 160.0), (700.0, 1200.0), tray], vec![(0.0, 900.0), tray]] {
            let x = at(&taken);
            assert!(taken.iter().all(|t| x + 36.0 <= t.0 || x >= t.1), "{x} {taken:?}");
        }
    }
}
