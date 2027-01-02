//! The card of the cat, which the paw opens: who it is, and everything you do with it. From there it goes on to what is in the fridge, what the stove
//! can make of it, and the little game that goes with cooking. It looks like the other cards.
use crate::arcade::{self, Fan};
use crate::aside::{self, Aside, Note};
use crate::bond::Level;
use crate::breed::{of, Fur, Who, BREEDS};
use crate::cat::{self, Look};
use crate::clock::{ADULT, BORN, DISHES, GOES, MONTH, WATER, WEANED};
use crate::coin;
use crate::config::Config;
use crate::diary::{tall, Diary, Photo};
use crate::dress::{self, Outfit, DYES, MANY, SLOTS, THINGS};
use crate::faces::{self, Area, RIM};
use crate::gift::{Came, Slip};
use crate::glyphs::{self, Glyph};
use crate::goods::{self, Good};
use crate::guide::Side;
use crate::layer::Layer;
use crate::life::{Dice, Fill};
use crate::pantry::{Food, Goes, Pantry};
use crate::park;
use crate::pen::{bx, ink, Align, Box2, Ink, Pen, Studio};
use crate::pet::{self, Facts};
use crate::pose::Act;
use crate::figure::Figure;
use crate::prefs::{self, Item, Prefs};
use crate::purse;
use crate::qte::{Prize, Qte};
use crate::room::{Colours, DARK, FONT, ICONS, LIGHT, YARN};
use crate::sheet;
use crate::sys;
use crate::tip::Hint;
use crate::world::World;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::Instant;
use windows::core::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Care,
    /// What there is to know about it, in the same place.
    Info,
    /// And its photographs: which page of them, of how many.
    Album(usize, usize),
    Fridge,
    /// The same while the cat is a kitten: milk and porridge.
    Soft,
    Stove,
    /// The same while the cat is a kitten: nothing to cook, only when there will be.
    Shut,
    Game,
    Settings,
    /// Another cat, from the settings: first the breed, and then what coats there are of it.
    Breeds,
    Coats,
    /// The one you have chosen, from all sides. Only from here on it is yours. `true`: it is your first one, and you say how old it is to be.
    /// Later on it is the cat you have, in another dress.
    Meet(bool),
    /// What it is built like, from the settings, too: yours in every figure there is.
    Figures,
    /// What it can wear: first the parts of it one can dress.
    Dress,
    /// And everything there is for one of them, yours or still to be bought: which part, and how far one has scrolled down.
    Rack(usize, f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Fridge,
    Stove,
    /// It is on the card of the stove.
    Water,
    /// The one button of a game.
    Push,
    Comb,
    Toys,
    /// Somebody drops by.
    Guest,
    /// To its cushion.
    Home,
    /// A nap there, or up again.
    Nap,
    /// Fast asleep right where it is, or up again.
    Deep,
    Settings,
    Quit,
    /// The wardrobe, and the playroom, which goes when it is asked for again.
    Dress,
    Room,
    /// What you have, and where you can spend it.
    Purse,
    /// To all there is for this part of it, and back to the parts.
    Part(usize),
    Parts,
    /// The bar beside them, to pull at.
    Slide,
    /// In this place it wears that, or nothing.
    Wear(usize, Option<usize>),
    /// The colour of what was put on last: one of those that are ready, or one's own.
    Dye(usize),
    Hue,
    Shade,
    /// What it only tries on: now it is yours.
    Buy,
    /// What it is called. The card keeps these to itself.
    Name,
    Info,
    Photos,
    /// Another page of them, so many further.
    Leaf(i32),
    Faces,
    /// Where the cats of everybody are.
    Park,
    Serve(Food),
    Cook(Food),
    Set(Item),
    /// To the breeds and to the coats, and back to the settings.
    Breeds,
    Back,
    Breed(usize),
    /// One of the coats of the breed.
    Coat(usize),
    /// One of its figures. It has it at once, and the card stays, to try another one.
    Figure(Figure),
    /// The cat on its turntable, a kitten or grown up, and yes, this one.
    Turn,
    Raise(bool),
    Adopt,
    /// Into the paw, as long as nobody has chosen. Closing it then is the end of the program.
    Fold,
    Close,
}
/// What the card has to know.
#[derive(Clone, Copy)]
pub struct Now<'a> {
    pub vi: bool,
    pub name: &'a str,
    pub who: Who,
    /// How fat it looks, and how shaggy. See `cat::Look`.
    pub shape: f32,
    pub mop: f32,
    /// The same if nobody has chosen its figure.
    pub weighs: f32,
    /// How full it is and how much it has drunk, where 1 is enough, and how agile it is. And how many minutes the first two last.
    pub needs: [f32; 3],
    /// How fat it is without a full belly.
    pub fat: f32,
    /// What it thinks of you, and how many days it has been with you.
    pub points: f32,
    pub level: Level,
    pub days: u32,
    pub diary: &'a Diary,
    /// It has asked for food, or for water, and still waits.
    pub wants: [bool; 2],
    pub cfg: &'a Config,
    pub asleep: bool,
    /// It is awake, but not for long any more.
    pub drowsy: bool,
    /// How sleepy it is, 1 is dead tired.
    pub sleepy: f32,
    pub deep: bool,
    /// The playroom is there.
    pub room: bool,
    pub pantry: &'a Pantry,
    pub goes: &'a Goes,
    /// The coins you have, and whether there is one at the stove.
    pub coins: u32,
    pub baked: bool,
    /// What of `Food::ALL` you can cook. The rest is to be bought.
    pub dishes: [bool; 6],
    /// What of `THINGS` is yours. The rest it can try on, for each place, and only on this card.
    pub things: [bool; MANY],
    pub tries: Tries,
}
pub type Tries = [Option<usize>; 3];
impl Now<'_> {
    /// Nobody has chosen it yet, and it has only just come. From then on it is the same cat, whatever it looks like.
    fn comes(&self) -> bool {
        !self.cfg.met && self.diary.months < BORN + 1.0
    }
    /// What it wears on the card.
    fn wear(&self) -> Outfit {
        let mut o = self.cfg.on();
        (0..3).filter(|i| self.tries[*i].is_some()).for_each(|i| o.wear(i, self.tries[i]));
        o
    }
}

const GROWS: f32 = 0.12;
/// Seconds to look before a game begins, and to see what came of it.
const READY: f32 = 1.7;
const SHOWS: f32 = 2.2;
const BAD: u32 = 0xe9785c;
const COLS: usize = 3;
const CELL: (f32, f32) = (84.0, 88.0);
const HEAD: f32 = 46.0;
const WIDE: f32 = 336.0;
/// On the card of the cat: one thing to do, a group of three with its name above them, and what is between the groups. A group of four takes the place
/// of one from its neighbour.
const TILE: (f32, f32) = (64.0, 60.0);
const GROUP: (f32, f32) = (3.0 * TILE.0 + 8.0, TILE.1 + 30.0);
const GAP: f32 = 10.0;
/// The way to the park, below all the groups, and the gap above it. Nothing is there while the park is hidden.
const WAY: f32 = 44.0;
const FOOT: f32 = if park::OPEN { GAP + WAY } else { 0.0 };
/// In the wardrobe the cat is on the left. Beside it is a row for each part of it, or what there is for one of them, in two rows of four, with the
/// colours below that.
const STAGE: f32 = 150.0;
const SHELF: f32 = STAGE + 14.0;
const PEG: (f32, f32) = (80.0, 110.0);
const PEGS: usize = 4;
/// So much of them one sees at once. The first one of all is for nothing at all.
const SEEN: f32 = 2.0 * PEG.1;
const ROW: f32 = 94.0;
/// Where the colours begin, and how wide they are.
const DYED: f32 = STAGE + 62.0;
const DYEING: f32 = SHELF + PEGS as f32 * PEG.0 - DYED;
const DOT: f32 = DYEING / 9.0;
/// The round end of a strip of colours.
const END: f32 = 6.0;
/// How high the place is where the games are played.
const FIELD: f32 = 176.0;
/// The same on the card of the cat, where the cat sits.
const TOP: f32 = 62.0;
/// The water below the food in the fridge.
const TAP: f32 = 44.0;
/// And below that, for a kitten, when it gets something else.
const LATER: f32 = 26.0;
/// How high it is what stands there instead of the stove.
const LOCKED: f32 = 128.0;
/// So long the button of a game stays down after a click.
const SINKS: f32 = 0.1;
/// Nobody shuts what came of a game with the last click that was meant for the game.
const LOOKS: f32 = 0.6;
/// What belongs together has one pale colour: food, being with it, and what it is to do. On the light card and on the dark one.
const FOOD: [u32; 2] = [0xc4842a, 0xe6c083];
const PLAY: [u32; 2] = [0x5c955a, 0xa9cba4];
const DOES: [u32; 2] = [0x6d83bd, 0xb0bfe3];
const HOUSE: [u32; 2] = [0xa86fa0, 0xdab0d3];
const PARK: [u32; 2] = [0x3f8f86, 0x93cfc7];
/// What you can tell it to do. The side that the other button shows has these, too.
const ACTIONS: [Pick; 4] = [Pick::Home, Pick::Nap, Pick::Deep, Pick::Faces];
/// What there is to do, group by group.
type Group = ((&'static str, &'static str), [u32; 2], &'static [Pick]);
const GROUPS: [Group; 4] = [
    (("Food", "Cho ăn"), FOOD, &[Pick::Fridge, Pick::Stove]),
    (("Play and care", "Chơi và chăm"), PLAY, &[Pick::Toys, Pick::Guest, Pick::Comb]),
    (("Actions", "Hành động"), DOES, &ACTIONS),
    (("Its own", "Góc của mèo"), HOUSE, &[Pick::Dress, Pick::Room]),
];
/// What is left of that for a cat that you do not look after. The last one has a row of its own.
const PLAIN: [Group; 3] = [
    (("Play", "Chơi"), PLAY, &[Pick::Toys, Pick::Guest]),
    (("Its own", "Góc của mèo"), HOUSE, &[Pick::Room]),
    (("Actions", "Hành động"), DOES, &ACTIONS),
];
fn groups(care: bool) -> &'static [Group] {
    if care { &GROUPS } else { &PLAIN }
}
/// Above the settings: which cat it is, and the way to another one.
const WHO: f32 = 58.0;
/// The cats to choose from: how many breeds in a row, the room for each, and how many coats in a row.
const KINDS: usize = 9;
const FUR: usize = 4;
const CAT: (f32, f32) = (72.0, 103.0);
/// How many letters a name has at most.
const LONG: usize = 16;

/// What is in the fridge for a cat of that age.
pub fn fridge(months: f64) -> Kind {
    if months < WEANED { Kind::Soft } else { Kind::Fridge }
}
/// And what there is at the stove.
pub fn stove(months: f64) -> Kind {
    if months < WEANED { Kind::Shut } else { Kind::Stove }
}
fn size(kind: Kind) -> (f32, f32) {
    match kind {
        Kind::Care => (24.0 + 2.0 * GROUP.0 + GAP, TOP + 2.0 * GROUP.1 + GAP + FOOT + 12.0),
        Kind::Info => (pet::WIDE, pet::HIGH),
        Kind::Album(..) => pet::ALBUM,
        Kind::Settings => (WIDE, HEAD + WHO + prefs::high() + 12.0),
        // Both are as large, so that nothing jumps.
        Kind::Breeds | Kind::Coats | Kind::Meet(_) | Kind::Figures => (32.0 + KINDS as f32 * CAT.0, HEAD + 2.0 * CAT.1 + 14.0),
        Kind::Fridge => (24.0 + 3.0 * CELL.0, HEAD + 2.0 * CELL.1 + TAP + 12.0),
        Kind::Soft => (24.0 + 3.0 * CELL.0, HEAD + CELL.1 + TAP + LATER + 12.0),
        Kind::Stove => (24.0 + 3.0 * CELL.0, HEAD + 2.0 * CELL.1 + 10.0),
        Kind::Shut => (24.0 + 3.0 * CELL.0, HEAD + LOCKED + 12.0),
        Kind::Game => (WIDE, HEAD + FIELD + arcade::BUTTON + 54.0),
        // Both sides are as large, so that nothing jumps.
        Kind::Dress | Kind::Rack(..) => (SHELF + PEGS as f32 * PEG.0 + 14.0, HEAD + 2.0 * PEG.1 + 70.0),
    }
}
/// How far down one can scroll for this part of it.
fn deep(slot: usize) -> f32 {
    ((1 + dress::of(slot).count()).div_ceil(PEGS) as f32 * PEG.1 - SEEN).max(0.0)
}
/// And how far one has to, to see this one: it is in the lower row then.
fn down_to(what: Option<usize>) -> f32 {
    let row = what.map_or(0, |i| (1 + dress::of(dress::slot(i)).take_while(|j| *j != i).count()) / PEGS);
    (row as f32 - 1.0).max(0.0) * PEG.1
}
/// Where they are. What is above or below that is not to be seen.
fn rack() -> Box2 {
    bx(RIM + SHELF, RIM + HEAD, PEGS as f32 * PEG.0, SEEN)
}
/// The bar beside them, and the part of it that says where one is.
fn rail() -> Box2 {
    let r = rack();
    bx(r.right(), r.y, 14.0, r.h)
}
fn thumb(slot: usize, by: f32) -> Box2 {
    let (r, deep) = (rail(), deep(slot));
    let high = (r.h * SEEN / (SEEN + deep)).max(28.0);
    bx(r.x, r.y + (r.h - high) * by / deep.max(1.0), r.w, high)
}
/// What of a spot can be seen, and clicked.
fn seen(s: &(Box2, Pick)) -> Option<Box2> {
    let (r, all) = (s.0, rack());
    if !matches!(s.1, Pick::Wear(..)) {
        return Some(r);
    }
    let (from, to) = (r.y.max(all.y), r.bottom().min(all.bottom()));
    (to - from > 1.0).then(|| bx(r.x, from, r.w, to - from))
}
/// One can have this now.
fn can(p: Pick, kind: Kind, now: &Now) -> bool {
    match p {
        Pick::Serve(f) => now.pantry.has(f) > 0,
        // Not yet yours: a click buys it.
        Pick::Cook(f) if !now.dishes[f as usize] => now.coins >= DISHES[f as usize],
        // For the coin alone it is worth it.
        Pick::Cook(f) => (!now.pantry.full() || now.baked) && now.goes.left(f) > 0,
        // There has to be something to colour.
        Pick::Dye(_) | Pick::Hue | Pick::Shade => coloured(kind, now).is_some(),
        Pick::Coat(i) => i < BREEDS[now.who.0].coats.len(),
        _ => true,
    }
}
/// What the colours are about: what it has on in this place.
fn coloured(kind: Kind, now: &Now) -> Option<usize> {
    if let Kind::Rack(slot, _) = kind {
        now.wear().worn(slot)
    } else {
        None
    }
}
/// Its name, with some air around it.
fn title(kind: Kind) -> Box2 {
    match kind {
        Kind::Info => bx(RIM + pet::TITLE.x, RIM + pet::TITLE.y, pet::TITLE.w, pet::TITLE.h),
        _ => bx(RIM + 62.0, RIM + 15.0, 160.0, 32.0),
    }
}
/// How many coins you have, between its name and the buttons.
fn pouch() -> Box2 {
    bx(RIM + 226.0, RIM + 17.0, 82.0, 28.0)
}
fn field() -> Box2 {
    bx(RIM + 12.0, RIM + HEAD, WIDE - 24.0, FIELD)
}
/// The place of a group, two in a row. Whoever has more in it is wider, so that everything to click is as wide as its neighbours.
fn group(i: usize, care: bool) -> Box2 {
    let row = 2.0 * GROUP.0 + GAP;
    let of = |j: usize| groups(care).get(j).map(|g| g.2.len() as f32);
    let (x, wide) = match (of(i / 2 * 2), of(i / 2 * 2 + 1)) {
        (Some(a), Some(b)) => {
            let first = a * (row - GAP - 16.0) / (a + b) + 8.0;
            if i % 2 == 0 { (0.0, first) } else { (first + GAP, row - GAP - first) }
        }
        _ => (0.0, row),
    };
    bx(RIM + 12.0 + x, RIM + TOP + (i / 2) as f32 * (GROUP.1 + GAP), wide, GROUP.1)
}
/// The colours of all the rainbow, and beside them how dark it is.
fn strip(i: usize) -> Box2 {
    let wide = (DYEING - 20.0) / 2.0;
    bx(RIM + DYED + 4.0 + i as f32 * (wide + 12.0), RIM + HEAD + 2.0 * PEG.1 + 36.0, wide, 24.0)
}
/// The button to buy it, below the cat.
fn till() -> Box2 {
    bx(RIM + 18.0, RIM + size(Kind::Dress).1 - 52.0, STAGE - 22.0, 34.0)
}
/// The places of so many cats, so many of them in a row.
fn cats(n: usize, cols: usize, of: fn(usize) -> Pick) -> impl Iterator<Item = (Box2, Pick)> {
    let wide = CAT.0 * KINDS as f32 / cols as f32;
    (0..n).map(move |i| (bx(RIM + 16.0 + (i % cols) as f32 * wide, RIM + HEAD + (i / cols) as f32 * CAT.1, wide, CAT.1), of(i)))
}
/// Everything to click. The button that closes it comes last, if there is one. `care`: you look after the cat.
fn spots(kind: Kind, care: bool) -> Vec<(Box2, Pick)> {
    let wide = size(kind).0;
    let close = (bx(RIM + wide - 40.0, RIM + 9.0, 28.0, 28.0), Pick::Close);
    let cell = |i: usize| bx(RIM + 12.0 + (i % COLS) as f32 * CELL.0, RIM + HEAD + (i / COLS) as f32 * CELL.1, CELL.0, CELL.1);
    // From what is cooked to what is there, and back.
    let over = |to: Pick| (bx(RIM + wide - 74.0, RIM + 9.0, 28.0, 28.0), to);
    let foods = |of: fn(Food) -> Pick, to: Pick| Food::ALL.iter().enumerate().map(|(i, f)| (cell(i), of(*f))).chain([over(to), close]).collect();
    match kind {
        Kind::Care => {
            let tile = |g: usize, i: usize| {
                let r = group(g, care);
                let w = (r.w - 8.0) / groups(care)[g].2.len() as f32;
                bx(r.x + 4.0 + i as f32 * w, r.y + 25.0, w, TILE.1)
            };
            let tiles = groups(care).iter().enumerate().flat_map(|(g, all)| all.2.iter().enumerate().map(move |(i, p)| (tile(g, i), *p)));
            let top = [Pick::Info, Pick::Settings, Pick::Quit].into_iter().enumerate();
            let way = (bx(RIM + 12.0, RIM + TOP + 2.0 * (GROUP.1 + GAP), wide - 24.0, WAY), Pick::Park);
            tiles.chain(park::OPEN.then_some(way)).chain(care.then_some((pouch(), Pick::Purse))).chain(top.map(|(i, p)| (bx(RIM + wide - 118.0 + i as f32 * 36.0, RIM + 14.0, 34.0, 34.0), p))).collect()
        }
        Kind::Dress => {
            let row = |i: usize| bx(RIM + SHELF, RIM + HEAD + i as f32 * ROW, PEGS as f32 * PEG.0, ROW - 8.0);
            (0..SLOTS.len()).map(|i| (row(i), Pick::Part(i))).chain([(till(), Pick::Buy), close]).collect()
        }
        Kind::Rack(slot, by) => {
            let peg = |n: usize| bx(RIM + SHELF + (n % PEGS) as f32 * PEG.0, RIM + HEAD + (n / PEGS) as f32 * PEG.1 - by, PEG.0, PEG.1);
            let all = std::iter::once(None).chain(dress::of(slot).map(Some));
            let pegs = all.enumerate().map(|(n, what)| (peg(n), Pick::Wear(slot, what)));
            let dots = (0..DYES.len()).map(|i| (bx(RIM + DYED + i as f32 * DOT, RIM + HEAD + 2.0 * PEG.1 + 4.0, DOT - 1.0, 32.0), Pick::Dye(i)));
            let back = (bx(RIM + SHELF, RIM + 9.0, 30.0, 28.0), Pick::Parts);
            pegs.chain(dots).chain([(strip(0), Pick::Hue), (strip(1), Pick::Shade), (till(), Pick::Buy), back]).chain((deep(slot) > 0.0).then_some((rail(), Pick::Slide))).chain([close]).collect()
        }
        // What it is called is written on the side with all that there is to know.
        Kind::Info => {
            let out = |r: Box2| bx(RIM + r.x, RIM + r.y, r.w, r.h);
            let (r, w) = (pet::ACTIONS, pet::ACTIONS.w / ACTIONS.len() as f32);
            let acts = ACTIONS.into_iter().enumerate().map(|(i, p)| (out(bx(r.x + i as f32 * w, r.y, w, r.h)), p));
            // The cat itself can be turned round.
            [(title(kind), Pick::Name), (out(pet::PHOTOS), Pick::Photos), (out(pet::BACK), Pick::Info), (out(pet::TURNS), Pick::Turn)].into_iter().chain(acts).collect()
        }
        // Only where there is another page one can go to it.
        Kind::Album(at, of) => {
            let leaf = |x: f32| bx(RIM + wide - x, RIM + pet::ALBUM.1 - 36.0, 28.0, 28.0);
            let leaves = [(at > 0).then_some((leaf(98.0), Pick::Leaf(-1))), (at + 1 < of).then_some((leaf(38.0), Pick::Leaf(1)))];
            [(bx(RIM + 10.0, RIM + 9.0, 30.0, 28.0), Pick::Info)].into_iter().chain(leaves.into_iter().flatten()).chain([close]).collect()
        }
        Kind::Settings => {
            let who = (bx(RIM + 12.0, RIM + HEAD, WIDE - 24.0, WHO - 10.0), Pick::Breeds);
            [who].into_iter().chain(prefs::spots(RIM + 12.0, RIM + HEAD + WHO, WIDE - 24.0).into_iter().map(|(r, i)| (r, Pick::Set(i)))).chain([close]).collect()
        }
        Kind::Breeds => cats(BREEDS.len(), KINDS, Pick::Breed).chain([(BACK, Pick::Back), close]).collect(),
        // Every breed has as many places, and those without a coat are empty.
        Kind::Coats => cats(2 * FUR, FUR, Pick::Coat).chain([(BACK, Pick::Breeds), close]).collect(),
        Kind::Figures => cats(Figure::ALL.len(), FUR, |i| Pick::Figure(Figure::ALL[i])).chain([(BACK, Pick::Back), close]).collect(),
        Kind::Meet(new) => {
            let r = beside();
            let ages = [(half(0), Pick::Raise(true)), (half(1), Pick::Raise(false))];
            let yes = (bx(r.x, r.bottom() - 36.0, r.w, 36.0), Pick::Adopt);
            [(turntable(), Pick::Turn)].into_iter().chain(ages.into_iter().filter(|_| new)).chain([yes, (BACK, Pick::Back), close]).collect()
        }
        Kind::Stove => foods(Pick::Cook, Pick::Fridge),
        Kind::Shut => vec![over(Pick::Fridge), close],
        Kind::Fridge => {
            // Water never runs out, and nobody has to win it.
            let mut all = foods(Pick::Serve, Pick::Stove);
            all.insert(Food::ALL.len(), (bx(RIM + 12.0, RIM + HEAD + 2.0 * CELL.1 + 2.0, 3.0 * CELL.0, TAP), Pick::Water));
            all
        }
        Kind::Soft => {
            let half = 1.5 * CELL.0;
            let two = Food::SOFT.into_iter().enumerate().map(|(i, f)| (bx(RIM + 12.0 + i as f32 * half, RIM + HEAD, half, CELL.1), Pick::Serve(f)));
            two.chain([(bx(RIM + 12.0, RIM + HEAD + CELL.1 + 2.0, 3.0 * CELL.0, TAP), Pick::Water), over(Pick::Stove), close]).collect()
        }
        Kind::Game => vec![(arcade::button(field()), Pick::Push), close],
    }
}
/// The same with the button that folds it into the paw. It stands before the last one, so that all the others keep their numbers.
/// The hidden breed is only there if it is open: `bunny`.
fn all_spots(kind: Kind, care: bool, folds: bool, bunny: bool) -> Vec<(Box2, Pick)> {
    let mut all = spots(kind, care);
    all.retain(|s| bunny || !matches!(s.1, Pick::Breed(b) if BREEDS[b].secret()));
    if folds {
        all.insert(all.len() - 1, (bx(RIM + size(kind).0 - 74.0, RIM + 9.0, 28.0, 28.0), Pick::Fold));
    }
    all
}
/// The cats to choose from, on every side of them.
fn picks(kind: Kind) -> bool {
    matches!(kind, Kind::Breeds | Kind::Coats | Kind::Meet(_) | Kind::Figures)
}
/// In the middle of the screen, above the bar.
fn amid(w: &World, size: (f32, f32)) -> (f32, f32) {
    let of = |from: f32, to: f32, long: f32| (from + (to - from - (long + 2.0 * RIM) * w.k) / 2.0).round();
    (of(w.left, w.right, size.0), of(w.top, w.floor, size.1))
}
/// Where the chosen cat stands, and what there is to decide beside it.
fn turntable() -> Box2 {
    bx(RIM + 12.0, RIM + HEAD, 268.0, 2.0 * CAT.1 + 2.0)
}
fn beside() -> Box2 {
    let t = turntable();
    bx(t.right() + 16.0, t.y, size(Kind::Meet(true)).0 - 24.0 - t.w - 16.0, t.h)
}
/// Two small cats there: a kitten and a grown one, or yours before and after.
fn half(i: usize) -> Box2 {
    let r = beside();
    let w = (r.w - 10.0) / 2.0;
    bx(r.x + i as f32 * (w + 10.0), r.y + 60.0, w, 100.0)
}
/// The way back, before the title.
const BACK: Box2 = bx(RIM + 10.0, RIM + 9.0, 30.0, 28.0);
/// The one after `i` in the direction of this key: along them all, or the nearest one above or below.
fn next(i: usize, key: VIRTUAL_KEY, all: &[(Box2, Pick)]) -> usize {
    let n = all.len();
    let mid = |j: usize| (all[j].0.x + all[j].0.w / 2.0, all[j].0.y + all[j].0.h / 2.0);
    let (x, y) = mid(i);
    let way = match key {
        VK_LEFT => return (i + n - 1) % n,
        VK_RIGHT => return (i + 1) % n,
        VK_UP => -1.0,
        _ => 1.0,
    };
    let far = |j: usize| (mid(j).0 - x).abs() + 2.0 * (mid(j).1 - y).abs();
    (0..n).filter(|j| (mid(*j).1 - y) * way > 12.0).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(i)
}

