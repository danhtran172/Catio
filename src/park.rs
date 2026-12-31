//! The park: one for everybody, on a bar like the one you have. You can only look on here; the cats have each other.
pub mod json;
mod line;
mod play;
pub mod wire;

use crate::breed::{of, Who, BREEDS};
use crate::cat::{self, Look};
use crate::decor::{fit, Sample, Slot};
use crate::diary::tall;
use crate::faces::{self, Area, RIM};
use crate::goods::{self, Good};
use crate::guests::{self, Guest, Kind};
use crate::layer::Layer;
use crate::life::Dice;
use crate::paw;
use crate::pen::{bx, hull, ink, Align, Box2, Ink, Pen, Studio};
use crate::pose::{round, Act, Pose};
use crate::skits::Gait;
use crate::room::{Colours, DARK, FONT, ICONS, LIGHT, YARN};
use crate::sheet;
use crate::solid::Picture;
use crate::sys;
use crate::toys::{self, Play, Toy};
use crate::words::said;
use crate::world::{sample, World};
pub use line::{Mine, Pass};
use line::{Line, News, Trouble, PLACES};
use play::{Being, Place, Show, Visitor, LONG};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    /// Your cat goes there.
    Enter,
    /// And comes home.
    Home,
    Close,
}

/// The park can be seen. As long as it cannot, no card shows the way to it, and `--park` does nothing.
pub const OPEN: bool = false;
/// How large the cats are here.
const SIZE: f32 = 0.5;
const EDGE: f32 = 12.0;
const HEAD: f32 = 50.0;
const SKY: f32 = 164.0;
const BAR: f32 = 48.0;
const WIDE: f32 = LONG * SIZE + 2.0 * EDGE;
const HIGH: f32 = HEAD + SKY + BAR + EDGE;
const VIEW: Box2 = bx(RIM + EDGE, RIM + HEAD, LONG * SIZE, SKY + BAR);
/// The top of the bar.
const GROUND: f32 = RIM + HEAD + SKY;
const CLOSE: Box2 = bx(RIM + WIDE - 42.0, RIM + 10.0, 30.0, 30.0);
const DOOR: Box2 = bx(CLOSE.x - 140.0, RIM + 9.0, 130.0, 32.0);
const GROWS: f32 = 0.13;
/// Pictures a second.
pub const PACE: f32 = 25.0;

/// Things that stand there, their colour, and how much larger than in the playroom.
const THINGS: [(Slot, usize, u32, f32); 4] = [(Slot::Tree, 0, 0xe8b04a, play::TREE), (Slot::Corner, 0, 0xe9785c, play::PLANT), (Slot::Corner, 1, 0xd9ae78, play::CARTON), (Slot::Corner, 2, 0x5fb0a4, play::POUF)];
const PIECE: f32 = 0.93;
/// So much of the box, from above, is behind whoever sits in it.
const INSIDE: f32 = 0.46;

/// A cat as it is drawn: it flows from one pose into the next.
struct Body {
    shape: Pose,
    face: f32,
    /// As it was painted last, how long ago, and where.
    drawn: Option<(Pose, f32, f32)>,
    age: f32,
    last: RefCell<Option<(Picture, (f32, f32, f32))>>,
    stale: Cell<bool>,
}
/// Pictures a second that are enough for this. Ten cats at once are a lot to paint, and most of them only sit there.
fn pace(b: &Being, puff: f32) -> f32 {
    match b.act {
        // Standing fur takes much longer to paint.
        _ if puff > 0.02 => 8.0,
        Act::Walk | Act::Sneak | Act::Trot => 16.0,
        _ if b.walks || b.t < 0.4 => PACE,
        Act::Sleep | Act::Upside => 6.0,
        Act::Loaf | Act::Side | Act::Sprawl | Act::Sphinx | Act::Chin => 8.0,
        Act::Sit | Act::Stand | Act::Peek | Act::Proud | Act::Sulk | Act::Grumpy | Act::Polite | Act::Blink | Act::LookUp | Act::Listen | Act::Tilt => 8.0,
        Act::Run | Act::Skid | Act::Flip | Act::Pounce | Act::Startle | Act::Roll | Act::Swipe => PACE,
        Act::Box | Act::Dance | Act::Happy | Act::Kick => 18.0,
        _ => 12.0,
    }
}
/// What it does, on the legs that it has.
fn form(b: &Being, who: Who, young: f32) -> Pose {
    let (p, fur) = (Pose::default().aged(young), of(who));
    // Everybody there counts the strides of a cat.
    let long = Gait::ALL.into_iter().find(|g| g.act() == b.act).map_or(1.0, |g| g.speed().1 / fur.speed(g).1);
    fur.pose(b.act, b.t, b.stride * long / p.small() / tall(young)).aged(young)
}
impl Body {
    fn new(b: &Being, who: Who, young: f32) -> Body {
        Body { shape: form(b, who, young), face: b.way, drawn: None, age: 0.0, last: RefCell::default(), stale: Cell::new(true) }
    }
    fn step(&mut self, b: &Being, who: Who, young: f32, dt: f32, id: u64, now: f64) {
        let k = |speed: f32| 1.0 - (-dt * speed).exp();
        let to = form(b, who, young);
        self.shape.spin = to.spin - round(self.shape.spin, to.spin);
        self.shape.roll = to.roll - round(self.shape.roll, to.roll);
        self.shape.flip = to.flip - round(self.shape.flip, to.flip);
        self.shape = self.shape.toward(&to, k(if b.walks { 14.0 + 900.0 * b.t * b.t } else { b.act.haste() }));
        self.face += (b.way - self.face) * k(9.0);
        self.age += dt;
        let (shape, blinks) = blinks(self.shape, id, now);
        let turns = (b.way - self.face).abs() > 0.03;
        if self.drawn.is_none() || blinks || turns || self.age > 0.9 / pace(b, shape.puff) {
            (self.drawn, self.age) = (Some((shape, self.face, (now % 3600.0) as f32)), 0.0);
            self.stale.set(true);
        }
    }
}
/// Whoever is on the way out of the park.
struct Gone {
    cat: Visitor,
    x: f32,
    up: f32,
    t: f32,
}
type Dots = (usize, usize, Vec<u8>);

