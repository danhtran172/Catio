//! The playroom. It grows out of the taskbar, always at the same place, and the cat moves in. Round buttons beside it
//! open the settings, the shop, and what the room itself is made of: every place in it can have another style and another colour. The wardrobe and
//! the chest of toys open when they are clicked.
use crate::breed::BREEDS;
use crate::cat::{self, Look, ABOVE};
use crate::config::{Config, Lang};
use crate::decor::{self, Art, Decor, Offs, Sample, Slot, Yours};
use crate::diorama::{Picture, HIGH, LEFT, TOP, WIDE};
use crate::dress::{self, BARE, DYES};
use crate::layer::Layer;
use crate::life::Mood;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, Studio};
use crate::pose::{pose, Act};
use crate::props::{Prop, Props, Seen, Sheets};
use crate::sheet;
use crate::tip::Hint;
use crate::toys::Toy;
use crate::trick::{self, Tricks};
use crate::world::{Den, Island, Perch, Spot, World};
use crate::{faces, sys};
use crate::coin;
use std::collections::HashMap;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Painting that waits until everything has its place.
type Strokes = Vec<Box<dyn Fn(&Pen)>>;

pub const FONT: &str = "Segoe UI Variable Text";
pub const ICONS: &str = "Segoe Fluent Icons";
/// What can be pushed about, and the shadows of it. See `props`.
const LOOSE: [&[u8]; 2] = [include_bytes!("../res/room/loose-day.png"), include_bytes!("../res/room/loose-night.png")];
const SHADES: [&[u8]; 2] = [include_bytes!("../res/room/shades-day.png"), include_bytes!("../res/room/shades-night.png")];
/// Seconds it takes to grow, and to sink.
const GROWS: f32 = 0.42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    /// What the room is made of. As long as it is open, a click in the room means the thing, and not the cat.
    Decor,
}
/// What a place in the room does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Show(Tab),
    /// Both are cards of their own, beside the room.
    Settings,
    Shop,
    Close,
    /// The toy box, on a card above the room.
    Toys,
    /// What the cat has to wear, on another one.
    Wardrobe,
    // Of the room itself.
    /// This place in it, or all of them again.
    Part(Slot),
    Parts,
    /// The next place in it, or the one before.
    Next(bool),
    Style(Option<usize>),
    Dye(usize),
    /// The two strips for a colour of one's own.
    Hue,
    Deep,
    /// Come here, to this place on the screen.
    Come(f32, f32),
    /// The same, because something happens there, and what it thinks of that.
    Marvel(f32, f32, Act),
    /// This one is still in the shop.
    Offer(Slot, usize),
    Take(Toy),
    /// This breed in this coat.
    Cat(crate::breed::Who),
    Right(bool),
    Mood(Mood),
    Hunts(bool),
    Guests(bool),
    Autostart(bool),
    Nest(bool),
    Hides(bool),
    Follow(bool),
    Care(bool),
    /// Show me around once more.
    Guide,
    /// The new version, or a look whether there is one.
    Update,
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

/// Where cats can stand, from left to right in units of the room, and how high it is there. The tree stands on the right.
fn ground(d: &Decor) -> Vec<(f32, f32, f32)> {
    let (l, r) = (-172.0, 172.0);
    match d.style(Slot::Tree) {
        Some(0) => vec![(l, 94.0, 0.0), (94.0, 129.0, 31.0), (129.0, r, 73.0)],
        Some(1) => vec![(l, 101.0, 0.0), (101.0, r, 44.4)],
        // The small cap and the large one, the branches, the towers, and the tiers of the cake.
        Some(3) => vec![(l, 94.0, 0.0), (94.0, 129.0, 31.0), (129.0, r, 73.0)],
        Some(4) => vec![(l, 95.0, 0.0), (95.0, 128.0, 39.0), (128.0, r, 79.0)],
        Some(5) => vec![(l, 97.0, 0.0), (97.0, 128.0, 38.0), (128.0, r, 70.0)],
        Some(6) => vec![(l, 100.0, 0.0), (100.0, 126.0, 30.0), (126.0, r, 58.0)],
        // Nobody sits on a cactus.
        Some(_) | None => vec![(l, r, 0.0)],
    }
}
/// Where else: from where to where, and how high in the picture.
fn perches(d: &Decor) -> [Option<(Spot, f32, f32, f32)>; 6] {
    // It climbs up the curtains, if they reach down to the sill.
    let rod = matches!(d.style(Slot::Curtain), Some(0 | 1 | 3 | 6));
    let corner = match d.style(Slot::Corner) {
        Some(1) => Some((Spot::Carton, 41.0, 87.0, 31.0)),
        Some(2) => Some((Spot::Pouf, 44.0, 90.0, 35.0)),
        // In at the door of the tent, and out it looks.
        Some(4) => Some((Spot::Carton, 47.0, 81.0, 20.0)),
        _ => None,
    };
    [
        Some((Spot::Sill, -70.0, 10.0, 96.0)),
        Some((Spot::Shelf, 40.0, 120.0, 117.5)),
        rod.then_some((Spot::Rod, -75.0, 15.0, 166.0)),
        Some((Spot::Chest, -61.0, -15.0, 36.0)),
        Some((Spot::Closet, -168.0, -96.0, 125.0)),
        corner,
    ]
}
/// The post to scratch, and the ball on its string.
fn tree(d: &Decor) -> (Option<f32>, Option<f32>) {
    let style = d.style(Slot::Tree);
    (style.map(|i| [112.0, 104.0, 128.0, 104.0, 108.0, 102.0, 104.0][i]), (style == Some(0)).then_some(Prop::Bob.home().0))
}
/// What can be pushed about has to know what stands in its way.
fn arrange(props: &mut Props, d: &Decor) {
    let style = d.style(Slot::Tree);
    (props.bob, props.end) = (style == Some(0), style.map_or(172.0, |i| [92.0, 98.0, 114.0, 93.0, 94.0, 95.0, 98.0][i]));
}
/// The middle of the rug.
const REST: f32 = -20.0;
/// The chest of toys in the picture.
const CHEST: Box2 = bx(-68.0 - LEFT, TOP - 62.0, 62.0, 56.0);
const CLOSET: Box2 = bx(-172.0 - LEFT, TOP - 126.0, 80.0, 112.0);

pub fn vi(c: &Config) -> bool {
    c.lang.map_or_else(sys::vietnamese, |l| l == Lang::Vi)
}

/// Where it stands, in pixels of the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    left: f32,
    /// The top of the bar, where the room ends, and the end of the screen. Nothing of the room is behind the bar.
    base: f32,
    end: f32,
    k: f32,
}
impl Place {
    /// A place on the screen in units of the room.
    fn within(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.left) / self.k + LEFT, (self.base - y) / self.k - (HIGH - TOP))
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
    let left = left.min(w.right - wide - (APART + NAV) * k).max(w.left + 4.0 * k).round();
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
/// The buttons stand in a column at the right of the room, where nothing of it is behind them. How
/// wide the column is, how far one button is from the next, and what is between them and the room.
const NAV: f32 = 44.0;
const STEP: f32 = 38.0;
const APART: f32 = 4.0;
/// The left end of it, in pixels.
fn beside(p: Place) -> f32 {
    p.left + (WIDE + APART) * p.k
}

/// Make the room part of what the cat walks on.
fn furnish(p: Place, props: &Props, d: &Decor, w: &mut World) {
    let (x, y) = (|u: f32| p.left + (u - LEFT) * p.k, |up: f32| p.base - (HIGH - TOP + up * ABOVE.cos()) * p.k);
    let ground = ground(d);
    let pieces: Vec<Island> = ground.iter().map(|(a, b, up)| Island::new(x(*a), x(*b), y(*up))).collect();
    let up = |v: f32| p.base - (HIGH - TOP + v) * p.k;
    let (post, bob) = tree(d);
    let den = Den {
        x0: x(ground[0].0),
        x1: x(ground[ground.len() - 1].1),
        bed: x(REST),
        pane: x(-30.0),
        chest: x(-38.0),
        post: post.map(x),
        bob: bob.map(x),
        perches: perches(d).map(|p| p.map(|(spot, a, b, v)| Perch { spot, x0: x(a), x1: x(b), y: up(v) })),
        loose: props.seen().map(|s| s.map(|s| Seen { at: (x(s.at.0), up(s.at.1)), half: (s.half.0 * p.k, s.half.1 * p.k), ..s })),
    };
    w.furnish(den, &pieces);
}

