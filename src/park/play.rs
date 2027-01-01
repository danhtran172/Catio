//! What the cats in the park do. Nobody tells anybody: from who is there and what time it is, everyone works out the same, and so all see the same
//! park. Time goes in rounds. In each of them every cat has a place, alone at some thing or with another cat, and goes there from where it was.
use crate::breed::Who;
use crate::cat::Bit;
use crate::dress::Outfit;
use crate::mind::Nature;
use crate::pose::Act;
use crate::skits::Gait;

/// One cat in the park, as the server knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Visitor {
    pub id: u64,
    /// When it came, and when it was heard of last, in seconds since 1970.
    pub since: f64,
    pub seen: f64,
    pub name: String,
    pub who: Who,
    pub shape: f32,
    pub mop: f32,
    pub wear: Outfit,
    pub nature: Nature,
    /// How far it is from grown up.
    pub young: f32,
}

/// How long the park is, in units of the cat.
pub const LONG: f32 = 2280.0;
/// A round, and when in it everybody is where it wants to be, so that what belongs together begins.
const ROUND: f64 = 28.0;
const BEGINS: f32 = 10.0;
/// They do not all leave at the same moment.
const LINGER: f32 = 2.0;
/// Up to something, or down from it.
const LEAP: f32 = 0.45;
/// Two that meet are so far apart.
const APART: f32 = 84.0;