/// All that can be seen of the park.
#[derive(Default)]
struct Stage {
    show: Show,
    /// The clock of the park, which never jumps when one knows better what time it is.
    now: f64,
    cats: Vec<Visitor>,
    all: Vec<(Visitor, Being)>,
    gone: Vec<Gone>,
    bodies: HashMap<u64, Body>,
    pieces: Option<(u32, bool, Vec<Dots>)>,
    /// What does not move, painted once.
    still: RefCell<Option<(Still, ID2D1Bitmap)>>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Still {
    k: u32,
    dark: bool,
    night: bool,
    minute: (u16, u16, u16, u16),
}
impl Stage {
    fn step(&mut self, news: &News, dt: f32) {
        let ahead = news.now - (self.now + dt as f64);
        self.now += dt as f64 + if ahead.abs() > 3.0 { ahead } else { ahead * (dt as f64 * 0.8).min(1.0) };
        let now = self.now;
        if news.live {
            for c in std::mem::replace(&mut self.cats, news.cats.clone()) {
                if !self.cats.iter().any(|n| n.id == c.id) {
                    if let Some((_, b)) = self.all.iter().find(|a| a.0.id == c.id) {
                        self.gone.push(Gone { x: b.x, up: b.up, t: 0.0, cat: c });
                    }
                }
            }
        }
        self.gone.retain(|g| !self.cats.iter().any(|c| c.id == g.cat.id));
        self.show.see(&self.cats, now);
        self.all = self.cats.iter().map(|c| (c.clone(), self.show.being(c, now))).collect();
        self.gone.iter_mut().for_each(|g| g.t += dt);
        self.gone.retain(|g| play::off(g.x, g.up, g.t).is_some());
        self.all.extend(self.gone.iter().filter_map(|g| Some((g.cat.clone(), play::off(g.x, g.up, g.t)?))));
        for (c, b) in &self.all {
            self.bodies.entry(c.id).or_insert_with(|| Body::new(b, c.who, c.young)).step(b, c.who, c.young, dt, c.id, now);
        }
        let all = &self.all;
        self.bodies.retain(|id, _| all.iter().any(|a| a.0.id == *id));
    }
    /// The things in the right size, darker by night.
    fn furnish(&mut self, k: f32, night: bool) {
        if self.pieces.as_ref().is_some_and(|p| (p.0, p.1) == (k.to_bits(), night)) {
            return;
        }
        let one = |(slot, style, dye, _): &(Slot, usize, u32, f32)| -> Option<Dots> {
            let (w, h, dots) = Sample::new(*slot, *style, (9999, 9999)).ok()?.dyed(*dye);
            let to = |n: usize| ((n as f32 / crate::decor::FINE * PIECE * k).round() as usize).max(1);
            let mut dots = fit(&dots, (w, h), (to(w), to(h)));
            if night {
                dots.chunks_mut(4).for_each(|c| (0..3).for_each(|i| c[i] = (c[i] as f32 * [0.80, 0.66, 0.62][i]) as u8));
            }
            Some((to(w), to(h), dots))
        };
        self.pieces = Some((k.to_bits(), night, THINGS.iter().map(|t| one(t).unwrap_or_default()).collect()));
    }
}

/// What the card says besides the cats.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    vi: bool,
    dark: bool,
    night: bool,
    live: bool,
    mine: Mine,
    me: u64,
    trouble: Option<Trouble>,
    n: usize,
    over: Option<Pick>,
    minute: (u16, u16, u16, u16),
}
impl View {
    /// The button does something.
    fn can(&self) -> bool {
        match self.mine {
            Mine::Inside => true,
            Mine::Asks => false,
            Mine::Home => self.live && self.n < PLACES.len(),
        }
    }
    fn says(&self) -> &'static str {
        let t = |en: &'static str, vi: &'static str| if self.vi { vi } else { en };
        match (self.trouble, self.mine) {
            (Some(Trouble::Silence), _) => t("Nobody answers from the park. Trying again", "Chưa nối được tới công viên, đang thử lại"),
            (Some(Trouble::Refused), _) => t("The park is closed right now", "Công viên đang đóng cửa"),
            _ if !self.live => t("On the way to the park", "Đang tới công viên"),
            (_, Mine::Inside) => t("Here you only look on. They play with each other", "Ở đây chỉ ngắm thôi, các bé tự chơi với nhau"),
            _ if self.n >= PLACES.len() || self.trouble == Some(Trouble::Full) => t("The park is full. Wait until somebody goes home", "Công viên kín chỗ rồi, đợi có bé về đã"),
            (_, Mine::Asks) => "",
            _ => t("Everybody here will see its name and what it looks like", "Vào chơi thì mọi người thấy tên và hình dáng của mèo"),
        }
    }
}