/// All that is painted already, as large as it is on the screen.
pub struct Scenery {
    art: Art,
    night: bool,
    sheets: Sheets,
    size: (usize, usize),
    dots: Vec<u8>,
    /// Lines around things, and what they were drawn for.
    marks: HashMap<(Slot, u32), Vec<u8>>,
    marked: Option<([Option<usize>; decor::SLOTS], bool)>,
    /// What was taken out to move, and what stands before the wall and the floor.
    out: HashMap<Slot, Picture>,
    front: HashMap<Slot, Rc<Vec<u8>>>,
}
/// What moves in it at this moment.
struct Scene {
    grounds: Vec<(Slot, Rc<Vec<u8>>)>,
    casts: Vec<(i32, i32, Picture)>,
}
impl Scenery {
    pub fn new(night: bool) -> Result<Scenery> {
        Ok(Scenery { art: Art::new(), night, sheets: sheets(night)?, size: (0, 0), dots: vec![], marks: HashMap::new(), marked: None, out: HashMap::new(), front: HashMap::new() })
    }
    fn make(&mut self, d: &Decor, open: bool, off: &Offs, size: (usize, usize)) -> Result<()> {
        if self.art.make(d, self.night, open, off)? || self.size != size {
            self.out.clear();
            self.front.clear();
            let shape = Some((Slot::ALL.map(|s| d.style(s)), open));
            if self.marked != shape || self.size != size {
                self.marks.clear();
                self.marked = shape;
            }
            (self.size, self.dots) = (size, decor::fit(&self.art.dots, (decor::W, decor::H), size));
        }
        Ok(())
    }
    /// Everything that happens now, after `make`.
    fn scene(&mut self, tricks: &Tricks, d: &Decor, open: bool, off: &Offs, k: f32) -> Scene {
        let Scenery { art, night, size, out, front, .. } = self;
        let mut casts = vec![];
        for s in Slot::LAYERS.into_iter().filter(|s| off[*s as usize] != decor::Off::None) {
            if !out.contains_key(&s) {
                let Some(all) = art.alone(s, d, *night, open, off[s as usize]) else { continue };
                out.insert(s, all);
            }
            casts.extend(tricks.cast(s, d, &out[&s], k));
        }
        let mut before = |s: Slot| front.entry(s).or_insert_with(|| Rc::new(decor::fit(&art.before(s), (decor::W, decor::H), *size))).clone();
        Scene { grounds: tricks.grounds(d).map(|s| (s, before(s))).collect(), casts }
    }
    /// The room as it is at this moment, `down` dots further down, `k` dots to a unit.
    fn show(&self, pen: &Pen, scene: &Scene, tricks: &Tricks, d: &Decor, time: f32, down: i32, k: f32) {
        let (w, h) = self.size;
        let units = |f: &dyn Fn(&Pen)| pen.at(-LEFT * k, TOP * k + down as f32, k, |pen| f(pen));
        pen.dots(0, down, w, h, &self.dots);
        for (s, front) in &scene.grounds {
            units(&|pen| tricks.ground(pen, *s, d));
            pen.dots(0, down, w, h, front);
        }
        scene.casts.iter().for_each(|(x, y, p)| pen.dots(*x, y + down, p.0, p.1, &p.2));
        units(&|pen| tricks.over(pen, d, self.night, time));
    }
    fn mark(&mut self, s: Slot, colour: u32) -> &[u8] {
        let (art, size) = (&self.art, self.size);
        self.marks.entry((s, colour)).or_insert_with(|| decor::fit(&art.outline(s, colour, 2), (decor::W, decor::H), size))
    }
}
/// The room at one moment as a picture, for tests: without anything that can be pushed about.
#[cfg(test)]
pub fn compose(art: &mut Scenery, tricks: &Tricks, d: &Decor, time: f32) -> Result<Vec<u8>> {
    let (w, h) = (decor::W, decor::H);
    let off = tricks.offs(d);
    art.make(d, false, &off, (w, h))?;
    let scene = art.scene(tricks, d, false, &off, decor::FINE);
    sheet::dots(w as u32, h as u32, |pen| art.show(pen, &scene, tricks, d, time, 0, decor::FINE))
}

