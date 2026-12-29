//! The toy box: a small card with all toys, above the playroom, or above the cat while there is no room. Take one out and the card makes room
//! for the game; the one that is out already goes back in.
use crate::faces::{self, Area, Around, RIM};
use crate::layer::Layer;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, Studio};
use crate::room::{Colours, DARK, FONT, ICONS, LIGHT, YARN};
use crate::sheet;
use crate::sys;
use crate::toys::{self, Play, Toy};
use crate::world::World;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Take(Toy),
    Close,
}

const COLS: usize = 3;
const CELL: (f32, f32) = (94.0, 88.0);
/// The title above the toys.
const HEAD: f32 = 48.0;
const WIDE: f32 = 28.0 + COLS as f32 * CELL.0;
const HIGH: f32 = HEAD + Toy::ALL.len().div_ceil(COLS) as f32 * CELL.1 + 12.0;
const CLOSE: Box2 = bx(RIM + WIDE - 42.0, RIM + 10.0, 30.0, 30.0);
/// Seconds until it is all there.
const GROWS: f32 = 0.13;

/// Everything to click: the toys, and last the button that closes the card.
fn spots() -> Vec<(Box2, Pick)> {
    let cell = |i: usize| bx(RIM + 14.0 + (i % COLS) as f32 * CELL.0, RIM + HEAD + (i / COLS) as f32 * CELL.1, CELL.0, CELL.1);
    Toy::ALL.into_iter().enumerate().map(|(i, t)| (cell(i), Pick::Take(t))).chain([(CLOSE, Pick::Close)]).collect()
}
/// The spot after `i` for this key.
fn next(i: usize, key: VIRTUAL_KEY) -> usize {
    let toys = Toy::ALL.len();
    match key {
        VK_LEFT => (i + toys) % (toys + 1),
        VK_RIGHT => (i + 1) % (toys + 1),
        // The button is above the last toy of the first row, and below that of the last one.
        VK_UP if i == toys => toys - 1,
        VK_UP => i.checked_sub(COLS).unwrap_or(toys),
        _ if i == toys => COLS - 1,
        _ if i + COLS < toys => i + COLS,
        _ => toys,
    }
}

/// What the card shows right now.
#[derive(Clone, Copy, PartialEq)]
struct View {
    /// The one that is out.
    toy: Option<Toy>,
    vi: bool,
    over: Option<usize>,
    focus: Option<usize>,
    dark: bool,
}

