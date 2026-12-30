//! It shows you around: an arrow at what comes next, and a word about it. First how to feed the cat, once it is old enough how to cook, and then
//! quickly everything else on its card. The arrow never catches a click, and whoever does something else meanwhile finds it waiting.
use crate::card::Pick;
use crate::faces::Area;
use crate::layer::Layer;
use crate::pen::{bx, hull, ink, Align, Box2, Ink, Pen, Studio};
use crate::room::{Colours, DARK, FONT, LIGHT, YARN};
use crate::sheet;
use crate::sys;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    Feed,
    Cook,
    Tour,
}
/// What the arrow is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The paw, where all of it begins.
    Paw(Lesson),
    Fridge,
    Food,
    Stove,
    Dish,
    /// The one button of the game, which waits for you the first time.
    Game,
    /// One of `STOPS`.
    Stop(usize),
}
/// The way round the card: what belongs together, and what it is good for. The rest speaks for itself.
type Stop = (&'static [Pick], (&'static str, &'static str));
pub const STOPS: [Stop; 4] = [
    (&[Pick::Toys, Pick::Guest, Pick::Comb], ("Play with it and care for it", "Chơi và chăm mèo ở đây")),
    (&[Pick::Dress, Pick::Room], ("Its clothes and its room", "Thay đồ và mở phòng của mèo")),
    (&[Pick::Purse], ("Spend its coins here", "Dùng xu mua sắm ở đây")),
    (&[Pick::Info], ("All about your cat. A right click on it shows this, too", "Xem thông tin mèo ở đây, hoặc bấm chuột phải vào mèo")),
];

/// At so many starts it tries, and then it leaves you alone.
const TRIES: u32 = 3;

/// What you have been shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lessons {
    fed: bool,
    cooked: bool,
    toured: bool,
    /// How far round the card.
    stop: usize,
    /// How often the program has started with something still to show.
    starts: u32,
}
/// Which side of the card is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    None,
    Care,
    Fridge,
    Stove,
    /// A game that has not begun yet, because it waits for you.
    Game,
    Other,
}
/// What there is to see right now.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    /// You look after the cat.
    pub care: bool,
    /// It is old enough for what one can cook.
    pub grown: bool,
    /// There is something in the fridge for it.
    pub food: bool,
    /// And something that can be cooked.
    pub dish: bool,
    pub side: Side,
    /// Something is in your hand: a bowl, or the comb.
    pub hand: bool,
}
impl Lessons {
    /// All of it, and nobody asks.
    #[cfg(test)]
    pub fn over() -> Lessons {
        Lessons { fed: true, cooked: true, toured: true, ..Lessons::default() }
    }
    fn left(&self, care: bool, grown: bool) -> bool {
        care && (!self.fed || grown && !self.cooked) || !self.toured
    }
    /// The program starts. True if there is something to write down.
    pub fn begin(&mut self, care: bool, grown: bool) -> bool {
        if !self.left(care, grown) {
            return false;
        }
        self.starts += 1;
        if self.starts > TRIES {
            self.skip(grown);
        }
        true
    }
    /// Enough of it. What the cat is still too young for comes when it is old enough.
    pub fn skip(&mut self, grown: bool) {
        (self.fed, self.toured, self.starts) = (true, true, 0);
        self.cooked |= grown;
    }
    pub fn served(&mut self) -> bool {
        self.starts = 0;
        !std::mem::replace(&mut self.fed, true)
    }
    pub fn cooks(&mut self) -> bool {
        self.starts = 0;
        !std::mem::replace(&mut self.cooked, true)
    }
    /// The stove is there from now on, and whoever has a new cat may have forgotten how it goes.
    pub fn unlocks(&mut self) {
        (self.cooked, self.starts) = (false, 0);
    }
    /// The next game is the one to learn it with.
    pub fn teaches(&self) -> bool {
        !self.cooked
    }
    /// On to what comes after this one.
    pub fn next(&mut self, stop: usize) {
        self.stop = stop + 1;
        if self.stop >= STOPS.len() {
            (self.toured, self.stop, self.starts) = (true, 0, 0);
        }
    }
    fn lesson(&self, s: &Sight) -> Option<Lesson> {
        match () {
            _ if s.care && !self.fed && s.food => Some(Lesson::Feed),
            _ if s.care && s.grown && !self.cooked => Some(Lesson::Cook),
            _ if !self.toured && (self.fed || !s.care) => Some(Lesson::Tour),
            _ => None,
        }
    }
    /// Where the arrow goes. Nowhere while you are busy with something else.
    pub fn step(&self, s: &Sight) -> Option<Step> {
        if s.side == Side::Game {
            // Whatever else there would be to show: this one waits.
            return self.teaches().then_some(Step::Game);
        }
        let l = self.lesson(s).filter(|_| !s.hand)?;
        match (l, s.side) {
            (_, Side::None) => Some(Step::Paw(l)),
            (Lesson::Feed, Side::Care) => Some(Step::Fridge),
            (Lesson::Feed, Side::Fridge) => Some(Step::Food),
            (Lesson::Cook, Side::Care) => Some(Step::Stove),
            (Lesson::Cook, Side::Stove) if s.dish => Some(Step::Dish),
            (Lesson::Tour, Side::Care) => Some(Step::Stop(self.stop)),
            _ => None,
        }
    }

