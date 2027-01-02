//! The shop: everything one can spend coins on, for the cat and for its room, on one card. The coin on the card of the cat opens it, and so does the
//! bag beside the room. Whatever you click there you see at once, on the cat or in the room, and it is yours only when you press the button.
use crate::breed::{of, Who};
use crate::cat::{self, Look};
use crate::coin;
use crate::decor::{self, Art, Decor, Sample, Slot, Yours};
use crate::diorama;
use crate::dress::{self, Outfit, MANY, THINGS};
use crate::faces::{self, Area, RIM};
use crate::layer::Layer;
use crate::figure::Figure;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, Studio};
use crate::pose::Act;
use crate::room::{Colours, DARK, FONT, ICONS, LIGHT, YARN};
use crate::sheet;
use crate::sys;
use crate::world::World;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// One thing in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ware {
    /// One of `dress::THINGS`.
    Wear(usize),
    House(Slot, usize),
}
impl Ware {
    pub fn price(self) -> u32 {
        match self {
            Ware::Wear(i) => THINGS[i].price,
            Ware::House(s, i) => s.styles()[i].price,
        }
    }
    fn name(self, vi: bool) -> &'static str {
        let (en, viet) = match self {
            Ware::Wear(i) => (THINGS[i].en, THINGS[i].vi),
            Ware::House(s, i) => (s.styles()[i].en, s.styles()[i].vi),
        };
        if vi { viet } else { en }
    }
    /// What one cannot see in the picture.
    fn line(self, vi: bool) -> &'static str {
        match self {
            Ware::Wear(_) if vi => "Đổi màu được trong tủ đồ",
            Ware::Wear(_) => "The wardrobe has more colours for it",
            Ware::House(s, i) => crate::trick::says(s, i, vi),
        }
    }
    fn shelf(self) -> usize {
        match self {
            Ware::Wear(i) => dress::slot(i),
            Ware::House(s, _) => 3 + s as usize,
        }
    }
}
/// Three for the cat, and all places in the room.
const SHELVES: usize = 3 + Slot::ROOM.len();
/// What is on a shelf. What everybody has is there as well, so that one can go back to it.
fn stock(shelf: usize) -> Vec<Ware> {
    match shelf {
        0..3 => dress::of(shelf).map(Ware::Wear).collect(),
        _ => {
            let s = Slot::ROOM[shelf - 3];
            (0..s.styles().len()).map(|i| Ware::House(s, i)).collect()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Close,
    /// Yours from now on, and at once on the cat or in the room.
    Buy(Ware),
    /// It is yours already: put it on, or into the room.
    Use(Ware),
    /// To the room, to look at it.
    Visit,
    // The shop keeps these to itself.
    Shelf(usize),
    Look(Ware),
    /// The cat with something new on: pull it, and it goes round.
    Turn,
    Before,
    After,
    /// The button, whatever that does right now.
    Till,
}
/// What the shop has to know.
#[derive(Clone, Copy, PartialEq)]
pub struct Now {
    pub vi: bool,
    pub who: Who,
    pub shape: f32,
    pub figure: Figure,
    pub mop: f32,
    pub young: f32,
    pub wear: Outfit,
    pub coins: u32,
    pub things: [bool; MANY],
    pub yours: Yours,
    /// What was taken away again, because it cannot have been paid for.
    pub seized: ([bool; MANY], Yours),
    pub decor: Decor,
    /// The room is there.
    pub room: bool,
}
impl Now {
    fn has(&self, w: Ware) -> bool {
        match w {
            Ware::Wear(i) => self.things[i],
            Ware::House(s, i) => self.yours.has(s, i),
        }
    }
    fn gone(&self, w: Ware) -> bool {
        !self.has(w)
            && match w {
                Ware::Wear(i) => self.seized.0[i],
                Ware::House(s, i) => self.seized.1.has(s, i),
            }
    }
    /// It is on the cat, or stands in the room.
    fn uses(&self, w: Ware) -> bool {
        match w {
            Ware::Wear(i) => self.wear.has(i),
            Ware::House(s, i) => self.decor.style(s) == Some(i),
        }
    }
    /// What the button does for this one, if it does anything.
    fn till(&self, w: Ware) -> Option<Pick> {
        match w {
            _ if !self.has(w) => (w.price() <= self.coins).then_some(Pick::Buy(w)),
            _ if !self.uses(w) => Some(Pick::Use(w)),
            Ware::House(..) if !self.room => Some(Pick::Visit),
            _ => None,
        }
    }
}

const HEAD: f32 = 46.0;
/// The names of the shelves, the things in three rows of three, and at the right the one you look at.
const SIDE: f32 = 122.0;
const LINE: f32 = 26.0;
const CELL: (f32, f32) = (96.0, 106.0);
const COLS: usize = 3;
const PAGE: usize = 9;
const GRID: f32 = SIDE + 22.0;
const STAGE: Box2 = bx(RIM + GRID + 3.0 * CELL.0 + 10.0, RIM + HEAD, 304.0, HIGH - HEAD - 14.0);
/// Where it is shown, on the cat or in the room.
const SHOW: Box2 = bx(STAGE.x, STAGE.y, STAGE.w, 214.0);
const WIDE: f32 = GRID + 3.0 * CELL.0 + 10.0 + STAGE.w + 14.0;
const HIGH: f32 = 420.0;
pub const SIZE: (f32, f32) = (WIDE, HIGH);
const TILL: Box2 = bx(STAGE.x + 12.0, STAGE.y + STAGE.h - 48.0, STAGE.w - 24.0, 36.0);
const SEIZED: u32 = 0xb3402a;
const GROWS: f32 = 0.13;
/// Seconds in which it goes round once by itself.
const ROUND: f32 = 9.0;

/// The name of a shelf, below the one of its group.
fn shelf(i: usize) -> Box2 {
    let under = if i < 3 { 22.0 } else { 22.0 + 8.0 + 22.0 };
    bx(RIM + 12.0, RIM + HEAD + under + i as f32 * LINE, SIDE, LINE)
}
fn pages(shelf: usize) -> usize {
    stock(shelf).len().div_ceil(PAGE)
}
/// Everything to click, in the order of the keyboard, and last the button that closes it. `tries`: there is something new on the cat.
fn spots(at: usize, page: usize, tries: bool) -> Vec<(Box2, Pick)> {
    let cell = |i: usize| bx(RIM + GRID + (i % COLS) as f32 * CELL.0, RIM + HEAD + (i / COLS) as f32 * CELL.1, CELL.0, CELL.1);
    let turn = |x: f32| bx(RIM + GRID + 3.0 * CELL.0 - x, RIM + HIGH - 44.0, 28.0, 28.0);
    let turns = [(turn(94.0), Pick::Before), (turn(32.0), Pick::After)];
    (0..SHELVES)
        .map(|i| (shelf(i), Pick::Shelf(i)))
        .chain(stock(at).into_iter().skip(page * PAGE).take(PAGE).enumerate().map(|(i, w)| (cell(i), Pick::Look(w))))
        .chain(turns.into_iter().filter(|_| pages(at) > 1))
        .chain(tries.then_some((SHOW, Pick::Turn)))
        .chain([(TILL, Pick::Till), (bx(RIM + WIDE - 40.0, RIM + 9.0, 28.0, 28.0), Pick::Close)])
        .collect()
}
/// The nearest one in the direction of this key, or the next of them all.
fn next(i: usize, key: VIRTUAL_KEY, all: &[(Box2, Pick)]) -> usize {
    let mid = |j: usize| (all[j].0.x + all[j].0.w / 2.0, all[j].0.y + all[j].0.h / 2.0);
    let (x, y) = mid(i);
    let (dx, dy) = match key {
        VK_LEFT => (-1.0, 0.0),
        VK_RIGHT => (1.0, 0.0),
        VK_UP => (0.0, -1.0),
        VK_DOWN => (0.0, 1.0),
        _ => return if sys::shift() { (i + all.len() - 1) % all.len() } else { (i + 1) % all.len() },
    };
    let way = |j: usize| (mid(j).0 - x) * dx + (mid(j).1 - y) * dy;
    let off = |j: usize| ((mid(j).0 - x) * dy).abs() + ((mid(j).1 - y) * dx).abs();
    (0..all.len()).filter(|j| way(*j) > 8.0).min_by(|a, b| (way(*a) + 2.0 * off(*a)).total_cmp(&(way(*b) + 2.0 * off(*b)))).unwrap_or(i)
}

#[derive(Clone, PartialEq)]
struct View {
    now: Now,
    shelf: usize,
    page: usize,
    look: Option<Ware>,
    /// How far the cat is turned that has it on.
    spin: f32,
    over: Option<usize>,
    focus: Option<usize>,
    dark: bool,
}
impl View {
    fn spots(&self) -> Vec<(Box2, Pick)> {
        spots(self.shelf, self.page, worn(self.look).is_some())
    }
}
/// The one of `THINGS` that this is.
fn worn(look: Option<Ware>) -> Option<usize> {
    match look {
        Some(Ware::Wear(i)) => Some(i),
        _ => None,
    }
}
/// Your room, with the thing in it that you look at.
struct Scene {
    art: Art,
    of: Option<(Decor, Option<Slot>, u32)>,
    dots: (usize, usize, Vec<u8>),
}
impl Scene {
    fn new() -> Scene {
        Scene { art: Art::new(), of: None, dots: (0, 0, vec![]) }
    }
    /// For a card with `k` dots to a unit.
    fn set(&mut self, v: &View, k: f32) {
        let mut decor = v.now.decor;
        let near = match v.look {
            Some(Ware::House(s, i)) => {
                decor.put(s, Some(i));
                Some(s)
            }
            _ if v.shelf >= 3 => None,
            _ => return,
        };
        let key = (decor, near, k.to_bits());
        if self.of == Some(key) || self.art.make(&decor, false, false, &Default::default()).is_err() {
            return;
        }
        let (x, y, w, h) = camera(near);
        let dots = |u: f32| (u * decor::FINE).round();
        let to = ((SHOW.w * k).round() as usize, (SHOW.h * k).round() as usize);
        let clock = decor.style(Slot::Picture).is_some_and(|i| Slot::Picture.styles()[i].id == "clock");
        self.dots = self.art.view((dots(x) as i32, dots(y) as i32, dots(w) as usize, dots(h) as usize), to, clock);
        round(&mut self.dots, 14.0 * k);
        self.of = Some(key);
    }
}
/// What one sees of the room, in units from its left upper corner: all of it, or what is around this.
fn camera(near: Option<Slot>) -> (f32, f32, f32, f32) {
    let (wide, high) = (diorama::WIDE, diorama::HIGH);
    let near = near.filter(|s| !matches!(s, Slot::Wall | Slot::Floor));
    let k = near.map_or(SHOW.w / (wide + 8.0), |_| 1.3);
    let (w, h) = (SHOW.w / k, SHOW.h / k);
    let (x, y) = near.map_or((wide / 2.0, high / 2.0), |s| {
        let (x, y, w, h) = s.frame();
        (x - diorama::LEFT + w / 2.0, diorama::TOP - y + h / 2.0)
    });
    let keep = |mid: f32, part: f32, all: f32| if part < all { (mid - part / 2.0).clamp(0.0, all - part) } else { (all - part) / 2.0 };
    (keep(x, w, wide), keep(y, h, high), w, h)
}
/// Cuts off the four corners.
fn round((w, h, dots): &mut (usize, usize, Vec<u8>), r: f32) {
    let off = |i: usize, n: usize| (r - (i as f32 + 0.5).min(n as f32 - i as f32 - 0.5)).max(0.0);
    for (i, d) in dots.chunks_mut(4).enumerate() {
        let much = (r + 0.5 - off(i % *w, *w).hypot(off(i / *w, *h))).clamp(0.0, 1.0);
        if much < 1.0 {
            d.iter_mut().for_each(|c| *c = (*c as f32 * much) as u8);
        }
    }
}
type Pictures = HashMap<(Ware, u32), (usize, usize, Vec<u8>)>;

pub struct Shop {
    layer: Layer,
    by: Area,
    at: (f32, f32),
    k: f32,
    mouse: (f32, f32),
    focus: Option<usize>,
    open: bool,
    age: f32,
    shelf: usize,
    page: usize,
    /// What you look at. At first that is nothing.
    look: Option<Ware>,
    /// How far the cat is turned that has it on, and whether it goes round by itself: it does until you turn it.
    spin: f32,
    turns: bool,
    /// The button is down on it, and was here at the last picture.
    pulls: Option<f32>,
    rolled: f32,
    /// Seconds since something was bought.
    joy: f32,
    pictures: Pictures,
    scene: Scene,
    shown: Option<View>,
    before: isize,
    front: isize,
    closed: Option<Instant>,
    /// The button that opened this is still down.
    waits: bool,
}
impl Shop {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Shop> {
        let layer = Layer::new(studio, class, w!("Catio shop"))?;
        Ok(Shop {
            layer,
            by: (0.0, 0.0, 0.0, 0.0),
            at: (0.0, 0.0),
            k: 1.0,
            mouse: (-9.0, -9.0),
            focus: None,
            open: false,
            age: 0.0,
            shelf: 0,
            page: 0,
            look: None,
            spin: 0.0,
            turns: false,
            pulls: None,
            rolled: 0.0,
            joy: 9.0,
            pictures: HashMap::new(),
            scene: Scene::new(),
            shown: None,
            before: 0,
            front: 0,
            closed: None,
            waits: false,
        })
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.layer.hwnd.0 as isize
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    #[cfg(test)]
    pub fn window(&self) -> windows::Win32::Foundation::HWND {
        self.layer.hwnd
    }
    #[cfg(test)]
    pub fn middle(&self, p: Pick) -> (i32, i32) {
        let r = self.spots().into_iter().find(|s| s.1 == p).unwrap().0;
        (((r.x + r.w / 2.0) * self.k) as i32, ((r.y + r.h / 2.0) * self.k) as i32)
    }
    pub fn moving(&self) -> bool {
        self.open && (self.age < GROWS || self.joy < 1.2 || self.turns || self.pulls.is_some())
    }
    pub fn listens(&self) -> bool {
        self.open && self.mine(sys::front())
    }
    pub fn raise(&self) {
        if self.open {
            self.layer.raise();
        }
    }
    /// A click beside it has just closed it. If it was meant to do that, do not open it again.
    pub fn just_was(&self) -> bool {
        self.closed.is_some_and(|t| t.elapsed() < Duration::from_millis(400))
    }
    /// Beside this, and right at that thing if there is one.
    pub fn open(&mut self, w: &World, by: Area, at: Option<Ware>) {
        if !self.open {
            self.before = sys::front();
        }
        (self.by, self.k, self.at) = (by, w.k, faces::beside(w, by, SIZE));
        (self.mouse, self.focus, self.open, self.age, self.front, self.shown) = ((-9.0, -9.0), None, true, 0.0, 0, None);
        (self.waits, self.joy, self.rolled) = (true, 9.0, 0.0);
        let shelf = at.map_or(0, Ware::shelf);
        let i = at.and_then(|w| stock(shelf).iter().position(|s| *s == w)).unwrap_or(0);
        (self.shelf, self.page) = (shelf, i / PAGE);
        self.look_at(at);
    }
    pub fn close(&mut self) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        self.closed = Some(Instant::now());
        let had = self.front != 0 && self.mine(sys::front());
        self.layer.hide();
        self.front = 0;
        self.look_at(None);
        (self.pictures, self.scene) = (HashMap::new(), Scene::new());
        if had {
            sys::to_front(self.before);
        }
    }
    /// A click somewhere else, or another window that comes forward, closes it.
    fn left(&mut self) -> bool {
        let (front, clicked) = (sys::front(), sys::clicked());
        if self.waits {
            self.waits = clicked;
        } else if clicked {
            let p = sys::pointer();
            if !bx(RIM, RIM, WIDE, HIGH).has((p.0 as f32 - self.at.0) / self.k, (p.1 as f32 - self.at.1) / self.k) {
                return true;
            }
        }
        self.front != 0 && front != 0 && front != self.front
    }
    /// What you look at stands in the room meanwhile.
    pub fn tries(&self) -> Option<(Slot, usize)> {
        match self.look {
            Some(Ware::House(s, i)) if self.open => Some((s, i)),
            _ => None,
        }
    }
    /// You have paid for it.
    pub fn bought(&mut self) {
        (self.joy, self.shown) = (0.0, None);
    }

    fn spots(&self) -> Vec<(Box2, Pick)> {
        spots(self.shelf, self.page, worn(self.look).is_some())
    }
    /// On the cat it is seen from its best side first, and then from all of them.
    fn look_at(&mut self, w: Option<Ware>) {
        (self.look, self.spin, self.turns, self.pulls) = (w, 0.0, worn(w).is_some(), None);
    }
    /// You turn it round yourself, and it stays that way.
    fn turn_by(&mut self, much: f32) {
        (self.spin, self.turns) = ((self.spin + much).rem_euclid(TAU), false);
    }
    /// The button is down on the cat: it goes with the pointer, wherever that goes.
    fn pulling(&mut self, dt: f32) {
        if let Some(was) = self.pulls {
            let x = self.hand();
            // That click is not one beside the shop, even if it ends there.
            (self.waits, self.pulls) = (true, sys::down(VK_LBUTTON).then_some(x));
            // Once from one side of its place to the other is once round, and what is in front goes with the hand.
            self.turn_by((was - x) / SHOW.w * TAU);
        } else if self.turns {
            self.spin = (self.spin + dt * TAU / ROUND).rem_euclid(TAU);
        }
    }
    /// Where the pointer is, from the left edge.
    fn hand(&self) -> f32 {
        (sys::pointer().0 as f32 - self.at.0) / self.k
    }

    fn over(&self) -> Option<usize> {
        self.spots().iter().position(|s| s.0.has(self.mouse.0, self.mouse.1))
    }
    fn can(&self, i: usize, now: &Now) -> bool {
        match self.spots().get(i) {
            Some((_, Pick::Till)) => self.look.and_then(|w| now.till(w)).is_some(),
            Some(_) => true,
            None => false,
        }
    }
    /// True over something to click.
    pub fn mouse(&mut self, x: i32, y: i32, now: &Now) -> bool {
        let was = self.over();
        let cut = (sys::area(self.layer.hwnd.0 as isize).0 - self.at.0).clamp(0.0, RIM * self.k);
        self.mouse = ((x as f32 + cut) / self.k, y as f32 / self.k);
        let over = self.over();
        if was != over {
            self.focus = None;
        }
        over.is_some_and(|i| self.can(i, now))
    }
    pub fn leave(&mut self) {
        self.mouse = (-9.0, -9.0);
    }
    pub fn press(&mut self, now: &Now) -> Option<Pick> {
        let i = self.over()?;
        if self.spots()[i].1 == Pick::Turn {
            (self.pulls, self.turns, self.waits) = (Some(self.hand()), false, true);
            return None;
        }
        self.pick(i, now)
    }
    /// What the shop can do by itself is done; the rest is for the program.
    fn pick(&mut self, i: usize, now: &Now) -> Option<Pick> {
        let p = self.spots().get(i)?.1;
        match p {
            Pick::Shelf(s) => self.keep_focus(|me| {
                (me.shelf, me.page) = (s, 0);
                me.look_at(None);
            }),
            // Once more, and it goes back.
            Pick::Look(w) => self.keep_focus(|me| me.look_at(Some(w).filter(|_| me.look != Some(w)))),
            // With the keys, an eighth of the way.
            Pick::Turn => self.turn_by(TAU / 8.0),
            Pick::Before => self.turn(-1),
            Pick::After => self.turn(1),
            Pick::Till => return now.till(self.look?),
            _ => return Some(p),
        }
        None
    }
    fn turn(&mut self, by: isize) {
        self.keep_focus(|me| me.page = (me.page as isize + by).rem_euclid(pages(me.shelf) as isize) as usize);
    }
    /// The keys stay on the button, which is not the same one of them all when there are more or fewer.
    fn keep_focus(&mut self, change: impl FnOnce(&mut Shop)) {
        let at = self.focus.and_then(|i| self.spots().get(i).map(|s| s.1));
        change(self);
        self.focus = at.map(|p| self.spots().iter().position(|s| s.1 == p).unwrap_or(0));
    }
    /// The wheel over it, in notches.
    pub fn wheel(&mut self, much: f32) {
        self.rolled = if self.rolled * much < 0.0 { much } else { self.rolled + much };
        if self.rolled.abs() >= 1.0 {
            self.turn(if self.rolled > 0.0 { -1 } else { 1 });
            self.rolled = 0.0;
        }
    }
    pub fn key(&mut self, key: VIRTUAL_KEY, now: &Now) -> Option<Pick> {
        match key {
            VK_ESCAPE => return Some(Pick::Close),
            VK_RETURN | VK_SPACE => return self.pick(self.focus?, now),
            VK_PRIOR => self.turn(-1),
            VK_NEXT => self.turn(1),
            VK_TAB | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                let all = self.spots();
                self.focus = Some(self.focus.map_or(self.shelf, |i| next(i, key, &all)));
            }
            _ => {}
        }
        None
    }
    pub fn frame(&mut self, dt: f32, now: &Now) {
        if !self.open {
            return;
        }
        if self.left() {
            return self.close();
        }
        self.pulling(dt);
        let (grows, first) = (self.moving(), self.age == 0.0);
        self.age += dt;
        self.joy += dt;
        let view = View { now: *now, shelf: self.shelf, page: self.page, look: self.look, spin: self.spin, over: self.over(), focus: self.focus, dark: sys::dark() };
        if !grows && self.shown.as_ref() == Some(&view) {
            return;
        }
        develop(&mut self.pictures, &view);
        self.scene.set(&view, self.k);
        let part = (self.age / GROWS).min(1.0);
        self.layer.solid = part;
        let (k, up) = (self.k, ((1.0 - part) * 8.0 * self.k).round());
        let size = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
        let (pictures, scene, joy) = (&self.pictures, &self.scene.dots, self.joy);
        let done = self.layer.show(self.at.0 as i32, (self.at.1 + up) as i32, size(WIDE), size(HIGH), |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, &view, pictures, scene, joy)));
        self.shown = done.is_ok().then_some(view);
        if first {
            self.layer.raise();
            sys::to_front(self.layer.hwnd.0 as isize);
            self.front = sys::front();
        }
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let mut yours = Yours::default();
        yours.take(Slot::Tree, 5);
        let mut decor = Decor::default();
        decor.put(Slot::Tree, Some(5));
        let mut wear = dress::BARE;
        wear.wear(0, Some(3));
        let things = std::array::from_fn(|i| THINGS[i].price == 0 || i == 3);
        let mut seized = ([false; MANY], Yours::default());
        (seized.0[dress::of(0).nth(5).unwrap()], seized.0[dress::of(0).nth(7).unwrap()]) = (true, true);
        seized.1.take(Slot::Tree, 3);
        let now = Now { vi: true, who: (0, 4), shape: 1.0, figure: Figure::Free, mop: 0.0, young: 0.0, wear, coins: 28, things, yours, seized, decor, room: true };
        let house = |s: Slot, i| Some(Ware::House(s, i));
        let first = |shelf: usize, n: usize| stock(shelf).get(n).copied();
        let some = [
            ("open", 0, 0, None, false, true),
            ("head", 0, 1, first(0, 12), false, true),
            ("head-side", 0, 1, first(0, 12), false, true),
            ("head-back", 0, 1, first(0, 12), false, true),
            ("neck-dark", 1, 0, first(1, 5), true, true),
            ("body-en", 2, 1, first(2, 13), false, false),
            ("wall", 3, 0, house(Slot::Wall, 4), false, true),
            ("floor-dark", 4, 0, house(Slot::Floor, 6), true, true),
            ("nothing-yet", 6, 0, None, false, true),
            ("curtain", 5, 0, house(Slot::Curtain, 6), false, true),
            ("rug", 6, 0, house(Slot::Rug, 3), false, true),
            ("closet-en", 7, 0, house(Slot::Closet, 3), false, false),
            ("tree", 8, 0, house(Slot::Tree, 5), false, true),
            ("clock", 9, 0, house(Slot::Picture, 5), false, true),
            ("picture-dark", 9, 0, house(Slot::Picture, 5), true, true),
            ("shelf", 10, 0, house(Slot::Shelf, 0), false, true),
            ("corner", 11, 0, house(Slot::Corner, 5), false, true),
        ];
        let (w, h) = ((WIDE + 2.0 * RIM) * 1.25, (HIGH + 2.0 * RIM) * 1.25);
        let mut scene = Scene::new();
        for (name, shelf, page, look, dark, vi) in some {
            let spin = if name.ends_with("side") { TAU * 0.3 } else if name.ends_with("back") { TAU * 0.5 } else { 0.0 };
            let view = View { now: Now { vi, ..now }, shelf, page, look, spin, over: Some(SHELVES + 1), focus: None, dark };
            let mut pictures = HashMap::new();
            develop(&mut pictures, &view);
            scene.set(&view, 1.25);
            sheet::png(&format!("{dir}/shop-{name}.png"), w as u32, h as u32, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, 1.25, |pen| paint(pen, &view, &pictures, &scene.dots, 9.0)))?;
        }
        Ok(())
    }
}
/// The key of a picture: this thing in the colour it would have.
fn key(now: &Now, w: Ware) -> Option<(Ware, u32)> {
    match w {
        Ware::House(s, i) => Some((w, now.decor.dye_of(s, i))),
        Ware::Wear(_) => None,
    }
}
/// Every picture that this needs and that is not there yet.
fn develop(all: &mut Pictures, v: &View) {
    for w in stock(v.shelf).into_iter().skip(v.page * PAGE).take(PAGE) {
        let (Some(key), Ware::House(s, i)) = (key(&v.now, w), w) else { continue };
        if !all.contains_key(&key) {
            if let Ok(p) = Sample::new(s, i, (170, 120)) {
                all.insert(key, p.dyed(key.1));
            }
        }
    }
}

