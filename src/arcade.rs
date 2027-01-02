//! How the little games at the stove look. The rules are in `qte`. All six have the time above, the game in the middle and what you have below,
//! and green always says: now.
use crate::breed::{of, Who};
use crate::cat::{self, Look};
use crate::clock::TREAT;
use crate::coin;
use crate::dress::Outfit;
use crate::goods::{self, Good};
use crate::life::Fill;
use crate::pantry::Food;
use crate::figure::Figure;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, P};
use crate::pose::Act;
use crate::qte::{Game, Hit, Item, Mood, Prize, Qte, What, BEST, FALLS, HOLDS, MARK, MISS, POPS, WARNS};
use crate::room::{Colours, DARK, FONT, ICONS, YARN};
use crate::show::{self, Show};
use std::f32::consts::TAU;

const GOOD: u32 = 0x86b36b;
const RIGHT: u32 = 0x5f8f47;
const BAD: u32 = 0xe9785c;
/// The rail under the bag, and the ground on which the bowl stands, from the upper and the lower edge.
const RAIL: f32 = 84.0;
const GROUND: f32 = 10.0;
const BOWL: f32 = 1.9;
/// The surface of the water, and how deep the fish is at first and at last.
const WATER: f32 = 30.0;
const DEEP: (f32, f32) = (132.0, 84.0);

/// Whoever looks on.
#[derive(Clone, Copy)]
pub struct Fan {
    pub who: Who,
    pub shape: f32,
    pub figure: Figure,
    pub mop: f32,
    pub young: f32,
    pub wear: Outfit,
}

/// The one button, below the field.
pub const BUTTON: f32 = 42.0;
pub fn button(r: Box2) -> Box2 {
    bx(r.x, r.bottom() + 8.0, r.w, BUTTON)
}
/// What it does right now, and whether this is the moment to let go of it.
fn verb(q: &Qte, vi: bool) -> (&'static str, bool) {
    let ((en, viet), now) = match &q.game {
        _ if q.over() => (("Cook more", "Nấu tiếp"), false),
        Game::Pour { .. } => (("Pour", "Đổ"), false),
        Game::Sort { .. } => (("Take", "Lấy"), false),
        Game::Open { .. } => (("Cut", "Cắt"), false),
        Game::Pull { held: false, .. } => (("Hold to pull", "Giữ để kéo"), false),
        Game::Pull { pull, green, wide, .. } if (pull - green).abs() <= *wide => (("Let go!", "Thả!"), true),
        Game::Pull { .. } => (("Pulling…", "Đang kéo…"), false),
        Game::Bite { .. } => (("Pull up", "Giật"), false),
        Game::Leap { .. } => (("Catch", "Hứng"), false),
    };
    (if vi { viet } else { en }, now)
}
/// `over`: the pointer is on it. `down`: it is pressed.
pub fn press(pen: &Pen, q: &Qte, r: Box2, over: bool, down: bool, vi: bool) {
    let (word, now) = verb(q, vi);
    let (face, edge, front) = if now { (RIGHT, 0x456c32, 0xffffff) } else { (if over { 0xffc95c } else { YARN }, 0xb97f1e, 0x2b2119) };
    let sinks = if down { 3.0 } else { 0.0 };
    pen.round_box(bx(r.x, r.y + 4.0, r.w, r.h - 4.0), 13.0, ink(edge));
    let b = bx(r.x, r.y + sinks, r.w, r.h - 4.0);
    pen.round_box(b, 13.0, ink(face));
    pen.text(word, bx(b.x, b.y - 1.0, b.w, b.h), FONT, 16.0, 700, Align::Center, ink(front));
}

