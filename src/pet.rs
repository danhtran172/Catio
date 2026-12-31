//! All there is to know about the cat, on the other side of its card, and that side is a cat itself: it has the ears of yours, sits in the middle of what one
//! can measure, and its paw fills up the more it likes you. Three columns tell how full it is, how much it has drunk and how agile it is. Its photographs hang on threads, on a card of their own.
use crate::breed::{of, Coat, Ears, Who, BREEDS};
use crate::card::Now;
use crate::cat::{self, Look};
use crate::clock::{DROWSY, FASTER, HUNGRY, RIPE, THIRSTY};
use crate::diary::{age, exactly, kilos, youth, Photo};
use crate::dress::Outfit;
use crate::glyphs::{self, Glyph};
use crate::mind::Nature;
use crate::paw;
use crate::pen::{bx, hull, ink, Align, Box2, Ink, Pen, P};
use crate::pose::Act;
use crate::room::{Colours, FONT, YARN};

#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    /// What it is and what it is like, in one line.
    about: String,
    trend: i32,
    /// So old that nobody counts any more.
    ripe: bool,
    /// Minutes until it is grown up, if it is not.
    grows: Option<(bool, u32)>,
    /// On the left of the cat: its weight and its age, each with what it is about.
    stats: [(String, &'static str); 2],
    /// How full it is, how much it has drunk and how agile it is, of 100.
    needs: [u32; 3],
    /// How sleepy it is, of 100. Asleep that goes down.
    sleepy: u32,
    asleep: bool,
    /// What it says, and whether it asks for something.
    says: String,
    asks: bool,
    level: String,
    together: String,
    points: u32,
    /// You look after it. If not, all of this stands still.
    raised: bool,
}
/// The ears stand on the card, and everything else is below them.
pub const EARS: f32 = 31.0;
pub const WIDE: f32 = 392.0;
const EDGE: f32 = 20.0;
/// The cat sits in front of a round window. Its weight and age are on its left, and the three columns on its right.
const DISC: (f32, f32, f32) = (WIDE / 2.0, EARS + 130.0, 50.0);
const SAYS: Box2 = bx(EDGE, EARS + 194.0, WIDE - 2.0 * EDGE, 27.0);
/// Its paw, and beside it what that means.
const BOND: Box2 = bx(EDGE, EARS + 236.0, WIDE - 2.0 * EDGE, 44.0);
/// The three columns: what it has eaten, what it has drunk, and how agile it is. Each has its colour, on the light card and on the dark one.
const COLUMN: (f32, f32) = (26.0, 96.0);
const BETWEEN: f32 = 9.0;
pub const FULL: [u32; 2] = [0xb0721e, 0xba7c2c];
pub const WET: [u32; 2] = [0x2f78ad, 0x4088b4];
pub const AGILE: [u32; 2] = [0x94508a, 0xa0649a];
/// What runs low is red, and that too is deeper on the dark card.
const LOW: [u32; 2] = [paw::ASKS, 0xcf5a48];
/// The moon is up as long as it is this sleepy, of 100, at the right of its paw: before it goes to bed, and in its sleep until it has slept most of that off.
pub const SLEEPY: u32 = 50;
const NIGHT: [u32; 2] = [0x5f6cc0, 0x7480cc];
const MOON: (f32, f32, f32) = (BOND.x + BOND.w - 21.0, BOND.y + BOND.h / 2.0, 17.0);
/// Where one takes hold of the cat to turn it round, and how far the hand goes for once round.
pub const TURNS: Box2 = bx(DISC.0 - DISC.2, DISC.1 - DISC.2 - 8.0, 2.0 * DISC.2, 2.0 * DISC.2 + 8.0);
pub const ROUND: f32 = 260.0;
/// What it can be told to do, in one slim row.
pub const ACTIONS: Box2 = bx(EDGE, EARS + 296.0, WIDE - 2.0 * EDGE, 34.0);
pub const HIGH: f32 = EARS + 348.0;
/// Its name goes here, and the way to the photographs and back beside it.
pub const TITLE: Box2 = bx(12.0, EARS + 12.0, WIDE - 104.0, 30.0);
pub const PHOTOS: Box2 = bx(WIDE - 84.0, EARS + 10.0, 34.0, 34.0);
pub const BACK: Box2 = bx(WIDE - 48.0, EARS + 10.0, 34.0, 34.0);
/// How many photographs hang on one thread, on how many threads, where the first of them is, and how large they are.
const ROW: usize = 3;
const ROWS: usize = 2;
const THREAD: f32 = 58.0;
const DOWN: f32 = 126.0;
const SHOT: (f32, f32) = (110.0, 102.0);
pub const ALBUM: (f32, f32) = (WIDE, THREAD + DOWN * ROWS as f32 + 22.0);
/// So many cards the album has, and there is always one.
pub fn pages(photos: usize) -> usize {
    photos.div_ceil(ROW * ROWS).max(1)
}
/// The photographs on this one, from the last one back.
pub fn page(photos: &[Photo], at: usize) -> Vec<Photo> {
    photos.iter().rev().skip(at * ROW * ROWS).take(ROW * ROWS).copied().collect()
}
const BEANS: u32 = 0xe8848f;

/// A number as one writes it there, without a zero behind the point.
fn number(v: f32, vi: bool) -> String {
    let s = format!("{v:.1}");
    let s = s.strip_suffix(".0").unwrap_or(&s);
    if vi {
        s.replace('.', ",")
    } else {
        s.into()
    }
}
/// The two things that one notices most about it.
fn nature(n: Nature, vi: bool) -> String {
    let words = [
        (n.lazy, ("lively", "năng động"), ("lazy", "lười")),
        (n.playful, ("earnest", "điềm đạm"), ("playful", "ham chơi")),
        (n.fond, ("likes to be alone", "thích ở một mình"), ("likes company", "quấn người")),
        (n.nosy, ("settled", "thích chỗ quen"), ("curious", "tò mò")),
    ];
    let mut all: Vec<_> = words.into_iter().filter(|w| w.0.abs() > 0.15).collect();
    all.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    let said: Vec<&str> = all.iter().take(2).map(|w| if w.0 < 0.0 { w.1 } else { w.2 }).map(|w| if vi { w.1 } else { w.0 }).collect();
    let said = if said.is_empty() { String::from(if vi { "dễ tính" } else { "easy-going" }) } else { said.join(", ") };
    large(&said)
}
/// What it says in one row, or in two if it is `long`: they part behind the comma that is nearest to the middle.
fn rows(s: &str, long: bool) -> Vec<&str> {
    let at = s.match_indices(", ").map(|m| m.0 + 1).min_by_key(|i| i.abs_diff(s.len() / 2)).filter(|_| long);
    at.map_or(vec![s], |i| vec![&s[..i], &s[i + 1..]])
}
/// With a large first letter.
fn large(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
fn since(hours: f64, vi: bool) -> String {
    let of = |n: u32, one: &str| if vi || n == 1 { format!("{n} {one}") } else { format!("{n} {one}s") };
    if hours < 1.0 {
        of((hours * 60.0) as u32, if vi { "phút" } else { "minute" })
    } else {
        of(hours as u32, if vi { "giờ" } else { "hour" })
    }
}

impl Facts {
    fn moon(&self) -> bool {
        self.raised && self.sleepy >= SLEEPY
    }
    pub fn of(now: &Now) -> Facts {
        let vi = now.vi;
        let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
        let (b, f, d) = (&BREEDS[now.who.0], of(now.who), now.diary);
        let shape =
            [t("skinny", "dáng ốm nhom"), t("thin", "dáng gầy"), t("just right", "dáng vừa"), t("chubby", "dáng mũm mĩm"), t("a ball", "dáng mập ú")][(now.shape.round().max(0.0) as usize).min(4)];
        let days = if vi || now.days == 1 { format!("{} {}", now.days, t("day", "ngày")) } else { format!("{} days", now.days) };
        // Only what it has told you, and what one can see.
        let needs: Vec<&str> = [(now.wants[0], t("food", "đồ ăn")), (now.wants[1], t("water", "nước")), (now.mop > 0.45, t("the comb", "chải lông"))]
            .into_iter()
            .filter(|n| n.0)
            .map(|n| n.1)
            .collect();
        let asks = now.cfg.care && !needs.is_empty();
        let nature = nature(now.nature, vi);
        Facts {
            about: if vi { format!("{}, {}. {nature}", b.vi, f.vi.to_lowercase()) } else { format!("{}, {}. {nature}", b.en, f.en.to_lowercase()) },
            trend: if now.cfg.care { d.trend(now.fat) } else { 0 },
            ripe: d.months as u32 >= RIPE,
            grows: d.grows().map(|(kitten, s)| (kitten, (s / 60.0).ceil() as u32)),
            stats: [(format!("{} kg", number(kilos(b.id, now.fat, d.months), vi)), shape), (age(d.months as u32, vi), match d.grows() {
                Some((true, _)) => t("a kitten", "mèo con"),
                Some(_) => t("half grown", "mèo nhỡ"),
                None => t("cat age", "tuổi mèo"),
            })],
            needs: now.needs.map(|n| (n * 100.0).round().clamp(0.0, 100.0) as u32),
            sleepy: (now.sleepy * 100.0).round().clamp(0.0, 100.0) as u32,
            asleep: now.asleep,
            says: if asks {
                format!("{} {}", if f.hare() { t("Honk! Needs", "Ụt! Cần") } else { t("Meow! Needs", "Meo! Cần") }, needs.join(", "))
            } else if !now.cfg.care {
                t("Nobody has to look after it", "Đang tắt chế độ nuôi").into()
            } else if now.asleep {
                t("Zzz, asleep", "Khò khò, đang ngủ").into()
            } else if now.drowsy {
                t("Yaaawn, sleepy", "Oáp, buồn ngủ rồi").into()
            } else {
                if f.hare() { t("Click click, needs nothing", "Lách tách, không cần gì") } else { t("Purr, needs nothing", "Gừ gừ, không cần gì") }.into()
            },
            asks,
            level: large(now.level.name(vi)),
            together: format!("{days}, {} {}", since(d.hours(), vi), t("together", "bên nhau")),
            points: now.points as u32,
            raised: now.cfg.care,
        }
    }
}

/// One of the two beside the cat: a number, and below it what that is about.
fn stat(i: usize) -> Box2 {
    let wide = DISC.0 - DISC.2 - EDGE - 19.0;
    bx(EDGE, DISC.1 - 48.0 + i as f32 * 54.0, wide, 42.0)
}
fn column(i: usize) -> Box2 {
    bx(WIDE - EDGE - COLUMN.0 - (2 - i) as f32 * (COLUMN.0 + BETWEEN), DISC.1 - COLUMN.1 / 2.0, COLUMN.0, COLUMN.1)
}
fn moon() -> Box2 {
    bx(MOON.0 - MOON.2, MOON.1 - MOON.2, 2.0 * MOON.2, 2.0 * MOON.2)
}
fn shot(i: usize) -> Box2 {
    let gap = (WIDE - ROW as f32 * SHOT.0) / (ROW + 1) as f32;
    let x = gap + (i % ROW) as f32 * (SHOT.0 + gap);
    bx(x, sag(x + SHOT.0 / 2.0, i / ROW) + 5.0, SHOT.0, SHOT.1)
}
/// How low this thread hangs there.
fn sag(x: f32, row: usize) -> f32 {
    let u = x / WIDE * 2.0 - 1.0;
    THREAD + DOWN * row as f32 - 5.0 + 6.0 * (1.0 - u * u)
}
/// What there is to say about what lies there: where, its name, and a line. All of it from the corner of the card. Every number has a word about it,
/// but never why it weighs what it weighs.
pub fn hint(x: f32, y: f32, f: &Facts, vi: bool) -> Option<(Box2, String, String)> {
    let t = |en: &'static str, viet: &'static str| if vi { viet } else { en };
    let of = |r: Box2, what: &str, line: &str| Some((r, what.to_string(), line.to_string()));
    if SAYS.has(x, y) && !f.raised {
        return of(SAYS, t("Looking after it", "Chế độ nuôi"), t("Turn it on again in the settings", "Bật lại trong Cài đặt"));
    }
    if !f.raised {
        return None;
    }
    if let Some(i) = (0..3).find(|i| column(*i).has(x, y)) {
        let what = [t("Food", "No bụng"), t("Water", "Nước"), t("Agile", "Lanh lẹ")][i];
        // What it is good for: see `Cat::zeal`.
        let faster = ((FASTER - 1.0) * f.needs[2] as f32).round();
        let line = match i {
            0 => t("It asks for food below 40, and finds no coins once this is empty", "Dưới 40 mèo đòi ăn, cạn hết thì ngừng tìm xu").into(),
            1 => t("It asks for water below 40, and finds no coins once this is nearly empty", "Dưới 40 mèo đòi uống, gần cạn thì ngừng tìm xu").into(),
            _ if faster < 1.0 => t("Better food makes it find coins faster, up to one and a half times", "Cho ăn món ngon để mèo tìm xu nhanh hơn, tối đa gấp rưỡi").into(),
            _ if vi => format!("Mèo tìm xu nhanh hơn {faster}%"),
            _ => format!("It finds coins {faster}% faster"),
        };
        return of(column(i), &format!("{what}: {}/100", f.needs[i]), &line);
    }
    if f.moon() && moon().has(x, y) {
        let line = match f.sleepy {
            _ if f.asleep => t("Goes down while it sleeps", "Đang ngủ nên giảm dần"),
            s if s as f32 >= DROWSY * 100.0 => t("It wants no games now, and will go to bed soon", "Mèo hết muốn chơi, sắp đi ngủ"),
            71.. => t("Bedtime is near", "Sắp tới giờ ngủ rồi"),
            _ => t("It stays up for a while yet", "Mèo còn thức được một lúc nữa"),
        };
        return of(moon(), &format!("{}: {}/100", t("Sleepy", "Buồn ngủ"), f.sleepy), line);
    }
    if stat(0).has(x, y) {
        let line = match f.trend {
            1.. => t("Putting on weight", "Đang tăng cân"),
            0 => t("Keeps its weight", "Đang giữ cân"),
            _ => t("Losing weight", "Đang giảm cân"),
        };
        return of(stat(0), &format!("{}: {}", t("Weight", "Cân nặng"), f.stats[0].0), line);
    }
    if BOND.has(x, y) && x < MOON.0 - MOON.2 - 4.0 {
        return of(BOND, &format!("{}: {}/100", f.level, f.points), t("The fonder it is of you, the more coins it finds and the longer you can stroke it", "Càng thân, mèo càng siêng tìm xu và cho vuốt lâu hơn"));
    }
    if !stat(1).has(x, y) {
        return None;
    }
    let Some((kitten, left)) = f.grows else {
        return of(stat(1), &f.stats[1].0, t("Every hour together is a month of its life", "Mỗi giờ bên nhau là một tháng tuổi"));
    };
    let (is, next) = if kitten { (t("A kitten", "Mèo con"), t("Half grown", "mèo nhỡ")) } else { (t("Half grown", "Mèo nhỡ"), t("A cat", "mèo lớn")) };
    let line = match (left, vi) {
        (90.., true) => format!("Khoảng {} giờ nữa là thành {next}", (left + 30) / 60),
        (90.., _) => format!("{next} in about {} hours", (left + 30) / 60),
        (_, true) => format!("Khoảng {left} phút nữa là thành {next}"),
        _ => format!("{next} in about {left} minutes"),
    };
    of(stat(1), is, &line)
}

/// The ears of this cat on the upper edge of the card. Where they begin is not seen, but the tips of folded ones hang down over the edge.
pub fn ears(pen: &Pen, c: &Colours, who: Who) {
    let f = of(who);
    // One for each side, as they are on the cat.
    let coat = match f.coat {
        Coat::Points | Coat::Mitted | Coat::Van | Coat::Dutch => [f.mark; 2],
        Coat::Calico => [f.mark, f.light],
        Coat::Tortie | Coat::Cow => [f.mark, f.base],
        _ => [f.base; 2],
    };
    let above = bx(0.0, 0.0, WIDE, EARS + 0.5);
    for (side, fur) in [(-1.0, coat[0]), (1.0, coat[1])] {
        // From the middle of the ear outwards.
        let at = |x: f32, y: f32| (WIDE / 2.0 + side * (WIDE / 2.0 - 50.0 + x), EARS - y);
        let part = |all: &[(f32, f32, f32)]| hull(&all.iter().map(|q| (at(q.0, q.1).0, at(q.0, q.1).1, q.2)).collect::<Vec<_>>(), 72);
        let show = |pts: &[P], colour: u32| {
            pen.fill(pts, ink(colour));
            pen.edge(pts, 1.0, ink(c.line));
        };
        let foot = [(-26.0, -10.0, 5.0), (25.0, -10.0, 6.0)];
        if f.ears == Ears::Folded {
            // Round above, and the tip lies in front.
            show(&part(&[(-13.0, 5.0, 6.5), (13.0, 4.0, 7.5), (7.0, -5.0, 3.5)]), fur);
            pen.fill(&part(&[(-9.0, 1.5, 1.6), (12.0, 0.5, 2.0), (6.5, -4.0, 1.6)]), ink(mixed(fur, f.mark, 0.35)));
            continue;
        }
        pen.within(above, |pen| match f.ears {
            Ears::Curled => {
                // The tips bend back, all of it in one outline.
                let all = [part(&[foot[0], foot[1], (19.0, 6.0, 6.0), (11.0, 13.0, 6.0)]), part(&[(11.0, 13.0, 6.0), (5.0, 20.0, 4.4)]), part(&[(5.0, 20.0, 4.4), (-6.0, 22.5, 2.0)])];
                all.iter().for_each(|p| pen.edge(p, 2.0, ink(c.line)));
                all.iter().for_each(|p| pen.fill(p, ink(fur)));
                pen.fill(&part(&[(-13.0, -9.0, 3.0), (16.0, -9.0, 4.0), (12.0, 10.0, 3.0)]), ink(f.ear));
            }
            Ears::Long => {
                // As much of them as there is room for.
                show(&part(&[(-7.0, -10.0, 6.0), (9.0, -10.0, 6.0), (11.0, 12.0, 8.5), (12.0, 23.5, 5.5)]), fur);
                pen.fill(&part(&[(-1.0, -9.0, 3.0), (7.0, -9.0, 3.0), (11.0, 12.0, 4.2), (12.0, 21.0, 2.4)]), ink(f.ear));
            }
            _ => {
                let high = if f.ears == Ears::Large { 27.0 } else { 23.0 };
                if f.ears == Ears::Tufted {
                    for dx in [-2.5, 0.5, 3.5] {
                        pen.line(&[at(13.0, 21.0), at(13.0 + dx, 30.0)], 1.5, ink(f.mark));
                    }
                }
                show(&part(&[foot[0], foot[1], (20.0, 6.0, 6.0), (13.0, high, 3.0)]), fur);
                pen.fill(&part(&[(-13.0, -9.0, 3.0), (16.0, -9.0, 4.0), (14.0, 3.0, 4.0), (11.0, high - 8.0, 2.0)]), ink(f.ear));
            }
        });
    }
}

/// How full a paw is: first the toes, one after the other, then the pad. Every part is twenty points.
fn beans(pen: &Pen, c: &Colours, x: f32, y: f32, size: f32, points: u32) {
    paw::mark(pen, x, y, size, ink(c.track));
    let u = size / 18.0;
    let toes = [(-7.2, -0.8), (-2.8, -5.8), (2.8, -5.8), (7.2, -0.8)].map(|(dx, dy)| bx(x + (dx - 2.4) * u, y + (dy - 3.1) * u, 4.8 * u, 6.2 * u));
    for (i, r) in toes.into_iter().chain([bx(x - 5.8 * u, y - 1.9 * u, 11.6 * u, 10.0 * u)]).enumerate() {
        let part = ((points as f32 - i as f32 * 20.0) / 20.0).clamp(0.0, 1.0);
        if part > 0.0 {
            // Only this part of it, from the bottom up.
            pen.within(bx(r.x, r.bottom() - r.h * part, r.w, r.h * part), |pen| bean(pen, i, x, y, u));
        }
    }
}
/// One of the parts of such a paw alone, as `paw::mark` has it.
fn bean(pen: &Pen, i: usize, x: f32, y: f32, u: f32) {
    match [(-7.2, -0.8, 2.1), (-2.8, -5.8, 2.3), (2.8, -5.8, 2.3), (7.2, -0.8, 2.1)].get(i) {
        Some((dx, dy, r)) => pen.oval(x + dx * u, y + dy * u, r * u, r * 1.3 * u, ink(BEANS)),
        None => pen.fill(&hull(&[(x, y + 1.6 * u, 3.4 * u), (x - 2.8 * u, y + 5.0 * u, 2.9 * u), (x + 2.8 * u, y + 5.0 * u, 2.9 * u)], 40), ink(BEANS)),
    }
}
fn mixed(a: u32, b: u32, much: f32) -> u32 {
    let part = |s: u32| ((a >> s & 255) as f32 * (1.0 - much) + (b >> s & 255) as f32 * much).round() as u32;
    part(16) << 16 | part(8) << 8 | part(0)
}

/// The cat as it is in this photograph, or as it would be if one took it now.
fn sits(pen: &Pen, who: Who, p: &Photo, young: f32, spin: f32, x: f32, y: f32, size: f32) {
    let faces_you = matches!(p.act, Act::Sit | Act::Beg | Act::Wave | Act::Proud | Act::Yawn);
    let look = Look {
        breed: of(who),
        pose: of(who).pose(p.act, 0.4, 0.4).aged(young),
        t: 0.4,
        face: if faces_you { 0.0 } else { 1.0 },
        spin,
        shadow: 0.7,
        behind: false,
        shape: p.shape,
        mop: p.mop,
        wear: p.wear,
        keep: true,
    };
    pen.at(x, y, size, |pen| cat::paint(pen, &look));
}
/// Black and brown cats need some light behind them.
fn glow(pen: &Pen, r: Box2) {
    pen.haze(r.x + r.w / 2.0, r.y + r.h * 0.55, r.w * 0.52, r.h * 0.5, Ink(0xd8c4ae, 0.22));
}
/// As large as it fits.
fn fit(pen: &Pen, s: &str, size: f32, weight: u16, wide: f32) -> f32 {
    size * (wide / pen.wide(s, FONT, size, weight).max(1.0)).min(1.0)
}

/// The photographs of this page, each on its peg, and an empty frame for every one that is still to come.
pub fn album(pen: &Pen, c: &Colours, photos: &[Photo], who: Who, dark: bool, vi: bool, bright: u32) {
    for row in 0..ROWS {
        let thread: Vec<P> = (0..=16).map(|i| i as f32 / 16.0 * WIDE).map(|x| (x.clamp(1.0, WIDE - 1.0), sag(x, row))).collect();
        pen.line(&thread, 1.6, ink(YARN));
    }
    for i in 0..ROW * ROWS {
        let r = shot(i);
        let Some(p) = photos.get(i) else {
            pen.round_edge(bx(r.x + 0.5, r.y + 0.5, r.w - 1.0, r.h - 1.0), 6.0, 1.0, ink(c.line));
            paw::mark(pen, r.x + r.w / 2.0, r.y + r.h / 2.0, 20.0, ink(c.track));
            paw::mark(pen, r.x + r.w / 2.0, r.y - 1.0, 9.0, ink(c.line));
            continue;
        };
        pen.round_box(bx(r.x - 0.5, r.y + 1.0, r.w + 1.0, r.h + 0.5), 6.5, Ink(0x000000, 0.10));
        pen.round_box(r, 6.0, ink(if dark { c.line } else { c.knob }));
        let inner = bx(r.x + 5.0, r.y + 5.0, r.w - 10.0, r.h - 26.0);
        pen.round_box(inner, 3.5, ink(c.track));
        if dark {
            glow(pen, inner);
        }
        sits(pen, who, p, youth(p.month as f64), 0.0, r.x + r.w / 2.0, inner.bottom() - 4.0, 0.72);
        let when = exactly(p.month, vi);
        let size = fit(pen, &when, 11.5, 400, r.w - 9.0);
        pen.text(&when, bx(r.x + 2.0, r.bottom() - 20.0, r.w - 4.0, 18.0), FONT, size, 400, Align::Center, ink(if dark { c.text } else { c.dim }));
        // The peg is a small paw.
        paw::mark(pen, r.x + r.w / 2.0, r.y - 1.0, 10.0, ink(bright));
    }
    let foot = bx(EDGE, ALBUM.1 - 34.0, WIDE - 100.0, 24.0);
    pen.text(if vi { "Mỗi năm tuổi có thêm một tấm" } else { "One more for every year of its life" }, foot, FONT, 12.0, 400, Align::Left, ink(c.dim));
}

/// The corner of the card is at 0, 0. The name is written by the card itself. `spin`: how far you have turned the cat round.
#[allow(clippy::too_many_arguments)]
pub fn paint(pen: &Pen, c: &Colours, f: &Facts, who: Who, (shape, mop, young, spin): (f32, f32, f32, f32), wear: Outfit, dark: bool, bright: u32) {
    let line = |s: &str, r: Box2, size: f32, weight: u16, align: Align, colour: u32| pen.text(s, r, FONT, fit(pen, s, size, weight, r.w - 1.0), weight, align, ink(colour));

    line(&f.about, bx(EDGE, EARS + 42.0, WIDE - 2.0 * EDGE, 19.0), 12.5, 400, Align::Left, c.dim);

    let window = bx(DISC.0 - DISC.2, DISC.1 - DISC.2, 2.0 * DISC.2, 2.0 * DISC.2);
    pen.oval(DISC.0, DISC.1, DISC.2, DISC.2, ink(c.track));
    if dark {
        glow(pen, window);
    }
    for (i, (what, about)) in f.stats.iter().enumerate() {
        let r = stat(i);
        line(what, bx(r.x, r.y, r.w, 23.0), 16.5, 700, Align::Left, c.text);
        line(about, bx(r.x, r.y + 23.0, r.w, 18.0), 12.5, 400, Align::Left, mixed(c.dim, c.text, 0.35));
        if i == 0 && f.trend != 0 {
            // Up or down.
            let (at, y) = (r.x + pen.wide(what, FONT, 16.5, 700) + 11.0, r.y + 12.0);
            let s = -5.0 * f.trend as f32;
            pen.line(&[(at, y - s), (at, y + s)], 2.0, ink(bright));
            pen.line(&[(at - 3.8, y + s * 0.25), (at, y + s)], 2.0, ink(bright));
            pen.line(&[(at + 3.8, y + s * 0.25), (at, y + s)], 2.0, ink(bright));
        }
    }
    sits(pen, who, &Photo { month: 0, shape, mop, act: Act::Sit, wear }, young, spin, DISC.0, DISC.1 + 41.0, 1.15);

    // What it says comes from above.
    let rows = rows(&f.says, fit(pen, &f.says, 13.0, 600, SAYS.w - 28.0) < 11.0);
    let size = rows.iter().map(|s| fit(pen, s, if rows.len() > 1 { 11.5 } else { 13.0 }, 600, SAYS.w - 28.0)).fold(13.0, f32::min);
    let wide = rows.iter().map(|s| pen.wide(s, FONT, size, 600)).fold(0.0, f32::max) + 28.0;
    let says = bx((DISC.0 - wide / 2.0).min(SAYS.right() - wide).max(SAYS.x), SAYS.y, wide, if rows.len() > 1 { 36.0 } else { SAYS.h });
    let ground = ink(if f.asks { mixed(c.card, paw::ASKS, 0.3) } else { c.track });
    pen.fill(&hull(&[(DISC.0 - 5.0, says.y + 3.0, 1.0), (DISC.0 + 5.0, says.y + 3.0, 1.0), (DISC.0, says.y - 5.0, 0.8)], 24), ground);
    pen.round_box(says, SAYS.h / 2.0, ground);
    let high = (says.h - 4.0) / rows.len() as f32;
    for (i, s) in rows.iter().enumerate() {
        pen.text(s, bx(says.x, says.y + 2.0 + i as f32 * high, says.w, high), FONT, size, 600, Align::Center, ink(c.text));
    }

    for i in (0..3).filter(|_| f.raised) {
        // Full from the bottom up, like the paw, and red as soon as it would ask for it. Nobody asks to be agile.
        let (r, part) = (column(i), f.needs[i] as f32 / 100.0);
        let low = [HUNGRY, THIRSTY].get(i).is_some_and(|from| 1.0 - part >= *from);
        let paint = if low { LOW } else { [FULL, WET, AGILE][i] }[dark as usize];
        let top = r.bottom() - r.h * part;
        let icon = |pen: &Pen, colour: u32, back: u32| pen.at(r.x + r.w / 2.0, r.bottom() - 15.0, 0.88, |pen| glyphs::paint(pen, [Glyph::Food, Glyph::Water, Glyph::Track][i], 0.0, 0.0, colour, back));
        pen.round_box(r, 10.0, ink(c.track));
        icon(pen, c.dim, c.track);
        pen.within(bx(r.x, top, r.w, r.bottom() - top), |pen| {
            pen.round_box(r, 10.0, ink(paint));
            icon(pen, if dark { c.text } else { 0xffffff }, paint);
        });
    }

    if f.moon() {
        // The moon, as full as the cat is sleepy.
        let (r, paint) = (moon(), NIGHT[dark as usize]);
        let icon = |pen: &Pen, colour: u32, back: u32| pen.at(MOON.0, MOON.1, 0.95, |pen| glyphs::paint(pen, Glyph::Nap, 0.0, 0.0, colour, back));
        pen.oval(MOON.0, MOON.1, MOON.2, MOON.2, ink(c.track));
        icon(pen, c.dim, c.track);
        let high = r.h * f.sleepy as f32 / 100.0;
        pen.within(bx(r.x, r.bottom() - high, r.w, high), |pen| {
            pen.oval(MOON.0, MOON.1, MOON.2, MOON.2, ink(paint));
            icon(pen, if dark { c.text } else { 0xffffff }, paint);
        });
    }
    beans(pen, c, BOND.x + 22.0, BOND.y + BOND.h / 2.0 - 1.0, 41.0, f.points);
    let x = BOND.x + 58.0;
    pen.text(&f.level, bx(x, BOND.y + 1.0, 200.0, 22.0), FONT, 15.5, 650, Align::Left, ink(c.text));
    pen.text(&f.points.to_string(), bx(x + pen.wide(&f.level, FONT, 15.5, 650) + 7.0, BOND.y + 2.0, 40.0, 22.0), FONT, 13.5, 400, Align::Left, ink(c.dim));
    line(&f.together, bx(x, BOND.y + 23.0, MOON.0 - MOON.2 - 6.0 - x, 19.0), 12.5, 400, Align::Left, mixed(c.dim, c.text, 0.2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_told_in_a_few_words() {
        let n = Nature { lazy: 0.5, playful: -0.1, fond: -0.7, nosy: 0.2 };
        assert_eq!(nature(n, true), "Thích ở một mình, lười");
        assert_eq!(nature(Nature::default(), false), "Easy-going");
        assert_eq!((number(4.3, true), number(2.0, true), number(1.5, false)), ("4,3".into(), "2".into(), "1.5".into()));
        assert_eq!([0.5, 1.0, 30.2].map(|h| since(h, false)), ["30 minutes", "1 hour", "30 hours"]);
    }
    #[test]
    fn everything_on_it_has_its_place() {
        let places: Vec<Box2> = [TITLE, PHOTOS, BACK, SAYS, bx(BOND.x, BOND.y, MOON.0 - MOON.2 - 4.0 - BOND.x, BOND.h), moon(), ACTIONS].into_iter().chain((0..2).map(stat)).chain((0..3).map(column)).collect();
        let shots: Vec<Box2> = (0..ROW * ROWS).map(shot).collect();
        for (places, top, high) in [(places, EARS, HIGH), (shots, 46.0, ALBUM.1 - 24.0)] {
            for (i, a) in places.iter().enumerate() {
                assert!(a.x >= 0.0 && a.right() <= WIDE && a.y >= top && a.bottom() <= high - 8.0, "{i} {a:?}");
                for b in &places[i + 1..] {
                    assert!(a.right() <= b.x || b.right() <= a.x || a.bottom() <= b.y || b.bottom() <= a.y, "{a:?} {b:?}");
                }
            }
        }
        // Nothing is written across the cat.
        assert!((0..2).all(|i| stat(i).right() <= DISC.0 - DISC.2) && column(0).x >= DISC.0 + DISC.2);
    }
    #[test]
    fn every_photo_is_in_the_album_once() {
        let of = |n: u32| (12..12 + n).map(|month| Photo { month, shape: 2.0, mop: 0.0, act: Act::Sit, wear: crate::dress::BARE }).collect::<Vec<_>>();
        assert_eq!([0, 1, 6, 7, 13].map(pages), [1, 1, 1, 2, 3]);
        for n in [0, 1, 6, 7, 40] {
            let all = of(n);
            let seen: Vec<u32> = (0..pages(all.len())).flat_map(|i| page(&all, i)).map(|p| p.month).collect();
            // The last one comes first.
            assert_eq!(seen, (12..12 + n).rev().collect::<Vec<_>>());
        }
        assert!(page(&of(3), 5).is_empty());
    }
    #[test]
    fn it_says_what_each_thing_is() {
        let on = Facts {
            about: String::new(),
            trend: 0,
            grows: None,
            ripe: false,
            stats: std::array::from_fn(|_| (String::new(), "")),
            needs: [72, 30, 40],
            sleepy: 40,
            asleep: false,
            says: String::new(),
            asks: false,
            level: String::new(),
            together: String::new(),
            points: 47,
            raised: true,
        };
        let off = Facts { raised: false, ..on.clone() };
        let at = |r: Box2, x: f32, f: &Facts| hint(r.x + x, r.y + 5.0, f, false).map(|h| h.1);
        // Every number has a word about it, and one that grows says for how long.
        assert_eq!([stat(0), stat(1), BOND].map(|r| hint(r.x + 5.0, r.y + 5.0, &on, true).unwrap().2), ["Đang giữ cân", "Mỗi giờ bên nhau là một tháng tuổi", "Càng thân, mèo càng siêng tìm xu và cho vuốt lâu hơn"]);
        assert_eq!(hint(BOND.x + 90.0, BOND.y + 5.0, &on, false).unwrap().1, ": 47/100");
        assert_eq!(hint(5.0 + stat(0).x, 5.0 + stat(0).y, &Facts { trend: -1, ..on.clone() }, false).unwrap().2, "Losing weight");
        // The moon is only there for one that is sleepy, awake or not.
        let m = moon();
        let moon = |sleepy: u32, asleep: bool| hint(m.x + 5.0, m.y + 15.0, &Facts { sleepy, asleep, ..on.clone() }, false).map(|h| (h.1, h.2));
        assert_eq!([(49, false), (49, true)].map(|(s, a)| moon(s, a)), [None, None]);
        assert_eq!(moon(50, false), Some(("Sleepy: 50/100".into(), "It stays up for a while yet".into())));
        assert_eq!(moon(71, false).unwrap().1, "Bedtime is near");
        assert_eq!(moon(90, false).unwrap().1, "It wants no games now, and will go to bed soon");
        assert_eq!([50, 83].map(|s| moon(s, true).unwrap()), [50, 83].map(|s| (format!("Sleepy: {s}/100"), "Goes down while it sleeps".into())));
        assert_eq!(hint(m.x + 5.0, m.y + 15.0, &Facts { sleepy: 90, ..off.clone() }, false), None);
        let small = Facts { grows: Some((true, 150)), ..on.clone() };
        let half = Facts { grows: Some((false, 40)), ..on.clone() };
        let r = stat(1);
        assert_eq!([(&small, true), (&small, false), (&half, true), (&half, false)].map(|(f, vi)| hint(r.x + 5.0, r.y + 5.0, f, vi).unwrap().2), [
            "Khoảng 3 giờ nữa là thành mèo nhỡ",
            "Half grown in about 3 hours",
            "Khoảng 40 phút nữa là thành mèo lớn",
            "A cat in about 40 minutes",
        ]);
        assert_eq!(at(stat(1), 5.0, &small).as_deref(), Some("A kitten"));
        assert_eq!(at(stat(1), 5.0, &Facts { raised: false, ..small }), None);
        // The columns tell how much there is, and are only there if you look after it.
        assert_eq!((at(column(0), 5.0, &on).as_deref(), at(column(1), 5.0, &on).as_deref(), at(column(0), 5.0, &off)), (Some("Food: 72/100"), Some("Water: 30/100"), None));
        assert_eq!(at(column(2), 5.0, &on).as_deref(), Some("Agile: 40/100"));
        // And what that is good for.
        let agile = |n: u32| hint(column(2).x + 5.0, column(2).y + 5.0, &Facts { needs: [72, 30, n], ..on.clone() }, true).unwrap().2;
        assert_eq!([0, 40, 100].map(agile), ["Cho ăn món ngon để mèo tìm xu nhanh hơn, tối đa gấp rưỡi", "Mèo tìm xu nhanh hơn 20%", "Mèo tìm xu nhanh hơn 50%"]);
        assert_eq!(rows("Needs food, water, the comb", true), ["Needs food,", "water, the comb"]);
        assert_eq!((rows("Needs food, water", false).len(), rows("Purr", true).len()), (1, 1));
        // What speaks for itself says nothing, unless nobody looks after it.
        assert_eq!(at(SAYS, 90.0, &on), None);
        assert_eq!(at(SAYS, 90.0, &off).as_deref(), Some("Looking after it"));
        assert_eq!(hint(DISC.0, DISC.1, &on, false), None);
    }
}