pub struct Park {
    layer: Layer,
    line: Line,
    stage: Stage,
    by: Area,
    at: (f32, f32),
    k: f32,
    mouse: (f32, f32),
    open: bool,
    age: f32,
    view: Option<View>,
    before: isize,
    /// Seconds since the last picture.
    since: f32,
}
impl Park {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Park> {
        let layer = Layer::new(studio, class, w!("Catio park"))?;
        Ok(Park { layer, line: Line::new(), stage: Stage::default(), by: (0.0, 0.0, 0.0, 0.0), at: (0.0, 0.0), k: 1.0, mouse: (-9.0, -9.0), open: false, age: 0.0, view: None, before: 0, since: 0.0 })
    }
    /// Where your cat is.
    pub fn at(&self) -> Mine {
        self.line.mine()
    }
    pub fn enter(&mut self, p: Pass) {
        self.line.enter(p);
    }
    /// Your cat is called home. `waits`: until the others know.
    pub fn call_home(&mut self, waits: bool) {
        self.line.leave(waits);
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.layer.hwnd.0 as isize
    }
    #[cfg(test)]
    pub fn window(&self) -> windows::Win32::Foundation::HWND {
        self.layer.hwnd
    }
    /// Where one clicks for that, in the window.
    #[cfg(test)]
    pub fn middle(&self, p: Pick) -> (i32, i32) {
        let r = if p == Pick::Close { CLOSE } else { DOOR };
        let cut = sys::area(self.layer.hwnd.0 as isize).0 - self.at.0;
        (((r.x + r.w / 2.0) * self.k - cut) as i32, ((r.y + r.h / 2.0) * self.k) as i32)
    }
    /// How many are there, and whether one of them is yours.
    #[cfg(test)]
    pub fn sees(&self) -> (usize, bool) {
        let n = self.line.news();
        (n.cats.len(), n.cats.iter().any(|c| c.id == n.me))
    }
    /// Everyone is gone all of a sudden, if this is only the stand-in for the server.
    #[cfg(test)]
    pub fn forget() {
        wire::ask("GET", &format!("{}/forget", std::env::var("CATIO_PARK").unwrap()), "", "").ok();
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn listens(&self) -> bool {
        self.open && self.mine(sys::front())
    }
    pub fn raise(&self) {
        if self.open {
            self.layer.raise();
        }
    }
    fn settle(&mut self, w: &World) {
        // It is as wide as a bar, and a small screen has less room.
        self.k = w.k.min((w.right - w.left) / (WIDE + 20.0));
        self.at = faces::beside(&World { k: self.k, ..w.clone() }, self.by, (WIDE, HIGH));
    }
    pub fn open(&mut self, w: &World, by: Area) {
        (self.by, self.mouse, self.open, self.age, self.view) = (by, (-9.0, -9.0), true, 0.0, None);
        self.settle(w);
        self.before = sys::front();
        self.line.look(true);
    }
    pub fn close(&mut self) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        let had = self.mine(sys::front());
        self.line.look(false);
        self.layer.hide();
        self.stage = Stage::default();
        if had {
            sys::to_front(self.before);
        }
    }
    fn over(&self) -> Option<Pick> {
        let v = self.view?;
        let (x, y) = self.mouse;
        match () {
            _ if CLOSE.has(x, y) => Some(Pick::Close),
            _ if DOOR.has(x, y) && v.can() => Some(if v.mine == Mine::Inside { Pick::Home } else { Pick::Enter }),
            _ => None,
        }
    }
    /// True over something to click.
    pub fn mouse(&mut self, x: i32, y: i32) -> bool {
        // The window begins only where the screen does.
        let cut = (sys::area(self.layer.hwnd.0 as isize).0 - self.at.0).clamp(0.0, RIM * self.k);
        self.mouse = ((x as f32 + cut) / self.k, y as f32 / self.k);
        self.over().is_some()
    }
    pub fn leave(&mut self) {
        self.mouse = (-9.0, -9.0);
    }
    pub fn press(&self) -> Option<Pick> {
        self.over()
    }
    pub fn key(&self, key: VIRTUAL_KEY) -> Option<Pick> {
        (key == VK_ESCAPE).then_some(Pick::Close)
    }
    pub fn frame(&mut self, dt: f32, w: &World, vi: bool) {
        if !self.open {
            return;
        }
        if w.covered {
            return self.layer.hide();
        }
        let first = self.age == 0.0;
        self.since += dt;
        // Something else may want more pictures.
        if !first && self.since < 0.9 / PACE {
            return;
        }
        let dt = std::mem::take(&mut self.since).min(0.25);
        self.age += dt.max(0.001);
        let (k, at) = (self.k, self.at);
        self.settle(w);
        if (k, at) != (self.k, self.at) {
            self.stage.pieces = None;
        }
        let news = self.line.news();
        self.stage.step(&news, dt);
        let night = sys::night();
        self.stage.furnish(self.k, night);
        let mut view = View { vi, dark: sys::dark(), night, live: news.live, mine: news.mine, me: news.me, trouble: news.trouble, n: news.cats.len(), over: None, minute: minute() };
        self.view = Some(view);
        view.over = self.over();
        let part = (self.age / GROWS).min(1.0);
        self.layer.solid = part;
        let k = self.k;
        let up = ((1.0 - part) * 8.0 * k).round();
        let size = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
        let stage = &self.stage;
        let _ = self.layer.show(self.at.0 as i32, (self.at.1 + up) as i32, size(WIDE), size(HIGH), |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, stage, &view)));
        if first {
            self.layer.raise();
            sys::to_front(self.layer.hwnd.0 as isize);
        }
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let k = 1.25;
        let (w, h) = (((WIDE + 2.0 * RIM) * k) as u32, ((HIGH + 2.0 * RIM) * k) as u32);
        let names = ["Mướp", "Bông", "Mun", "", "Luna", "Tofu", "Kem", "Đốm", "Xám", "Bánh Bao Chiên"];
        let who = [(0, 0), (5, 0), (0, 1), (0, 2), (1, 0), (2, 1), (10, 0), (0, 4), (2, 0), (6, 0)];
        let cats: Vec<Visitor> = (0..10)
            .map(|i| {
                let mut wear = crate::dress::BARE;
                wear.wear(i % 3, (i % 4 == 0).then_some(i % 3 * 3));
                let of = |n: usize| ((i * n) % 7) as f32 / 3.0 - 1.0;
                let nature = crate::mind::Nature { lazy: of(2), playful: of(3), fond: of(4), nosy: of(5) };
                Visitor { id: play::mix(i as u64, 5), since: 0.0, seen: 0.0, name: names[i].into(), who: who[i], shape: [2.0, 3.0, 1.0, 4.0][i % 4], mop: 0.0, wear, nature, young: if i % 5 == 3 { 0.9 } else { 0.0 } }
            })
            .collect();
        let day = View { vi: true, dark: false, night: false, live: true, mine: Mine::Inside, me: cats[0].id, trouble: None, n: 10, over: None, minute: (14, 5, 29, 12) };
        let night = View { dark: true, night: true, mine: Mine::Home, over: Some(Pick::Enter), n: 10, ..day };
        for (name, view, n, now) in [
            ("day", day, 10, 2824.0),
            ("day-2", day, 10, 2847.0),
            ("day-3", day, 10, 2855.0),
            ("day-4", day, 10, 2879.0),
            ("travel", day, 10, 2888.0),
            ("night", night, 7, 2935.0),
            ("night-2", View { n: 3, ..night }, 3, 2964.0),
            ("empty", View { n: 0, mine: Mine::Home, vi: false, ..day }, 0, 2935.0),
            ("away", View { n: 0, live: false, mine: Mine::Home, trouble: Some(Trouble::Silence), ..day }, 0, 2935.0),
        ] {
            let mut s = Stage { now: now - 2.0, ..Stage::default() };
            for i in 0..60 {
                s.step(&News { cats: cats[..n].to_vec(), live: true, now: now - 2.0 + i as f64 / 30.0, ..News::default() }, 1.0 / 30.0);
            }
            s.furnish(k, view.night);
            sheet::png(&format!("{dir}/park-{name}.png"), w, h, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, &s, &view)))?;
        }
        Ok(())
    }
}
fn minute() -> (u16, u16, u16, u16) {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (t.wHour, t.wMinute, t.wDay, t.wMonth)
}

