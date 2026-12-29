//! What the right button opens: who the cat is, all it can do, its toys, the settings, and six things more. It looks like the cards of the playroom.
use crate::breed::{of, Fur, Who, BREEDS};
use crate::cat::{self, Look};
use crate::faces;
use crate::layer::Layer;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, Studio};
use crate::pose::{pose, Act};
use crate::room::{Colours, DARK, FONT, ICONS, LIGHT, YARN};
use crate::sheet;
use crate::sys;
use crate::toybox;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    /// The breed so many steps further on. The menu stays for this one.
    Turn(usize),
    /// This one of the coats of the breed. The menu stays for this one, too.
    Coat(usize),
    /// All breeds, in the playroom.
    Breeds,
    /// Everything it can do, on a card of its own.
    Faces,
    /// The toy box, on a card as well.
    Toys,
    /// In the playroom, as the breeds are.
    Settings,
    Yarn,
    PutAway,
    Guest,
    Out,
    Home,
    Nap,
    Wake,
    Room,
    Shut,
    Quit,
}
/// How things were when it was opened. The tiles offer what makes sense then.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub toy: bool,
    pub out: bool,
    pub asleep: bool,
    pub room: bool,
    pub vi: bool,
}

/// Around the card, for its shadow.
const RIM: f32 = 12.0;
const WIDE: f32 = 212.0;
const HIGH: f32 = 260.0;
/// The samples of the coats.
const DAB: f32 = 24.0;
/// Seconds until it is all there.
const GROWS: f32 = 0.11;

