//! The playroom. It grows out of the taskbar, always at the same place, and the cat moves in. Round buttons on its wall
//! open what else there is: breeds, the toy box, settings.
use crate::breed::{Fur, BREEDS};
use crate::cat::{self, Look, ABOVE};
use crate::config::{Config, Lang, SIZES};
use crate::diorama::{HIGH, LEFT, TOP, WIDE};
use crate::layer::Layer;
use crate::life::Mood;
use crate::pen::{bx, hull, ink, Align, Box2, Ink, Pen, Studio};
use crate::pose::{pose, Act};
use crate::props::{News, Prop, Props, Seen, Sheets};
use crate::sheet;
use crate::toys::Toy;
use crate::world::{Den, Island, Perch, Spot, World};
use crate::{faces, plug, sys, toybox};
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Painting that waits until everything has its place.
type Strokes = Vec<Box<dyn Fn(&Pen)>>;
type Choice = (&'static str, bool, Do);

pub const FONT: &str = "Segoe UI Variable Text";
pub const ICONS: &str = "Segoe Fluent Icons";
const DAY: &[u8] = include_bytes!("../res/room-day.png");
const NIGHT: &[u8] = include_bytes!("../res/room-night.png");
/// At night, after the lamp has fallen off the shelf.
const DARKER: &[u8] = include_bytes!("../res/room-dark.png");
/// What comes loose, and the shadows of it. See `props`.
const LOOSE: [&[u8]; 2] = [include_bytes!("../res/loose-day.png"), include_bytes!("../res/loose-night.png")];
const BITS: [&[u8]; 2] = [include_bytes!("../res/bits-day.png"), include_bytes!("../res/bits-night.png")];
const SHADES: [&[u8]; 2] = [include_bytes!("../res/shades-day.png"), include_bytes!("../res/shades-night.png")];
/// Seconds it takes to grow, and to sink.
const GROWS: f32 = 0.42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Breeds,
    /// What the chosen breed can wear. It comes after `Breeds`.
    Coats,
    Settings,
}
/// What a place in the room does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Show(Tab),
    Close,
    /// All it can do, on a card above the room.
    Faces,
    /// The toy box, on another one.
    Toys,
    /// Come here, to this place on the screen.
    Come(f32, f32),
    Take(Toy),
    Breed(usize),
    /// One of the coats of the breed.
    Coat(usize),
    Size(u32),
    Right(bool),
    Mood(Mood),
    Hunts(bool),
    Guests(bool),
    Autostart(bool),
    Nest(bool),
    Hides(bool),
    Follow(bool),
    Lang(Lang),
}

pub struct Colours {
    pub card: u32,
    pub line: u32,
    pub text: u32,
    pub dim: u32,
    pub track: u32,
    pub knob: u32,
}
pub const LIGHT: Colours = Colours { card: 0xfdf6e7, line: 0xe3d3b3, text: 0x33261c, dim: 0x7d6a58, track: 0xecdfc6, knob: 0xffffff };
pub const DARK: Colours = Colours { card: 0x2b2624, line: 0x463d38, text: 0xf7efe3, dim: 0xb8a999, track: 0x3d3531, knob: 0x6a5c54 };
pub const YARN: u32 = 0xf0b62f;

/// Where cats can stand, from left to right in units of the room, and how high it is there.
const GROUND: [(f32, f32, f32); 4] = [(-308.0, 183.0, 0.0), (183.0, 225.0, 43.3), (225.0, 280.0, 85.3), (280.0, 308.0, 0.0)];
/// Where else: from where to where, and how high in the picture.
const PERCHES: [(Spot, f32, f32, f32); 5] =
    [(Spot::Sill, -140.0, -16.0, 128.0), (Spot::Shelf, 27.0, 137.0, 162.0), (Spot::Rod, -158.0, 2.0, 224.0), (Spot::Chest, 44.0, 96.0, 40.5), (Spot::Carton, -231.0, -179.0, 30.5)];
/// The middle of the rug.
const REST: f32 = -40.0;
/// The chest of toys in the picture.
const CHEST: Box2 = bx(40.0 - LEFT, TOP - 52.0, 60.0, 64.0);

pub fn vi(c: &Config) -> bool {
    c.lang.map_or_else(sys::vietnamese, |l| l == Lang::Vi)
}

/// Where it stands, in pixels of the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    left: f32,
    /// The top of the bar, and the end of the screen or of what is behind the bar.
    base: f32,
    end: f32,
    k: f32,
}
impl Place {
    /// A place on the screen in units of the room.
    fn within(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.left) / self.k + LEFT, (self.base - y) / self.k - (HIGH - TOP))
    }
    fn tell(&self, props: &mut Props) -> Vec<(f32, f32, bool)> {
        let at = |x: f32, v: f32| (self.left + (x - LEFT) * self.k, self.base - (HIGH - TOP + v) * self.k);
        let tell = |n: News| match n {
            News::Fell(_, x, v) => (at(x, v).0, at(x, v).1, false),
            News::Crash(_, x, v) => (at(x, v).0, at(x, v).1, true),
        };
        props.news.drain(..).map(tell).collect()
    }
}
/// On the islands when there are some, else over the taskbar next to the corner of the cat. The corner stays free.
fn place(w: &World, right: bool) -> Place {
    let k = w.k;
    let wide = WIDE * k;
    let free = 96.0 * k;
    let (x0, x1) = w.islands.iter().fold((f32::MAX, f32::MIN), |m, i| (m.0.min(i.x0), m.1.max(i.x1)));
    let left = match (right, w.islands.is_empty()) {
        (true, true) => w.right - free - wide,
        (true, false) => x1.min(w.right - free) - wide,
        (false, true) => w.left + free,
        (false, false) => x0.max(w.left + free),
    };
    let left = left.min(w.right - wide - 4.0 * k).max(w.left + 4.0 * k).round();
    // A panel that is open on an island does not carry the room.
    let tops = w.islands.iter().filter(|i| i.x1 > left && i.x0 < left + wide && w.floor - i.top < 110.0 * k).map(|i| i.top);
    let base = tops.fold(f32::MAX, f32::min);
    let base = if base == f32::MAX { w.floor } else { base };
    if base - HIGH * k < w.top {
        // The bar is at the top: it hangs below.
        let base = (w.floor + HIGH * k).round();
        return Place { left, base, end: base, k };
    }
    Place { left, base: base.round(), end: w.floor.round(), k }
}