/// Where that is on the card.
fn place(x: f32, up: f32) -> (f32, f32) {
    (VIEW.x + x * SIZE, GROUND - up * SIZE)
}
fn paint(pen: &Pen, s: &Stage, v: &View) {
    let c: &Colours = if v.dark { &DARK } else { &LIGHT };
    let k = pen.place().0;
    let key = Still { k: k.to_bits(), dark: v.dark, night: v.night, minute: v.minute };
    if s.still.borrow().as_ref().is_none_or(|o| o.0 != key) {
        *s.still.borrow_mut() = once(pen, k, |pen| still(pen, s, v, c)).map(|b| (key, b));
    }
    if let Some((_, b)) = s.still.borrow().as_ref() {
        let r = bx(0.0, 0.0, WIDE + 2.0 * RIM, HIGH + 2.0 * RIM);
        pen.piece(b, bx(0.0, 0.0, (r.w * k).ceil(), (r.h * k).ceil()), bx(0.0, 0.0, (r.w * k).ceil() / k, (r.h * k).ceil() / k), 1.0);
    }
    head(pen, v, c);
    pen.within(VIEW, |pen| cats(pen, s, v));
}
/// Paint this into a picture of its own.
fn once(pen: &Pen, k: f32, f: impl FnOnce(&Pen)) -> Option<ID2D1Bitmap> {
    unsafe {
        let size = D2D_SIZE_F { width: ((WIDE + 2.0 * RIM) * k).ceil(), height: ((HIGH + 2.0 * RIM) * k).ceil() };
        let rt = pen.rt.CreateCompatibleRenderTarget(Some(&size), None, None, D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE).ok()?;
        rt.BeginDraw();
        rt.Clear(Some(&D2D1_COLOR_F::default()));
        f(&Pen::new(pen.studio, &rt, k));
        rt.EndDraw(None, None).ok()?;
        rt.GetBitmap().ok()
    }
}