/// What to do. It begins with what is written on the button.
pub fn task(f: Food, vi: bool) -> &'static str {
    let (en, viet) = match f {
        Food::Kibble => ("Pour when the bag is in the green", "Đổ khi bao vào vùng xanh"),
        Food::Mix => ("Take the food, leave the cucumbers", "Lấy hạt và cá, bỏ dưa leo"),
        Food::Pate => ("Cut when the blade is in the green", "Cắt khi dao vào vùng xanh"),
        Food::Tuna => ("Hold to pull, let go in the green", "Giữ để kéo, thả ở vùng xanh"),
        Food::Mackerel => ("Pull at ! and never at ?", "Thấy ! thì giật, thấy ? thì đừng"),
        Food::Salmon => ("Catch it when it leaps into the net", "Hứng khi cá nhảy vào lưới"),
        // Nobody cooks these.
        Food::Milk | Food::Porridge => ("", ""),
    };
    if vi {
        viet
    } else {
        en
    }
}
/// `r` is where it is played. Below it there is room for what you have. `ready` is the time until it begins, `t` a clock, `over` since when it is over.
#[allow(clippy::too_many_arguments)]
pub fn paint(pen: &Pen, c: &Colours, q: &Qte, r: Box2, ready: f32, over: f32, t: f32, fan: Fan, dark: bool, vi: bool) {
    let say = |en: &'static str, viet: &'static str| if vi { viet } else { en };
    if matches!(q.game, Game::Bite { .. }) && !q.over() {
        show::still(pen, Show::Pond { dark }, r.x + r.w / 2.0, r.y + r.h / 2.0, 1.0);
    } else {
        pen.round_box(r, 14.0, ink(c.track));
    }
    portions(pen, c, q, bx(r.x + 4.0, r.bottom() + BUTTON + 16.0, r.w - 8.0, 30.0));
    if q.over() {
        return result(pen, c, q, r, over, t, fan, dark, vi);
    }
    // Where to look when something happens.
    let at = match &q.game {
        Game::Pour { .. } => pour(pen, c, q, r, t),
        Game::Open { .. } => tin(pen, c, q, r, t),
        Game::Bite { .. } => pond(pen, c, q, r, t, dark),
        Game::Sort { .. } => belt(pen, c, q, r, t),
        Game::Pull { .. } => tab(pen, c, q, r, t),
        Game::Leap { .. } => leap(pen, c, q, r, t, dark),
    };
    // The time that is left. It is red while something is taken away from it, and at the end.
    let lost = q.pops.iter().any(|p| p.hit == Hit::Miss && p.age < 0.45);
    let all = bx(r.x + 30.0, r.y + 11.0, r.w - 42.0, 5.0);
    let back = if matches!(q.game, Game::Bite { .. } | Game::Leap { .. }) { c.card } else { faint(c) };
    pen.text("\u{E916}", bx(r.x + 9.0, r.y + 5.0, 17.0, 17.0), ICONS, 12.0, 400, Align::Center, ink(if lost { BAD } else { c.text }));
    pen.round_box(all, 2.5, ink(back));
    pen.round_box(bx(all.x, all.y, (all.w * q.left / q.all).max(5.0), all.h), 2.5, ink(if lost || q.left < 3.0 { BAD } else { c.dim }));
    for p in &q.pops {
        let (word, paint) = match p.hit {
            Hit::Best => (say("Perfect, twice as much", "Chuẩn, gấp đôi").to_string(), RIGHT),
            Hit::Good => continue,
            Hit::Late => (say("Too late", "Trễ rồi").to_string(), 0x7d6a58),
            Hit::Miss => (if vi { format!("Trượt, mất {MISS} giây") } else { format!("Missed, {MISS} second less") }, 0xb9502f),
        };
        let there = ((POPS - p.age) * 6.0).min(1.0);
        sign(pen, &word, at.0, at.1 - 10.0 * (p.age / POPS).sqrt(), r, 12.0, Ink(paint, there), Ink(0xffffff, there));
    }
    if ready > 0.0 {
        let there = (ready * 6.0).min(1.0);
        let (what, how) = (task(q.food, vi), say("The button below, or the space bar", "Nút bên dưới, hoặc phím cách"));
        let w = pen.wide(what, FONT, 14.0, 650).max(pen.wide(how, FONT, 12.0, 400)) + 36.0;
        let b = bx(r.x + (r.w - w) / 2.0, r.y + r.h / 2.0 - 27.0, w, 54.0);
        pen.round_box(bx(b.x - 1.0, b.y - 1.0, b.w + 2.0, b.h + 2.0), 17.0, Ink(c.line, there));
        pen.round_box(b, 16.0, Ink(c.card, there));
        pen.text(what, bx(b.x, b.y + 6.0, b.w, 22.0), FONT, 14.0, 650, Align::Center, Ink(c.text, there));
        pen.text(how, bx(b.x, b.y + 27.0, b.w, 20.0), FONT, 12.0, 400, Align::Center, Ink(c.dim, there));
    }
}
/// What runs along the field, light or dark, so that it can be told from it.
fn faint(c: &Colours) -> u32 {
    if c.card == DARK.card {
        c.knob
    } else {
        c.line
    }
}
/// The good place on something straight, exactly as large as it counts: around `x`, `y`, and half as large as `far` to both sides.
fn green(pen: &Pen, x: f32, y: f32, far: (f32, f32)) {
    for (part, paint) in [(1.0, GOOD), (BEST, RIGHT)] {
        // Only the long side is measured, the other one is how thick it is.
        let (w, h) = if far.0 > far.1 { (far.0 * part, far.1) } else { (far.0, far.1 * part) };
        pen.round_box(bx(x - w, y - h, 2.0 * w, 2.0 * h), 3.0_f32.min(w).min(h), ink(paint));
    }
}
/// A few words on a ground of their own, inside of `r`.
#[allow(clippy::too_many_arguments)]
fn sign(pen: &Pen, s: &str, x: f32, y: f32, r: Box2, size: f32, back: Ink, front: Ink) {
    let w = pen.wide(s, FONT, size, 650) + 20.0;
    let b = bx((x - w / 2.0).clamp(r.x + 6.0, r.right() - w - 6.0), y - size, w, 2.0 * size);
    pen.round_box(b, size, back);
    pen.text(s, bx(b.x, b.y - 0.5, b.w, b.h), FONT, size, 650, Align::Center, front);
}
/// How far it is, and what there is on the way: a portion at each of its steps, and the coin at the last one.
fn portions(pen: &Pen, c: &Colours, q: &Qte, r: Box2) {
    let steps = q.steps();
    let most = steps[steps.len() - 1] as f32;
    let y = r.y + r.h / 2.0;
    let all = bx(r.x, y - 4.0, r.w - 15.0, 8.0);
    pen.round_box(all, 4.0, ink(c.track));
    let part = (q.got() as f32 / most).min(1.0);
    if part > 0.0 {
        pen.round_box(bx(all.x, all.y, (all.w * part).max(8.0), all.h), 4.0, ink(YARN));
    }
    for s in steps {
        let (x, has) = (all.x + all.w * *s as f32 / most, q.got() >= *s);
        pen.oval(x, y, 15.0, 15.0, ink(if has { YARN } else { c.track }));
        pen.oval(x, y, 13.0, 13.0, ink(c.card));
        goods::paint(pen, Good::of(q.food), x, y + 8.0, 0.5, if has { 1.0 } else { 0.35 });
    }
    if q.prize != Prize::None {
        coin::one(pen, all.right() - 11.0, y - 11.0, 6.0);
    }
}

