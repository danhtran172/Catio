//! The settings, on a card of their own: a few choices, and below them what is on or off.
use crate::config::{Config, Lang};
use crate::gift::{Came, Slip};
use crate::figure::Figure;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen};
use crate::room::{Colours, Do, DARK, FONT, ICONS, YARN};
use crate::sys;
use crate::update::{self, State, Version, Why};

/// What a click there does. A switch goes to the other side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    /// To its figures, which are a card of their own.
    Figure,
    Right(bool),
    Lang(Lang),
    Nest,
    Autostart,
    /// To be shown around once more.
    Guide,
    /// Which version it is, and whether there is a newer one.
    Update,
    /// Where a code is written, and the button that hands it in.
    Code,
    Redeem,
    /// All of the looking after it.
    Care,
}
/// How it all stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    right: bool,
    figure: Figure,
    nest: bool,
    autostart: bool,
    care: bool,
    news: State,
}

const ROW: f32 = 38.0;
const LINE: f32 = 32.0;
/// How many rows of choices there are.
const CHOICES: f32 = 3.0;
const GAP: f32 = 8.0;
/// How high all the choices are.
const TOP: f32 = CHOICES * ROW;
/// Where the choices begin.
const LEFT: f32 = 78.0;
/// What it means not to look after the cat stands below that switch, for everybody to read before they touch it.
const MEANS: [(&str, &str); 4] = [
    ("When off, your cat only lives here and plays:", "Khi tắt, mèo chỉ ở đây chơi với bạn:"),
    ("• It does not grow, get hungry, fat or thin", "• Không lớn, không đói khát, không mập hay ốm đi"),
    ("• Nothing you do changes its affection", "• Tình cảm đứng yên, bạn làm gì cũng không đổi"),
    ("• No food, no clothes, no coins", "• Không có đồ ăn, quần áo và xu"),
];
const KEPT: (&str, &str) = ("Turn it on again and all is as you left it.", "Bật lại thì mọi thứ y như lúc bạn tắt.");
const SAY: f32 = 17.0;
/// That a code brings nothing, on the light card and on the dark one.
const WRONG: [u32; 2] = [0xb0402a, 0xe9785c];

const SWITCHES: [Item; 2] = [Item::Nest, Item::Autostart];
fn choices() -> [Vec<Item>; 3] {
    [
        vec![Item::Figure],
        [false, true].map(Item::Right).to_vec(),
        [Lang::Vi, Lang::En].map(Item::Lang).to_vec(),
    ]
}
/// How high all of it is.
pub fn high() -> f32 {
    care() + LINE + (MEANS.len() + 1) as f32 * SAY
}
/// How far down the switch for the care is, below all the others, the way back to the guide, the version and the code.
fn care() -> f32 {
    TOP + 2.0 * GAP + (SWITCHES.len() + 3) as f32 * LINE
}
/// The place for a code and its button, in the last line before that.
fn code(x: f32, y: f32, wide: f32) -> [(Box2, Item); 2] {
    let y = y + TOP + GAP + (SWITCHES.len() + 2) as f32 * LINE + 3.0;
    let button = bx(x + wide - 80.0, y, 72.0, 26.0);
    [(bx(x + LEFT, y, button.x - 6.0 - x - LEFT, 26.0), Item::Code), (button, Item::Redeem)]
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
    let code = code(x, y, wide);
    let y = y + TOP + GAP;
    to.extend(SWITCHES.iter().chain([&Item::Guide, &Item::Update]).enumerate().map(|(i, what)| (bx(x, y + i as f32 * LINE, wide, LINE), *what)));
    to.extend(code);
    to
}