/// The card, the park and the bar, without anybody in it.
fn still(pen: &Pen, s: &Stage, v: &View, c: &Colours) {
    let card = bx(RIM, RIM, WIDE, HIGH);
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(card.x - by, card.y - by + 3.0, card.w + by * 2.0, card.h + by * 2.0 - 1.0), 20.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(card, 20.0, ink(c.card));
    pen.round_edge(bx(card.x + 0.5, card.y + 0.5, card.w - 1.0, card.h - 1.0), 19.5, 1.0, ink(c.line));
    pen.within(VIEW, |pen| {
        let (top, low, far, near) = if v.night { (0x1b2547, 0x41507f, 0x26365c, 0x1f3f46) } else { (0x9fd4f2, 0xe6f5f2, 0xb5dcc0, 0x86c48e) };
        pen.shade(bx(VIEW.x, VIEW.y, VIEW.w, SKY + 2.0), 0.0, ink(top), ink(low));
        if v.night {
            for i in 0..46u64 {
                let of = |n: u64| (play::mix(i, n) % 1000) as f32 / 1000.0;
                let r = 0.5 + of(3) * 0.7;
                pen.oval(VIEW.x + of(1) * VIEW.w, VIEW.y + of(2) * SKY * 0.6, r, r, Ink(0xffffff, 0.35 + of(4) * 0.5));
            }
            pen.haze(VIEW.right() - 210.0, VIEW.y + 40.0, 54.0, 54.0, Ink(0xfff3c9, 0.28));
            pen.oval(VIEW.right() - 210.0, VIEW.y + 40.0, 15.0, 15.0, ink(0xfff3cf));
            pen.oval(VIEW.right() - 204.0, VIEW.y + 36.0, 12.5, 12.5, ink(0x24305a));
        } else {
            pen.haze(VIEW.right() - 210.0, VIEW.y + 34.0, 66.0, 66.0, Ink(0xfff2b0, 0.75));
            pen.oval(VIEW.right() - 210.0, VIEW.y + 34.0, 17.0, 17.0, ink(0xffe27a));
            for (x, y, r) in [(170.0, 38.0, 1.0), (520.0, 24.0, 0.8), (760.0, 48.0, 1.15), (1060.0, 62.0, 0.7)] {
                for (dx, dy, q) in [(-17.0, 3.0, 9.0), (0.0, -2.0, 13.0), (16.0, 3.0, 9.5), (0.0, 6.0, 11.0)] {
                    pen.oval(VIEW.x + x + dx * r, VIEW.y + y + dy * r, q * r * 1.35, q * r * 0.8, Ink(0xffffff, 0.75));
                }
            }
        }
        // Trees far away, and bushes in front of them.
        for i in 0..24u64 {
            let of = |n: u64| (play::mix(i, n + 40) % 1000) as f32 / 1000.0;
            let (x, r) = (VIEW.x + (i as f32 + of(1) * 0.8) * 50.0, 20.0 + of(2) * 16.0);
            let y = GROUND - 34.0 - of(3) * 20.0;
            pen.round_box(bx(x - 2.0, y, 4.0, GROUND - y), 1.0, ink(far));
            pen.fill(&hull(&[(x, y - r * 0.4, r * 0.62), (x - r * 0.35, y, r * 0.6), (x + r * 0.35, y, r * 0.6)], 30), ink(far));
        }
        for i in 0..30u64 {
            let of = |n: u64| (play::mix(i, n + 80) % 1000) as f32 / 1000.0;
            pen.oval(VIEW.x + (i as f32 + of(1) * 0.6) * 40.0, GROUND + 4.0, 34.0 + of(2) * 14.0, 15.0 + of(3) * 12.0, ink(near));
        }
        // A fence.
        let wood = if v.night { 0x6d7396 } else { 0xfffaf0 };
        for y in [22.0, 12.0] {
            pen.round_box(bx(VIEW.x, GROUND - y, VIEW.w, 2.6), 0.0, Ink(wood, 0.8));
        }
        for i in 0..64 {
            let x = VIEW.x + 6.0 + i as f32 * 18.0;
            pen.fill(&[(x, GROUND), (x, GROUND - 25.0), (x + 2.6, GROUND - 28.5), (x + 5.2, GROUND - 25.0), (x + 5.2, GROUND)], Ink(wood, 0.92));
        }
        bar(pen, v);
        flowers(pen, v);
    });
    for (i, p) in s.pieces.iter().flat_map(|p| p.2.iter().enumerate()) {
        piece(pen, i, p, 0.0);
    }
    goods::paint(pen, Good::Water, place(play::WATER, 0.0).0, GROUND + 3.0, 0.72, 1.0);
}
/// One of the `THINGS`, but nothing of it above this part of its height.
fn piece(pen: &Pen, i: usize, p: &Dots, from: f32) {
    let (k, ox, oy) = pen.place();
    let (w, h, dots) = p;
    if dots.is_empty() {
        return;
    }
    let (x, y) = place(THINGS[i].3, 0.0);
    let cut = (*h as f32 * from) as usize;
    pen.dots((ox + x * k - *w as f32 / 2.0).round() as i32, (oy + (y + 5.0) * k).round() as i32 - (*h - cut) as i32, *w, *h - cut, &dots[cut * w * 4..]);
}
fn flowers(pen: &Pen, v: &View) {
    let dim = |c: u32| if v.night { [16, 8, 0].iter().fold(0, |a, s| a | (((c >> s & 255) as f32 * if *s == 0 { 0.82 } else { 0.62 }) as u32) << s) } else { c };
    for i in 0..9u64 {
        let of = |n: u64| (play::mix(i, n + 7) % 1000) as f32 / 1000.0;
        let x = VIEW.x + play::FLOWERS * SIZE - 6.0 + i as f32 * 8.6 + of(1) * 4.0;
        let (high, lean) = (13.0 + of(2) * 15.0, (of(3) - 0.5) * 6.0);
        let (tx, ty) = (x + lean, GROUND - high);
        pen.line(&[(x, GROUND + 2.0), (x + lean * 0.3, GROUND - high * 0.5), (tx, ty)], 1.5, ink(dim(0x4f9a55)));
        pen.oval(x + lean * 0.3 + 2.6, GROUND - high * 0.42, 2.8, 1.3, ink(dim(0x5fae62)));
        let petal = dim([0xf6839b, 0xffd35c, 0xffffff, 0xb48be8][i as usize % 4]);
        for a in 0..5 {
            let (sin, cos) = (a as f32 * 1.2566 + of(4)).sin_cos();
            pen.oval(tx + cos * 2.7, ty + sin * 2.7, 2.1, 2.1, ink(petal));
        }
        pen.oval(tx, ty, 1.7, 1.7, ink(dim(0xf0a030)));
    }
}
/// A bar like everybody has one, with a little grass on it.
fn bar(pen: &Pen, v: &View) {
    let (back, line, text) = if v.dark { (0x202226, 0x3a3d42, 0xffffff) } else { (0xeff3f8, 0xd3dae2, 0x1b1b1b) };
    let grass = if v.night { [0x3f7a58, 0x33664c] } else { [0x6fbf62, 0x58a653] };
    for i in 0..230u64 {
        let of = |n: u64| (play::mix(i, n + 300) % 1000) as f32 / 1000.0;
        let x = VIEW.x + i as f32 * 5.0 + of(1) * 4.0;
        let h = 2.5 + of(2) * 4.5;
        pen.fill(&[(x - 1.5, GROUND + 1.0), (x + (of(3) - 0.5) * 4.0, GROUND - h), (x + 1.5, GROUND + 1.0)], ink(grass[i as usize % 2]));
    }
    let r = bx(VIEW.x, GROUND, VIEW.w, BAR);
    pen.round_box(r, 0.0, ink(back));
    pen.round_box(bx(r.x, r.y, r.w, 3.0), 0.0, ink(grass[1]));
    pen.round_box(bx(r.x, r.y + 3.0, r.w, 1.0), 0.0, ink(line));
    let mid = r.y + 28.0;
    let apps: [(&str, u32); 8] = [("\u{E721}", 0x7a828c), ("\u{E774}", 0x2f8fd8), ("\u{E8B7}", 0xe9ae35), ("\u{E715}", 0x3f7fd0), ("\u{E8D6}", 0xd8557f), ("\u{E722}", 0x8a66cf), ("\u{E7FC}", 0x3f9f72), ("\u{E719}", 0x5a6f86)];
    let begin = r.x + r.w / 2.0 - (apps.len() as f32 + 1.0) * 17.0;
    paw::mark(pen, begin + 13.0, mid, 19.0, ink(YARN));
    for (i, (icon, colour)) in apps.iter().enumerate() {
        let x = begin + 34.0 * (i as f32 + 1.0);
        pen.round_box(bx(x + 2.0, mid - 11.0, 22.0, 22.0), 6.0, ink(*colour));
        pen.text(icon, bx(x + 2.0, mid - 11.0, 22.0, 22.0), ICONS, 12.5, 400, Align::Center, ink(0xffffff));
        if i % 3 == 1 {
            pen.round_box(bx(x + 9.0, r.bottom() - 4.5, 8.0, 2.4), 1.2, ink(YARN));
        }
    }
    let (h, min, day, month) = v.minute;
    let right = r.right() - 16.0;
    pen.text(&format!("{h:02}:{min:02}"), bx(right - 70.0, mid - 11.0, 70.0, 15.0), FONT, 11.0, 400, Align::Right, ink(text));
    let date = if v.vi { format!("{day:02}/{month:02}") } else { format!("{month}/{day}") };
    pen.text(&date, bx(right - 70.0, mid + 2.0, 70.0, 15.0), FONT, 11.0, 400, Align::Right, ink(text));
    for (i, icon) in ["\u{E701}", "\u{E767}", "\u{E83F}"].iter().enumerate() {
        pen.text(icon, bx(right - 118.0 + i as f32 * 21.0, mid - 9.0, 18.0, 18.0), ICONS, 12.5, 400, Align::Center, ink(text));
    }
}

