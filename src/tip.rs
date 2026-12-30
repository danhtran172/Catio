//! A word about what the pointer rests on: its name, and one line that the picture does not tell. It never catches a click.
use crate::faces::Area;
use crate::layer::Layer;
use crate::pen::{bx, ink, Align, Ink, Pen, Studio};
use crate::room::{Colours, DARK, FONT, LIGHT};
use crate::sheet;
use crate::sys;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Hint {
    /// What it is about, on the desktop.
    pub at: Area,
    pub title: String,
    /// May be empty.
    pub line: String,
}
impl Hint {
    pub fn new(at: Area, title: &str, line: &str) -> Hint {
        Hint { at, title: title.into(), line: line.into() }
    }
}

/// Seconds to rest on something before it comes. Right after another one it is there at once.
const WAITS: f32 = 0.45;
const WARM: f32 = 0.4;
const GROWS: f32 = 0.1;
/// The shadow around it, the tail, and no line is wider than this.
const RIM: f32 = 9.0;
const TAIL: f32 = 6.0;
const WIDE: f32 = 224.0;
const PAD: (f32, f32) = (12.0, 8.0);

/// How large it is without its shadow and its tail.
fn size(studio: &Studio, h: &Hint) -> (f32, f32) {
    let (tw, th) = studio.measure(&h.title, FONT, 12.5, 650, WIDE);
    let (lw, lh) = if h.line.is_empty() { (0.0, 0.0) } else { studio.measure(&h.line, FONT, 12.0, 400, WIDE) };
    ((tw.max(lw) + 1.0).ceil() + 2.0 * PAD.0, (th + lh).ceil() + 2.0 * PAD.1 + if h.line.is_empty() { 0.0 } else { 1.0 })
}
/// Where it goes in pixels: its left and upper side, the middle of the tail from the left, and whether it is above what it is about.
fn place(w: &World, at: Area, (wide, high): (f32, f32)) -> (f32, f32, f32, bool) {
    let k = w.k;
    let (wide, high, edge) = (wide * k, high * k, 6.0 * k);
    let mid = (at.0 + at.2) / 2.0;
    let x = (mid - wide / 2.0).min(w.right - edge - wide).max(w.left + edge);
    let y = at.1 - (TAIL + 2.0) * k - high;
    let above = y >= w.top + edge;
    let y = if above { y } else { at.3 + (TAIL + 2.0) * k };
    (x, y, (mid - x).clamp(16.0 * k, wide - 16.0 * k), above)
}

pub struct Tip {
    layer: Layer,
    studio: Rc<Studio>,
    now: Option<Hint>,
    /// You clicked there: you know what it is.
    known: Option<Hint>,
    wait: f32,
    warm: f32,
    up: f32,
    shown: Option<(Hint, bool, f32)>,
}
impl Tip {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Tip> {
        let mut layer = Layer::new(studio, class, w!("Catio tip"))?;
        layer.let_through(true);
        Ok(Tip { layer, studio: studio.clone(), now: None, known: None, wait: 0.0, warm: 0.0, up: 0.0, shown: None })
    }
    pub fn raise(&self) {
        if self.shown.is_some() {
            self.layer.raise();
        }
    }
    /// It comes or goes right now, so pictures have to come quickly.
    pub fn busy(&self) -> bool {
        self.now.is_some() && self.up < 1.0 || self.now.is_none() && (self.up > 0.0 || self.shown.is_some())
    }
    #[cfg(test)]
    pub fn window(&self) -> windows::Win32::Foundation::HWND {
        self.layer.hwnd
    }
    #[cfg(test)]
    pub fn says(&self) -> Option<&str> {
        self.shown.as_ref().map(|s| s.0.title.as_str())
    }
    pub fn click(&mut self) {
        self.known = self.now.take();
    }
    pub fn hide(&mut self) {
        (self.now, self.shown, self.up, self.warm) = (None, None, 0.0, 0.0);
        self.layer.hide();
    }
    /// `hint` is for what the pointer is on.
    pub fn frame(&mut self, dt: f32, hint: Option<Hint>, w: &World) {
        if self.known.is_some() && self.known != hint {
            self.known = None;
        }
        let hint = hint.filter(|h| self.known.as_ref() != Some(h));
        if hint != self.now {
            self.wait = if self.warm > 0.0 { 0.0 } else { WAITS };
            self.now = hint;
        }
        self.wait -= dt;
        self.warm -= dt;
        let ready = self.now.as_ref().filter(|_| self.wait <= 0.0);
        self.up = (self.up + if ready.is_some() { dt } else { -dt } / GROWS).clamp(0.0, 1.0);
        if ready.is_some() {
            self.warm = WARM;
        }
        let Some(h) = ready.or(self.shown.as_ref().map(|s| &s.0)).cloned().filter(|_| self.up > 0.0) else {
            if self.shown.take().is_some() {
                self.layer.hide();
            }
            return;
        };
        let view = (h, sys::dark(), self.up);
        if self.shown.as_ref() == Some(&view) {
            return;
        }
        let new = self.shown.as_ref().is_none_or(|s| s.0 != view.0);
        let (h, dark, up) = &view;
        let of = size(&self.studio, h);
        let (x, y, tail, above) = place(w, h.at, of);
        let (k, edge) = (w.k, (RIM + TAIL) * w.k);
        let rise = (1.0 - up) * 3.0 * k * if above { 1.0 } else { -1.0 };
        self.layer.solid = *up;
        let px = |u: f32| ((u + 2.0 * (RIM + TAIL)) * k).ceil() as i32;
        let done = self.layer.show((x - edge).round() as i32, (y - edge + rise).round() as i32, px(of.0), px(of.1), |pen| {
            pen.at(edge, edge, k, |pen| paint(pen, h, of, tail / k, above, *dark));
        });
        self.shown = done.is_ok().then_some(view);
        if new {
            self.layer.raise();
        }
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let studio = Studio::new()?;
        let all = [
            Hint::new((0.0, 0.0, 0.0, 0.0), "Ngủ sâu", "Không đói không khát, tới khi bạn gọi dậy"),
            Hint::new((0.0, 0.0, 0.0, 0.0), "Tủ lạnh", "Đang có 3 trên 10 phần"),
            Hint::new((0.0, 0.0, 0.0, 0.0), "Cài đặt", ""),
        ];
        for (dark, back) in [(false, 0x5f8f86), (true, 0x24313a)] {
            sheet::png(&format!("{dir}/tips-{}.png", if dark { "dark" } else { "light" }), 980, 170, 2.0, Some(back), |pen| {
                let mut x = 16.0;
                for (i, h) in all.iter().enumerate() {
                    let of = size(&studio, h);
                    pen.at(x, 16.0, 1.0, |pen| paint(pen, h, of, of.0 / 2.0, i != 1, dark));
                    x += of.0 + 16.0;
                }
            })?;
        }
        Ok(())
    }
}