fn sparks(pen: &Pen, x: f32, y: f32, age: f32, hit: Hit) {
    let part = age / POPS;
    let (n, much) = if hit == Hit::Best { (11, 1.35) } else { (7, 1.0) };
    for i in 0..n {
        let (s, k) = (i as f32 / n as f32 * TAU + 0.3).sin_cos();
        let far = (8.0 + 22.0 * (1.0 - (1.0 - part).powi(2))) * much;
        let size = 2.8 * (1.0 - part) * much;
        pen.oval(x + k * far, y + s * far, size, size, ink(if matches!(hit, Hit::Good | Hit::Best) { YARN } else { BAD }));
    }
}

/// The bag above, the bowl below, and between them the rail that says when.
fn pour(pen: &Pen, c: &Colours, q: &Qte, r: Box2, t: f32) -> P {
    let Game::Pour { bag, bowl, wide, falls, .. } = q.game else { return (0.0, 0.0) };
    let x = |v: f32| r.x + v * r.w;
    let (rail, ground) = (r.y + RAIL, r.bottom() - GROUND);
    let inside = (bag - bowl).abs() <= wide;
    pen.line(&[(x(0.04), rail), (x(0.96), rail)], 7.0, ink(faint(c)));
    green(pen, x(bowl), rail, (wide * r.w, if inside { 6.0 } else { 4.0 }));
    // The bowl gives a little when something falls in.
    let hit = q.pops.iter().filter(|p| p.hit != Hit::Miss).map(|p| p.age).fold(1.0, f32::min);
    let dip = (-hit * 9.0).exp() * (hit * 24.0).sin() * 3.0;
    let most = q.steps()[q.steps().len() - 1] as f32;
    let part = (q.got() as f32 / most).min(1.0);
    let rim = ground - 24.0;
    if let Some((age, worth)) = falls {
        let much = if worth == 2 { 9 } else { 6 };
        for i in 0..much {
            let f = i as f32;
            let p = ((age / FALLS) * 1.35 - f / much as f32 * 0.35).clamp(0.0, 1.0);
            if p <= 0.0 {
                continue;
            }
            // Beside the bowl it goes down to the ground.
            let end = if worth > 0 { rim } else { ground - 4.0 };
            let (px, py) = (x(bag) + ((f * 2.4).sin() * 11.0), rail + 6.0 + (end - rail - 6.0) * p * p);
            let turn = f * 1.7 + t * 5.0;
            if q.food == Food::Mix && i % 3 == 1 {
                show::moving(pen, Show::Minnow, px, py, 0.6, 1.0, turn.sin() * 0.4, 1.0);
            } else {
                show::moving(pen, Show::Bit(i % 3), px, py, 0.95, 1.0, turn, 1.0);
            }
        }
    }
    goods::bowl(pen, Fill::Food(q.food), (part + 0.06) * (part > 0.0) as u8 as f32, x(bowl), ground + dip, BOWL);
    // The point below the bag is where it pours.
    let tilt = falls.map_or(0.0, |f| (f.0 / FALLS * std::f32::consts::PI).sin() * 5.0);
    let tip = rail - 6.0;
    pen.fill(&[(x(bag) - 6.0, tip - 7.0), (x(bag) + 6.0, tip - 7.0), (x(bag), tip)], ink(c.text));
    goods::paint(pen, Good::of(q.food), x(bag), tip - 9.0 + tilt * 0.6, 1.15, 1.0);
    q.pops.iter().for_each(|p| sparks(pen, x(p.x), if p.hit == Hit::Miss { ground - 6.0 } else { rim }, p.age, p.hit));
    (x(q.pops.last().map_or(0.5, |p| p.x)), rail + 24.0)
}

