//! What was taken away from somebody who had more than the cat can have found. It comes by itself, above the cat, and stays until you have read it.
use crate::coin;
use crate::faces::{self, Area, RIM};
use crate::layer::Layer;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, Studio};
use crate::purse::Notice;
use crate::room::{Colours, DARK, FONT, LIGHT, YARN};
use crate::sheet;
use crate::sys;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;

const WIDE: f32 = 300.0;
const PAD: f32 = 18.0;
const ROW: f32 = 36.0;
const GROWS: f32 = 0.13;

fn title(vi: bool) -> &'static str {
    if vi { "Tài sản phi pháp đã bị thu hồi" } else { "Illegal property seized" }
}
/// What it was.
fn what(n: &Notice, vi: bool) -> &'static str {
    match (n.coins > 0, n.things) {
        (true, true) if vi => "Gồm xu không do mèo tìm được và vật phẩm mua bằng xu đó.",
        (true, true) => "Coins that your cat did not find, and the things bought with them.",
        (false, true) if vi => "Gồm vật phẩm không mua bằng xu mèo tìm được.",
        (false, true) => "Things that were not bought with coins your cat found.",
        (false, false) if vi => "Phát hiện số liệu trong ví bị sửa.",
        (false, false) => "Somebody has changed the numbers in the purse.",
        _ if vi => "Gồm xu không do mèo tìm được.",
        _ => "Coins that your cat did not find.",
    }
}
/// Like 4.980, or 4,980.
fn number(n: u32, vi: bool) -> String {
    let digits = n.to_string();
    let mut all = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            all.push(if vi { '.' } else { ',' });
        }
        all.push(c);
    }
    all
}
/// The lines with a number, and whether that is gone. Of what there was none there is no line.
fn rows(n: &Notice, vi: bool) -> Vec<(&'static str, u32, bool)> {
    let t = |en, viet| if vi { viet } else { en };
    let all = [(t("Illegal coins", "Xu phi pháp"), n.coins, true), (t("Fine, 36%", "Phạt 36%"), n.fine, true), (t("Left", "Còn lại"), n.left, false)];
    all.into_iter().filter(|r| r.1 > 0 || !r.2).collect()
}
/// How high the lines above the numbers are, and all of it.
fn high(studio: &Studio, n: &Notice, vi: bool) -> (f32, f32) {
    let line = studio.measure(what(n, vi), FONT, 13.0, 400, WIDE - 2.0 * PAD).1.ceil();
    let head = 16.0 + 22.0 + 5.0 + line + 12.0;
    (head, head + rows(n, vi).len() as f32 * ROW + 6.0 + 36.0 + PAD)
}
fn button(high: f32) -> Box2 {
    bx(PAD, high - PAD - 36.0, WIDE - 2.0 * PAD, 36.0)
}

type View = (Notice, bool, bool, bool, f32);
pub struct Card {
    layer: Layer,
    studio: Rc<Studio>,
    /// Where it is, from when it came.
    at: Option<(f32, f32)>,
    k: f32,
    high: f32,
    age: f32,
    mouse: (f32, f32),
    shown: Option<View>,
}
impl Card {
    /// `class` is one for windows with buttons on them.
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Card> {
        let layer = Layer::new(studio, class, w!("Catio notice"))?;
        Ok(Card { layer, studio: studio.clone(), at: None, k: 1.0, high: 0.0, age: 0.0, mouse: (-9.0, -9.0), shown: None })
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.layer.hwnd.0 as isize
    }
    pub fn is_open(&self) -> bool {
        self.at.is_some()
    }
    pub fn moving(&self) -> bool {
        self.is_open() && self.age < GROWS
    }
    pub fn raise(&self) {
        if self.is_open() {
            self.layer.raise();
        }
    }
    pub fn hide(&mut self) {
        if self.at.take().is_some() {
            self.layer.hide();
        }
        (self.shown, self.age) = (None, 0.0);
        self.leave();
    }
    #[cfg(test)]
    pub fn window(&self) -> windows::Win32::Foundation::HWND {
        self.layer.hwnd
    }
    /// The middle of the button, in the window.
    #[cfg(test)]
    pub fn middle(&self) -> (i32, i32) {
        let r = button(self.high);
        (((RIM + r.x + r.w / 2.0) * self.k) as i32, ((RIM + r.y + r.h / 2.0) * self.k) as i32)
    }
    fn over(&self) -> bool {
        self.is_open() && button(self.high).has(self.mouse.0, self.mouse.1)
    }
    /// True over the button.
    pub fn mouse(&mut self, x: i32, y: i32) -> bool {
        self.mouse = (x as f32 / self.k - RIM, y as f32 / self.k - RIM);
        self.over()
    }
    pub fn leave(&mut self) {
        self.mouse = (-9.0, -9.0);
    }
    /// A click on it. True if you have read it.
    pub fn press(&self) -> bool {
        self.over()
    }
    /// `by`: where the cat is when it comes. It does not go after it.
    pub fn frame(&mut self, dt: f32, n: Option<Notice>, w: &World, by: Area, vi: bool) {
        let Some(n) = n else { return self.hide() };
        let (head, high) = high(&self.studio, &n, vi);
        let first = !self.is_open();
        // Another screen, or more on it: it finds its place again.
        let at = self.at.filter(|_| self.k == w.k && self.high == high).unwrap_or_else(|| faces::beside(w, by, (WIDE, high)));
        (self.at, self.k, self.high) = (Some(at), w.k, high);
        self.age += dt;
        let part = (self.age / GROWS).min(1.0);
        let view = (n, vi, sys::dark(), self.over(), part);
        if self.shown != Some(view) {
            self.layer.solid = part;
            let (k, up) = (w.k, ((1.0 - part) * 8.0 * w.k).round());
            let px = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
            let done = self.layer.show(at.0 as i32, (at.1 + up) as i32, px(WIDE), px(high), |pen| pen.at(RIM * k, RIM * k, k, |pen| paint(pen, &view, head, high)));
            self.shown = done.is_ok().then_some(view);
        }
        if first {
            self.layer.raise();
        }
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let studio = Studio::new()?;
        let all = [
            Notice { coins: 4980, fine: 4, left: 16, things: true },
            Notice { coins: 999_809, fine: 38, left: 152, things: false },
            Notice { coins: 0, fine: 0, left: 0, things: true },
        ];
        for (dark, vi, back) in [(false, true, 0x5f8f86), (true, false, 0x24313a)] {
            sheet::png(&format!("{dir}/notice-{}.png", if dark { "dark" } else { "light" }), 1510, 450, 1.5, Some(back), |pen| {
                for (i, n) in all.iter().enumerate() {
                    let (head, high) = high(&studio, n, vi);
                    pen.at(20.0 + i as f32 * 328.0, 20.0, 1.0, |pen| paint(pen, &(*n, vi, dark, i == 1, 1.0), head, high));
                }
            })?;
        }
        Ok(())
    }
}