type Spot = (Box2, Pick, &'static str);

/// How many are in each row, with so many coats.
fn rows(coats: usize) -> [usize; 5] {
    [3, coats, 3, 3, 3]
}
fn spots(n: Now, coats: usize) -> Vec<Spot> {
    let t = |en: &'static str, viet: &'static str| if n.vi { viet } else { en };
    let tile = |i: usize| bx(RIM + 8.0 + (i % 3) as f32 * 66.0, RIM + 98.0 + (i / 3) as f32 * 52.0, 64.0, 50.0);
    let either = |on: bool, a: (Pick, &'static str), b: (Pick, &'static str)| if on { a } else { b };
    let toy = either(n.toy, (Pick::PutAway, t("Put away", "Cất đồ")), (Pick::Yarn, t("Toss yarn", "Ném len")));
    let walk = either(n.out, (Pick::Home, t("Go home", "Về góc")), (Pick::Out, t("Go play", "Đi chơi")));
    let sleep = either(n.asleep, (Pick::Wake, t("Wake up", "Dậy đi")), (Pick::Nap, t("Nap", "Ngủ đi")));
    let room = either(n.room, (Pick::Shut, t("Close room", "Đóng phòng")), (Pick::Room, t("Playroom", "Phòng chơi")));
    let y = RIM + 8.0;
    let dab = |i: usize| (bx(RIM + (WIDE - DAB * coats as f32) / 2.0 + DAB * i as f32, RIM + 54.0, DAB, DAB), Pick::Coat(i), "");
    let who = [(bx(RIM + 8.0, y, 30.0, 44.0), Pick::Turn(BREEDS.len() - 1), ""), (bx(RIM + 40.0, y, WIDE - 80.0, 44.0), Pick::Breeds, ""), (bx(RIM + WIDE - 38.0, y, 30.0, 44.0), Pick::Turn(1), "")];
    let tiles = [
        (tile(0), Pick::Faces, t("Expressions", "Biểu cảm")),
        (tile(1), Pick::Toys, t("Toy box", "Đồ chơi")),
        (tile(2), Pick::Settings, t("Settings", "Cài đặt")),
        (tile(3), toy.0, toy.1),
        (tile(4), Pick::Guest, t("Visitor", "Gọi bạn")),
        (tile(5), walk.0, walk.1),
        (tile(6), sleep.0, sleep.1),
        (tile(7), room.0, room.1),
        (tile(8), Pick::Quit, t("Quit", "Thoát")),
    ];
    who.into_iter().chain((0..coats).map(dab)).chain(tiles).collect()
}

/// The one after `i` in the direction of this key.
fn next(i: usize, key: VIRTUAL_KEY, coats: usize) -> usize {
    let rows = rows(coats);
    let n = rows.iter().sum::<usize>();
    let first = |row: usize| rows[..row].iter().sum::<usize>();
    let row = (0..rows.len()).rev().find(|r| first(*r) <= i).unwrap_or(0);
    // From one end of a row to the same end of the other.
    let beside = |to: usize| first(to) + (i - first(row)) * (rows[to] - 1) / (rows[row] - 1).max(1);
    match key {
        VK_LEFT => (i + n - 1) % n,
        VK_RIGHT => (i + 1) % n,
        VK_UP => beside((row + rows.len() - 1) % rows.len()),
        _ => beside((row + 1) % rows.len()),
    }
}

/// Where the window goes. The card is centred over `x`, its lower side at `above`, or else its upper one at `below`.
fn place(w: &World, x: f32, above: f32, below: f32) -> (f32, f32) {
    let k = w.k;
    let gap = 6.0 * k;
    let x = (x - WIDE / 2.0 * k).min(w.right - WIDE * k - gap).max(w.left + gap);
    let y = if above - HIGH * k < w.top + gap { below.min(w.bottom - HIGH * k - gap) } else { above - HIGH * k };
    ((x - RIM * k).round(), (y - RIM * k).round())
}

pub struct Menu {
    layer: Layer,
    now: Now,
    who: Who,
    at: (f32, f32),
    k: f32,
    mouse: (f32, f32),
    focus: Option<usize>,
    open: bool,
    age: f32,
    dirty: bool,
    /// Who had the keyboard before, and who has it while this is open.
    before: isize,
    front: isize,
}
impl Menu {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Menu> {
        let layer = Layer::new(studio, class, w!("Purrch choices"))?;
        Ok(Menu { layer, now: Now::default(), who: (0, 0), at: (0.0, 0.0), k: 1.0, mouse: (-9.0, -9.0), focus: None, open: false, age: 0.0, dirty: true, before: 0, front: 0 })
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
    pub fn raise(&self) {
        if self.open {
            self.layer.raise();
        }
    }
    /// See [`place`].
    pub fn open(&mut self, now: Now, who: Who, w: &World, x: f32, above: f32, below: f32) {
        self.close();
        (self.now, self.who, self.k, self.at) = (now, who, w.k, place(w, x, above, below));
        (self.mouse, self.focus, self.open, self.age, self.dirty) = ((-9.0, -9.0), None, true, 0.0, true);
        self.before = sys::front();
        // What was clicked up to now does not count.
        sys::clicked();
    }
    pub fn close(&mut self) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        let had = self.front != 0 && sys::front() == self.layer.hwnd.0 as isize;
        self.layer.hide();
        self.front = 0;
        if had {
            sys::to_front(self.before);
        }
    }
    /// A click somewhere else, or another window that comes forward, closes it.
    fn left(&self) -> bool {
        let front = sys::front();
        if sys::clicked() {
            let p = sys::pointer();
            let (x, y) = ((p.0 as f32 - self.at.0) / self.k, (p.1 as f32 - self.at.1) / self.k);
            if !bx(RIM, RIM, WIDE, HIGH).has(x, y) {
                return true;
            }
        }
        self.front != 0 && front != 0 && front != self.front
    }
    fn coats(&self) -> usize {
        BREEDS[self.who.0].coats.len()
    }
    fn over(&self) -> Option<usize> {
        spots(self.now, self.coats()).iter().position(|s| s.0.has(self.mouse.0, self.mouse.1))
    }
    /// True over something to click.
    pub fn mouse(&mut self, x: i32, y: i32) -> bool {
        let was = self.over();
        self.mouse = (x as f32 / self.k, y as f32 / self.k);
        let now = self.over();
        if was != now {
            (self.dirty, self.focus) = (true, None);
        }
        now.is_some()
    }
    pub fn leave(&mut self) {
        (self.mouse, self.dirty) = ((-9.0, -9.0), true);
    }
    pub fn press(&mut self) -> Option<Pick> {
        self.pick(self.over()?)
    }
    fn pick(&mut self, i: usize) -> Option<Pick> {
        self.dirty = true;
        let p = spots(self.now, self.coats()).get(i)?.1;
        if !matches!(p, Pick::Turn(_) | Pick::Coat(_)) {
            self.close();
        }
        Some(p)
    }
    pub fn key(&mut self, key: VIRTUAL_KEY) -> Option<Pick> {
        let key = match key {
            VK_ESCAPE => {
                self.close();
                return None;
            }
            VK_RETURN | VK_SPACE => return self.pick(self.focus?),
            VK_TAB if sys::shift() => VK_LEFT,
            VK_TAB => VK_RIGHT,
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => key,
            _ => return None,
        };
        self.focus = Some(self.focus.map_or(3 + self.coats(), |i| next(i, key, self.coats())));
        self.dirty = true;
        None
    }
    pub fn frame(&mut self, dt: f32, who: Who) {
        if !self.open {
            return;
        }
        if self.left() {
            return self.close();
        }
        if self.who != who {
            (self.who, self.dirty) = (who, true);
        }
        let grows = self.moving();
        self.age += dt;
        // The cat waves while you point at it.
        let lively = self.over() == Some(1);
        if !(self.dirty || grows || lively) {
            return;
        }
        let part = (self.age / GROWS).min(1.0);
        self.layer.solid = part;
        let k = self.k;
        let up = ((1.0 - part) * 7.0 * k).round();
        let (now, over, focus, t) = (self.now, self.over(), self.focus, self.age);
        let c = if sys::dark() { &DARK } else { &LIGHT };
        let size = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
        let done = self.layer.show(self.at.0 as i32, (self.at.1 + up) as i32, size(WIDE), size(HIGH), |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, c, now, who, over, focus, t)));
        if self.front == 0 {
            self.layer.raise();
            sys::to_front(self.layer.hwnd.0 as isize);
            self.front = sys::front();
        }
        self.dirty = done.is_err();
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let all = Now { toy: true, out: true, asleep: true, room: true, vi: true };
        let (w, h) = ((WIDE + 2.0 * RIM) * 1.25, (HIGH + 2.0 * RIM) * 1.25);
        for (name, c, now, who, over) in [
            ("vi", &LIGHT, Now { vi: true, ..Now::default() }, (0, 4), Some(11)),
            ("vi-dark", &DARK, all, (2, 0), Some(5)),
            ("en", &LIGHT, Now { vi: false, ..all }, (14, 1), None),
            ("en-dark", &DARK, Now::default(), (9, 0), Some(1)),
        ] {
            sheet::png(&format!("{dir}/choices-{name}.png"), w as u32, h as u32, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, 1.25, |pen| paint(pen, c, now, who, over, None, 0.5)))?;
        }
        Ok(())
    }
}