#[derive(Clone, Debug, PartialEq)]
struct View {
    kind: Kind,
    vi: bool,
    dark: bool,
    name: String,
    /// It is being written.
    typing: bool,
    who: Who,
    /// The one you have, while you look at others.
    mine: Who,
    /// Of the chosen one: how far it is turned, whether it is to be a kitten, and how old yours is, in months.
    spin: f32,
    kid: bool,
    months: u32,
    shape: f32,
    weighs: f32,
    figure: Figure,
    mop: f32,
    young: f32,
    asleep: bool,
    deep: bool,
    over: Option<usize>,
    focus: Option<usize>,
    /// What stands at the right of the title.
    note: String,
    /// How many there are of each in the fridge, or how often it can still be cooked.
    has: [u32; 6],
    /// Minutes until it can be cooked again, if it cannot now.
    rests: [u32; 6],
    can: [bool; 6],
    dishes: [bool; 6],
    /// Minutes until the stove opens for it.
    opens: u32,
    wants: [bool; 2],
    /// Only on the sides that show them.
    facts: Option<Facts>,
    photos: Vec<Photo>,
    prefs: Option<Prefs>,
    /// What it wears on the card, and what of that is only tried on.
    wear: Outfit,
    tries: Tries,
    /// What it wears elsewhere.
    worn: Outfit,
    things: [bool; MANY],
    /// What the button would buy.
    buys: Option<usize>,
    room: bool,
    /// You look after it.
    care: bool,
    /// The hidden breed is open, and the code as far as it is written.
    bunny: bool,
    slip: Slip,
    /// There is a button to fold it.
    folds: bool,
    coins: u32,
    /// Whose colour it is about, and where that is on the two strips.
    picked: Option<usize>,
    tone: (f32, f32),
    /// The cat one looks at moves; without one this stands still.
    t: f32,
}
fn view(kind: Kind, now: &Now, over: Option<usize>, focus: Option<usize>, dark: bool) -> View {
    let t = |en: String, vi: String| if now.vi { vi } else { en };
    let note = match kind {
        Kind::Fridge => format!("{}/{}", now.pantry.all(), crate::clock::FRIDGE),
        // That is why nothing can be cooked, unless there is a coin to win.
        Kind::Stove if now.pantry.full() && !now.baked => t("Fridge is full".into(), "Tủ lạnh đầy".into()),
        _ => String::new(),
    };
    let stove = kind == Kind::Stove;
    let has = Food::ALL.map(|f| if stove { now.goes.left(f) } else { now.pantry.has(f) });
    let rests = Food::ALL.map(|f| now.goes.wait(f).filter(|_| stove && now.goes.left(f) == 0).map_or(0, |s| (s / 60.0).ceil() as u32));
    let can = Food::ALL.map(|f| can(if stove { Pick::Cook(f) } else { Pick::Serve(f) }, kind, now));
    // As much as one can see of it.
    let fine = |v: f32| (v * 20.0).round() / 20.0;
    let (name, who, asleep, deep) = (now.name.to_string(), now.who, now.asleep, now.deep);
    View {
        kind,
        vi: now.vi,
        dark,
        name,
        typing: false,
        who,
        mine: who,
        spin: 0.0,
        kid: false,
        months: now.diary.months as u32,
        shape: fine(now.shape),
        weighs: fine(now.weighs),
        figure: now.cfg.figure,
        mop: fine(now.mop),
        young: now.diary.young(),
        asleep,
        deep,
        over,
        focus,
        note,
        has,
        rests,
        can,
        dishes: now.dishes,
        opens: if kind == Kind::Shut { opens(now) } else { 0 },
        wants: now.wants,
        facts: (kind == Kind::Info).then(|| Facts::of(now)),
        photos: if let Kind::Album(at, _) = kind { pet::page(&now.diary.photos, at) } else { vec![] },
        prefs: (kind == Kind::Settings).then(|| Prefs::of(now.cfg)),
        wear: now.wear(),
        tries: now.tries,
        worn: now.cfg.on(),
        things: now.things,
        buys: None,
        room: now.room,
        care: now.cfg.care,
        bunny: now.cfg.bunny,
        slip: Slip::default(),
        folds: false,
        coins: if matches!(kind, Kind::Care | Kind::Stove | Kind::Dress | Kind::Rack(..)) { now.coins } else { 0 },
        picked: None,
        tone: (0.0, 0.5),
        t: 0.0,
    }
}