    pub fn write(&self) -> String {
        let yes = |b| if b { "yes" } else { "no" };
        format!("fed = {}\ncooked = {}\ntoured = {}\nstop = {}\nstarts = {}\n", yes(self.fed), yes(self.cooked), yes(self.toured), self.stop, self.starts)
    }
    pub fn parse(text: &str) -> Lessons {
        let mut l = Lessons::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            match k {
                "fed" => l.fed = v == "yes",
                "cooked" => l.cooked = v == "yes",
                "toured" => l.toured = v == "yes",
                "stop" => l.stop = v.parse().ok().filter(|n| *n < STOPS.len()).unwrap_or(0),
                "starts" => l.starts = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        l
    }
}

/// What it says there. One short line is enough.
fn words(s: Step, vi: bool) -> &'static str {
    let (en, viet) = match s {
        Step::Paw(Lesson::Feed) => ("Click the paw to feed your cat", "Bấm dấu chân để cho mèo ăn"),
        Step::Paw(Lesson::Cook) => ("Old enough: the stove is unlocked. Learn how to cook", "Mèo đủ tuổi, mở khóa nấu ăn rồi. Học nấu nhé"),
        Step::Paw(Lesson::Tour) => ("There is more to see", "Xem thêm vài thứ nữa nhé"),
        Step::Fridge => ("Open the fridge", "Mở tủ lạnh"),
        Step::Food => ("Choose something", "Chọn một món"),
        Step::Stove => ("Go to the stove", "Vào Nấu ăn"),
        Step::Dish => ("Choose what to cook", "Chọn món muốn nấu"),
        Step::Game => ("Click here to begin, and then again at the right moment", "Bấm nút này để bắt đầu, rồi bấm tiếp đúng lúc"),
        Step::Stop(i) => STOPS[i].1,
    };
    if vi { viet } else { en }
}