/// Make the room part of what the cat walks on.
fn furnish(p: Place, props: &Props, w: &mut World) {
    let (x, y) = (|u: f32| p.left + (u - LEFT) * p.k, |up: f32| p.base - (HIGH - TOP + up * ABOVE.cos()) * p.k);
    let ground = GROUND.map(|(a, b, up)| Island::new(x(a), x(b), y(up)));
    let up = |v: f32| p.base - (HIGH - TOP + v) * p.k;
    let seen = props.seen();
    let bowl = seen[Prop::Bowl as usize].map_or(Prop::Bowl.home().0, |s| s.at.0) - 11.0;
    let den = Den {
        x0: x(GROUND[0].0),
        x1: x(GROUND[3].1),
        bed: x(REST),
        post: x(195.0),
        bowl: x(bowl),
        pane: x(-78.0),
        chest: x(70.0),
        bob: x(225.5),
        perches: PERCHES.map(|(spot, a, b, v)| Some(Perch { spot, x0: x(a), x1: x(b), y: up(v) })),
        loose: seen.map(|s| s.map(|s| Seen { at: (x(s.at.0), up(s.at.1)), half: (s.half.0 * p.k, s.half.1 * p.k), ..s })),
    };
    w.furnish(den, &ground);
}

struct Art {
    night: bool,
    /// The lamp is broken.
    dark: bool,
    sheets: Sheets,
    w: usize,
    h: usize,
    dots: Vec<u8>,
}
/// The room without its windows, for tests.
#[cfg(test)]
pub struct Stage {
    pub world: World,
    place: Place,
    props: Props,
}
#[cfg(test)]
impl Stage {
    pub fn new() -> Stage {
        let world = crate::world::sample();
        let mut s = Stage { place: place(&world, true), world, props: Props::new() };
        s.furnish();
        s
    }
    pub fn furnish(&mut self) {
        self.world = crate::world::sample();
        furnish(self.place, &self.props, &mut self.world);
    }
    pub fn touched(&self, p: Prop) -> bool {
        self.props.touched(p)
    }
    pub fn step(&mut self, dt: f32, events: &[crate::life::Event], h: &crate::life::Habits) -> Vec<(f32, f32, bool)> {
        use crate::life::Event;
        for e in events {
            match *e {
                Event::Paw(x, y, way, force) => {
                    self.props.paw(self.place.within(x, y), way, force, (12.0 * h.s + 4.0 * self.world.k) / self.place.k);
                }
                Event::Thud(x, y, force) => self.props.thud(self.place.within(x, y), force),
                Event::Touch(..) => {}
            }
        }
        self.props.step(dt);
        self.place.tell(&mut self.props)
    }
}