/// Its left upper corner is at 0, 0.
fn paint(pen: &Pen, &(n, vi, dark, on, _): &View, head: f32, high: f32) {
    let c: &Colours = if dark { &DARK } else { &LIGHT };
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(-by, 3.0 - by, WIDE + by * 2.0, high + by * 2.0 - 1.0), 16.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(bx(0.0, 0.0, WIDE, high), 16.0, ink(c.card));
    pen.round_edge(bx(0.5, 0.5, WIDE - 1.0, high - 1.0), 15.5, 1.0, ink(c.line));
    let inner = WIDE - 2.0 * PAD;
    pen.text(title(vi), bx(PAD, 16.0, inner + 2.0, 22.0), FONT, 15.5, 650, Align::Left, ink(c.text));
    pen.text(what(&n, vi), bx(PAD, 43.0, inner, head - 43.0 - 12.0), FONT, 13.0, 400, Align::Left, ink(c.dim));
    let gone = if dark { 0xf09a80 } else { 0xb3402a };
    for (i, (name, much, lost)) in rows(&n, vi).into_iter().enumerate() {
        let y = head + i as f32 * ROW;
        pen.round_box(bx(PAD, y, inner, 1.0), 0.0, ink(c.line));
        coin::one(pen, PAD + 8.0, y + ROW / 2.0, 8.0);
        pen.text(name, bx(PAD + 25.0, y, 150.0, ROW), FONT, 13.5, 400, Align::Left, ink(c.text));
        let text = if lost { format!("\u{2212}{}", number(much, vi)) } else { number(much, vi) };
        pen.text(&text, bx(PAD, y, inner, ROW), FONT, 14.0, 650, Align::Right, ink(if lost { gone } else { c.text }));
    }
    let r = button(high);
    pen.round_box(r, 12.0, ink(if on { 0xf7c95a } else { YARN }));
    pen.text(if vi { "Đã hiểu" } else { "Got it" }, bx(r.x, r.y, r.w, r.h - 1.0), FONT, 13.5, 650, Align::Center, ink(0x33240c));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    const SOME: Notice = Notice { coins: 4980, fine: 4, left: 16, things: true };

    #[test]
    fn numbers_are_easy_to_read() {
        assert_eq!([0, 16, 980, 4980, 1_234_567].map(|n| number(n, true)), ["0", "16", "980", "4.980", "1.234.567"]);
        assert_eq!(number(u32::MAX, false), "4,294,967,295");
    }
    #[test]
    fn nothing_is_told_that_did_not_happen() {
        assert_eq!(rows(&SOME, true).len(), 3);
        assert_eq!(rows(&Notice { coins: 0, fine: 0, left: 0, things: true }, true), [("Còn lại", 0, false)]);
        assert!(!what(&Notice { things: false, ..SOME }, true).contains("vật phẩm"));
    }
    #[test]
    fn it_stays_until_you_have_read_it() {
        let w = sample();
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static")).unwrap();
        let by = |x: f32| (x, w.bottom - 160.0, x + 120.0, w.bottom - 20.0);
        c.frame(0.1, None, &w, by(600.0), true);
        assert!(!c.is_open());
        (0..4).for_each(|_| c.frame(0.1, Some(SOME), &w, by(600.0), true));
        let at = c.at.unwrap();
        assert!(c.is_open() && !c.moving() && at.0 >= w.left - RIM * w.k && at.1 >= w.top - RIM * w.k);
        // The cat walks on, and it stays where it is. A click beside the button is none.
        c.frame(0.1, Some(SOME), &w, by(900.0), true);
        assert!(c.at == Some(at) && !c.press() && !c.mouse(40, 40) && !c.press());
        let (x, y) = c.middle();
        assert!(c.mouse(x, y) && c.press());
        c.frame(0.1, None, &w, by(900.0), true);
        assert!(!c.is_open() && !c.press());
    }
}