fn head(pen: &Pen, v: &View, c: &Colours) {
    let t = |en: &'static str, vi: &'static str| if v.vi { vi } else { en };
    let title = t("The park", "Công viên");
    let x = RIM + EDGE + 6.0;
    let wide = pen.wide(title, FONT, 17.0, 650);
    pen.text(title, bx(x, RIM + 9.0, wide + 8.0, 32.0), FONT, 17.0, 650, Align::Left, ink(c.text));
    let mut x = x + wide + 12.0;
    if v.live {
        let count = format!("{}/{} {}", v.n, PLACES.len(), t("cats", "mèo"));
        let w = pen.wide(&count, FONT, 12.0, 650) + 18.0;
        pen.round_box(bx(x, RIM + 14.0, w, 23.0), 11.5, ink(c.track));
        pen.text(&count, bx(x, RIM + 14.0, w, 22.0), FONT, 12.0, 650, Align::Center, ink(c.text));
        x += w + 12.0;
    }
    pen.text(v.says(), bx(x, RIM + 9.0, DOOR.x - x - 12.0, 32.0), FONT, 12.5, 400, Align::Left, ink(c.dim));
    let (can, on) = (v.can(), matches!(v.over, Some(Pick::Enter | Pick::Home)));
    let name = match v.mine {
        Mine::Home => t("Let my cat in", "Cho mèo vào"),
        Mine::Asks => t("Going in", "Đang vào"),
        Mine::Inside => t("Call it home", "Đón mèo về"),
    };
    let (back, text) = match (can, on) {
        (false, _) => (c.track, c.dim),
        (_, true) => (0xffcb55, 0x33261c),
        _ => (YARN, 0x33261c),
    };
    pen.round_box(DOOR, DOOR.h / 2.0, ink(back));
    pen.text(name, bx(DOOR.x, DOOR.y - 1.0, DOOR.w, DOOR.h), FONT, 13.0, 650, Align::Center, ink(text));
    let on = v.over == Some(Pick::Close);
    if on {
        pen.round_box(CLOSE, 15.0, ink(c.track));
    }
    pen.text("\u{E711}", CLOSE, ICONS, 11.5, 400, Align::Center, ink(if on { c.text } else { c.dim }));
}