/// The arrow with the air around it, and how high it hops.
const ARROW: f32 = 34.0;
const HOP: f32 = 6.0;
/// Around what it is at.
const RING: f32 = 9.0;
/// The bubble, and the shadow around it. Its buttons are always at the same place, so that one can click on.
const WIDE: f32 = 250.0;
const RIM: f32 = 12.0;
const PAD: f32 = 16.0;
const FOOT: f32 = 38.0;
/// Seconds until it comes, to come, and to hop. Then it stands still.
const WAITS: f32 = 0.3;
const GROWS: f32 = 0.16;
const HOPS: f32 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Next,
    Skip,
}
/// What is to be shown, and where: `at` is what the arrow points at, and `card` what the bubble has to keep clear of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Show {
    pub step: Step,
    pub at: Area,
    pub card: Option<Area>,
    /// The how-manieth of how many.
    pub of: Option<(usize, usize)>,
}
impl Show {
    fn last(&self) -> bool {
        self.of.is_some_and(|o| o.0 == o.1)
    }
    /// Everything to click on the bubble, which is so high.
    fn buttons(&self, high: f32) -> Vec<(Box2, Button)> {
        let y = high - FOOT;
        let next = self.of.map(|_| (bx(WIDE - 88.0, y + 4.0, 74.0, 27.0), Button::Next));
        // At the end there is nothing left to skip.
        let skip = (!self.last()).then(|| (bx(if self.of.is_some() { WIDE - 162.0 } else { WIDE - 80.0 }, y + 4.0, 66.0, 27.0), Button::Skip));
        next.into_iter().chain(skip).collect()
    }
}
fn high(studio: &Studio, s: &Show, vi: bool) -> f32 {
    let line = studio.measure(words(s.step, vi), FONT, 13.5, 600, WIDE - 2.0 * PAD).1;
    12.0 + line + FOOT + 2.0
}
/// The left and upper side of the bubble in pixels, and whether the arrow comes from above.
fn place(w: &World, s: &Show, high: f32) -> (f32, f32, bool) {
    let (k, edge) = (w.k, RIM * w.k);
    let (wide, high) = (WIDE * k, high * k);
    let keep = |x: f32| x.min(w.right - edge - wide).max(w.left + edge);
    let far = (ARROW + HOP + 2.0) * k;
    let Some(c) = s.card else {
        let x = keep((s.at.0 + s.at.2 - wide) / 2.0);
        let y = s.at.1 - far - high;
        return if y >= w.top + edge { (x, y, true) } else { (x, s.at.3 + far, false) };
    };
    // Above the card, with room for the arrow at its upper edge, or else beside it.
    let y = c.1 - (ARROW - 6.0) * k - high;
    if y >= w.top + edge {
        return (keep((c.0 + c.2 - wide) / 2.0), y, true);
    }
    let gap = 14.0 * k;
    let x = if c.2 + gap + wide <= w.right - edge { c.2 + gap } else { c.0 - gap - wide };
    (keep(x), c.1.max(w.top + edge), true)
}

