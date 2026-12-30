//! The settings, on a card of their own: a few choices, and below them what is on or off.
use crate::config::{Config, Lang};
use crate::life::Mood;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen};
use crate::plug;
use crate::room::{Colours, Do, FONT, ICONS, YARN};
use crate::sys;
use crate::update::{self, State, Version, Why};
use std::sync::OnceLock;

/// What a click there does. A switch goes to the other side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    Right(bool),
    Mood(Mood),
    Lang(Lang),
    Hunts,
    Guests,
    Nest,
    Hides,
    Autostart,
    Follow,
    /// To be shown around once more.
    Guide,
    /// Which version it is, and whether there is a newer one.
    Update,
    /// All of the looking after it.
    Care,
}
/// How it all stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    right: bool,
    mood: Mood,
    hunts: bool,
    guests: bool,
    nest: bool,
    hides: bool,
    follow: bool,
    autostart: bool,
    care: bool,
    news: State,
}

const ROW: f32 = 38.0;
const LINE: f32 = 32.0;
/// How many rows of choices there are.
const CHOICES: f32 = 3.0;
const GAP: f32 = 8.0;
/// Where the choices begin.
const LEFT: f32 = 92.0;
/// What it means not to look after the cat stands below that switch, for everybody to read before they touch it.
const MEANS: [(&str, &str); 4] = [
    ("When off, your cat only lives here and plays:", "Khi tắt, mèo chỉ ở đây chơi với bạn:"),
    ("• It does not grow, get hungry, fat or thin", "• Không lớn, không đói khát, không mập hay ốm đi"),
    ("• Nothing you do changes its affection", "• Tình cảm đứng yên, bạn làm gì cũng không đổi"),
    ("• No food, no clothes, no coins", "• Không có đồ ăn, quần áo và xu"),
];
const KEPT: (&str, &str) = ("Turn it on again and all is as you left it.", "Bật lại thì mọi thứ y như lúc bạn tắt.");
const SAY: f32 = 17.0;

/// Only where Smooth has ever run is there anything to follow.
fn smooth() -> bool {
    static IS: OnceLock<bool> = OnceLock::new();
    *IS.get_or_init(plug::possible)
}
fn switches() -> &'static [Item] {
    let all = &[Item::Hunts, Item::Hides, Item::Nest, Item::Guests, Item::Autostart, Item::Follow];
    &all[..if smooth() { 6 } else { 5 }]
}
fn choices() -> [Vec<Item>; 3] {
    [
        [false, true].map(Item::Right).to_vec(),
        [Mood::Calm, Mood::Normal, Mood::Lively].map(Item::Mood).to_vec(),
        [Lang::Vi, Lang::En].map(Item::Lang).to_vec(),
    ]
}
/// How high all of it is.
pub fn high() -> f32 {
    care() + LINE + (MEANS.len() + 1) as f32 * SAY
}
/// How far down the switch for the care is, below all the others, the way back to the guide and the version.
fn care() -> f32 {
    CHOICES * ROW + 2.0 * GAP + (switches().len() + 2) as f32 * LINE
}
/// The bar behind the choices of a row.
fn bar(i: usize, x: f32, y: f32, wide: f32) -> Box2 {
    bx(x + LEFT, y + i as f32 * ROW + 4.0, wide - LEFT, 30.0)
}
/// Everything to click between `x` and `x + wide`, from `y` down.
pub fn spots(x: f32, y: f32, wide: f32) -> Vec<(Box2, Item)> {
    let mut to = vec![];
    for (i, of) in choices().into_iter().enumerate() {
        let all = bar(i, x, y, wide);
        let w = (all.w - 4.0) / of.len() as f32;
        to.extend(of.into_iter().enumerate().map(|(j, what)| (bx(all.x + 2.0 + j as f32 * w, all.y + 2.0, w, 26.0), what)));
    }
    to.push((bx(x, y + care(), wide, LINE), Item::Care));
    let y = y + CHOICES * ROW + GAP;
    to.extend(switches().iter().chain([&Item::Guide, &Item::Update]).enumerate().map(|(i, what)| (bx(x, y + i as f32 * LINE, wide, LINE), *what)));
    to
}

