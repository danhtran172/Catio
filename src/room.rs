//! The playroom. It grows out of the taskbar, always at the same place, and the cat moves in. Round buttons on its wall
//! open what else there is: breeds, the toy box, settings.
use crate::breed::BREEDS;
use crate::cat::{self, Look, ABOVE};
use crate::config::{Config, Lang, SIZES};
use crate::diorama::{HIGH, LEFT, TOP, WIDE};
use crate::layer::Layer;
use crate::life::Mood;
use crate::pen::{bx, hull, ink, Align, Box2, Ink, Pen, Studio};
use crate::pose::{pose, Act};
use crate::sheet;
use crate::toys::{self, Play, Toy};
use crate::world::{Den, Island, World};
use crate::{plug, sys};
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Painting that waits until everything has its place.
type Strokes = Vec<Box<dyn Fn(&Pen)>>;
type Choice = (&'static str, bool, Do);

const FONT: &str = "Segoe UI Variable Text";
const ICONS: &str = "Segoe Fluent Icons";
const DAY: &[u8] = include_bytes!("../res/room-day.png");
const NIGHT: &[u8] = include_bytes!("../res/room-night.png");
/// Seconds it takes to grow, and to sink.
const GROWS: f32 = 0.42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Breeds,
    Toys,
    Settings,
}
/// What a place in the room does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Show(Tab),
    Close,
    /// Come here: so far along the screen.
    Come(f32),
    Take(Toy),
    Breed(usize),
    Size(u32),
    Right(bool),
    Mood(Mood),
    Hunts(bool),
    Guests(bool),
    Autostart(bool),
    Plug(bool),
    Lang(Lang),
}

struct Colours {
    card: u32,
    line: u32,
    text: u32,
    dim: u32,
    track: u32,
    knob: u32,
}
const LIGHT: Colours = Colours { card: 0xfdf6e7, line: 0xe3d3b3, text: 0x33261c, dim: 0x7d6a58, track: 0xecdfc6, knob: 0xffffff };
const DARK: Colours = Colours { card: 0x2b2624, line: 0x463d38, text: 0xf7efe3, dim: 0xb8a999, track: 0x3d3531, knob: 0x6a5c54 };
const YARN: u32 = 0xf0b62f;

/// Where cats can stand, from left to right in units of the room, and how high it is there.
const GROUND: [(f32, f32, f32); 6] = [(-308.0, -246.0, 0.0), (-246.0, -178.0, 11.2), (-178.0, 183.0, 0.0), (183.0, 225.0, 43.3), (225.0, 280.0, 85.3), (280.0, 308.0, 0.0)];
const BED: f32 = -212.0;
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

