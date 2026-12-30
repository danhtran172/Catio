//! What there is to know about a food: beside the card, while the pointer is on it. What a whole portion of it gives stands above, and below that how
//! often it is there, and when there is more of it. It never catches a click.
use crate::faces::Area;
use crate::layer::Layer;
use crate::pen::{bx, ink, Align, Ink, Pen, Studio};
use crate::room::{Colours, DARK, FONT, LIGHT};
use crate::sys;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub title: String,
    /// Each with its name and its colour, on the light card and on the dark one.
    pub gives: Vec<(&'static str, i32, [u32; 2])>,
    /// The first line is the one that counts. What never runs out has none.
    pub lines: Vec<String>,
}

pub const WIDE: f32 = 164.0;
/// The shadow around it, and how far it is from the card.
pub const RIM: f32 = 12.0;
pub const GAP: f32 = 8.0;
const PAD: f32 = 14.0;
const HEAD: f32 = 40.0;
const ROW: f32 = 24.0;
const LINE: f32 = 18.0;
const GROWS: f32 = 0.09;

pub fn high(n: &Note) -> f32 {
    let lines = if n.lines.is_empty() { 0.0 } else { 8.0 + 14.0 + n.lines.len() as f32 * LINE };
    HEAD + n.gives.len() as f32 * ROW + lines + 10.0
}
/// Its left and upper side in pixels: at the right of the card, or at its left where there is no room.
fn place(w: &World, card: Area, high: f32) -> (f32, f32) {
    let (k, edge) = (w.k, 4.0 * w.k);
    let right = card.2 + GAP * k;
    let x = if right + WIDE * k <= w.right - edge { right } else { (card.0 - (GAP + WIDE) * k).max(w.left + edge) };
    (x, card.1.min(w.bottom - edge - high * k).max(w.top + edge))
}

pub struct Aside {
    layer: Layer,
    up: f32,
    shown: Option<(Note, bool, f32, (f32, f32))>,
    wanted: bool,
}
impl Aside {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Aside> {
        let mut layer = Layer::new(studio, class, w!("Catio aside"))?;
        layer.let_through(true);
        Ok(Aside { layer, up: 0.0, shown: None, wanted: false })
    }
    /// It comes or goes right now, so pictures have to come quickly.
    pub fn busy(&self) -> bool {
        if self.wanted { self.up < 1.0 } else { self.shown.is_some() }
    }
    pub fn raise(&self) {
        if self.shown.is_some() {
            self.layer.raise();
        }
    }
    pub fn hide(&mut self) {
        (self.up, self.shown, self.wanted) = (0.0, None, false);
        self.layer.hide();
    }
    /// `note` is for what the pointer is on, and `card` where the card is on the desktop.
    pub fn frame(&mut self, dt: f32, note: Option<Note>, card: Area, w: &World) {
        self.wanted = note.is_some();
        self.up = (self.up + if self.wanted { dt } else { -dt } / GROWS).clamp(0.0, 1.0);
        let Some(n) = note.or(self.shown.as_ref().map(|s| s.0.clone())).filter(|_| self.up > 0.0) else {
            if self.shown.is_some() {
                self.hide();
            }
            return;
        };
        let high = high(&n);
        let view = (n, sys::dark(), self.up, place(w, card, high));
        if self.shown.as_ref() == Some(&view) {
            return;
        }
        let first = self.shown.is_none();
        let (n, dark, up, (x, y)) = &view;
        let k = w.k;
        self.layer.solid = *up;
        let px = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
        let done = self.layer.show((x - RIM * k).round() as i32, (y - RIM * k).round() as i32, px(WIDE), px(high), |pen| pen.at(RIM * k, RIM * k, k, |pen| paint(pen, n, *dark)));
        self.shown = done.is_ok().then_some(view);
        if first {
            self.layer.raise();
        }
    }
}

/// Its left upper corner is at 0, 0.
pub fn paint(pen: &Pen, n: &Note, dark: bool) {
    let c: &Colours = if dark { &DARK } else { &LIGHT };
    let high = high(n);
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(-by, 3.0 - by, WIDE + by * 2.0, high + by * 2.0 - 1.0), 14.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(bx(0.0, 0.0, WIDE, high), 14.0, ink(c.card));
    pen.round_edge(bx(0.5, 0.5, WIDE - 1.0, high - 1.0), 13.5, 1.0, ink(c.line));
    let inner = WIDE - 2.0 * PAD;
    // Whatever is too long gets smaller.
    let fit = |s: &str, size: f32, weight: i32, room: f32| size * (room / pen.wide(s, FONT, size, weight as _).max(1.0)).min(1.0);
    pen.text(&n.title, bx(PAD, 9.0, inner + 4.0, 24.0), FONT, fit(&n.title, 14.0, 650, inner), 650, Align::Left, ink(c.text));
    for (i, (name, much, colour)) in n.gives.iter().enumerate() {
        let y = HEAD + i as f32 * ROW;
        pen.oval(PAD + 4.0, y + ROW / 2.0, 4.0, 4.0, ink(colour[dark as usize]));
        pen.text(name, bx(PAD + 16.0, y, inner - 16.0, ROW - 1.0), FONT, 13.0, 400, Align::Left, ink(c.text));
        pen.text(&points(*much), bx(PAD, y, inner, ROW - 1.0), FONT, 13.0, 650, Align::Right, ink(c.text));
    }
    if n.lines.is_empty() {
        return;
    }
    let b = bx(8.0, HEAD + n.gives.len() as f32 * ROW + 8.0, WIDE - 16.0, 14.0 + n.lines.len() as f32 * LINE);
    pen.round_box(b, 9.0, ink(c.track));
    for (i, line) in n.lines.iter().enumerate() {
        let (size, weight, paint) = if i == 0 { (13.0, 650, c.text) } else { (12.0, 400, c.dim) };
        pen.text(line, bx(b.x + 2.0, b.y + 7.0 + i as f32 * LINE, b.w - 4.0, LINE), FONT, fit(line, size, weight, b.w - 12.0), weight as _, Align::Center, ink(paint));
    }
}
/// So many more, or fewer.
fn points(n: i32) -> String {
    if n < 0 { format!("\u{2212}{}", -n) } else { format!("+{n}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    #[test]
    fn it_stands_beside_the_card_and_on_the_screen() {
        let w = sample();
        let k = w.k;
        for (left, top) in [(w.left + 8.0, w.top + 8.0), (w.left + 8.0, w.bottom - 60.0), (w.right - 290.0 * k, w.bottom - 400.0 * k)] {
            let card = (left, top, left + 276.0 * k, top + 230.0 * k);
            let (x, y) = place(&w, card, 180.0);
            assert!(x >= w.left && x + WIDE * k <= w.right && y >= w.top && y + 180.0 * k <= w.bottom, "{card:?} {x} {y}");
            assert!(x >= card.2 || x + WIDE * k <= card.0, "{card:?} {x}");
        }
    }
}