pub struct Card {
    layer: Layer,
    /// What there is to know about the food one looks at.
    aside: Aside,
    kind: Kind,
    /// You look after the cat, and the hidden breed is open, as far as the card has heard.
    care: bool,
    bunny: bool,
    /// What it stands beside.
    by: Area,
    /// A click there is not one beside the card: somebody explains it.
    pub spares: Option<Area>,
    at: (f32, f32),
    k: f32,
    mouse: (f32, f32),
    focus: Option<usize>,
    open: bool,
    age: f32,
    shown: Option<View>,
    before: isize,
    front: isize,
    closed: Option<(Kind, Instant)>,
    /// The name as far as it is written, and the one that is done.
    typing: Option<String>,
    named: Option<String>,
    slip: Slip,
    dice: Dice,
    game: Option<Qte>,
    /// The game does not begin by itself: it is the first one, and there is something to read. And it has begun now.
    patient: bool,
    begun: bool,
    /// Seconds until the game begins, and since it is over.
    ready: f32,
    over: f32,
    clock: f32,
    /// The button of the game is down, and when it was pressed last.
    down: bool,
    pushed: f32,
    /// The button that opened this is still down.
    waits: bool,
    /// The cats to choose from do not go away by themselves: nobody has chosen yet.
    pub stays: bool,
    /// Another side of it, with another size.
    turned: bool,
    /// What came of it is known, and in the fridge.
    told: bool,
    /// There was a coin in it, and it is yours.
    paid: bool,
    cashed: bool,
    /// What it tries on, and what of that came last.
    tries: Tries,
    tried: Option<usize>,
    /// The colour one has mixed, and the strip that is being pulled at.
    tone: (f32, f32),
    pulls: Option<Pick>,
    /// How far down it scrolls, and where on the thumb of the bar one has got hold of it.
    goal: f32,
    held: f32,
    /// A new colour for something, and whether that is the last word.
    dyed: Option<(usize, u32, bool)>,
    /// The cat you look at, before it is yours, and whether you want to raise it from a kitten.
    choice: Who,
    kid: bool,
    /// How far it is turned, in radians. It goes round by itself until you take hold of it.
    spin: f32,
    turns: bool,
}
impl Card {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR, seed: u64) -> Result<Card> {
        let layer = Layer::new(studio, class, w!("Catio care"))?;
        let away = (-9.0, -9.0);
        Ok(Card {
            layer,
            aside: Aside::new(studio, class)?,
            kind: Kind::Care,
            care: true,
            bunny: false,
            by: (0.0, 0.0, 0.0, 0.0),
            spares: None,
            at: (0.0, 0.0),
            k: 1.0,
            mouse: away,
            focus: None,
            open: false,
            age: 0.0,
            shown: None,
            before: 0,
            front: 0,
            closed: None,
            typing: None,
            named: None,
            slip: Slip::default(),
            dice: Dice::new(seed),
            game: None,
            patient: false,
            begun: false,
            ready: 0.0,
            over: 0.0,
            clock: 0.0,
            down: false,
            pushed: -9.0,
            waits: false,
            stays: false,
            turned: false,
            told: false,
            paid: false,
            cashed: false,
            tries: [None; 3],
            tried: None,
            tone: (0.0, 0.5),
            pulls: None,
            goal: 0.0,
            held: 0.0,
            dyed: None,
            choice: (0, 0),
            kid: true,
            spin: 0.0,
            turns: true,
        })
    }
    pub fn mine(&self, h: isize) -> bool {
        h == self.layer.hwnd.0 as isize
    }
    pub fn is(&self, kind: Kind) -> bool {
        self.open && self.kind == kind
    }
    /// The one of the cat itself, whichever side of it.
    pub fn is_cat(&self) -> bool {
        self.open && matches!(self.kind, Kind::Care | Kind::Info | Kind::Album(..))
    }
    /// The wardrobe, whichever side of it.
    pub fn is_dress(&self) -> bool {
        self.open && matches!(self.kind, Kind::Dress | Kind::Rack(..))
    }
    /// The settings, whichever side of them.
    pub fn is_prefs(&self) -> bool {
        self.open && (self.kind == Kind::Settings || picks(self.kind))
    }
    /// The pointer is on one of the cats to choose from.
    fn lively(&self) -> bool {
        picks(self.kind) && self.over().is_some_and(|i| matches!(self.spots()[i].1, Pick::Breed(_) | Pick::Coat(_) | Pick::Figure(_)))
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// The middle of what one clicks for this, in the window.
    #[cfg(test)]
    pub fn middle(&self, p: Pick) -> (i32, i32) {
        let r = self.spots().into_iter().find(|s| s.1 == p).unwrap().0;
        (((r.x + r.w / 2.0) * self.k - self.cut()) as i32, ((r.y + r.h / 2.0) * self.k) as i32)
    }
    #[cfg(test)]
    pub fn window(&self) -> windows::Win32::Foundation::HWND {
        self.layer.hwnd
    }
    /// What it stands beside.
    pub fn by(&self) -> Area {
        self.by
    }
    /// Somebody plays who always presses at the right moment.
    #[cfg(test)]
    pub fn plays_well(&mut self) {
        // Kibble never has to be held.
        if self.ready <= 0.0 && self.game.as_ref().is_some_and(|q| q.clever().0) {
            self.tap();
        }
    }
    pub fn moving(&self) -> bool {
        self.open && (self.age < GROWS || self.kind == Kind::Game || matches!(self.kind, Kind::Meet(_)) && (self.turns || self.pulls.is_some()) || self.kind == Kind::Info && (self.spin != 0.0 || self.pulls.is_some()) || self.lively() || self.glides() || self.aside.busy())
    }
    pub fn listens(&self) -> bool {
        self.open && self.mine(sys::front())
    }
    pub fn raise(&self) {
        if self.open {
            self.layer.raise();
            self.aside.raise();
        }
    }
    /// A click beside it has just closed this one. If it was meant to do that, do not open it again.
    pub fn just_was(&self, kind: Kind) -> bool {
        // All sides of the card of the cat, of the wardrobe, or of the settings, are one card to whoever asks for it.
        self.closed.is_some_and(|c| {
            (c.0 == kind || matches!((kind, c.0), (Kind::Care, Kind::Info) | (Kind::Care | Kind::Info, Kind::Album(..)) | (Kind::Dress, Kind::Rack(..)) | (Kind::Settings, Kind::Breeds | Kind::Coats | Kind::Meet(_) | Kind::Figures))) && c.1.elapsed().as_millis() < 350
        })
    }
    pub fn open(&mut self, kind: Kind, w: &World, by: Area) {
        if !self.open {
            self.before = sys::front();
            self.front = 0;
            self.age = 0.0;
        }
        (self.by, self.k, self.open) = (by, w.k, true);
        self.turn(kind, w);
    }
    /// Nobody has chosen a cat yet, so it stays until you put it away yourself.
    fn folds(&self) -> bool {
        self.stays && (self.kind == Kind::Settings || picks(self.kind))
    }
    fn spots(&self) -> Vec<(Box2, Pick)> {
        all_spots(self.kind, self.care, self.folds(), self.bunny)
    }
    /// The cats to choose from are in the middle of the screen, and so are the settings on the way to them. All the rest is beside what it belongs to.
    fn stand(&mut self, w: &World) {
        let size = size(self.kind);
        self.at = if picks(self.kind) || self.folds() { amid(w, size) } else { faces::beside(w, self.by, size) };
    }
    /// Which side of the choice it was on when it was folded, to go on there.
    pub fn choosing(&self) -> Kind {
        if picks(self.kind) { self.kind } else { Kind::Breeds }
    }
    fn turn(&mut self, kind: Kind, w: &World) {
        self.done(true);
        (self.kind, self.mouse, self.focus, self.shown) = (kind, (-9.0, -9.0), None, None);
        self.stand(w);
        // What was clicked up to now does not count.
        self.waits = true;
        self.pulls = None;
        self.tries = [None; 3];
        self.slip = Slip::default();
    }
    /// The other side of the same card. What it tries on it keeps on.
    fn flip(&mut self, kind: Kind, focus: Option<usize>) {
        (self.kind, self.focus) = (kind, focus);
        if let Kind::Rack(slot, by) = kind {
            self.goal = by.min(deep(slot));
            self.kind = Kind::Rack(slot, self.dot(self.goal));
        }
        (self.turned, self.waits) = (true, true);
        self.slip = Slip::default();
    }
    /// It is still on its way to where it scrolls.
    fn glides(&self) -> bool {
        matches!(self.kind, Kind::Rack(_, by) if by != self.dot(self.goal))
    }
    /// This far, to the dot of the screen: whoever stands between two of them has to be painted again each time.
    fn dot(&self, by: f32) -> f32 {
        (by * self.k).round() / self.k
    }
    /// The wheel over it, in notches: a row for each.
    pub fn wheel(&mut self, much: f32) {
        if matches!(self.kind, Kind::Meet(_)) {
            self.turn_by(much * TAU / 16.0);
        }
        if let Kind::Rack(slot, _) = self.kind {
            self.goal = (self.goal - much * PEG.1).clamp(0.0, deep(slot));
            // The keys begin again where one looks now.
            self.focus = None;
        }
    }
    /// Softly to where it scrolls.
    fn glide(&mut self, dt: f32) {
        let Kind::Rack(slot, by) = self.kind else { return };
        let next = by + (self.goal - by) * (1.0 - (-dt * 18.0).exp());
        // The last few dots one by one.
        let dot = 1.0 / self.k;
        let next = if (self.goal - next).abs() < dot { self.goal } else if (next - by).abs() < dot { by + dot * (self.goal - by).signum() } else { next };
        self.kind = Kind::Rack(slot, self.dot(next));
    }
    /// The bar follows the pointer, at once.
    fn slide(&mut self, y: f32) {
        let Kind::Rack(slot, by) = self.kind else { return };
        let (r, t) = (rail(), thumb(slot, by));
        self.goal = ((y - self.held - r.y) / (r.h - t.h) * deep(slot)).clamp(0.0, deep(slot));
        self.kind = Kind::Rack(slot, self.dot(self.goal));
    }
    /// What the keys are at has to be seen.
    fn show(&mut self) {
        let (Kind::Rack(slot, _), Some(i)) = (self.kind, self.focus) else { return };
        if i <= dress::of(slot).count() {
            let top = (i / PEGS) as f32 * PEG.1;
            self.goal = self.goal.clamp(top + PEG.1 - SEEN, top).clamp(0.0, deep(slot));
        }
    }
    /// From everything for one part of it back to the parts.
    fn parts(&mut self) {
        if let Kind::Rack(slot, _) = self.kind {
            self.flip(Kind::Dress, self.focus.map(|_| slot));
        }
    }
    /// No more writing. The name counts if you `keep` it; a code only if you hand it in.
    fn done(&mut self, keep: bool) {
        self.slip.typing = false;
        if let Some(n) = self.typing.take().filter(|_| keep) {
            self.named = Some(n.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    /// The code that is being handed in, and what came of one.
    pub fn code(&self) -> String {
        self.slip.text.clone()
    }
    pub fn hear(&mut self, code: &str, came: Came) {
        self.slip.hear(code, came);
    }
    /// The new name of the cat, once.
    pub fn named(&mut self) -> Option<String> {
        self.named.take()
    }
    /// What has a new colour now, and whether you have let go of it.
    pub fn dyed(&mut self) -> Option<(usize, u32, bool)> {
        self.dyed.take()
    }
    /// What the colours are about.
    fn picked(&self, now: &Now) -> Option<usize> {
        coloured(self.kind, now)
    }
    /// The same with what it tries on here.
    fn with<'a>(&self, now: &Now<'a>) -> Now<'a> {
        // Its coats, and then itself: of the one you look at, not of the one you have.
        let who = if matches!(self.kind, Kind::Coats | Kind::Meet(_)) { self.choice } else { now.who };
        Now { tries: self.tries, who, ..*now }
    }
    /// The cat you have said yes to, and of your first one whether it is to be a kitten. The one you have stays as old as it is.
    pub fn choice(&self) -> (Who, Option<bool>) {
        (self.choice, (self.kind == Kind::Meet(true)).then_some(self.kid))
    }
    /// You turn it round yourself, and it stays that way.
    fn turn_by(&mut self, much: f32) {
        self.spin = (self.spin + much).rem_euclid(TAU);
        self.turns = false;
    }
    /// Let go of, it turns back to you, the short way round.
    fn turn_back(&mut self, dt: f32) {
        let left = if self.spin > TAU / 2.0 { TAU - self.spin } else { -self.spin };
        self.spin = if left.abs() < 0.02 { 0.0 } else { (self.spin + left * (dt * 7.0).min(1.0)).rem_euclid(TAU) };
    }
    /// What the button buys: what it tries on of those you are looking at, or else what you have tried on last, or the first thing that is not yours.
    pub fn buys(&self) -> Option<usize> {
        let here = if let Kind::Rack(slot, _) = self.kind { self.tries[slot] } else { None };
        here.or(self.tried.filter(|i| self.tries[dress::slot(*i)] == Some(*i))).or(self.tries.iter().flatten().next().copied())
    }
    /// You have paid for it. What else it tries on it keeps on.
    pub fn bought(&mut self, i: usize) {
        self.tries[dress::slot(i)] = None;
    }
    /// Where its colour is on the two strips. What you have mixed yourself is known exactly: from grey nobody finds back.
    fn tone(&self, now: &Now) -> (f32, f32) {
        let c = self.picked(now).map_or(0, |i| now.cfg.wear.dye(i));
        if dress::mix(self.tone.0, self.tone.1) == c {
            self.tone
        } else {
            dress::unmix(c)
        }
    }
    /// One of the colours that are ready.
    pub fn dye(&mut self, i: usize, now: &Now) {
        let now = &self.with(now);
        self.dyed = self.picked(now).map(|to| (to, DYES[i].0, true));
    }
    /// This far along one of the strips.
    fn pull(&mut self, p: Pick, to: f32, done: bool, now: &Now) {
        let Some(i) = self.picked(now) else { return };
        let was = self.tone(now);
        self.tone = if p == Pick::Hue { (to.clamp(0.0, 0.999), was.1) } else { (was.0, to.clamp(0.0, 1.0)) };
        self.dyed = Some((i, dress::mix(self.tone.0, self.tone.1), done));
    }
    /// The button is down on a strip: its colour follows the pointer, wherever that goes.
    fn pulling(&mut self, now: &Now) {
        let Some(p) = self.pulls else { return };
        let r = strip((p == Pick::Shade) as usize);
        let at = sys::pointer();
        let (x, y) = ((at.0 as f32 - self.at.0) / self.k, (at.1 as f32 - self.at.1) / self.k);
        let done = !sys::down(VK_LBUTTON);
        // That click is not one beside the card, even if it ends there.
        self.waits = true;
        if done {
            self.pulls = None;
        }
        if p == Pick::Slide {
            return self.slide(y);
        }
        if p == Pick::Turn {
            // Once from one side of its place to the other is once round, and what is in front goes with the hand.
            let was = std::mem::replace(&mut self.held, x);
            let round = if self.kind == Kind::Info { pet::ROUND } else { turntable().w };
            return self.turn_by((was - x) / round * TAU);
        }
        self.pull(p, (x - r.x - END) / (r.w - 2.0 * END), done, now);
    }
    /// A letter from the keyboard, as Windows sends it.
    pub fn letter(&mut self, c: u16) {
        if self.slip.typing {
            return self.slip.letter(c);
        }
        let Some(n) = &mut self.typing else { return };
        match char::from_u32(c as u32) {
            Some('\u{8}') => _ = n.pop(),
            Some(c) if !c.is_control() && n.chars().count() < LONG && !(c == ' ' && n.is_empty()) => n.push(c),
            _ => {}
        }
    }
    /// The game for this food, so `hard`, with a coin in it or without. It is one go less, whatever comes of it. `first`: it waits until you begin.
    pub fn cook(&mut self, f: Food, hard: u32, coin: bool, first: bool, w: &World) {
        self.cash();
        self.game = Some(if coin { Qte::with_coin(f, hard, &mut self.dice) } else { Qte::new(f, hard, &mut self.dice) });
        self.cashed = false;
        (self.patient, self.begun) = (first, false);
        (self.ready, self.over, self.told) = (READY, 0.0, false);
        self.turn(Kind::Game, w);
    }
    /// Nobody explains it any more, so it begins like any other.
    pub fn hurry(&mut self) {
        self.patient = false;
    }
    /// The one that waited for you has begun, since you were asked last.
    pub fn begun(&mut self) -> bool {
        std::mem::take(&mut self.begun)
    }
    pub fn close(&mut self) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        self.done(true);
        self.tries = [None; 3];
        self.closed = Some((self.kind, Instant::now()));
        self.cash();
        self.game = None;
        let had = self.front != 0 && self.mine(sys::front());
        self.layer.hide();
        self.aside.hide();
        self.front = 0;
        if had {
            sys::to_front(self.before);
        }
    }
    /// A click somewhere else, or another window that comes forward, closes it.
    fn left(&mut self) -> bool {
        if self.stays && self.is_prefs() {
            return false;
        }
        let front = sys::front();
        let clicked = sys::clicked();
        if self.waits {
            self.waits = clicked;
        } else if clicked {
            let p = sys::pointer();
            if self.spares.is_some_and(|a| (a.0..a.2).contains(&(p.0 as f32)) && (a.1..a.3).contains(&(p.1 as f32))) {
                self.waits = true;
                return false;
            }
            let (x, y) = ((p.0 as f32 - self.at.0) / self.k, (p.1 as f32 - self.at.1) / self.k);
            let (w, h) = size(self.kind);
            if !bx(RIM, RIM, w, h).has(x, y) {
                return true;
            }
        }
        self.front != 0 && front != 0 && front != self.front
    }
    /// How much of it lies beyond the left edge of the screen. The window begins only there.
    fn cut(&self) -> f32 {
        (sys::area(self.layer.hwnd.0 as isize).0 - self.at.0).clamp(0.0, RIM * self.k)
    }
    fn over(&self) -> Option<usize> {
        self.spots().iter().position(|s| seen(s).is_some_and(|r| r.has(self.mouse.0, self.mouse.1)))
    }
    /// True over something to click.
    pub fn mouse(&mut self, x: i32, y: i32, now: &Now) -> bool {
        (self.care, self.bunny) = (now.cfg.care, now.cfg.bunny);
        let now = &self.with(now);
        let was = self.over();
        self.mouse = ((x as f32 + self.cut()) / self.k, y as f32 / self.k);
        let over = self.over();
        if was != over {
            self.focus = None;
        }
        over.is_some_and(|i| self.can(self.spots()[i].1, now))
    }
    pub fn leave(&mut self) {
        self.mouse = (-9.0, -9.0);
    }
    /// One can have this now, with what it tries on.
    fn can(&self, p: Pick, now: &Now) -> bool {
        match p {
            Pick::Buy => self.buys().is_some_and(|i| THINGS[i].price <= now.coins),
            _ => can(p, self.kind, now),
        }
    }
    pub fn press(&mut self, now: &Now) -> Option<Pick> {
        (self.care, self.bunny) = (now.cfg.care, now.cfg.bunny);
        let now = &self.with(now);
        if self.kind == Kind::Game && self.over().is_none_or(|i| self.spots()[i].1 == Pick::Push) {
            self.tap();
            return None;
        }
        let i = self.over()?;
        let p = self.spots()[i].1;
        if let (Pick::Slide, Kind::Rack(slot, by)) = (p, self.kind) {
            // Beside the thumb it comes to the pointer.
            let t = thumb(slot, by);
            self.held = if t.has(self.mouse.0, self.mouse.1) { self.mouse.1 - t.y } else { t.h / 2.0 };
        }
        if p == Pick::Turn {
            self.held = (sys::pointer().0 as f32 - self.at.0) / self.k;
        }
        if matches!(p, Pick::Hue | Pick::Shade | Pick::Slide | Pick::Turn) && self.can(p, now) {
            self.pulls = Some(p);
            self.pulling(now);
            return None;
        }
        self.pick(i, now)
    }
    fn pick(&mut self, i: usize, now: &Now) -> Option<Pick> {
        let p = self.spots().get(i)?.1;
        // A click anywhere else is the end of the name.
        self.done(true);
        match p {
            Pick::Name => {
                self.typing = Some(now.name.into());
                return None;
            }
            Pick::Info => {
                self.flip(if self.kind == Kind::Info { Kind::Care } else { Kind::Info }, None);
                return None;
            }
            Pick::Photos => {
                self.flip(Kind::Album(0, pet::pages(now.diary.photos.len())), self.focus.map(|_| 0));
                return None;
            }
            Pick::Leaf(way) => {
                if let Kind::Album(at, of) = self.kind {
                    let to = Kind::Album(at.saturating_add_signed(way as isize), of);
                    // The keys stay on this button, or go to the other one at the end.
                    let all = spots(to, self.care);
                    let same = all.iter().position(|s| s.1 == p).or(all.iter().position(|s| s.1 == Pick::Leaf(-way)));
                    self.flip(to, self.focus.and(same));
                }
                return None;
            }
            Pick::Breeds => {
                self.flip(Kind::Breeds, self.focus.map(|_| now.who.0));
                return None;
            }
            Pick::Back if matches!(self.kind, Kind::Meet(_)) => {
                self.flip(Kind::Coats, self.focus.map(|_| now.who.1));
                return None;
            }
            Pick::Back => {
                // Where the way to it was.
                self.flip(Kind::Settings, self.focus.map(|_| (self.kind == Kind::Figures) as usize));
                return None;
            }
            Pick::Set(Item::Figure) => {
                self.flip(Kind::Figures, self.focus.map(|_| now.cfg.figure as usize));
                return None;
            }
            // Now the coat. Until you say yes the one you have stays as it is.
            Pick::Breed(b) => {
                self.choice = (b, 0);
                self.flip(Kind::Coats, self.focus.map(|_| 0));
                return None;
            }
            Pick::Coat(n) => {
                if self.can(p, now) {
                    self.choice.1 = n;
                    (self.kid, self.spin, self.turns) = (true, 0.0, true);
                    let meet = Kind::Meet(now.comes());
                    let yes = spots(meet, self.care).iter().position(|s| s.1 == Pick::Adopt);
                    self.flip(meet, self.focus.and(yes));
                }
                return None;
            }
            Pick::Turn => {
                self.turn_by(TAU / 8.0);
                return None;
            }
            Pick::Raise(kid) => {
                self.kid = kid;
                return None;
            }
            // Who came with the keys goes on with them.
            Pick::Part(slot) => {
                // Where what it has on is, there it opens.
                self.flip(Kind::Rack(slot, down_to(now.wear().worn(slot))), self.focus.map(|_| 0));
                return None;
            }
            Pick::Parts => {
                self.parts();
                return None;
            }
            Pick::Set(Item::Code) => {
                self.slip.begin();
                return None;
            }
            // Once, and not without any.
            Pick::Set(Item::Redeem) if !self.slip.hand_in() => return None,
            Pick::Slide => return None,
            Pick::Wear(slot, Some(i)) if !now.things[i] => {
                // Only here, to see how it looks.
                (self.tries[slot], self.tried) = (Some(i), Some(i));
                return None;
            }
            Pick::Wear(slot, _) => self.tries[slot] = None,
            // From the keyboard they go round in steps.
            Pick::Hue => {
                self.pull(p, (self.tone(now).0 + 1.0 / 24.0).fract(), true, now);
                return None;
            }
            Pick::Shade => {
                let to = self.tone(now).1 + 0.1;
                self.pull(p, if to > 1.0 { 0.0 } else { to }, true, now);
                return None;
            }
            _ => {}
        }
        self.can(p, now).then_some(p)
    }
    /// The space bar, or a click. Who has read enough can begin.
    fn tap(&mut self) {
        self.pushed = self.clock;
        if self.told {
            if self.over > LOOKS {
                self.over = SHOWS;
            }
        } else if self.ready > 0.15 {
            self.begun |= std::mem::take(&mut self.patient);
            self.ready = 0.15;
        } else if let Some(q) = self.game.as_mut().filter(|_| self.ready <= 0.0) {
            q.press();
        }
    }
    pub fn key(&mut self, key: VIRTUAL_KEY, now: &Now) -> Option<Pick> {
        (self.care, self.bunny) = (now.cfg.care, now.cfg.bunny);
        let now = &self.with(now);
        if self.typing.is_some() {
            if key == VK_RETURN || key == VK_ESCAPE {
                self.done(key == VK_RETURN);
            }
            return None;
        }
        if self.slip.typing {
            self.slip.typing = key != VK_ESCAPE;
            return (key == VK_RETURN && self.slip.hand_in()).then_some(Pick::Set(Item::Redeem));
        }
        if key == VK_ESCAPE {
            if self.folds() && matches!(self.kind, Kind::Breeds | Kind::Settings) {
                // Out of the way, and not the end of the program.
                return Some(Pick::Fold);
            }
            // One step back, and only then away.
            if matches!(self.kind, Kind::Rack(..)) {
                self.parts();
                return None;
            }
            if picks(self.kind) {
                let (to, at) = match self.kind {
                    Kind::Meet(_) => (Kind::Coats, now.who.1),
                    Kind::Coats => (Kind::Breeds, now.who.0),
                    Kind::Figures => (Kind::Settings, 1),
                    _ => (Kind::Settings, 0),
                };
                self.flip(to, self.focus.map(|_| at));
                return None;
            }
            if matches!(self.kind, Kind::Album(..)) {
                self.flip(Kind::Info, self.focus.map(|_| 0));
                return None;
            }
            return Some(Pick::Close);
        }
        if self.kind == Kind::Game {
            if key == VK_SPACE {
                self.tap();
            }
            return None;
        }
        let key = match key {
            VK_RETURN | VK_SPACE => return self.pick(self.focus?, now),
            VK_TAB if sys::shift() => VK_LEFT,
            VK_TAB => VK_RIGHT,
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => key,
            _ => return None,
        };
        // From one row of them to the next, whether one sees it already or not. Everything else goes to what is there.
        let pegs = if let Kind::Rack(slot, _) = self.kind { 1 + dress::of(slot).count() } else { 0 };
        let row = match (key, self.focus) {
            (VK_UP, Some(i)) if i < pegs && i >= PEGS => Some(i - PEGS),
            (VK_DOWN, Some(i)) if i < pegs && i / PEGS < (pegs - 1) / PEGS => Some((i + PEGS).min(pegs - 1)),
            _ => None,
        };
        let mut all = self.spots();
        all.iter_mut().enumerate().filter(|(i, s)| self.focus != Some(*i) && seen(s).is_none()).for_each(|(_, s)| s.0.x += 9e3);
        let first = if let Kind::Rack(_, by) = self.kind { (by / PEG.1).round() as usize * PEGS } else { 0 };
        let to = row.unwrap_or_else(|| self.focus.map_or(first, |i| next(i, key, &all)));
        // The button to buy is only there when there is something to buy.
        let there = |i: usize| match all[i].1 {
            Pick::Buy => self.buys().is_some(),
            Pick::Slide => false,
            Pick::Coat(_) => self.can(all[i].1, now),
            _ => true,
        };
        self.focus = Some(if there(to) {
            to
        } else if matches!(key, VK_LEFT | VK_RIGHT) {
            std::iter::successors(Some(to), |i| Some(next(*i, key, &all))).find(|i| there(*i)).unwrap_or(0)
        } else {
            self.focus.unwrap_or(0)
        });
        self.show();
        None
    }
    /// The coin of this game counts as soon as you have it, whatever becomes of the game.
    fn cash(&mut self) {
        if !self.cashed && self.game.as_ref().is_some_and(|q| q.prize == Prize::Won) {
            (self.paid, self.cashed) = (true, true);
        }
    }
    /// You have won one, since you were asked last.
    pub fn paid(&mut self) -> bool {
        std::mem::take(&mut self.paid)
    }
    /// So many of them fitted into the fridge.
    pub fn kept(&mut self, n: u32) {
        if let Some(q) = &mut self.game {
            q.spills = q.won.is_some_and(|w| w > n);
            q.won = q.won.map(|w| if w > 0 { n } else { 0 });
        }
    }
    /// The game goes on, if there is one.
    fn work(&mut self, dt: f32, w: &World) -> Option<(Food, u32)> {
        let mut made = None;
        self.clock += dt;
        // Whichever button it was that went down here.
        let hold = self.game.is_some() && self.listens() && [VK_SPACE, VK_LBUTTON, VK_RBUTTON].into_iter().any(sys::down);
        self.down = hold || self.clock - self.pushed < SINKS;
        if let Some(q) = &mut self.game {
            // It may also have ended with a key, between two pictures.
            let was = std::mem::replace(&mut self.told, q.over());
            if !self.patient {
                self.ready -= dt;
            }
            if self.ready <= 0.0 && !q.over() {
                // In small steps, however slow the pictures are.
                (0..4).for_each(|_| q.step(dt / 4.0, hold));
            }
            if q.over() && !was {
                self.told = true;
                made = Some((q.food, q.won.unwrap_or(0)));
            }
            if was {
                self.over += dt;
                if self.over > SHOWS {
                    // And back to the stove, for the next one.
                    self.game = None;
                    self.turn(Kind::Stove, w);
                }
            }
        }
        self.cash();
        made
    }
    /// Let time go by. What was cooked, once it is.
    pub fn frame(&mut self, dt: f32, w: &World, now: &Now) -> Option<(Food, u32)> {
        if !self.open {
            return None;
        }
        if self.left() {
            self.close();
            return None;
        }
        if std::mem::take(&mut self.turned) {
            self.stand(w);
            self.shown = None;
        }
        let mine = now.who;
        let now = &self.with(now);
        (self.care, self.bunny) = (now.cfg.care, now.cfg.bunny);
        self.pulling(now);
        if matches!(self.kind, Kind::Meet(_)) && self.turns {
            self.spin = (self.spin + dt * TAU / 9.0).rem_euclid(TAU);
        }
        if self.kind == Kind::Info && self.pulls != Some(Pick::Turn) {
            self.turn_back(dt);
        }
        self.glide(dt);
        if self.kind == Kind::Shut && stove(now.diary.months) == Kind::Stove {
            // Old enough, right now.
            self.turn(Kind::Stove, w);
        }
        let made = self.work(dt, w);
        let first = self.front == 0;
        let grows = self.age < GROWS;
        self.age += dt;
        let looked = self.over().or(self.focus).and_then(|i| self.spots().get(i).map(|s| s.1));
        let (k, of) = (self.k, size(self.kind));
        let (left, top) = (self.at.0 + RIM * k, self.at.1 + RIM * k);
        self.aside.frame(dt, looked.and_then(|p| about(p, now)), (left, top, left + of.0 * k, top + of.1 * k), w);
        let mut v = view(self.kind, now, self.over(), self.focus, sys::dark());
        if let Some(n) = self.typing.as_ref().or(self.named.as_ref()) {
            (v.name, v.typing) = (n.clone(), self.typing.is_some());
        }
        (v.picked, v.tone, v.buys) = (self.picked(now), self.tone(now), self.buys());
        v.mine = mine;
        v.folds = self.folds();
        v.slip = self.slip.clone();
        if matches!(self.kind, Kind::Meet(_)) {
            (v.spin, v.kid) = (self.spin, self.kid);
        }
        if self.kind == Kind::Info {
            v.spin = self.spin;
        }
        if self.lively() {
            v.t = self.clock;
        }
        if !grows && !first && self.kind != Kind::Game && self.shown.as_ref() == Some(&v) {
            return made;
        }
        let part = (self.age / GROWS).min(1.0);
        self.layer.solid = part;
        let k = self.k;
        let up = ((1.0 - part) * 7.0 * k).round();
        let (wide, high) = size(self.kind);
        let px = |u: f32| ((u + 2.0 * RIM) * k).ceil() as i32;
        let play = self.game.as_ref().map(|q| Play { q, ready: self.ready, over: self.over, t: self.clock, down: self.down });
        let done = self.layer.show(self.at.0 as i32, (self.at.1 + up) as i32, px(wide), px(high), |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, &v, play.as_ref())));
        self.shown = done.is_ok().then_some(v);
        if first {
            self.layer.raise();
            sys::to_front(self.layer.hwnd.0 as isize);
            self.front = sys::front();
        }
        made
    }
    /// Where it is on the desktop, without its shadow.
    pub fn whole(&self) -> Area {
        let ((x, y), (w, h), rim) = (self.at, size(self.kind), RIM * self.k);
        (x + rim, y + rim, x + rim + w * self.k, y + rim + h * self.k)
    }
    /// Where on the desktop all those are that are `so`, in one box. `None` while it still comes, or without any.
    fn find(&self, so: impl Fn(Pick) -> bool) -> Option<Area> {
        if !self.open || self.age < GROWS || self.turned {
            return None;
        }
        let all = self.spots().into_iter().filter(|s| so(s.1)).map(|s| s.0);
        let r = all.reduce(|a, b| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            bx(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
        })?;
        let ((x, y), k) = (self.at, self.k);
        Some((x + r.x * k, y + r.y * k, x + r.right() * k, y + r.bottom() * k))
    }
    /// The guide points at these.
    pub fn place(&self, of: &[Pick]) -> Option<Area> {
        self.find(|p| of.contains(&p))
    }
    /// And at the first thing one can have from the fridge or cook right now, without buying it.
    pub fn first(&self, now: &Now) -> Option<Area> {
        let p = self.spots().into_iter().map(|s| s.1).find(|p| match p {
            Pick::Cook(f) => now.dishes[*f as usize] && can(*p, self.kind, now),
            Pick::Serve(_) => can(*p, self.kind, now),
            _ => false,
        })?;
        self.place(&[p])
    }
    /// Which side of it that is for the guide.
    pub fn side(&self) -> Side {
        let any = |so: fn(&Pick) -> bool| self.spots().iter().any(|s| so(&s.1));
        match self.kind {
            _ if !self.open => Side::None,
            Kind::Care => Side::Care,
            Kind::Stove => Side::Stove,
            Kind::Game if self.patient => Side::Game,
            _ if any(|p| matches!(p, Pick::Serve(_))) => Side::Fridge,
            _ => Side::Other,
        }
    }
    /// It is on the first side of the card of a cat that you look after.
    #[cfg(test)]
    pub fn has(p: Pick) -> bool {
        spots(Kind::Care, true).iter().any(|s| s.1 == p)
    }
    /// What there is to say about what the pointer, or the keyboard, is at.
    pub fn hint(&self, now: &Now) -> Option<Hint> {
        if !self.open || self.age < GROWS || self.typing.is_some() || self.turned {
            return None;
        }
        let on = |r: Box2, title: &str, line: &str| {
            let (x, y) = (self.at.0 + r.x * self.k, self.at.1 + r.y * self.k);
            Some(Hint::new((x, y, x + r.w * self.k, y + r.h * self.k), title, line))
        };
        if let Some(i) = self.over().or(self.focus) {
            let s = self.spots()[i];
            let (r, p) = (seen(&s)?, s.1);
            let (title, line) = says(p, self.kind, &self.with(now))?;
            return on(r, &title, &line);
        }
        if self.kind != Kind::Info {
            return None;
        }
        let (r, title, line) = pet::hint(self.mouse.0 - RIM, self.mouse.1 - RIM, &self.shown.as_ref()?.facts.clone()?, now.vi)?;
        on(bx(r.x + RIM, r.y + RIM, r.w, r.h), &title, &line)
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        let mut some = Pantry::default();
        some.put(Food::Tuna, 2);
        some.put(Food::Salmon, 1);
        let mut stuffed = Pantry::default();
        while stuffed.put(Food::Kibble, 1) > 0 {}
        let (mut few, mut none) = (Goes::default(), Goes::default());
        [Food::Kibble, Food::Pate, Food::Salmon].iter().for_each(|f| _ = few.take(*f));
        Food::ALL.iter().for_each(|f| while none.take(*f) {});
        none.live(220.0);
        let mut worn = dress::BARE;
        [0, 4, 7].iter().for_each(|i| worn.wear(dress::slot(*i), Some(*i)));
        let (cfg, clad) = (Config::default(), Config { wear: worn, ..Config::default() });
        let open = Config { bunny: true, ..cfg.clone() };
        // Dressed, but nobody looks after it.
        let plain = Config { care: false, ..clad.clone() };
        let old = (0..9).map(|y| (if y == 0 { 1 } else { y * 12 }, 1.6, [Act::Wave, Act::Sleep, Act::Stretch, Act::Beg][y as usize % 4]));
        let photos = old.chain([(108, 2.0, Act::Sit), (120, 2.6, Act::Loaf), (132, 3.4, Act::Belly), (144, 3.0, Act::Sphinx)]);
        let photos: Vec<_> = photos.map(|(month, shape, act)| crate::diary::Photo { month, shape, mop: 0.0, act, wear: if month == 144 { worn } else { dress::BARE }, figure: if month == 120 { Figure::Long } else { Figure::Free } }).collect();
        let mut diary = Diary::default();
        (diary.with_you, diary.months, diary.ate, diary.ran, diary.photos) = (123000.0, 15.3, 2.5, 760.0, photos);
        diary.read("shape was", "2.5");
        let mut young = Diary::default();
        (young.with_you, young.photos) = (1500.0, diary.photos[..1].to_vec());
        let kitten = Diary::newborn();
        let shot = |name: &str, kind: Kind, goes: &Goes, over, focus, dark, vi, game: Option<(&Qte, f32, f32)>| {
            let new = name.contains("new");
            let now = Now {
                vi,
                name: if new { "" } else { "Mướp" },
                who: if dark { (2, 0) } else { (0, 1) },
                shape: if dark { 3.0 } else { 2.0 },
                weighs: if dark { 3.0 } else { 2.0 },
                mop: if name.ends_with("asks") { 0.6 } else { 0.0 },
                needs: if dark { [0.31, 0.12, 0.2] } else { [0.72, 0.55, 0.64] },
                fat: if dark { 3.0 } else { 2.0 },
                points: if new { 20.0 } else { 47.0 },
                level: if new { Level::Used } else { Level::Trusts },
                days: if new { 1 } else { 12 },
                diary: if name.contains("kitten") { &kitten } else if new { &young } else { &diary },
                wants: if name.ends_with("asks") { [true; 2] } else { [kind == Kind::Care && !dark, dark] },
                cfg: if name.contains("opened") { &open } else if name.contains("plain") { &plain } else if name.contains("dress") && !new || kind == Kind::Info && !new { &clad } else { &cfg },
                asleep: dark,
                drowsy: false,
                sleepy: 0.82,
                deep: dark,
                room: dark,
                pantry: if name.contains("coin") { &stuffed } else { &some },
                goes,
                coins: if new { crate::clock::GIFT } else if name.contains("buy") { 5 } else { 1285 },
                baked: name.contains("coin"),
                dishes: if name.contains("buy") { std::array::from_fn(|i| i == 0 || i == 2) } else { [true; 6] },
                things: std::array::from_fn(|i| if new { i == 3 } else { i < 24 && ![2, 6, 8].contains(&i) }),
                tries: match name {
                    "dress-new-tries" | "dress-new-tries-head" => [Some(2), None, None],
                    "dress-new-short" => [None, None, Some(8)],
                    "dress-dark-tries" | "dress-dark-tries-body" => [Some(2), None, Some(6)],
                    _ => [None; 3],
                },
            };
            let (w, h) = size(kind);
            let buys = if let Kind::Rack(slot, _) = kind { now.tries[slot] } else { None }.or(now.tries.iter().flatten().next().copied());
            let picked = coloured(kind, &now);
            let tone = picked.map_or((0.0, 0.5), |i| dress::unmix(now.cfg.wear.dye(i)));
            let kid = name.trim_end_matches("-dark") == "meet-new-kitten";
            // Another dress for the one that is there.
            let who = if kind == Kind::Meet(false) { (5, 1) } else { now.who };
            let slip = match name.trim_end_matches("-dark") {
                "settings-code" => Slip { text: "ABCD1234".into(), typing: true, came: None },
                "settings-wrong" => Slip { typing: true, came: Some(Came::Wrong), ..Slip::default() },
                "settings-opened" => Slip { came: Some(Came::Bunny), ..Slip::default() },
                "settings-asking" => Slip { text: "ABCD1234".into(), typing: false, came: Some(Came::Asking) },
                "settings-coins" => Slip { came: Some(Came::Coins(1, 50)), ..Slip::default() },
                "settings-silent" => Slip { text: "ABCD1234".into(), typing: false, came: Some(Came::Silent) },
                "settings-slow" => Slip { text: "ABCD1234".into(), typing: false, came: Some(Came::Slow) },
                _ => Slip::default(),
            };
            let v = View { slip, kid, who, spin: if new { 0.9 } else if name.contains("side") { TAU * 0.75 } else if name.contains("back") { TAU * 0.4 } else { 0.0 }, typing: name.ends_with("names"), picked, tone, buys, ..view(kind, &now, over, focus, dark) };
            let play = game.map(|(q, ready, over)| Play { q, ready, over, t: 0.7, down: q.held() });
            let note = over.or(focus).and_then(|i| about(spots(kind, now.cfg.care)[i].1, &now));
            let more = if note.is_some() { aside::GAP + aside::WIDE } else { 0.0 };
            sheet::png(&format!("{dir}/card-{name}.png"), ((w + more + 2.0 * RIM) * 1.5) as u32, ((h + 2.0 * RIM) * 1.5) as u32, 1.0, Some(if dark { 0x24313a } else { 0x5f8f86 }), |pen| {
                pen.at(0.0, 0.0, 1.5, |pen| paint(pen, &v, play.as_ref()));
                if let Some(n) = &note {
                    pen.at((RIM + w + aside::GAP) * 1.5, RIM * 1.5, 1.5, |pen| aside::paint(pen, n, dark));
                }
            })
        };
        shot("care", Kind::Care, &few, Some(0), None, false, true, None)?;
        shot("care-dark", Kind::Care, &few, Some(3), None, true, true, None)?;
        shot("care-new", Kind::Care, &few, None, None, false, true, None)?;
        shot("care-plain", Kind::Care, &few, Some(1), None, false, true, None)?;
        shot("care-plain-dark", Kind::Care, &few, None, Some(4), true, false, None)?;
        shot("info-plain", Kind::Info, &few, None, None, false, true, None)?;
        shot("settings-plain", Kind::Settings, &few, None, None, false, true, None)?;
        shot("settings-plain-dark", Kind::Settings, &few, None, None, true, false, None)?;
        shot("dress", Kind::Dress, &few, Some(1), None, false, true, None)?;
        shot("dress-dark", Kind::Dress, &few, None, Some(0), true, false, None)?;
        shot("dress-new", Kind::Dress, &few, None, None, false, true, None)?;
        shot("dress-new-tries", Kind::Dress, &few, Some(3), None, false, true, None)?;
        shot("dress-dark-tries", Kind::Dress, &few, None, None, true, false, None)?;
        shot("dress-head", Kind::Rack(0, 0.0), &few, Some(3), None, false, true, None)?;
        for (n, slot, by) in [("dress-head-2", 0, 1.3 * PEG.1), ("dress-head-3", 0, 3.0 * PEG.1), ("dress-neck-2", 1, 1.3 * PEG.1), ("dress-neck-3", 1, 3.0 * PEG.1), ("dress-dark-body-2", 2, 1.3 * PEG.1), ("dress-dark-body-3", 2, 3.0 * PEG.1)] {
            shot(n, Kind::Rack(slot, by), &few, None, None, n.contains("dark"), true, None)?;
        }
        shot("dress-neck", Kind::Rack(1, 0.0), &few, Some(22), None, false, true, None)?;
        shot("dress-dark-body", Kind::Rack(2, 0.0), &few, None, Some(10), true, false, None)?;
        shot("dress-new-head", Kind::Rack(0, 0.0), &few, None, None, false, true, None)?;
        shot("dress-new-tries-head", Kind::Rack(0, 0.0), &few, Some(15), None, false, true, None)?;
        shot("dress-new-short", Kind::Rack(2, 0.0), &few, None, None, false, true, None)?;
        shot("dress-dark-tries-body", Kind::Rack(2, 0.0), &few, Some(1), None, true, false, None)?;
        shot("info-new", Kind::Info, &few, Some(0), None, false, true, None)?;
        shot("info-names", Kind::Info, &few, None, None, false, true, None)?;
        shot("info", Kind::Info, &few, Some(6), None, false, true, None)?;
        shot("info-asks", Kind::Info, &few, None, None, false, true, None)?;
        shot("info-dark", Kind::Info, &few, None, Some(5), true, false, None)?;
        shot("album-new", Kind::Album(0, 1), &few, None, None, false, true, None)?;
        shot("album", Kind::Album(0, 2), &few, Some(1), None, false, true, None)?;
        shot("album-dark", Kind::Album(1, 3), &few, None, Some(1), true, false, None)?;
        shot("fridge", Kind::Fridge, &few, Some(3), None, false, true, None)?;
        shot("fridge-dark", Kind::Fridge, &few, None, Some(0), true, false, None)?;
        shot("fridge-soft", Kind::Soft, &few, Some(1), None, false, true, None)?;
        shot("fridge-soft-dark", Kind::Soft, &few, Some(0), None, true, false, None)?;
        shot("stove", Kind::Stove, &few, Some(4), None, false, true, None)?;
        shot("stove-rests", Kind::Stove, &none, Some(5), None, true, true, None)?;
        shot("stove-cook", Kind::Stove, &few, Some(5), None, false, true, None)?;
        shot("stove-buy", Kind::Stove, &few, Some(1), None, false, true, None)?;
        shot("stove-buy-dark", Kind::Stove, &few, None, Some(5), true, false, None)?;
        shot("stove-shut-kitten", Kind::Shut, &few, None, None, false, true, None)?;
        shot("stove-shut-kitten-dark", Kind::Shut, &few, Some(0), None, true, false, None)?;
        shot("fridge-water", Kind::Fridge, &few, Some(6), None, true, false, None)?;
        shot("fridge-mix", Kind::Fridge, &few, Some(1), None, false, false, None)?;
        shot("stove-coin", Kind::Stove, &few, Some(3), None, false, true, None)?;
        shot("stove-coin-dark", Kind::Stove, &few, None, None, true, false, None)?;
        shot("stove-over", Kind::Stove, &few, Some(6), None, false, true, None)?;
        shot("fridge-over-dark", Kind::Fridge, &few, None, Some(7), true, false, None)?;
        shot("settings", Kind::Settings, &few, Some(10), None, false, true, None)?;
        for (kind, name) in [(Kind::Care, "care"), (Kind::Info, "info"), (Kind::Breeds, "breeds"), (Kind::Dress, "dress")] {
            shot(&format!("{name}-kitten"), kind, &few, None, None, false, true, None)?;
        }
        shot("settings-who", Kind::Settings, &few, Some(0), None, false, true, None)?;
        shot("settings-dark", Kind::Settings, &few, None, Some(5), true, false, None)?;
        for name in ["settings-code", "settings-wrong", "settings-opened", "settings-asking", "settings-coins", "settings-silent", "settings-slow"] {
            shot(name, Kind::Settings, &few, None, None, false, true, None)?;
            shot(&format!("{name}-dark"), Kind::Settings, &few, None, None, true, false, None)?;
        }
        shot("breeds-opened", Kind::Breeds, &few, None, None, false, true, None)?;
        shot("figures-kitten", Kind::Figures, &few, None, None, false, true, None)?;
        for (kind, name) in [(Kind::Breeds, "breeds"), (Kind::Coats, "coats"), (Kind::Figures, "figures")] {
            shot(name, kind, &few, Some(3), None, false, true, None)?;
            shot(&format!("{name}-dark"), kind, &few, None, Some(1), true, false, None)?;
        }
        for name in ["meet", "meet-dress", "meet-kitten", "meet-side", "meet-back", "meet-new-kitten", "meet-new-grown-kitten"] {
            let kind = Kind::Meet(name.contains("new"));
            let yes = spots(kind, true).iter().position(|s| s.1 == Pick::Adopt);
            shot(name, kind, &few, None, None, false, true, None)?;
            shot(&format!("{name}-dark"), kind, &few, yes, None, true, false, None)?;
        }
        let mut dice = Dice::new(5);
        for (i, f) in Food::ALL.into_iter().enumerate() {
            // Before it begins, in the middle of it, right after a miss, and done.
            for (n, at) in ["ready", "good", "miss", "full"].into_iter().enumerate() {
                let mut q = Qte::with_coin(f, [0, 2, 4, 6][n], &mut dice);
                q.stage(n);
                shot(&format!("game-{}-{at}", f.id()), Kind::Game, &few, None, None, (i + n) % 2 == 1, n != 2, Some((&q, if n == 0 { 1.0 } else { 0.0 }, 0.0)))?;
            }
        }
        for (name, won, spills) in [("both", 2, false), ("alone", 0, false), ("spills", 0, true)] {
            let mut q = Qte::with_coin(Food::Pate, 0, &mut dice);
            (q.won, q.prize, q.spills) = (Some(won), Prize::Won, spills);
            shot(&format!("won-coin-{name}"), Kind::Game, &few, None, None, false, true, Some((&q, 0.0, 0.8)))?;
        }
        for won in 0..3 {
            let mut q = Qte::new(Food::Pate, 0, &mut dice);
            q.won = Some(won);
            shot(&format!("won-{won}"), Kind::Game, &few, None, None, won == 1, true, Some((&q, 0.0, 0.8)))?;
        }
        Ok(())
    }
}