/// Mixes two numbers so well that nobody sees where they came from.
pub fn mix(a: u64, b: u64) -> u64 {
    let mut z = a.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ b.wrapping_add(0x2545_f491_4f6c_dd1d);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
/// From 0 to 1.
fn part(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// Where one waits who has just come.
    Gate(u8),
    /// Here two can meet.
    Meet(u8),
    /// At the post of the tree, on its lower board and on the upper one.
    Post,
    Board,
    Top,
    Water,
    Plant,
    Yarn,
    Carton,
    Flowers,
    Pouf,
    /// Behind the bar.
    Edge(u8),
}
use Place::*;
/// Where the things stand. The cats at them are beside them.
pub const TREE: f32 = 250.0;
pub const WATER: f32 = 655.0;
pub const PLANT: f32 = 800.0;
pub const YARN: f32 = 1130.0;
pub const CARTON: f32 = 1420.0;
pub const FLOWERS: f32 = 1735.0;
pub const POUF: f32 = 2030.0;
/// How high one sits there.
pub const BOARD_UP: f32 = 40.0;
pub const TOP_UP: f32 = 96.0;
pub const POUF_UP: f32 = 30.0;
const MEETS: [f32; 6] = [470.0, 940.0, 1275.0, 1580.0, 1880.0, 2170.0];
const ALONE: [Place; 11] = [Post, Board, Top, Water, Plant, Yarn, Carton, Flowers, Pouf, Edge(0), Edge(1)];

impl Place {
    /// Where, how high, and which way it looks there: 1 to the right, 0 at you.
    fn at(self) -> (f32, f32, f32) {
        match self {
            Gate(i) => (70.0 + 52.0 * i as f32, 0.0, 0.0),
            Meet(i) => (MEETS[i as usize], 0.0, 0.0),
            Post => (TREE - 104.0, 0.0, 1.0),
            Board => (TREE - 32.0, BOARD_UP, -1.0),
            Top => (TREE + 44.0, TOP_UP, 0.0),
            Water => (WATER - 40.0, 0.0, 1.0),
            Plant => (PLANT - 62.0, 0.0, 1.0),
            Yarn => (YARN - 60.0, 0.0, 1.0),
            Carton => (CARTON, 14.0, 0.0),
            Flowers => (FLOWERS - 46.0, 0.0, 1.0),
            Pouf => (POUF, POUF_UP, 0.0),
            Edge(i) => ([565.0, 1505.0][i as usize], 0.0, 0.0),
        }
    }
    /// How much this one would like to be there.
    fn draws(self, n: &Nature) -> f32 {
        match self {
            Pouf | Top | Board => n.lazy,
            Yarn | Flowers | Post => n.playful,
            Plant | Edge(_) | Carton => n.nosy,
            _ => 0.0,
        }
    }
    fn alone(self) -> &'static [(f32, Move)] {
        match self {
            Gate(_) => &GATE,
            Post => &AT_POST,
            Board => &ON_BOARD,
            Top => &ON_TOP,
            Water => &AT_WATER,
            Plant => &AT_PLANT,
            Yarn => &WITH_YARN,
            Carton => &IN_CARTON,
            Flowers => &IN_FLOWERS,
            Pouf => &ON_POUF,
            Edge(_) | Meet(_) => &AT_EDGE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Eye {
    /// At the other one, or where the place is that it has chosen.
    There,
    Away,
    /// At you.
    You,
}
/// What one of them does for a while.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Move {
    act: Act,
    /// So many units towards the other one, or away from it.
    go: f32,
    eye: Eye,
    /// One of `words::WORDS`, over its head.
    say: Option<usize>,
    bit: Option<Bit>,
    /// Where the yarn is in the end.
    yarn: f32,
}
const fn m(act: Act) -> Move {
    Move { act, go: 0.0, eye: Eye::There, say: None, bit: None, yarn: 0.0 }
}
impl Move {
    const fn go(self, go: f32) -> Move {
        Move { go, ..self }
    }
    const fn away(self) -> Move {
        Move { eye: Eye::Away, ..self }
    }
    const fn you(self) -> Move {
        Move { eye: Eye::You, ..self }
    }
    const fn say(self, w: usize) -> Move {
        Move { say: Some(w), ..self }
    }
    const fn bit(self, b: Bit) -> Move {
        Move { bit: Some(b), ..self }
    }
    const fn yarn(self, yarn: f32) -> Move {
        Move { yarn, ..self }
    }
}
use Bit::{Dust, Heart, Huff, Note, Star, Z};
// See `words::WORDS`.
const MEOW: usize = 0;
const MEOW_WHAT: usize = 1;
const MEOW_SOFT: usize = 2;
const MRROW: usize = 3;
const HISS: usize = 4;
const EK: usize = 6;
const WHAT: usize = 8;
const ALARM: usize = 9;
const ANGER: usize = 10;
const LOVE: usize = 12;
const JOY: usize = 16;
use crate::words::{PURR, YAWN};

// What one does alone, over and over.
const GATE: [(f32, Move); 5] = [(2.6, m(Act::Wave).you().say(MEOW)), (3.0, m(Act::Listen)), (5.0, m(Act::Sit).you()), (4.0, m(Act::Groom)), (3.0, m(Act::LookUp))];
const AT_POST: [(f32, Move); 5] = [(4.6, m(Act::Claw)), (1.6, m(Act::LookBack)), (4.0, m(Act::Claw)), (2.2, m(Act::Stretch)), (4.0, m(Act::Proud))];
const ON_BOARD: [(f32, Move); 4] = [(4.0, m(Act::Sit)), (4.6, m(Act::Flank)), (12.0, m(Act::Loaf)), (2.1, m(Act::Yawn).say(YAWN))];
const ON_TOP: [(f32, Move); 4] = [(3.0, m(Act::LookUp)), (3.0, m(Act::Chatter).say(EK)), (5.0, m(Act::Sit)), (12.0, m(Act::Loaf))];
const AT_WATER: [(f32, Move); 5] = [(5.0, m(Act::Drink)), (2.4, m(Act::Blep)), (4.0, m(Act::Drink)), (4.6, m(Act::Wash)), (4.0, m(Act::Sit))];
const AT_PLANT: [(f32, Move); 6] = [(2.4, m(Act::Sniff)), (1.6, m(Act::Swipe)), (2.4, m(Act::Tilt).say(WHAT)), (2.4, m(Act::Sniff)), (1.7, m(Act::Sneeze)), (4.0, m(Act::Sit))];
const WITH_YARN: [(f32, Move); 8] = [
    (1.4, m(Act::Crouch)),
    (1.6, m(Act::Swipe).yarn(95.0)),
    (1.4, m(Act::Listen).yarn(0.0)),
    (1.6, m(Act::Pounce).yarn(70.0)),
    (1.2, m(Act::Tilt).yarn(0.0)),
    (2.4, m(Act::Bat)),
    (1.6, m(Act::Swipe).yarn(120.0)),
    (2.6, m(Act::Cheer).yarn(0.0).bit(Star)),
];
const IN_CARTON: [(f32, Move); 5] = [(5.0, m(Act::Sit)), (2.6, m(Act::Listen)), (3.0, m(Act::Meow).say(MEOW_WHAT)), (8.0, m(Act::Sit)), (2.4, m(Act::Blink))];
const IN_FLOWERS: [(f32, Move); 6] = [(2.4, m(Act::LookUp)), (4.6, m(Act::Catch)), (3.0, m(Act::Chatter).say(EK)), (1.4, m(Act::Crouch)), (1.6, m(Act::Pounce)), (2.4, m(Act::Tilt).say(WHAT))];
const ON_POUF: [(f32, Move); 3] = [(4.6, m(Act::Knead).say(PURR)), (3.0, m(Act::Yawn)), (60.0, m(Act::Sleep).bit(Z))];
const AT_EDGE: [(f32, Move); 1] = [(60.0, m(Act::Peek))];

/// What two do together. The first one stands at the left, unless they need the room on that side. The last line goes on until they part.
type Duo = &'static [(f32, Move, Move)];
static FOND: [Duo; 4] = [
    // Nose to nose, and then head to head.
    &[
        (1.8, m(Act::Sniff).go(8.0), m(Act::Sniff).go(8.0)),
        (3.0, m(Act::Rub).go(12.0).say(LOVE), m(Act::Purr)),
        (3.0, m(Act::Purr).bit(Heart), m(Act::Rub).go(6.0)),
        (2.6, m(Act::Blink), m(Act::Blink).say(LOVE)),
        (9.0, m(Act::Loaf).bit(Heart), m(Act::Loaf)),
    ],
    // One washes the other.
    &[
        (1.6, m(Act::Meow).say(MEOW_SOFT), m(Act::Tilt)),
        (4.0, m(Act::Rub).go(22.0), m(Act::Purr).say(PURR)),
        (4.0, m(Act::Purr).bit(Heart), m(Act::Rub).go(4.0)),
        (9.0, m(Act::Sphinx), m(Act::Loaf).bit(Heart)),
    ],
    // Side by side, fast asleep.
    &[
        (2.1, m(Act::Yawn).go(8.0).say(YAWN), m(Act::Sit).go(8.0)),
        (2.1, m(Act::Loaf), m(Act::Yawn)),
        (2.2, m(Act::Loaf), m(Act::Stretch)),
        (9.0, m(Act::Sleep).bit(Z), m(Act::Sleep).bit(Z)),
    ],
    // They look at the sky together.
    &[
        (1.8, m(Act::Sniff).go(8.0), m(Act::Blink).say(LOVE)),
        (3.5, m(Act::LookUp).you(), m(Act::LookUp).you()),
        (3.0, m(Act::Purr).you().bit(Heart), m(Act::Tilt)),
        (9.0, m(Act::Vibe).you().bit(Note), m(Act::Vibe).you()),
    ],
];
static PLAY: [Duo; 4] = [
    // You are it! And now the other way round.
    &[
        (1.2, m(Act::Crouch), m(Act::Tilt).say(WHAT)),
        (0.7, m(Act::Pounce).go(18.0), m(Act::Startle).say(ALARM)),
        (1.4, m(Act::Run).go(410.0).bit(Dust), m(Act::Run).go(-410.0).bit(Dust)),
        (0.9, m(Act::Skid), m(Act::Skid)),
        (1.4, m(Act::Run).go(-410.0).bit(Dust), m(Act::Run).go(410.0).bit(Dust)),
        (0.9, m(Act::Skid), m(Act::Skid)),
        (3.0, m(Act::Flop), m(Act::Cheer).bit(Star)),
        (3.0, m(Act::Belly), m(Act::Swipe)),
        (9.0, m(Act::Side), m(Act::Sit).say(JOY)),
    ],
    // Boxing, but without claws.
    &[
        (1.2, m(Act::Crouch), m(Act::Crouch)),
        (3.0, m(Act::Box).go(10.0), m(Act::Box).go(10.0).bit(Star)),
        (1.6, m(Act::Swipe), m(Act::Startle).go(-10.0)),
        (3.0, m(Act::Box).bit(Star), m(Act::Box).go(10.0)),
        (2.6, m(Act::Cheer).say(JOY), m(Act::Flop)),
        (9.0, m(Act::Sit), m(Act::Belly).bit(Star)),
    ],
    // Good friends greet like this, and dance.
    &[
        (1.5, m(Act::Meow).say(MEOW), m(Act::Meow).say(MEOW)),
        (2.0, m(Act::Five).go(8.0), m(Act::Five).go(8.0).bit(Star)),
        (4.6, m(Act::Dance).bit(Note), m(Act::Dance)),
        (4.0, m(Act::Happy).you(), m(Act::Happy).you().bit(Note)),
        (9.0, m(Act::Sit), m(Act::Sit).say(JOY)),
    ],
    // One rolls, and then the other.
    &[
        (1.6, m(Act::Pounce), m(Act::Listen)),
        (3.0, m(Act::Roll), m(Act::Tilt).say(WHAT)),
        (3.0, m(Act::Swipe), m(Act::Roll).bit(Star)),
        (1.9, m(Act::Flip), m(Act::Sit)),
        (2.4, m(Act::Proud).say(JOY), m(Act::Cheer)),
        (9.0, m(Act::Sphinx), m(Act::Side)),
    ],
];
static CROSS: [Duo; 3] = [
    // Until one of them runs.
    &[
        (1.6, m(Act::SideEye), m(Act::Grumpy)),
        (2.2, m(Act::Arch).say(MRROW), m(Act::Crab)),
        (2.4, m(Act::Hiss).say(HISS), m(Act::Arch).bit(Huff)),
        (2.4, m(Act::Fluff).bit(Huff), m(Act::Hiss).say(HISS)),
        (0.9, m(Act::Swipe).go(16.0), m(Act::Startle).say(ALARM)),
        (1.2, m(Act::Arch), m(Act::Run).go(-330.0).bit(Dust)),
        (2.4, m(Act::Proud), m(Act::Sulk).away().say(ANGER)),
        (9.0, m(Act::Groom).away(), m(Act::Sulk).away().bit(Huff)),
    ],
    // Nobody gives way, and nobody dares.
    &[
        (2.4, m(Act::Grumpy), m(Act::SideEye)),
        (2.4, m(Act::Hiss).say(HISS), m(Act::Hiss)),
        (2.4, m(Act::Arch).bit(Huff), m(Act::Hiss).say(HISS)),
        (2.0, m(Act::Fluff).say(MRROW), m(Act::Fluff)),
        (9.0, m(Act::Sulk).away().bit(Huff), m(Act::Sulk).away()),
    ],
    // One meant well.
    &[
        (1.6, m(Act::Meow).say(MEOW_SOFT), m(Act::Sit)),
        (1.8, m(Act::Sniff).go(14.0), m(Act::SideEye)),
        (2.4, m(Act::Startle).go(-14.0).say(ALARM), m(Act::Hiss).say(HISS)),
        (3.0, m(Act::Cry), m(Act::Proud).away()),
        (9.0, m(Act::Loaf).away(), m(Act::Tail).away().bit(Huff)),
    ],
];
static POLITE: [Duo; 3] = [
    // Who are you?
    &[
        (2.2, m(Act::Sniff).go(8.0), m(Act::Sniff).go(8.0)),
        (1.8, m(Act::Tilt).say(WHAT), m(Act::Blink)),
        (2.0, m(Act::Meow).say(MEOW_WHAT), m(Act::Listen)),
        (2.0, m(Act::Listen), m(Act::Meow).say(MEOW)),
        (9.0, m(Act::Sit).you(), m(Act::Loaf)),
    ],
    // Birds!
    &[
        (2.0, m(Act::LookUp), m(Act::Sit)),
        (3.0, m(Act::Chatter).say(EK), m(Act::LookUp).away()),
        (3.0, m(Act::Chatter), m(Act::Chatter).away().say(EK)),
        (9.0, m(Act::Loaf), m(Act::Groom)),
    ],
    &[
        (1.6, m(Act::Bow), m(Act::Wave).say(MEOW)),
        (3.0, m(Act::Tail), m(Act::Bib)),
        (3.0, m(Act::Polite).you(), m(Act::SideEye)),
        (9.0, m(Act::Sphinx).you(), m(Act::Sit).you()),
    ],
];
#[cfg(test)]
static DUOS: [&[Duo]; 4] = [&FOND, &PLAY, &CROSS, &POLITE];

/// What they think of each other, from -1 to 1. It stays the same for ever, and both know.
fn liking(a: &Visitor, b: &Visitor) -> f32 {
    (part(mix(a.id ^ b.id, 77)) * 2.0 - 1.0) * 0.75 + (a.nature.fond + b.nature.fond) * 0.18
}
fn duo(a: &Visitor, b: &Visitor, round: u64) -> Duo {
    let h = mix(a.id ^ b.id, round);
    // Nobody is in the same mood every day.
    let l = liking(a, b) + (part(h) - 0.5) * 0.5;
    let lively = (a.nature.playful + b.nature.playful) * 0.25;
    let of: &[Duo] = match l {
        l if l < -0.28 => &CROSS,
        l if l < 0.02 => &POLITE,
        _ if part(mix(h, 1)) < 0.55 + lively => &PLAY,
        _ => &FOND,
    };
    of[(mix(h, 2) % of.len() as u64) as usize]
}

/// What a cat has to do in a round.
#[derive(Clone, Copy, Debug)]
struct Job {
    cat: u64,
    place: Place,
    /// When it leaves the place it had before.
    leaves: f32,
    with: Option<With>,
}
#[derive(Clone, Copy, Debug)]
struct With {
    other: u64,
    duo: Duo,
    /// It has the first part, or the second one.
    second: bool,
    /// Where the first one stands: -1 at the left.
    side: f32,
}
/// Who does what in this round. Whoever comes later waits at the gate.
fn plan(round: u64, cats: &[Visitor]) -> Vec<Job> {
    let begin = round as f64 * ROUND;
    let mut left: Vec<&Visitor> = cats.iter().filter(|c| c.since <= begin).collect();
    left.sort_by_key(|c| (mix(c.id, round), c.id));
    let mut meets: Vec<u8> = (0..MEETS.len() as u8).collect();
    meets.sort_by_key(|i| mix(*i as u64 + 100, round));
    let mut free = ALONE.to_vec();
    let mut jobs = vec![];
    while let Some(c) = left.pop() {
        let h = mix(c.id, round);
        let leaves = |c: &Visitor| part(mix(c.id, round + 5)) * LINGER;
        if !left.is_empty() && !meets.is_empty() && part(mix(h, 3)) < 0.62 {
            let o = left.remove((mix(h, 4) % left.len() as u64) as usize);
            let at = meets.pop().unwrap_or(0);
            // Who begins depends on neither of them.
            let (a, b) = if (mix(c.id ^ o.id, round + 9) & 1 == 0) == (c.id < o.id) { (c, o) } else { (o, c) };
            let with = |other: u64, second: bool| With { other, duo: duo(a, b, round), second, side: if MEETS[at as usize] < LONG / 2.0 { -1.0 } else { 1.0 } };
            jobs.push(Job { cat: a.id, place: Meet(at), leaves: leaves(a), with: Some(with(b.id, false)) });
            jobs.push(Job { cat: b.id, place: Meet(at), leaves: leaves(b), with: Some(with(a.id, true)) });
            continue;
        }
        let best = |(_, p): &(usize, &Place)| part(mix(h, 20 + ALONE.iter().position(|a| a == *p).unwrap_or(0) as u64)) + p.draws(&c.nature) * 0.3;
        let i = free.iter().enumerate().max_by(|a, b| best(a).total_cmp(&best(b))).map_or(0, |f| f.0);
        jobs.push(Job { cat: c.id, place: free.remove(i), leaves: leaves(c), with: None });
    }
    jobs
}

/// How a cat is right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Being {
    pub x: f32,
    /// Above the bar.
    pub up: f32,
    pub act: Act,
    /// Seconds since that began, and how many strides it has made.
    pub t: f32,
    pub stride: f32,
    /// 1 looks to the right, 0 at you.
    pub way: f32,
    /// A word, and for how long already.
    pub say: Option<(usize, f32)>,
    pub bit: Option<Bit>,
    pub place: Place,
    /// It is on its way.
    pub walks: bool,
}
/// Everything that goes on in the park. It remembers who had what to do, so that nobody turns round when somebody else comes or goes.
#[derive(Default)]
pub struct Show {
    jobs: Vec<(u64, Vec<Job>)>,
    cats: Vec<Visitor>,
}
impl Show {
    /// Who is there at `now`.
    pub fn see(&mut self, cats: &[Visitor], now: f64) {
        self.cats = cats.to_vec();
        let round = (now.max(0.0) / ROUND) as u64;
        for r in [round.saturating_sub(1), round] {
            if !self.jobs.iter().any(|j| j.0 == r) {
                self.jobs.push((r, plan(r, cats)));
            }
        }
        self.jobs.retain(|j| j.0 + 1 >= round && j.0 <= round);
    }
    fn job(&self, round: u64, id: u64) -> Option<&Job> {
        self.jobs.iter().find(|j| j.0 == round)?.1.iter().find(|j| j.cat == id)
    }
    pub fn being(&self, c: &Visitor, now: f64) -> Being {
        let round = (now.max(0.0) / ROUND) as u64;
        let t = (now - round as f64 * ROUND) as f32;
        let Some(job) = self.job(round, c.id) else { return gate(c, now) };
        let before = |t: f32| match self.job(round.wrapping_sub(1), c.id) {
            Some(j) => self.stays(j, t + ROUND as f32),
            None => gate(c, round as f64 * ROUND + t as f64),
        };
        if t < job.leaves {
            return before(t);
        }
        let from = before(job.leaves);
        let to = self.stays(job, 0.0);
        travel(&from, &to, job.leaves, t).unwrap_or_else(|| self.stays(job, t))
    }
    /// What it does at its place, `t` seconds into the round.
    fn stays(&self, job: &Job, t: f32) -> Being {
        let (x, up, way) = job.place.at();
        let still = Being { x, up, act: Act::Sit, t, stride: 0.0, way, say: None, bit: None, place: job.place, walks: false };
        let Some(w) = job.with else {
            let (steps, since) = (job.place.alone(), t - BEGINS);
            if since < 0.0 {
                // As it came.
                return Being { act: steps[0].1.act, way: turned(steps[0].1.eye, way), ..still };
            }
            let (m, t) = turn(steps, since);
            return Being { act: m.act, t, way: turned(m.eye, way), say: m.say.map(|s| (s, t)), bit: m.bit, ..still };
        };
        // Both, for they look at each other.
        let since = t - BEGINS;
        let steps = w.duo.iter().map(|d| (d.0, if w.second { d.2 } else { d.1 }));
        let others = w.duo.iter().map(|d| (d.0, if w.second { d.1 } else { d.2 }));
        let side = if w.second { -w.side } else { w.side };
        let (mine, (secs, m), at) = part_of(steps, since);
        let (theirs, ..) = part_of(others, since);
        let x0 = x;
        let x = x0 + side * (APART / 2.0 - mine);
        let other = x0 - side * (APART / 2.0 - theirs);
        let there = if other >= x { 1.0 } else { -1.0 };
        if !self.cats.iter().any(|c| c.id == w.other) {
            // Where has it gone?
            let act = if m.go != 0.0 && at < 0.1 { Act::Stand } else { Act::Sit };
            return Being { x, act, way: there, ..still };
        }
        if since < 0.0 {
            return Being { x, way: there, ..still };
        }
        let Some(g) = Gait::ALL.into_iter().find(|g| g.act() == m.act).filter(|_| m.go != 0.0) else {
            return Being { x, act: m.act, t: at, way: if m.eye == Eye::You { 0.0 } else { turned(m.eye, there) }, say: m.say.map(|s| (s, at)), bit: m.bit, ..still };
        };
        Being { x, act: m.act, t: at, stride: (m.go * (at / secs).min(1.0)).abs() / g.speed().1, way: -side * m.go.signum(), say: m.say.map(|s| (s, at)), bit: m.bit, walks: true, ..still }
    }
    /// How far the yarn has rolled from where it lies.
    pub fn yarn(&self, now: f64) -> f32 {
        let round = (now.max(0.0) / ROUND) as u64;
        let t = (now - round as f64 * ROUND) as f32;
        let of = |r: u64, t: f32| self.jobs.iter().find(|j| j.0 == r).and_then(|j| j.1.iter().find(|j| j.place == Yarn)).filter(|_| t >= BEGINS).map(|j| (j, t - BEGINS));
        let last = of(round.wrapping_sub(1), t + ROUND as f32).filter(|(j, _)| self.job(round, j.cat).is_some_and(|n| t < n.leaves));
        let Some((_, since)) = of(round, t).or(last) else { return 0.0 };
        let (i, at) = index(&WITH_YARN, since);
        let (secs, m) = WITH_YARN[i];
        let was = WITH_YARN[(i + WITH_YARN.len() - 1) % WITH_YARN.len()].1.yarn;
        // It takes the paw a moment to get there.
        let k = ((at - 0.25) / (secs - 0.4)).clamp(0.0, 1.0);
        was + (m.yarn - was) * k * (2.0 - k)
    }
}
fn turned(e: Eye, way: f32) -> f32 {
    match e {
        Eye::There => way,
        Eye::Away => -way,
        Eye::You => 0.0,
    }
}
/// Which step of these it is, over and over, and since when.
fn index(steps: &[(f32, Move)], t: f32) -> (usize, f32) {
    let mut t = t % steps.iter().map(|s| s.0).sum::<f32>();
    for (i, s) in steps.iter().enumerate() {
        if t < s.0 {
            return (i, t);
        }
        t -= s.0;
    }
    (0, 0.0)
}
fn turn(steps: &[(f32, Move)], t: f32) -> (Move, f32) {
    let (i, t) = index(steps, t);
    (steps[i].1, t)
}
/// Once through these: how far it has gone by then, what it does, and since when. The last one has no end.
fn part_of(steps: impl Iterator<Item = (f32, Move)>, t: f32) -> (f32, (f32, Move), f32) {
    let (mut gone, mut begin, mut now) = (0.0, 0.0, ((1.0, m(Act::Sit)), 0.0));
    for (secs, m) in steps {
        if t < begin {
            break;
        }
        // Whoever only leans over does that gently.
        let k = ((t - begin) / secs).min(1.0);
        gone += m.go * if m.go.abs() < 60.0 { (k * 2.0).min(1.0) } else { k };
        now = ((secs, m), t - begin);
        begin += secs;
    }
    (gone, now.0, now.1)
}
/// It has just come: from the side to the gate, and there it waits for the next round.
fn gate(c: &Visitor, now: f64) -> Being {
    let place = Gate((mix(c.id, 1) % 5) as u8);
    let (x, up, way) = place.at();
    let still = Being { x, up, act: Act::Sit, t: 0.0, stride: 0.0, way, say: None, bit: None, place, walks: false };
    let t = (now - c.since).max(0.0) as f32;
    let from = Being { x: -70.0, ..still };
    travel(&from, &still, 0.0, t).unwrap_or_else(|| {
        let (m, t) = turn(&GATE, t - (x + 70.0) / gait(x + 70.0).speed().0);
        Being { act: m.act, t: t.max(0.0), way: turned(m.eye, 1.0), say: m.say.map(|s| (s, t)), ..still }
    })
}
fn gait(far: f32) -> Gait {
    match far {
        f if f < 340.0 => Gait::Walk,
        f if f < 720.0 => Gait::Trot,
        _ => Gait::Run,
    }
}
/// From one place to another: down, along the bar, and up. `None` once it is there.
fn travel(from: &Being, to: &Being, leaves: f32, now: f32) -> Option<Being> {
    let (dx, t) = (to.x - from.x, now - leaves);
    if dx.abs() < 4.0 && (to.up - from.up).abs() < 4.0 {
        return None;
    }
    let way = if dx < 0.0 { -1.0 } else { 1.0 };
    // A leap goes a little ahead.
    let (down, up) = (from.up > 4.0, to.up > 4.0);
    let step = |on: bool| if on { 46f32.min(dx.abs() / 2.0) } else { 0.0 };
    let (a, b) = (from.x + way * step(down), to.x - way * step(up));
    let g = gait((b - a).abs());
    let lasts = (b - a).abs() / g.speed().0;
    let go = Being { act: g.act(), way, say: None, bit: None, walks: true, up: 0.0, ..*to };
    let leap = |x0: f32, x1: f32, y0: f32, y1: f32, t: f32| {
        let k = (t / LEAP).clamp(0.0, 1.0);
        Some(Being { act: Act::Jump, t, x: x0 + (x1 - x0) * k, up: y0 + (y1 - y0) * k + 4.0 * 22.0 * k * (1.0 - k), ..go })
    };
    let first = if down { LEAP } else { 0.0 };
    if t < first {
        return leap(from.x, a, from.up, 0.0, t);
    }
    if t < first + lasts {
        let far = (t - first) * g.speed().0;
        return Some(Being { x: a + way * far, t: t - first, stride: far / g.speed().1, ..go });
    }
    if up && t < first + lasts + LEAP {
        return leap(b, to.x, 0.0, to.up, t - first - lasts);
    }
    None
}
/// Whoever is called home runs out of the park by the nearer side, from `x`, and has been running for `t` seconds. `None`: gone.
pub fn off(x: f32, up: f32, t: f32) -> Option<Being> {
    let way = if x < LONG / 2.0 { -1.0 } else { 1.0 };
    let far = t * Gait::Run.speed().0;
    let at = x + way * far;
    let up = (up - t * t * 700.0).max(0.0);
    (-90.0..LONG + 90.0).contains(&at).then_some(Being { x: at, up, act: Act::Run, t, stride: far / Gait::Run.speed().1, way, say: None, bit: Some(Dust), place: Gate(0), walks: true })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dress::BARE;

    fn cats(n: u64) -> Vec<Visitor> {
        (0..n)
            .map(|i| {
                let of = |k| part(mix(i, k)) * 2.0 - 1.0;
                let nature = Nature { lazy: of(1), playful: of(2), fond: of(3), nosy: of(4) };
                Visitor { id: mix(i, 99), since: 1000.0 + i as f64 * 7.0, seen: 0.0, name: String::new(), who: (0, 0), shape: 2.0, mop: 0.0, wear: BARE, nature, young: 0.0 }
            })
            .collect()
    }
    /// Two who look at different times see the same.
    #[test]
    fn everybody_sees_the_same_park() {
        let all = cats(10);
        let mut other = all.clone();
        other.reverse();
        let (mut a, mut b) = (Show::default(), Show::default());
        for i in 0..4000 {
            let now = 1200.0 + i as f64 * 0.37;
            a.see(&all, now);
            if i % 90 == 0 {
                // This one has only just begun to look.
                b = Show::default();
            }
            if i % 3 == 0 {
                b.see(&other, now);
                all.iter().for_each(|c| assert_eq!(a.being(c, now), b.being(c, now), "{now}"));
                assert_eq!(a.yarn(now), b.yarn(now));
            }
        }
    }
    #[test]
    fn nobody_jumps_from_place_to_place() {
        for n in [1, 2, 3, 7, 10] {
            let all = cats(n);
            let mut s = Show::default();
            let mut was: Vec<Option<Being>> = vec![None; all.len()];
            let mut now = 1000.0;
            while now < 4000.0 {
                let here: Vec<Visitor> = all.iter().filter(|c| c.since <= now).cloned().collect();
                s.see(&here, now);
                for (i, c) in all.iter().enumerate().filter(|c| c.1.since <= now) {
                    let b = s.being(c, now);
                    if let Some(w) = was[i] {
                        assert!((b.x - w.x).abs() < 20.0 && (b.up - w.up).abs() < 20.0, "{n} {now}: {w:?} {b:?}");
                    }
                    assert!((-71.0..LONG + 20.0).contains(&b.x) && b.up >= 0.0 && b.t >= -30.0, "{b:?}");
                    was[i] = Some(b);
                }
                now += 0.04;
            }
        }
    }
    #[test]
    fn there_is_a_place_for_everyone() {
        let all = cats(10);
        for round in 100..1100 {
            let jobs = plan(round, &all);
            assert_eq!(jobs.len(), 10);
            for (i, j) in jobs.iter().enumerate() {
                assert_eq!(jobs.iter().filter(|o| o.place == j.place).count(), if j.with.is_some() { 2 } else { 1 });
                assert!(jobs[i + 1..].iter().all(|o| o.cat != j.cat));
            }
        }
    }
    /// They like each other, play, quarrel, and are polite, and everything there is gets used.
    #[test]
    fn everything_happens_sooner_or_later() {
        let all = cats(10);
        let jobs: Vec<Job> = (100..1100).flat_map(|r| plan(r, &all)).collect();
        assert!(ALONE.iter().all(|p| jobs.iter().any(|j| j.place == *p)));
        let of = |d: &Duo| jobs.iter().filter(|j| j.with.is_some_and(|w| std::ptr::eq(w.duo, *d))).count();
        let n: Vec<usize> = DUOS.iter().map(|k| k.iter().map(of).sum()).collect();
        assert!(DUOS.iter().flat_map(|k| k.iter()).all(|d| of(d) > 0) && n.iter().all(|n| *n > 300), "{n:?}");
    }
    /// If one goes home, all the others go on with what they do.
    #[test]
    fn whoever_leaves_does_not_disturb_the_others() {
        let all = cats(8);
        let (mut a, mut b) = (Show::default(), Show::default());
        let now = 100.0 * ROUND + 4.0;
        a.see(&all, now);
        b.see(&all, now);
        for i in 0..200 {
            let now = now + i as f64 * 0.1;
            a.see(&all, now);
            b.see(&all[1..], now);
            for c in &all[1..] {
                let with = b.job(100, c.id).unwrap().with.is_some_and(|w| w.other == all[0].id);
                assert!(with || a.being(c, now) == b.being(c, now));
            }
        }
    }
    /// What they do together is long enough for a round, and nobody runs out of the park.
    #[test]
    fn the_scenes_fit() {
        for d in DUOS.iter().flat_map(|k| k.iter()) {
            let long: f32 = d.iter().map(|s| s.0).sum();
            assert!((15.0..24.0).contains(&long), "{long}");
            for s in *d {
                for m in [s.1, s.2] {
                    assert!(m.go.abs() < 60.0 || m.act == Act::Run && (m.go.abs() / s.0 - 300.0).abs() < 40.0, "{m:?}");
                }
            }
        }
    }
    #[test]
    fn it_goes_home_by_the_nearer_side() {
        assert!(off(300.0, 90.0, 0.5).is_some_and(|b| b.x < 300.0 && b.way < 0.0));
        assert!(off(300.0, 0.0, 2.0).is_none() && off(2000.0, 0.0, 0.5).is_some_and(|b| b.x > 2000.0));
    }
}
