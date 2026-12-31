//! All that the cat can do, on a card with tabs: point at one to see it, click it, and the cat on the bar does it. The card opens above the
//! playroom, or above the cat while there is no room, and stays until you close it.
use crate::breed::{of, Who};
use crate::cat::{self, Bit, Look};
use crate::clock::HALF;
use crate::dress::BARE;
use crate::layer::Layer;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, Studio};
use crate::pose::Act;
use crate::room::{Colours, DARK, FONT, ICONS, LIGHT, YARN};
use crate::sheet;
use crate::skits::{as_a_kitten, lasts, Gait};
use crate::sys;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

type Face = (Act, &'static str, &'static str);
/// A tab each. What does not fit into two rows is reached with the bar at the side. Falling, landing and dangling are not here: for those you have to lift it.
const ROWS: [(&str, &str, &[Face]); 9] = [
    (
        "Feelings",
        "Cảm xúc",
        &[
            (Act::Purr, "Purrs", "Rừ rừ"),
            (Act::Cheer, "Cheers", "Mừng rỡ"),
            (Act::Proud, "Proud", "Kiêu hãnh"),
            (Act::Blink, "Slow blink", "Chớp mắt yêu"),
            (Act::Shy, "Shy", "Mắc cỡ"),
            (Act::Tilt, "Puzzled", "Thắc mắc"),
            (Act::Sulk, "Sulks", "Dỗi"),
            (Act::Hiss, "Hisses", "Khè"),
            (Act::Arch, "Bristles", "Xù lông"),
            (Act::Startle, "Startled", "Giật mình"),
            (Act::Flat, "Dizzy", "Choáng váng"),
            (Act::Fluff, "Fluffs up", "Xù bông"),
        ],
    ),
    (
        "With you",
        "Với bạn",
        &[
            (Act::Meow, "Meows", "Kêu meow"),
            (Act::Chatter, "Chatters", "Ek ek ek"),
            (Act::Wave, "Waves", "Vẫy chào"),
            (Act::Beckon, "Lucky cat", "Mèo thần tài"),
            (Act::Five, "High five", "Đập tay"),
            (Act::Beg, "Begs", "Xin xỏ"),
            (Act::Rub, "Rubs its head", "Dụi đầu"),
            (Act::Dance, "Dances", "Nhảy múa"),
            (Act::Peek, "Peeks", "Nhìn trộm"),
            (Act::LookBack, "Looks back", "Ngoái nhìn"),
        ],
    ),
    (
        "Itself",
        "Chăm mình",
        &[
            (Act::Groom, "Licks a paw", "Liếm chân"),
            (Act::Wash, "Washes its face", "Rửa mặt"),
            (Act::Bib, "Licks its chest", "Liếm ngực"),
            (Act::Flank, "Licks its side", "Liếm hông"),
            (Act::Leg, "Licks a leg", "Liếm đùi"),
            (Act::Scratch, "Scratches", "Gãi tai"),
            (Act::Shake, "Shakes itself", "Rũ lông"),
            (Act::Stretch, "Stretches", "Vươn vai"),
            (Act::Yawn, "Yawns", "Ngáp"),
            (Act::Sneeze, "Sneezes", "Hắt xì"),
            (Act::Hiccup, "Hiccups", "Nấc cụt"),
        ],
    ),
    (
        "Resting",
        "Nghỉ ngơi",
        &[
            (Act::Sit, "Sits", "Ngồi"),
            (Act::Loaf, "Loaf", "Ổ bánh mì"),
            (Act::Sphinx, "Sphinx", "Nhân sư"),
            (Act::Side, "On its side", "Nằm nghiêng"),
            (Act::Sprawl, "Sprawls", "Nằm bẹp"),
            (Act::Belly, "Shows its belly", "Phơi bụng"),
            (Act::Flop, "Flops over", "Lăn đùng"),
            (Act::Nod, "Nods off", "Ngủ gật"),
            (Act::Sleep, "Sleeps", "Ngủ cuộn"),
            (Act::Dream, "Dreams", "Nằm mơ"),
            (Act::Upside, "Sleeps on its back", "Ngủ ngửa"),
        ],
    ),
    (
        "Mischief",
        "Nghịch",
        &[
            (Act::Crouch, "Lies in wait", "Rình mồi"),
            (Act::Pounce, "Pounces", "Vồ mồi"),
            (Act::Swipe, "Swipes", "Khều"),
            (Act::Box, "Boxes", "Đấm bốc"),
            (Act::Kick, "Kicks", "Đạp"),
            (Act::Knead, "Kneads", "Nhào bột"),
            (Act::Rake, "Rakes the floor", "Cào sàn"),
            (Act::Claw, "Claws a post", "Cào cột"),
            (Act::Dig, "Digs", "Bới"),
            (Act::Roll, "Rolls", "Lăn tròn"),
            (Act::Spin, "Chases its tail", "Đuổi đuôi"),
            (Act::Bat, "Bats at its tail", "Vờn đuôi"),
        ],
    ),
    (
        "Curious",
        "Thăm dò",
        &[
            (Act::Stand, "Stands", "Đứng"),
            (Act::Listen, "Listens", "Nghe ngóng"),
            (Act::LookUp, "Looks up", "Nhìn lên"),
            (Act::Meerkat, "Stands tall", "Đứng ngóng"),
            (Act::Sniff, "Sniffs", "Đánh hơi"),
            (Act::Catch, "Catches a fly", "Bắt ruồi"),
            (Act::Eat, "Eats", "Ăn"),
            (Act::Drink, "Drinks", "Uống nước"),
        ],
    ),
    (
        "Moving",
        "Di chuyển",
        &[
            (Act::Walk, "Walks", "Đi bộ"),
            (Act::Trot, "Trots", "Đi nhún"),
            (Act::Sneak, "Sneaks", "Rón rén"),
            (Act::Run, "Runs", "Chạy"),
            (Act::Hop, "Hops", "Nhảy cóc"),
            (Act::Circle, "Goes in circles", "Đi vòng vòng"),
            (Act::Skid, "Skids", "Phanh trượt"),
            (Act::Jump, "Jumps", "Nhảy"),
            (Act::Climb, "Climbs", "Leo trèo"),
        ],
    ),
    (
        "Tricks",
        "Trò",
        &[
            (Act::Flip, "Somersault", "Nhào lộn"),
            (Act::Sing, "Sings", "Hát"),
            (Act::Bow, "Bows", "Cúi chào"),
            (Act::Wink, "Winks", "Nháy mắt"),
            (Act::Blep, "Blep", "Lè lưỡi"),
            (Act::Plead, "Pleads", "Mắt long lanh"),
            (Act::Tap, "Taps a paw", "Gõ chân"),
            (Act::Nudge, "Knocks it over", "Hất đổ đồ"),
            (Act::Tail, "Combs its tail", "Chải đuôi"),
            (Act::Shiver, "Shivers", "Run lạnh"),
            (Act::Chin, "Rests its chin", "Gác cằm"),
            (Act::Crab, "Crab walk", "Đi ngang xù lông"),
        ],
    ),
    (
        "Memes",
        "Meme",
        &[
            (Act::Oiia, "Oiia oiia", "Oiia oiia"),
            (Act::Pop, "Pop cat", "Pop cat"),
            (Act::Cry, "Crying cat", "Mèo khóc"),
            (Act::Huh, "Huh?", "Huh?"),
            (Act::Happy, "Happy happy", "Happy happy"),
            (Act::Vibe, "Vibing", "Lắc theo nhạc"),
            (Act::Grumpy, "Grumpy cat", "Mèo cau có"),
            (Act::Scolded, "Yelled at", "Bị mắng"),
            (Act::SideEye, "Side eye", "Liếc xéo"),
            (Act::Polite, "Polite smile", "Cười gượng"),
            (Act::Shock, "Shocked", "Sốc"),
            (Act::Bongo, "Bongo cat", "Bongo cat"),
            (Act::Drool, "Drooling", "Chảy dãi"),
            (Act::Cough, "Coughing cat", "Mèo sặc"),
            (Act::Ascend, "Ascended", "Thăng hoa"),
            (Act::Load, "Loading", "Đang tải"),
        ],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    /// The card does this one itself.
    Tab(usize),
    Show(Act),
    Close,
}

/// Around the card, for its shadow.
pub const RIM: f32 = 12.0;
const WIDE: f32 = 628.0;
const HIGH: f32 = HEAD + SEEN + 12.0;
/// The tabs above the cats.
const HEAD: f32 = 54.0;
const CELL: (f32, f32) = (100.0, 94.0);
/// Cats in a row.
const COLS: usize = 6;
/// So much of them is seen at once: two rows.
const SEEN: f32 = 2.0 * CELL.1;
/// Where the cats are.
const SHELF: Box2 = bx(RIM, RIM + HEAD, WIDE, SEEN);
/// The bar at their right. All of the edge there takes hold of it, not only what is seen of it.
const RAIL: Box2 = bx(RIM + WIDE - 14.0, RIM + HEAD, 14.0, SEEN);
const CLOSE: Box2 = bx(RIM + WIDE - 42.0, RIM + 12.0, 30.0, 30.0);
/// Seconds until it is all there.
const GROWS: f32 = 0.13;
/// New cats in one picture. All at once would make the one on the bar stumble.
const BATCH: usize = 4;

fn cell(i: usize) -> Box2 {
    bx(RIM + 14.0 + (i % COLS) as f32 * CELL.0, RIM + HEAD + (i / COLS) as f32 * CELL.1, CELL.0, CELL.1)
}
/// How far down this tab goes.
fn depth(tab: usize) -> f32 {
    (ROWS[tab].2.len().div_ceil(COLS) as f32 * CELL.1 - SEEN).max(0.0)
}
/// The part of the bar that you pull, once the tab has gone `down` so far. None where everything is seen anyway.
fn knob(tab: usize, down: f32) -> Option<Box2> {
    let most = depth(tab);
    let (top, all) = (RAIL.y + 4.0, RAIL.h - 8.0);
    let high = all * SEEN / (SEEN + most);
    (most > 0.0).then(|| bx(RAIL.x + 3.0, top + (all - high) * down / most, 5.0, high))
}
/// Everything to click: the tabs, the cats of this one, and last the button that closes the card.
fn spots(tab: usize, vi: bool, down: f32) -> Vec<(Box2, Pick)> {
    let mut x = RIM + 14.0;
    let tabs = ROWS.iter().enumerate().map(|(i, row)| {
        // Some letters are wider than the others.
        let wide = (if vi { row.1 } else { row.0 }).chars().map(|c| if matches!(c, 'm' | 'w' | 'M' | 'W') { 9.3 } else { 6.3 }).sum::<f32>() + 12.0;
        // Each begins exactly where the last one ends.
        let from = x;
        x += wide;
        (bx(from, RIM + 12.0, wide, 30.0), Pick::Tab(i))
    });
    let cats = ROWS[tab].2.iter().enumerate().map(|(i, f)| (bx(cell(i).x, cell(i).y - down, CELL.0, CELL.1), Pick::Show(f.0)));
    tabs.chain(cats).chain([(CLOSE, Pick::Close)]).collect()
}
/// The spot after `i` for this key.
fn next(i: usize, key: VIRTUAL_KEY, tab: usize) -> usize {
    let (tabs, cats) = (ROWS.len(), ROWS[tab].2.len());
    let all = tabs + cats + 1;
    let at = i.checked_sub(tabs).filter(|c| *c < cats);
    match (key, at) {
        (VK_LEFT, _) => (i + all - 1) % all,
        (VK_RIGHT, _) => (i + 1) % all,
        (VK_UP, Some(c)) => c.checked_sub(COLS).map_or(tab, |c| tabs + c),
        (VK_UP, None) => tabs + (cats - 1) / COLS * COLS,
        // The lower row may be shorter.
        (_, Some(c)) if c / COLS < (cats - 1) / COLS => tabs + (c + COLS).min(cats - 1),
        (_, Some(_)) => tab,
        (_, None) => tabs,
    }
}

/// Left, top, right, bottom on the desktop.
pub type Area = (f32, f32, f32, f32);
/// Where the room is, if there is one, and the cat.
pub type Around = (Option<Area>, Area);
/// Where the card goes: above `over`, or else below it or beside it. Without room for any of that it covers a part of it.
fn place(w: &World, over: Area) -> (f32, f32) {
    beside(w, over, (WIDE, HIGH))
}
/// The same for a card of any size.
pub fn beside(w: &World, over: Area, size: (f32, f32)) -> (f32, f32) {
    let k = w.k;
    let (wide, high, gap) = (size.0 * k, size.1 * k, 8.0 * k);
    let x = ((over.0 + over.2 - wide) / 2.0).min(w.right - wide - gap).max(w.left + gap);
    let y = (over.3 - high).min(w.bottom - high - gap).max(w.top + gap);
    let spots = [(x, over.1 - gap - high), (x, over.3 + gap), (over.0 - gap - wide, y), (over.2 + gap, y)];
    let fits = |p: &(f32, f32)| p.0 >= w.left + gap - 0.5 && p.0 + wide <= w.right - gap + 0.5 && p.1 >= w.top + gap - 0.5 && p.1 + high <= w.bottom - gap + 0.5;
    let (x, y) = spots.into_iter().find(fits).unwrap_or((x, w.top + gap));
    ((x - RIM * k).round(), (y - RIM * k).round())
}

/// What the card shows right now.
#[derive(Clone, Copy, PartialEq)]
struct View {
    tab: usize,
    breed: Who,
    /// See `diary::youth`.
    young: f32,
    /// Some of it only comes later.
    kitten: bool,
    /// What the cat on the bar is doing.
    act: Act,
    vi: bool,
    over: Option<usize>,
    focus: Option<usize>,
    /// So many cats are painted already.
    upto: usize,
    /// How far down it is, in whole dots.
    down: f32,
    /// The bar is under the pointer or in the hand.
    bar: bool,
    dark: bool,
}

pub struct Faces {
    layer: Layer,
    at: (f32, f32),
    k: f32,
    /// The room it is above, if there is one.
    room: Option<Area>,
    mouse: (f32, f32),
    focus: Option<usize>,
    open: bool,
    /// The tab stays the same the next time.
    tab: usize,
    /// How far down it is, and where it is going.
    down: f32,
    aim: f32,
    /// You hold the bar, so far below its upper end.
    pull: Option<f32>,
    vi: bool,
    kitten: bool,
    age: f32,
    /// Since the pointer came to this cat.
    since: f32,
    upto: usize,
    shown: Option<View>,
    before: isize,
}
impl Faces {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Faces> {
        let layer = Layer::new(studio, class, w!("Catio expressions"))?;
        Ok(Faces { layer, at: (0.0, 0.0), k: 1.0, room: None, mouse: (-9.0, -9.0), focus: None, open: false, tab: 0, down: 0.0, aim: 0.0, pull: None, vi: false, kitten: false, age: 0.0, since: 0.0, upto: 0, shown: None, before: 0 })
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.layer.hwnd.0 as isize
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn moving(&self) -> bool {
        self.age < GROWS || self.upto < ROWS[self.tab].2.len() || self.down != self.aim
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
    /// Above the room, or else above the cat.
    pub fn open(&mut self, w: &World, (room, cat): Around) {
        (self.k, self.room, self.at) = (w.k, room, place(w, room.unwrap_or(cat)));
        (self.mouse, self.focus, self.open, self.age, self.upto, self.shown) = ((-9.0, -9.0), None, true, 0.0, 0, None);
        (self.down, self.pull) = (self.aim, None);
        self.before = sys::front();
    }
    pub fn close(&mut self) {
        if !self.open {
            return;
        }
        let had = self.listens();
        (self.open, self.pull) = (false, None);
        self.layer.hide();
        if had {
            sys::to_front(self.before);
        }
    }
    fn over(&self) -> Option<usize> {
        let (x, y) = self.mouse;
        // Nothing of a cat is there above or below the shelf.
        spots(self.tab, self.vi, self.down).iter().position(|s| s.0.has(x, y) && (SHELF.has(x, y) || !matches!(s.1, Pick::Show(_)))).filter(|_| self.pull.is_none())
    }
    fn at_bar(&self) -> bool {
        self.pull.is_some() || (depth(self.tab) > 0.0 && RAIL.has(self.mouse.0, self.mouse.1))
    }
    /// The bar goes where the pointer is.
    fn drag(&mut self) {
        let (Some(by), Some(k)) = (self.pull, knob(self.tab, 0.0)) else { return };
        let most = depth(self.tab);
        self.down = ((self.mouse.1 - by - k.y) / (RAIL.h - 8.0 - k.h) * most).clamp(0.0, most);
        self.aim = self.down;
    }
    /// You have hold of the bar.
    pub fn held(&self) -> bool {
        self.pull.is_some()
    }
    pub fn let_go(&mut self) {
        self.pull = None;
    }
    /// The wheel over it, in notches: a row each.
    pub fn wheel(&mut self, much: f32) {
        if self.pull.is_none() {
            self.aim = (self.aim - much * CELL.1).clamp(0.0, depth(self.tab));
        }
    }
    /// True over something to click.
    pub fn mouse(&mut self, x: i32, y: i32) -> bool {
        let was = self.over();
        self.mouse = (x as f32 / self.k, y as f32 / self.k);
        self.drag();
        let now = self.over();
        if was != now {
            (self.since, self.focus) = (0.0, None);
        }
        now.is_some()
    }
    pub fn leave(&mut self) {
        self.mouse = (-9.0, -9.0);
    }
    pub fn press(&mut self) -> Option<Pick> {
        if let Some(k) = knob(self.tab, self.down).filter(|_| self.at_bar()) {
            // Beside the part to pull, that comes to the pointer.
            let by = self.mouse.1 - k.y;
            self.pull = Some(if (0.0..k.h).contains(&by) { by } else { k.h / 2.0 });
            self.drag();
            return None;
        }
        self.pick(self.over()?)
    }
    /// What the program has to do about it. Another tab is not its business.
    fn pick(&mut self, i: usize) -> Option<Pick> {
        let p = spots(self.tab, self.vi, 0.0).get(i)?.1;
        let tab = match p {
            // It is too small for that.
            Pick::Show(a) if self.kitten && as_a_kitten(a).is_some() => return None,
            Pick::Tab(tab) => tab,
            _ => return Some(p),
        };
        if tab != self.tab {
            (self.tab, self.upto, self.since, self.down, self.aim) = (tab, 0, 0.0, 0.0, 0.0);
        }
        None
    }
    pub fn key(&mut self, key: VIRTUAL_KEY) -> Option<Pick> {
        let key = match key {
            VK_ESCAPE => return Some(Pick::Close),
            VK_RETURN | VK_SPACE => return self.pick(self.focus?),
            VK_TAB if sys::shift() => VK_LEFT,
            VK_TAB => VK_RIGHT,
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => key,
            _ => return None,
        };
        let i = self.focus.map_or(self.tab, |i| next(i, key, self.tab));
        (self.focus, self.since) = (Some(i), 0.0);
        if let Some(n) = i.checked_sub(ROWS.len()).filter(|n| *n < ROWS[self.tab].2.len()) {
            // Whichever it is, it comes into sight.
            let top = (n / COLS) as f32 * CELL.1;
            self.aim = self.aim.clamp(top + CELL.1 - SEEN, top).clamp(0.0, depth(self.tab));
        }
        None
    }
    /// Let time go by. `act` is what the cat does.
    pub fn frame(&mut self, dt: f32, w: &World, (room, cat): Around, (breed, young, kitten): (Who, f32, bool), act: Act, vi: bool) {
        if !self.open {
            return;
        }
        if room != self.room || w.k != self.k {
            // The room has come or gone.
            (self.k, self.room, self.at, self.shown) = (w.k, room, place(w, room.unwrap_or(cat)), None);
        }
        (self.vi, self.kitten) = (vi, kitten);
        if self.shown.is_some_and(|s| (s.breed, s.young) != (breed, young)) {
            self.upto = 0;
        }
        let grows = self.moving();
        let first = self.age == 0.0;
        self.age += dt;
        self.since += dt;
        self.upto = (self.upto + BATCH).min(ROWS[self.tab].2.len());
        if self.down != self.aim {
            let was = self.over();
            self.down += (self.aim - self.down) * (1.0 - (-dt * 18.0).exp());
            if (self.aim - self.down).abs() < 0.4 {
                self.down = self.aim;
            }
            if was != self.over() {
                self.since = 0.0;
            }
        }
        let view = View { tab: self.tab, breed, young, kitten, act, vi, over: self.over(), focus: self.focus, upto: self.upto, down: (self.down * self.k).round() / self.k, bar: self.at_bar(), dark: sys::dark() };
        // Whoever is looked at moves.
        let lively = view.over.or(view.focus).and_then(|i| i.checked_sub(ROWS.len())).is_some_and(|i| i < ROWS[self.tab].2.len());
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
        let all = View { tab: 0, breed: (0, 1), young: 0.0, kitten: false, act: Act::Sit, vi: true, over: None, focus: None, upto: usize::MAX, down: 0.0, bar: false, dark: false };
        let last = ROWS.len() - 1;
        let tabs = (0..ROWS.len()).map(|tab| (format!("vi-{tab}"), View { tab, over: Some(ROWS.len() + 2), ..all }));
        let more = [
            ("vi-dark", View { breed: (0, 0), act: Act::Wave, dark: true, over: Some(3), ..all }),
            ("vi-half", View { tab: last, down: 40.0, bar: true, ..all }),
            ("vi-down", View { tab: last, down: depth(last), act: Act::Ascend, ..all }),
            ("vi-down-dark", View { tab: last, down: depth(last), over: Some(ROWS.len() + 14), dark: true, ..all }),
            ("vi-kitten", View { young: 1.0, kitten: true, over: Some(ROWS.len() + 2), ..all }),
            ("vi-kitten-dark", View { tab: 1, young: 1.0, kitten: true, over: Some(ROWS.len() + 4), dark: true, ..all }),
            ("vi-kitten-memes", View { tab: last, young: 1.0, kitten: true, over: Some(ROWS.len() + 1), ..all }),
            ("en", View { tab: 2, breed: (0, 4), vi: false, focus: Some(ROWS.len() + 4), ..all }),
        ];
        for (name, view) in tabs.chain(more.map(|m| (m.0.to_string(), m.1))) {
            sheet::png(&format!("{dir}/faces-{name}.png"), w as u32, h as u32, 1.0, Some(0x5f8f86), |pen| pen.at(0.0, 0.0, 1.25, |pen| paint(pen, &view, 0.6)))?;
        }
        Ok(())
    }
}
/// What floats beside it, and from where: some faces look much the same without that.
fn floats(a: Act) -> Option<(Bit, (f32, f32))> {
    Some(match a {
        Act::Purr | Act::Blink => (Bit::Heart, (34.0, -72.0)),
        Act::Dance | Act::Sing | Act::Vibe | Act::Bongo => (Bit::Note, (38.0, -72.0)),
        Act::Flat => (Bit::Star, (30.0, -44.0)),
        Act::Sulk | Act::Hiss => (Bit::Huff, (34.0, -66.0)),
        Act::Sleep | Act::Dream | Act::Upside => (Bit::Z, (34.0, -46.0)),
        Act::Nod => (Bit::Z, (34.0, -72.0)),
        _ => return None,
    })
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

    let looked = v.over.or(v.focus);
    let cats = ROWS[v.tab].2;
    for (i, (r, what)) in spots(v.tab, v.vi, v.down).into_iter().enumerate() {
        let on = looked == Some(i);
        match what {
            Pick::Tab(t) => {
                let here = t == v.tab;
                if here {
                    pen.round_box(r, 15.0, ink(c.track));
                }
                let name = if v.vi { ROWS[t].1 } else { ROWS[t].0 };
                // Wider than the tab, so that no name is broken in two.
                pen.text(name, bx(r.x - 10.0, r.y, r.w + 20.0, r.h), FONT, 12.5, if here { 650 } else { 400 }, Align::Center, ink(if here || on { c.text } else { c.dim }));
                if !here && ROWS[t].2.iter().any(|f| f.0 == v.act) {
                    // What it does now is over there.
                    pen.oval(r.right() - 6.0, r.y + 7.0, 2.6, 2.6, ink(YARN));
                }
            }
            Pick::Show(act) => {
                let n = i - ROWS.len();
                if n < v.upto && r.y < SHELF.bottom() && r.bottom() > SHELF.y {
                    let it = |pen: &Pen| tile(pen, v, c, r, &cats[n], on.then_some(since), act == v.act);
                    // Only what goes up and down is cut off anywhere.
                    if depth(v.tab) > 0.0 { pen.within(SHELF, it) } else { it(pen) }
                }
            }
            Pick::Close => {
                if on {
                    pen.round_box(r, 15.0, ink(c.track));
                }
                pen.text("\u{E711}", r, ICONS, 11.5, 400, Align::Center, ink(if on { c.text } else { c.dim }));
            }
        }
        if v.focus == Some(i) {
            let cat = matches!(what, Pick::Show(_));
            let ring = |pen: &Pen| pen.round_edge(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), if cat { 12.0 } else { 14.0 }, 2.0, ink(YARN));
            if cat { pen.within(SHELF, ring) } else { ring(pen) }
        }
    }
    if let Some(k) = knob(v.tab, v.down) {
        pen.round_box(bx(k.x, RAIL.y + 4.0, k.w, RAIL.h - 8.0), k.w / 2.0, ink(c.track));
        pen.round_box(k, k.w / 2.0, if v.bar { ink(c.dim) } else { Ink(c.dim, 0.5) });
    }
}
/// One cat and its name. `since`: how long you have been looking at it. `now`: the one on the bar does this.
fn tile(pen: &Pen, v: &View, c: &Colours, r: Box2, face: &Face, since: Option<f32>, now: bool) {
    let act = face.0;
    if since.is_some() {
        pen.round_box(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 13.0, ink(c.track));
    }
    let (x, y) = (r.x + r.w / 2.0, r.bottom() - 27.0);
    if v.dark {
        // Black and brown cats need some light behind them.
        pen.haze(x, y - 23.0, 42.0, 36.0, Ink(0xd8c4ae, 0.3));
    }
    if now {
        pen.oval(x, y + 2.0, 27.0, 7.0, ink(0xc9861a));
        pen.oval(x, y, 27.0, 7.0, ink(YARN));
    }
    // Over and over again, for as long as you look.
    let (mut t, mut stride) = sheet::moment(act);
    if let Some(since) = since {
        t = since % lasts(act);
        stride = Gait::ALL.into_iter().find(|g| g.act() == act).map_or(0.0, |g| t * of(v.breed).speed(g).0 / of(v.breed).speed(g).1);
    }
    let look =
        Look { breed: of(v.breed), pose: of(v.breed).pose(act, t, stride).aged(v.young), t, face: 1.0, spin: 0.0, shadow: if now { 0.4 } else { 0.7 }, behind: act == Act::Peek, shape: 2.0, mop: 0.0, wear: BARE, keep: since.is_none() };
    pen.at(x, y, 0.6, |pen| {
        cat::paint(pen, &look);
        if let Some((bit, at)) = floats(act) {
            let age = since.map_or(0.3, |s| (s * 0.7).fract());
            cat::bit(pen, bit, (at.0, at.1 - age * 14.0), 15.0, age);
        }
    });
    let later = v.kitten && as_a_kitten(act).is_some();
    if later {
        // Pale, and with a lock on it.
        pen.round_box(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 13.0, Ink(if since.is_some() { c.track } else { c.card }, 0.62));
        pen.oval(x + 27.0, y - 6.0, 10.0, 10.0, ink(c.dim));
        pen.text("\u{E72E}", bx(x + 16.0, y - 17.0, 22.0, 22.0), ICONS, 10.0, 400, Align::Center, ink(c.card));
    }
    // Whoever looks closer is told when.
    let when = if v.vi { format!("Từ {HALF} tháng tuổi") } else { format!("From {HALF} months on") };
    let own = Some(act).filter(|_| of(v.breed).hare()).and_then(crate::hare::called).unwrap_or((face.1, face.2));
    let name = if later && since.is_some() { &when } else if v.vi { own.1 } else { own.0 };
    pen.text(name, bx(r.x - 8.0, r.bottom() - 21.0, r.w + 16.0, 18.0), FONT, 11.5, if now { 650 } else { 400 }, Align::Center, ink(if later { c.dim } else { c.text }));
}

/// A face that smiles, about 18 units large. `back` is what lies behind it.
pub fn icon(pen: &Pen, x: f32, y: f32, c: u32, back: u32) {
    pen.oval(x, y, 8.4, 8.4, ink(c));
    for s in [-1.0, 1.0] {
        pen.oval(x + s * 3.0, y - 2.0, 1.25, 1.6, ink(back));
    }
    let smile: Vec<(f32, f32)> = (0..=12).map(|i| (20.0 + 140.0 * i as f32 / 12.0).to_radians()).map(|a| (x + a.cos() * 4.8, y + 0.4 + a.sin() * 4.4)).collect();
    pen.line(&smile, 1.5, ink(back));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    #[test]
    fn everything_it_can_do_is_there_once() {
        for a in Act::ALL {
            let n = ROWS.iter().flat_map(|r| r.2).filter(|f| f.0 == *a).count();
            assert_eq!(n, !matches!(a, Act::Fall | Act::Land | Act::Dangle) as usize, "{a:?}");
        }
    }
    #[test]
    fn everything_has_its_place() {
        for (tab, row) in ROWS.iter().enumerate() {
            for vi in [true, false] {
                // The first two rows, and then the last two.
                for down in [0.0, depth(tab)] {
                    let seen: Vec<_> = spots(tab, vi, down).into_iter().filter(|s| s.0.y >= SHELF.y && matches!(s.1, Pick::Show(_))).collect();
                    assert!(seen.iter().filter(|s| s.0.bottom() <= SHELF.bottom()).count() >= row.2.len().min(COLS + 1), "{tab}");
                    assert!(seen.iter().all(|s| s.0.right() <= RAIL.x), "{tab}");
                }
                assert!(spots(tab, vi, depth(tab)).iter().all(|s| s.0.bottom() <= SHELF.bottom()), "{tab}");
                let all: Vec<_> = spots(tab, vi, 0.0).into_iter().filter(|s| s.0.bottom() <= SHELF.bottom()).collect();
                for (i, (a, _)) in all.iter().enumerate() {
                    assert!(a.x >= RIM && a.right() <= RIM + WIDE && a.y >= RIM && a.bottom() <= RIM + HIGH, "{tab} {i}");
                    assert!(all[i + 1..].iter().all(|(b, _)| a.right() <= b.x || b.right() <= a.x || a.bottom() <= b.y || b.bottom() <= a.y), "{tab} {i}");
                }
            }
        }
    }
    #[test]
    fn the_bar_goes_from_one_end_to_the_other() {
        for tab in 0..ROWS.len() {
            let most = depth(tab);
            assert_eq!(knob(tab, 0.0).is_some(), ROWS[tab].2.len() > 2 * COLS);
            let (Some(a), Some(b)) = (knob(tab, 0.0), knob(tab, most)) else { continue };
            assert!(a.y >= RAIL.y && b.bottom() <= RAIL.bottom() && b.y > a.y + 10.0 && a.h > 20.0);
        }
    }
    /// By the wheel, by the bar and with the keys: whatever is up there or down there can be clicked.
    #[test]
    fn all_memes_can_be_reached() {
        let w = World { k: 1.25, ..sample() };
        let tab = ROWS.len() - 1;
        let mut f = Faces::new(&Studio::new().unwrap(), w!("Static")).unwrap();
        f.open(&w, (None, (900.0, 900.0, 1000.0, 1000.0)));
        f.pick(tab);
        let to = |f: &mut Faces, x: f32, y: f32| f.mouse((x * 1.25).round() as i32, (y * 1.25).round() as i32);
        let lower = cell(COLS + 2);
        let (x, y) = (lower.x + 50.0, lower.y + 40.0);
        to(&mut f, x, y);
        assert_eq!(f.press(), Some(Pick::Show(ROWS[tab].2[COLS + 2].0)));
        f.wheel(-5.0);
        assert!(f.moving() && f.aim == depth(tab));
        f.down = f.aim;
        assert_eq!(f.press(), Some(Pick::Show(Act::Ascend)));
        // Under the tabs nothing is clicked that is not seen there.
        to(&mut f, x, RIM + HEAD - 4.0);
        assert_eq!(f.press(), None);
        // Hold the bar, and pull it up and far beyond.
        let k = knob(tab, f.down).unwrap();
        to(&mut f, k.x + 2.0, k.bottom() - 5.0);
        assert!(f.press().is_none() && f.held() && f.down > depth(tab) - 1.0);
        to(&mut f, x, k.bottom() - 25.0);
        assert!(f.down > 0.0 && f.down < depth(tab) && f.over().is_none());
        to(&mut f, x, -500.0);
        f.let_go();
        assert!(f.down == 0.0 && !f.held());
        // The keys bring it into sight.
        f.focus = Some(ROWS.len() + COLS);
        f.key(VK_DOWN);
        assert_eq!((f.focus, f.aim), (Some(ROWS.len() + 2 * COLS), depth(tab)));
        // Another tab begins at its top, and one that is short stays there.
        f.pick(0);
        f.wheel(-1.0);
        assert_eq!((f.down, f.aim), (0.0, 0.0));
    }
    #[test]
    fn a_kitten_cannot_be_asked_for_everything() {
        let mut f = Faces::new(&Studio::new().unwrap(), w!("Static")).unwrap();
        for kitten in [true, false] {
            f.kitten = kitten;
            for (tab, row) in ROWS.iter().enumerate() {
                f.pick(tab);
                for (i, face) in row.2.iter().enumerate() {
                    let free = !kitten || as_a_kitten(face.0).is_none();
                    assert_eq!(f.pick(ROWS.len() + i), free.then_some(Pick::Show(face.0)), "{:?}", face.0);
                }
                assert_eq!(f.pick(ROWS.len() + row.2.len()), Some(Pick::Close));
            }
        }
    }
    #[test]
    fn the_keys_reach_everything() {
        for tab in 0..ROWS.len() {
            let n = spots(tab, true, 0.0).len();
            for i in 0..n {
                assert_eq!(next(next(i, VK_RIGHT, tab), VK_LEFT, tab), i);
                assert!(next(i, VK_UP, tab) < n && next(i, VK_DOWN, tab) < n);
                // Down and down again leads back to the tabs.
                let mut j = i;
                assert!((0..4).any(|_| {
                    j = next(j, VK_DOWN, tab);
                    j == tab
                }));
            }
        }
    }
    #[test]
    fn it_opens_above_and_stays_on_the_screen() {
        for (right, bottom, k) in [(1920.0, 1080.0, 1.25), (1920.0, 1080.0, 1.0), (1920.0, 1080.0, 1.5), (2560.0, 1440.0, 1.5), (3840.0, 2160.0, 2.0), (1366.0, 768.0, 1.0)] {
            let w = World { right, bottom, k, ..sample() };
            let room = (right - 750.0 * k, bottom - 348.0 * k, right - 122.0 * k, bottom - 48.0 * k);
            for over in [room, (right - 80.0 * k, bottom - 160.0 * k, right, bottom - 48.0 * k), (0.0, bottom - 160.0 * k, 80.0 * k, bottom - 48.0 * k)] {
                let (x, y) = place(&w, over);
                let (x, y) = (x + RIM * k, y + RIM * k);
                assert!(x >= w.left && y >= w.top && x + WIDE * k <= right && y + HIGH * k <= bottom, "{k} {over:?}: {x} {y}");
                if bottom / k >= 720.0 {
                    assert!(y + HIGH * k <= over.1, "{k} {over:?}: {y}");
                }
            }
        }
    }
}