impl Prefs {
    pub fn of(c: &Config) -> Prefs {
        Prefs { right: c.right, mood: c.mood, hunts: c.hunts, guests: c.guests, nest: c.nest, hides: c.hides, follow: c.follow, autostart: sys::autostart(), care: c.care, news: update::state() }
    }
    /// What has to change for this click.
    pub fn to(&self, i: Item) -> Do {
        match i {
            Item::Right(r) => Do::Right(r),
            Item::Mood(m) => Do::Mood(m),
            Item::Lang(l) => Do::Lang(l),
            Item::Hunts => Do::Hunts(!self.hunts),
            Item::Guests => Do::Guests(!self.guests),
            Item::Nest => Do::Nest(!self.nest),
            Item::Hides => Do::Hides(!self.hides),
            Item::Autostart => Do::Autostart(!self.autostart),
            Item::Follow => Do::Follow(!self.follow),
            Item::Guide => Do::Guide,
            Item::Update => Do::Update,
            Item::Care => Do::Care(!self.care),
        }
    }
    fn on(&self, i: Item, vi: bool) -> bool {
        match i {
            Item::Right(r) => self.right == r,
            Item::Mood(m) => self.mood == m,
            Item::Lang(l) => vi == (l == Lang::Vi),
            Item::Hunts => self.hunts,
            Item::Guests => self.guests,
            Item::Nest => self.nest,
            Item::Hides => self.hides,
            Item::Autostart => self.autostart,
            Item::Follow => self.follow,
            Item::Guide | Item::Update => false,
            Item::Care => self.care,
        }
    }
    /// `over` is what the pointer or the keyboard is at.
    pub fn paint(&self, pen: &Pen, c: &Colours, x: f32, y: f32, wide: f32, over: Option<Item>, vi: bool) {
        let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
        for (i, name) in [t("Corner", "Góc ngồi"), t("Temper", "Tính nết"), t("Language", "Ngôn ngữ")].into_iter().enumerate() {
            pen.text(name, bx(x + 8.0, y + i as f32 * ROW, LEFT - 8.0, ROW), FONT, 13.0, 400, Align::Left, ink(c.text));
            pen.round_box(bar(i, x, y, wide), 15.0, ink(c.track));
        }
        for line in [y + CHOICES * ROW + GAP / 2.0, y + care() - GAP / 2.0] {
            pen.line(&[(x + 8.0, line), (x + wide - 8.0, line)], 1.0, ink(c.line));
        }
        for (i, says) in MEANS.iter().chain([&KEPT]).enumerate() {
            pen.text(t(says.0, says.1), bx(x + 8.0, y + care() + LINE + i as f32 * SAY, wide - 8.0, SAY), FONT, 12.0, 400, Align::Left, ink(c.dim));
        }
        for (r, what) in spots(x, y, wide) {
            let (on, at) = (self.on(what, vi), over == Some(what));
            let name = name(what, vi);
            if matches!(what, Item::Right(_) | Item::Mood(_) | Item::Lang(_)) {
                if on {
                    pen.round_box(r, 13.0, ink(c.knob));
                }
                pen.text(name, r, FONT, 12.5, if on { 650 } else { 400 }, Align::Center, ink(if on || at { c.text } else { c.dim }));
                continue;
            }
            if what == Item::Update {
                let (name, says) = version(self.news, vi);
                pen.text(&name, bx(r.x + 8.0, r.y, r.w * 0.6, r.h), FONT, 13.0, if self.news.news().is_some() { 650 } else { 400 }, Align::Left, ink(c.text));
                if matches!(self.news, State::New(_)) {
                    let b = bx(r.right() - 88.0, r.y + 4.0, 80.0, 24.0);
                    pen.round_box(b, 12.0, ink(YARN));
                    if at {
                        pen.round_edge(b, 12.0, 1.2, Ink(c.dim, 0.7));
                    }
                    pen.text(&says, b, FONT, 12.0, 650, Align::Center, ink(0x2b211a));
                } else {
                    pen.text(&says, bx(r.x + r.w * 0.4, r.y, r.w * 0.6 - 10.0, r.h), FONT, 12.0, 400, Align::Right, ink(if at { c.text } else { c.dim }));
                }
                continue;
            }
            pen.text(name, bx(r.x + 8.0, r.y, r.w - 60.0, r.h), FONT, 13.0, 400, Align::Left, ink(c.text));
            if what == Item::Guide {
                // Nothing to turn on: it leads somewhere.
                pen.text("\u{E76C}", bx(r.right() - 30.0, r.y, 20.0, r.h), ICONS, 11.0, 400, Align::Center, ink(if at { c.text } else { c.dim }));
                continue;
            }
            let s = bx(r.right() - 48.0, r.y + 5.0, 40.0, 22.0);
            pen.round_box(s, 11.0, ink(if on { YARN } else { c.track }));
            if at {
                pen.round_edge(s, 11.0, 1.2, Ink(c.dim, 0.7));
            }
            pen.oval(if on { s.right() - 11.0 } else { s.x + 11.0 }, s.y + 11.0, 7.8, 7.8, ink(if on { 0xffffff } else { c.dim }));
        }
    }
}
/// The line with the version: what a click brings if there is a new one, and how it stands.
fn version(s: State, vi: bool) -> (String, String) {
    let t = |en: &str, viet: &str| if vi { viet.to_string() } else { en.to_string() };
    let name = match s.news() {
        Some(v) => format!("{} {v}", t("New:", "Có bản")),
        None => format!("{} {}", t("Version", "Phiên bản"), Version::own()),
    };
    let says = match s {
        State::Unknown => t("Check now", "Kiểm tra"),
        State::Asking => t("Checking…", "Đang kiểm tra…"),
        State::Latest => t("Up to date", "Mới nhất rồi"),
        State::Nothing => t("No release found", "Chưa thấy bản nào"),
        State::Silent => t("No connection", "Không có mạng"),
        State::New(_) => t("Update", "Cập nhật"),
        State::Coming(_, n) => format!("{n}%"),
        State::Failed(_, Why::Fetch) => t("Failed, try again", "Tải lỗi, thử lại"),
        State::Failed(_, Why::File) => t("Cannot write here", "Không ghi được file"),
        State::Failed(_, Why::Start) => t("Does not run here", "Bản mới không chạy"),
        State::Ready => t("Restarting…", "Đang mở lại…"),
    };
    (name, says)
}
pub fn name(i: Item, vi: bool) -> &'static str {
    let (en, viet) = match i {
        Item::Right(false) => ("Left", "Trái"),
        Item::Right(true) => ("Right", "Phải"),
        Item::Mood(Mood::Calm) => ("Calm", "Lười"),
        Item::Mood(Mood::Normal) => ("Normal", "Vừa"),
        Item::Mood(Mood::Lively) => ("Lively", "Nghịch"),
        Item::Lang(Lang::Vi) => ("Tiếng Việt", "Tiếng Việt"),
        Item::Lang(Lang::En) => ("English", "English"),
        Item::Hunts => ("Hunts the pointer", "Rình con trỏ chuột"),
        Item::Guests => ("Visitors drop by", "Khách ghé bất ngờ"),
        Item::Nest => ("Cushion in its corner", "Ổ nệm ở góc ngồi"),
        Item::Hides => ("Hides behind app icons", "Trốn sau icon app"),
        Item::Autostart => ("Start with Windows", "Mở cùng Windows"),
        Item::Follow => ("Follow Smooth", "Đi theo Smooth"),
        Item::Guide => ("See the guide again", "Xem lại hướng dẫn"),
        Item::Update => ("New versions", "Bản mới"),
        Item::Care => ("Look after the cat", "Chế độ nuôi mèo"),
    };
    if vi {
        viet
    } else {
        en
    }
}
/// What its name does not say.
pub fn hint(i: Item) -> Option<(&'static str, &'static str)> {
    Some(match i {
        Item::Hunts => ("It stalks the pointer and pounces. Your clicks still work", "Mèo rình rồi vồ con trỏ. Bạn vẫn bấm chuột bình thường"),
        Item::Hides => ("Off: it walks in front of the icons", "Tắt thì mèo đi trước mặt các icon"),
        Item::Follow => ("It comes when the bar of Smooth opens and goes when it closes", "Mèo ra khi thanh Smooth mở, đi khi thanh tắt"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_changes_what_it_says_and_nothing_twice() {
        let c = Config::default();
        let p = Prefs::of(&c);
        assert_eq!((p.to(Item::Hunts), p.to(Item::Follow), p.to(Item::Right(false))), (Do::Hunts(false), Do::Follow(true), Do::Right(false)));
        assert_eq!((p.to(Item::Care), Prefs::of(&Config { care: false, ..c }).to(Item::Care)), (Do::Care(false), Do::Care(true)));
        // Of every choice exactly one is on.
        for of in choices() {
            assert_eq!(of.iter().filter(|i| p.on(**i, true)).count(), 1, "{of:?}");
        }
        assert_eq!(choices().len() as f32, CHOICES);
        assert!(spots(0.0, 0.0, 300.0).iter().all(|s| s.0.right() <= 300.0 && s.0.bottom() <= high()));
    }
}