/// A game as far as it is.
struct Play<'a> {
    q: &'a Qte,
    ready: f32,
    over: f32,
    t: f32,
    down: bool,
}

fn paint(pen: &Pen, v: &View, play: Option<&Play>) {
    let c: &Colours = if v.dark { &DARK } else { &LIGHT };
    let t = |en: &'static str, vi: &'static str| if v.vi { vi } else { en };
    let (wide, high) = size(v.kind);
    // The ears are above it.
    let ears = if v.kind == Kind::Info { pet::EARS } else { 0.0 };
    let card = bx(RIM, RIM + ears, wide, high - ears);
    for i in 0..6 {
        let by = 9.0 - i as f32 * 1.7;
        pen.round_box(bx(card.x - by, card.y - by + 3.0, card.w + by * 2.0, card.h + by * 2.0 - 1.0), 16.0 + by, Ink(0x000000, 0.035));
    }
    pen.round_box(card, 16.0, ink(c.card));
    pen.round_edge(bx(card.x + 0.5, card.y + 0.5, card.w - 1.0, card.h - 1.0), 15.5, 1.0, ink(c.line));
    if v.kind == Kind::Info {
        pen.at(RIM, RIM, 1.0, |pen| pet::ears(pen, c, v.who));
    }
    let title = match v.kind {
        Kind::Care | Kind::Info => "",
        Kind::Fridge | Kind::Soft => t("Fridge", "Tủ lạnh"),
        Kind::Stove | Kind::Shut => t("Cook", "Nấu ăn"),
        Kind::Album(..) => t("Photos", "Ảnh của mèo"),
        Kind::Game => play.map_or("", |p| p.q.food.name(v.vi)),
        Kind::Settings => t("Settings", "Cài đặt"),
        Kind::Breeds => t("Choose a breed", "Chọn giống mèo"),
        Kind::Coats => t("Choose a coat", "Chọn màu lông"),
        Kind::Figures => t("Choose a figure", "Chọn dáng mèo"),
        Kind::Meet(true) => t("This one?", "Chọn bé này nhé?"),
        Kind::Meet(false) => t("This look?", "Đổi sang dáng này nhé?"),
        Kind::Dress => t("Clothes", "Trang phục"),
        Kind::Rack(slot, _) => t(SLOTS[slot].0, SLOTS[slot].1),
    };
    let from = match v.kind {
        Kind::Dress => STAGE + 22.0,
        Kind::Rack(..) => SHELF + 36.0,
        Kind::Album(..) | Kind::Breeds | Kind::Coats | Kind::Meet(_) | Kind::Figures => 44.0,
        _ => 20.0,
    };
    pen.text(title, bx(RIM + from, RIM + 9.0, wide - 80.0, 28.0), FONT, 14.0, 650, Align::Left, ink(c.text));
    pen.text(&v.note, bx(RIM + 80.0, RIM + 9.0, wide - 80.0 - 82.0, 28.0), FONT, 12.0, 400, Align::Right, ink(c.dim));
    let looked = v.over.or(v.focus);
    if matches!(v.kind, Kind::Care | Kind::Info) {
        head(pen, c, v, looked);
    }
    if matches!(v.kind, Kind::Dress | Kind::Rack(..)) {
        wardrobe(pen, c, v);
    }
    if matches!(v.kind, Kind::Meet(_)) {
        meet(pen, c, v, looked.map(|i| all_spots(v.kind, v.care, v.folds, v.bunny)[i].1));
    }
    if let Kind::Album(at, of) = v.kind {
        let bright = if v.dark { YARN } else { 0xc07a10 };
        pen.at(RIM, RIM, 1.0, |pen| pet::album(pen, c, &v.photos, v.who, v.dark, v.vi, bright));
        if of > 1 {
            pen.text(&format!("{}/{of}", at + 1), bx(RIM + wide - 70.0, RIM + high - 36.0, 32.0, 28.0), FONT, 12.0, 400, Align::Center, ink(c.dim));
        }
    }
    if v.kind == Kind::Info {
        let r = pet::ACTIONS;
        pen.round_box(bx(RIM + r.x, RIM + r.y, r.w, r.h), r.h / 2.0, ink(tint(c, DOES[v.dark as usize])));
    }
    if v.kind == Kind::Care {
        for (i, (name, colour, _)) in groups(v.care).iter().enumerate() {
            let r = group(i, v.care);
            pen.round_box(r, 13.0, ink(tint(c, colour[v.dark as usize])));
            pen.text(t(name.0, name.1), bx(r.x + 12.0, r.y + 5.0, r.w - 24.0, 20.0), FONT, 12.0, 650, Align::Left, ink(c.text));
        }
    }
    if let Some(p) = &v.prefs {
        let at = looked.map(|i| all_spots(v.kind, v.care, v.folds, v.bunny)[i].1).and_then(|p| if let Pick::Set(i) = p { Some(i) } else { None });
        p.paint(pen, c, RIM + 12.0, RIM + HEAD + WHO, WIDE - 24.0, at, &v.slip, v.vi);
    }
    if let Some(p) = play {
        arcade::paint(pen, c, p.q, field(), p.ready, p.over, p.t, Fan { who: v.who, shape: v.shape, figure: v.figure, mop: v.mop, young: v.young, wear: v.wear }, v.dark, v.vi);
        arcade::press(pen, p.q, arcade::button(field()), looked == Some(0), p.down, v.vi);
    }
    if v.kind == Kind::Stove && v.note.is_empty() && v.dishes.contains(&false) {
        purse(pen, c, bx(RIM + wide - 164.0, RIM + 10.0, 82.0, 26.0), v.coins, false);
    }
    if v.kind == Kind::Shut {
        let paint = FOOD[v.dark as usize];
        let (x, y, back) = (RIM + wide / 2.0, RIM + HEAD + 34.0, tint(c, paint));
        pen.oval(x, y, 32.0, 32.0, ink(back));
        pen.at(x, y, 1.5, |pen| glyphs::paint(pen, Glyph::Stove, 0.0, 0.0, paint, back));
        // A lock on it.
        pen.oval(x + 25.0, y + 21.0, 13.0, 13.0, ink(c.card));
        pen.oval(x + 25.0, y + 21.0, 11.0, 11.0, ink(paint));
        pen.text("\u{E72E}", bx(x + 14.0, y + 10.0, 22.0, 22.0), ICONS, 11.0, 400, Align::Center, ink(c.card));
        let line = if v.vi { format!("Mèo đủ {WEANED} tháng tuổi mới nấu được") } else { format!("Unlocked when it is {WEANED} months old") };
        pen.text(&line, bx(RIM + 8.0, y + 40.0, wide - 16.0, 22.0), FONT, 13.0, 650, Align::Center, ink(c.text));
        let left = wait(v.opens, v.vi);
        let line = if v.vi { format!("Còn khoảng {left} nữa") } else { format!("In about {left}") };
        pen.text(&line, bx(RIM + 8.0, y + 62.0, wide - 16.0, 20.0), FONT, 12.0, 400, Align::Center, ink(c.dim));
    }
    if v.kind == Kind::Soft {
        let line = if v.vi { format!("Đủ {WEANED} tháng tuổi, mèo ăn được mọi món") } else { format!("From {WEANED} months on it eats everything") };
        pen.text(&line, bx(RIM + 12.0, RIM + high - LATER - 9.0, wide - 24.0, LATER), FONT, 11.0, 400, Align::Center, ink(c.dim));
    }
    for (i, (r, pick)) in all_spots(v.kind, v.care, v.folds, v.bunny).into_iter().enumerate() {
        let on = looked == Some(i);
        let x = r.x + r.w / 2.0;
        match pick {
            Pick::Serve(f) if f.endless() => {
                if on {
                    pen.round_box(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 12.0, ink(c.track));
                }
                // There is no number below it, so it stands a little lower.
                goods::paint(pen, Good::of(f), x, r.y + 54.0, 1.15, 1.0);
                pen.text(f.name(v.vi), bx(r.x, r.y + 56.0, r.w, 18.0), FONT, 12.0, 650, Align::Center, ink(c.text));
            }
            Pick::Serve(f) | Pick::Cook(f) => {
                let (n, rests, can) = (v.has[f as usize], v.rests[f as usize], v.can[f as usize]);
                if on && can {
                    pen.round_box(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 12.0, ink(c.track));
                }
                goods::paint(pen, Good::of(f), x, r.y + 47.0, 1.15, match can {
                    true if v.kind == Kind::Stove && !v.dishes[f as usize] => 0.55,
                    true => 1.0,
                    false => 0.28,
                });
                let name = f.name(v.vi);
                let size = 12.0 * ((r.w - 6.0) / pen.wide(name, FONT, 12.0, 650).max(1.0)).min(1.0);
                pen.text(name, bx(r.x - 4.0, r.y + 49.0, r.w + 8.0, 18.0), FONT, size, 650, Align::Center, ink(if can { c.text } else { c.dim }));
                if v.kind == Kind::Stove && !v.dishes[f as usize] {
                    // What it costs, in place of how often.
                    let price = DISHES[f as usize].to_string();
                    let from = x - (pen.wide(&price, FONT, 12.0, 650) + 15.0) / 2.0;
                    coin::one(pen, from + 5.5, r.y + 73.0, 5.5);
                    pen.text(&price, bx(from + 15.0, r.y + 64.5, 40.0, 17.0), FONT, 12.0, 650, Align::Left, ink(if can { c.text } else { c.dim }));
                    if v.focus == Some(i) {
                        pen.round_edge(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 11.0, 2.0, ink(if v.dark { c.text } else { YARN }));
                    }
                    continue;
                }
                // In words, so that it cannot be taken for anything else.
                let left = match (v.kind == Kind::Stove, n) {
                    (true, 0) => format!("{} {}", t("in", "chờ"), wait(rests, v.vi)),
                    (true, 1) => t("1 go", "1 lượt").to_string(),
                    (true, n) => format!("{n} {}", t("goes", "lượt")),
                    (false, 0) => t("none", "hết").to_string(),
                    (false, n) => format!("{n} {}", t(if n == 1 { "portion" } else { "portions" }, "phần")),
                };
                pen.text(&left, bx(r.x, r.y + 65.0, r.w, 16.0), FONT, 11.0, 400, Align::Center, ink(c.dim));
            }
            Pick::Set(_) | Pick::Push => {}
            Pick::Fold => {
                if on {
                    pen.round_box(r, 14.0, ink(c.track));
                }
                pen.text("\u{E921}", r, ICONS, 11.0, 400, Align::Center, ink(if on { c.text } else { c.dim }));
            }
            Pick::Close => {
                if on {
                    pen.round_box(r, 14.0, ink(c.track));
                }
                pen.text("\u{E711}", r, ICONS, 11.0, 400, Align::Center, ink(if on { c.text } else { c.dim }));
            }
            Pick::Fridge | Pick::Stove if v.kind != Kind::Care => {
                let paint = FOOD[v.dark as usize];
                let back = if on { c.track } else { tint(c, paint) };
                pen.round_box(r, 14.0, ink(back));
                let glyph = if pick == Pick::Fridge { Glyph::Fridge } else { Glyph::Stove };
                pen.at(x, r.y + r.h / 2.0, 0.8, |pen| glyphs::paint(pen, glyph, 0.0, 0.0, paint, back));
            }
            Pick::Breeds if v.kind == Kind::Settings => who(pen, c, v, r, on),
            Pick::Breed(i) => cat_of(pen, c, v, r, &BREEDS[i].plain, t(BREEDS[i].en, BREEDS[i].vi), None, (i == v.mine.0, on)),
            Pick::Figure(f) => cat_of(pen, c, v, r, of(v.who), f.name(v.vi), Some(f), (f == v.figure, on)),
            Pick::Coat(i) => {
                if let Some(f) = BREEDS[v.who.0].coats.get(i) {
                    cat_of(pen, c, v, r, f, t(f.en, f.vi), None, ((v.who.0, i) == v.mine, on));
                }
            }
            Pick::Leaf(_) | Pick::Info | Pick::Back | Pick::Breeds if matches!(v.kind, Kind::Album(..)) || picks(v.kind) => {
                if on {
                    pen.round_box(r, 14.0, ink(c.track));
                }
                pen.text(if pick == Pick::Leaf(1) { "\u{E76C}" } else { "\u{E76B}" }, r, ICONS, 12.0, 400, Align::Center, ink(if on { c.text } else { c.dim }));
            }
            Pick::Water => {
                if on {
                    pen.round_box(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 12.0, ink(c.track));
                }
                goods::bowl(pen, Fill::Water, 1.0, r.x + r.w / 6.0, r.y + 33.0, 1.3);
                let (name, x) = (t("Water", "Nước"), r.x + r.w / 3.0 + 8.0);
                pen.text(name, bx(x, r.y, 80.0, r.h), FONT, 12.0, 650, Align::Left, ink(c.text));
            }
            Pick::Park => {
                let paint = PARK[v.dark as usize];
                let back = if on { c.track } else { tint(c, paint) };
                pen.round_box(r, 13.0, ink(back));
                glyphs::paint(pen, Glyph::Park, r.x + 27.0, r.y + r.h / 2.0, paint, back);
                let name = t("The park", "Công viên");
                let w = pen.wide(name, FONT, 13.0, 650);
                pen.text(name, bx(r.x + 48.0, r.y, w + 6.0, r.h - 1.0), FONT, 13.0, 650, Align::Left, ink(c.text));
                pen.text(t("play with everybody's cats", "chơi với mèo của mọi người"), bx(r.x + 60.0 + w, r.y, r.w - w - 96.0, r.h - 1.0), FONT, 12.0, 400, Align::Left, ink(c.dim));
                pen.text("\u{E76C}", bx(r.right() - 34.0, r.y, 20.0, r.h), ICONS, 11.0, 400, Align::Center, ink(c.dim));
            }
            // They are part of the head, of the wardrobe, or beside the cat you have chosen.
            Pick::Turn | Pick::Raise(_) | Pick::Adopt => {}
            Pick::Name | Pick::Info | Pick::Photos | Pick::Leaf(_) | Pick::Settings | Pick::Quit | Pick::Purse | Pick::Back => {}
            Pick::Part(_) | Pick::Parts | Pick::Slide | Pick::Wear(..) | Pick::Dye(_) | Pick::Hue | Pick::Shade | Pick::Buy => {}
            _ => {
                let paint = GROUPS.iter().find(|g| g.2.contains(&pick)).map_or(c.text, |g| g.1[v.dark as usize]);
                let back = if on { c.card } else { tint(c, paint) };
                let (glyph, name) = match pick {
                    Pick::Fridge => (Glyph::Fridge, t("Fridge", "Tủ lạnh")),
                    Pick::Stove => (Glyph::Stove, t("Cook", "Nấu ăn")),
                    Pick::Comb => (Glyph::Comb, t("Comb", "Lược")),
                    Pick::Toys => (Glyph::Toys, t("Toys", "Đồ chơi")),
                    Pick::Guest => (Glyph::Guest, t("Visitor", "Khách")),
                    Pick::Home => (Glyph::Home, t("Go home", "Về ổ")),
                    Pick::Dress => (Glyph::Dress, t("Wardrobe", "Tủ đồ")),
                    Pick::Room => (Glyph::Room, if v.room { t("Shut room", "Cất phòng") } else { t("Room", "Mở phòng") }),
                    Pick::Faces => (Glyph::Faces, t("Expressions", "Biểu cảm")),
                    Pick::Nap if v.asleep && !v.deep => (Glyph::Wake, t("Wake up", "Dậy")),
                    Pick::Nap => (Glyph::Nap, t("Nap", "Ngủ")),
                    _ if v.deep => (Glyph::Wake, t("Wake up", "Dậy")),
                    _ => (Glyph::Deep, t("Deep sleep", "Ngủ sâu")),
                };
                if v.kind == Kind::Info {
                    // All in one line: the picture is small, and what it is called stands beside it.
                    if on {
                        pen.round_box(bx(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0), r.h / 2.0 - 2.0, ink(back));
                    }
                    let name = if pick == Pick::Faces { t("Faces", "Biểu cảm") } else { name };
                    let (icon, room) = (19.0, r.w - 9.0);
                    let size = 12.5 * ((room - icon) / pen.wide(name, FONT, 12.5, 400).max(1.0)).min(1.0);
                    let wide = pen.wide(name, FONT, size, 400);
                    let from = x - (icon + wide) / 2.0;
                    pen.at(from + 7.0, r.y + r.h / 2.0, 0.74, |pen| glyphs::paint(pen, glyph, 0.0, 0.0, paint, back));
                    pen.text(name, bx(from + icon, r.y, wide + 6.0, r.h - 1.0), FONT, size, 400, Align::Left, ink(c.text));
                } else {
                    if on {
                        pen.round_box(bx(r.x + 1.0, r.y, r.w - 2.0, r.h), 10.0, ink(back));
                    }
                    glyphs::paint(pen, glyph, x, r.y + 21.0, paint, back);
                    if pick == Pick::Fridge && (v.wants[0] || v.wants[1]) {
                        pen.oval(x + 13.0, r.y + 10.0, 3.4, 3.4, ink(crate::paw::ASKS));
                    }
                    pen.text(name, bx(r.x - 4.0, r.y + 37.0, r.w + 8.0, 17.0), FONT, 12.0, 400, Align::Center, ink(c.text));
                }
            }
        }
        if v.focus == Some(i) {
            pen.round_edge(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 11.0, 2.0, ink(if v.dark { c.text } else { YARN }));
        }
    }
}