/// A coat, as a drop of its colours.
fn dab(pen: &Pen, x: f32, y: f32, r: f32, f: &Fur, edge: Ink) {
    // What is left of the disc beyond a line that goes across it.
    let part = |from: f32, half: f32| -> Vec<(f32, f32)> { (0..=16).map(|i| (from - half + half * i as f32 / 8.0).to_radians()).map(|a| (x + a.cos() * r, y + a.sin() * r)).collect() };
    let [most, other, third] = f.shades();
    pen.oval(x, y, r, r, ink(most));
    if other != most {
        pen.fill(&part(45.0, 78.0), ink(other));
    }
    if third != most {
        pen.fill(&part(225.0, 52.0), ink(third));
    }
    pen.round_edge(bx(x - r, y - r, r * 2.0, r * 2.0), r, 1.0, edge);
}

fn paint(pen: &Pen, c: &Colours, now: Now, who: Who, over: Option<usize>, focus: Option<usize>, t: f32) {
    let card = bx(RIM, RIM, WIDE, HIGH);
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(card.x - by, card.y - by + 3.0, card.w + by * 2.0, card.h + by * 2.0 - 1.0), 16.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(card, 16.0, ink(c.card));
    pen.round_edge(bx(card.x + 0.5, card.y + 0.5, card.w - 1.0, card.h - 1.0), 15.5, 1.0, ink(c.line));
    let b = &BREEDS[who.0];
    let all = spots(now, b.coats.len());
    // It tries on the coat you point at.
    let tried = over.and_then(|i| if let Pick::Coat(n) = all[i].1 { Some(n) } else { None });
    let f = of((who.0, tried.unwrap_or(who.1)));
    pen.text(if now.vi { f.vi } else { f.en }, bx(RIM + 8.0, RIM + 79.0, WIDE - 16.0, 16.0), FONT, 11.5, 400, Align::Center, ink(if tried.is_some() { c.text } else { c.dim }));
    // On the light card yellow alone would be too pale.
    let bright = if c.card == DARK.card { YARN } else { 0xc07a10 };
    for (i, (r, pick, name)) in all.into_iter().enumerate() {
        let on = over == Some(i);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        if on && !matches!(pick, Pick::Coat(_)) {
            pen.round_box(r, 11.0, ink(c.track));
        }
        match pick {
            Pick::Turn(n) => pen.text(if n == 1 { "\u{E76C}" } else { "\u{E76B}" }, r, ICONS, 11.0, 400, Align::Center, ink(if on { c.text } else { c.dim })),
            Pick::Coat(n) => {
                dab(pen, x, y, if on { 9.0 } else { 7.8 }, of((who.0, n)), Ink(c.dim, 0.55));
                if n == who.1 {
                    pen.round_edge(bx(x - 11.2, y - 11.2, 22.4, 22.4), 11.2, 2.0, ink(bright));
                }
            }
            Pick::Breeds => {
                if c.card == DARK.card {
                    // Black and brown cats need some light behind them.
                    pen.haze(r.x + 24.0, y, 24.0, 22.0, Ink(0xd8c4ae, 0.3));
                }
                let p = pose(if on { Act::Wave } else { Act::Sit }, if on { t } else { 0.0 }, 0.0);
                pen.at(r.x + 24.0, r.bottom() - 5.0, 0.4, |pen| cat::paint(pen, &Look { breed: f, pose: p, t, face: 1.0, spin: 0.0, shadow: 0.7, behind: false, keep: !on }));
                pen.text(if now.vi { b.vi } else { b.en }, bx(r.x + 48.0, r.y, r.w - 48.0, r.h), FONT, 13.0, 650, Align::Left, ink(c.text));
            }
            _ => {
                icon(pen, pick, x, r.y + 18.0, if on { bright } else { c.text }, if on { c.track } else { c.card });
                pen.text(name, bx(r.x - 4.0, r.y + 30.0, r.w + 8.0, 17.0), FONT, 11.0, 400, Align::Center, ink(c.text));
            }
        }
        if focus == Some(i) {
            pen.round_edge(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 10.0, 2.0, ink(YARN));
        }
    }
}