/// The pose with blinking eyes, and whether they do. No two blink at the same time.
fn blinks(mut p: Pose, id: u64, now: f64) -> (Pose, bool) {
    let every = 3.1 + (id % 17) as f64 * 0.16;
    let t = ((now + (id % 1000) as f64) % every) as f32 / 0.17;
    if t < 1.0 && p.eye > 0.3 {
        let shut = (t / 0.3).min((1.0 - t) / 0.45).clamp(0.0, 1.0);
        p.eye *= 1.0 - shut;
        p.glad += (0.15 - p.glad) * shut;
    }
    // One more picture, with the eyes open again.
    (p, t < 1.4)
}
fn cats(pen: &Pen, s: &Stage, v: &View) {
    let t = (s.now % 3600.0) as f32;
    // From the back to the front: behind the bar, on the things, and then whoever is on the bar.
    let mut all: Vec<&(Visitor, Being)> = s.all.iter().collect();
    let depth = |b: &Being| match b.place {
        _ if b.walks => 3,
        Place::Edge(_) => 0,
        Place::Carton => 1,
        _ if b.up > 4.0 => 2,
        _ => 3,
    };
    all.sort_by_key(|(v, b)| (depth(b), v.id));
    let looks: Vec<(Look, (f32, f32))> = all
        .iter()
        .map(|(cat, b)| {
            let body = s.bodies.get(&cat.id);
            let (shape, face, t) = body.and_then(|b| b.drawn).unwrap_or_else(|| (form(b, cat.who, cat.young), b.way, t));
            let up = if b.place == Place::Carton && !b.walks { 0.0 } else { 0.7 };
            let look = Look {
                breed: of(cat.who),
                pose: shape,
                t,
                face,
                spin: 0.0,
                shadow: up * (1.0 - b.up / 60.0).clamp(0.35, 1.0),
                behind: b.act == Act::Peek,
                shape: cat.shape,
                mop: cat.mop,
                wear: cat.wear,
                keep: false,
            };
            (look, place(b.x, b.up))
        })
        .collect();
    renew(pen, s, &all, &looks);
    let mut boxed = false;
    let front = |pen: &Pen| {
        if let Some(p) = s.pieces.as_ref().and_then(|p| p.2.get(2)) {
            piece(pen, 2, p, INSIDE);
        }
    };
    for ((cat, b), (look, (x, y))) in all.iter().zip(&looks) {
        if !boxed && depth(b) > 1 {
            // Whoever sits in the box is behind its front.
            boxed = true;
            front(pen);
        }
        if v.night || v.dark && b.act == Act::Peek {
            pen.haze(*x, y - 22.0, 34.0, 30.0, Ink(0xd8c4ae, 0.22));
        }
        pen.at(*x, *y, SIZE * tall(cat.young), |pen| {
            let last = s.bodies.get(&cat.id).map(|b| b.last.borrow());
            match last.as_ref().and_then(|l| l.as_ref()) {
                Some((k, (_, x, y))) => {
                    let to = pen.place();
                    cat::paint_again(pen, look, k, ((to.1.floor() - x.floor()) as i32, (to.2.floor() - y.floor()) as i32));
                }
                None => cat::paint(pen, look),
            }
        });
    }
    if !boxed {
        front(pen);
    }
    // The yarn, and the butterfly over the flowers.
    let roll = s.show.yarn(s.now);
    let (x, y) = place(play::YARN + 2.0 + roll, Toy::Yarn.radius());
    pen.at(x, y, SIZE, |pen| toys::paint(pen, Toy::Yarn, &Play { t, roll: roll / Toy::Yarn.radius(), turn: 0.0, face: 1.0, shadow: 1.0 }));
    let kind = if v.night { Kind::Firefly } else { Kind::Butterfly };
    let mut g = Guest::new(kind, 0.0, &sample(), 1.0, &mut Dice::new(3));
    g.way = if (t * 0.83).cos() > 0.0 { 1.0 } else { -1.0 };
    g.stride = t * 7.0;
    let (x, y) = place(play::FLOWERS + 34.0 + (t * 0.83).sin() * 52.0 + (t * 2.1).sin() * 14.0, 96.0 + (t * 1.27).sin() * 26.0 + (t * 3.7).sin() * 7.0);
    pen.at(x, y, SIZE, |pen| guests::paint(pen, &g, 1.0, t));

    names(pen, v, &all);
    // What floats above them has to be readable, however small they are.
    for ((cat, b), (look, (x, y))) in all.iter().zip(&looks) {
        let (hx, hy) = cat::crown(look);
        let size = SIZE * tall(cat.young);
        let more = 0.92 / size;
        pen.at(*x, *y, size, |pen| {
            if let Some(bit) = b.bit {
                let age = ((t + (cat.id % 100) as f32 * 0.1) * 0.55).fract();
                cat::bit(pen, bit, (hx + if bit == cat::Bit::Dust { -38.0 * look.face } else { 12.0 + age * 8.0 }, if bit == cat::Bit::Dust { -4.0 } else { hy + 4.0 - age * 26.0 }), 21.0, age);
            }
            if let Some((w, age)) = b.say.filter(|s| s.1 < 1.7) {
                let grown = (age * 9.0).min(1.0).min((1.7 - age) * 9.0);
                pen.at(hx + 4.0, cat::above(look).1 - 2.0, more, |pen| cat::bubble(pen, (0.0, 0.0), said(w, look.breed.hare()), v.vi, grown, t));
            }
        });
    }
}
/// New pictures of those that need one, several at the same time.
fn renew(pen: &Pen, s: &Stage, all: &[&(Visitor, Being)], looks: &[(Look, (f32, f32))]) {
    let (k, ox, oy) = pen.place();
    let mut due = vec![];
    for ((cat, _), (look, (x, y))) in all.iter().zip(looks) {
        let Some(body) = s.bodies.get(&cat.id) else { continue };
        let to = (k * SIZE * tall(cat.young), ox + x * k, oy + y * k);
        if body.stale.take() || body.last.borrow().as_ref().is_none_or(|l| l.1 .0 != to.0) {
            due.push((body, look, to));
        }
    }
    let work: Vec<_> = due.iter().map(|d| (d.1, d.2)).collect();
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 4).min(work.len());
    let one = |(look, to): &(&Look, (f32, f32, f32))| cat::picture(look, to.0, (to.1, to.2));
    let made: Vec<Picture> = if hands < 2 {
        work.iter().map(one).collect()
    } else {
        std::thread::scope(|t| {
            let (work, one) = (&work, &one);
            let all: Vec<_> = (0..hands).map(|h| t.spawn(move || work.iter().skip(h).step_by(hands).map(one).collect::<Vec<_>>())).collect();
            let mut all: Vec<_> = all.into_iter().map(|a| a.join().unwrap_or_default().into_iter()).collect();
            (0..work.len()).filter_map(|i| all[i % hands].next()).collect()
        })
    };
    if made.len() == due.len() {
        due.iter().zip(made).for_each(|((body, _, to), k)| *body.last.borrow_mut() = Some((k, *to)));
    }
}
/// Who is who, on the bar below them. Those that stand close together make room for each other.
fn names(pen: &Pen, v: &View, all: &[&(Visitor, Being)]) {
    let mut row: Vec<(f32, f32, String, bool)> = all
        .iter()
        .map(|(cat, b)| {
            let breed = &BREEDS[cat.who.0];
            let own = cat.id == v.me && v.mine == Mine::Inside;
            let name = if cat.name.is_empty() { if v.vi { breed.vi } else { breed.en }.to_string() } else { cat.name.clone() };
            let w = pen.wide(&name, FONT, 10.5, if own { 700 } else { 500 }) + 10.0;
            (place(b.x, 0.0).0, w, name, own)
        })
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0));
    for _ in 0..4 {
        for i in 1..row.len() {
            let over = (row[i - 1].1 + row[i].1) / 2.0 + 2.0 - (row[i].0 - row[i - 1].0);
            if over > 0.0 {
                row[i - 1].0 -= over / 2.0;
                row[i].0 += over / 2.0;
            }
        }
    }
    // Whatever is left over goes away from the nearer end, and never past it.
    let mut end = VIEW.x + 3.0;
    for n in &mut row {
        n.0 = n.0.max(end + n.1 / 2.0);
        end = n.0 + n.1 / 2.0 + 2.0;
    }
    let mut end = VIEW.right() - 3.0;
    for n in row.iter_mut().rev() {
        n.0 = n.0.min(end - n.1 / 2.0);
        end = n.0 - n.1 / 2.0 - 2.0;
    }
    let (back, text) = if v.dark { (0x202226, 0xe9e6e0) } else { (0xeff3f8, 0x33343a) };
    for (x, w, name, own) in &row {
        let r = bx(x - w / 2.0, GROUND + 3.5, *w, 13.5);
        pen.round_box(r, 6.7, if *own { ink(YARN) } else { Ink(back, 0.86) });
        pen.text(name, bx(r.x - 10.0, r.y - 1.2, r.w + 20.0, 15.0), FONT, 10.5, if *own { 700 } else { 500 }, Align::Center, ink(if *own { 0x33261c } else { text }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long one picture takes, and which part of it. Nothing is shown.
    #[test]
    #[ignore = "it only measures"]
    fn how_long_it_takes() {
        let studio = Studio::new().unwrap();
        let mut layer = Layer::new(&studio, w!("Static"), w!("t")).unwrap();
        let k = 1.0;
        let who = [(0, 0), (5, 0), (0, 1), (0, 2), (1, 0), (2, 1), (10, 0), (0, 4), (2, 0), (6, 0)];
        let nature = crate::mind::Nature::default();
        let cats: Vec<Visitor> = (0..10).map(|i| Visitor { id: play::mix(i as u64, 5), since: 0.0, seen: 0.0, name: "Miu".into(), who: who[i], shape: 2.0, mop: 0.0, wear: crate::dress::BARE, nature, young: 0.0 }).collect();
        let v = View { vi: true, dark: false, night: false, live: true, mine: Mine::Home, me: 0, trouble: None, n: 10, over: None, minute: (1, 2, 3, 4) };
        let mut s = Stage { now: 2800.0, ..Stage::default() };
        s.furnish(k, false);
        let (mut spent, mut most) = ([0.0f32; 5], 0.0f32);
        const N: usize = 700;
        for i in 0..N {
            s.step(&News { cats: cats.clone(), live: true, now: 2800.0 + i as f64 / PACE as f64, ..News::default() }, 1.0 / PACE);
            let t = std::time::Instant::now();
            let mut at = [0.0; 5];
            layer
                .show(-9000, -9000, ((WIDE + 2.0 * RIM) * k) as i32, ((HIGH + 2.0 * RIM) * k) as i32, |pen| {
                    at[0] = t.elapsed().as_secs_f32();
                    let c = &LIGHT;
                    let flush = || unsafe { pen.rt.Flush(None, None).unwrap() };
                    let key = Still { k: 1, dark: false, night: false, minute: v.minute };
                    if s.still.borrow().is_none() {
                        *s.still.borrow_mut() = once(pen, k, |pen| still(pen, &s, &v, c)).map(|b| (key, b));
                    }
                    let r = bx(0.0, 0.0, (WIDE + 2.0 * RIM).ceil(), (HIGH + 2.0 * RIM).ceil());
                    pen.piece(&s.still.borrow().as_ref().unwrap().1, r, r, 1.0);
                    flush();
                    at[1] = t.elapsed().as_secs_f32();
                    head(pen, &v, c);
                    flush();
                    at[2] = t.elapsed().as_secs_f32();
                    pen.within(VIEW, |pen| self::cats(pen, &s, &v));
                    flush();
                    at[3] = t.elapsed().as_secs_f32();
                })
                .unwrap();
            at[4] = t.elapsed().as_secs_f32();
            (1..5).for_each(|j| spent[j] += (at[j] - at[j - 1]) * 1000.0 / N as f32);
            spent[0] += at[0] * 1000.0 / N as f32;
            most = most.max(at[4] * 1000.0);
        }
        println!("begin {:.2}, still {:.2}, head {:.2}, cats {:.2}, window {:.2} ms, {:.1} at most", spent[0], spent[1], spent[2], spent[3], spent[4], most);
    }
}