struct Art {
    night: bool,
    w: usize,
    h: usize,
    dots: Vec<u8>,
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
    /// 0 is inside the bar, 1 stands on it.
    grown: f32,
    sinking: bool,
    pub tab: Option<Tab>,
    toy: Option<Toy>,
    /// The place the keyboard is at.
    focus: Option<usize>,
    clock: f32,
    dirty: bool,
    autostart: bool,
    plugged: bool,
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
            grown: 0.0,
            sinking: false,
            tab: None,
            toy: None,
            focus: None,
            clock: 0.0,
            dirty: true,
            autostart: sys::autostart(),
            plugged: plug::plugged(),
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
    pub fn close(&mut self) {
        (self.sinking, self.tab, self.toy, self.dirty) = (true, None, None, true);
    }
    pub fn closing(&self) -> bool {
        self.sinking
    }
    pub fn stay(&mut self) {
        self.sinking = false;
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
        let p = self.place;
        let (x, y) = (|u: f32| p.left + (u - LEFT) * p.k, |up: f32| p.base - (HIGH - TOP + up * ABOVE.cos()) * p.k);
        let ground = GROUND.map(|(a, b, up)| Island { x0: x(a), x1: x(b), top: y(up) });
        w.furnish(Den { x0: x(GROUND[0].0), x1: x(GROUND[5].1), bed: x(BED), post: x(195.0), bowl: x(-122.0), pane: x(-78.0), chest: x(70.0), bob: x(225.5) }, &ground);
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
        let (card, left, k) = (h == self.card.layer.hwnd.0 as isize, self.place.left, self.place.k);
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
            None => Some(Do::Come(left + self.wall.mouse.0 * k)),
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
            Do::Autostart(on) => {
                sys::set_autostart(on);
                self.autostart = sys::autostart();
                None
            }
            Do::Plug(on) => {
                let _ = plug::plug(on);
                self.plugged = plug::plugged();
                None
            }
            Do::Take(t) => {
                if t.led() {
                    // The hand needs the room now.
                    self.tab = None;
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
        if self.tab.take().is_some() {
            return Some(None);
        }
        self.toy.map(|t| Some(Do::Take(t)))
    }
    pub fn key(&mut self, key: VIRTUAL_KEY, cfg: &Config) -> Option<Do> {
        let n = BREEDS.len();
        let step = |by: usize| Some(Do::Breed((cfg.breed + by) % n));
        let cats = self.tab == Some(Tab::Breeds);
        self.dirty = true;
        let d = match key {
            VK_LEFT if cats => step(n - 1),
            VK_RIGHT if cats => step(1),
            VK_UP | VK_DOWN if cats => step(n / 2),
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
    pub fn frame(&mut self, dt: f32, cfg: &Config, toy: Option<Toy>) {
        self.clock += dt;
        if self.moving() {
            self.grown = (self.grown + if self.sinking { -dt } else { dt } / GROWS).clamp(0.0, 1.0);
            self.dirty = true;
        }
        if self.toy != toy {
            (self.toy, self.dirty) = (toy, true);
        }
        let night = sys::night();
        if self.art.as_ref().is_none_or(|a| a.night != night) {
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
        if self.art.as_ref().is_none_or(|a| a.night != night || (a.w, a.h) != (w, h)) {
            self.art = Some(Art { night, w, h, dots: sheet::picture(if night { NIGHT } else { DAY }, w as u32, h as u32)? });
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
            let (tab, toy) = (self.tab, self.toy);
            let Room { wall, art, .. } = self;
            let Some(art) = art else { return Ok(()) };
            let mut nav = vec![];
            if ready {
                nav = nav_spots(wall, vi, tab, toy);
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
                pen.at(0.0, 0.0, k, |pen| {
                    for (r, on, d) in &nav {
                        button(pen, *r, *d, *on, hover.is_some_and(|h| h.0 == *r));
                    }
                    if let Some(r) = ring {
                        pen.round_edge(bx(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0), 18.0, 2.0, ink(YARN));
                    }
                    if let Some((r, name, d)) = hover.filter(|h| !h.1.is_empty()) {
                        tip(pen, r, name, d == Do::Show(Tab::Toys) && r == CHEST);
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
            Tab::Breeds => (500.0, 208.0),
            Tab::Toys => (456.0, 118.0),
            Tab::Settings => (608.0, if self.pluggable { 206.0 } else { 186.0 }),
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
            Tab::Toys => self.toys(&mut todo, c, vi),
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
        for (tab, name) in [(Tab::Breeds, "breeds"), (Tab::Toys, "toys"), (Tab::Settings, "settings")] {
            for (vi, dark) in [(true, false), (false, true)] {
                (cfg.breed, room.toy, room.pluggable) = (3, Some(Toy::Mouse), true);
                let (wide, high, todo) = room.card(tab, &cfg, vi, dark);
                let path = format!("{dir}/menu-{name}-{}.png", if vi { "vi" } else { "en" });
                sheet::png(&path, (wide * 1.25) as u32, (high * 1.25) as u32, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, 1.25, |pen| todo.iter().for_each(|f| f(pen))))?;
            }
        }
        Ok(())
    }

    fn breeds(&mut self, todo: &mut Strokes, cfg: &Config, c: &'static Colours, vi: bool, wide: f32) {
        let mut shown = cfg.breed;
        for (i, b) in BREEDS.iter().enumerate() {
            let cell = bx(16.0 + (i % 6) as f32 * 78.0, 40.0 + (i / 6) as f32 * 80.0, 78.0, 78.0);
            let over = self.card.spot(cell, Do::Breed(i), if vi { b.vi } else { b.en });
            if over {
                shown = i;
            }
            let on = i == cfg.breed;
            let t = if over { self.clock } else { i as f32 * 0.7 };
            let p = pose(if over { Act::Wave } else { Act::Sit }, t, 0.0);
            todo.push(Box::new(move |pen| {
                let (x, y) = (cell.x + 39.0, cell.y + 68.0);
                // Black and brown cats need some light behind them on a dark card.
                if c.card == DARK.card {
                    pen.haze(x + 2.0, y - 26.0, 46.0, 44.0, Ink(0xd8c4ae, 0.3));
                }
                if on {
                    pen.oval(x, y + 2.0, 31.0, 8.5, ink(0xc9861a));
                    pen.oval(x, y - 0.5, 31.0, 8.5, ink(YARN));
                }
                pen.at(x + 2.0, y, 0.66, |pen| cat::paint(pen, &Look { breed: b, pose: p, t, face: 1.0, spin: 0.0, shadow: if on { 0.4 } else { 0.8 }, behind: false, keep: !over }));
            }));
        }
        let b = &BREEDS[shown];
        let name = if vi { b.vi } else { b.en };
        todo.push(Box::new(move |pen| pen.text(name, bx(22.0, 10.0, wide - 44.0, 26.0), FONT, 15.0, 650, Align::Left, ink(c.text))));
    }

    fn toys(&mut self, todo: &mut Strokes, c: &'static Colours, vi: bool) {
        for (i, toy) in Toy::ALL.into_iter().enumerate() {
            let cell = bx(12.0 + i as f32 * 86.5, 11.0, 84.0, 96.0);
            let over = self.card.spot(cell, Do::Take(toy), toy.name(vi));
            let on = self.toy == Some(toy);
            let t = if over { self.clock } else { 0.4 };
            todo.push(Box::new(move |pen| {
                if on || over {
                    pen.round_box(cell, 14.0, if on { ink(YARN) } else { ink(c.track) });
                }
                let k = match toy {
                    Toy::Yarn | Toy::Mouse | Toy::Fish => 1.25,
                    Toy::Feather => 1.15,
                    Toy::Laser => 1.5,
                };
                let up = if toy == Toy::Feather { -6.0 } else { 0.0 };
                let roll = if toy == Toy::Yarn { t } else { 0.0 };
                pen.at(cell.x + 42.0, cell.y + 40.0 + up, k, |pen| toys::paint(pen, toy, &Play { t, roll, face: 1.0, shadow: 0.8 }));
                pen.text(toy.name(vi), bx(cell.x - 4.0, cell.y + 72.0, 92.0, 20.0), FONT, 12.0, if on { 650 } else { 400 }, Align::Center, ink(if on { 0x33261c } else { c.text }));
            }));
        }
    }

    fn settings(&mut self, todo: &mut Strokes, cfg: &Config, c: &'static Colours, vi: bool, wide: f32) {
        let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
        let names = [t("Small", "Nhỏ"), t("Medium", "Vừa"), t("Large", "Lớn")];
        let choices: [(&'static str, Vec<Choice>); 4] = [
            (t("Size", "Cỡ mèo"), (0..3).map(|i| (names[i], cfg.size == SIZES[i], Do::Size(SIZES[i]))).collect()),
            (t("Corner", "Góc ngồi"), vec![(t("Left", "Trái"), !cfg.right, Do::Right(false)), (t("Right", "Phải"), cfg.right, Do::Right(true))]),
            (
                t("Temper", "Tính nết"),
                [(t("Calm", "Lười"), Mood::Calm), (t("Normal", "Vừa"), Mood::Normal), (t("Lively", "Nghịch"), Mood::Lively)].map(|(n, m)| (n, cfg.mood == m, Do::Mood(m))).to_vec(),
            ),
            (t("Language", "Ngôn ngữ"), vec![("Tiếng Việt", vi, Do::Lang(Lang::Vi)), ("English", !vi, Do::Lang(Lang::En))]),
        ];
        for (i, (title, items)) in choices.into_iter().enumerate() {
            let y = 13.0 + i as f32 * 41.0;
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
        let mut switches = vec![
            (t("Hunts the pointer", "Rình con trỏ chuột"), "", cfg.hunts, Do::Hunts(!cfg.hunts)),
            (t("Visitors drop by", "Khách ghé bất ngờ"), "", cfg.guests, Do::Guests(!cfg.guests)),
            (t("Start with Windows", "Mở cùng Windows"), "", self.autostart, Do::Autostart(!self.autostart)),
        ];
        if self.pluggable {
            let sub = match self.plugged {
                true => t("Now switch it on in Smooth: Settings, Add-ons", "Giờ bật trong Smooth: Cài đặt, Tiện ích"),
                false => t("Comes and goes with the bar of Smooth", "Mở và tắt cùng thanh của Smooth"),
            };
            switches.push((t("Add-on of Smooth", "Cắm vào Smooth"), sub, self.plugged, Do::Plug(!self.plugged)));
        }
        for (i, (title, sub, on, d)) in switches.into_iter().enumerate() {
            let row = bx(312.0, 13.0 + i as f32 * 41.0, wide - 328.0, if sub.is_empty() { 38.0 } else { 52.0 });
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

/// The buttons on the wall: where, whether they are on, and what they do.
fn nav_spots(wall: &mut Face, vi: bool, tab: Option<Tab>, toy: Option<Toy>) -> Vec<(Box2, bool, Do)> {
    let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
    let all = [
        (Do::Show(Tab::Breeds), t("Breeds", "Giống mèo"), tab == Some(Tab::Breeds)),
        (Do::Show(Tab::Toys), t("Toy box", "Hộp đồ chơi"), tab == Some(Tab::Toys) || toy.is_some()),
        (Do::Show(Tab::Settings), t("Settings", "Cài đặt"), tab == Some(Tab::Settings)),
        (Do::Close, t("Close the room", "Đóng phòng"), false),
    ];
    let mut out = vec![];
    for (i, (d, name, on)) in all.into_iter().enumerate() {
        let r = bx(WIDE - 24.0 - (4 - i) as f32 * 37.0, 14.0, 32.0, 32.0);
        wall.spot(r, d, name);
        out.push((r, on, d));
    }
    // The chest itself opens as well.
    wall.spot(CHEST, Do::Show(Tab::Toys), t("Toy box", "Hộp đồ chơi"));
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
        Do::Show(Tab::Toys) => {
            // A chest with a ball in it.
            pen.oval(x + 1.0, y - 3.2, 4.6, 4.6, ink(c));
            let back = if on { YARN } else { 0xfdf6e7 };
            pen.round_box(bx(x - 9.0, y - 1.8, 18.0, 11.0), 2.4, ink(back));
            pen.round_box(bx(x - 8.0, y - 0.6, 16.0, 8.8), 2.0, ink(c));
            pen.oval(x, y + 4.4, 1.7, 1.4, ink(back));
            for (dx, dy) in [(-2.3, 2.3), (0.0, 1.5), (2.3, 2.3)] {
                pen.oval(x + dx, y + dy, 0.75, 0.9, ink(back));
            }
        }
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
    fn the_ground_of_the_room_has_no_holes() {
        assert!(GROUND.windows(2).all(|g| g[0].1 == g[1].0 && g[0].0 < g[0].1));
    }
}