type Bubble = (Show, bool, bool, Option<Button>, f32, (i32, i32));
type Mark = (Area, bool, i32, f32);
pub struct Guide {
    pub lessons: Lessons,
    studio: Rc<Studio>,
    mark: Layer,
    bubble: Layer,
    now: Option<Show>,
    /// Since when it is at this one, and how long it still waits before it shows itself.
    age: f32,
    wait: f32,
    up: f32,
    mouse: (f32, f32),
    high: f32,
    said: Option<Bubble>,
    drawn: Option<Mark>,
}
impl Guide {
    /// `bubble` is a class for windows with buttons on them.
    pub fn new(studio: &Rc<Studio>, class: PCWSTR, bubble: PCWSTR, lessons: Lessons) -> Result<Guide> {
        let mut mark = Layer::new(studio, class, w!("Catio arrow"))?;
        mark.let_through(true);
        Ok(Guide {
            lessons,
            studio: studio.clone(),
            mark,
            bubble: Layer::new(studio, bubble, w!("Catio guide"))?,
            now: None,
            age: 0.0,
            wait: WAITS,
            up: 0.0,
            mouse: (-9.0, -9.0),
            high: 0.0,
            said: None,
            drawn: None,
        })
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.bubble.hwnd.0 as isize
    }
    /// Something is shown right now.
    pub fn shows(&self) -> Option<Step> {
        self.now.map(|s| s.step).filter(|_| self.up > 0.0)
    }
    pub fn at_paw(&self) -> bool {
        matches!(self.shows(), Some(Step::Paw(_)))
    }
    /// It hops, so pictures have to come quickly.
    pub fn moving(&self) -> bool {
        self.now.is_some() && (self.up < 1.0 || self.age < HOPS)
    }
    /// Where its bubble is on the desktop.
    pub fn covers(&self) -> Option<Area> {
        self.said.as_ref().map(|_| sys::area(self.bubble.hwnd.0 as isize))
    }
    #[cfg(test)]
    pub fn windows(&self) -> [windows::Win32::Foundation::HWND; 2] {
        [self.mark.hwnd, self.bubble.hwnd]
    }
    /// The middle of this button, in the window.
    #[cfg(test)]
    pub fn middle(&self, b: Button, k: f32) -> Option<(i32, i32)> {
        let r = self.now?.buttons(self.high).into_iter().find(|s| s.1 == b)?.0;
        Some((((RIM + r.x + r.w / 2.0) * k) as i32, ((RIM + r.y + r.h / 2.0) * k) as i32))
    }
    /// The arrow in front of everything, but the bubble before it.
    pub fn raise(&self) {
        if self.up > 0.0 {
            self.mark.raise();
            self.bubble.raise();
        }
    }
    pub fn hide(&mut self) {
        (self.now, self.said, self.drawn, self.up, self.wait) = (None, None, None, 0.0, WAITS);
        self.mark.hide();
        self.bubble.hide();
        self.leave();
    }
    fn over(&self) -> Option<Button> {
        let s = self.now?;
        s.buttons(self.high).into_iter().find(|b| b.0.has(self.mouse.0, self.mouse.1)).map(|b| b.1)
    }
    /// True over something to click.
    pub fn mouse(&mut self, x: i32, y: i32, k: f32) -> bool {
        self.mouse = (x as f32 / k - RIM, y as f32 / k - RIM);
        self.over().is_some()
    }
    pub fn leave(&mut self) {
        self.mouse = (-9.0, -9.0);
    }
    /// A click on the bubble. True if there is something to write down.
    pub fn press(&mut self, grown: bool) -> bool {
        match (self.over(), self.now.map(|s| s.step)) {
            (Some(Button::Skip), _) => self.lessons.skip(grown),
            (Some(Button::Next), Some(Step::Stop(i))) => self.lessons.next(i),
            _ => return false,
        }
        true
    }
    /// You have clicked this on the card. If that is where the arrow was, you know it now.
    pub fn tried(&mut self, p: Pick) -> bool {
        match self.shows() {
            Some(Step::Stop(i)) if STOPS[i].0.contains(&p) => self.lessons.next(i),
            _ => return false,
        }
        true
    }
    pub fn frame(&mut self, dt: f32, show: Option<Show>, w: &World, vi: bool) {
        let Some(s) = show else {
            if self.now.is_some() {
                self.hide();
            }
            self.wait = WAITS;
            return;
        };
        if self.now.map(|n| n.step) != Some(s.step) {
            self.age = 0.0;
        }
        self.now = Some(s);
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        let first = self.up <= 0.0;
        self.up = (self.up + dt / GROWS).min(1.0);
        self.age += dt;
        self.high = high(&self.studio, &s, vi);
        let (k, dark) = (w.k, sys::dark());
        let (x, y, above) = place(w, &s, self.high);

        // It drops in, hops for a while, and then stands still.
        let fades = ((HOPS - self.age) / 0.5).clamp(0.0, 1.0);
        let hop = HOP * (self.age * 4.4).sin().abs() * fades + 10.0 * (1.0 - self.age / 0.18).max(0.0);
        let mark = (s.at, above, (hop * k * 2.0).round() as i32, self.up);
        if self.drawn != Some(mark) {
            let (wide, tall) = ((s.at.2 - s.at.0) / k, (s.at.3 - s.at.1) / k);
            // The arrow needs its own room when what it points at is narrow.
            let side = RING.max(20.0 - wide / 2.0);
            let air = ARROW + 2.0 * HOP + 6.0;
            let (top, foot) = if above { (air, RING) } else { (RING, air) };
            self.mark.solid = self.up;
            let px = |u: f32| (u * k).ceil() as i32 + 1;
            let done = self.mark.show((s.at.0 - side * k).round() as i32, (s.at.1 - top * k).round() as i32, px(wide + 2.0 * side), px(tall + top + foot), |pen| {
                pen.at(side * k, top * k, k, |pen| point(pen, wide, tall, above, mark.2 as f32 / 2.0 / k));
            });
            self.drawn = done.is_ok().then_some(mark);
        }
        let rise = (1.0 - self.up) * 6.0 * k;
        let bubble = (s, vi, dark, self.over(), self.up, ((x - RIM * k).round() as i32, (y - RIM * k + rise).round() as i32));
        if self.said != Some(bubble) {
            let high = self.high;
            self.bubble.solid = self.up;
            let px = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
            let done = self.bubble.show(bubble.5 .0, bubble.5 .1, px(WIDE), px(high), |pen| pen.at(RIM * k, RIM * k, k, |pen| say(pen, &s, high, vi, dark, bubble.3)));
            self.said = done.is_ok().then_some(bubble);
        }
        if first {
            self.raise();
        }
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let studio = Studio::new()?;
        let paws = [Lesson::Feed, Lesson::Cook, Lesson::Tour].map(Step::Paw);
        let all: Vec<Step> = paws.into_iter().chain([Step::Fridge, Step::Food, Step::Stove, Step::Dish, Step::Game]).chain((0..STOPS.len()).map(Step::Stop)).collect();
        for (dark, vi, back) in [(false, true, 0x5f8f86), (true, false, 0x24313a)] {
            sheet::png(&format!("{dir}/guide-{}.png", if dark { "dark" } else { "light" }), 900, 900, 2.0, Some(back), |pen| {
                for (i, step) in all.iter().enumerate() {
                    let of = if let Step::Stop(n) = step { Some((n + 1, STOPS.len())) } else { None };
                    let s = Show { step: *step, at: (0.0, 0.0, 0.0, 0.0), card: None, of };
                    let (x, y, high) = (16.0 + (i % 3) as f32 * 294.0, 14.0 + (i / 3) as f32 * 178.0, high(&studio, &s, vi));
                    pen.at(x, y, 1.0, |pen| say(pen, &s, high, vi, dark, [None, Some(Button::Skip), Some(Button::Next)][i % 3]));
                    pen.at(x + WIDE / 2.0 - 18.0, y + 138.0, 1.0, |pen| point(pen, 36.0, 26.0, true, 0.0));
                }
            })?;
        }
        Ok(())
    }
}