impl Prefs {
    pub fn of(c: &Config) -> Prefs {
        Prefs { right: c.right, figure: c.figure, nest: c.nest, autostart: sys::autostart(), care: c.care, news: update::state() }
    }
    /// What has to change for this click.
    pub fn to(&self, i: Item) -> Do {
        match i {
            Item::Right(r) => Do::Right(r),
            // The card shows them itself, and a click there says which one.
            Item::Figure => Do::Figure(self.figure),
            Item::Lang(l) => Do::Lang(l),
            Item::Nest => Do::Nest(!self.nest),
            Item::Autostart => Do::Autostart(!self.autostart),
            Item::Guide => Do::Guide,
            Item::Update => Do::Update,
            Item::Code | Item::Redeem => Do::Redeem,
            Item::Care => Do::Care(!self.care),
        }
    }
    fn on(&self, i: Item, vi: bool) -> bool {
        match i {
            Item::Right(r) => self.right == r,
            Item::Lang(l) => vi == (l == Lang::Vi),
            Item::Nest => self.nest,
            Item::Autostart => self.autostart,
            Item::Figure | Item::Guide | Item::Update | Item::Code | Item::Redeem => false,
            Item::Care => self.care,
        }
    }
    /// `over` is what the pointer or the keyboard is at, and `slip` the code as far as it is written.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(&self, pen: &Pen, c: &Colours, x: f32, y: f32, wide: f32, over: Option<Item>, slip: &Slip, vi: bool) {
        let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
        for (i, name) in [t("Figure", "Dáng mèo"), t("Corner", "Góc ngồi"), t("Language", "Ngôn ngữ")].into_iter().enumerate() {
            let b = bar(i, x, y, wide);
            pen.text(name, bx(x + 8.0, b.y, LEFT - 8.0, 30.0), FONT, 13.0, 400, Align::Left, ink(c.text));
            pen.round_box(b, 15.0, ink(c.track));
        }
        for line in [y + TOP + GAP / 2.0, y + care() - GAP / 2.0] {
            pen.line(&[(x + 8.0, line), (x + wide - 8.0, line)], 1.0, ink(c.line));
        }
        for (i, says) in MEANS.iter().chain([&KEPT]).enumerate() {
            pen.text(t(says.0, says.1), bx(x + 8.0, y + care() + LINE + i as f32 * SAY, wide - 8.0, SAY), FONT, 12.0, 400, Align::Left, ink(c.dim));
        }
        for (r, what) in spots(x, y, wide) {
            let (on, at) = (self.on(what, vi), over == Some(what));
            let name = name(what, vi);
            if what == Item::Figure {
                // The one it has, and there are others.
                if at {
                    pen.round_edge(r, 13.0, 1.2, Ink(c.dim, 0.7));
                }
                pen.text(self.figure.name(vi), bx(r.x + 12.0, r.y, r.w - 44.0, r.h), FONT, 12.5, 650, Align::Left, ink(c.text));
                pen.text("\u{E76C}", bx(r.right() - 28.0, r.y, 20.0, r.h), ICONS, 11.0, 400, Align::Center, ink(if at { c.text } else { c.dim }));
                continue;
            }
            if matches!(what, Item::Right(_) | Item::Lang(_)) {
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
            if what == Item::Code {
                pen.text(name, bx(x + 8.0, r.y - 3.0, LEFT - 8.0, LINE), FONT, 13.0, 400, Align::Left, ink(c.text));
                pen.round_box(r, 13.0, ink(c.track));
                if slip.typing || at {
                    pen.round_edge(r, 13.0, 1.2, if slip.typing { ink(YARN) } else { Ink(c.dim, 0.7) });
                }
                let answer = slip.came.map(|came| answer(came, vi));
                let (says, weight, colour) = match (slip.came, &answer) {
                    (Some(Came::Asking), Some(says)) => (says.as_str(), 400, c.dim),
                    (Some(came), Some(says)) if came.good() => (says.as_str(), 650, c.text),
                    (_, Some(says)) => (says.as_str(), 400, WRONG[(c.card == DARK.card) as usize]),
                    _ if slip.text.is_empty() && !slip.typing => (t("Enter code", "Nhập code"), 400, c.dim),
                    _ => (slip.text.as_str(), 650, c.text),
                };
                // A long one gets smaller, so that it stays in its place.
                let size = 12.5 * ((r.w - 24.0) / pen.wide(says, FONT, 12.5, weight).max(1.0)).min(1.0);
                pen.text(says, bx(r.x + 12.0, r.y, r.w - 16.0, r.h), FONT, size, weight, Align::Left, ink(colour));
                if slip.typing && slip.came.is_none() {
                    let x = r.x + 13.0 + pen.wide(says, FONT, size, weight);
                    pen.line(&[(x, r.y + 6.0), (x, r.bottom() - 6.0)], 1.4, ink(c.text));
                }
                continue;
            }
            if what == Item::Redeem {
                let ready = !slip.text.is_empty() && slip.came != Some(Came::Asking);
                pen.round_box(r, 13.0, ink(if ready { YARN } else { c.track }));
                if at {
                    pen.round_edge(r, 13.0, 1.2, Ink(c.dim, 0.7));
                }
                pen.text(name, r, FONT, 12.5, 650, Align::Center, ink(if ready { 0x2b211a } else { c.dim }));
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
/// What came of a code, in a few words: there is not much room.
fn answer(came: Came, vi: bool) -> String {
    let t = |en: &str, viet: &str| if vi { viet.to_string() } else { en.to_string() };
    match came {
        Came::Asking => t("Checking…", "Đang kiểm tra…"),
        Came::Bunny => t("Bunny Cat unlocked", "Đã mở Mèo thỏ"),
        Came::Coins(_, n) => t(&format!("{n} coins for you"), &format!("Nhận được {n} xu")),
        Came::Wrong => t("Wrong code", "Code không đúng"),
        Came::Twice => t("Already redeemed", "Bạn nhận code này rồi"),
        Came::Gone => t("All used up", "Code đã hết lượt"),
        Came::Late => t("Code expired", "Code đã hết hạn"),
        Came::Newer => t("Update Catio first", "Cần cập nhật Catio"),
        Came::Slow => t("Try again in an hour", "Thử lại sau 1 tiếng"),
        Came::Silent => t("No connection", "Không có mạng"),
        Came::Broken => t("Try again later", "Lỗi, thử lại sau"),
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
        Item::Figure => ("Figure", "Dáng mèo"),
        Item::Lang(Lang::Vi) => ("Tiếng Việt", "Tiếng Việt"),
        Item::Lang(Lang::En) => ("English", "English"),
        Item::Nest => ("Cushion in its corner", "Ổ nệm ở góc ngồi"),
        Item::Autostart => ("Start with Windows", "Mở cùng Windows"),
        Item::Guide => ("See the guide again", "Xem lại hướng dẫn"),
        Item::Update => ("New versions", "Bản mới"),
        Item::Code => ("Gift code", "Code quà"),
        Item::Redeem => ("Redeem", "Nhận"),
        Item::Care => ("Look after the cat", "Chế độ nuôi mèo"),
    };
    if vi {
        viet
    } else {
        en
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_changes_what_it_says_and_nothing_twice() {
        let c = Config::default();
        let p = Prefs::of(&c);
        assert_eq!((p.to(Item::Nest), p.to(Item::Right(false))), (Do::Nest(false), Do::Right(false)));
        assert_eq!((p.to(Item::Care), Prefs::of(&Config { care: false, ..c }).to(Item::Care)), (Do::Care(false), Do::Care(true)));
        // Of every choice exactly one is on.
        for of in &choices()[1..] {
            assert_eq!(of.iter().filter(|i| p.on(**i, true)).count(), 1, "{of:?}");
        }
        // No two of them lie on one another.
        let all = spots(0.0, 0.0, 300.0);
        assert!(all.iter().enumerate().all(|(i, a)| all[i + 1..].iter().all(|b| a.0.right() <= b.0.x || b.0.right() <= a.0.x || a.0.bottom() <= b.0.y || b.0.bottom() <= a.0.y)));
        assert_eq!(choices().len() as f32, CHOICES);
        assert!(spots(0.0, 0.0, 300.0).iter().all(|s| s.0.right() <= 300.0 && s.0.bottom() <= high()));
    }
}