/// About 18 units large, around `x`, `y`. `back` is what lies behind it.
fn icon(pen: &Pen, pick: Pick, x: f32, y: f32, c: u32, back: u32) {
    let arc = |ox: f32, oy: f32, r: f32, from: f32, to: f32| -> Vec<(f32, f32)> {
        (0..=14).map(|i| (from + (to - from) * i as f32 / 14.0).to_radians()).map(|a| (x + ox + a.cos() * r, y + oy + a.sin() * r)).collect()
    };
    match pick {
        Pick::Faces => faces::icon(pen, x, y, c, back),
        Pick::Toys => toybox::icon(pen, x, y - 1.0, c, back),
        Pick::Settings => pen.text("\u{E713}", bx(x - 10.0, y - 10.0, 20.0, 20.0), ICONS, 16.0, 400, Align::Center, ink(c)),
        Pick::Yarn | Pick::PutAway => {
            pen.oval(x - 0.5, y - 0.5, 8.2, 8.2, ink(c));
            // The thread: around it one way, and below that the other way.
            for r in [5.0, 8.2, 11.4] {
                pen.line(&arc(6.0, -7.5, r, 80.0, 190.0), 1.15, ink(back));
            }
            pen.line(&arc(-10.0, 9.0, 8.0, -80.0, 10.0), 1.15, ink(back));
            pen.line(&[(x + 2.0, y + 7.1), (x + 6.0, y + 8.2), (x + 9.8, y + 7.0)], 1.6, ink(c));
            if pick == Pick::PutAway {
                // Crossed out.
                pen.line(&[(x - 9.0, y - 9.0), (x + 9.0, y + 9.0)], 4.6, ink(back));
                pen.line(&[(x - 9.0, y - 9.0), (x + 9.0, y + 9.0)], 1.7, ink(c));
            }
        }
        Pick::Guest => {
            // A butterfly.
            for s in [-1.0, 1.0] {
                let wing = |dx: f32, dy: f32, r: f32, tip: (f32, f32), q: f32| crate::pen::hull(&[(x + s * dx, y + dy, r), (x + s * tip.0, y + tip.1, q)], 24);
                pen.fill(&wing(6.0, -4.0, 3.6, (1.6, 0.0), 0.6), ink(c));
                pen.fill(&wing(4.6, 4.6, 2.8, (1.6, 1.0), 0.6), ink(c));
                pen.line(&[(x, y - 4.0), (x + s * 1.2, y - 7.4), (x + s * 2.8, y - 9.0)], 1.1, ink(c));
            }
            pen.oval(x, y + 0.6, 1.1, 5.4, ink(c));
        }
        Pick::Out => {
            // A paw.
            pen.fill(&crate::pen::hull(&[(x, y + 1.6, 3.2), (x - 2.6, y + 4.6, 2.7), (x + 2.6, y + 4.6, 2.7)], 32), ink(c));
            for (dx, dy, r) in [(-7.0, -0.6, 2.0), (-2.7, -5.2, 2.2), (2.7, -5.2, 2.2), (7.0, -0.6, 2.0)] {
                pen.oval(x + dx, y + dy, r, r * 1.3, ink(c));
            }
        }
        Pick::Room | Pick::Shut => {
            // The window of the room, with its sill.
            pen.round_box(bx(x - 7.5, y - 8.5, 15.0, 14.0), 3.0, ink(c));
            for (dx, dy) in [(-5.7, -6.7), (0.8, -6.7), (-5.7, -0.9), (0.8, -0.9)] {
                pen.round_box(bx(x + dx, y + dy, 4.9, 4.6), 0.9, ink(back));
            }
            pen.round_box(bx(x - 9.5, y + 6.3, 19.0, 2.4), 1.2, ink(c));
        }
        Pick::Home => {
            pen.fill(&crate::pen::hull(&[(x, y - 7.4, 1.2), (x - 8.2, y - 0.4, 1.1), (x + 8.2, y - 0.4, 1.1)], 32), ink(c));
            pen.round_box(bx(x - 6.4, y - 2.0, 12.8, 10.0), 2.0, ink(c));
            pen.round_box(bx(x - 2.0, y + 1.8, 4.0, 6.4), 1.2, ink(back));
        }
        Pick::Nap => {
            pen.oval(x - 0.5, y + 0.3, 8.0, 8.0, ink(c));
            pen.oval(x + 3.4, y - 2.9, 6.8, 6.8, ink(back));
            // Asleep already, nearly.
            pen.line(&[(x + 3.2, y - 6.6), (x + 7.8, y - 6.6), (x + 3.2, y - 1.6), (x + 7.8, y - 1.6)], 1.4, ink(c));
        }
        Pick::Wake => {
            pen.oval(x, y, 4.6, 4.6, ink(c));
            for i in 0..8 {
                let (s, k) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                pen.line(&[(x + k * 6.9, y + s * 6.9), (x + k * 8.6, y + s * 8.6)], 1.9, ink(c));
            }
        }
        _ => {
            pen.line(&arc(0.0, 0.8, 7.2, -52.0, 232.0), 2.2, ink(c));
            pen.line(&[(x, y - 8.4), (x, y - 0.6)], 2.2, ink(c));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    #[test]
    fn it_stays_on_the_screen() {
        let w = sample();
        for x in [-50.0, 3.0, 700.0, w.right, w.right + 40.0] {
            for y in [w.top, w.top + 100.0, 600.0, w.bottom - 5.0, w.bottom] {
                let (a, b) = place(&w, x, y - 12.0, y + 12.0);
                let (a, b) = (a + RIM * w.k, b + RIM * w.k);
                assert!(a >= w.left && a + WIDE * w.k <= w.right && b >= w.top && b + HIGH * w.k <= w.bottom, "{x} {y}: {a} {b}");
            }
        }
    }
    #[test]
    fn everything_has_its_place() {
        for (vi, coats) in [(true, 1), (true, 5), (false, 8)] {
            let s = spots(Now { vi, ..Now::default() }, coats);
            let card = bx(RIM, RIM, WIDE, HIGH);
            for (i, a) in s.iter().enumerate() {
                assert!(a.0.x >= card.x && a.0.right() <= card.right() && a.0.bottom() <= card.bottom());
                // None lies on another one.
                assert!(s[i + 1..].iter().all(|b| a.0.right() <= b.0.x || b.0.right() <= a.0.x || a.0.bottom() <= b.0.y || b.0.bottom() <= a.0.y));
            }
        }
    }
    #[test]
    fn the_keys_reach_everything() {
        for coats in 1..=8 {
            let all = spots(Now::default(), coats);
            assert_eq!(rows(coats).iter().sum::<usize>(), all.len());
            for i in 0..all.len() {
                assert_eq!(next(next(i, VK_RIGHT, coats), VK_LEFT, coats), i);
                let mut seen = std::collections::HashSet::new();
                let mut j = i;
                for _ in 0..5 {
                    j = next(j, VK_DOWN, coats);
                    seen.insert(all[j].0.y as i32);
                }
                assert_eq!(seen.len(), 5, "{i}");
            }
        }
    }
    #[test]
    fn it_offers_what_makes_sense() {
        let of = |n| spots(n, 5).into_iter().map(|s| s.1).collect::<Vec<_>>();
        let calm = of(Now::default());
        assert!([Pick::Yarn, Pick::Out, Pick::Nap, Pick::Room].iter().all(|p| calm.contains(p)));
        let busy = of(Now { toy: true, out: true, asleep: true, room: true, vi: true });
        assert!([Pick::PutAway, Pick::Home, Pick::Wake, Pick::Shut, Pick::Quit].iter().all(|p| busy.contains(p)));
    }
}