/// A part of a circle, in turns from the top.
fn round(x: f32, y: f32, r: f32, from: f32, to: f32) -> Vec<P> {
    let n = (((to - from).abs() * 72.0) as usize).max(6);
    (0..=n).map(|i| (from + (to - from) * i as f32 / n as f32) * TAU).map(|a| (x + a.sin() * r, y - a.cos() * r)).collect()
}
fn tin(pen: &Pen, c: &Colours, q: &Qte, r: Box2, t: f32) -> P {
    let Game::Open { at, green, wide, cuts, .. } = q.game else { return (0.0, 0.0) };
    let miss = q.pops.iter().filter(|p| p.hit == Hit::Miss).map(|p| p.age).fold(1.0, f32::min);
    let (x, y) = (r.x + r.w / 2.0 + (t * 60.0).sin() * 4.0 * (-miss * 9.0).exp(), r.y + r.h / 2.0 + 9.0);
    let ring = 67.0;
    pen.haze(x, y + 5.0, 64.0, 64.0, Ink(0x000000, 0.30));
    show::moving(pen, Show::Tin { tuna: q.food == Food::Tuna }, x, y, 0.97, 1.0, 0.0, 1.0);
    // The lid goes back from right to left.
    let most = q.steps()[q.steps().len() - 1];
    show::moving(pen, Show::Lid((cuts.min(most) * 12 / most) as u8), x, y, 0.97, 1.0, 0.0, 1.0);
    // The blade goes around it.
    pen.edge(&round(x, y, ring, 0.0, 1.0)[1..], 9.0, ink(faint(c)));
    let (s, k) = (at * TAU).sin_cos();
    if q.full.is_none() {
        let inside = ((at - green + 0.5).rem_euclid(1.0) - 0.5).abs() <= wide;
        let w = if inside { 13.0 } else { 9.0 };
        // Without its round ends it is exactly as large as it counts.
        let end = w / 2.0 / (TAU * ring);
        pen.line(&round(x, y, ring, green - wide + end, green + wide - end), w, ink(GOOD));
        pen.line(&round(x, y, ring, green - wide * BEST + end, green + wide * BEST - end), w, ink(RIGHT));
        // Its wheel runs along the rim of the tin, and the line on its handle says where it is.
        show::moving(pen, Show::Cutter, x + s * (ring - 5.0), y - k * (ring - 5.0), 1.0, 1.0, at * TAU, 1.0);
    }
    for p in &q.pops {
        let (s, k) = (p.x * TAU).sin_cos();
        sparks(pen, x + s * ring, y - k * ring, p.age, p.hit);
    }
    (x, y + 8.0)
}