fn paint(pen: &Pen, h: &Hint, (wide, high): (f32, f32), tail: f32, above: bool, dark: bool) {
    let c: &Colours = if dark { &DARK } else { &LIGHT };
    for i in 0..5 {
        let by = 6.0 - i as f32 * 1.4;
        pen.round_box(bx(-by, 2.0 - by, wide + by * 2.0, high + by * 2.0 - 1.0), 10.0 + by, Ink(0x000000, 0.035));
    }
    // The line around it goes around the tail, too.
    let (base, tip) = if above { (high - 1.0, high + TAIL) } else { (1.0, -TAIL) };
    let point = |by: f32| [(tail - TAIL - by, base), (tail, tip + if above { by } else { -by }), (tail + TAIL + by, base)];
    pen.fill(&point(1.2), ink(c.line));
    pen.round_box(bx(-1.0, -1.0, wide + 2.0, high + 2.0), 11.0, ink(c.line));
    pen.round_box(bx(0.0, 0.0, wide, high), 10.0, ink(c.card));
    pen.fill(&point(0.0), ink(c.card));
    let inner = wide - 2.0 * PAD.0;
    if h.line.is_empty() {
        return pen.text(&h.title, bx(PAD.0, 0.0, inner + 2.0, high), FONT, 12.5, 650, Align::Left, ink(c.text));
    }
    let head = pen.studio.measure(&h.title, FONT, 12.5, 650, WIDE).1;
    pen.text(&h.title, bx(PAD.0, PAD.1, inner + 2.0, head), FONT, 12.5, 650, Align::Left, ink(c.text));
    pen.text(&h.line, bx(PAD.0, PAD.1 + head + 1.0, inner, high - 2.0 * PAD.1 - head - 1.0), FONT, 12.0, 400, Align::Left, ink(c.dim));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    #[test]
    fn it_stays_on_the_screen_and_off_what_it_is_about() {
        let w = sample();
        for at in [(0.0, 1030.0, 40.0, 1070.0), (900.0, 500.0, 960.0, 560.0), (1880.0, 2.0, 1919.0, 30.0)] {
            let (x, y, tail, above) = place(&w, at, (200.0, 60.0));
            let (wide, high) = (200.0 * w.k, 60.0 * w.k);
            assert!(x >= w.left && x + wide <= w.right && y >= w.top, "{at:?} {x} {y}");
            assert!(if above { y + high <= at.1 } else { y >= at.3 }, "{at:?}");
            assert!(tail > 0.0 && tail < wide);
        }
    }
    #[test]
    fn it_waits_and_goes_when_you_click() {
        let w = sample();
        let mut t = Tip::new(&Studio::new().unwrap(), w!("Static")).unwrap();
        let of = |n: &str| Some(Hint::new((500.0, 500.0, 540.0, 540.0), n, ""));
        t.frame(0.2, of("a"), &w);
        assert!(t.up == 0.0 && t.busy());
        (0..5).for_each(|_| t.frame(0.1, of("a"), &w));
        assert!(t.up == 1.0 && !t.busy());
        // The next one is there at once.
        t.frame(0.05, of("b"), &w);
        assert!(t.shown.as_ref().is_some_and(|s| s.0.title == "b"));
        t.click();
        (0..20).for_each(|_| t.frame(0.1, of("b"), &w));
        assert!(t.shown.is_none() && !t.busy());
        // Go away and come back, and it tells you again.
        t.frame(0.1, None, &w);
        (0..8).for_each(|_| t.frame(0.1, of("b"), &w));
        assert!(t.up == 1.0);
    }
}