/// A picture in the middle of its place, not larger than that.
fn put(pen: &Pen, all: &Pictures, now: &Now, w: Ware, r: Box2) {
    let Some((w, h, dots)) = key(now, w).and_then(|k| all.get(&k)) else { return };
    let Some(sheet) = pen.sheet(*w, *h, dots) else { return };
    let (w, h) = (*w as f32, *h as f32);
    let k = (r.w / w).min(r.h / h);
    pen.piece(&sheet, bx(0.0, 0.0, w, h), bx(r.x + (r.w - w * k) / 2.0, r.y + (r.h - h * k) / 2.0, w * k, h * k), 1.0);
}
/// The cat with this on, turned like this.
fn model(pen: &Pen, now: &Now, wear: Outfit, (face, spin): (f32, f32), keep: bool, (x, y, k): (f32, f32, f32)) {
    pen.at(x, y, k, |pen| {
        cat::paint(pen, &Look { breed: of(now.who), pose: of(now.who).pose(Act::Sit, 0.0, 0.0).aged(now.young).built(now.figure), t: 0.0, face, spin, shadow: 0.7, behind: false, shape: now.shape, mop: now.mop, wear, keep })
    });
}
/// What it has on its back can only be seen from the side.
fn side(wear: &Outfit) -> (f32, f32) {
    wear.worn(2).map_or((0.0, 0.0), dress::turned)
}
/// A number with its coin before it, `x` in the middle.
fn price(pen: &Pen, n: u32, x: f32, y: f32, size: f32, c: Ink) {
    let text = n.to_string();
    let wide = pen.wide(&text, FONT, size, 650);
    let from = x - (wide + size + 3.0) / 2.0;
    coin::one(pen, from + size * 0.46, y, size * 0.46);
    pen.text(&text, bx(from + size + 3.0, y - 10.0, wide + 6.0, 20.0), FONT, size, 650, Align::Left, c);
}