/// The fish at the hook, the float above it, and the sign that says when.
fn pond(pen: &Pen, c: &Colours, q: &Qte, r: Box2, t: f32, dark: bool) -> P {
    let Game::Bite { mood, next, wide, near, up, .. } = q.game else { return (0.0, 0.0) };
    let light = if dark { 0x44687a } else { 0xf2f9fb };
    let surface = r.y + WATER;
    let wave: Vec<P> = (0..=24).map(|i| i as f32 / 24.0).map(|p| (r.x + 10.0 + p * (r.w - 20.0), surface + (p * 22.0 + t * 2.0).sin() * 1.8)).collect();
    pen.line(&wave, 2.0, ink(light));
    for i in 0..6 {
        // Bubbles, each on its own way up.
        let go = (t * (0.10 + 0.03 * i as f32) + i as f32 * 0.37).fract();
        let from = r.x + 26.0 + (i as f32 * 0.618).fract() * (r.w - 52.0);
        // They come and go where nobody sees it.
        let there = (go * 8.0).min((1.0 - go) * 8.0).min(1.0);
        show::moving(pen, Show::Bubble, from + (t + i as f32).sin() * 3.0, r.bottom() - 10.0 - go * (r.h - WATER - 16.0), 0.62 + (i % 3) as f32 * 0.2, 1.0, 0.0, there);
    }
    let x = r.x + r.w / 2.0 + 14.0;
    let y = r.y + DEEP.0 + (DEEP.1 - DEEP.0) * up;
    // The float says it, too.
    let dip = match mood {
        Mood::Away => (t * 2.0).sin() * 1.2,
        Mood::Sniffs => 2.0 + (t * 22.0).sin() * 1.6,
        Mood::Bites => 9.0 + (t * 34.0).sin() * 1.6,
    };
    let hook = if mood == Mood::Bites { (t * 34.0).sin() * 2.0 } else { 0.0 };
    let float = surface + dip;
    let string = if dark { 0xb9a88c } else { 0x6f6250 };
    pen.line(&[(x, r.y + 1.0), (x, float - 7.0)], 1.3, ink(string));
    pen.line(&[(x, float + 5.0), (x + hook, y)], 1.3, ink(string));
    pen.oval(x, float, 6.0, 7.5, ink(0xffffff));
    pen.within(bx(x - 8.0, float - 9.0, 16.0, 9.0), |pen| pen.oval(x, float, 6.0, 7.5, ink(BAD)));
    pen.line(&[(x + hook, y - 1.0), (x + hook, y + 4.0), (x + hook - 3.0, y + 6.5), (x + hook - 6.0, y + 3.5)], 1.8, ink(if dark { 0xd8d2c8 } else { 0x4b4640 }));
    let far = (1.0 - near) * (62.0 + (t * 1.3).sin() * 20.0);
    let fish = (x - 25.0 - far + hook, y + 15.0 + (t * 5.0).sin() * 1.2 + (1.0 - near) * 8.0);
    goods::paint(pen, Good::of(q.food), fish.0, fish.1, 1.1, 1.0);
    if let Some(age) = q.full {
        // Into the net with it.
        let come = 1.0 - (1.0 - (age * 4.0).min(1.0)).powi(3);
        show::moving(pen, Show::Net, x - 25.0, y + 4.0 + (1.0 - come) * 60.0, 0.85, 1.0, 0.0, come);
        return (x, surface + 26.0);
    }
    let (sx, sy) = (x + 48.0, y - 10.0);
    match mood {
        Mood::Away => {}
        Mood::Sniffs => {
            pen.oval(sx, sy, 17.0, 17.0, ink(c.card));
            pen.text("?", bx(sx - 20.0, sy - 20.0, 40.0, 38.0), FONT, 20.0, 700, Align::Center, ink(c.dim));
        }
        Mood::Bites => {
            // As much of the ring as there is time.
            pen.oval(sx, sy, 24.0, 24.0, ink(c.card));
            pen.line(&round(sx, sy, 21.5, 0.0, (next / wide).clamp(0.02, 1.0)), 4.0, ink(RIGHT));
            pen.oval(sx, sy, 17.0, 17.0, ink(RIGHT));
            pen.text("!", bx(sx - 20.0, sy - 21.0, 40.0, 40.0), FONT, 25.0, 700, Align::Center, ink(0xffffff));
        }
    }
    q.pops.iter().filter(|p| p.hit != Hit::Late).for_each(|p| sparks(pen, x, y, p.age, p.hit));
    (x, surface + 26.0)
}