/// The room without its windows, for tests.
#[cfg(test)]
pub struct Stage {
    pub world: World,
    place: Place,
    props: Props,
    pub decor: Decor,
}
#[cfg(test)]
impl Stage {
    pub fn new() -> Stage {
        let world = crate::world::sample();
        let mut s = Stage { place: place(&world, true), world, props: Props::new(), decor: Decor::default() };
        s.furnish();
        s
    }
    pub fn furnish(&mut self) {
        self.world = crate::world::sample();
        arrange(&mut self.props, &self.decor);
        furnish(self.place, &self.props, &self.decor, &mut self.world);
    }
    pub fn touched(&self, p: Prop) -> bool {
        self.props.touched(p)
    }
    pub fn step(&mut self, dt: f32, events: &[crate::life::Event], h: &crate::life::Habits) {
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

/// What else is open besides the room.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cards {
    /// Something that is no card of the room.
    pub any: bool,
    pub wardrobe: bool,
    pub prefs: bool,
    pub shop: bool,
}

pub struct Room {
    wall: Face,
    card: Face,
    /// The buttons beside it.
    nav: Face,
    place: Place,
    /// The screen it is on.
    world: World,
    scenery: Option<Scenery>,
    props: Props,
    pub decor: Decor,
    /// What there is in the shop stands here as long as you look at it there.
    pub tries: Option<(Slot, usize)>,
    /// What of all this is yours, and whether there is a shop for the rest.
    pub yours: Yours,
    care: bool,
    /// What the things do when they are clicked, and the minute on the clock.
    tricks: Tricks,
    time: f32,
    /// Not written down yet.
    fresh: bool,
    /// The place that you have chosen, while the card for that is open. At first there is none, and the card shows all of them.
    slot: Option<Slot>,
    /// Where its colour is on the two strips, and the one you hold.
    tone: (f32, f32),
    pulls: Option<Do>,
    samples: HashMap<(Slot, usize), Sample>,
    /// 0 is inside the bar, 1 stands on it.
    grown: f32,
    sinking: bool,
    pub tab: Option<Tab>,
    toy: Option<Toy>,
    /// Cards of somebody else.
    cards: Cards,
    /// The place the keyboard is at.
    focus: Option<usize>,
    /// The thing the pointer is on, while one can choose.
    over: Option<Slot>,
    /// And while one can play with it: since where the pointer is on it.
    on: Option<(Slot, (f32, f32))>,
    dirty: bool,
}

impl Room {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR, w: &World, cfg: &Config) -> Result<Room> {
        let face = |name| Ok::<_, Error>(Face { layer: Layer::new(studio, class, name)?, spots: vec![], mouse: (-9.0, -9.0) });
        Ok(Room {
            wall: face(w!("Catio"))?,
            card: face(w!("Catio menu"))?,
            nav: face(w!("Catio room buttons"))?,
            place: place(w, cfg.right),
            world: w.clone(),
            scenery: None,
            props: Props::new(),
            decor: Decor::load(),
            tries: None,
            yours: Yours::default(),
            care: cfg.care,
            tricks: Tricks::default(),
            time: sys::indoors(),
            fresh: false,
            slot: None,
            tone: (0.0, 0.0),
            pulls: None,
            samples: HashMap::new(),
            grown: 0.0,
            sinking: false,
            tab: None,
            toy: None,
            cards: Cards::default(),
            focus: None,
            over: None,
            on: None,
            dirty: true,
        })
    }
    pub fn window(&self) -> HWND {
        self.wall.layer.hwnd
    }
    /// The window where this is to be clicked, and the place on it.
    #[cfg(test)]
    pub fn find(&self, d: Do) -> Option<(HWND, i32, i32)> {
        let k = self.place.k;
        let of = |f: &Face| f.spots.iter().find(|s| s.1 == d).map(|s| (f.layer.hwnd, ((s.0.x + s.0.w / 2.0) * k) as i32, ((s.0.y + s.0.h / 2.0) * k) as i32));
        of(&self.nav).or_else(|| of(&self.wall)).or_else(|| of(&self.card))
    }
    #[cfg(test)]
    pub fn chosen(&self) -> Option<Slot> {
        self.slot
    }
    pub fn mine(&self, h: isize) -> bool {
        [&self.wall, &self.card, &self.nav].iter().any(|f| f.layer.hwnd.0 as isize == h)
    }
    /// What the button under the pointer is for.
    pub fn hint(&self, h: isize, vi: bool) -> Option<Hint> {
        if h == self.wall.layer.hwnd.0 as isize {
            let (s, (x, y)) = self.on?;
            let (p, i) = (self.place, self.shown().style(s)?);
            let (x, y) = (p.left + x * p.k, p.base - (HIGH - y) * p.k);
            let near = 9.0 * p.k;
            return Some(Hint::new((x - near, y - near, x + near, y + near), if vi { s.styles()[i].vi } else { s.styles()[i].en }, trick::says(s, i, vi)));
        }
        if h != self.nav.layer.hwnd.0 as isize {
            return None;
        }
        let (r, _, name) = self.nav.spots[self.nav.over()?];
        let (p, x) = (self.place, beside(self.place));
        let y = p.base - HIGH * p.k;
        Some(Hint::new((x + r.x * p.k, y + r.y * p.k, x + r.right() * p.k, y + r.bottom() * p.k), name, ""))
    }
    pub fn front(&self) {
        unsafe {
            let _ = SetForegroundWindow(self.wall.layer.hwnd);
        }
    }
    /// The menu lies above the cat, the room below it.
    pub fn raise(&self) {
        if !self.nav.spots.is_empty() {
            self.nav.layer.raise();
        }
        if self.tab.is_some() {
            self.card.layer.raise();
        }
    }
    pub fn hide(&mut self) {
        [&mut self.wall, &mut self.card, &mut self.nav].into_iter().for_each(|f| f.layer.hide());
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
    /// Something in it moves.
    pub fn busy(&self) -> bool {
        self.moving() || self.props.moving() || self.pulls.is_some() || self.tricks.moving()
    }
    pub fn close(&mut self) {
        (self.sinking, self.tab, self.toy, self.dirty) = (true, None, None, true);
        (self.on, self.tries) = (None, None);
        self.tricks.end();
    }
    pub fn closing(&self) -> bool {
        self.sinking
    }
    pub fn stay(&mut self) {
        if std::mem::take(&mut self.sinking) {
            // Closed is closed: everything is back in its place.
            self.props = Props::new();
        }
    }
    /// A new screen, another size of its parts, or the other corner.
    pub fn settle(&mut self, w: &World, cfg: &Config) {
        let p = place(w, cfg.right);
        if p != self.place {
            (self.place, self.dirty) = (p, true);
        }
        self.world = w.clone();
    }
    /// Is it still where it can be? Islands grow and shrink all the time; that does not move it.
    pub fn fits(&self, w: &World) -> bool {
        let p = self.place;
        p.k == w.k && p.left >= w.left && p.left + WIDE * p.k <= w.right && (p.end == w.floor.round() || p.end > w.floor)
    }
    /// Make the room part of what the cat walks on.
    pub fn furnish(&mut self, w: &mut World) {
        if !self.stands() {
            return;
        }
        arrange(&mut self.props, &self.decor);
        furnish(self.place, &self.props, &self.decor, w);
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
    /// What it covers while it stands: left, top, right, bottom.
    pub fn area(&self) -> (f32, f32, f32, f32) {
        let p = self.place;
        (p.left, p.base - HIGH * p.k, p.left + WIDE * p.k, p.base)
    }
    /// The same with the buttons beside it. Other cards keep clear of them, too.
    pub fn whole(&self) -> (f32, f32, f32, f32) {
        let a = self.area();
        (a.0, a.1, beside(self.place) + NAV * self.place.k, a.3)
    }
    /// Where a toy leaves the chest.
    pub fn chest(&self) -> (f32, f32) {
        let p = self.place;
        (p.left + (-38.0 - LEFT) * p.k, p.base - (HIGH - TOP + 50.0) * p.k)
    }

    // Input.

    fn face(&mut self, h: isize) -> &mut Face {
        if h == self.card.layer.hwnd.0 as isize {
            &mut self.card
        } else if h == self.nav.layer.hwnd.0 as isize {
            &mut self.nav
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
        // Whatever is under the pointer lights up, also when that is its picture on the card.
        let before = self.over;
        self.over = if h == self.wall.layer.hwnd.0 as isize {
            self.look_up()
        } else {
            let f = self.face(h);
            now.and_then(|i| if let Do::Part(s) = f.spots[i].1 { Some(s) } else { None })
        };
        self.dirty |= before != self.over;
        let on = self.play_at();
        if on != self.on.map(|o| o.0) {
            self.on = on.map(|s| (s, self.wall.mouse));
        }
        now.is_some() || self.over.is_some() || self.on.is_some()
    }
    pub fn leave(&mut self) {
        [&mut self.wall, &mut self.card, &mut self.nav].into_iter().for_each(|f| f.mouse = (-9.0, -9.0));
        // Nothing stays lit up when the pointer is gone.
        (self.over, self.on) = (None, None);
        self.dirty = true;
    }
    /// The room as one sees it: yours, with what you look at in the shop.
    fn shown(&self) -> Decor {
        let mut d = self.decor;
        if let Some((s, i)) = self.tries {
            d.put(s, Some(i));
        }
        d
    }
    /// The thing under the pointer that does something when it is clicked. What can be pushed about is before all of them, and moves by itself.
    fn play_at(&self) -> Option<Slot> {
        let (x, y) = self.wall.mouse;
        if self.tab.is_some() || !self.stands() || self.wall.over().is_some() || self.toy.is_some_and(|t| t.led()) {
            return None;
        }
        let (u, v) = (x + LEFT, TOP - y);
        if self.props.seen().iter().flatten().any(|s| (u - s.at.0).abs() < s.half.0 && (v - s.at.1).abs() < s.half.1) {
            return None;
        }
        self.scenery.as_ref()?.art.at(x, y)
    }
    /// You click this thing.
    fn play(&mut self, s: Slot) -> Option<Act> {
        let i = self.shown().style(s)?;
        let (x, y) = self.wall.mouse;
        Some(self.tricks.touch(s, i, (x + LEFT, TOP - y)))
    }
    pub fn press(&mut self, h: isize) -> Option<Do> {
        self.focus = None;
        self.dirty = true;
        let (wall, Place { left, base, k, .. }) = (h == self.wall.layer.hwnd.0 as isize, self.place);
        let f = self.face(h);
        match f.over().map(|i| f.spots[i].1) {
            Some(d) => {
                if d == Do::Wardrobe && !self.cards.wardrobe {
                    self.play(Slot::Closet);
                }
                self.done(d)
            }
            None if !wall => None,
            None if self.tab == Some(Tab::Decor) => {
                if let Some(s) = self.look_up() {
                    // Once more, and it is not chosen any longer.
                    self.slot = Some(s).filter(|_| self.slot != Some(s));
                }
                None
            }
            None if self.toy.is_some_and(|t| t.led()) => self.done(Do::Take(self.toy?)),
            None => {
                let (x, y) = (left + self.wall.mouse.0 * k, base - (HIGH - self.wall.mouse.1) * k);
                let act = self.play_at().and_then(|s| self.play(s));
                Some(act.map_or(Do::Come(x, y), |a| Do::Marvel(x, y, a)))
            }
        }
    }
    /// What the room can do by itself is done; the rest is for the program.
    fn done(&mut self, d: Do) -> Option<Do> {
        self.dirty = true;
        match d {
            Do::Show(t) => {
                self.tab = if self.tab == Some(t) { None } else { Some(t) };
                // Nothing is chosen until you do.
                (self.slot, self.over, self.on) = (None, None, None);
                None
            }
            Do::Settings | Do::Shop => {
                // One card at a time.
                self.tab = None;
                Some(d)
            }
            Do::Part(s) => {
                // It is on another side of the card now.
                (self.slot, self.over) = (Some(s), None);
                None
            }
            Do::Parts => {
                self.slot = None;
                None
            }
            Do::Next(on) => {
                let n = decor::SLOTS;
                let at = self.slot.map_or(if on { n - 1 } else { 0 }, |s| s as usize);
                self.slot = Some(Slot::ALL[(at + if on { 1 } else { n - 1 }) % n]);
                None
            }
            Do::Offer(..) => {
                self.tab = None;
                Some(d)
            }
            Do::Style(i) => {
                self.decor.put(self.slot?, i);
                self.fresh = true;
                None
            }
            Do::Dye(i) => {
                self.decor.paint(self.slot?, DYES[i].0);
                self.fresh = true;
                None
            }
            Do::Hue | Do::Deep => {
                self.pulls = Some(d);
                None
            }
            _ => Some(d),
        }
    }
    /// The thing under the pointer, while one can choose.
    fn look_up(&self) -> Option<Slot> {
        let (x, y) = self.wall.mouse;
        if self.tab != Some(Tab::Decor) || self.wall.over().is_some() {
            return None;
        }
        // Where nothing is, but could be.
        let bay = Slot::ALL.into_iter().filter(|s| self.decor.style(*s).is_none()).find(|s| s.bay().has(x, y));
        bay.or_else(|| self.scenery.as_ref()?.art.at(x, y))
    }
    /// Where the colour of the chosen place is on the strips. What you have mixed yourself is known exactly.
    fn toned(&self, slot: Slot) -> (f32, f32) {
        let c = self.decor.dye(slot);
        if dress::mix(self.tone.0, self.tone.1) == c {
            self.tone
        } else {
            dress::unmix(c)
        }
    }
    /// The button is down on a strip: the colour follows the pointer, wherever that goes.
    fn pull(&mut self) {
        let (Some(d), Some(slot)) = (self.pulls, self.slot) else { return self.pulls = None };
        let r = strip(tall(slot).1, d == Do::Deep);
        let x = (sys::pointer().0 as f32 - self.above(tall(slot)).0) / self.place.k;
        let to = ((x - r.x - END) / (r.w - 2.0 * END)).clamp(0.0, 1.0);
        let was = self.toned(slot);
        self.tone = if d == Do::Hue { (to.min(0.999), was.1) } else { (was.0, to) };
        let c = dress::mix(self.tone.0, self.tone.1);
        self.dirty |= c != self.decor.dye(slot);
        self.decor.paint(slot, c);
        if !sys::down(VK_LBUTTON) {
            (self.pulls, self.fresh) = (None, true);
        }
    }
    /// Where a card of this size is: above the room if there is space, else beside it.
    fn above(&self, size: (f32, f32)) -> (f32, f32) {
        let k = self.place.k;
        let (w, a) = (World { k, ..self.world.clone() }, self.area());
        let at = faces::beside(&w, a, size);
        // Right above the room, and only beside it the buttons are in its way.
        let over = at.1 + (faces::RIM + size.1) * k <= a.1 || at.1 + faces::RIM * k >= a.3;
        let (x, y) = if over { at } else { faces::beside(&w, self.whole(), size) };
        ((x + faces::RIM * k).round(), (y + faces::RIM * k).round())
    }
    /// Escape goes back one step. `None` when there is nothing left to go back from.
    pub fn back(&mut self) -> Option<Option<Do>> {
        self.dirty = true;
        self.focus = None;
        if self.tab.is_some() {
            // From one thing to all of them, and only then away.
            if self.slot.take().is_none() {
                self.tab = None;
            }
            return Some(None);
        }
        self.toy.map(|t| Some(Do::Take(t)))
    }
    pub fn key(&mut self, key: VIRTUAL_KEY) -> Option<Do> {
        self.dirty = true;
        if self.tab == Some(Tab::Decor) {
            // From place to place, and up and down through its styles.
            let turn = |s: Slot, by: usize| {
                // Only what is yours. The rest wants to be clicked.
                let all: Vec<_> = self.choices(s).into_iter().filter(|c| c.is_none_or(|i| self.yours.has(s, i))).collect();
                let at = all.iter().position(|c| *c == self.decor.style(s)).unwrap_or(0);
                Do::Style(all[(at + if by == 0 { all.len() - 1 } else { by }) % all.len()])
            };
            let d = match key {
                VK_LEFT | VK_RIGHT => Some(Do::Next(key == VK_RIGHT)),
                VK_UP => self.slot.map(|s| turn(s, 0)),
                VK_DOWN => self.slot.map(|s| turn(s, 1)),
                _ => None,
            };
            if let Some(d) = d {
                self.focus = None;
                return self.done(d);
            }
        }
        let d = match key {
            VK_TAB => {
                let back = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
                let n = self.places().count();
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
                self.places().nth(i).map(|s| s.1)
            }
            _ => None,
        }?;
        self.done(d)
    }

    /// Everything to click, in the order of the keyboard: beside the room, in it, and on its card.
    fn places(&self) -> impl Iterator<Item = &(Box2, Do, &'static str)> {
        [&self.nav, &self.wall, &self.card].into_iter().flat_map(|f| &f.spots)
    }
    /// The one the keyboard is at, if it is among these, which come after so many others.
    fn ring(focus: Option<usize>, spots: &[(Box2, Do, &'static str)], after: usize) -> Option<Box2> {
        focus.and_then(|i| spots.get(i.checked_sub(after)?)).map(|s| s.0)
    }

    // Painting.

    /// What can be in this place: what is yours, and what the shop has, if there is one.
    fn choices(&self, s: Slot) -> Vec<Option<usize>> {
        choices(s).into_iter().filter(|c| c.is_none_or(|i| self.care || self.yours.has(s, i))).collect()
    }
    /// Let time go by. `toy` is the one that is out.
    pub fn frame(&mut self, dt: f32, cfg: &Config, toy: Option<Toy>, cards: Cards) {
        if self.moving() {
            self.grown = (self.grown + if self.sinking { -dt } else { dt } / GROWS).clamp(0.0, 1.0);
            self.dirty = true;
        }
        if self.toy != toy {
            (self.toy, self.dirty) = (toy, true);
        }
        self.care = cfg.care;
        if self.cards != cards {
            if cards != Cards::default() && self.cards == Cards::default() {
                // One card at a time.
                self.tab = None;
            }
            (self.cards, self.dirty) = (cards, true);
        }
        if self.tricks.moving() {
            self.tricks.step(dt, &self.shown());
            self.dirty = true;
        }
        self.pull();
        if self.fresh && self.pulls.is_none() {
            self.decor.save();
            self.fresh = false;
        }
        if self.stands() && self.props.moving() {
            self.props.step(dt);
            self.dirty = true;
        }
        let time = sys::indoors();
        let night = sys::dark_indoors(time);
        if self.time != time {
            // There may be a clock on the wall.
            (self.time, self.dirty) = (time, true);
        }
        if self.scenery.as_ref().is_none_or(|a| a.night != night) {
            self.dirty = true;
        }
        if self.dirty && self.paint(cfg, night).is_ok() {
            self.dirty = false;
        }
    }

    fn paint(&mut self, cfg: &Config, night: bool) -> Result<()> {
        let Place { left, base, k, .. } = self.place;
        let (w, h) = ((WIDE * k).round() as usize, (HIGH * k).round() as usize);
        if self.scenery.as_ref().is_none_or(|a| a.night != night) {
            self.scenery = Some(Scenery::new(night)?);
        }
        let vi = vi(cfg);
        // It comes up fast and settles a little too high, like something that springs open.
        let t = self.grown;
        let ease = if self.sinking { t * t } else { 1.0 - (1.0 - t).powi(3) * (1.0 - 1.9 * t) };
        let down = ((1.0 - ease) * h as f32).round() as i32;
        self.wall.spots.clear();
        let ready = self.stands();
        let focus = self.focus;
        self.buttons(cfg.care, vi)?;
        let (tab, wardrobe, slot, over, time) = (self.tab, self.cards.wardrobe, self.slot, self.over, self.time);
        let decor = &self.shown();
        let Room { wall, nav, scenery, props, tricks, .. } = self;
        let Some(scenery) = scenery else { return Ok(()) };
        let off = tricks.offs(decor);
        scenery.make(decor, wardrobe, &off, (w, h))?;
        let scene = scenery.scene(tricks, decor, wardrobe, &off, k);
        let choosing = ready && tab == Some(Tab::Decor);
        if ready && !choosing {
            // Both open by themselves as well.
            wall.spot(CHEST, Do::Toys, if vi { "Hộp đồ chơi" } else { "Toy box" });
            if cfg.care {
                wall.spot(CLOSET, Do::Wardrobe, if vi { "Tủ đồ" } else { "Wardrobe" });
            }
        }
        // What is there gets a line around it, and what is not, a frame where it would be.
        let marks: Vec<(Slot, u32)> = [(over.filter(|o| Some(*o) != slot), 0xfdf6e7), (slot, YARN)].into_iter().filter(|_| choosing).filter_map(|(s, c)| Some((s?, c))).collect();
        let lines: Vec<Vec<u8>> = marks.iter().filter(|m| decor.style(m.0).is_some()).map(|m| scenery.mark(m.0, m.1).to_vec()).collect();
        let bays: Vec<(Box2, u32)> = Slot::ALL.into_iter().filter(|s| choosing && decor.style(*s).is_none()).map(|s| (s.bay(), marks.iter().find(|m| m.0 == s).map_or(0xd9ccb4, |m| m.1))).collect();
        let art = scenery;
        let ring = Room::ring(focus, &wall.spots, nav.spots.len());
        let hover = wall.over().map(|i| (wall.spots[i].0, wall.spots[i].2));
        wall.layer.show(left as i32, base as i32 - h as i32, w as i32, h as i32, |pen| {
            art.show(pen, &scene, tricks, decor, time, down, k);
            props.paint(pen, &art.sheets, 0.0, down as f32, k);
            lines.iter().for_each(|l| pen.dots(0, down, w, h, l));
            pen.at(0.0, 0.0, k, |pen| {
                for (r, c) in &bays {
                    pen.round_box(*r, 8.0, Ink(0x33261c, 0.22));
                    pen.round_edge(*r, 8.0, 1.6, ink(*c));
                    pen.text("\u{E710}", *r, ICONS, 11.0, 400, Align::Center, ink(*c));
                }
                if let Some(r) = ring {
                    pen.round_edge(bx(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0), 18.0, 2.0, ink(YARN));
                }
                if let Some((r, name)) = hover {
                    tip(pen, r, name);
                }
            });
        })?;
        match self.tab.filter(|_| self.stands()) {
            Some(t) => self.menu(t, vi),
            None => {
                self.card.layer.hide();
                self.card.spots.clear();
                Ok(())
            }
        }
    }

    /// The column of buttons beside the room.
    fn buttons(&mut self, shop: bool, vi: bool) -> Result<()> {
        self.nav.spots.clear();
        if !self.stands() {
            self.nav.layer.hide();
            return Ok(());
        }
        let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
        let all = [
            Some((Do::Settings, t("Settings", "Cài đặt"), self.cards.prefs)),
            Some((Do::Show(Tab::Decor), t("Decorate", "Trang trí"), self.tab == Some(Tab::Decor))),
            shop.then_some((Do::Shop, t("Shop", "Cửa hàng"), self.cards.shop)),
            Some((Do::Close, t("Close the room", "Đóng phòng"), false)),
        ];
        let mut todo = vec![];
        for (i, (d, name, on)) in all.into_iter().flatten().enumerate() {
            let r = bx((NAV - 32.0) / 2.0, 6.0 + i as f32 * STEP, 32.0, 32.0);
            todo.push((r, d, on, self.nav.spot(r, d, name)));
        }
        let ring = Room::ring(self.focus, &self.nav.spots, 0);
        let (p, high) = (self.place, 12.0 + todo.len() as f32 * STEP);
        self.nav.layer.show(beside(p) as i32, (p.base - HIGH * p.k) as i32, (NAV * p.k) as i32, (high * p.k) as i32, |pen| {
            pen.at(0.0, 0.0, p.k, |pen| {
                for (r, d, on, over) in &todo {
                    button(pen, *r, *d, *on, *over);
                }
                if let Some(r) = ring {
                    pen.round_edge(bx(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0), 18.0, 2.0, ink(YARN));
                }
            })
        })
    }
    /// How large the menu is, and its painting.
    fn card(&mut self, tab: Tab, vi: bool, dark: bool) -> (f32, f32, Strokes) {
        let (wide, high) = self.slot.map_or(DECOR, tall);
        let c = if dark { &DARK } else { &LIGHT };
        self.card.spots.clear();
        // First what is where, then the painting, which needs the window for itself.
        let mut todo: Strokes = vec![Box::new(move |pen| {
            let r = bx(1.0, 1.0, wide - 2.0, high - 2.0);
            pen.round_box(r, 20.0, ink(c.card));
            pen.round_edge(r, 20.0, 1.0, ink(c.line));
        })];
        match tab {
            Tab::Decor => match self.slot {
                Some(s) => self.styles(&mut todo, s, c, vi),
                None => self.parts(&mut todo, c, vi),
            },
        }
        let ring = Room::ring(self.focus, &self.card.spots, self.nav.spots.len() + self.wall.spots.len());
        if let Some(r) = ring {
            todo.push(Box::new(move |pen| pen.round_edge(bx(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0), 12.0, 2.0, ink(YARN))));
        }
        (wide, high, todo)
    }
    fn menu(&mut self, tab: Tab, vi: bool) -> Result<()> {
        let (wide, high, todo) = self.card(tab, vi, sys::dark());
        let k = self.place.k;
        let (x, y) = self.above((wide, high));
        self.card.layer.show(x as i32, y as i32, (wide * k) as i32, (high * k) as i32, |pen| pen.at(0.0, 0.0, k, |pen| todo.iter().for_each(|f| f(pen))))?;
        self.card.layer.raise();
        Ok(())
    }
    /// What this looks like in this colour, not larger than it has to be.
    fn sample(&mut self, slot: Slot, i: usize) -> Option<Picture> {
        use std::collections::hash_map::Entry::*;
        let dye = self.decor.dye_of(slot, i);
        let s = match self.samples.entry((slot, i)) {
            Occupied(e) => e.into_mut(),
            Vacant(e) => e.insert(Sample::new(slot, i, if slot == Slot::Bed { (300, 126) } else { (150, 108) }).ok()?),
        };
        Some(s.dyed(dye))
    }
    /// Every place in the room as it is now. This comes first: nothing is chosen for you.
    fn parts(&mut self, todo: &mut Strokes, c: &'static Colours, vi: bool) {
        let wide = DECOR.0;
        let title = if vi { "Chọn món muốn đổi" } else { "What would you like to change?" };
        todo.push(Box::new(move |pen| pen.text(title, bx(20.0, 7.0, wide - 40.0, 28.0), FONT, 15.0, 650, Align::Center, ink(c.text))));
        let each = (wide - 24.0) / 5.0;
        for (i, slot) in Slot::ALL.into_iter().enumerate() {
            let cell = bx(12.0 + (i % 5) as f32 * each + 1.0, 38.0 + (i / 5) as f32 * 78.0, each - 2.0, 76.0);
            let over = self.card.spot(cell, Do::Part(slot), slot.name(vi));
            // In the room the pointer is on it.
            let over = over || self.over == Some(slot);
            let picture = self.decor.style(slot).and_then(|i| self.sample(slot, i));
            todo.push(Box::new(move |pen| {
                if over {
                    pen.round_box(cell, 11.0, ink(c.track));
                }
                example(pen, c, &picture, (cell.x + cell.w / 2.0, cell.y + 30.0), (58.0, 44.0));
                pen.text(slot.name(vi), bx(cell.x - 2.0, cell.bottom() - 20.0, cell.w + 4.0, 17.0), FONT, 11.5, 400, Align::Center, ink(c.text));
            }));
        }
    }
    /// The card for one place of the room: its styles, and its colour.
    fn styles(&mut self, todo: &mut Strokes, slot: Slot, c: &'static Colours, vi: bool) {
        let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
        let (dye, tone, wide) = (self.decor.dye(slot), self.toned(slot), DECOR.0);
        let tops = [
            (12.0, Do::Parts, "\u{E80A}", t("Everything in the room", "Mọi món trong phòng")),
            (wide - 74.0, Do::Next(false), "\u{E76B}", t("Before", "Trước")),
            (wide - 42.0, Do::Next(true), "\u{E76C}", t("Next", "Tiếp")),
        ];
        for (x, d, icon, name) in tops {
            let r = bx(x, 7.0, 30.0, 28.0);
            let over = self.card.spot(r, d, name);
            todo.push(Box::new(move |pen| {
                if over {
                    pen.round_box(r, 9.0, ink(c.track));
                }
                pen.text(icon, r, ICONS, 12.0, 400, Align::Center, ink(c.text));
            }));
        }
        let title = slot.name(vi);
        todo.push(Box::new(move |pen| {
            pen.text(title, bx(80.0, 7.0, wide - 160.0, 28.0), FONT, 15.0, 650, Align::Center, ink(c.text));
        }));
        let all = self.choices(slot);
        let high = tall(slot).1;
        let each = (wide - 24.0) / 4.0;
        for (i, what) in all.into_iter().enumerate() {
            let mut cell = bx(12.0 + (i % 4) as f32 * each + 2.0, 40.0 + (i / 4) as f32 * 86.0, each - 4.0, 82.0);
            let mut name = what.map_or(t("Nothing", "Cất đi"), |i| t(slot.styles()[i].en, slot.styles()[i].vi));
            if slot == Slot::Bed {
                // There is one kind of it, so it can be large. One does not see it in the room, so this says where it is.
                (cell.x, cell.w, name) = (12.0 + each + 2.0, 2.0 * each - 4.0, trick::says(slot, i, vi));
            }
            // What is not yours says what it costs, and leads to the shop.
            let price = what.filter(|i| !self.yours.has(slot, *i)).map(|i| slot.styles()[i].price);
            let does = match (what, price) {
                (Some(i), Some(_)) => Do::Offer(slot, i),
                _ => Do::Style(what),
            };
            let (over, on) = (self.card.spot(cell, does, name), self.decor.style(slot) == what);
            let picture = what.and_then(|i| self.sample(slot, i));
            todo.push(Box::new(move |pen| {
                if on || over {
                    let chosen = if c.card == DARK.card { 0x6a5426 } else { 0xf3dcae };
                    pen.round_box(cell, 11.0, ink(if on { chosen } else { c.track }));
                }
                let (y, most) = if slot == Slot::Bed { (33.0, (138.0, 58.0)) } else if price.is_some() { (39.0, (66.0, 44.0)) } else { (33.0, (74.0, 53.0)) };
                example(pen, c, &picture, (cell.x + cell.w / 2.0, cell.y + y), most);
                if let Some(price) = price {
                    let text = price.to_string();
                    let r = bx(cell.right() - 37.0, cell.y - 1.0, 36.0, 18.0);
                    pen.round_box(r, 9.0, Ink(c.card, 0.92));
                    pen.round_edge(r, 9.0, 1.0, ink(c.line));
                    coin::one(pen, r.x + 10.0, r.y + 9.0, 5.5);
                    pen.text(&text, bx(r.x + 17.0, r.y, 20.0, r.h), FONT, 11.5, 650, Align::Left, ink(c.text));
                }
                pen.text(name, bx(cell.x, cell.bottom() - 20.0, cell.w, 17.0), FONT, 11.5, if on { 650 } else { 400 }, Align::Center, ink(c.text));
            }));
        }
        for (i, (colour, en, viet)) in DYES.into_iter().enumerate() {
            let r = bx(14.0 + i as f32 * (wide - 28.0) / 9.0, high - 72.0, (wide - 28.0) / 9.0, 32.0);
            let (over, mine) = (self.card.spot(r, Do::Dye(i), t(en, viet)), dye == colour);
            todo.push(Box::new(move |pen| {
                let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
                if mine || over {
                    pen.oval(x, y, 15.0, 15.0, ink(if mine { c.text } else { c.track }));
                    pen.oval(x, y, 13.0, 13.0, ink(c.card));
                }
                pen.oval(x, y, 11.0, 11.0, Ink(c.dim, 0.5));
                pen.oval(x, y, 10.4, 10.4, ink(colour));
            }));
        }
        for d in [Do::Hue, Do::Deep] {
            let r = strip(high, d == Do::Deep);
            let over = self.card.spot(r, d, if d == Do::Hue { t("Colour", "Màu") } else { t("Light or dark", "Sáng hay tối") }) || self.pulls == Some(d);
            todo.push(Box::new(move |pen| {
                let y = r.y + r.h / 2.0;
                let bar = bx(r.x, y - 6.0, r.w, 12.0);
                let of = |s: f32| if d == Do::Hue { dress::mix(s, 0.5) } else { dress::mix(tone.0, s) };
                // Slices, with a round one at each end.
                for (s, x) in [(0.0, bar.x + END), (1.0, bar.right() - END)] {
                    pen.oval(x, y, END, END, ink(of(s)));
                }
                let w = (bar.w - 2.0 * END) / 64.0;
                for i in 0..64 {
                    pen.round_box(bx(bar.x + END + i as f32 * w, bar.y, w + 0.6, bar.h), 0.0, ink(of((i as f32 + 0.5) / 64.0)));
                }
                let at = bar.x + END + (bar.w - 2.0 * END) * if d == Do::Hue { tone.0 } else { tone.1 };
                let more = if over { 1.2 } else { 0.0 };
                pen.oval(at, y, 10.0 + more, 10.0 + more, Ink(0x000000, 0.28));
                pen.oval(at, y, 9.2 + more, 9.2 + more, ink(0xffffff));
                pen.oval(at, y, 6.6 + more, 6.6 + more, ink(if d == Do::Hue { of(tone.0) } else { dye }));
            }));
        }
    }
    /// Its menus as pictures, to look at while working on them.
    pub fn draw(dir: &str) -> Result<()> {
        let studio = Studio::new()?;
        let mut room = Room::new(&studio, w!("Static"), &sys::look(), &Config::default())?;
        let some = [(Some(Slot::Wall), true, false), (Some(Slot::Tree), true, true), (Some(Slot::Closet), false, false), (Some(Slot::Corner), true, false), (Some(Slot::Bed), true, false), (None, true, false), (None, false, true)];
        for (slot, vi, dark) in some {
            (room.slot, room.decor) = (slot, Decor::default());
            if slot.is_none() && dark {
                room.decor.put(Slot::Corner, None);
            }
            let (wide, high, todo) = room.card(Tab::Decor, vi, dark);
            let name = slot.map_or(if dark { "all-dark" } else { "all" }, |s| s.id());
            sheet::png(&format!("{dir}/menu-decor-{name}.png"), (wide * 1.25) as u32, (high * 1.25) as u32, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, 1.25, |pen| todo.iter().for_each(|f| f(pen))))?;
        }
        // The buttons beside it, one of them on and one of them under the pointer.
        let all = [(Do::Settings, false, false), (Do::Show(Tab::Decor), true, false), (Do::Shop, false, true), (Do::Close, false, false)];
        sheet::png(&format!("{dir}/room-buttons.png"), (NAV * 2.0) as u32, ((12.0 + 4.0 * STEP) * 2.0) as u32, 1.0, Some(0x5f8f86), |pen| {
            pen.at(0.0, 0.0, 2.0, |pen| all.iter().enumerate().for_each(|(i, (d, on, over))| button(pen, bx((NAV - 32.0) / 2.0, 6.0 + i as f32 * STEP, 32.0, 32.0), *d, *on, *over)))
        })?;
        Ok(())
    }

    /// What the things do, picture after picture on one sheet: all of them, or those with these names.
    pub fn tricks(dir: &str, only: &[String]) -> Result<()> {
        for night in [false, true] {
            let mut scenery = Scenery::new(night)?;
            for (s, i) in Slot::ROOM.into_iter().flat_map(|s| (0..s.styles().len()).map(move |i| (s, i))) {
                let name = decor::file(s, i, false);
                // At night only what shines.
                let shines = matches!((s, i), (Slot::Curtain, 6) | (Slot::Corner, 3) | (Slot::Shelf, 6) | (Slot::Tree, 6));
                if !only.is_empty() && !only.contains(&name) || only.is_empty() && night && !shines {
                    continue;
                }
                let mut d = Decor::default();
                d.put(s, Some(i));
                let mut tricks = Tricks::default();
                let at = match s {
                    Slot::Wall => (30.0, 100.0),
                    Slot::Floor => (-110.0, -4.0),
                    Slot::Curtain => (-60.0, 130.0),
                    _ => (0.0, 0.0),
                };
                // Where it is, with some air around it.
                let f = s.frame();
                let part = if matches!(s, Slot::Wall | Slot::Floor) { bx(0.0, 0.0, WIDE, HIGH) } else { bx((f.0 - LEFT - 20.0).max(0.0), (TOP - f.1 - 34.0).max(0.0), f.2 + 40.0, f.3 + 54.0) };
                let part = if s == Slot::Tree { bx(part.x - 40.0, 0.0, part.w + 40.0, part.y + part.h) } else { part };
                let part = bx(part.x, part.y, part.w.min(WIDE - part.x), part.h.min(HIGH - part.y));
                let (w, h) = ((part.w * 2.0) as u32, (part.h * 2.0) as u32);
                let cols = if part.w > 300.0 { 3 } else { 6 };
                let mut shots = vec![];
                let times = if cols == 3 { vec![0.0, 0.3, 0.7, 1.2, 1.8, 2.6] } else { vec![0.0, 0.12, 0.3, 0.5, 0.75, 1.05, 1.4, 1.8, 2.2, 2.7, 3.2, 9.0] };
                let mut then = 0.0;
                tricks.touch(s, i, at);
                for t in &times {
                    tricks.step(t - then, &d);
                    then = *t;
                    let off = tricks.offs(&d);
                    scenery.make(&d, s == Slot::Closet && *t < 8.0, &off, (decor::W, decor::H))?;
                    let scene = scenery.scene(&tricks, &d, s == Slot::Closet && *t < 8.0, &off, decor::FINE);
                    shots.push(sheet::dots(decor::W as u32, decor::H as u32, |pen| scenery.show(pen, &scene, &tricks, &d, 610.0, 0, decor::FINE))?);
                }
                tricks.end();
                let rows = shots.len() as u32 / cols;
                sheet::png(&format!("{dir}/trick-{name}{}.png", if night { "-night" } else { "" }), w * cols, h * rows, 1.0, Some(0x5f8f86), |pen| {
                    for (n, shot) in shots.iter().enumerate() {
                        let n = n as u32;
                        let to = bx((n % cols * w) as f32, (n / cols * h) as f32, w as f32 - 4.0, h as f32 - 4.0);
                        if let Some(b) = pen.sheet(decor::W, decor::H, shot) {
                            pen.piece(&b, bx(part.x * 2.0, part.y * 2.0, to.w, to.h), to, 1.0);
                        }
                    }
                })?;
            }
        }
        Ok(())
    }

    /// The room as it comes, by day and by night, and how else it can be. With a cat in it, to see how they fit together.
    pub fn stills(dir: &str) -> Result<()> {
        let home = Decor::default();
        let mut second = home;
        let mut third = home;
        for (i, s) in Slot::ROOM.into_iter().enumerate() {
            second.put(s, Some(1));
            third.put(s, Some(2));
            second.paint(s, [0xd9c7e8, 0xe8dccb, 0x7b5ea7, 0x3a7ca5, 0xf2ece0, 0x7b5ea7, 0xe9c46a, 0x3a7ca5, 0xc79a63][i]);
            third.paint(s, [0xf2c4c9, 0x9db8a0, 0x4f8a5b, 0xe86a92, 0x5b7f8f, 0x4f8a5b, 0xe9c46a, 0xb98a5e, 0x4f8a5b][i]);
        }
        let mut bare = home;
        Slot::ROOM.into_iter().for_each(|s| bare.put(s, None));
        bare.paint(Slot::Wall, 0x3b3a40);
        // And four rooms with what the shop has.
        let bought = [0, 1, 2, 3].map(|n| {
            let mut d = Decor::default();
            Slot::ROOM.into_iter().for_each(|s| d.put(s, (0..s.styles().len()).filter(|i| s.styles()[*i].price > 0).nth(n)));
            d
        });
        for (name, d, night, open) in
            [("home", home, false, false), ("night", home, true, false), ("open", home, false, true), ("second", second, false, false), ("second-open", second, true, true), ("third", third, false, false), ("third-open", third, true, true), ("bare", bare, false, false), ("shop-1", bought[0], false, false), ("shop-2", bought[1], true, true), ("shop-3", bought[2], false, true), ("shop-4", bought[3], true, false)]
        {
            let mut scenery = Scenery::new(night)?;
            let mut props = Props::new();
            arrange(&mut props, &d);
            let (w, h) = (decor::W, decor::H);
            scenery.make(&d, open, &[decor::Off::None; decor::SLOTS], (w, h))?;
            let (tricks, none) = (Tricks::default(), Scene { grounds: vec![], casts: vec![] });
            let line = scenery.mark(Slot::Closet, YARN).to_vec();
            sheet::png(&format!("{dir}/room-{name}.png"), w as u32, h as u32, 1.0, None, |pen| {
                scenery.show(pen, &none, &tricks, &d, 610.0, 0, decor::FINE);
                props.paint(pen, &scenery.sheets, 0.0, 0.0, decor::FINE);
                if name == "bare" {
                    pen.dots(0, 0, w, h, &line);
                }
                // One on the rug, and one wherever else it can be.
                let mut cats = vec![(REST, 0.0, Act::Sit)];
                if name != "night" {
                    cats.extend(perches(&d).iter().flatten().filter(|p| !p.0.deep()).map(|p| ((p.1 + p.2) / 2.0, p.3, Act::Loaf)));
                    cats.extend(ground(&d).iter().skip(1).map(|g| ((g.0 + g.1) / 2.0, g.2 * ABOVE.cos(), Act::Sit)));
                }
                for (x, v, act) in cats {
                    let look = Look { breed: &BREEDS[0].coats[4], pose: pose(act, 0.3, 0.0), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false };
                    pen.at((x - LEFT) * 2.0, (TOP - v) * 2.0, 1.0, |pen| cat::paint(pen, &look));
                }
            })?;
        }
        Ok(())
    }
}

/// How large the card for the room is, and with all there is for one place. And the ends of the strips on that.
const DECOR: (f32, f32) = (380.0, 202.0);
fn tall(s: Slot) -> (f32, f32) {
    (DECOR.0, DECOR.1 + 86.0 * (choices(s).len().div_ceil(4) - 1) as f32)
}
const END: f32 = 6.0;
fn strip(high: f32, deep: bool) -> Box2 {
    let wide = (DECOR.0 - 48.0) / 2.0;
    bx(18.0 + if deep { wide + 12.0 } else { 0.0 }, high - 36.0, wide, 26.0)
}
/// What can be there.
fn choices(s: Slot) -> Vec<Option<usize>> {
    (0..s.styles().len()).map(Some).chain(s.can_go().then_some(None)).collect()
}

/// What can be pushed about, by day or by night.
fn sheets(night: bool) -> Result<Sheets> {
    let get = |png: &[u8]| {
        let (w, h) = sheet::size(png)?;
        Ok::<_, Error>((w as usize, h as usize, sheet::picture(png, w, h)?))
    };
    Ok(Sheets { loose: get(LOOSE[night as usize])?, shades: get(SHADES[night as usize])?, light: if night { 0.62 } else { 1.0 } })
}

/// A picture in the middle of its place, not larger than `most`, or a cross where nothing is.
fn example(pen: &Pen, c: &Colours, picture: &Option<Picture>, (x, y): (f32, f32), most: (f32, f32)) {
    match picture.as_ref().and_then(|p| Some((p, pen.sheet(p.0, p.1, &p.2)?))) {
        Some(((w, h, _), sheet)) => {
            let (w, h) = (*w as f32, *h as f32);
            let k = (most.0 / w).min(most.1 / h);
            pen.piece(&sheet, bx(0.0, 0.0, w, h), bx(x - w * k / 2.0, y - h * k / 2.0, w * k, h * k), 1.0);
        }
        None => pen.text("\u{E711}", bx(x - 20.0, y - 20.0, 40.0, 40.0), ICONS, 18.0, 400, Align::Center, ink(c.dim)),
    }
}

fn button(pen: &Pen, r: Box2, d: Do, on: bool, over: bool) {
    let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let big = if over { 16.8 } else { 15.6 };
    pen.haze(x + 0.5, y + 3.0, big + 3.5, big + 2.5, Ink(0x000000, 0.35));
    pen.oval(x, y, big, big, ink(if on { YARN } else { 0xfdf6e7 }));
    let (icon, size) = match d {
        Do::Settings => ("\u{E713}", 15.5),
        Do::Show(_) => ("\u{E790}", 15.0),
        Do::Shop => ("\u{E7BF}", 15.0),
        _ => ("\u{E711}", 12.5),
    };
    pen.text(icon, r, ICONS, size, 400, Align::Center, ink(0x3d2c20));
}

/// The name of what the pointer is on, above it.
fn tip(pen: &Pen, r: Box2, name: &str) {
    let w = name.chars().count() as f32 * 6.9 + 20.0;
    let x = (r.x + r.w / 2.0 - w / 2.0).min(WIDE - 12.0 - w).max(14.0);
    let t = bx(x, r.y - 28.0, w, 24.0);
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
        let base = (60.0 + HIGH * 1.25).round();
        assert_eq!((p.base, p.end), (base, base));
    }
    /// The buttons are beside the room, all of them on the screen, and never over the room.
    #[test]
    fn the_buttons_are_outside() {
        let studio = Studio::new().unwrap();
        for w in [sample(), World { islands: vec![], floor: 1020.0, ..sample() }, World { islands: vec![], floor: 60.0, ..sample() }] {
            for (right, care) in [(true, true), (false, true), (true, false)] {
                let mut room = Room::new(&studio, w!("Static"), &w, &Config { right, ..Config::default() }).unwrap();
                room.buttons(care, true).unwrap();
                assert!(room.nav.spots.is_empty(), "not before it stands");
                room.grown = 1.0;
                room.buttons(care, true).unwrap();
                let (a, k, x) = (room.area(), room.place.k, beside(room.place));
                assert!(x >= a.2 && room.whole().2 == x + NAV * k, "over the room");
                assert!(x >= w.left && x + NAV * k <= w.right, "{x}");
                let what: Vec<Do> = room.nav.spots.iter().map(|s| s.1).collect();
                let all = [Do::Settings, Do::Show(Tab::Decor), Do::Shop, Do::Close];
                assert_eq!(what, all.into_iter().filter(|d| care || *d != Do::Shop).collect::<Vec<_>>());
                assert!(room.nav.spots.iter().all(|s| s.0.x >= 0.0 && s.0.right() <= NAV && s.0.bottom() < HIGH));
                room.close();
                room.buttons(care, true).unwrap();
                assert!(room.nav.spots.is_empty());
            }
        }
    }
    /// Nothing is chosen, and nothing is lit up, that you have not chosen or pointed at.
    #[test]
    fn nothing_chooses_itself() {
        let mut room = standing();
        let wall = room.wall.layer.hwnd.0 as isize;
        room.tab = None;
        room.done(Do::Show(Tab::Decor));
        assert_eq!((room.tab, room.slot, room.over), (Some(Tab::Decor), None, None));
        let k = room.place.k;
        let at = |x: f32, v: f32| (((x - LEFT) * k) as i32, ((TOP - v) * k) as i32);
        let tree = at(152.0, 40.0);
        // Only looked at: it lights up, and that ends when the pointer goes, wherever that is.
        assert!(room.mouse(wall, tree.0, tree.1));
        assert_eq!((room.over, room.slot), (Some(Slot::Tree), None));
        room.leave();
        assert_eq!((room.over, room.slot), (None, None));
        room.mouse(wall, tree.0, tree.1);
        let card = room.card.layer.hwnd.0 as isize;
        room.mouse(card, 1, 1);
        assert_eq!((room.over, room.slot), (None, None));
        // A click chooses it, and another one lets go of it.
        room.mouse(wall, tree.0, tree.1);
        room.press(wall);
        assert_eq!(room.slot, Some(Slot::Tree));
        room.press(wall);
        assert_eq!((room.slot, room.tab), (None, Some(Tab::Decor)));
        // From the card it is the same, with the way back.
        room.done(Do::Part(Slot::Rug));
        assert_eq!(room.slot, Some(Slot::Rug));
        assert_eq!((room.back(), room.slot, room.tab), (Some(None), None, Some(Tab::Decor)));
        assert_eq!((room.back(), room.tab), (Some(None), None));
        // Opened again it does not remember the last one.
        room.done(Do::Show(Tab::Decor));
        room.done(Do::Part(Slot::Rug));
        room.done(Do::Show(Tab::Decor));
        room.done(Do::Show(Tab::Decor));
        assert_eq!((room.tab, room.slot), (Some(Tab::Decor), None));
        // Without a choice there is nothing to change.
        let was = room.decor;
        assert!([VK_UP, VK_DOWN].into_iter().all(|k| room.key(k).is_none()));
        room.done(Do::Dye(3));
        room.done(Do::Style(Some(1)));
        assert_eq!(room.decor, was);
        // Another card takes the place of this one.
        assert_eq!((room.done(Do::Settings), room.tab), (Some(Do::Settings), None));
    }
    #[test]
    fn the_ground_of_the_room_has_no_holes() {
        for style in [None].into_iter().chain((0..Slot::Tree.styles().len()).map(Some)) {
            let mut d = Decor::default();
            d.put(Slot::Tree, style);
            let g = ground(&d);
            assert!(g.windows(2).all(|g| g[0].1 == g[1].0) && g.iter().all(|g| g.0 < g.1) && (g[0].0, g[g.len() - 1].1) == (-172.0, 172.0));
            assert_eq!((tree(&d).0.is_some(), tree(&d).1.is_some()), (style.is_some(), style == Some(0)), "{style:?}");
        }
    }
    /// A room that stands, with its decorations as they come.
    fn standing() -> Room {
        let studio = Studio::new().unwrap();
        let mut room = Room::new(&studio, w!("Static"), &sample(), &Config::default()).unwrap();
        (room.grown, room.decor, room.tab) = (1.0, Decor::default(), Some(Tab::Decor));
        let mut scenery = Scenery::new(false).unwrap();
        scenery.make(&room.decor, false, &[decor::Off::None; decor::SLOTS], (decor::W, decor::H)).unwrap();
        room.scenery = Some(scenery);
        room
    }
    #[test]
    fn one_can_point_at_everything() {
        let mut room = standing();
        let wall = room.wall.layer.hwnd.0 as isize;
        let at = |x: f32, v: f32| (x - LEFT, TOP - v);
        for (x, v, s) in [
            (30.0, 90.0, Slot::Wall),
            (-150.0, -10.0, Slot::Floor),
            (-60.0, 150.0, Slot::Curtain),
            (-20.0, 0.0, Slot::Rug),
            (-150.0, 60.0, Slot::Closet),
            (152.0, 40.0, Slot::Tree),
            (-132.0, 163.0, Slot::Picture),
            (50.0, 125.0, Slot::Shelf),
            (64.0, 28.0, Slot::Corner),
        ] {
            room.wall.mouse = at(x, v);
            // It does not call the cat.
            assert_eq!((room.press(wall), room.slot), (None, Some(s)));
            assert_eq!(room.tab, Some(Tab::Decor));
        }
        // The window belongs to nobody. What is put away can still be found.
        room.wall.mouse = at(-50.0, 135.0);
        assert_eq!((room.press(wall), room.slot), (None, Some(Slot::Corner)));
        room.slot = None;
        for s in Slot::ALL.into_iter().filter(|s| s.can_go()) {
            room.decor.put(s, None);
            room.wall.mouse = (s.bay().x + 4.0, s.bay().y + 4.0);
            assert_eq!((room.press(wall), room.slot), (None, Some(s)));
            assert!(s.bay().x >= 12.0 && s.bay().right() <= WIDE - 12.0 && s.bay().y >= 0.0 && s.bay().bottom() <= HIGH);
        }
    }
    #[test]
    fn styles_and_colours_can_be_chosen() {
        let mut room = standing();
        Slot::ALL.iter().for_each(|s| (0..s.styles().len()).for_each(|i| room.yours.take(*s, i)));
        let apart = |spots: &[(Box2, Do, &str)], high: f32| {
            for (i, a) in spots.iter().enumerate() {
                assert!(a.0.x >= 0.0 && a.0.right() <= DECOR.0 && a.0.y >= 0.0 && a.0.bottom() <= high);
                assert!(spots[..i].iter().all(|b| a.0.x >= b.0.right() - 0.01 || b.0.x >= a.0.right() - 0.01 || a.0.y >= b.0.bottom() || b.0.y >= a.0.bottom()));
            }
        };
        // First all there is, and from there with the keys to the first one.
        let _ = room.card(Tab::Decor, true, false);
        assert_eq!(room.card.spots.iter().map(|s| s.1).collect::<Vec<_>>(), Slot::ALL.map(Do::Part));
        apart(&room.card.spots, DECOR.1);
        room.key(VK_RIGHT);
        for s in Slot::ALL {
            assert_eq!(room.slot, Some(s));
            let n = choices(s).len();
            assert_eq!(n, s.styles().len() + s.can_go() as usize);
            // Down through all of them, and round again.
            for i in 1..=n {
                assert_eq!(room.key(VK_DOWN), None);
                assert_eq!(room.decor.style(s), choices(s)[i % n]);
            }
            room.done(Do::Dye(4));
            assert_eq!(room.decor.dye(s), DYES[4].0);
            assert!(room.fresh);
            // Everything on the card lies on it, and nothing over anything else.
            let _ = room.card(Tab::Decor, true, false);
            let spots = &room.card.spots;
            assert_eq!(spots.len(), 3 + n + DYES.len() + 2);
            apart(spots, tall(s).1);
            room.key(VK_RIGHT);
        }
        assert_eq!((room.key(VK_LEFT), room.slot), (None, Some(Slot::Bed)));
    }
    /// What is not yours has a price, and leads to the shop. With the keys one passes it.
    #[test]
    fn what_is_not_yours_is_in_the_shop() {
        let mut room = standing();
        room.care = true;
        room.slot = Some(Slot::Corner);
        let _ = room.card(Tab::Decor, true, false);
        let spots: Vec<Do> = room.card.spots.iter().map(|s| s.1).collect();
        assert!(spots.contains(&Do::Style(Some(1))) && spots.contains(&Do::Offer(Slot::Corner, 4)) && !spots.contains(&Do::Style(Some(4))));
        for _ in 0..12 {
            room.key(VK_DOWN);
            assert!(room.decor.style(Slot::Corner).is_none_or(|i| room.yours.has(Slot::Corner, i)));
        }
        room.yours.take(Slot::Corner, 4);
        let _ = room.card(Tab::Decor, true, false);
        assert!(room.card.spots.iter().any(|s| s.1 == Do::Style(Some(4))));
        // Whoever has no coins is offered nothing.
        room.care = false;
        let _ = room.card(Tab::Decor, true, false);
        assert!(!room.card.spots.iter().any(|s| matches!(s.1, Do::Offer(..))));
    }
    #[test]
    fn a_card_is_above_the_room_and_on_the_screen() {
        for w in [sample(), World { islands: vec![], floor: 1020.0, ..sample() }, World { islands: vec![], floor: 60.0, ..sample() }] {
            for right in [true, false] {
                let studio = Studio::new().unwrap();
                let room = Room::new(&studio, w!("Static"), &w, &Config { right, ..Config::default() }).unwrap();
                let (a, k) = (room.area(), room.place.k);
                for size in [DECOR, tall(Slot::Wall), tall(Slot::Tree), (608.0, 260.0)] {
                    let (x, y) = room.above(size);
                    assert!(x >= w.left && x + size.0 * k <= w.right && y >= w.top && y + size.1 * k <= w.bottom, "{x} {y}");
                    assert!(y + size.1 * k <= a.1 || y >= a.3, "over the room: {y} {a:?}");
                    // The settings are so high that they have to go beside it, and not over the buttons.
                    let (at, all) = (faces::beside(&w, room.whole(), (336.0, 640.0)), room.whole());
                    let x = at.0 + faces::RIM * k;
                    assert!(x + 336.0 * k <= all.0 || x >= all.2, "over the buttons: {x} {all:?}");
                }
            }
        }
    }
}