fn paint(pen: &Pen, v: &View, pictures: &Pictures, scene: &(usize, usize, Vec<u8>), joy: f32) {
    let (c, now): (&Colours, &Now) = (if v.dark { &DARK } else { &LIGHT }, &v.now);
    let t = |en: &'static str, vi: &'static str| if now.vi { vi } else { en };
    let card = bx(RIM, RIM, WIDE, HIGH);
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(card.x - by, card.y - by + 3.0, card.w + by * 2.0, card.h + by * 2.0 - 1.0), 20.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(card, 20.0, ink(c.card));
    pen.round_edge(bx(card.x + 0.5, card.y + 0.5, card.w - 1.0, card.h - 1.0), 19.5, 1.0, ink(c.line));
    pen.text(t("Shop", "Cửa hàng"), bx(RIM + 22.0, RIM + 9.0, 200.0, 28.0), FONT, 15.0, 650, Align::Left, ink(c.text));
    // What you have.
    let text = now.coins.to_string();
    let wide = pen.wide(&text, FONT, 14.0, 650) + 34.0;
    let purse = bx(RIM + WIDE - 50.0 - wide, RIM + 10.0, wide, 26.0);
    pen.round_box(purse, 13.0, ink(c.track));
    coin::one(pen, purse.x + 14.0, purse.y + 13.0, 7.5);
    pen.text(&text, bx(purse.x + 25.0, purse.y, wide, 26.0), FONT, 14.0, 650, Align::Left, ink(c.text));

    for (i, name) in [(0, t("For the cat", "Cho mèo")), (3, t("For the room", "Cho nhà"))] {
        let r = shelf(i);
        pen.text(name, bx(r.x + 10.0, r.y - 22.0, r.w, 20.0), FONT, 11.5, 400, Align::Left, ink(c.dim));
    }
    let chosen = if v.dark { 0x6a5426 } else { 0xf3dcae };
    let [wall, moon, ground] = if v.dark { [0x3f6660, 0x55807a, 0x2f4e4a] } else { [0x7fb3a8, 0xa3cbc2, 0x5f978c] };

    // The one you look at.
    let s = STAGE;
    let show = SHOW;
    pen.round_box(s, 14.0, ink(c.track));
    pen.round_box(show, 14.0, ink(ground));
    pen.round_box(bx(show.x, show.y, show.w, 160.0), 14.0, ink(wall));
    pen.round_box(bx(show.x, show.y + 30.0, show.w, 132.0), 0.0, ink(wall));
    let mid = show.x + show.w / 2.0;
    match v.look {
        _ if v.shelf >= 3 => {
            if let Some(sheet) = pen.sheet(scene.0, scene.1, &scene.2) {
                pen.piece(&sheet, bx(0.0, 0.0, scene.0 as f32, scene.1 as f32), show, 1.0);
            }
        }
        what => {
            pen.oval(mid, show.y + 100.0, 78.0, 78.0, ink(moon));
            // It stands on a plate that goes round.
            let ground = show.y + 172.0;
            pen.oval(mid, ground + 5.0, 74.0, 17.0, ink(0xc9861a));
            pen.oval(mid, ground, 74.0, 17.0, ink(YARN));
            let mut wear = now.wear;
            let mut way = side(&wear);
            if let Some(i) = worn(what) {
                wear.wear(dress::slot(i), Some(i));
                way = dress::turned(i);
                way.1 += v.spin;
            }
            model(pen, now, wear, way, v.spin == 0.0, (mid, ground + 4.0, 1.62));
        }
    }
    // Under it what there is to say about it.
    let under = show.bottom() + 8.0;
    match v.look {
        Some(w) => {
            pen.text(w.name(now.vi), bx(s.x + 8.0, under, s.w - 16.0, 24.0), FONT, 15.0, 650, Align::Center, ink(c.text));
            // On two lines if one is not enough.
            let line = w.line(now.vi);
            for (i, part) in fold(pen, line, s.w - 24.0).iter().enumerate() {
                pen.text(part, bx(s.x + 6.0, under + 24.0 + i as f32 * 16.0, s.w - 12.0, 18.0), FONT, 12.0, 400, Align::Center, ink(c.text));
            }
        }
        None => pen.text(if v.shelf < 3 { t("Click something to see it here", "Bấm vào món để xem thử") } else { t("Your room. Click something to see it there", "Phòng của bạn. Bấm vào món để xem thử") }, bx(s.x + 8.0, under + 24.0, s.w - 16.0, 24.0), FONT, 13.0, 400, Align::Center, ink(c.dim)),
    }

    let all = stock(v.shelf);
    let mine = all.iter().filter(|w| now.has(**w)).count();
    let foot = RIM + HIGH - 44.0;
    let note = if now.vi { format!("Đã có {mine}/{}", all.len()) } else { format!("{mine} of {} yours", all.len()) };
    pen.text(&note, bx(RIM + GRID + 6.0, foot, 160.0, 28.0), FONT, 12.0, 400, Align::Left, ink(c.dim));
    let looked = v.over.or(v.focus);
    for (i, (r, p)) in v.spots().into_iter().enumerate() {
        let on = looked == Some(i);
        let x = r.x + r.w / 2.0;
        match p {
            Pick::Shelf(n) => {
                let here = v.shelf == n;
                if here || on {
                    pen.round_box(bx(r.x, r.y + 1.0, r.w, r.h - 2.0), 9.0, ink(if here { chosen } else { c.track }));
                }
                let name = if n < 3 { t(dress::SLOTS[n].0, dress::SLOTS[n].1) } else { Slot::ROOM[n - 3].name(now.vi) };
                pen.text(name, bx(r.x + 10.0, r.y, r.w - 12.0, r.h), FONT, 13.0, if here { 650 } else { 400 }, Align::Left, ink(c.text));
            }
            Pick::Look(w) => {
                let (looks, uses, has) = (v.look == Some(w), now.uses(w), now.has(w));
                let r = bx(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0);
                if looks || on {
                    pen.round_box(r, 11.0, ink(if looks { chosen } else { c.track }));
                }
                let place = bx(r.x + 7.0, r.y + 6.0, r.w - 14.0, 56.0);
                match w {
                    Ware::Wear(i) => {
                        // The part of the cat it is for, from near.
                        let (k, up) = [(1.08, 57.0), (1.5, 33.0), (1.12, 24.0)][dress::slot(i)];
                        // From further away, if it hangs over its head.
                        let (k, up) = if dress::aloft(&dress::BARE.only(Some(i))) > 0.0 { (0.78, 70.0) } else { (k, up) };
                        let near = bx(x - 31.0, place.y - 2.0, 62.0, 62.0);
                        pen.round_box(near, 9.0, ink(moon));
                        pen.within(near, |pen| {
                            let wear = now.wear.only(Some(i));
                            model(pen, now, wear, side(&wear), true, (x, near.y + 31.0 + up * k, k))
                        });
                        let back = if looks { chosen } else if on { c.track } else { c.card };
                        pen.round_edge(bx(near.x - 2.0, near.y - 2.0, near.w + 4.0, near.h + 4.0), 11.0, 4.0, ink(back));
                    }
                    _ => put(pen, pictures, now, w, place),
                }
                if now.gone(w) {
                    let text = t("Seized", "Đã thu hồi");
                    let wide = pen.wide(text, FONT, 10.5, 650) + 27.0;
                    let tag = bx(x - wide / 2.0, place.bottom() - 15.0, wide, 17.0);
                    pen.round_box(tag, 8.5, ink(SEIZED));
                    pen.text("\u{E72E}", bx(tag.x + 6.0, tag.y, 11.0, tag.h), ICONS, 9.0, 400, Align::Center, ink(0xffffff));
                    pen.text(text, bx(tag.x + 20.0, tag.y - 0.5, wide, tag.h), FONT, 10.5, 650, Align::Left, ink(0xffffff));
                }
                let name = w.name(now.vi);
                let size = 12.0 * ((r.w - 4.0) / pen.wide(name, FONT, 12.0, 650)).min(1.0);
                pen.text(name, bx(r.x, r.bottom() - 37.0, r.w, 18.0), FONT, size, 650, Align::Center, ink(c.text));
                let y = r.bottom() - 11.0;
                if has {
                    let what = match (w, uses) {
                        (Ware::Wear(_), true) => t("Wearing it", "Đang mặc"),
                        (_, true) => t("In the room", "Đang dùng"),
                        _ => t("Yours", "Đã có"),
                    };
                    pen.text(what, bx(r.x, y - 9.0, r.w, 17.0), FONT, 11.5, 400, Align::Center, ink(c.dim));
                } else {
                    price(pen, w.price(), x, y, 12.0, ink(if w.price() <= now.coins { c.text } else { c.dim }));
                }
            }
            Pick::Turn => {
                let text = t("Pull it to turn it round", "Kéo để xoay mèo");
                pen.text(text, bx(r.x, r.bottom() - 19.0, r.w, 17.0), FONT, 11.5, if on { 650 } else { 400 }, Align::Center, ink(0xffffff));
            }
            Pick::Before | Pick::After => {
                if on {
                    pen.round_box(r, 9.0, ink(c.track));
                }
                pen.text(if p == Pick::Before { "\u{E76B}" } else { "\u{E76C}" }, r, ICONS, 11.0, 400, Align::Center, ink(c.text));
                if p == Pick::Before {
                    pen.text(&format!("{}/{}", v.page + 1, pages(v.shelf)), bx(r.right(), r.y, 34.0, r.h), FONT, 12.0, 600, Align::Center, ink(c.text));
                }
            }
            Pick::Till => {
                let Some(w) = v.look else { continue };
                let does = now.till(w);
                let y = r.y + r.h / 2.0;
                let quiet = |text: &str| {
                    pen.round_box(r, 11.0, ink(c.line));
                    pen.text(text, r, FONT, 13.0, 600, Align::Center, ink(c.dim));
                };
                let loud = |ground: u32, colour: u32| {
                    if on {
                        pen.round_box(bx(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0), 13.0, ink(c.text));
                    }
                    pen.round_box(r, 11.0, ink(ground));
                    ink(colour)
                };
                match does {
                    Some(Pick::Buy(_)) => {
                        let colour = loud(YARN, 0x33291c);
                        let (text, n) = (t("Buy", "Mua"), w.price().to_string());
                        let (a, b) = (pen.wide(text, FONT, 14.0, 650), pen.wide(&n, FONT, 14.0, 650));
                        let from = x - (a + b + 26.0) / 2.0;
                        pen.text(text, bx(from, r.y, a + 6.0, r.h), FONT, 14.0, 650, Align::Left, colour);
                        coin::one(pen, from + a + 15.0, y, 7.0);
                        pen.text(&n, bx(from + a + 26.0, r.y, b + 6.0, r.h), FONT, 14.0, 650, Align::Left, colour);
                    }
                    Some(Pick::Visit) => {
                        let colour = loud(ground, 0xffffff);
                        pen.text(t("Go and see the room", "Vào phòng xem"), r, FONT, 13.5, 650, Align::Center, colour);
                    }
                    Some(_) => {
                        let colour = loud(ground, 0xffffff);
                        let text = if matches!(w, Ware::Wear(_)) { t("Put it on", "Mặc vào") } else { t("Put it in the room", "Đặt vào phòng") };
                        pen.text(text, r, FONT, 13.5, 650, Align::Center, colour);
                    }
                    None if !now.has(w) => {
                        let n = w.price() - now.coins;
                        quiet(&if now.vi { format!("Còn thiếu {n} xu") } else { format!("{n} coins short") });
                    }
                    None => quiet(if matches!(w, Ware::Wear(_)) { t("Wearing it", "Đang mặc") } else { t("In the room", "Đang ở trong phòng") }),
                }
            }
            Pick::Close => {
                if on {
                    pen.round_box(r, 14.0, ink(c.track));
                }
                pen.text("\u{E711}", r, ICONS, 11.5, 400, Align::Center, ink(if on { c.text } else { c.dim }));
            }
            _ => {}
        }
        if v.focus == Some(i) {
            pen.round_edge(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 10.0, 2.0, ink(if v.dark { c.text } else { YARN }));
        }
    }
    if joy < 1.2 {
        // It is yours!
        for i in 0..18 {
            let (a, k) = (i as f32 * 2.4, joy / 1.2);
            let r = (36.0 + 70.0 * ((i * 7 % 18) as f32 / 18.0)) * (1.0 - (-k * 4.0).exp());
            let (x, y) = (mid + a.sin() * r, show.y + 104.0 - a.cos() * r + 40.0 * k * k);
            let one = [0xf28aa0, 0xffd66b, 0x6fc1c9, 0x9bc96b, 0xffffff][i % 5];
            pen.oval(x, y, 3.4 * (1.0 - k * 0.6), 3.4 * (1.0 - k * 0.6), Ink(one, (1.4 * (1.0 - k)).min(1.0)));
        }
    }
}
/// One line, or two that are about as long as each other.
fn fold(pen: &Pen, text: &str, most: f32) -> Vec<String> {
    if pen.wide(text, FONT, 12.0, 400) <= most {
        return vec![text.into()];
    }
    let words: Vec<&str> = text.split(' ').collect();
    let at = (1..words.len()).min_by_key(|i| words[..*i].join(" ").chars().count().abs_diff(words[*i..].join(" ").chars().count())).unwrap_or(1);
    vec![words[..at].join(" "), words[at..].join(" ")]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    fn now(coins: u32) -> Now {
        Now { vi: true, who: (0, 0), shape: 1.0, figure: Figure::Free, mop: 0.0, young: 0.0, wear: dress::BARE, coins, things: std::array::from_fn(|i| THINGS[i].price == 0), yours: Yours::default(), seized: ([false; MANY], Yours::default()), decor: Decor::default(), room: true }
    }
    fn shop() -> Shop {
        let mut s = Shop::new(&Studio::new().unwrap(), w!("Static")).unwrap();
        s.open(&sample(), (900.0, 700.0, 1300.0, 1000.0), None);
        s
    }
    fn click(s: &mut Shop, p: Pick, now: &Now) -> Option<Pick> {
        let i = s.spots().iter().position(|x| x.1 == p).unwrap_or_else(|| panic!("{p:?}"));
        s.pick(i, now)
    }
    #[test]
    fn everything_has_its_place() {
        for at in 0..SHELVES {
            assert!(pages(at) <= 3, "{at}");
            for page in 0..pages(at) {
                let all = spots(at, page, at < 3);
                for (i, (a, p)) in all.iter().enumerate() {
                    assert!(a.x >= RIM && a.right() <= RIM + WIDE && a.y >= RIM && a.bottom() <= RIM + HIGH, "{p:?}");
                    assert!(all[i + 1..].iter().all(|(b, _)| a.right() <= b.x + 0.01 || b.right() <= a.x + 0.01 || a.bottom() <= b.y + 0.01 || b.bottom() <= a.y + 0.01), "{p:?}");
                }
            }
        }
    }
    /// All that has a price is on some shelf, once.
    #[test]
    fn everything_is_for_sale() {
        let all: Vec<Ware> = (0..SHELVES).flat_map(|s| (0..pages(s)).flat_map(move |p| spots(s, p, false))).filter_map(|s| if let Pick::Look(w) = s.1 { Some(w) } else { None }).collect();
        assert_eq!(all.len(), MANY + Slot::ROOM.iter().map(|s| s.styles().len()).sum::<usize>());
        assert!(all.iter().enumerate().all(|(i, w)| !all[..i].contains(w)));
        assert_eq!(all.iter().filter(|w| matches!(w, Ware::House(..)) && w.price() > 0).count(), 36);
        assert!(all.iter().all(|w| w.price() == 0 || (10..=30).contains(&w.price())));
    }
    #[test]
    fn looking_is_free_and_buying_is_not() {
        let mut s = shop();
        let (poor, rich) = (now(29), now(30));
        assert_eq!((s.look, s.tries()), (None, None));
        // Nothing is chosen, so there is nothing to pay.
        assert_eq!(click(&mut s, Pick::Till, &rich), None);
        let tent = Ware::House(Slot::Corner, 4);
        assert_eq!(click(&mut s, Pick::Shelf(tent.shelf()), &rich), None);
        assert_eq!(click(&mut s, Pick::Look(tent), &rich), None);
        assert_eq!(s.tries(), Some((Slot::Corner, 4)));
        assert_eq!(click(&mut s, Pick::Till, &poor), None);
        assert_eq!(click(&mut s, Pick::Till, &rich), Some(Pick::Buy(tent)));
        // Yours: into the room with it, and once it is there, there is only the room to see.
        let mut has = rich;
        has.yours.take(Slot::Corner, 4);
        assert_eq!(click(&mut s, Pick::Till, &has), Some(Pick::Use(tent)));
        has.decor.put(Slot::Corner, Some(4));
        assert_eq!(click(&mut s, Pick::Till, &has), None);
        assert_eq!(click(&mut s, Pick::Till, &Now { room: false, ..has }), Some(Pick::Visit));
        // Once more, and it is put back. Another shelf puts it back, too.
        click(&mut s, Pick::Look(tent), &rich);
        assert_eq!(s.tries(), None);
        click(&mut s, Pick::Look(tent), &rich);
        click(&mut s, Pick::Shelf(0), &rich);
        assert_eq!((s.look, s.shelf), (None, 0));
        s.look = Some(tent);
        s.close();
        assert!(s.tries().is_none() && !s.is_open() && s.just_was());
    }
    /// Every one of them stands in your room, all of it to be seen, and what you look at is what makes the difference.
    #[test]
    fn you_see_it_in_your_room() {
        let mut scene = Scene::new();
        let view = |look: Option<Ware>, shelf| View { now: now(30), shelf, page: 0, look, spin: 0.0, over: None, focus: None, dark: false };
        for s in Slot::ALL {
            let (x, y, w, h) = camera(Some(s));
            let (a, b, wide, high) = s.frame();
            let (a, b) = (a - diorama::LEFT, diorama::TOP - b);
            assert!(x <= a + 1.0 && a + wide <= x + w + 1.0 && y <= b + 1.0 && b + high <= y + h + 1.0, "{s:?}");
            let mut seen: Vec<Vec<u8>> = vec![];
            for i in 0..s.styles().len() {
                let ware = Ware::House(s, i);
                scene.set(&view(Some(ware), ware.shelf()), 1.0);
                assert_eq!((scene.dots.0, scene.dots.1), (SHOW.w as usize, SHOW.h as usize));
                assert!(!seen.contains(&scene.dots.2), "{s:?} {i}");
                seen.push(scene.dots.2.clone());
            }
        }
        // Nothing chosen: the room as it is, and it is there also when the real one is put away.
        scene.set(&view(None, 6), 1.0);
        assert_eq!(scene.of, Some((Decor::default(), None, 1.0f32.to_bits())));
        assert_eq!(scene.dots.2[3], 0);
        assert!(scene.dots.2.chunks(4).filter(|d| d[3] == 255).count() > 30_000);
    }
    #[test]
    fn it_opens_at_what_you_asked_for() {
        let mut s = shop();
        for at in 0..SHELVES {
            for w in stock(at) {
                s.open(&sample(), (900.0, 700.0, 1300.0, 1000.0), Some(w));
                assert!(s.look == Some(w) && s.spots().iter().any(|x| x.1 == Pick::Look(w)), "{w:?}");
            }
        }
    }
    #[test]
    fn the_keys_reach_everything() {
        for at in [0, 5] {
            let all = spots(at, 0, at < 3);
            let mut seen = vec![0];
            let mut i = 0;
            while i < seen.len() {
                for key in [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN] {
                    let j = next(seen[i], key, &all);
                    if !seen.contains(&j) {
                        seen.push(j);
                    }
                }
                i += 1;
            }
            assert_eq!(seen.len(), all.len(), "{at}");
        }
        // Another page keeps the keys on the button.
        let mut s = shop();
        s.focus = spots(0, 0, false).iter().position(|x| x.1 == Pick::After);
        assert_eq!(s.key(VK_RETURN, &now(0)), None);
        assert_eq!((s.page, spots(0, 1, false)[s.focus.unwrap()].1), (1, Pick::After));
        s.wheel(1.0);
        assert_eq!(s.page, 0);
        // And after the last one comes the first.
        (0..pages(0)).for_each(|_| s.wheel(-1.0));
        assert_eq!(s.page, 0);
        assert_eq!(s.key(VK_ESCAPE, &now(0)), Some(Pick::Close));
    }
    /// What you look at for the cat goes round by itself until you turn it, and then as far as you turn it.
    #[test]
    fn it_can_be_seen_from_all_sides() {
        let (mut s, now) = (shop(), now(0));
        let hat = |n: usize| Pick::Look(Ware::Wear(n));
        let same = |a: f32, b: f32| (a - b).rem_euclid(TAU).min((b - a).rem_euclid(TAU)) < 0.05;
        s.age = 9.0;
        // Nothing on, nothing to turn. Nor is there for what stands in the room.
        s.pulling(1.0);
        assert!(!s.moving() && s.spin == 0.0 && !s.spots().iter().any(|x| x.1 == Pick::Turn));
        click(&mut s, hat(0), &now);
        assert!(s.moving() && s.spin == 0.0);
        s.pulling(ROUND / 4.0);
        assert!(same(s.spin, TAU / 4.0));
        // With the keys it is eight steps, and it stays.
        for _ in 0..8 {
            assert_eq!(click(&mut s, Pick::Turn, &now), None);
        }
        s.pulling(1.0);
        assert!(same(s.spin, TAU / 4.0) && !s.moving());
        // Another one begins with its best side.
        click(&mut s, hat(1), &now);
        assert!(s.turns && s.spin == 0.0);
        // From one side of its place to the other is once round, and it follows the hand all the way.
        let hand = |s: &Shop, x: f32| sys::HAND.set(Some(((s.at.0 + x * s.k).round() as i32, 700)));
        s.mouse = (SHOW.x + 1.0, SHOW.y + 80.0);
        hand(&s, SHOW.x);
        assert_eq!(s.press(&now), None);
        assert!(s.pulls.is_some() && s.moving() && s.look == Some(Ware::Wear(1)));
        for i in 1..=4 {
            s.pulls = s.pulls.or(Some(SHOW.x + SHOW.w * (i - 1) as f32 / 4.0));
            hand(&s, SHOW.x + SHOW.w * i as f32 / 4.0);
            s.pulling(0.01);
            assert!(same(s.spin, -(i as f32) * TAU / 4.0), "{i} {}", s.spin);
        }
        sys::HAND.set(None);
        // The keys stay where they are when there is one thing less to click.
        let at = |s: &Shop, p: Pick| s.spots().iter().position(|x| x.1 == p);
        s.focus = at(&s, Pick::Close);
        click(&mut s, hat(1), &now);
        assert!(s.look.is_none() && !s.moving() && s.focus.is_some() && s.focus == at(&s, Pick::Close));
        let rug = Ware::House(Slot::Rug, 3);
        click(&mut s, Pick::Shelf(rug.shelf()), &now);
        click(&mut s, Pick::Look(rug), &now);
        assert!(!s.turns && at(&s, Pick::Turn).is_none());
    }
    #[test]
    fn it_fits_on_the_screen() {
        for w in [sample(), World { islands: vec![], floor: 60.0, ..sample() }] {
            for by in [(1300.0, 700.0, 1800.0, 1010.0), (300.0, 700.0, 800.0, 1010.0), (1800.0, 1020.0, 1840.0, 1060.0)] {
                let (x, y) = faces::beside(&w, by, SIZE);
                let (x, y) = (x + RIM * w.k, y + RIM * w.k);
                assert!(x >= w.left && x + WIDE * w.k <= w.right && y >= w.top && y + HIGH * w.k <= w.bottom, "{x} {y}");
            }
        }
    }
}