/// A window of the room and what can be clicked in it.
struct Face {
    layer: Layer,
    spots: Vec<(Box2, Do, &'static str)>,
    mouse: (f32, f32),
}
impl Face {
    fn spot(&mut self, r: Box2, d: Do, name: &'static str) -> bool {
        self.spots.push((r, d, name));
        r.has(self.mouse.0, self.mouse.1)
    }
    fn over(&self) -> Option<usize> {
        self.spots.iter().position(|s| s.0.has(self.mouse.0, self.mouse.1))
    }
}

pub struct Room {
    wall: Face,
    card: Face,
    place: Place,
    art: Option<Art>,
    props: Props,
    /// 0 is inside the bar, 1 stands on it.
    grown: f32,
    sinking: bool,
    pub tab: Option<Tab>,
    toy: Option<Toy>,
    /// The card with all it can do is open.
    cards: (bool, bool),
    /// The place the keyboard is at.
    focus: Option<usize>,
    clock: f32,
    dirty: bool,
    autostart: bool,
    pluggable: bool,
}

impl Room {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR, w: &World, cfg: &Config) -> Result<Room> {
        let face = |name| Ok::<_, Error>(Face { layer: Layer::new(studio, class, name)?, spots: vec![], mouse: (-9.0, -9.0) });
        Ok(Room {
            wall: face(w!("Purrch"))?,
            card: face(w!("Purrch menu"))?,
            place: place(w, cfg.right),
            art: None,
            props: Props::new(),
            grown: 0.0,
            sinking: false,
            tab: None,
            toy: None,
            cards: (false, false),
            focus: None,
            clock: 0.0,
            dirty: true,
            autostart: sys::autostart(),
            pluggable: plug::possible(),
        })
    }
    pub fn window(&self) -> HWND {
        self.wall.layer.hwnd
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.wall.layer.hwnd.0 as isize || h == self.card.layer.hwnd.0 as isize
    }
    pub fn front(&self) {
        unsafe {
            let _ = SetForegroundWindow(self.wall.layer.hwnd);
        }
    }
    /// The menu lies above the cat, the room below it.
    pub fn raise(&self) {
        if self.tab.is_some() {
            self.card.layer.raise();
        }
    }
    pub fn hide(&mut self) {
        self.wall.layer.hide();
        self.card.layer.hide();
        self.dirty = true;
    }
    pub fn touched(&mut self) {
        self.dirty = true;
    }
    /// Whether the cat can walk in.
    pub fn stands(&self) -> bool {
        self.grown >= 1.0 && !self.sinking
    }
    /// It has gone back into the bar.
    pub fn gone(&self) -> bool {
        self.sinking && self.grown <= 0.0
    }
    pub fn moving(&self) -> bool {
        self.sinking || self.grown < 1.0
    }
    /// Something in it is about to fall, or falls.
    pub fn busy(&self) -> bool {
        self.moving() || self.props.moving()
    }
    pub fn close(&mut self) {
        (self.sinking, self.tab, self.toy, self.dirty) = (true, None, None, true);
    }
    pub fn closing(&self) -> bool {
        self.sinking
    }
    pub fn stay(&mut self) {
        if std::mem::take(&mut self.sinking) {
            // Closed is closed: everything is back in its place.
            (self.props, self.art) = (Props::new(), None);
        }
    }
    /// A new screen, another size of its parts, or the other corner.
    pub fn settle(&mut self, w: &World, cfg: &Config) {
        let p = place(w, cfg.right);
        if p != self.place {
            (self.place, self.dirty) = (p, true);
        }
    }
    /// Is it still where it can be? Islands grow and shrink all the time; that does not move it.
    pub fn fits(&self, w: &World) -> bool {
        let p = self.place;
        p.k == w.k && p.left >= w.left && p.left + WIDE * p.k <= w.right && (p.end == w.floor.round() || p.end > w.floor)
    }
    /// Make the room part of what the cat walks on.
    pub fn furnish(&self, w: &mut World) {
        if !self.stands() {
            return;
        }
        furnish(self.place, &self.props, w);
    }
    /// A paw comes there, moving to the side `way`. `reach` is in pixels, too.
    pub fn paw(&mut self, x: f32, y: f32, way: f32, force: f32, reach: f32) {
        if self.stands() {
            let at = self.place.within(x, y);
            self.props.paw(at, way, force, reach / self.place.k);
        }
    }
    /// The cat lands there.
    pub fn thud(&mut self, x: f32, y: f32, force: f32) {
        if self.stands() {
            let at = self.place.within(x, y);
            self.props.thud(at, force);
        }
    }
    /// What has fallen since the last time: where on the screen, and whether it has reached the floor.
    pub fn news(&mut self) -> Vec<(f32, f32, bool)> {
        self.place.tell(&mut self.props)
    }
    /// What it covers while it stands: left, top, right, bottom.
    pub fn area(&self) -> (f32, f32, f32, f32) {
        let p = self.place;
        (p.left, p.base - HIGH * p.k, p.left + WIDE * p.k, p.base)
    }
    /// Where a toy leaves the chest.
    pub fn chest(&self) -> (f32, f32) {
        let p = self.place;
        (p.left + (70.0 - LEFT) * p.k, p.base - (HIGH - TOP + 50.0) * p.k)
    }

    // Input.

    fn face(&mut self, h: isize) -> &mut Face {
        if h == self.card.layer.hwnd.0 as isize {
            &mut self.card
        } else {
            &mut self.wall
        }
    }
    /// True over something to click.
    pub fn mouse(&mut self, h: isize, x: i32, y: i32) -> bool {
        let k = self.place.k;
        let f = self.face(h);
        let was = f.over();
        f.mouse = (x as f32 / k, y as f32 / k);
        let now = f.over();
        self.dirty |= was != now;
        now.is_some()
    }
    pub fn leave(&mut self) {
        (self.wall.mouse, self.card.mouse) = ((-9.0, -9.0), (-9.0, -9.0));
        self.dirty = true;
    }
    pub fn press(&mut self, h: isize) -> Option<Do> {
        self.focus = None;
        self.dirty = true;
        let (card, Place { left, base, k, .. }) = (h == self.card.layer.hwnd.0 as isize, self.place);
        let f = self.face(h);
        match f.over().map(|i| f.spots[i].1) {
            Some(d) => self.done(d),
            None if card => None,
            None if self.tab.is_some() => {
                // A click beside the menu closes it.
                self.tab = None;
                None
            }
            None if self.toy.is_some_and(|t| t.led()) => self.done(Do::Take(self.toy?)),
            None => Some(Do::Come(left + self.wall.mouse.0 * k, base - (HIGH - self.wall.mouse.1) * k)),
        }
    }
    /// What the room can do by itself is done; the rest is for the program.
    fn done(&mut self, d: Do) -> Option<Do> {
        self.dirty = true;
        match d {
            Do::Show(t) => {
                self.tab = if self.tab == Some(t) { None } else { Some(t) };
                None
            }
            Do::Breed(_) => {
                // Now the coat.
                self.tab = Some(Tab::Coats);
                Some(d)
            }
            Do::Autostart(on) => {
                sys::set_autostart(on);
                self.autostart = sys::autostart();
                None
            }
            Do::Follow(on) => {
                if on && !self.autostart {
                    // Somebody has to be there to see Smooth come.
                    sys::set_autostart(true);
                    self.autostart = sys::autostart();
                }
                Some(d)
            }
            _ => Some(d),
        }
    }
    /// Escape goes back one step. `None` when there is nothing left to go back from.
    pub fn back(&mut self) -> Option<Option<Do>> {
        self.dirty = true;
        self.focus = None;
        if let Some(t) = self.tab.take() {
            self.tab = (t == Tab::Coats).then_some(Tab::Breeds);
            return Some(None);
        }
        self.toy.map(|t| Some(Do::Take(t)))
    }
    pub fn key(&mut self, key: VIRTUAL_KEY, cfg: &Config) -> Option<Do> {
        self.dirty = true;
        // Among the cats of a page the arrows choose at once. Enter goes from the breeds to the coats.
        let (at, n, cols) = match self.tab {
            Some(Tab::Breeds) => (cfg.breed, BREEDS.len(), COLS),
            Some(Tab::Coats) => (cfg.coat, BREEDS[cfg.breed].coats.len(), WEAR),
            _ => (0, 0, 1),
        };
        let to = match key {
            _ if n == 0 => None,
            VK_LEFT => Some((at + n - 1) % n),
            VK_RIGHT => Some((at + 1) % n),
            VK_UP => Some(at.checked_sub(cols).unwrap_or(at)),
            VK_DOWN => Some(if at + cols < n { at + cols } else { at }),
            _ => None,
        };
        if let Some(to) = to {
            self.focus = None;
            return Some(if self.tab == Some(Tab::Breeds) { Do::Breed(to) } else { Do::Coat(to) });
        }
        let d = match key {
            VK_RETURN | VK_SPACE if self.focus.is_none() && self.tab == Some(Tab::Breeds) => Some(Do::Show(Tab::Coats)),
            VK_TAB => {
                let back = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
                let n = self.wall.spots.len() + self.card.spots.len();
                self.focus = Some(match self.focus {
                    _ if n == 0 => return None,
                    None => 0,
                    Some(i) if back => (i + n - 1) % n,
                    Some(i) => (i + 1) % n,
                });
                None
            }
            VK_RETURN | VK_SPACE => {
                let i = self.focus?;
                self.wall.spots.get(i).or_else(|| self.card.spots.get(i - self.wall.spots.len())).map(|s| s.1)
            }
            _ => None,
        }?;
        self.done(d)
    }