/// The belt with all that comes along, and below the mark the bowl.
fn belt(pen: &Pen, c: &Colours, q: &Qte, r: Box2, t: f32) -> P {
    let Game::Sort { items, wide, falls, .. } = &q.game else { return (0.0, 0.0) };
    let x = |v: f32| r.x + v * r.w;
    let (rail, ground) = (r.y + RAIL, r.bottom() - GROUND);
    let rim = ground - 24.0;
    let inside = items.iter().any(|i| i.what != What::Cucumber && (i.x - MARK).abs() <= *wide);
    pen.line(&[(r.x + 10.0, rail), (r.right() - 10.0, rail)], 8.0, ink(faint(c)));
    green(pen, x(MARK), rail, (wide * r.w, if inside { 6.5 } else { 4.5 }));
    let thing = |i: &Item, px: f32, py: f32, turn: f32| match i.what {
        What::Kibble => show::moving(pen, Show::Bit(0), px, py, 1.7, 1.0, turn, 1.0),
        What::Fish => show::moving(pen, Show::Minnow, px, py, 1.1, 1.0, turn, 1.0),
        What::Cucumber => show::moving(pen, Show::Cucumber, px, py, 1.15, 1.0, turn, 1.0),
    };
    // They come out of nowhere at the edges of the field.
    pen.within(r, |_| items.iter().for_each(|i| thing(i, x(i.x), rail - 17.0 + (t * 9.0 + i.x * 20.0).sin() * 0.8, 0.0)));
    if let Some((age, i)) = falls {
        let p = age / FALLS;
        thing(i, x(i.x) + (x(MARK) - x(i.x)) * p, rail - 17.0 + (rim - rail + 17.0) * p * p, p * 2.0);
    }
    let hit = q.pops.iter().filter(|p| p.hit != Hit::Miss).map(|p| (p.age - FALLS).abs()).fold(1.0, f32::min);
    let dip = (-hit * 9.0).exp() * (hit * 24.0).sin() * 3.0;
    let most = q.steps()[q.steps().len() - 1] as f32;
    let part = (q.got() as f32 / most).min(1.0);
    goods::bowl(pen, Fill::Food(q.food), (part + 0.06) * (part > 0.0) as u8 as f32, x(MARK), ground + dip, BOWL);
    q.pops.iter().for_each(|p| sparks(pen, x(MARK), rail - 14.0, p.age, p.hit));
    (x(MARK) + 96.0, rail + 34.0)
}