pub struct Toybox {
    layer: Layer,
    at: (f32, f32),
    k: f32,
    /// The room it is above, if there is one.
    room: Option<Area>,
    mouse: (f32, f32),
    focus: Option<usize>,
    open: bool,
    age: f32,
    /// Since the pointer came to this toy.
    since: f32,
    shown: Option<View>,
    before: isize,
}
impl Toybox {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Toybox> {
        let layer = Layer::new(studio, class, w!("Purrch toys"))?;
        Ok(Toybox { layer, at: (0.0, 0.0), k: 1.0, room: None, mouse: (-9.0, -9.0), focus: None, open: false, age: 0.0, since: 0.0, shown: None, before: 0 })
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.layer.hwnd.0 as isize
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn moving(&self) -> bool {
        self.age < GROWS
    }
    /// Does it have the keyboard?
    pub fn listens(&self) -> bool {
        self.open && self.mine(sys::front())
    }
    pub fn raise(&self) {
        if self.open {
            self.layer.raise();
        }
    }
    fn put(&mut self, w: &World, (room, cat): Around) {
        (self.k, self.room, self.at, self.shown) = (w.k, room, faces::beside(w, room.unwrap_or(cat), (WIDE, HIGH)), None);
    }
    /// Above the room, or else above the cat.
    pub fn open(&mut self, w: &World, around: Around) {
        self.put(w, around);
        (self.mouse, self.focus, self.open, self.age, self.since) = ((-9.0, -9.0), None, true, 0.0, 0.0);
        self.before = sys::front();
    }
    pub fn close(&mut self) {
        if !self.open {
            return;
        }
        let had = self.listens();
        self.open = false;
        self.layer.hide();
        if had {
            sys::to_front(self.before);
        }
    }
    fn over(&self) -> Option<usize> {
        spots().iter().position(|s| s.0.has(self.mouse.0, self.mouse.1))
    }
    /// True over something to click.
    pub fn mouse(&mut self, x: i32, y: i32) -> bool {
        let was = self.over();
        self.mouse = (x as f32 / self.k, y as f32 / self.k);
        let now = self.over();
        if was != now {
            (self.since, self.focus) = (0.0, None);
        }
        now.is_some()
    }
    pub fn leave(&mut self) {
        self.mouse = (-9.0, -9.0);
    }
    pub fn press(&self) -> Option<Pick> {
        Some(spots()[self.over()?].1)
    }
    pub fn key(&mut self, key: VIRTUAL_KEY) -> Option<Pick> {
        let key = match key {
            VK_ESCAPE => return Some(Pick::Close),
            VK_RETURN | VK_SPACE => return Some(spots()[self.focus?].1),
            VK_TAB if sys::shift() => VK_LEFT,
            VK_TAB => VK_RIGHT,
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => key,
            _ => return None,
        };
        (self.focus, self.since) = (Some(self.focus.map_or(0, |i| next(i, key))), 0.0);
        None
    }
    /// Let time go by. `toy` is the one that is out.
    pub fn frame(&mut self, dt: f32, w: &World, around: Around, toy: Option<Toy>, vi: bool) {
        if !self.open {
            return;
        }
        if around.0 != self.room || w.k != self.k {
            // The room has come or gone.
            self.put(w, around);
        }
        let grows = self.moving();
        let first = self.age == 0.0;
        self.age += dt;
        self.since += dt;
        let view = View { toy, vi, over: self.over(), focus: self.focus, dark: sys::dark() };
        // Whatever is looked at moves.
        let lively = view.over.or(view.focus).is_some_and(|i| i < Toy::ALL.len());
        if !(grows || lively || self.shown != Some(view)) {
            return;
        }
        let part = (self.age / GROWS).min(1.0);
        self.layer.solid = part;
        let (k, since) = (self.k, self.since);
        let up = ((1.0 - part) * 8.0 * k).round();
        let size = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
        let done = self.layer.show(self.at.0 as i32, (self.at.1 + up) as i32, size(WIDE), size(HIGH), |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, &view, since)));
        self.shown = done.is_ok().then_some(view);
        if first {
            self.layer.raise();
            sys::to_front(self.layer.hwnd.0 as isize);
        }
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let (w, h) = ((WIDE + 2.0 * RIM) * 1.25, (HIGH + 2.0 * RIM) * 1.25);
        let plain = View { toy: None, vi: true, over: Some(5), focus: None, dark: false };
        for (name, view) in
            [("vi", plain), ("vi-out", View { toy: Some(Toy::Mouse), over: Some(3), ..plain }), ("en-dark", View { toy: Some(Toy::Cucumber), vi: false, over: None, focus: Some(1), dark: true })]
        {
            sheet::png(&format!("{dir}/toys-{name}.png"), w as u32, h as u32, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, 1.25, |pen| paint(pen, &view, 0.6)))?;
        }
        Ok(())
    }
}