    // Painting.

    /// Let time go by. `toy` is the one that is out.
    pub fn frame(&mut self, dt: f32, cfg: &Config, toy: Option<Toy>, cards: (bool, bool)) {
        self.clock += dt;
        if self.moving() {
            self.grown = (self.grown + if self.sinking { -dt } else { dt } / GROWS).clamp(0.0, 1.0);
            self.dirty = true;
        }
        if self.toy != toy {
            (self.toy, self.dirty) = (toy, true);
        }
        if self.cards != cards {
            (self.cards, self.dirty) = (cards, true);
        }
        if self.stands() && self.props.moving() {
            self.props.step(dt);
            self.dirty = true;
        }
        let night = sys::night();
        if self.art.as_ref().is_none_or(|a| (a.night, a.dark) != (night, self.props.dark)) {
            self.dirty = true;
        }
        // Whoever is looked at in the menu moves.
        let lively = self.tab.is_some_and(|t| t != Tab::Settings) && self.card.over().is_some();
        if (self.dirty || lively) && self.paint(cfg, night, lively && !self.dirty).is_ok() {
            self.dirty = false;
        }
    }

    fn paint(&mut self, cfg: &Config, night: bool, only_card: bool) -> Result<()> {
        let Place { left, base, end, k } = self.place;
        let (w, h) = ((WIDE * k).round() as usize, (HIGH * k).round() as usize);
        let dark = self.props.dark;
        if self.art.as_ref().is_none_or(|a| (a.night, a.dark, a.w, a.h) != (night, dark, w, h)) {
            let wall = [DAY, DAY, NIGHT, DARKER][night as usize * 2 + dark as usize];
            self.art = Some(Art { night, dark, sheets: sheets(night, dark)?, w, h, dots: sheet::picture(wall, w as u32, h as u32)? });
        }
        let vi = vi(cfg);
        if !only_card {
            let all = h as i32 + (end - base).max(0.0) as i32;
            // It comes up fast and settles a little too high, like something that springs open.
            let t = self.grown;
            let ease = if self.sinking { t * t } else { 1.0 - (1.0 - t).powi(3) * (1.0 - 1.9 * t) };
            let down = ((1.0 - ease) * h as f32).round() as i32;
            self.wall.spots.clear();
            let ready = self.stands();
            let focus = self.focus;
            let (tab, toy, cards) = (self.tab, self.toy, self.cards);
            let Room { wall, art, props, .. } = self;
            let Some(art) = art else { return Ok(()) };
            let mut nav = vec![];
            if ready {
                nav = nav_spots(wall, vi, tab, toy, cards);
            }
            let ring = focus.and_then(|i| wall.spots.get(i)).map(|s| s.0);
            let hover = wall.over().map(|i| (wall.spots[i].0, wall.spots[i].2, wall.spots[i].1));
            wall.layer.show(left as i32, base as i32 - h as i32, w as i32, all, |pen| {
                // What it stands on goes on behind the islands, down to the end of the screen.
                let i = (art.w * (art.h - 1) + art.w / 2) * 4;
                let foot = (art.dots[i + 2] as u32) << 16 | (art.dots[i + 1] as u32) << 8 | art.dots[i] as u32;
                let edge = 4.0 * k;
                if all > h as i32 {
                    pen.fill(&[(edge, h as f32 - 1.0), (w as f32 - edge, h as f32 - 1.0), (w as f32 - edge, all as f32), (edge, all as f32)], Ink(foot, ease.min(1.0)));
                }
                pen.dots(0, down, art.w, art.h, &art.dots);
                props.paint(pen, &art.sheets, 0.0, down as f32, k);
                pen.at(0.0, 0.0, k, |pen| {
                    for (r, on, d) in &nav {
                        button(pen, *r, *d, *on, hover.is_some_and(|h| h.0 == *r));
                    }
                    if let Some(r) = ring {
                        pen.round_edge(bx(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0), 18.0, 2.0, ink(YARN));
                    }
                    if let Some((r, name, d)) = hover.filter(|h| !h.1.is_empty()) {
                        tip(pen, r, name, d == Do::Toys && r == CHEST);
                    }
                });
            })?;
        }
        match self.tab.filter(|_| self.stands()) {
            Some(t) => self.menu(t, cfg, vi),
            None => {
                self.card.layer.hide();
                self.card.spots.clear();
                Ok(())
            }
        }
    }