/// The tin that is pulled open by its ring, and beside it how hard you pull.
fn tab(pen: &Pen, c: &Colours, q: &Qte, r: Box2, t: f32) -> P {
    let Game::Pull { pull, held, green: good, wide, got, .. } = q.game else { return (0.0, 0.0) };
    let miss = q.pops.iter().filter(|p| p.hit == Hit::Miss).map(|p| p.age).fold(1.0, f32::min);
    // It trembles when that is a lot.
    let much = 4.0 * (-miss * 9.0).exp() + if held { 1.6 * pull * pull } else { 0.0 };
    let (x, y) = (r.x + r.w * 0.40 + (t * 60.0).sin() * much, r.y + r.h / 2.0 + 9.0);
    pen.haze(x, y + 5.0, 64.0, 64.0, Ink(0x000000, 0.30));
    show::moving(pen, Show::Tin { tuna: q.food == Food::Tuna }, x, y, 1.05, 1.0, 0.0, 1.0);
    // The lid follows the hand, and stays where it has got to.
    let most = q.steps()[q.steps().len() - 1] as f32;
    let open = ((got as f32 + pull * 1.5) / most).min(1.0);
    show::moving(pen, Show::Lid((open * 12.0).round() as u8), x, y, 1.05, 1.0, 0.0, 1.0);
    let (gx, low, high) = (r.x + r.w * 0.76, r.bottom() - 16.0, r.y + 34.0);
    let at = |v: f32| low + (high - low) * v;
    let inside = held && (pull - good).abs() <= wide;
    pen.round_box(bx(gx - 7.0, high, 14.0, low - high), 5.0, ink(faint(c)));
    // Up there it slips.
    pen.round_box(bx(gx - 7.0, high, 14.0, 6.0), 3.0, ink(BAD));
    green(pen, gx, at(good), (if inside { 10.0 } else { 7.5 }, wide * (low - high)));
    let y0 = at(pull);
    pen.line(&[(gx - 12.0, y0), (gx + 12.0, y0)], 3.0, ink(c.text));
    pen.fill(&[(gx - 12.0, y0), (gx - 21.0, y0 - 6.0), (gx - 21.0, y0 + 6.0)], ink(c.text));
    q.pops.iter().for_each(|p| sparks(pen, gx, at(p.x), p.age, p.hit));
    (x, y + 8.0)
}

/// The salmon leaps out of the water, and there hangs a net in its way.
fn leap(pen: &Pen, c: &Colours, q: &Qte, r: Box2, t: f32, dark: bool) -> P {
    let Game::Leap { wait, at, high, net, wide, had, .. } = q.game else { return (0.0, 0.0) };
    let surface = r.y + 134.0;
    let (sky, light) = if dark { (0x26343d, 0x6f93a5) } else { (0xe4f1f2, 0xffffff) };
    // The sky, and the water below it.
    pen.round_box(r, 14.0, ink(sky));
    pen.within(bx(r.x, surface, r.w, r.bottom() - surface), |pen| show::still(pen, Show::Pond { dark }, r.x + r.w / 2.0, r.y + r.h / 2.0, 1.0));
    let way = |p: f32, up: f32| (r.x + r.w * (0.14 + 0.72 * p), surface - up * 4.0 * p * (1.0 - p));
    const HIGH: f32 = 78.0;
    let part = |from: f32, to: f32| (0..=24).map(|i| way(from + (to - from) * i as f32 / 24.0, HIGH)).collect::<Vec<P>>();
    // The net, and the good part of the way right in it.
    let hangs = had.map_or(0.0, |a| (a / HOLDS * std::f32::consts::PI).sin() * 6.0);
    let (nx, ny) = way(net, HIGH);
    pen.line(&part(0.0, 1.0), 2.0, Ink(faint(c), 0.6));
    show::moving(pen, Show::Net, nx, ny + 4.0 + hangs, 0.52, 1.0, 0.0, 1.0);
    let leaps = wait <= 0.0 && had.is_none();
    if had.is_none() && q.full.is_none() {
        let w = if leaps && high && (at - net).abs() <= wide { 10.0 } else { 6.0 };
        let end = w / 2.0 / (r.w * 0.72);
        pen.line(&part(net - wide + end, net + wide - end), w, ink(GOOD));
        pen.line(&part(net - wide * BEST + end, net + wide * BEST - end), w, ink(RIGHT));
    }
    let drops = |x: f32, age: f32| {
        for i in 0..5 {
            let side = i as f32 - 2.0;
            let y = surface - (26.0 - side.abs() * 5.0) * 4.0 * age * (1.0 - age);
            pen.oval(x + side * (5.0 + 14.0 * age), y, 2.4, 2.4, Ink(light, 1.0 - age * 0.6));
        }
    };
    if had.is_some() {
        goods::turned(pen, Good::of(q.food), nx, ny + 5.0 + hangs, 1.0, 0.0);
    } else if leaps {
        let up = if high { HIGH } else { 34.0 };
        let (a, b) = (way(at - 0.01, up), way(at + 0.01, up));
        pen.within(bx(r.x, r.y, r.w, surface - r.y), |pen| goods::turned(pen, Good::of(q.food), way(at, up).0, way(at, up).1, 1.1, (b.1 - a.1).atan2(b.0 - a.0)));
        if at < 0.3 {
            drops(way(0.0, up).0, at / 0.3);
        }
        if at > 0.93 {
            drops(way(1.0, up).0, (at - 0.93) / 0.07 * 0.3);
        }
    } else if wait < WARNS {
        // Something moves down there.
        let grows = 1.0 - wait / WARNS;
        pen.oval(way(0.0, 0.0).0, surface + 8.0, 10.0 + 14.0 * grows, 4.0, Ink(light, 0.7 * grows));
    }
    let wave: Vec<P> = (0..=24).map(|i| i as f32 / 24.0).map(|p| (r.x + p * r.w, surface + (p * 22.0 + t * 2.0).sin() * 1.8)).collect();
    pen.line(&wave, 2.5, ink(light));
    q.pops.iter().for_each(|p| sparks(pen, nx, ny, p.age, p.hit));
    (r.x + r.w / 2.0, surface - 14.0)
}