/// The arrow at a thing of this size, whose left upper corner is at 0, 0. It is `off` so far from it.
fn point(pen: &Pen, wide: f32, high: f32, above: bool, off: f32) {
    let r = bx(-3.0, -3.0, wide + 6.0, high + 6.0);
    pen.round_edge(bx(r.x - 1.6, r.y - 1.6, r.w + 3.2, r.h + 3.2), 13.6, 1.4, Ink(0x000000, 0.16));
    pen.round_edge(r, 12.0, 2.6, ink(YARN));
    let (x, tip, way) = if above { (wide / 2.0, -5.0 - off, -1.0) } else { (wide / 2.0, high + 5.0 + off, 1.0) };
    let shape = |more: f32, dy: f32, c: Ink| {
        let y = |u: f32| tip + way * u + dy;
        pen.fill(&hull(&[(x, y(3.0), 2.4 + more), (x - 8.6, y(13.4), 2.4 + more), (x + 8.6, y(13.4), 2.4 + more)], 60), c);
        pen.fill(&hull(&[(x, y(12.0), 4.2 + more), (x, y(25.0), 4.2 + more)], 40), c);
    };
    shape(3.4, 1.6, Ink(0x000000, 0.2));
    shape(2.2, 0.0, ink(0xffffff));
    shape(0.0, 0.0, ink(YARN));
}
/// The bubble, with its left upper corner at 0, 0.
fn say(pen: &Pen, s: &Show, high: f32, vi: bool, dark: bool, over: Option<Button>) {
    let c: &Colours = if dark { &DARK } else { &LIGHT };
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(-by, 3.0 - by, WIDE + by * 2.0, high + by * 2.0 - 1.0), 14.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(bx(0.0, 0.0, WIDE, high), 14.0, ink(c.card));
    pen.round_edge(bx(0.5, 0.5, WIDE - 1.0, high - 1.0), 13.5, 1.0, ink(c.line));
    let (line, inner) = (words(s.step, vi), WIDE - 2.0 * PAD);
    let tall = pen.studio.measure(line, FONT, 13.5, 600, inner).1;
    pen.text(line, bx(PAD, 12.0, inner, tall), FONT, 13.5, 600, Align::Left, ink(c.text));
    if let Some((n, all)) = s.of {
        pen.text(&format!("{n}/{all}"), bx(PAD, high - FOOT + 4.0, 40.0, 27.0), FONT, 12.0, 400, Align::Left, ink(c.dim));
    }
    let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
    for (r, b) in s.buttons(high) {
        let on = over == Some(b);
        let (name, weight, colour) = match b {
            Button::Next => (if s.last() { t("Done", "Xong") } else { t("Next", "Tiếp") }, 650, 0x33261c),
            Button::Skip => (t("Skip", "Bỏ qua"), 400, if on { c.text } else { c.dim }),
        };
        if b == Button::Next {
            pen.round_box(r, 13.5, ink(if on { 0xf7c95a } else { YARN }));
        } else if on {
            pen.round_box(r, 13.5, ink(c.track));
        }
        pen.text(name, bx(r.x, r.y, r.w, r.h - 1.0), FONT, 12.5, weight, Align::Center, ink(colour));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    const HERE: Sight = Sight { care: true, grown: false, food: true, dish: true, side: Side::None, hand: false };

    #[test]
    fn it_leads_from_the_paw_to_the_food() {
        let mut l = Lessons::default();
        let at = |l: &Lessons, side, hand| l.step(&Sight { side, hand, ..HERE });
        assert_eq!(at(&l, Side::None, false), Some(Step::Paw(Lesson::Feed)));
        assert_eq!(at(&l, Side::Care, false), Some(Step::Fridge));
        assert_eq!(at(&l, Side::Fridge, false), Some(Step::Food));
        // Something else is on, or in the hand: it waits. What to do with a bowl in it needs no arrow.
        assert_eq!((at(&l, Side::Other, false), at(&l, Side::Stove, false), at(&l, Side::None, true)), (None, None, None));
        assert!(l.served() && !l.served());
        assert_eq!(at(&l, Side::None, false), Some(Step::Paw(Lesson::Tour)));
    }
    /// A kitten only drinks milk. Months later its stove is worth an arrow, once.
    #[test]
    fn cooking_waits_until_it_is_old_enough() {
        let mut l = Lessons::default();
        l.served();
        (0..STOPS.len()).for_each(|i| l.next(i));
        assert_eq!(l.step(&HERE), None);
        // Nothing is left for now, so nobody counts how often it starts.
        assert!((0..9).all(|_| !l.begin(true, false)));
        let old = Sight { grown: true, ..HERE };
        assert_eq!(l.step(&old), Some(Step::Paw(Lesson::Cook)));
        assert_eq!(l.step(&Sight { side: Side::Care, ..old }), Some(Step::Stove));
        assert_eq!(l.step(&Sight { side: Side::Stove, ..old }), Some(Step::Dish));
        assert_eq!(l.step(&Sight { side: Side::Stove, dish: false, ..old }), None);
        // The first game waits until you begin.
        assert_eq!(l.step(&Sight { side: Side::Game, ..old }), Some(Step::Game));
        assert!(l.teaches() && l.cooks() && !l.cooks() && !l.teaches());
        assert_eq!(l.step(&old), None);
        // The next kitten that gets old enough: once more.
        l.unlocks();
        assert_eq!(l.step(&old), Some(Step::Paw(Lesson::Cook)));
        // Whoever has skipped all of it with a kitten still hears about this.
        let mut l = Lessons::default();
        l.skip(false);
        assert_eq!((l.step(&HERE), l.step(&old)), (None, Some(Step::Paw(Lesson::Cook))));
        l.skip(true);
        assert_eq!(l.step(&old), None);
        // A grown cat with an empty fridge: first there has to be something in it.
        assert_eq!(Lessons::default().step(&Sight { food: false, ..old }), Some(Step::Paw(Lesson::Cook)));
    }
    #[test]
    fn it_goes_round_the_card_and_then_never_again() {
        let mut l = Lessons::default();
        l.served();
        for i in 0..STOPS.len() {
            assert_eq!(l.step(&Sight { side: Side::Care, ..HERE }), Some(Step::Stop(i)));
            l.next(i);
        }
        assert_eq!(l.step(&Sight { side: Side::Care, ..HERE }), None);
        // Who does not look after the cat has nothing to feed it with, but all the rest.
        assert_eq!(Lessons::default().step(&Sight { care: false, side: Side::Care, ..HERE }), Some(Step::Stop(0)));
    }
    #[test]
    fn after_three_starts_it_leaves_you_alone() {
        let mut l = Lessons::default();
        for _ in 0..TRIES {
            assert!(l.begin(true, false) && l.step(&HERE).is_some());
        }
        assert!(l.begin(true, false) && l.step(&HERE).is_none() && !l.begin(true, false));
        // For cooking it counts from the beginning.
        assert!((0..TRIES).all(|_| l.begin(true, true) && l.step(&Sight { grown: true, ..HERE }).is_some()));
        assert!(l.begin(true, true) && l.step(&Sight { grown: true, ..HERE }).is_none());
    }
    #[test]
    fn what_is_written_is_read() {
        let l = Lessons { fed: true, cooked: false, toured: false, stop: 2, starts: 2 };
        assert_eq!(Lessons::parse(&l.write()), l);
        assert_eq!(Lessons::parse("stop = 99\nfed = maybe\n???"), Lessons::default());
        assert_eq!(Lessons::parse(&Lessons::over().write()), Lessons::over());
    }
    #[test]
    fn the_bubble_hides_nothing_and_its_buttons_stay_where_they_are() {
        let (w, studio) = (sample(), Studio::new().unwrap());
        let k = w.k;
        for vi in [true, false] {
            let mut last = None;
            for n in 0..STOPS.len() {
                let card = (20.0, 540.0, 20.0 + 420.0 * k, 540.0 + 318.0 * k);
                let s = Show { step: Step::Stop(n), at: (60.0 + n as f32 * 60.0, 560.0, 130.0 + n as f32 * 60.0, 640.0), card: Some(card), of: Some((n + 1, STOPS.len())) };
                let high = high(&studio, &s, vi);
                let (x, y, above) = place(&w, &s, high);
                assert!(above && y >= w.top && y + high * k < card.1 && x >= w.left, "{n} {x} {y}");
                let next = s.buttons(high).into_iter().find(|b| b.1 == Button::Next).unwrap().0;
                let at = (x + next.x * k, y + next.y * k);
                assert!(last.is_none_or(|l: (f32, f32)| (l.0 - at.0).abs() < 1.0 && (l.1 - at.1).abs() < 1.0), "{n}: {last:?} {at:?}");
                last = Some(at);
                assert!(s.buttons(high).iter().all(|b| b.0.x >= 0.0 && b.0.right() <= WIDE && b.0.bottom() <= high));
                assert_eq!(s.buttons(high).len(), if s.last() { 1 } else { 2 });
            }
        }
        // At the paw it is above it, and where there is no room it comes from below.
        let paw = |at| Show { step: Step::Paw(Lesson::Feed), at, card: None, of: None };
        let (x, y, above) = place(&w, &paw((8.0, 1030.0, 53.0, 1075.0)), 90.0);
        assert!(above && x >= w.left && y + 90.0 * k < 1030.0);
        assert!(!place(&w, &paw((8.0, 4.0, 53.0, 49.0)), 90.0).2);
    }
    #[test]
    fn everything_on_the_way_round_is_on_the_card_once() {
        let all: Vec<Pick> = STOPS.iter().flat_map(|s| s.0.iter().copied()).collect();
        assert!(all.iter().enumerate().all(|(i, p)| !all[..i].contains(p)));
        assert!(all.iter().all(|p| crate::card::Card::has(*p)));
        // Feeding and cooking have an arrow of their own.
        assert!(!all.contains(&Pick::Fridge) && !all.contains(&Pick::Stove));
    }
}