    /// How large a menu is, and its painting.
    fn card(&mut self, tab: Tab, cfg: &Config, vi: bool, dark: bool) -> (f32, f32, Strokes) {
        let (wide, high) = match tab {
            Tab::Breeds | Tab::Coats => (608.0, CATS),
            Tab::Settings => (608.0, if self.pluggable { 247.0 } else { 226.0 }),
        };
        let c = if dark { &DARK } else { &LIGHT };
        self.card.spots.clear();
        // First what is where, then the painting, which needs the window for itself.
        let mut todo: Strokes = vec![Box::new(move |pen| {
            let r = bx(1.0, 1.0, wide - 2.0, high - 2.0);
            pen.round_box(r, 20.0, ink(c.card));
            pen.round_edge(r, 20.0, 1.0, ink(c.line));
        })];
        match tab {
            Tab::Breeds => self.breeds(&mut todo, cfg, c, vi, wide),
            Tab::Coats => self.coats(&mut todo, cfg, c, vi, wide),
            Tab::Settings => self.settings(&mut todo, cfg, c, vi, wide),
        }
        let ring = self.focus.and_then(|i| i.checked_sub(self.wall.spots.len())).and_then(|i| self.card.spots.get(i)).map(|s| s.0);
        if let Some(r) = ring {
            todo.push(Box::new(move |pen| pen.round_edge(bx(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0), 12.0, 2.0, ink(YARN))));
        }
        (wide, high, todo)
    }
    fn menu(&mut self, tab: Tab, cfg: &Config, vi: bool) -> Result<()> {
        let (wide, high, todo) = self.card(tab, cfg, vi, sys::dark());
        let Place { left, base, k, .. } = self.place;
        let x = left + (WIDE - 10.0 - wide) * k;
        let y = base - (HIGH - 52.0) * k;
        self.card.layer.show(x as i32, y as i32, (wide * k) as i32, (high * k) as i32, |pen| pen.at(0.0, 0.0, k, |pen| todo.iter().for_each(|f| f(pen))))?;
        self.card.layer.raise();
        Ok(())
    }
    /// All menus as pictures, to look at while working on them.
    pub fn draw(dir: &str) -> Result<()> {
        let studio = Studio::new()?;
        let mut cfg = Config::default();
        let mut room = Room::new(&studio, w!("Static"), &sys::look(), &cfg)?;
        for (tab, name) in [(Tab::Breeds, "breeds"), (Tab::Coats, "coats"), (Tab::Settings, "settings")] {
            for (vi, dark) in [(true, false), (false, true)] {
                (cfg.breed, cfg.coat) = if vi { (0, 4) } else { (2, 1) };
                (room.toy, room.pluggable) = (Some(Toy::Mouse), true);
                let (wide, high, todo) = room.card(tab, &cfg, vi, dark);
                let path = format!("{dir}/menu-{name}-{}.png", if vi { "vi" } else { "en" });
                sheet::png(&path, (wide * 1.25) as u32, (high * 1.25) as u32, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, 1.25, |pen| todo.iter().for_each(|f| f(pen))))?;
            }
        }
        Ok(())
    }

    /// The room as it is, after some time with a cat, and at night without its lamp.
    pub fn stills(dir: &str) -> Result<()> {
        for (name, night, kicks) in [("home", false, 0), ("falling", false, 1), ("breaking", false, 3), ("mess", false, 2), ("night", true, 0), ("dark", true, 2)] {
            let mut props = Props::new();
            for p in Prop::ALL.into_iter().filter(|_| kicks > 0) {
                (0..4).for_each(|i| props.push(p, if (p as usize) % 3 == 0 { -1.0 } else { 1.0 }, if i == 0 { 0.7 } else { 0.4 }));
            }
            for _ in 0..[0, 16, 900, 41][kicks] {
                props.step(1.0 / 60.0);
            }
            let k = 2.0;
            let (w, h) = ((WIDE * k) as u32, (HIGH * k) as u32);
            let dark = props.dark;
            let dots = sheet::picture([DAY, DAY, NIGHT, DARKER][night as usize * 2 + dark as usize], w, h)?;
            let art = sheets(night, dark)?;
            sheet::png(&format!("{dir}/room-{name}.png"), w, h, 1.0, None, |pen| {
                pen.dots(0, 0, w as usize, h as usize, &dots);
                props.paint(pen, &art, 0.0, 0.0, k);
            })?;
        }
        Ok(())
    }

    /// One cat to choose, with its name below it.
    fn cat(&mut self, todo: &mut Strokes, cell: Box2, (d, f, on): (Do, &'static Fur, bool), name: &'static str, c: &'static Colours) {
        let over = self.card.spot(cell, d, name);
        let (x, y) = (cell.x + cell.w / 2.0, cell.y + 68.0);
        let t = if over { self.clock } else { cell.x * 0.01 + cell.y * 0.003 };
        let p = pose(if over { Act::Wave } else { Act::Sit }, t, 0.0);
        todo.push(Box::new(move |pen| {
            // Black and brown cats need some light behind them on a dark card.
            if c.card == DARK.card {
                pen.haze(x + 2.0, y - 26.0, 45.0, 42.0, Ink(0xd8c4ae, 0.3));
            }
            if on {
                pen.oval(x, y + 2.0, 30.0, 7.5, ink(0xc9861a));
                pen.oval(x, y, 30.0, 7.5, ink(YARN));
            }
            pen.at(x + 2.0, y, 0.64, |pen| cat::paint(pen, &Look { breed: f, pose: p, t, face: 1.0, spin: 0.0, shadow: if on { 0.4 } else { 0.8 }, behind: false, keep: !over }));
            pen.text(name, bx(cell.x + 1.0, y + 9.0, cell.w - 2.0, 30.0), FONT, 11.0, if on { 650 } else { 400 }, Align::Below, ink(if on || over { c.text } else { c.dim }));
        }));
    }
    /// First the breed. All of them are the same grey: what counts here is the shape.
    fn breeds(&mut self, todo: &mut Strokes, cfg: &Config, c: &'static Colours, vi: bool, wide: f32) {
        for (i, b) in BREEDS.iter().enumerate() {
            let cell = bx(16.0 + (i % COLS) as f32 * CELL.0, TITLE + (i / COLS) as f32 * CELL.1, CELL.0, CELL.1);
            self.cat(todo, cell, (Do::Breed(i), &b.plain, i == cfg.breed), if vi { b.vi } else { b.en }, c);
        }
        let name = if vi { "Chọn giống mèo" } else { "Choose a breed" };
        todo.push(Box::new(move |pen| pen.text(name, bx(22.0, 7.0, wide - 44.0, 26.0), FONT, 15.0, 650, Align::Left, ink(c.text))));
    }
    /// Then its coat.
    fn coats(&mut self, todo: &mut Strokes, cfg: &Config, c: &'static Colours, vi: bool, wide: f32) {
        let b = &BREEDS[cfg.breed];
        let back = bx(12.0, 6.0, 30.0, 28.0);
        let over = self.card.spot(back, Do::Show(Tab::Breeds), if vi { "Quay lại chọn giống" } else { "Back to the breeds" });
        let each = CELL.0 * COLS as f32 / WEAR as f32;
        for (i, f) in b.coats.iter().enumerate() {
            let cell = bx(16.0 + (i % WEAR) as f32 * each, TITLE + (i / WEAR) as f32 * CELL.1, each, CELL.1);
            self.cat(todo, cell, (Do::Coat(i), f, i == cfg.coat), if vi { f.vi } else { f.en }, c);
        }
        let name = if vi { format!("{} · Chọn màu lông", b.vi) } else { format!("{} · Choose a coat", b.en) };
        todo.push(Box::new(move |pen| {
            if over {
                pen.round_box(back, 9.0, ink(c.track));
            }
            pen.text("\u{E76B}", back, ICONS, 12.0, 400, Align::Center, ink(c.text));
            pen.text(&name, bx(46.0, 7.0, wide - 68.0, 26.0), FONT, 15.0, 650, Align::Left, ink(c.text));
        }));
    }

    fn settings(&mut self, todo: &mut Strokes, cfg: &Config, c: &'static Colours, vi: bool, wide: f32) {
        let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
        let names = [t("Tiny", "Tí nị"), t("Small", "Nhỏ"), t("Mid", "Vừa"), t("Large", "Lớn")];
        let choices: [(&'static str, Vec<Choice>); 4] = [
            (t("Size", "Cỡ mèo"), names.into_iter().zip(SIZES).map(|(n, s)| (n, cfg.size == s, Do::Size(s))).collect()),
            (t("Corner", "Góc ngồi"), vec![(t("Left", "Trái"), !cfg.right, Do::Right(false)), (t("Right", "Phải"), cfg.right, Do::Right(true))]),
            (
                t("Temper", "Tính nết"),
                [(t("Calm", "Lười"), Mood::Calm), (t("Normal", "Vừa"), Mood::Normal), (t("Lively", "Nghịch"), Mood::Lively)].map(|(n, m)| (n, cfg.mood == m, Do::Mood(m))).to_vec(),
            ),
            (t("Language", "Ngôn ngữ"), vec![("Tiếng Việt", vi, Do::Lang(Lang::Vi)), ("English", !vi, Do::Lang(Lang::En))]),
        ];
        // One row more has to fit into the room.
        let pitch = if self.pluggable { 36.0 } else { 41.0 };
        let tall = 38f32.min(pitch);
        for (i, (title, items)) in choices.into_iter().enumerate() {
            let y = 13.0 + i as f32 * pitch;
            let w = 192.0 / items.len() as f32;
            let all = bx(98.0, y + 4.0, 196.0, 30.0);
            todo.push(Box::new(move |pen| {
                pen.text(title, bx(20.0, y, 80.0, 38.0), FONT, 13.0, 400, Align::Left, ink(c.text));
                pen.round_box(all, 15.0, ink(c.track));
            }));
            for (j, (name, on, d)) in items.into_iter().enumerate() {
                let r = bx(all.x + 2.0 + j as f32 * w, all.y + 2.0, w, 26.0);
                let over = self.card.spot(r, d, name);
                todo.push(Box::new(move |pen| {
                    if on {
                        pen.round_box(r, 13.0, ink(c.knob));
                    }
                    pen.text(name, r, FONT, 12.5, if on { 650 } else { 400 }, Align::Center, ink(if on || over { c.text } else { c.dim }));
                }));
            }
        }
        let switches = [
            (t("Hunts the pointer", "Rình con trỏ chuột"), "", cfg.hunts, Do::Hunts(!cfg.hunts)),
            (t("Visitors drop by", "Bạn ghé bất ngờ"), "", cfg.guests, Do::Guests(!cfg.guests)),
            (t("Cushion in its corner", "Ổ nệm ở góc ngồi"), "", cfg.nest, Do::Nest(!cfg.nest)),
            (t("Start with Windows", "Mở cùng Windows"), "", self.autostart, Do::Autostart(!self.autostart)),
        ];
        let right = switches.into_iter().enumerate().map(|(i, s)| (bx(312.0, 13.0 + i as f32 * pitch, wide - 328.0, tall), s));
        // The others go below the choices on the left.
        let hides = (t("Hides behind app icons", "Trốn sau icon app"), "", cfg.hides, Do::Hides(!cfg.hides));
        let sub = t("Comes and goes with its bar", "Ra khi thanh mở, đi khi thanh tắt");
        let follow = self.pluggable.then_some((bx(12.0, 13.0 + 5.0 * pitch, 286.0, 50.0), (t("Follow Smooth", "Đi theo Smooth"), sub, cfg.follow, Do::Follow(!cfg.follow))));
        for (row, (title, sub, on, d)) in right.chain([(bx(12.0, 13.0 + 4.0 * pitch, 286.0, tall), hides)]).chain(follow) {
            let over = self.card.spot(row, d, title);
            todo.push(Box::new(move |pen| {
                pen.text(title, bx(row.x + 8.0, row.y, 210.0, 38.0), FONT, 13.0, 400, Align::Left, ink(c.text));
                pen.text(sub, bx(row.x + 8.0, row.y + 30.0, 262.0, 20.0), FONT, 11.5, 400, Align::Left, ink(c.dim));
                let r = bx(row.right() - 48.0, row.y + 8.0, 42.0, 23.0);
                pen.round_box(r, 11.5, ink(if on { YARN } else { c.track }));
                if over {
                    pen.round_edge(r, 11.5, 1.2, Ink(c.dim, 0.7));
                }
                pen.oval(if on { r.right() - 11.5 } else { r.x + 11.5 }, r.y + 11.5, 8.2, 8.2, ink(if on { 0xffffff } else { c.dim }));
            }));
        }
    }
}

/// The cats on their cards: how many breeds in a row, the room for each, how many coats in a row, what is above them, and how high it all is.
const COLS: usize = 8;
const CELL: (f32, f32) = (72.0, 103.0);
const WEAR: usize = 4;
const TITLE: f32 = 35.0;
const CATS: f32 = TITLE + CELL.1 * 2.0 + 7.0;

/// The things by day or by night, and without any lamp.
fn sheets(night: bool, dark: bool) -> Result<Sheets> {
    let get = |png: &[u8]| {
        let (w, h) = sheet::size(png)?;
        Ok::<_, Error>((w as usize, h as usize, sheet::picture(png, w, h)?))
    };
    let (mut loose, shades) = (get(LOOSE[night as usize])?, get(SHADES[night as usize])?);
    let dim = |dots: &mut [u8]| {
        for d in dots.chunks_mut(4).filter(|_| night && dark) {
            for (v, k) in d.iter_mut().zip([0.62, 0.52, 0.48]) {
                *v = (*v as f32 * k) as u8;
            }
        }
    };
    dim(&mut loose.2);
    let (wide, _, sheet) = get(BITS[night as usize])?;
    let cut = |b: &crate::props::Bit| {
        let [x, y, w, h] = [b.cell.0, b.cell.1, b.frame.2, b.frame.3].map(|v| (v * crate::props::FINE).round() as usize);
        let mut dots: Vec<u8> = (y..y + h).flat_map(|y| sheet[(y * wide + x) * 4..(y * wide + x + w) * 4].iter().copied()).collect();
        if b.what != Prop::Lamp {
            // The pieces of the lamp were painted without its light.
            dim(&mut dots);
        }
        (w, h, dots)
    };
    let bits = crate::props::bits().0.iter().map(cut).collect();
    Ok(Sheets { loose, shades, bits, light: [1.0, 1.0, 0.66, 0.42][night as usize * 2 + dark as usize] })
}

/// The buttons on the wall: where, whether they are on, and what they do.
fn nav_spots(wall: &mut Face, vi: bool, tab: Option<Tab>, toy: Option<Toy>, cards: (bool, bool)) -> Vec<(Box2, bool, Do)> {
    let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
    let all = [
        (Do::Faces, t("Expressions", "Biểu cảm"), cards.0),
        (Do::Show(Tab::Breeds), t("Breeds", "Giống mèo"), matches!(tab, Some(Tab::Breeds | Tab::Coats))),
        (Do::Toys, t("Toy box", "Hộp đồ chơi"), cards.1 || toy.is_some()),
        (Do::Show(Tab::Settings), t("Settings", "Cài đặt"), tab == Some(Tab::Settings)),
        (Do::Close, t("Close the room", "Đóng phòng"), false),
    ];
    let mut out = vec![];
    for (i, (d, name, on)) in all.into_iter().enumerate() {
        let r = bx(WIDE - 24.0 - (5 - i) as f32 * 37.0, 14.0, 32.0, 32.0);
        wall.spot(r, d, name);
        out.push((r, on, d));
    }
    // The chest itself opens as well.
    wall.spot(CHEST, Do::Toys, t("Toy box", "Hộp đồ chơi"));
    out
}

fn button(pen: &Pen, r: Box2, d: Do, on: bool, over: bool) {
    let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let big = if over { 16.8 } else { 15.6 };
    pen.haze(x + 0.5, y + 3.0, big + 3.5, big + 2.5, Ink(0x000000, 0.35));
    pen.oval(x, y, big, big, ink(if on { YARN } else { 0xfdf6e7 }));
    let c = 0x3d2c20;
    match d {
        Do::Show(Tab::Breeds) => {
            // The head of a cat.
            let y = y + 1.5;
            for s in [-1.0, 1.0] {
                pen.fill(&[(x + s * 7.4, y - 0.5), (x + s * 6.8, y - 9.0), (x + s * 1.2, y - 5.0)], ink(c));
            }
            pen.fill(&hull(&[(x - 2.4, y, 5.4), (x + 2.4, y, 5.4)], 32), ink(c));
            for s in [-1.0, 1.0] {
                pen.oval(x + s * 3.0, y - 0.3, 1.3, 1.6, ink(if on { YARN } else { 0xfdf6e7 }));
            }
        }
        Do::Toys => toybox::icon(pen, x, y, c, if on { YARN } else { 0xfdf6e7 }),
        Do::Faces => faces::icon(pen, x, y, c, if on { YARN } else { 0xfdf6e7 }),
        Do::Show(Tab::Settings) => pen.text("\u{E713}", r, ICONS, 15.0, 400, Align::Center, ink(c)),
        _ => pen.text("\u{E711}", r, ICONS, 12.5, 400, Align::Center, ink(c)),
    }
}

/// The name of what the pointer is on.
fn tip(pen: &Pen, r: Box2, name: &str, above: bool) {
    let w = name.chars().count() as f32 * 6.9 + 20.0;
    let x = (r.x + r.w / 2.0 - w / 2.0).min(WIDE - 12.0 - w);
    let t = bx(x, if above { r.y - 28.0 } else { r.bottom() + 5.0 }, w, 24.0);
    pen.round_box(t, 12.0, Ink(0x33261c, 0.94));
    pen.text(name, t, FONT, 12.0, 500, Align::Center, ink(0xfdf6e7));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    #[test]
    fn it_stands_on_the_islands_and_leaves_the_corner_free() {
        let w = sample();
        let p = place(&w, true);
        assert_eq!((p.left, p.base, p.end), (1178.0 - WIDE * 1.25, 1022.0, 1080.0));
        let p = place(&w, false);
        assert_eq!(p.left, 332.0);
        // An open panel is no place to put a room on.
        let mut tall = w.clone();
        tall.islands[1].top = 500.0;
        assert_eq!(place(&tall, true).base, 1032.0);
    }
    #[test]
    fn on_a_taskbar_it_is_next_to_the_corner() {
        let w = World { islands: vec![], floor: 1020.0, ..sample() };
        let p = place(&w, true);
        assert_eq!((p.left + WIDE * 1.25, p.base, p.end), (1800.0, 1020.0, 1020.0));
        // Below a bar at the top it hangs, and still fits.
        let p = place(&World { floor: 60.0, ..w }, true);
        assert_eq!((p.base, p.end), (60.0 + HIGH * 1.25, 60.0 + HIGH * 1.25));
    }
    #[test]
    fn every_cat_has_its_place_on_its_card() {
        // As far down as the settings, at most: below that is the bar.
        assert!(16.0 + CELL.0 * COLS as f32 <= 608.0 - 15.0 && CATS <= HIGH - 50.0, "{CATS}");
        assert!(BREEDS.len() <= COLS * 2 && BREEDS.iter().all(|b| b.coats.len() <= WEAR * 2));
    }
    #[test]
    fn first_the_breed_and_then_the_coat() {
        let studio = Studio::new().unwrap();
        let mut cfg = Config::default();
        let mut room = Room::new(&studio, w!("Static"), &sample(), &cfg).unwrap();
        room.tab = Some(Tab::Breeds);
        // A click on a breed leads to its coats, a click on a coat leads nowhere.
        assert_eq!(room.done(Do::Breed(3)), Some(Do::Breed(3)));
        assert_eq!(room.tab, Some(Tab::Coats));
        assert_eq!(room.done(Do::Coat(1)), Some(Do::Coat(1)));
        assert_eq!(room.tab, Some(Tab::Coats));
        // Back step by step.
        assert_eq!((room.back(), room.tab), (Some(None), Some(Tab::Breeds)));
        assert_eq!((room.back(), room.tab), (Some(None), None));
        // With the keys: along the breeds, on with Enter, along the coats.
        room.tab = Some(Tab::Breeds);
        for b in 0..BREEDS.len() {
            cfg.breed = b;
            assert_eq!(room.key(VK_RIGHT, &cfg), Some(Do::Breed((b + 1) % BREEDS.len())));
            assert_eq!(room.key(VK_DOWN, &cfg), Some(Do::Breed(if b < COLS { b + COLS } else { b })));
            assert_eq!(room.tab, Some(Tab::Breeds));
        }
        assert_eq!((room.key(VK_RETURN, &cfg), room.tab), (None, Some(Tab::Coats)));
        for (b, n) in crate::breed::everyone() {
            (cfg.breed, cfg.coat) = (b, n);
            assert_eq!(room.key(VK_RIGHT, &cfg), Some(Do::Coat((n + 1) % BREEDS[b].coats.len())));
            assert_eq!(room.key(VK_UP, &cfg), Some(Do::Coat(if n < WEAR { n } else { n - WEAR })));
        }
    }
    #[test]
    fn the_ground_of_the_room_has_no_holes() {
        assert!(GROUND.windows(2).all(|g| g[0].1 == g[1].0 && g[0].0 < g[0].1));
    }
}