fn paint(pen: &Pen, v: &View, since: f32) {
    let c: &Colours = if v.dark { &DARK } else { &LIGHT };
    let card = bx(RIM, RIM, WIDE, HIGH);
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(card.x - by, card.y - by + 3.0, card.w + by * 2.0, card.h + by * 2.0 - 1.0), 20.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(card, 20.0, ink(c.card));
    pen.round_edge(bx(card.x + 0.5, card.y + 0.5, card.w - 1.0, card.h - 1.0), 19.5, 1.0, ink(c.line));
    pen.text(if v.vi { "Hộp đồ chơi" } else { "Toy box" }, bx(RIM + 22.0, RIM + 10.0, WIDE - 70.0, 30.0), FONT, 14.0, 650, Align::Left, ink(c.text));
    let looked = v.over.or(v.focus);
    for (i, (r, what)) in spots().into_iter().enumerate() {
        let on = looked == Some(i);
        match what {
            Pick::Take(toy) => {
                let out = v.toy == Some(toy);
                if on || out {
                    pen.round_box(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 13.0, ink(if out { YARN } else { c.track }));
                }
                let t = if on { since } else { 0.4 };
                let (k, up) = match toy {
                    Toy::Feather => (1.05, 6.0),
                    Toy::Laser => (1.5, 0.0),
                    _ => (1.2, 0.0),
                };
                let roll = match toy {
                    Toy::Yarn => t,
                    // It lies there and does nothing. That is the trouble with it.
                    Toy::Cucumber if on => (t * 5.0).sin() * 0.12,
                    _ => 0.0,
                };
                if v.dark && !out {
                    pen.haze(r.x + r.w / 2.0, r.y + 36.0, 40.0, 30.0, Ink(0xd8c4ae, 0.16));
                }
                pen.at(r.x + r.w / 2.0, r.y + 36.0 - up, k, |pen| toys::paint(pen, toy, &Play { t, roll, turn: 0.0, face: 1.0, shadow: 0.8 }));
                let name = match (out && on, v.vi) {
                    (true, true) => "Cất đi",
                    (true, _) => "Put away",
                    (_, vi) => toy.name(vi),
                };
                pen.text(name, bx(r.x - 4.0, r.bottom() - 23.0, r.w + 8.0, 18.0), FONT, 12.0, if out { 650 } else { 400 }, Align::Center, ink(if out { 0x33261c } else { c.text }));
            }
            Pick::Close => {
                if on {
                    pen.round_box(r, 15.0, ink(c.track));
                }
                pen.text("\u{E711}", r, ICONS, 11.5, 400, Align::Center, ink(if on { c.text } else { c.dim }));
            }
        }
        if v.focus == Some(i) {
            pen.round_edge(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 12.0, 2.0, ink(if v.dark { c.text } else { YARN }));
        }
    }
}

/// A chest with a ball in it, about 18 units large. `back` is what lies behind it.
pub fn icon(pen: &Pen, x: f32, y: f32, c: u32, back: u32) {
    pen.oval(x + 1.0, y - 3.2, 4.6, 4.6, ink(c));
    pen.round_box(bx(x - 9.0, y - 1.8, 18.0, 11.0), 2.4, ink(back));
    pen.round_box(bx(x - 8.0, y - 0.6, 16.0, 8.8), 2.0, ink(c));
    pen.oval(x, y + 4.4, 1.7, 1.4, ink(back));
    for (dx, dy) in [(-2.3, 2.3), (0.0, 1.5), (2.3, 2.3)] {
        pen.oval(x + dx, y + dy, 0.75, 0.9, ink(back));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    #[test]
    fn everything_has_its_place() {
        let all = spots();
        assert_eq!(all.len(), Toy::ALL.len() + 1);
        for (i, (a, _)) in all.iter().enumerate() {
            assert!(a.x >= RIM && a.right() <= RIM + WIDE && a.y >= RIM && a.bottom() <= RIM + HIGH, "{i}");
            assert!(all[i + 1..].iter().all(|(b, _)| a.right() <= b.x || b.right() <= a.x || a.bottom() <= b.y || b.bottom() <= a.y), "{i}");
        }
    }
    #[test]
    fn the_keys_reach_everything() {
        let n = spots().len();
        for i in 0..n {
            assert_eq!(next(next(i, VK_RIGHT), VK_LEFT), i);
            // Down and down again leads to the button, and from there back to the toys; up as well.
            for key in [VK_UP, VK_DOWN] {
                let mut j = i;
                assert!((0..n).any(|_| {
                    j = next(j, key);
                    j == n - 1
                }));
                assert!(next(n - 1, key) < n - 1);
            }
        }
    }
    #[test]
    fn it_opens_above_the_cat() {
        let w = sample();
        for x in [w.left + 5.0, 900.0, w.right - 5.0] {
            let over = (x - 30.0, 950.0, x + 30.0, 1016.0);
            let (a, b) = faces::beside(&w, over, (WIDE, HIGH));
            let (a, b) = (a + RIM * w.k, b + RIM * w.k);
            assert!(a >= w.left && a + WIDE * w.k <= w.right && b >= w.top && b + HIGH * w.k <= over.1, "{x}: {a} {b}");
        }
    }
}