/// The first line of the settings: the cat as it is, and that there are others.
fn who(pen: &Pen, c: &Colours, v: &View, r: Box2, on: bool) {
    let t = |en: &'static str, vi: &'static str| if v.vi { vi } else { en };
    let back = if on { c.track } else { tint(c, HOUSE[v.dark as usize]) };
    pen.round_box(r, 13.0, ink(back));
    if v.dark {
        pen.haze(r.x + 30.0, r.y + 24.0, 25.0, 22.0, Ink(0xd8c4ae, 0.3));
    }
    pen.at(r.x + 30.0, r.bottom() - 6.0, 0.42, |pen| {
        cat::paint(pen, &Look { breed: of(v.who), pose: of(v.who).pose(Act::Sit, 0.0, 0.0).aged(v.young).built(v.figure), t: 0.0, face: 1.0, spin: 0.0, shadow: 0.7, behind: false, shape: v.shape, mop: 0.0, wear: dress::BARE, keep: true })
    });
    let (breed, coat) = (&BREEDS[v.who.0], of(v.who));
    let wide = r.w - 60.0 - 100.0;
    let says = |y: f32, s: &str, size: f32, weight: u16, colour: u32| {
        // A long one gets smaller, so that it stays in its line.
        let size = size * (wide / pen.wide(s, FONT, size, weight).max(1.0)).min(1.0);
        pen.text(s, bx(r.x + 60.0, r.y + y, wide + 6.0, 20.0), FONT, size, weight, Align::Left, ink(colour));
    };
    says(5.0, t(breed.en, breed.vi), 13.0, 650, c.text);
    says(23.0, t(coat.en, coat.vi), 12.0, 400, c.dim);
    pen.text(t("Change", "Đổi mèo"), bx(r.right() - 104.0, r.y, 72.0, r.h), FONT, 12.5, 650, Align::Right, ink(c.text));
    pen.text("\u{E76C}", bx(r.right() - 30.0, r.y, 20.0, r.h), ICONS, 11.0, 400, Align::Center, ink(c.dim));
}
/// One cat to choose, with its name below it. All breeds are the same grey: what counts there is the shape.
/// In a `figure` it is yours, as old as it is, and stands, so that one sees its legs and its back.
#[allow(clippy::too_many_arguments)]
fn cat_of(pen: &Pen, c: &Colours, v: &View, r: Box2, f: &'static Fur, name: &str, figure: Option<Figure>, (mine, over): (bool, bool)) {
    let (x, y) = (r.x + r.w / 2.0, r.y + 68.0);
    // Whoever is looked at moves.
    let waves = over && v.t > 0.0;
    let t = if waves { v.t } else { r.x * 0.01 + r.y * 0.003 };
    // Black and brown cats need some light behind them on a dark card.
    if v.dark {
        pen.haze(x + 2.0, y - 26.0, 45.0, 42.0, Ink(0xd8c4ae, 0.3));
    }
    if mine {
        pen.oval(x, y + 2.0, 30.0, 7.5, ink(0xc9861a));
        pen.oval(x, y, 30.0, 7.5, ink(YARN));
    }
    let shadow = if mine { 0.4 } else { 0.8 };
    let (pose, shape, k) = match figure {
        Some(built) => {
            let pose = if waves { f.pose(Act::Walk, t, t * 1.3) } else { f.pose(Act::Stand, 0.0, 0.0) };
            (pose.aged(v.young).built(built), built.fat().unwrap_or(v.weighs), (0.64 + 0.5 * v.young) * tall(v.young))
        }
        None => (f.pose(if waves { Act::Wave } else { Act::Sit }, t, 0.0), 2.0, 0.64),
    };
    pen.at(x + 2.0, y, k, |pen| {
        cat::paint(pen, &Look { breed: f, pose, t, face: 1.0, spin: 0.0, shadow, behind: false, shape, mop: 0.0, wear: dress::BARE, keep: !waves })
    });
    pen.text(name, bx(r.x + 1.0, y + 9.0, r.w - 2.0, 26.0), FONT, 11.0, if mine { 650 } else { 400 }, Align::Below, ink(if mine || over { c.text } else { c.dim }));
}
/// The cat you have chosen on its turntable. Beside it how old it is to be, or, if you have one already, that it is still the same.
fn meet(pen: &Pen, c: &Colours, v: &View, at: Option<Pick>) {
    let t = |en: &'static str, vi: &'static str| if v.vi { vi } else { en };
    let (f, breed) = (of(v.who), &BREEDS[v.who.0]);
    let new = v.kind == Kind::Meet(true);
    // Yours keeps its age, its belly and its clothes.
    let (shape, figure, wear) = if new { (2.0, Figure::Free, dress::BARE) } else { (v.shape, v.figure, v.worn) };
    let aged = |kid: bool| if new && !kid { 0.0 } else { v.young };
    let look = |f: &'static Fur, young: f32, spin: f32, keep: bool| {
        (Look { breed: f, pose: f.pose(Act::Sit, 0.0, 0.0).aged(young).built(figure), t: 0.0, face: 1.0, spin, shadow: 0.8, behind: false, shape, mop: 0.0, wear, keep }, tall(young))
    };
    let stage = turntable();
    let [wall, moon, floor] = if v.dark { [0x3f6660, 0x55807a, 0x2f4e4a] } else { [0x7fb3a8, 0xa3cbc2, 0x5f978c] };
    let (mid, ground) = (stage.x + stage.w / 2.0, stage.bottom() - 40.0);
    pen.round_box(stage, 12.0, ink(floor));
    pen.within(bx(stage.x, stage.y, stage.w, stage.h - 62.0), |pen| {
        pen.round_box(stage, 12.0, ink(wall));
        pen.oval(mid, ground - 72.0, 78.0, 78.0, ink(moon));
    });
    // It stands on a plate that goes round.
    pen.oval(mid, ground + 5.0, 74.0, 17.0, ink(0xc9861a));
    pen.oval(mid, ground, 74.0, 17.0, ink(YARN));
    // A kitten a little closer, or there would not be much to see.
    let (l, k) = look(f, aged(v.kid), v.spin, false);
    pen.at(mid, ground + 4.0, (1.62 + 0.5 * aged(v.kid)) * k, |pen| cat::paint(pen, &l));
    pen.text(t("Pull it to turn it round", "Kéo để xoay mèo"), bx(stage.x, stage.bottom() - 21.0, stage.w, 18.0), FONT, 11.5, if at == Some(Pick::Turn) { 650 } else { 400 }, Align::Center, ink(0xffffff));

    let r = beside();
    let fit = |s: &str, size: f32, weight: u16, wide: f32| size * (wide / pen.wide(s, FONT, size, weight).max(1.0)).min(1.0);
    let name = format!("{}, {}", t(breed.en, breed.vi), t(f.en, f.vi).to_lowercase());
    pen.text(&name, bx(r.x, r.y - 3.0, r.w, 22.0), FONT, fit(&name, 15.0, 650, r.w - 2.0), 650, Align::Left, ink(c.text));
    let still = match (v.name.as_str(), v.vi) {
        ("", true) => "Vẫn là bé nhà bạn, chỉ khác vẻ ngoài.".into(),
        ("", false) => "Still your cat, it only looks different.".into(),
        (name, true) => format!("Vẫn là {name}, chỉ khác vẻ ngoài."),
        (name, false) => format!("Still {name}, it only looks different."),
    };
    let says = match (new, v.kid) {
        (false, _) => [still.as_str(), t("Age, affection, photos, coins and clothes stay", "Tuổi, tình cảm, ảnh, xu và đồ vẫn nguyên")],
        (_, true) if !v.care => [t("It stays this small", "Bé sẽ không lớn thêm,"), t("until you look after it: see the settings", "tới khi bạn bật Chế độ nuôi mèo")],
        (_, true) => [t("You see it grow, little by little.", "Bạn sẽ thấy bé lớn lên từng chút một."), t("Half grown after 3 hours, a cat after 11", "Mở app 3 giờ là mèo nhỡ, 11 giờ là mèo lớn")],
        (_, false) => [t("Grown up at once,", "Lớn sẵn, nuôi được ngay."), t("without its time as a kitten", "Bỏ qua khoảng thời gian còn bé")],
    };
    for (i, s) in says.iter().enumerate() {
        pen.text(s, bx(r.x, r.y + 19.0 + i as f32 * 16.0, r.w, 17.0), FONT, fit(s, 12.0, 400, r.w - 2.0), 400, Align::Left, ink(c.dim));
    }
    if !new {
        // Before and after, and just as old.
        pen.round_box(bx(r.x, half(0).y, r.w, half(0).h), 12.0, ink(tint(c, HOUSE[v.dark as usize])));
        for (i, who, name) in [(0, v.mine, t("Now", "Bây giờ")), (1, v.who, t("After", "Sau khi đổi"))] {
            let b = half(i);
            let x = b.x + b.w / 2.0;
            if v.dark {
                pen.haze(x, b.y + 36.0, 36.0, 30.0, Ink(0xd8c4ae, 0.3));
            }
            let (l, k) = look(of(who), v.young, 0.0, true);
            // Two kittens a little closer, as on the turntable.
            pen.at(x, b.y + 59.0, (0.54 + 0.3 * v.young) * k, |pen| cat::paint(pen, &l));
            pen.text(name, bx(b.x, b.y + 63.0, b.w, 18.0), FONT, 12.5, 650, Align::Center, ink(c.text));
            pen.text(&crate::diary::age(v.months, v.vi), bx(b.x, b.y + 79.0, b.w, 16.0), FONT, 11.0, 400, Align::Center, ink(c.dim));
        }
        pen.text("\u{E76C}", bx(r.x, half(0).y + 26.0, r.w, 20.0), ICONS, 12.0, 400, Align::Center, ink(c.dim));
    }
    for (b, p) in all_spots(v.kind, v.care, v.folds, v.bunny) {
        let on = at == Some(p);
        match p {
            Pick::Raise(kid) => {
                let mine = kid == v.kid;
                pen.round_box(b, 12.0, ink(if on || mine { c.track } else { tint(c, HOUSE[v.dark as usize]) }));
                if mine {
                    pen.round_edge(bx(b.x + 1.0, b.y + 1.0, b.w - 2.0, b.h - 2.0), 11.0, 2.0, ink(if v.dark { c.text } else { YARN }));
                }
                let x = b.x + b.w / 2.0;
                if v.dark {
                    pen.haze(x, b.y + 36.0, 36.0, 30.0, Ink(0xd8c4ae, 0.3));
                }
                // Beside one another as large as they are.
                let (l, k) = look(f, aged(kid), 0.0, true);
                pen.at(x, b.y + 59.0, 0.54 * k, |pen| cat::paint(pen, &l));
                pen.text(if kid { t("From a kitten", "Nuôi từ bé") } else { t("Grown up", "Trưởng thành") }, bx(b.x, b.y + 63.0, b.w, 18.0), FONT, 12.5, 650, Align::Center, ink(c.text));
                let age = crate::diary::age(if kid { v.months } else { ADULT as u32 }, v.vi);
                pen.text(&age, bx(b.x, b.y + 79.0, b.w, 16.0), FONT, 11.0, 400, Align::Center, ink(c.dim));
            }
            Pick::Adopt => {
                pen.round_box(b, 12.0, ink(YARN));
                if on {
                    pen.round_box(b, 12.0, Ink(0x000000, 0.08));
                }
                pen.text(if new { t("Yes, this one", "Chọn bé này") } else { t("Yes, change", "Đổi sang dáng này") }, b, FONT, 13.5, 650, Align::Center, ink(0x33240c));
            }
            _ => {}
        }
    }
}
/// The cat, what it is called, and what else there is to know and to see.
fn head(pen: &Pen, c: &Colours, v: &View, looked: Option<usize>) {
    let t = |en: &'static str, vi: &'static str| if v.vi { vi } else { en };
    let all = all_spots(v.kind, v.care, v.folds, v.bunny);
    let title = title(v.kind);
    let at = looked.map(|i| all[i].1);
    if let Some(f) = &v.facts {
        let bright = if v.dark { YARN } else { 0xc07a10 };
        pen.at(RIM, RIM, 1.0, |pen| pet::paint(pen, c, f, v.who, (v.shape, v.mop, v.young, v.spin), v.figure, v.wear, v.dark, bright));
    } else {
        let ground = RIM + TOP - 5.0;
        if v.dark {
            // Black and brown cats need some light behind them.
            pen.haze(RIM + 36.0, RIM + 32.0, 30.0, 27.0, Ink(0xd8c4ae, 0.3));
        }
        pen.at(RIM + 36.0, ground, 0.54, |pen| {
            cat::paint(pen, &Look { breed: of(v.who), pose: of(v.who).pose(Act::Sit, 0.0, 0.0).aged(v.young).built(v.figure), t: 0.0, face: 1.0, spin: 0.0, shadow: 0.7, behind: false, shape: v.shape, mop: v.mop, wear: v.wear, keep: true })
        });
    }
    // Without a name it is what it is, and on the other side you can give it one.
    let (bare, info) = (v.name.is_empty(), v.kind == Kind::Info);
    let inner = title.w - if info { 38.0 } else { 16.0 };
    if at == Some(Pick::Name) || v.typing {
        pen.round_box(title, 9.0, ink(c.track));
    }
    let breed = &BREEDS[v.who.0];
    let asks = bare && info && !v.typing;
    let said = if asks {
        t("Name your cat", "Đặt tên cho mèo")
    } else if bare && !v.typing {
        t(breed.en, breed.vi)
    } else {
        &v.name
    };
    let (size, weight) = if asks { (14.0, 400) } else { (17.0, 650) };
    // A long one gets smaller, so that it stays in its line.
    let size = size * (inner / pen.wide(said, FONT, size, weight).max(1.0)).min(1.0);
    pen.text(said, bx(title.x + 8.0, title.y, inner + 8.0, title.h), FONT, size, weight, Align::Left, ink(if asks { c.dim } else { c.text }));
    if info && !v.typing {
        // Right behind it.
        let x = (title.x + 8.0 + pen.wide(said, FONT, size, weight) + 4.0).min(title.right() - 28.0);
        pen.text("\u{E70F}", bx(x, title.y, 24.0, title.h), ICONS, 12.0, 400, Align::Center, ink(if at == Some(Pick::Name) { c.text } else { c.dim }));
    }
    if v.typing {
        let x = title.x + 9.5 + pen.wide(&v.name, FONT, size, weight);
        pen.line(&[(x, title.y + 7.5), (x, title.bottom() - 7.5)], 1.4, ink(c.text));
    }
    if !info && v.care {
        purse(pen, c, pouch(), v.coins, at == Some(Pick::Purse));
    }
    for (r, pick) in all.iter().filter(|s| matches!(s.1, Pick::Info | Pick::Photos | Pick::Settings | Pick::Quit)) {
        let (on, open) = (at == Some(*pick), *pick == Pick::Info && v.kind == Kind::Info);
        if on || open {
            pen.round_box(*r, 17.0, ink(c.track));
        }
        let paint = if on && *pick == Pick::Quit {
            BAD
        } else if on || open {
            if v.dark {
                YARN
            } else {
                0xc07a10
            }
        } else {
            c.text
        };
        let glyph = match pick {
            Pick::Info => Glyph::Info,
            Pick::Photos => Glyph::Photos,
            Pick::Settings => Glyph::Settings,
            _ => Glyph::Quit,
        };
        pen.at(r.x + r.w / 2.0, r.y + r.h / 2.0, 1.0, |pen| glyphs::paint(pen, glyph, 0.0, 0.0, paint, if on || open { c.track } else { c.card }));
    }
}
/// The coins you have, as wide as that has to be, at the right of this place.
fn purse(pen: &Pen, c: &Colours, r: Box2, coins: u32, on: bool) {
    let text = coins.to_string();
    let size = if text.len() > 4 { 12.0 } else { 14.0 };
    let wide = pen.wide(&text, FONT, size, 650) + 34.0;
    let b = bx(r.right() - wide, r.y, wide, r.h);
    pen.round_box(b, r.h / 2.0, ink(if on { c.line } else { c.track }));
    coin::one(pen, b.x + 14.0, b.y + b.h / 2.0, 7.5);
    pen.text(&text, bx(b.x + 25.0, b.y, wide, b.h), FONT, size, 650, Align::Left, ink(c.text));
}
/// The ground of a group: the card with a little of its colour.
fn tint(c: &Colours, by: u32) -> u32 {
    let part = |s: u32| ((c.card >> s & 255) as f32 * 0.86 + (by >> s & 255) as f32 * 0.14).round() as u32;
    part(16) << 16 | part(8) << 8 | part(0)
}
/// How much of what there is for this place is yours, and how much is still to be had.
fn stock(v: &View, slot: usize) -> String {
    let all = dress::of(slot).count();
    let yours = dress::of(slot).filter(|i| v.things[*i]).count();
    match (yours, all - yours, v.vi) {
        (_, 0, true) => "Đã có đủ".into(),
        (_, 0, false) => "All of it is yours".into(),
        (0, n, true) => format!("Shop có {n} món"),
        (0, n, false) => format!("{n} in the shop"),
        (_, n, true) => format!("Đã có {yours}, shop còn {n} món"),
        (_, n, false) => format!("{yours} yours, {n} in the shop"),
    }
}
/// The cat with all it wears, and beside it the parts one can dress, or what there is for one of them and the colours.
fn wardrobe(pen: &Pen, c: &Colours, v: &View) {
    let t = |en: &'static str, vi: &'static str| if v.vi { vi } else { en };
    let look = |wear: Outfit| {
        // What it has on its back can only be seen from the side.
        let (face, spin) = wear.worn(2).map_or((0.0, 0.0), dress::turned);
        Look { breed: of(v.who), pose: of(v.who).pose(Act::Sit, 0.0, 0.0).aged(v.young).built(v.figure), t: 0.0, face, spin, shadow: 0.7, behind: false, shape: v.shape, mop: v.mop, wear, keep: true }
    };
    let cat = |pen: &Pen, x: f32, y: f32, k: f32, wear: Outfit| pen.at(x, y, k, |pen| cat::paint(pen, &look(wear)));
    // On a peg: the middle of it below its upper edge, and how large. What is worn on the neck is small, so one looks at it from nearer.
    let hung = |slot: usize| if slot == 1 { (76.5, 1.27) } else { (64.0, 0.63) };
    let looked = v.over.or(v.focus);
    let all = rack();
    let high = size(Kind::Dress).1;
    let stage = bx(RIM + 10.0, RIM + 10.0, STAGE - 6.0, high - 20.0);
    let [wall, moon, floor] = if v.dark { [0x3f6660, 0x55807a, 0x2f4e4a] } else { [0x7fb3a8, 0xa3cbc2, 0x5f978c] };
    let (mid, ground) = (stage.x + stage.w / 2.0, stage.bottom() - 62.0);
    pen.round_box(stage, 12.0, ink(floor));
    pen.round_box(bx(stage.x, stage.y, stage.w, stage.h - 74.0), 12.0, ink(wall));
    pen.round_box(bx(stage.x, stage.y + 40.0, stage.w, stage.h - 114.0), 0.0, ink(wall));
    pen.oval(mid, ground - 65.0, 65.0, 65.0, ink(moon));
    cat(pen, mid, ground, 1.52, v.wear);
    purse(pen, c, bx(RIM + size(Kind::Dress).0 - 130.0, RIM + 9.0, 82.0, 26.0), v.coins, false);
    if v.buys.is_some() {
        // On the bar it does not have this on.
        let r = bx(mid - 44.0, stage.y + 10.0, 88.0, 22.0);
        pen.round_box(r, 11.0, Ink(0x000000, 0.28));
        pen.text(t("Trying it on", "Mặc thử"), r, FONT, 11.5, 650, Align::Center, ink(0xffffff));
    }
    let label = |y: f32, h: f32, s: &str| pen.text(s, bx(RIM + STAGE + 22.0, y, 44.0, h), FONT, 12.0, 650, Align::Left, ink(c.text));
    if let Kind::Rack(slot, _) = v.kind {
        label(RIM + HEAD + 2.0 * PEG.1 + 4.0, 32.0, t("Colour", "Màu"));
        let from = SHELF + 36.0 + pen.wide(t(SLOTS[slot].0, SLOTS[slot].1), FONT, 14.0, 650) + 10.0;
        let (yours, all) = (dress::of(slot).filter(|i| v.things[*i]).count(), dress::of(slot).count());
        let note = if v.vi { format!("Đã có {yours}/{all}") } else { format!("{yours} of {all} yours") };
        pen.text(&note, bx(RIM + from, RIM + 9.5, 200.0, 28.0), FONT, 12.0, 400, Align::Left, ink(c.dim));
    }
    let chosen = if v.dark { 0x6a5426 } else { 0xf3dcae };
    let dyes = if v.picked.is_some() { 1.0 } else { 0.28 };
    let dye = v.picked.map(|i| v.wear.dye(i));
    for (i, (r, pick)) in all_spots(v.kind, v.care, v.folds, v.bunny).into_iter().enumerate() {
        let on = looked == Some(i);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        match pick {
            Pick::Parts => {
                if on {
                    pen.round_box(r, 9.0, ink(c.track));
                }
                pen.text("\u{E76B}", r, ICONS, 12.0, 400, Align::Center, ink(c.text));
            }
            Pick::Slide => {
                let Kind::Rack(slot, by) = v.kind else { continue };
                let (r, w) = (thumb(slot, by), if on { 6.0 } else { 4.0 });
                pen.round_box(bx(x - w / 2.0 + 1.0, r.y + 2.0, w, r.h - 4.0), w / 2.0, Ink(c.dim, if on { 0.8 } else { 0.45 }));
                // One that is cut off fades away there. As long as there are only whole ones, nothing does.
                for (cut, y, way) in [(by, all.y, 1.0), (by + SEEN, all.bottom(), -1.0)] {
                    let cut = cut.rem_euclid(PEG.1);
                    let cut = cut.min(PEG.1 - cut);
                    // One over the other, so that there are no seams.
                    for i in 1..=16 {
                        let h = i as f32;
                        pen.round_box(bx(all.x - 8.0, if way > 0.0 { y } else { y - h }, all.w + 8.0, h), 0.0, Ink(c.card, 0.13 * (cut / 20.0).min(1.0)));
                    }
                }
            }
            Pick::Part(slot) => {
                let has = v.wear.worn(slot);
                let ground = ink(if on { c.track } else { tint(c, HOUSE[v.dark as usize]) });
                pen.round_box(r, 13.0, ground);
                // Only the thing itself: the whole cat is on the left.
                let near = bx(r.x + 7.0, r.y + 7.0, 84.0, r.h - 14.0);
                match has {
                    Some(i) => {
                        pen.round_box(near, 9.0, ink(moon));
                        cat::paint_empty(pen, &v.wear, i, bx(near.x + 7.0, near.y + 6.0, near.w - 14.0, near.h - 12.0));
                    }
                    None => {
                        pen.round_box(near, 9.0, Ink(moon, 0.35));
                        pen.text("\u{E710}", near, ICONS, 16.0, 400, Align::Center, ink(c.dim));
                    }
                }
                let from = near.right() + 13.0;
                let room = r.right() - 34.0 - from;
                // A long one is written a little smaller.
                let line = |y: f32, h: f32, s: &str, size: f32, weight: u16, colour: u32| {
                    let size = size * (room / pen.wide(s, FONT, size, weight).max(1.0)).min(1.0);
                    pen.text(s, bx(from, r.y + y, room + 4.0, h), FONT, size, weight, Align::Left, ink(colour));
                };
                line(12.0, 22.0, t(SLOTS[slot].0, SLOTS[slot].1), 15.0, 650, c.text);
                let what = has.map_or(t("Nothing on", "Chưa mặc gì"), |i| t(THINGS[i].en, THINGS[i].vi));
                let what = if v.tries[slot].is_some() { format!("{}: {}", t("Trying on", "Mặc thử"), what.to_lowercase()) } else { what.to_string() };
                line(34.0, 20.0, &what, 13.0, 400, c.text);
                line(54.0, 18.0, &stock(v, slot), 12.0, 400, c.dim);
                pen.text("\u{E76C}", bx(r.right() - 32.0, r.y, 24.0, r.h), ICONS, 12.0, 400, Align::Center, ink(if on { c.text } else { c.dim }));
            }
            // One comes to it soon.
            Pick::Wear(slot, what) if seen(&(r, pick)).is_none() => {
                let (down, k) = hung(slot);
                pen.at(x, r.y + down, k, |pen| cat::soon(pen, &look(v.wear.only(what))));
            }
            Pick::Wear(slot, what) => pen.within(bx(all.x - 8.0, all.y, all.w + 8.0, all.h), |pen| {
                let has = v.worn.worn(slot) == what;
                let tried = what.is_some() && v.tries[slot] == what;
                let r = bx(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0);
                if has || on {
                    pen.round_box(r, 11.0, ink(if has { chosen } else { c.track }));
                }
                if tried {
                    pen.round_edge(bx(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 10.0, 2.0, ink(YARN));
                }
                if v.dark && slot != 1 {
                    pen.haze(x, r.y + 36.0, 36.0, 33.0, Ink(0xd8c4ae, 0.16));
                }
                if slot == 1 {
                    let near = bx(x - 29.0, r.y + 5.0, 58.0, 58.0);
                    pen.round_box(near, 9.0, ink(moon));
                    pen.within(near, |pen| cat(pen, x, r.y - 2.0 + hung(slot).0, hung(slot).1, v.wear.only(what)));
                    let ground = if has { chosen } else if on { c.track } else { c.card };
                    pen.round_edge(bx(near.x - 2.0, near.y - 2.0, near.w + 4.0, near.h + 4.0), 11.0, 4.0, ink(ground));
                } else {
                    cat(pen, x, r.y - 2.0 + hung(slot).0, hung(slot).1, v.wear.only(what));
                }
                let name = what.map_or(t("Nothing", "Không"), |i| t(THINGS[i].en, THINGS[i].vi));
                let under = bx(r.x, r.bottom() - 22.0, r.w, 17.0);
                // A long name is written a little smaller.
                let size = 12.5 * ((r.w - 4.0) / pen.wide(name, FONT, 12.5, 650)).min(1.0);
                pen.text(name, bx(r.x, r.bottom() - 40.0, r.w, 18.0), FONT, size, 650, Align::Center, ink(c.text));
                if let Some(i) = what.filter(|i| !v.things[*i]) {
                    let price = THINGS[i].price;
                    let text = price.to_string();
                    let from = x - (pen.wide(&text, FONT, 12.0, 650) + 15.0) / 2.0;
                    coin::one(pen, from + 5.5, under.y + under.h / 2.0, 5.5);
                    pen.text(&text, bx(from + 15.0, under.y, 40.0, under.h), FONT, 12.0, 650, Align::Left, ink(if price <= v.coins { c.text } else { c.dim }));
                } else if what.is_some() {
                    pen.text(if has { t("Wearing it", "Đang mặc") } else { t("Yours", "Đã có") }, under, FONT, 12.0, 400, Align::Center, ink(c.dim));
                }
                if let Some(i) = what.filter(|i| v.picked == Some(*i)) {
                    // It is this one that the colours below are for.
                    pen.oval(r.right() - 14.0, r.y + 14.0, 6.6, 6.6, ink(c.card));
                    pen.oval(r.right() - 14.0, r.y + 14.0, 5.0, 5.0, ink(v.wear.dye(i)));
                }
            }),
            Pick::Buy => {
                let Some(i) = v.buys else { continue };
                let price = THINGS[i].price;
                let short = price.saturating_sub(v.coins);
                let text = match short {
                    0 => format!("{} {}", t("Buy", "Mua"), t(THINGS[i].en, THINGS[i].vi).to_lowercase()),
                    n if v.vi => format!("Còn thiếu {n} xu"),
                    n => format!("{n} coins short"),
                };
                if short > 0 {
                    pen.round_box(r, 11.0, Ink(0x000000, 0.22));
                    pen.text(&text, r, FONT, 13.0, 600, Align::Center, Ink(0xffffff, 0.85));
                    continue;
                }
                if on {
                    pen.round_box(bx(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0), 13.0, ink(0xffffff));
                }
                pen.round_box(r, 11.0, ink(YARN));
                let n = price.to_string();
                let b = pen.wide(&n, FONT, 13.0, 650);
                // Its name is only there if there is room for it.
                let text = if pen.wide(&text, FONT, 13.0, 650) + b + 25.0 > r.w - 14.0 { t("Buy", "Mua").to_string() } else { text };
                let a = pen.wide(&text, FONT, 13.0, 650);
                let x = x - (a + b + 25.0) / 2.0;
                pen.text(&text, bx(x, r.y, a + 4.0, r.h), FONT, 13.0, 650, Align::Left, ink(0x33291c));
                coin::one(pen, x + a + 15.0, y, 6.5);
                pen.text(&n, bx(x + a + 25.0, r.y, b + 6.0, r.h), FONT, 13.0, 650, Align::Left, ink(0x33291c));
            }
            Pick::Dye(i) => {
                let mine = dye == Some(DYES[i].0);
                if mine || on && v.picked.is_some() {
                    pen.oval(x, y, 15.0, 15.0, ink(if mine { c.text } else { c.track }));
                    pen.oval(x, y, 13.0, 13.0, ink(c.card));
                }
                pen.oval(x, y, 11.0, 11.0, Ink(c.dim, 0.5 * dyes));
                pen.oval(x, y, 10.4, 10.4, Ink(DYES[i].0, dyes));
            }
            Pick::Hue | Pick::Shade => {
                let bar = bx(r.x, y - 6.0, r.w, 12.0);
                let of = |s: f32| if pick == Pick::Hue { dress::mix(s, 0.5) } else { dress::mix(v.tone.0, s) };
                // Slices, with a round one at each end.
                let n = 64;
                for (s, x) in [(0.0, bar.x + END), (1.0, bar.right() - END)] {
                    pen.oval(x, y, END, END, Ink(of(s), dyes));
                }
                for i in 0..n {
                    let w = (bar.w - 2.0 * END) / n as f32;
                    pen.round_box(bx(bar.x + END + i as f32 * w, bar.y, w + if dyes == 1.0 { 0.6 } else { 0.0 }, bar.h), 0.0, Ink(of((i as f32 + 0.5) / n as f32), dyes));
                }
                if let Some(d) = dye {
                    let at = bar.x + END + (bar.w - 2.0 * END) * if pick == Pick::Hue { v.tone.0 } else { v.tone.1 };
                    let more = if on { 1.2 } else { 0.0 };
                    pen.oval(at, y, 10.0 + more, 10.0 + more, Ink(0x000000, 0.28));
                    pen.oval(at, y, 9.2 + more, 9.2 + more, ink(0xffffff));
                    pen.oval(at, y, 6.6 + more, 6.6 + more, ink(if pick == Pick::Hue { of(v.tone.0) } else { d }));
                }
            }
            _ => {}
        }
    }
}
/// What its picture does not tell: a name, and a line only where the name leaves something open.
fn says(p: Pick, kind: Kind, now: &Now) -> Option<(String, String)> {
    let t = |en: &'static str, vi: &'static str| if now.vi { vi } else { en };
    let of = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
    match p {
        Pick::Fridge if now.diary.months < WEANED => of(t("Fridge", "Tủ lạnh"), ""),
        Pick::Fridge => Some((t("Fridge", "Tủ lạnh").into(), if now.vi { format!("Đang có {} trên {} phần", now.pantry.all(), crate::clock::FRIDGE) } else { format!("{} of {} portions", now.pantry.all(), crate::clock::FRIDGE) })),
        Pick::Stove if now.diary.months < WEANED => Some((t("Cook", "Nấu ăn").into(), if now.vi { format!("Mở khóa khi mèo đủ {WEANED} tháng tuổi") } else { format!("Unlocked when it is {WEANED} months old") })),
        Pick::Stove => of(t("Cook", "Nấu ăn"), ""),
        Pick::Comb => of(t("Comb", "Lược"), ""),
        Pick::Toys => of(t("Toys", "Đồ chơi"), ""),
        Pick::Guest => of(t("Invite a visitor", "Rủ khách ghé chơi"), ""),
        Pick::Home => of(t("Go home", "Về ổ"), ""),
        Pick::Nap if now.asleep && !now.deep => of(t("Wake up", "Dậy"), ""),
        Pick::Nap => of(t("Nap", "Ngủ"), ""),
        Pick::Deep if now.deep => of(t("Wake up", "Dậy"), ""),
        Pick::Deep if !now.cfg.care => of(t("Deep sleep", "Ngủ sâu"), t("For when you have to focus on your work. It sleeps until you wake it", "Dùng khi bạn cần tập trung làm việc. Mèo ngủ tới khi bạn gọi dậy")),
        Pick::Deep => of(t("Deep sleep", "Ngủ sâu"), t("For when you have to focus on your work. Never hungry or thirsty, until you wake it", "Dùng khi bạn cần tập trung làm việc. Không đói không khát, tới khi bạn gọi dậy")),
        Pick::Settings => of(t("Settings", "Cài đặt"), ""),
        Pick::Dress => of(t("Wardrobe", "Tủ đồ"), ""),
        Pick::Room if now.room => of(t("Put the room away", "Cất phòng"), ""),
        Pick::Room => of(t("Playroom", "Mở phòng"), ""),
        Pick::Purse => Some((format!("{} {}", now.coins, purse::NAME), String::new())),
        Pick::Wear(slot, Some(i)) if !now.things[i] && now.tries[slot] != Some(i) => of(t(THINGS[i].en, THINGS[i].vi), ""),
        Pick::Parts => of(t("All parts", "Các bộ phận"), ""),
        Pick::Part(_) | Pick::Slide | Pick::Wear(..) | Pick::Buy => None,
        Pick::Dye(_) | Pick::Hue | Pick::Shade if !can(p, kind, now) => of(t("Colour", "Màu"), t("Put something on first", "Mặc cho mèo một món trước đã")),
        Pick::Dye(i) => of(t(DYES[i].1, DYES[i].2), ""),
        Pick::Hue => of(t("Any other colour", "Màu khác"), ""),
        Pick::Shade => of(t("Lighter or darker", "Đậm nhạt"), ""),
        Pick::Quit => of(t("Quit", "Thoát"), ""),
        Pick::Fold => of(t("Put it aside", "Thu gọn"), t("Click on the paw to go on choosing", "Bấm vào nút chân mèo để chọn tiếp")),
        Pick::Info if kind != Kind::Care => of(t("Back", "Quay lại"), ""),
        Pick::Info => of(t("About your cat", "Thông tin mèo"), ""),
        Pick::Photos => of(t("Photos", "Ảnh của mèo"), ""),
        Pick::Leaf(1) => of(t("Older ones", "Ảnh cũ hơn"), ""),
        Pick::Leaf(_) => of(t("Newer ones", "Ảnh mới hơn"), ""),
        Pick::Park => of(t("The park", "Công viên"), ""),
        Pick::Faces => of(t("Expressions", "Biểu cảm"), ""),
        Pick::Name => of(t("Change its name", "Đổi tên"), ""),
        // All of that stands beside the card.
        Pick::Serve(_) | Pick::Cook(_) | Pick::Water | Pick::Push => None,
        Pick::Back => of(t("Back", "Quay lại"), ""),
        Pick::Breeds if kind == Kind::Coats => of(t("Back to the breeds", "Quay lại chọn giống"), ""),
        Pick::Breeds => of(t("Another cat", "Đổi mèo"), ""),
        Pick::Turn if kind == Kind::Info => of(t("Pull it to turn it round", "Kéo để xoay mèo"), ""),
        Pick::Figure(Figure::Free) => of(Figure::Free.name(now.vi), t("Fat or thin, as it eats and plays", "Mập hay ốm tùy ăn và chơi")),
        Pick::Breed(_) | Pick::Coat(_) | Pick::Figure(_) | Pick::Turn | Pick::Raise(_) | Pick::Adopt => None,
        Pick::Set(_) | Pick::Close => None,
    }
}
/// Minutes until it is old enough for what one can cook.
fn opens(now: &Now) -> u32 {
    ((WEANED - now.diary.months) * MONTH / 60.0).ceil().max(1.0) as u32
}
/// So many minutes, as one says it.
fn wait(min: u32, vi: bool) -> String {
    match (min / 60, min % 60) {
        (0, m) if vi => format!("{m} phút"),
        (0, m) => format!("{m} min"),
        (h, 0) if vi => format!("{h} giờ"),
        (h, 0) => format!("{h} h"),
        (h, m) if vi => format!("{h} giờ {m}"),
        (h, m) => format!("{h} h {m}"),
    }
}
/// What stands beside the card while the pointer is on this.
fn about(p: Pick, now: &Now) -> Option<Note> {
    let t = |en: String, vi: String| if now.vi { vi } else { en };
    let water = |n: i32| (if now.vi { "Nước" } else { "Water" }, n, pet::WET);
    let food = |f: Food, lines: Vec<String>| {
        let gives = vec![(if now.vi { "No" } else { "Food" }, f.fills(), pet::FULL), water(f.wets()), (if now.vi { "Lanh lẹ" } else { "Agile" }, f.agile(), pet::AGILE)];
        Some(Note { title: f.name(now.vi).into(), gives, lines })
    };
    match p {
        Pick::Water => Some(Note { title: water(0).0.into(), gives: vec![water(WATER)], lines: vec![] }),
        Pick::Serve(f) if f.endless() => food(f, vec![]),
        Pick::Serve(f) => food(f, match now.pantry.has(f) {
            0 if !now.dishes[f as usize] => vec![t("None left".into(), "Hết rồi".into()), t("Buy it at the stove".into(), "Vào Nấu ăn mua món".into())],
            0 => vec![t("None left".into(), "Hết rồi".into()), t("Cook some more".into(), "Vào Nấu ăn làm thêm".into())],
            1 => vec![t("1 portion".into(), "Còn 1 phần".into())],
            n => vec![t(format!("{n} portions"), format!("Còn {n} phần"))],
        }),
        Pick::Cook(f) if !now.dishes[f as usize] => {
            let price = DISHES[f as usize];
            let next = match price.saturating_sub(now.coins) {
                0 => t("Click to buy it, once".into(), "Bấm để mua một lần".into()),
                1 => t("1 coin short".into(), "Còn thiếu 1 xu".into()),
                n => t(format!("{n} coins short"), format!("Còn thiếu {n} xu")),
            };
            food(f, vec![t(format!("{price} coins"), format!("Giá {price} xu")), next])
        }
        Pick::Cook(f) => {
            let (left, most) = (now.goes.left(f), GOES[f as usize]);
            let mut lines = vec![t(format!("{left} of {most} goes"), format!("Còn {left}/{most} lượt"))];
            // Only while there is one to wait for.
            if let Some(s) = now.goes.wait(f) {
                let n = wait((s / 60.0).ceil().max(1.0) as u32, now.vi);
                lines.push(t(format!("+1 in {n}"), format!("Thêm 1 lượt sau {n}")));
            }
            if now.pantry.full() {
                lines.push(if now.baked { t("Fridge full, only the coins".into(), "Tủ đầy, chỉ được xu".into()) } else { t("The fridge is full".into(), "Tủ lạnh đầy".into()) });
            }
            food(f, lines)
        }
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_has_its_place() {
        for kind in [Kind::Care, Kind::Info, Kind::Album(0, 1), Kind::Album(1, 3), Kind::Fridge, Kind::Soft, Kind::Stove, Kind::Shut, Kind::Game, Kind::Settings, Kind::Breeds, Kind::Coats, Kind::Figures, Kind::Dress, Kind::Rack(0, 0.0), Kind::Rack(1, 150.0), Kind::Rack(2, 3.0 * PEG.1)] {
            let (w, h) = size(kind);
            for (s, i) in [true, false].map(|care| spots(kind, care)).iter().flat_map(|s| (0..s.len()).map(move |i| (s, i))) {
                // As far as it can be seen.
                let Some(a) = seen(&s[i]) else { continue };
                assert!(a.x >= RIM && a.right() <= RIM + w && a.y >= RIM && a.bottom() <= RIM + h, "{kind:?} {i}");
                assert!(s[i + 1..].iter().filter_map(seen).all(|b| a.right() <= b.x || b.right() <= a.x || a.bottom() <= b.y || b.bottom() <= a.y), "{kind:?} {i}");
            }
        }
    }
    /// Whoever does not look after the cat sees nothing of food, clothes and coins.
    #[test]
    fn without_care_there_is_nothing_to_buy_or_to_feed() {
        let gone = [Pick::Fridge, Pick::Stove, Pick::Comb, Pick::Dress, Pick::Purse];
        let (with, without) = (spots(Kind::Care, true), spots(Kind::Care, false));
        assert!(gone.iter().all(|p| with.iter().any(|s| s.1 == *p) && without.iter().all(|s| s.1 != *p)));
        // All the rest is still there, and so is the way back.
        assert_eq!(without.len() + gone.len(), with.len());
        assert!(spots(Kind::Settings, false).iter().any(|s| s.1 == Pick::Set(Item::Care)));
    }
    /// What it can be told to do is on both sides of its card, whether you look after it or not.
    #[test]
    fn it_can_be_told_what_to_do_from_both_sides() {
        for care in [true, false] {
            for kind in [Kind::Care, Kind::Info] {
                let all = spots(kind, care);
                assert!(ACTIONS.iter().all(|p| all.iter().filter(|s| s.1 == *p).count() == 1), "{kind:?} {care}");
            }
        }
        // And a click there does it.
        let (p, g) = (Pantry::default(), Goes::default());
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        (c.open, c.kind) = (true, Kind::Info);
        for a in ACTIONS {
            let i = spots(c.kind, c.care).iter().position(|s| s.1 == a).unwrap();
            assert_eq!(c.pick(i, &now("", &p, &g)), Some(a));
        }
    }
    fn now<'a>(name: &'a str, pantry: &'a Pantry, goes: &'a Goes) -> Now<'a> {
        let (diary, cfg) = (Box::leak(Box::<Diary>::default()), Box::leak(Box::default()));
        // Grown up.
        diary.months = 15.0;
        Now {
            vi: true,
            name,
            who: (0, 0),
            shape: 2.0,
            weighs: 2.0,
            mop: 0.0,
            needs: [0.9, 0.9, 0.0],
            fat: 2.0,
            points: 20.0,
            level: Level::Used,
            days: 1,
            diary,
            wants: [false; 2],
            cfg,
            asleep: false,
            drowsy: false,
            sleepy: 0.0,
            deep: false,
            room: false,
            pantry,
            goes,
            coins: 25,
            baked: false,
            dishes: [true; 6],
            things: crate::purse::Purse::default().things(),
            tries: [None; 3],
        }
    }
    #[test]
    fn its_name_is_written_right_there() {
        let (p, g) = (Pantry::default(), Goes::default());
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        c.open = true;
        let at = |c: &Card, p: Pick| spots(c.kind, c.care).iter().position(|s| s.1 == p).unwrap();
        let write = |c: &mut Card, s: &str| s.encode_utf16().for_each(|l| c.letter(l));
        // Nobody asked for a name yet.
        write(&mut c, "abc");
        assert_eq!(c.named(), None);
        // Not where everything else is, but on the other side.
        assert!(spots(Kind::Care, true).iter().all(|s| s.1 != Pick::Name));
        c.kind = Kind::Info;
        let name = at(&c, Pick::Name);
        assert_eq!(c.pick(name, &now("", &p, &g)), None);
        // As the keyboards for Vietnamese do it: a letter back, and another one for it.
        write(&mut c, " Muop\u{8}\u{8}\u{8}ướp  ");
        // Neither the space nor the arrows do anything else now.
        assert_eq!(c.key(VK_SPACE, &now("", &p, &g)), None);
        assert_eq!(c.key(VK_RETURN, &now("", &p, &g)), None);
        assert_eq!((c.named().as_deref(), c.named()), (Some("Mướp"), None));
        // Changed your mind.
        c.pick(name, &now("Mướp", &p, &g));
        write(&mut c, "xyz");
        assert_eq!(c.key(VK_ESCAPE, &now("Mướp", &p, &g)), None);
        assert!(c.named().is_none() && c.open);
        // No name is longer than that, and a click on something else is the end of it.
        c.pick(name, &now("", &p, &g));
        write(&mut c, &"m".repeat(50));
        let info = at(&c, Pick::Info);
        assert_eq!(c.pick(info, &now("", &p, &g)), None);
        assert_eq!(c.named().map(|n| n.len()), Some(LONG));
        // That was the way back.
        assert!(c.is(Kind::Care) && c.is_cat());
        let info = at(&c, Pick::Info);
        c.pick(info, &now("", &p, &g));
        assert!(c.is(Kind::Info) && c.is_cat() && spots(c.kind, c.care).iter().all(|s| s.1 != Pick::Quit));
    }
    /// From the settings to the breeds, from there to the coats, and the same way back.
    #[test]
    fn first_the_breed_and_then_the_coat() {
        assert!(BREEDS.len() <= KINDS * 2 && BREEDS.iter().all(|b| b.coats.len() <= FUR * 2));
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        (c.open, c.kind) = (true, Kind::Settings);
        let at = |c: &Card, p: Pick| c.spots().iter().position(|s| s.1 == p).unwrap();
        let pick = |c: &mut Card, p: Pick, now: &Now| {
            let now = c.with(now);
            c.pick(at(c, p), &now)
        };
        assert_eq!((pick(&mut c, Pick::Breeds, &now), c.kind), (None, Kind::Breeds));
        // A breed leads to its coats, a coat to the cat itself, and nothing happens to the one you have.
        assert_eq!((pick(&mut c, Pick::Breed(3), &now), c.kind), (None, Kind::Coats));
        assert_eq!((pick(&mut c, Pick::Coat(1), &now), c.kind), (None, Kind::Meet(false)));
        assert!(c.is_prefs() && !c.is_cat() && c.with(&now).who == (3, 1));
        // Whoever has one keeps it as old as it is, and nobody is asked about that. Only then it looks like this.
        let asks = |c: &Card| spots(c.kind, true).iter().any(|s| matches!(s.1, Pick::Raise(_)));
        assert!(!asks(&c));
        assert_eq!((pick(&mut c, Pick::Adopt, &now), c.choice()), (Some(Pick::Adopt), ((3, 1), None)));
        assert_eq!((pick(&mut c, Pick::Back, &now), c.kind), (None, Kind::Coats));
        // The same for a kitten that is there already, and for one of some hours that nobody has chosen.
        let met: &Config = Box::leak(Box::new(Config { met: true, ..Config::default() }));
        let small = Now { diary: Box::leak(Box::new(Diary::newborn())), ..now };
        for now in [Now { cfg: met, ..small }, Now { diary: Box::leak(Box::new(Diary::of("months = 3"))), ..now }] {
            pick(&mut c, Pick::Coat(0), &now);
            assert!(!asks(&c) && c.choice() == ((3, 0), None));
            pick(&mut c, Pick::Back, &now);
        }
        // Your first one is a kitten or grown up, as you like. A kitten again the next time, whatever was chosen before.
        for _ in 0..2 {
            assert_eq!((pick(&mut c, Pick::Coat(0), &small), c.kind), (None, Kind::Meet(true)));
            assert!(asks(&c) && c.choice() == ((3, 0), Some(true)));
            assert_eq!((pick(&mut c, Pick::Raise(false), &small), c.choice()), (None, ((3, 0), Some(false))));
            pick(&mut c, Pick::Back, &small);
        }
        // Back step by step, with the button and with the key.
        assert_eq!((pick(&mut c, Pick::Breeds, &now), c.kind), (None, Kind::Breeds));
        assert_eq!((pick(&mut c, Pick::Back, &now), c.kind), (None, Kind::Settings));
        c.kind = Kind::Meet(false);
        for to in [Kind::Coats, Kind::Breeds, Kind::Settings] {
            assert_eq!((c.key(VK_ESCAPE, &now), c.kind), (None, to));
        }
        assert_eq!(c.key(VK_ESCAPE, &now), Some(Pick::Close));
        // All coats of all breeds can be had, and nothing where there is none. The keys pass over that.
        for (b, breed) in BREEDS.iter().enumerate() {
            for i in 0..2 * FUR {
                (c.choice, c.kind) = ((b, 0), Kind::Coats);
                pick(&mut c, Pick::Coat(i), &now);
                assert_eq!((matches!(c.kind, Kind::Meet(_)), c.choice == (b, i)), (i < breed.coats.len(), i < breed.coats.len() || i == 0), "{b} {i}");
            }
            (c.choice, c.kind) = ((b, 0), Kind::Coats);
            c.focus = Some(0);
            for _ in 0..12 {
                c.key(VK_RIGHT, &now);
                assert!(c.can(spots(c.kind, true)[c.focus.unwrap()].1, &c.with(&now)), "{b}");
            }
        }
    }
    /// The hidden breed is in nobody's list before they have written its code into the settings.
    #[test]
    fn a_code_opens_the_hidden_breed() {
        let (p, g) = (Pantry::default(), Goes::default());
        let mut now = now("", &p, &g);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        let breeds = |c: &Card| c.spots().iter().filter(|s| matches!(s.1, Pick::Breed(_))).count();
        let at = |c: &Card, p: Pick| c.spots().iter().position(|s| s.1 == p).unwrap();
        let write = |c: &mut Card, s: &str| s.encode_utf16().for_each(|l| c.letter(l));
        (c.open, c.kind) = (true, Kind::Breeds);
        assert_eq!(breeds(&c), BREEDS.len() - 1);
        c.kind = Kind::Settings;
        let (code, redeem) = (at(&c, Pick::Set(Item::Code)), at(&c, Pick::Set(Item::Redeem)));
        // Nobody writes anything yet. The button alone leads to the place for it.
        write(&mut c, "abc");
        assert!(c.slip == Slip::default() && c.pick(redeem, &now).is_none() && c.slip.typing);
        write(&mut c, "abc");
        assert_eq!((c.pick(redeem, &now), c.slip.came, c.code()), (Some(Pick::Set(Item::Redeem)), Some(Came::Asking), "ABC".into()));
        // Nobody can hand it in twice, or write meanwhile.
        write(&mut c, "d");
        assert!(c.pick(redeem, &now).is_none() && c.pick(code, &now).is_none() && !c.slip.typing && c.code() == "ABC");
        c.hear("ABC", Came::Wrong);
        // Escape only ends the writing, and what is written stays.
        write(&mut c, "open");
        assert_eq!((c.key(VK_ESCAPE, &now), c.slip.typing, c.kind), (None, false, Kind::Settings));
        assert!(c.pick(code, &now).is_none());
        write(&mut c, "2027");
        assert_eq!((c.key(VK_SPACE, &now), c.key(VK_RETURN, &now)), (None, Some(Pick::Set(Item::Redeem))));
        c.hear(crate::gift::TRIAL, Came::Bunny);
        assert_eq!((c.slip.came, c.code()), (Some(Came::Bunny), String::new()));
        assert_eq!(Prefs::of(now.cfg).to(Item::Redeem), crate::room::Do::Redeem);
        now.cfg = Box::leak(Box::new(Config { bunny: true, ..Config::default() }));
        c.mouse(-9, -9, &now);
        c.pick(at(&c, Pick::Breeds), &now);
        assert!(c.slip == Slip::default() && breeds(&c) == BREEDS.len());
        c.pick(at(&c, Pick::Breed(BREEDS.len() - 1)), &now);
        assert!(c.kind == Kind::Coats && c.choice.0 == BREEDS.len() - 1);
    }
    /// The figures are cats to choose from, too. A click is enough, and one can go on looking.
    #[test]
    fn its_figure_is_chosen_from_pictures() {
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        (c.open, c.kind) = (true, Kind::Settings);
        let at = |c: &Card, p: Pick| c.spots().iter().position(|s| s.1 == p).unwrap();
        assert_eq!((c.pick(at(&c, Pick::Set(Item::Figure)), &now), c.kind), (None, Kind::Figures));
        assert!(c.is_prefs());
        for f in Figure::ALL {
            assert_eq!((c.pick(at(&c, Pick::Figure(f)), &now), c.kind), (Some(Pick::Figure(f)), Kind::Figures));
        }
        // And back to where the way to them is, with the button and with the key.
        for key in [false, true] {
            (c.kind, c.focus) = (Kind::Figures, Some(0));
            assert_eq!(if key { c.key(VK_ESCAPE, &now) } else { c.pick(at(&c, Pick::Back), &now) }, None);
            assert!(c.kind == Kind::Settings && c.spots()[c.focus.unwrap()].1 == Pick::Set(Item::Figure));
        }
    }
    /// Until somebody has chosen there is a button to fold it, on every side, in the place of none of the others. Escape does that, too, and never ends the program.
    #[test]
    fn the_first_choice_can_be_put_aside() {
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        for kind in [Kind::Settings, Kind::Breeds, Kind::Coats, Kind::Figures, Kind::Meet(true), Kind::Meet(false)] {
            (c.open, c.kind, c.stays) = (true, kind, false);
            let was = c.spots();
            assert!(was.iter().all(|s| s.1 != Pick::Fold));
            c.stays = true;
            let all = c.spots();
            let n = all.iter().position(|s| s.1 == Pick::Fold).unwrap();
            assert!(n == was.len() - 1 && all[..n].iter().map(|s| s.1).eq(was[..n].iter().map(|s| s.1)) && all[n + 1].1 == Pick::Close);
            let (a, b) = (all[n].0, all[n + 1].0);
            assert!(a.right() <= b.x && a.y == b.y && all[..n].iter().all(|s| s.0.y >= a.bottom() || s.0.right() <= a.x));
            assert_eq!(c.pick(n, &now), Some(Pick::Fold));
        }
        c.kind = Kind::Meet(true);
        assert_eq!((c.key(VK_ESCAPE, &now), c.kind), (None, Kind::Coats));
        assert_eq!((c.key(VK_ESCAPE, &now), c.kind), (None, Kind::Breeds));
        assert_eq!(c.key(VK_ESCAPE, &now), Some(Pick::Fold));
        c.kind = Kind::Settings;
        assert_eq!(c.key(VK_ESCAPE, &now), Some(Pick::Fold));
        // Any other card has none.
        c.kind = Kind::Fridge;
        assert!(c.spots().iter().all(|s| s.1 != Pick::Fold));
    }
    /// It goes round by itself until somebody turns it, and then as far as they turn it.
    #[test]
    fn the_chosen_one_can_be_seen_from_all_sides() {
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        (c.open, c.kind, c.age) = (true, Kind::Coats, 9.0);
        let at = |c: &Card, p: Pick| spots(c.kind, true).iter().position(|s| s.1 == p).unwrap();
        c.pick(at(&c, Pick::Coat(0)), &now);
        assert!(c.turns && c.moving() && c.spin == 0.0);
        // Eight steps with the keys are once round.
        for i in 1..=8 {
            assert_eq!(c.pick(at(&c, Pick::Turn), &now), None);
            assert!((c.spin - (i % 8) as f32 * TAU / 8.0).abs() < 1e-3 || (c.spin - TAU).abs() < 1e-3, "{i} {}", c.spin);
        }
        assert!(!c.turns && !c.moving() && matches!(c.kind, Kind::Meet(_)));
        c.wheel(1.0);
        c.wheel(-1.0);
        assert!(c.spin < 1e-3 || c.spin > TAU - 1e-3);
        // Pulled from one side of its place to the other it goes round once, and it follows the hand all the way.
        let r = turntable();
        let hand = |x: f32| sys::HAND.set(Some((x as i32, (r.y + 80.0) as i32)));
        hand(r.x);
        c.mouse = (r.x + 1.0, r.y + 80.0);
        c.spin = 0.0;
        assert_eq!(c.press(&now), None);
        for i in 1..=4 {
            c.pulls = Some(Pick::Turn);
            hand(r.x + r.w * i as f32 / 4.0);
            c.pulling(&now);
            let far = (c.spin + i as f32 * TAU / 4.0).rem_euclid(TAU);
            assert!(far < 0.05 || far > TAU - 0.05, "{i} {}", c.spin);
        }
        sys::HAND.set(None);
        // Another coat begins from the front again.
        c.pick(at(&c, Pick::Back), &now);
        c.pick(at(&c, Pick::Coat(1)), &now);
        assert!(c.turns && c.spin == 0.0);
        // Nothing lies on anything else.
        let all = spots(Kind::Meet(true), true);
        for (i, a) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|b| a.0.x >= b.0.right() || b.0.x >= a.0.right() || a.0.y >= b.0.bottom() || b.0.y >= a.0.bottom()), "{:?}", a.1);
        }
    }
    /// Yours on its card goes with the hand as well, and turns back to you as soon as you let go.
    #[test]
    fn yours_can_be_turned_on_its_card() {
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        for way in [1.0, -1.0] {
            let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
            (c.open, c.kind, c.age) = (true, Kind::Info, 9.0);
            let (x, y) = (RIM + pet::TURNS.x + 50.0, RIM + pet::TURNS.y + 50.0);
            let hand = |x: f32| sys::HAND.set(Some((x as i32, y as i32)));
            hand(x);
            c.mouse = (x, y);
            assert_eq!(c.press(&now), None);
            c.pulls = Some(Pick::Turn);
            hand(x + way * pet::ROUND / 4.0);
            c.pulling(&now);
            // What is in front goes with the hand.
            assert!((c.spin - (-way * TAU / 4.0).rem_euclid(TAU)).abs() < 0.05 && c.moving(), "{way} {}", c.spin);
            c.pulls = None;
            (0..120).for_each(|_| c.turn_back(1.0 / 60.0));
            assert!(c.spin == 0.0 && !c.moving(), "{way} {}", c.spin);
        }
        sys::HAND.set(None);
    }
    /// The photographs are one click further, page by page, and it is the same way back.
    #[test]
    fn the_album_has_its_own_card() {
        let (p, g) = (Pantry::default(), Goes::default());
        let mut diary = Diary::default();
        diary.photos = (12..26).map(|month| Photo { month, shape: 2.0, mop: 0.0, act: Act::Sit, wear: dress::BARE, figure: Figure::Free }).collect();
        let now = Now { diary: &diary, ..now("", &p, &g) };
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        (c.open, c.kind) = (true, Kind::Info);
        let pick = |c: &mut Card, p: Pick| {
            let i = spots(c.kind, true).iter().position(|s| s.1 == p).unwrap();
            assert_eq!(c.pick(i, &now), None);
        };
        let first = |c: &Card| view(c.kind, &now, None, None, false).photos.iter().map(|p| p.month).next();
        let leaves = |c: &Card| spots(c.kind, true).iter().filter(|s| matches!(s.1, Pick::Leaf(_))).count();
        pick(&mut c, Pick::Photos);
        assert_eq!((c.kind, first(&c), leaves(&c), c.is_cat()), (Kind::Album(0, 3), Some(25), 1, true));
        pick(&mut c, Pick::Leaf(1));
        assert_eq!((first(&c), leaves(&c)), (Some(19), 2));
        pick(&mut c, Pick::Leaf(1));
        assert_eq!((first(&c), leaves(&c)), (Some(13), 1));
        pick(&mut c, Pick::Leaf(-1));
        assert_eq!(c.kind, Kind::Album(1, 3));
        pick(&mut c, Pick::Info);
        assert_eq!(c.kind, Kind::Info);
        // The same with the key that goes one step back.
        pick(&mut c, Pick::Photos);
        assert_eq!((c.key(VK_ESCAPE, &now), c.kind), (None, Kind::Info));
        assert_eq!(c.key(VK_ESCAPE, &now), Some(Pick::Close));
    }
    #[test]
    fn the_keys_get_everywhere_and_never_out() {
        let kinds = [Kind::Care, Kind::Info, Kind::Album(1, 3), Kind::Fridge, Kind::Soft, Kind::Stove, Kind::Shut, Kind::Settings, Kind::Breeds, Kind::Coats, Kind::Figures, Kind::Meet(true), Kind::Meet(false), Kind::Dress, Kind::Rack(1, 0.0), Kind::Rack(2, 3.0 * PEG.1)];
        for (kind, care) in kinds.map(|k| (k, true)).into_iter().chain([(Kind::Care, false)]) {
            // How they go through what is not to be seen is another matter: see `all_of_it_can_be_scrolled_to`.
            let all: Vec<_> = spots(kind, care).into_iter().filter(|s| super::seen(s).is_some()).collect();
            // From the first one with nothing but these keys.
            let mut seen = std::collections::HashSet::from([0]);
            for keys in [&[VK_RIGHT][..], &[VK_UP, VK_DOWN, VK_LEFT, VK_RIGHT]] {
                seen = std::collections::HashSet::from([0]);
                while let Some(j) = seen.iter().flat_map(|i| keys.iter().map(|k| next(*i, *k, &all))).find(|j| !seen.contains(j)) {
                    seen.insert(j);
                }
                assert_eq!(seen.len(), all.len(), "{kind:?}");
            }
            // Down and up again is where it was, or right beside it. The turntable is as high as the card, and may come in between.
            for i in seen {
                let down = next(i, VK_DOWN, &all);
                let j = if down == i { i } else { next(down, VK_UP, &all) };
                let far = |of: fn(&Box2) -> f32| (of(&all[i].0) - of(&all[j].0)).abs();
                assert!(all[j].1 == Pick::Turn || far(|r| r.y) < 30.0 || far(|r| r.y + r.h / 2.0) < 30.0, "{kind:?} {i} {j}");
            }
        }
    }
    /// However it ends, there is one result, and only one.
    #[test]
    fn what_was_cooked_comes_out_once() {
        let w = crate::world::World { left: 0.0, right: 1920.0, top: 0.0, floor: 1020.0, base: 1080.0, bottom: 1080.0, islands: vec![], k: 1.0, covered: false, den: None, nest: None, icons: vec![] };
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        for plays in [true, false] {
            let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
            // Nothing is shown of it: its front window is known already.
            (c.open, c.front) = (true, 0);
            c.cook(Food::Kibble, 0, false, false, &w);
            let mut made = vec![];
            for _ in 0..1500 {
                if plays {
                    c.plays_well();
                }
                made.extend(c.work(1.0 / 60.0, &w));
            }
            // Who only looks on gets nothing.
            assert_eq!(made, [(Food::Kibble, if plays { 3 } else { 0 })]);
            assert!(c.kind == Kind::Stove && view(c.kind, &now, None, None, false).has == crate::clock::GOES);
        }
    }
    #[test]
    fn what_is_not_there_cannot_be_chosen() {
        let (mut p, mut g) = (Pantry::default(), Goes::default());
        let is = |p: &Pantry, g: &Goes, what| can(what, Kind::Stove, &now("", p, g));
        assert!(is(&p, &g, Pick::Serve(Food::Kibble)) && !is(&p, &g, Pick::Serve(Food::Salmon)) && is(&p, &g, Pick::Cook(Food::Salmon)));
        assert!(is(&p, &g, Pick::Water));
        g.take(Food::Salmon);
        // One is used up, and the others are not.
        assert!(!is(&p, &g, Pick::Cook(Food::Salmon)) && is(&p, &g, Pick::Cook(Food::Tuna)));
        assert_eq!(view(Kind::Stove, &now("", &p, &g), None, None, false).rests, [0, 0, 0, 0, 0, (crate::clock::RESTS[5] / 60.0) as u32]);
        Food::ALL.iter().for_each(|f| while g.take(*f) {});
        assert!(is(&p, &g, Pick::Water) && !is(&p, &g, Pick::Cook(Food::Kibble)));
        g = Goes::default();
        p.put(Food::Mix, 9);
        assert!(!is(&p, &g, Pick::Cook(Food::Kibble)));
        // Unless there is a coin to win. What does not fit into the fridge is lost.
        let mut rich = now("", &p, &g);
        rich.baked = true;
        assert!(can(Pick::Cook(Food::Kibble), Kind::Stove, &rich));
        assert_eq!((p.put(Food::Kibble, 3), p.all()), (0, crate::clock::FRIDGE));
    }
    /// Beside the card stands how often it can be cooked, and when there is one more go, if there will be.
    #[test]
    fn what_stands_beside_the_card() {
        let (mut p, mut g) = (Pantry::default(), Goes::default());
        let lines = |p: &Pantry, g: &Goes, pick, baked| about(pick, &Now { baked, vi: true, ..now("", p, g) }).unwrap().lines;
        assert_eq!(lines(&p, &g, Pick::Cook(Food::Kibble), false), ["Còn 3/3 lượt"]);
        g.take(Food::Kibble);
        g.live(61.0);
        assert_eq!(lines(&p, &g, Pick::Cook(Food::Kibble), false), ["Còn 2/3 lượt", "Thêm 1 lượt sau 14 phút"]);
        assert_eq!([1, 59, 60, 61, 240].map(|m| wait(m, true)), ["1 phút", "59 phút", "1 giờ", "1 giờ 1", "4 giờ"]);
        assert_eq!(lines(&p, &g, Pick::Serve(Food::Kibble), false), ["Còn 3 phần"]);
        assert_eq!(lines(&p, &g, Pick::Serve(Food::Tuna), false)[0], "Hết rồi");
        p.put(Food::Mix, 9);
        assert_eq!(lines(&p, &g, Pick::Cook(Food::Tuna), false), ["Còn 2/2 lượt", "Tủ lạnh đầy"]);
        assert_eq!(lines(&p, &g, Pick::Cook(Food::Tuna), true), ["Còn 2/2 lượt", "Tủ đầy, chỉ được xu"]);
        assert!(about(Pick::Close, &now("", &p, &g)).is_none() && about(Pick::Push, &now("", &p, &g)).is_none());
        // Water is in the fridge, and nowhere else.
        assert!([Kind::Fridge, Kind::Stove].map(|k| spots(k, true).iter().any(|s| s.1 == Pick::Water)) == [true, false]);
    }
    /// A kitten finds milk, porridge and water, all three without end, and everything else once it is old enough.
    #[test]
    fn a_kitten_has_a_fridge_of_its_own() {
        assert_eq!([1.0, WEANED - 0.01, WEANED, 15.0].map(fridge), [Kind::Soft, Kind::Soft, Kind::Fridge, Kind::Fridge]);
        let foods = |k| spots(k, true).into_iter().filter_map(|s| if let Pick::Serve(f) = s.1 { Some(f) } else { None }).collect::<Vec<_>>();
        assert_eq!((foods(Kind::Soft), foods(Kind::Fridge)), (Food::SOFT.to_vec(), Food::ALL.to_vec()));
        assert!(spots(Kind::Soft, true).iter().any(|s| s.1 == Pick::Water));
        // There is nothing else in it.
        let (mut p, g) = (Pantry::default(), Goes::default());
        while p.take(Food::Kibble) {}
        let mut kitten = Diary::default();
        kitten.months = 1.0;
        let now = Now { diary: &kitten, ..now("", &p, &g) };
        assert!(Food::SOFT.iter().all(|f| can(Pick::Serve(*f), Kind::Soft, &now) && about(Pick::Serve(*f), &now).unwrap().lines.is_empty()));
    }
    /// A kitten has nothing to cook. When it is old enough the stove is there, even on a card that is open.
    #[test]
    fn the_stove_opens_when_it_is_old_enough() {
        assert_eq!([1.0, WEANED - 0.01, WEANED, 15.0].map(stove), [Kind::Shut, Kind::Shut, Kind::Stove, Kind::Stove]);
        let dishes = |k| spots(k, true).iter().filter(|s| matches!(s.1, Pick::Cook(_))).count();
        assert_eq!((dishes(Kind::Shut), dishes(Kind::Stove)), (0, 6));
        let (p, g) = (Pantry::default(), Goes::default());
        let mut kitten = Diary::default();
        kitten.months = 1.5;
        assert_eq!(view(Kind::Shut, &Now { diary: &kitten, ..now("", &p, &g) }, None, None, false).opens, 90);
    }
    /// What is not yours yet can be bought with enough coins, whatever the fridge says, and the arrow never leads there.
    #[test]
    fn a_new_dish_has_a_price() {
        let (mut p, mut g) = (Pantry::default(), Goes::default());
        let dishes = crate::purse::Purse::default().dishes();
        let with = |p: &Pantry, g: &Goes, coins| Now { dishes, coins, ..now("", Box::leak(Box::new(p.clone())), Box::leak(Box::new(g.clone()))) };
        let is = |n: &Now, f| can(Pick::Cook(f), Kind::Stove, n);
        assert!(is(&with(&p, &g, 0), Food::Kibble) && !is(&with(&p, &g, 5), Food::Salmon) && is(&with(&p, &g, 6), Food::Salmon));
        let lines = |n: &Now, pick| about(pick, n).unwrap().lines;
        assert_eq!(lines(&with(&p, &g, 6), Pick::Cook(Food::Salmon)), ["Giá 6 xu", "Bấm để mua một lần"]);
        assert_eq!(lines(&with(&p, &g, 4), Pick::Cook(Food::Salmon)), ["Giá 6 xu", "Còn thiếu 2 xu"]);
        assert_eq!(lines(&with(&p, &g, 4), Pick::Serve(Food::Salmon)), ["Hết rồi", "Vào Nấu ăn mua món"]);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        (c.open, c.kind, c.age) = (true, Kind::Stove, 1.0);
        assert!(c.first(&with(&p, &g, 25)) == c.place(&[Pick::Cook(Food::Kibble)]) && c.first(&with(&p, &g, 25)).is_some());
        while g.take(Food::Kibble) {}
        assert!(c.first(&with(&p, &g, 25)).is_none());
        p.put(Food::Kibble, 9);
        assert!(is(&with(&p, &g, 3), Food::Mix));
    }
    /// The first game waits for you, and says once that it has begun. Any other one begins by itself.
    #[test]
    fn the_first_game_waits() {
        let w = crate::world::sample();
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        for first in [true, false] {
            (c.open, c.front) = (true, 0);
            c.cook(Food::Kibble, 0, false, first, &w);
            (0..300).for_each(|_| _ = c.work(1.0 / 60.0, &w));
            assert_eq!((c.side(), c.ready > 0.0, c.begun()), (if first { Side::Game } else { Side::Other }, first, false));
            c.tap();
            assert_eq!((c.side(), c.begun(), c.begun()), (Side::Other, first, false));
            (0..30).for_each(|_| _ = c.work(1.0 / 60.0, &w));
            assert!(c.ready <= 0.0);
        }
        // Whoever skips the explanation does not have to begin it.
        c.cook(Food::Kibble, 0, false, true, &w);
        c.hurry();
        (0..150).for_each(|_| _ = c.work(1.0 / 60.0, &w));
        assert!(c.ready <= 0.0 && !c.begun());
    }
    /// The stove leads to the fridge, and every fridge to the stove.
    #[test]
    fn the_stove_and_the_fridge_lead_to_each_other() {
        let (p, g) = (Pantry::default(), Goes::default());
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        for (kind, to) in [(Kind::Stove, Pick::Fridge), (Kind::Fridge, Pick::Stove), (Kind::Soft, Pick::Stove), (Kind::Shut, Pick::Fridge)] {
            (c.open, c.kind) = (true, kind);
            let i = spots(kind, true).iter().position(|s| s.1 == to).unwrap();
            assert_eq!(c.pick(i, &now("", &p, &g)), Some(to));
        }
    }
    /// The button of a game plays it, and once it is over leads back to the stove, but not right away.
    #[test]
    fn one_button_plays_the_game() {
        let w = crate::world::sample();
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        (c.open, c.front) = (true, 0);
        c.cook(Food::Pate, 0, false, false, &w);
        let r = arcade::button(field());
        c.mouse = (r.x + 20.0, r.y + 20.0);
        assert_eq!(c.press(&now), None);
        assert!(c.ready <= 0.15);
        c.work(0.2, &w);
        // The wrong moment is a moment, too: something came of it.
        c.press(&now);
        assert!(c.game.as_ref().unwrap().pops.len() == 1);
        while !c.told {
            c.work(1.0 / 60.0, &w);
        }
        c.press(&now);
        c.work(0.1, &w);
        assert!(c.kind == Kind::Game);
        c.work(LOOKS, &w);
        c.press(&now);
        c.work(0.01, &w);
        assert!(c.kind == Kind::Stove);
    }
    /// It tries things on, and only the button makes them yours.
    #[test]
    fn trying_on_is_not_buying() {
        let w = crate::world::World { left: 0.0, right: 1920.0, top: 0.0, floor: 1020.0, base: 1080.0, bottom: 1080.0, islands: vec![], k: 1.0, covered: false, den: None, nest: None, icons: vec![] };
        let (p, g) = (Pantry::default(), Goes::default());
        let mut now = now("", &p, &g);
        now.coins = 20;
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        c.open(Kind::Dress, &w, (0.0, 0.0, 0.0, 0.0));
        let at = |c: &Card, p: Pick| spots(c.kind, true).iter().position(|s| s.1 == p).unwrap();
        let pick = |c: &mut Card, p: Pick| c.pick(at(c, p), &c.with(&now));
        let on = |c: &Card| (0..3).map(|i| c.with(&now).wear().worn(i)).collect::<Vec<_>>();
        // Nothing to buy, nothing to colour.
        assert!(c.buys().is_none() && pick(&mut c, Pick::Buy).is_none());
        assert!(pick(&mut c, Pick::Part(0)).is_none() && c.kind == Kind::Rack(0, 0.0) && pick(&mut c, Pick::Dye(1)).is_none());
        pick(&mut c, Pick::Parts);
        // 20 coins are enough for a bow, and not for a cape. Nobody outside hears of either.
        for (i, enough) in [(8, false), (2, true)] {
            assert_eq!(pick(&mut c, Pick::Part(dress::slot(i))), None);
            assert_eq!(pick(&mut c, Pick::Wear(dress::slot(i), Some(i))), None);
            assert_eq!((c.buys(), c.picked(&c.with(&now))), (Some(i), Some(i)));
            assert_eq!(pick(&mut c, Pick::Buy), enough.then_some(Pick::Buy));
            // It can be bought from the other side too.
            assert_eq!((pick(&mut c, Pick::Parts), c.kind, c.buys()), (None, Kind::Dress, Some(i)));
            assert_eq!(pick(&mut c, Pick::Buy), enough.then_some(Pick::Buy));
        }
        assert_eq!((on(&c), now.cfg.wear), (vec![Some(2), None, Some(8)], dress::BARE));
        // Where you look decides what it is about.
        pick(&mut c, Pick::Part(2));
        assert_eq!((c.buys(), c.picked(&c.with(&now))), (Some(8), Some(8)));
        assert_eq!(pick(&mut c, Pick::Dye(1)), Some(Pick::Dye(1)));
        c.dye(1, &now);
        assert_eq!(c.dyed(), Some((8, DYES[1].0, true)));
        // What is yours goes on at once, and the rest stays where it was.
        pick(&mut c, Pick::Parts);
        pick(&mut c, Pick::Part(1));
        assert_eq!(pick(&mut c, Pick::Dye(1)), None);
        assert_eq!(pick(&mut c, Pick::Wear(1, Some(3))), Some(Pick::Wear(1, Some(3))));
        assert_eq!(c.buys(), Some(2));
        // Paid for, and then it is about the other one.
        c.bought(2);
        assert_eq!((c.buys(), c.tries), (Some(8), [None, None, Some(8)]));
        // Nothing in that place, and it is off again.
        pick(&mut c, Pick::Parts);
        pick(&mut c, Pick::Part(2));
        assert_eq!(pick(&mut c, Pick::Wear(2, None)), Some(Pick::Wear(2, None)));
        assert_eq!(c.buys(), None);
        // The keys pass over a button that is not there.
        c.focus = Some(at(&c, Pick::Shade));
        c.key(VK_RIGHT, &now);
        assert_eq!(c.focus, Some(at(&c, Pick::Parts)));
        c.key(VK_LEFT, &now);
        assert_eq!(c.focus, Some(at(&c, Pick::Shade)));
        pick(&mut c, Pick::Wear(2, Some(6)));
        c.key(VK_RIGHT, &now);
        assert_eq!(c.focus, Some(at(&c, Pick::Buy)));
        // Escape is one step back to where you came from, and then the end of it.
        assert_eq!((c.key(VK_ESCAPE, &now), c.kind, c.focus), (None, Kind::Dress, Some(2)));
        assert!(c.is_dress() && c.key(VK_ESCAPE, &now) == Some(Pick::Close));
        c.key(VK_RETURN, &now);
        assert_eq!((c.kind, c.focus), (Kind::Rack(2, 0.0), Some(0)));
        // Shut and opened again it is all forgotten.
        c.close();
        assert!(c.just_was(Kind::Dress));
        c.open(Kind::Dress, &w, (0.0, 0.0, 0.0, 0.0));
        assert_eq!((c.buys(), on(&c)), (None, vec![None; 3]));
    }
    /// Everything is there once, one can scroll to all of it, and it opens where the thing is that the cat has on.
    #[test]
    fn all_of_it_can_be_scrolled_to() {
        let whole = |kind: Kind, what: Option<usize>| spots(kind, true).iter().any(|s| matches!(s.1, Pick::Wear(_, w) if w == what) && seen(s) == Some(s.0));
        for slot in 0..3 {
            let all: Vec<_> = spots(Kind::Rack(slot, 0.0), true).into_iter().filter_map(|s| if let Pick::Wear(_, what) = s.1 { Some(what) } else { None }).collect();
            assert_eq!(all, std::iter::once(None).chain(dress::of(slot).map(Some)).collect::<Vec<_>>());
            assert!(whole(Kind::Rack(slot, 0.0), None));
            for i in dress::of(slot) {
                assert!(down_to(Some(i)) <= deep(slot) && whole(Kind::Rack(slot, down_to(Some(i))), Some(i)), "{i}");
            }
        }
        let w = crate::world::World { left: 0.0, right: 1920.0, top: 0.0, floor: 1020.0, base: 1080.0, bottom: 1080.0, islands: vec![], k: 1.5, covered: false, den: None, nest: None, icons: vec![] };
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
        c.open(Kind::Dress, &w, (0.0, 0.0, 0.0, 0.0));
        c.pick(1, &now);
        assert!(c.kind == Kind::Rack(1, 0.0) && !c.glides());
        // Softly there, and never past the end.
        let rest = |c: &mut Card| {
            let mut n = 0;
            while c.glides() {
                c.glide(1.0 / 60.0);
                n += 1;
                assert!(n < 90);
            }
            n
        };
        c.wheel(-1.0);
        assert!(rest(&mut c) > 5 && c.kind == Kind::Rack(1, PEG.1));
        c.wheel(-50.0);
        rest(&mut c);
        assert!(c.kind == Kind::Rack(1, deep(1)));
        // What has gone up is not under the pointer any more, and what is there now is.
        let r = rack();
        c.mouse = (r.x + 5.0, r.y + 5.0);
        assert_eq!(c.over(), Some((deep(1) / PEG.1) as usize * PEGS));
        c.mouse = (r.x + 5.0, r.y - 5.0);
        assert!(!matches!(c.over().map(|i| spots(c.kind, true)[i].1), Some(Pick::Wear(..))));
        // The bar goes all the way, too.
        c.held = 0.0;
        c.slide(-99.0);
        assert!(c.kind == Kind::Rack(1, 0.0));
        c.slide(9e3);
        assert!(c.kind == Kind::Rack(1, deep(1)) && !c.glides());
        // The keys take it along, down to the last one and then on to the colours.
        c.slide(-99.0);
        c.focus = Some(1);
        for to in [5, 9, 13, 17] {
            c.key(VK_DOWN, &now);
            assert_eq!(c.focus, Some(to));
            rest(&mut c);
            assert_eq!(seen(&spots(c.kind, true)[to]), Some(spots(c.kind, true)[to].0));
        }
        c.key(VK_DOWN, &now);
        assert!(matches!(spots(c.kind, true)[c.focus.unwrap()].1, Pick::Dye(_)));
        c.key(VK_UP, &now);
        assert!(matches!(spots(c.kind, true)[c.focus.unwrap()], s if matches!(s.1, Pick::Wear(..)) && seen(&s).is_some()));
        // What it tries on is found again.
        let last = dress::of(1).last().unwrap();
        c.pick(spots(c.kind, true).iter().position(|s| s.1 == Pick::Wear(1, Some(last))).unwrap(), &now);
        c.parts();
        c.pick(1, &c.with(&now));
        assert!(whole(c.kind, Some(last)) && c.buys() == Some(last));
        // On the other sides the wheel does nothing.
        c.parts();
        c.wheel(-3.0);
        assert!(c.kind == Kind::Dress && !c.glides());
    }
    /// How long the pictures take while it scrolls, the first time and then again.
    #[test]
    #[ignore]
    fn scrolls_fast() {
        let w = crate::world::World { left: 0.0, right: 1920.0, top: 0.0, floor: 1020.0, base: 1080.0, bottom: 1080.0, islands: vec![], k: 1.5, covered: false, den: None, nest: None, icons: vec![] };
        let (p, g) = (Pantry::default(), Goes::default());
        let now = now("", &p, &g);
        for slot in 0..3 {
            let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
            c.open(Kind::Dress, &w, (0.0, 0.0, 0.0, 0.0));
            c.pick(slot, &now);
            let frame = |c: &mut Card| {
                let t = Instant::now();
                let v = view(c.kind, &now, None, None, false);
                let (wide, high) = size(c.kind);
                c.layer.show(0, 0, ((wide + 2.0 * RIM) * 1.5) as i32, ((high + 2.0 * RIM) * 1.5) as i32, |pen| pen.at(0.0, 0.0, 1.5, |pen| paint(pen, &v, None))).unwrap();
                t.elapsed().as_secs_f32() * 1000.0
            };
            let opens = frame(&mut c);
            // As long as one looks at the first ones.
            std::thread::sleep(std::time::Duration::from_millis(900));
            for round in ["first", "again"] {
                let mut all = vec![];
                for way in [-1.0, -1.0, -1.0, 1.0, 1.0, 1.0] {
                    c.wheel(way);
                    while c.glides() {
                        c.glide(1.0 / 60.0);
                        all.push(frame(&mut c));
                    }
                }
                let (n, sum) = (all.len(), all.iter().sum::<f32>());
                println!("{slot} {round}: opens {opens:.1}, {n} pictures, {:.1} ms each, at most {:.1}", sum / n as f32, all.iter().fold(0.0f32, |a, b| a.max(*b)));
            }
        }
    }
    /// The coin is yours as soon as you have caught it, once, even if you shut the card right after that.
    #[test]
    fn the_coin_is_paid_once() {
        let w = crate::world::World { left: 0.0, right: 1920.0, top: 0.0, floor: 1020.0, base: 1080.0, bottom: 1080.0, islands: vec![], k: 1.0, covered: false, den: None, nest: None, icons: vec![] };
        for shuts in [false, true] {
            let mut c = Card::new(&Studio::new().unwrap(), w!("Static"), 3).unwrap();
            (c.open, c.front) = (true, 0);
            c.cook(Food::Kibble, 0, true, false, &w);
            let mut paid = 0;
            for _ in 0..1500 {
                c.plays_well();
                c.work(1.0 / 60.0, &w);
                if shuts && c.game.as_ref().is_some_and(|q| q.prize == Prize::Won) {
                    c.close();
                }
                paid += c.paid() as u32;
            }
            assert_eq!(paid, 1, "{shuts}");
            // One without a coin in it pays nothing.
            c.cook(Food::Kibble, 0, false, false, &w);
            for _ in 0..1500 {
                c.plays_well();
                c.work(1.0 / 60.0, &w);
                assert!(!c.paid());
            }
        }
    }
}