/// What came of it.
#[allow(clippy::too_many_arguments)]
fn result(pen: &Pen, c: &Colours, q: &Qte, r: Box2, over: f32, t: f32, fan: Fan, dark: bool, vi: bool) {
    let won = q.won.unwrap_or(0);
    let (x, ground) = (r.x + r.w * 0.3, r.bottom() - 26.0);
    if dark {
        pen.haze(x, ground - 46.0, 74.0, 66.0, Ink(0xd8c4ae, 0.22));
    }
    let paid = q.prize == Prize::Won;
    let act = if won > 0 || paid { Act::Cheer } else { Act::Sulk };
    pen.at(x, ground, 1.05, |pen| {
        cat::paint(pen, &Look { breed: of(fan.who), pose: of(fan.who).pose(act, over, t).aged(fan.young).built(fan.figure), t, face: 0.0, spin: 0.0, shadow: 0.7, behind: false, shape: fan.shape, mop: fan.mop, wear: fan.wear, keep: false })
    });
    let x = r.x + r.w * 0.7;
    let y = r.y + r.h / 2.0;
    // The coin has a line of its own.
    let tell = |y: f32| {
        coin::one(pen, x - 15.0, y, 9.0);
        pen.text(&format!("+{TREAT}"), bx(x, y - 14.0, 60.0, 28.0), FONT, 18.0, 650, Align::Left, ink(c.text));
    };
    let up = if paid { 20.0 } else { 0.0 };
    if won == 0 && (paid || q.spills) {
        if paid {
            tell(if q.spills { y - 14.0 } else { y });
        }
        if q.spills {
            pen.text(if vi { "Tủ lạnh đầy rồi" } else { "The fridge is full" }, bx(x - 80.0, if paid { y + 4.0 } else { y - 14.0 }, 160.0, 28.0), FONT, 13.0, 400, Align::Center, ink(c.dim));
        }
        return;
    }
    if paid {
        tell(y + 50.0);
    }
    if won == 0 {
        return pen.text(if vi { "Hụt mất rồi" } else { "It got away" }, bx(x - 80.0, r.y, 160.0, r.h), FONT, 15.0, 650, Align::Center, ink(c.text));
    }
    for i in 0..won {
        // One after the other.
        let come = ((over - i as f32 * 0.14) * 7.0).clamp(0.0, 1.0);
        let size = 0.9 + 0.25 * (come * std::f32::consts::PI).sin();
        goods::paint(pen, Good::of(q.food), x + (i as f32 - (won - 1) as f32 / 2.0) * 38.0, y + 14.0 - up, size, come);
    }
    pen.text(&format!("+{won}"), bx(x - 80.0, y + 20.0 - up, 160.0, 28.0), FONT, 18.0, 650, Align::Center, ink(c.text));
}
