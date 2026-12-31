//! What the cat wants, and how it gets there. Nothing in here knows about Windows, so all of it can be tried out in tests.
mod care;
#[cfg(test)]
mod days;
mod whim;
use crate::antics::fly;
use crate::body::Body as Needs;
use crate::bond::{Deed, Level};
use crate::cat::Bit;
use crate::clock::LEAPS;
use crate::clockwork::Works;
use crate::diary::Diary;
use crate::guests::{Guest, Kind, Manner};
use crate::icons::{Icon, Neck, Veil};
use crate::mind::Mind;
use crate::pose::{falling, landing, landing_time, pose, round, Act, Pose};
use crate::props::{Prop, Seen};
use crate::skits::{self, wild, Gait, Skit, Step};
use crate::temper::{Feels, Fling, Temper, ROUGH};
use crate::toys::{level, Toy};
use crate::ware::{Item, Stage, Ware};
use crate::will::Wish;
use crate::words;
use crate::world::{under, Ground, Perch, Spot, World};
use std::collections::VecDeque;
use std::f32::consts::TAU;

const GRAVITY: f32 = 2300.0;
/// Higher than this, in units of the interface, no cat jumps.
const REACH: f32 = 170.0;

/// Chance, but the same one every time for the same seed.
#[derive(Clone, Debug, PartialEq)]
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed | 1)
    }
    pub fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    fn pick<T: Copy>(&mut self, of: &[(T, f32)]) -> T {
        let mut left = self.roll() * of.iter().map(|o| o.1).sum::<f32>();
        for (t, w) in of {
            left -= w;
            if left <= 0.0 {
                return *t;
            }
        }
        of[of.len() - 1].0
    }
}

pub use care::{Care, Dish, Fill};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Calm,
    Normal,
    Lively,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habits {
    /// Pixels in one of the hundred units a cat is high.
    pub s: f32,
    pub home_right: bool,
    pub mood: Mood,
    /// Goes after the pointer now and then.
    pub hunts: bool,
    /// Which of `skits::QUIRKS` it has.
    pub kind: usize,
    /// Somebody may drop by.
    pub guests: bool,
    /// Goes behind the icons of the apps.
    pub hides: bool,
}

/// What the cat can sense besides the ground.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sense {
    pub pointer: (f32, f32),
    /// Seconds since the user touched anything.
    pub idle: f32,
    pub night: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// It came down on an island, or pats it: where, and how hard from 0 to 1.
    Touch(f32, f32, f32),
    /// In the playroom: a paw comes to this place, to the side it moves, and how strong it is.
    Paw(f32, f32, f32, f32),
    /// It lands there.
    Thud(f32, f32, f32),
}

/// A thing in the air, in pixels of the desktop.
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub kind: Bit,
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub size: f32,
    pub age: f32,
    life: f32,
}
impl Mote {
    pub fn part(&self) -> f32 {
        self.age / self.life
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Trip {
    x: f32,
    gait: Gait,
    then: Act,
    time: f32,
}

/// How far down it goes behind an icon, in units of the cat: with that its ears are gone, too.
const DEEP: f32 = 66.0;
/// The dive behind an icon: seconds to gather for it, how fast it leaves the ground and falls (units), how deep its nose is when only the tail
/// is left, how fast that follows, and how deep all of it is gone.
const GATHERS: f32 = 0.24;
const HOP: (f32, f32) = (215.0, 1350.0);
const TAIL: (f32, f32) = (62.0, 84.0);
const SUNK: f32 = 104.0;
/// So far it comes up at first: ears and a bit of forehead.
const EARS: f32 = 0.63;
/// Where it is while its body is `Behind`.
#[derive(Clone, Copy, Debug)]
struct Nook {
    mid: f32,
    top: f32,
    /// It does not come up to look.
    wholly: bool,
    /// 0 is all gone, at 1 it looks over the icon. It starts from above that.
    up: f32,
    want: f32,
    /// Seconds until it changes its mind, how often it will still look, and seconds until it has had enough.
    left: f32,
    looks: u32,
    time: f32,
    /// How long the pointer has been on the icon.
    felt: f32,
    /// Seconds since it began to dive, as long as it does, and where that was.
    dive: Option<f32>,
    from: f32,
    /// Seconds it still listens before it comes up all the way.
    shy: f32,
}

/// What it has got up for by itself. If something comes in between it is put off, and not forgotten: see `Cat::puts_off`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Urge {
    /// To ask you for this.
    Beg(Wish),
    /// To wait where its bowl always is.
    Await,
    Wash,
    Play,
    /// To be with you.
    Seek,
    Stroll,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Body {
    /// Behind the icon of an app. See `Nook`.
    Behind,
    /// On the ground, doing `act` for so long.
    Rest,
    /// Gathering for a jump to there.
    Ready {
        x: f32,
        y: f32,
        left: f32,
    },
    Air {
        vx: f32,
        vy: f32,
    },
    Held {
        vx: f32,
        vy: f32,
    },
    /// Up the front of the bar. Up there it loses its hold.
    Climb {
        slip: f32,
        /// Where up there: it gets below that first.
        to: f32,
    },
}

/// So many seconds a toy stays out, counted from when your hand let go of it.
const STAYS: f32 = 60.0;
/// One on the end of your hand goes sooner when you do not play with it: the hand lies still, or is busy far from the bar.
const IDLES: f32 = 15.0;

/// A toy that is out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub kind: Toy,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub roll: f32,
    pub held: bool,
    /// Seconds the cat still cares.
    pub fun: f32,
    /// Seconds since it came out of the box or out of your hand.
    age: f32,
    /// The mouse runs this way, and rests for so long.
    pub way: f32,
    rest: f32,
    /// Seconds since a toy that follows the pointer moved.
    still: f32,
    /// Seconds in which your hand has not played with it.
    idle: f32,
    /// How often it has frightened the cat.
    scares: u32,
    /// What drives the mouse.
    pub works: Works,
}
impl Ball {
    /// How much of the spring of the mouse is left.
    fn wound(&self) -> f32 {
        (self.fun / 7.0).clamp(0.0, 1.0)
    }
    pub fn radius(&self) -> f32 {
        self.kind.radius()
    }
    /// How much of it is there: in the end it fades.
    pub fn there(&self) -> f32 {
        ((STAYS - self.age).min(IDLES - self.idle) / 0.5).clamp(0.0, 1.0)
    }
}

/// What it has noticed of your hand, and how much more of that it wants.
#[derive(Clone, Copy, Debug, Default)]
struct Hand {
    /// Seconds in which another click makes it two.
    twice: f32,
    /// Strokes of the brush.
    brush: f32,
    /// Seconds for which it still counts as moving over the fur.
    goes: f32,
    /// How long it has been still in front of its nose, and seconds until that is interesting again.
    still: f32,
    nosy: f32,
    /// How far it went round the cat, in radians, and where it was last.
    turns: f32,
    at: Option<f32>,
    /// Where it was while it holds the cat.
    grip: Option<(f32, f32)>,
    /// Seconds it has been stroked, and seconds in which it does not want any more.
    fond: f32,
    enough: f32,
    /// Seconds it has been held gently.
    snug: f32,
    /// What is left of a turn in the air, in radians.
    thrown: f32,
    /// Seconds you have been there without a break.
    work: f32,
    /// How far it was stroked from the tail to the head, and how much it crackles.
    against: f32,
    spark: f32,
}
/// When the lids begin to go down, on the clock that counts down to it, and how many seconds they need to be up again.
const BLINK: (f32, f32) = (0.11, 0.24);
/// The tip of its nose, seen from the middle of its head.
const NOSE: f32 = 5.0;
/// So long into each of three times the hind foot of a rabbit hits the ground: see `Act::Tap` in `hare`.
const THUMP: f32 = 0.39;
/// Held gently for so long, it purrs.
const SNUG: f32 = 3.0;
/// After so many seconds you should get up.
const WORK: f32 = 50.0 * 60.0;

#[derive(Clone)]
pub struct Cat {
    /// Where the paws are.
    pub x: f32,
    pub y: f32,
    pub face: f32,
    faces: f32,
    pub act: Act,
    /// Seconds in this act, and seconds until something else.
    pub t: f32,
    left: f32,
    body: Body,
    trip: Option<Trip>,
    /// What comes after this.
    plan: VecDeque<Step>,
    /// What that is about, if it is about anything.
    urge: Option<Urge>,
    /// The scenes it has played lately.
    lately: VecDeque<usize>,
    /// How many more islands before it goes home.
    stops: u32,
    /// Seconds until it feels like going out.
    bored: f32,
    /// Seconds until its fur needs a wash, and until it plays by itself. Neither waits for chance.
    itch: f32,
    alone: f32,
    stride: f32,
    /// It has the legs of a rabbit: see `hare`.
    pub hare: bool,
    /// From 0, when it sets off, to 1 at full speed.
    push: f32,
    /// Down in front of the bar, and on its way up from there.
    low: bool,
    rise: bool,
    /// Seconds it needs after a slip.
    daze: f32,
    nook: Option<Nook>,
    /// Below this it cannot be seen: it comes out from behind something.
    veil: Option<Neck>,
    /// Seconds until it may hide again.
    hidden: f32,
    /// Where in the playroom it sits above the floor, and where it is about to climb to.
    perch: Option<Spot>,
    mount: Option<Spot>,
    /// It goes on foot, up where it is.
    aloft: bool,
    /// What it goes to is there.
    aim: Option<f32>,
    pub shape: Pose,
    pub clock: f32,
    rot: f32,
    swing: f32,
    gaze: (f32, f32),
    blink: f32,
    /// How quickly the eyes move.
    glance: f32,
    /// Strokes of the hand.
    petted: f32,
    /// Clicks, forgotten after a while.
    pokes: f32,
    pointer: (f32, f32),
    chase_rest: f32,
    /// Seconds until something can frighten it again.
    nerves: f32,
    /// Shakes of the hand that holds it.
    shakes: f32,
    last_way: f32,
    pub says: Option<(usize, f32)>,
    /// What it lacks was a cry the last time, and not a picture.
    cried: bool,
    puff: f32,
    pub motes: Vec<Mote>,
    pub events: Vec<Event>,
    /// The word for what goes on right now.
    hummed: Option<usize>,
    /// Seconds until it calls just so.
    quiet: f32,
    pub ball: Option<Ball>,
    pub guest: Option<Guest>,
    /// Seconds until the next one.
    visit: f32,
    /// Something that can be knocked over, seconds until the next one, and whether you asked for it.
    pub ware: Option<Item>,
    mischief: f32,
    asked: bool,
    /// Pushes it still takes. The last one may be a swipe.
    shoves: u32,
    swipes: bool,
    /// It has noticed the one that is here.
    seen: f32,
    /// What it makes of that one, and what it made of each kind the last time.
    manner: Manner,
    before: [Option<Manner>; Kind::ALL.len()],
    /// Seconds they have been together, and how often it has run from it.
    along: f32,
    fled: u32,
    /// What it does once that one has gone.
    bye: Option<&'static [Skit]>,
    dice: Dice,
    hand: Hand,
    /// What it was doing when you began to stroke it, and for how long. It stays like that, and enjoys it.
    basks: Option<(Act, f32)>,
    napping: bool,
    /// Sung to sleep: only you can wake it.
    pub lulled: bool,
    /// And still on its way to where it sleeps.
    beds: bool,
    /// The hand that did it is still there. That is not a stroke.
    hushed: bool,
    /// Seconds until it can leap at something again.
    breath: f32,
    /// Seconds until a leap counts as a hit again.
    struck: f32,
    /// Seconds it keeps hold of a toy.
    grip: f32,
    /// It has had enough of this toy, or lost sight of it.
    done: bool,
    lost: bool,
    /// It says goodbye and runs off the screen.
    leaving: bool,
    /// It does what you asked to see. Toys and guests have to wait.
    shows: bool,
    /// Its menu is open: it stays where it is.
    pub still: bool,
    pub mind: Mind,
    pub temper: Temper,
    /// How it left your hand, until it comes down.
    flung: Option<Fling>,
    /// How far it still has to turn until its paws are below it, and how near the ground is: 0 to 1.
    twist: f32,
    near: f32,
    /// How hard it came down, from 0 to 1, and how fast it still slides.
    impact: f32,
    slide: f32,
    /// This scene is its answer to what you did. Toys and guests have to wait.
    upset: bool,
    /// Seconds until it may ask for you again.
    shyness: f32,
    /// What goes on inside it, and what it does about that.
    pub needs: Needs,
    pub care: Care,
    pub diary: Diary,
    /// The toy that is out, as it sees it, and what it hopes for.
    game: whim::Game,
    /// The bowls on the bar: food, and water.
    pub dishes: [Option<Dish>; 2],
}

impl Cat {
    pub fn new(w: &World, h: &Habits, seed: u64) -> Cat {
        let x = home(w, h);
        let g = w.grounds();
        Cat {
            x,
            y: g[under(&g, x)].y,
            face: if h.home_right { -1.0 } else { 1.0 },
            faces: if h.home_right { -1.0 } else { 1.0 },
            act: Act::Sit,
            t: 0.0,
            left: 5.0,
            body: Body::Rest,
            trip: None,
            plan: VecDeque::new(),
            urge: None,
            lately: VecDeque::new(),
            stops: 0,
            bored: 14.0,
            itch: 40.0,
            alone: 22.0,
            stride: 0.0,
            hare: false,
            push: 0.0,
            low: false,
            rise: false,
            daze: 0.0,
            nook: None,
            veil: None,
            hidden: 30.0,
            perch: None,
            mount: None,
            aloft: false,
            aim: None,
            shape: pose(Act::Sit, 0.0, 0.0),
            clock: 0.0,
            rot: 0.0,
            swing: 0.0,
            gaze: (0.0, 0.0),
            blink: 3.0,
            glance: 0.0,
            petted: 0.0,
            pokes: 0.0,
            pointer: (0.0, 0.0),
            chase_rest: 10.0,
            nerves: 20.0,
            shakes: 0.0,
            last_way: 0.0,
            says: None,
            cried: false,
            puff: 0.0,
            motes: vec![],
            events: vec![],
            hummed: None,
            quiet: 75.0,
            ball: None,
            guest: None,
            ware: None,
            mischief: 70.0,
            asked: false,
            shoves: 0,
            swipes: false,
            visit: 100.0,
            seen: 0.0,
            manner: Manner::Hunts,
            before: [None; Kind::ALL.len()],
            along: 0.0,
            fled: 0,
            bye: None,
            dice: Dice::new(seed),
            hand: Hand::default(),
            basks: None,
            napping: false,
            lulled: false,
            beds: false,
            hushed: false,
            breath: 0.0,
            struck: 0.0,
            grip: 0.0,
            done: false,
            lost: false,
            leaving: false,
            shows: false,
            still: false,
            mind: Mind::default(),
            shyness: 45.0,
            temper: Temper::default(),
            flung: None,
            twist: 0.0,
            near: 0.0,
            impact: 0.0,
            slide: 0.0,
            upset: false,
            needs: Needs::default(),
            care: Care::default(),
            diary: Diary::default(),
            game: whim::Game::default(),
            dishes: [None; 2],
        }
    }

    /// Between you and the bar. There it lets every click through.
    pub fn low(&self) -> bool {
        self.low
    }
    pub fn inside(&self, w: &World) -> bool {
        !self.low && w.indoors(self.x)
    }
    /// What it can stand on where it is.
    fn level(&self, w: &World) -> Vec<Ground> {
        if self.low {
            vec![Ground { x0: w.left, x1: w.right, y: w.base, island: false, flat: (w.left, w.right) }]
        } else {
            let mut g = w.grounds();
            if let Some(p) = self.perched(w) {
                // Instead of what is below it.
                g = g.into_iter().flat_map(|g| [Ground { x1: g.x1.min(p.x0), ..g }, Ground { x0: g.x0.max(p.x1), ..g }]).filter(|g| g.x1 > g.x0).collect();
                g.push(Ground { x0: p.x0, x1: p.x1, y: p.y, island: false, flat: (p.x0, p.x1) });
                g.sort_by(|a, b| a.x0.total_cmp(&b.x0));
            }
            g
        }
    }
    /// What is in front of it.
    pub fn veil(&self) -> Option<Veil> {
        let paws = self.nook.is_some_and(|n| (0.9..=1.02).contains(&n.up) && n.want > 0.5);
        (self.low || self.veil.is_some()).then_some(Veil { line: self.veil.map(|v| v.line), paws, neck: self.veil })
    }
    /// Nothing of it can be seen.
    pub fn gone(&self) -> bool {
        self.body == Body::Behind && self.nook.is_some_and(|n| n.up < 0.01)
    }
    /// It is behind an icon, or will soon need to know where they are.
    pub fn lurks(&self) -> bool {
        self.low || self.veil.is_some() || self.plan.iter().any(|s| matches!(s, Step::Hide(_) | Step::Down))
    }
    fn perched(&self, w: &World) -> Option<Perch> {
        w.room()?.perch(self.perch?)
    }
    /// Deep in something: only its head can be seen.
    fn tucked(&self) -> bool {
        self.perch.is_some_and(|p| p.deep()) && self.body == Body::Rest
    }
    /// Pictures a second that are enough right now.
    pub fn pace(&self) -> f32 {
        let still = self.body == Body::Rest && self.trip.is_none() && self.guest.is_none();
        let ball = self.ball.is_some_and(|b| b.kind.led() || b.held || b.kind == Toy::Mouse || b.vx.abs() + b.vy.abs() > 1.0 || b.there() < 1.0);
        if let Some(n) = self.nook.filter(|_| self.body == Body::Behind) {
            // The pointer may come at any time.
            return if (n.up - n.want).abs() > 0.01 {
                60.0
            } else if n.up < 0.01 && self.says.is_none() {
                12.0
            } else {
                24.0
            };
        }
        match self.act {
            _ if self.hare && Gait::ALL.iter().any(|g| g.act() == self.act) => 60.0,
            Act::Tap if self.hare => 48.0,
            // Slow steps move it by less than a dot at a time.
            Act::Walk | Act::Sneak => 36.0,
            Act::Trot | Act::Climb => 45.0,
            _ if self.ware.as_ref().is_some_and(Item::moving) => 60.0,
            Act::Nudge if self.busy() => 48.0,
            // The lids go down and up in no time.
            _ if self.blink < BLINK.0 + 0.03 && self.shape.eye > 0.3 => 60.0,
            Act::Run | Act::Hop | Act::Jump | Act::Fall | Act::Land | Act::Dangle | Act::Flip | Act::Skid | Act::Oiia => 60.0,
            _ if !still || ball || self.t < 0.6 => 48.0,
            Act::Shake | Act::Spin | Act::Roll | Act::Scratch | Act::Kick | Act::Box | Act::Startle | Act::Pounce | Act::Dance | Act::Shiver | Act::Pop | Act::Happy | Act::Bongo | Act::Cough => 48.0,
            // Standing fur takes longer to paint.
            Act::Crab | Act::Circle | Act::Catch | Act::Bat => 36.0,
            // It breathes slowly, and the letters over it rise slowly.
            Act::Sleep | Act::Upside => 7.0,
            // Between two chases it only breathes. See `Act::Dream` in `antics`.
            Act::Dream if (0.1..0.33).contains(&(self.t * 0.23).fract()) => 7.0,
            _ if !self.motes.is_empty() || self.says.is_some() || self.glance > 0.25 => 24.0,
            _ if self.temper.pants() => 24.0,
            Act::Loaf | Act::Side | Act::Sprawl | Act::Sphinx | Act::Chin => 9.0,
            Act::Sit | Act::Stand | Act::Peek | Act::Proud | Act::Sulk | Act::Grumpy | Act::Polite => 14.0,
            _ => 24.0,
        }
    }
    pub fn behind(&self) -> bool {
        self.act == Act::Peek
    }
    /// By light: that is much wider than the cat.
    pub fn surrounded(&self) -> bool {
        self.shape.halo > 0.02
    }
    /// How dark its shadow is: less the higher it is above the ground.
    pub fn shadow(&self, w: &World, h: &Habits) -> f32 {
        if self.held() {
            return 0.0;
        }
        if let Some(v) = self.veil {
            // On the bar, and none on what it is behind of.
            let from = self.nook.map_or(v.line, |n| n.from);
            if self.y >= from {
                return 1.0 - ((self.y - from) / (v.line - from).max(1.0)).min(1.0);
            }
            return (1.0 - (from - self.y) / (45.0 * h.s)).max(0.0);
        }
        let g = self.level(w);
        (1.0 - (g[under(&g, self.x)].y - self.y).abs() / (45.0 * h.s)).clamp(0.0, 1.0)
    }
    pub fn held(&self) -> bool {
        matches!(self.body, Body::Held { .. })
    }
    pub fn out(&self, w: &World, h: &Habits) -> bool {
        (self.x - home(w, h)).abs() > 40.0 * h.s
    }
    pub fn awake(&self) -> bool {
        !matches!(self.act, Act::Sleep | Act::Dream | Act::Upside)
    }

    /// So high it jumps, in pixels.
    fn leap(&self, w: &World) -> f32 {
        (if self.diary.kitten() { LEAPS.0 } else { LEAPS.1 }) * w.k
    }
    /// From the floor of the playroom it never gets up there.
    fn beyond(&self, p: &Perch, w: &World) -> bool {
        let floor = w.islands.iter().filter(|i| w.indoors((i.x0 + i.x1) / 2.0)).map(|i| i.top).fold(p.y, f32::max);
        floor - p.y > self.leap(w)
    }
    /// It would like to be up there. From below it can only look.
    fn pines(&mut self, x: f32) {
        self.go(x, (x - self.x).abs() > 260.0, Act::LookUp, 2.6);
        self.plan.extend([Step::Do(Act::Meow, 1.5), Step::Do(Act::Plead, 3.4), Step::Do(Act::Sit, 4.0)]);
        self.left = 0.0;
    }
    /// What it does at its age, and for how long.
    fn fits(&self, a: Act, time: f32) -> (Act, f32) {
        match skits::as_a_kitten(a).filter(|_| self.diary.kitten()) {
            Some(b) => (b, time.min(skits::lasts(b))),
            None => (a, time),
        }
    }
    fn act(&mut self, a: Act, time: f32) {
        let (a, time) = self.fits(a, time);
        let a = if self.tucked() && !matches!(a, Act::Land | Act::Crouch | Act::Startle | Act::Flat | Act::Fall | Act::Jump | Act::Dangle) { Act::Peek } else { a };
        if self.act != a {
            self.act = a;
            self.t = 0.0;
        }
        self.basks = self.basks.filter(|_| a == Act::Purr);
        self.left = time;
    }
    /// Your hand is on it. It stays as it is, lying or sitting or on its paws, and likes it.
    fn basks(&mut self) {
        let was = (self.act, self.t);
        self.act(Act::Purr, 1.4);
        if was.0 != Act::Purr && self.act == Act::Purr {
            self.basks = skits::basks(was.0).map(|a| (a, if a == was.0 { was.1 } else { 0.0 }));
        }
    }
    /// What it lies, sits or stands like.
    fn under(&self) -> Act {
        self.basks.map_or(self.act, |b| b.0)
    }
    /// What that looks like on the legs that it has.
    fn does(&self, a: Act, t: f32) -> Pose {
        if self.hare { crate::hare::pose(a, t, self.stride) } else { pose(a, t, self.stride) }
    }
    /// How far it gets in one stride when it runs for the door.
    fn bound(&self) -> f32 {
        if self.hare { crate::hare::speed(Gait::Run).1 } else { 82.0 }
    }
    /// The pose of what it does now, before it flows into it.
    fn stance(&self) -> Pose {
        let Some((a, since)) = self.basks else { return self.does(self.act, self.t) };
        let p = self.does(a, since + self.t);
        let (sway, still) = ((self.t * 2.4).sin(), matches!(a, Act::Sleep | Act::Dream | Act::Upside));
        let rolled = p.roll.abs() > 0.5;
        // Up against the hand with its head, unless that is asleep or upside down.
        let up = if still || rolled { 0.0 } else { 1.0 };
        Pose {
            eye: 0.0,
            glad: 1.0,
            head_a: p.head_a + sway * if still { 0.035 } else if rolled { 0.07 } else { 0.11 },
            head_y: p.head_y - up * (1.8 + (self.t * 1.7).sin() * 0.7),
            nod: p.nod - 0.16 * up,
            hip_r: p.hip_r + (self.t * 4.4).sin() * 0.22,
            wag: p.wag.max(if still { 0.08 } else { 0.2 }),
            ear_l: p.ear_l + 0.10 + 0.05 * sway,
            ear_r: p.ear_r + 0.10 - 0.05 * sway,
            ..p
        }
    }
    /// Is this point, in units and seen from its paws, on its fur?
    fn below_hand(&self, dx: f32, dy: f32) -> bool {
        // One that lies stretched out is longer than it is high.
        let long = matches!(self.under(), Act::Side | Act::Dream | Act::Belly | Act::Upside | Act::Sprawl | Act::Flop | Act::Chin);
        dx.abs() < if long { 46.0 } else { 34.0 } && (if long { -66.0 } else { -95.0 }..2.0).contains(&dy)
    }
    /// There, and nothing else after that.
    fn go(&mut self, x: f32, run: bool, then: Act, time: f32) {
        self.plan.clear();
        (self.shows, self.upset) = (false, false);
        self.rise = self.low;
        let gait = if run { Gait::Run } else { Gait::Walk };
        self.trip = Some(Trip { x, gait, then, time });
        (self.aloft, self.aim) = (false, None);
    }
    /// One of these scenes, but not one it has just played. It begins as soon as the paws are on the ground.
    fn scene(&mut self, of: &[Skit], zest: f32) {
        let id = |s: &Skit| s.1.as_ptr() as usize;
        let odds: Vec<(Skit, f32)> = of.iter().map(|s| (*s, s.0 * if self.lately.contains(&id(s)) { 0.12 } else { 1.0 } * if wild(s.1) { zest } else { 1.0 } * self.mind.likes(s.1))).collect();
        let s = self.dice.pick(&odds);
        self.lately.push_back(id(&s));
        if self.lately.len() > 7 {
            self.lately.pop_front();
        }
        // The ball on the tree hangs high.
        let stands = std::ptr::eq(of, skits::BOB) || self.dice.roll() < skits::UPRIGHT;
        self.plan = s.1.iter().map(|s| if stands { *s } else { s.on_all_fours() }).collect();
        (self.trip, self.left, self.aim, self.upset) = (None, 0.0, None, false);
    }
    /// Something else comes in between. What it was about has to wait, and once it has nothing else to do it goes on with that.
    fn puts_off(&mut self) {
        match self.urge.take() {
            Some(Urge::Beg(_)) => (self.care.asks, self.care.vain) = (0.0, self.care.vain.saturating_sub(1)),
            Some(Urge::Await) => self.game.hoped = None,
            Some(Urge::Wash) => self.itch = 0.0,
            Some(Urge::Play) => self.alone = 0.0,
            Some(Urge::Seek) => self.shyness = 0.0,
            Some(Urge::Stroll) => self.bored = 0.0,
            None => {}
        }
    }
    /// The answer to something that you did. Nothing comes in between.
    fn react(&mut self, of: &[Skit]) {
        self.puts_off();
        self.shows = false;
        self.scene(of, 1.0);
        self.upset = true;
    }
    /// Where your hand is: to the right (1) or to the left (-1).
    fn hand_side(&self) -> f32 {
        let d = self.pointer.0 - self.x;
        if d.abs() > 6.0 {
            d.signum()
        } else {
            self.faces
        }
    }
    /// On which side the cucumber lies, as long as it is afraid of it.
    fn horror(&self) -> Option<f32> {
        self.ball.filter(|b| b.kind == Toy::Cucumber && !self.done && (b.x - self.x).abs() > 4.0).map(|b| (b.x - self.x).signum())
    }
    /// The next step of the scene. False when it is over.
    fn follow(&mut self, w: &World, g: &[Ground], h: &Habits) -> bool {
        while let Some(s) = self.plan.pop_front() {
            match s {
                Step::Turn => self.faces = -self.faces,
                Step::Face(way) => self.faces = way,
                Step::You => self.faces = self.hand_side(),
                Step::Away => self.faces = -self.hand_side(),
                Step::Eye => self.faces = self.horror().unwrap_or(-self.faces),
                Step::Shun => self.faces = self.horror().map_or(self.faces, |way| -way),
                Step::Up if self.low => {
                    self.rise = true;
                    return true;
                }
                Step::Up => {}
                Step::Down if self.low || !w.deep() || w.room().is_some() => {}
                Step::Down => {
                    self.low = true;
                    if (w.base - self.y).abs() < 3.0 {
                        continue;
                    }
                    let x = (self.x + self.faces * 34.0 * h.s).clamp(w.left + 20.0 * h.s, w.right - 20.0 * h.s);
                    self.act(Act::Crouch, 1.0);
                    self.body = Body::Ready { x, y: w.base, left: 0.3 };
                    return true;
                }
                Step::Do(a, time) => {
                    self.t = 0.0;
                    let time = time * self.dice.between(1.0, 1.2);
                    let (a, time) = self.fits(a, time);
                    self.act(a, time);
                    self.speak(a);
                    // What you asked to see was not its own idea, and neither was this.
                    if !self.shows && !self.upset {
                        self.mind.did(a);
                    }
                    return true;
                }
                Step::Hide(wholly) => {
                    let near = |i: &&Icon| (i.mid() - self.x).abs() < 22.0 * w.k && !i.under(self.pointer);
                    let Some(i) = w.icons.iter().filter(near).min_by(|a, b| (a.mid() - self.x).abs().total_cmp(&(b.mid() - self.x).abs())).filter(|_| h.hides && w.room().is_none()) else { continue };
                    let line = i.top;
                    let time = if wholly { self.dice.between(50.0, 110.0) } else { 45.0 };
                    let looks = self.dice.between(2.0, 4.99) as u32;
                    self.nook = Some(Nook {
                        mid: i.mid(),
                        top: i.top,
                        wholly,
                        up: 1.0 + (line - self.y) / (DEEP * h.s),
                        want: 0.0,
                        left: self.dice.between(1.2, 2.6),
                        looks,
                        time,
                        felt: 0.0,
                        dive: Some(0.0),
                        from: self.y,
                        shy: 0.0,
                    });
                    self.plan.clear();
                    self.urge = None;
                    (self.body, self.low, self.rise, self.veil) = (Body::Behind, true, false, Some(Neck { line, mid: i.mid(), half: (i.x1 - i.x0) / 2.0, pull: 0.0 }));
                    self.act(Act::Crouch, 1.0);
                    return true;
                }
                Step::Leap => {
                    let x = g[under(g, self.x)].seat(self.x + self.faces * 52.0 * h.s, 24.0 * h.s);
                    self.act(Act::Crouch, 1.0);
                    self.body = Body::Ready { x, y: g[under(g, x)].y, left: 0.35 };
                    return true;
                }
                Step::Go(far, gait) => {
                    // Only as far as this ground reaches.
                    let x = g[under(g, self.x)].seat(self.x + self.faces * far * h.s, 24.0 * h.s);
                    if (x - self.x).abs() > 14.0 * h.s {
                        self.trip = Some(Trip { x, gait, then: Act::Stand, time: 0.05 });
                        self.aloft = self.perch.is_some();
                        return true;
                    }
                }
                Step::Mount(spot) => {
                    if self.ascend_to(spot, w, h) {
                        return true;
                    }
                }
                Step::At(of, a, time) => {
                    if self.go_at(of, a, time, w, h) {
                        return true;
                    }
                }
                Step::Fling => {
                    if self.ball.is_none() && self.perch == Some(Spot::Chest) {
                        // What it is tired of it leaves in there.
                        let odds = [(Toy::Yarn, 2.0), (Toy::Mouse, 1.0), (Toy::Fish, 0.8)].map(|(t, much)| (t, much * self.eager(t).clamp(0.02, 1.0)));
                        let toy = self.dice.pick(&odds);
                        let way = if self.dice.roll() < 0.8 { -1.0 } else { 1.0 };
                        let (plan, urge) = (std::mem::take(&mut self.plan), self.urge.take());
                        let speed = way * self.dice.between(120.0, 260.0) * w.k;
                        self.give(toy, (self.x, self.y - 26.0 * w.k), (speed, -330.0 * w.k));
                        (self.plan, self.urge) = (plan, urge);
                        if let Some(b) = &mut self.ball {
                            b.fun = 16.0;
                        }
                    }
                }
            }
        }
        false
    }
    /// Up to that place in the playroom, or one step nearer to it. False when there is nothing to do for that.
    fn ascend_to(&mut self, spot: Spot, w: &World, h: &Habits) -> bool {
        let Some(p) = w.room().filter(|_| self.perch != Some(spot)).and_then(|d| d.perch(spot)).filter(|p| !self.beyond(p, w)) else { return false };
        let below = if matches!(spot, Spot::Rod | Spot::Shelf | Spot::Closet) { w.room().and_then(|d| d.perch(Spot::Sill)) } else { None };
        if let Some(sill) = below.filter(|_| self.perch != Some(Spot::Sill)) {
            // Over the sill, unless it is up on the tree already.
            let near = spot == Spot::Shelf && self.perch.is_none() && self.x > p.x1 && self.y < sill.y + 60.0 * w.k;
            if !near {
                self.plan.push_front(Step::Mount(spot));
                return self.ascend_to(Spot::Sill, w, h);
            }
        }
        let edge = 16.0 * h.s;
        let to = match spot {
            // By the curtains, as near as a large cat can stand to them on the sill.
            Spot::Rod => {
                let to = if self.x < (p.x0 + p.x1) / 2.0 { p.x0 + 22.0 * w.k } else { p.x1 - 22.0 * w.k };
                below.map_or(to, |b| to.clamp(b.x0 + edge, b.x1 - edge))
            }
            _ if spot.deep() => (p.x0 + p.x1) / 2.0,
            Spot::Sill => self.dice.between(p.x0 + edge, p.x1 - edge),
            _ => self.x.clamp(p.x0 + edge, p.x1 - edge),
        };
        // From here it can make it.
        let most = if spot == Spot::Rod {
            3.0
        } else if self.perch.is_some() || self.y < p.y + 90.0 * w.k {
            100.0 * w.k
        } else {
            52.0 * w.k
        };
        let d = to - self.x;
        if d.abs() > most {
            let from = to - d.signum() * if most < 4.0 { 0.0 } else { most * 0.75 };
            let here = self.perched(w);
            let from = here.map_or(from, |p| from.clamp(p.x0 + edge, p.x1 - edge));
            if here.is_some_and(|p| p.spot.deep()) || here.is_some() && (to - from).abs() > most + 4.0 {
                // Not from up here.
                self.plan.push_front(Step::Mount(spot));
                self.hop_down(to, w, h);
                return true;
            }
            if (from - self.x).abs() > 4.0 {
                self.plan.push_front(Step::Mount(spot));
                self.trip = Some(Trip { x: from, gait: if d.abs() > 200.0 * w.k { Gait::Trot } else { Gait::Walk }, then: Act::Stand, time: 0.05 });
                self.aloft = self.perch.is_some();
                return true;
            }
        }
        self.mount = Some(spot);
        if d.abs() > 1.0 {
            self.faces = d.signum();
        }
        if spot == Spot::Rod {
            let slip = if self.daze <= 0.0 && self.dice.roll() < 0.22 { self.y + (p.y - self.y) * 0.6 } else { f32::MIN };
            (self.body, self.t) = (Body::Climb { slip, to: self.x }, 0.0);
            self.act(Act::Climb, 1.0);
        } else {
            self.act(Act::Crouch, 1.0);
            self.body = Body::Ready { x: to, y: p.y, left: 0.45 };
        }
        true
    }
    /// The nearest of these things on the floor.
    fn nearest(&self, of: &[Prop], w: &World) -> Option<Seen> {
        let far = |t: &Seen| (t.at.0 - self.x).abs();
        w.room()?.loose.iter().flatten().filter(|t| of.contains(&t.what)).copied().min_by(|a, b| far(a).total_cmp(&far(b)))
    }
    /// Beside it, looking at it, and then this. False when there is none.
    fn go_at(&mut self, of: &'static [Prop], a: Act, time: f32, w: &World, h: &Habits) -> bool {
        let Some(t) = self.nearest(of, w) else { return false };
        if self.perch.is_some() {
            // Down first, to where that is.
            self.plan.push_front(Step::At(of, a, time));
            self.hop_down(t.at.0, w, h);
            return true;
        }
        let edge = 14.0 * h.s;
        let far = t.half.0 + if a == Act::Rub { 13.0 } else { 27.0 } * h.s;
        let (left, right) = w.room().map_or((w.left, w.right), |d| (d.x0, d.x1));
        // From the side it is on, if there is room for it.
        let side = if self.x < t.at.0 { -1.0 } else { 1.0 };
        let fits = |s: f32| (left + edge..=right - edge).contains(&(t.at.0 + s * far));
        let side = if fits(side) || !fits(-side) { side } else { -side };
        let x = (t.at.0 + side * far).clamp(left + edge, right - edge);
        let gait = if t.what == Prop::Ball || (x - self.x).abs() > 220.0 * w.k { Gait::Run } else { Gait::Walk };
        self.trip = Some(Trip { x, gait, then: a, time });
        (self.aloft, self.aim) = (false, Some(t.at.0));
        true
    }
    /// From where it sits down to the floor, as near to `x` as one leap takes it.
    fn hop_down(&mut self, x: f32, w: &World, h: &Habits) {
        let (left, right) = w.room().map_or((w.left, w.right), |d| (d.x0, d.x1));
        let far = 58.0 * w.k;
        let x = (self.x + (x - self.x).clamp(-far, far)).clamp(left + 16.0 * h.s, right - 16.0 * h.s);
        let g = w.grounds();
        if (x - self.x).abs() > 1.0 {
            self.faces = (x - self.x).signum();
        }
        self.mount = None;
        self.act(Act::Crouch, 1.0);
        self.body = Body::Ready { x, y: g[under(&g, x)].y, left: 0.3 };
    }
    /// Where its paws hit something in the playroom, whatever it means to do there.
    fn pats(&mut self, dt: f32, w: &World, h: &Habits) {
        // How often, when in that time, how strong, and how high up.
        let (every, at, force, up) = match self.act {
            Act::Swipe => (0.385, 0.12, 0.42, 26.0),
            Act::Box => (0.4, 0.1, 0.34, 46.0),
            Act::Nudge => (2.8, 1.9, 0.62, 16.0),
            Act::Tap => (0.8, 0.4, 0.14, 6.0),
            Act::Rub => (1.2, 0.5, 0.3, 24.0),
            Act::Rake | Act::Dig => (0.5, 0.2, 0.2, 10.0),
            Act::Pounce => (9.0, 1.0, 0.8, 10.0),
            Act::Kick => (0.4, 0.2, 0.22, 14.0),
            Act::Spin => (0.5, 0.2, 0.3, 20.0),
            // In a hurry it does not look where it goes.
            Act::Run | Act::Hop => (0.3, 0.1, 0.16, 9.0),
            _ => return,
        };
        if !self.inside(w) || !(0.0..dt).contains(&((self.t - at).rem_euclid(every))) || self.t < at {
            return;
        }
        let way = if self.act == Act::Spin && self.dice.roll() < 0.5 { -self.faces } else { self.faces };
        let far = if self.act == Act::Rub { 14.0 } else { 27.0 };
        self.events.push(Event::Paw(self.x + way * far * h.s, self.y - up * h.s, way, force * self.dice.between(0.85, 1.25)));
    }
    /// A cry, one of these. As long as it lacks something, the picture of that takes turns with it: a bubble has room for only one.
    fn cry(&mut self, of: &[(usize, f32)]) -> usize {
        let cry = self.dice.pick(of);
        match self.plea() {
            // Look what it has for you. No cry could say that.
            Some(words::COIN) => words::COIN,
            Some(sign) => {
                self.cried = !self.cried;
                if self.cried { cry } else { sign }
            }
            None => cry,
        }
    }
    fn speak(&mut self, a: Act) {
        let word = match a {
            Act::Plead | Act::Grumpy if self.plea().is_some() => {
                // This was the picture. Next it cries again.
                self.cried = false;
                (self.plea().unwrap(), -0.1)
            }
            Act::Meow => (self.cry(&words::CALLS), 0.0),
            Act::Grumpy => (words::GRR, -0.4),
            Act::Arch => (words::GRR, -0.2),
            Act::Hiss => (4, 0.0),
            Act::Sneeze => (5, -0.85),
            Act::Chatter => (6, 0.0),
            // It has just shown that it is no longer thirsty. That is not to be covered up.
            Act::Hiccup if self.says.is_some_and(|s| s.0 == words::QUENCHED) => return,
            Act::Hiccup => (7, 0.0),
            // One picture is enough while it asks you for something.
            Act::Tilt if self.plea().is_none() && self.dice.roll() < 0.4 => (self.dice.pick(&[(8, 1.0), (words::MRR, 1.0)]), -0.3),
            Act::Rub if self.plea().is_none() && self.says.is_none() && self.dice.roll() < 0.4 => (words::MRRP, -0.3),
            Act::Startle => (self.dice.pick(&[(9, 1.4), (words::MROW, 1.0)]), 0.0),
            Act::Sulk => (self.dice.pick(&[(10, 1.2), (words::GRR, 1.2), (words::ANGRY, 0.8)]), -0.5),
            Act::Sing => (11, -0.2),
            Act::Plead => (12, -0.4),
            Act::Shiver => (self.dice.pick(&[(13, 1.0), (words::COLD, 1.0)]), 0.0),
            Act::Crab => (4, -0.6),
            Act::Fluff => (self.dice.pick(&[(9, 1.0), (words::GRR, 1.0)]), -0.2),
            Act::Huh => (self.dice.pick(&[(15, 1.0), (words::MRR, 1.0)]), -0.25),
            Act::Happy => (self.dice.pick(&[(16, 1.0), (words::MRRP, 1.0)]), -0.3),
            Act::Oiia => (17, 0.0),
            Act::Yawn => (words::YAWN, -0.5),
            Act::Drool => (words::YUMMY, -0.5),
            Act::Cough => (words::HACK, -0.1),
            Act::Ascend => (words::AAAH, -0.8),
            Act::Load => (words::LOADING, -0.4),
            Act::Tap if self.hare => (words::THUMP, -0.3),
            _ => return,
        };
        self.says = Some(word);
    }

    // What the user does.

    /// A click.
    fn wake(&mut self) {
        // It was on its way to you, and here you are.
        self.urge.take_if(|u| *u == Urge::Seek);
        self.puts_off();
        (self.napping, self.lulled, self.beds, self.hushed, self.shows) = (false, false, false, false, false);
    }
    /// You want to see this one, at once.
    pub fn perform(&mut self, a: Act, w: &World) {
        if self.held() || self.leaving {
            return;
        }
        self.wake();
        self.leaves_bowl();
        (self.trip, self.says) = (None, None);
        (self.left, self.stops, self.petted) = (0.0, 0, 0.0);
        if self.body == Body::Rest {
            // Down in front of the bar it does it there.
            self.rise = false;
        }
        // The playroom has things of its own to push.
        self.asked = a == Act::Nudge && w.room().is_none();
        if self.asked {
            // It needs something to push first. See `decide`.
            self.plan.clear();
            (self.ball, self.guest, self.ware, self.shows) = (None, None, None, false);
            return;
        }
        self.plan = skits::show(a, w.deep() && w.room().is_none()).into();
        self.shows = true;
    }
    /// Home, and to sleep there until somebody wants something from it. It never wakes by itself, and nothing goes on inside it meanwhile:
    /// it gets neither hungry nor lonely while you have other things to do.
    pub fn lull(&mut self) {
        if self.held() || self.leaving {
            return;
        }
        // It was only about to go outside, and now it need not.
        self.stays_in();
        self.puts_off();
        self.plan.clear();
        (self.trip, self.says) = (None, None);
        (self.stops, self.pokes, self.petted) = (0, 0.0, 0.0);
        (self.lulled, self.beds, self.hushed) = (true, true, true);
        // In front of the bar nobody could wake it: first up again.
        self.rise |= self.low;
        // The rest of the toys can lie there.
        self.ball = self.ball.filter(|b| !b.kind.led());
        if let Some(v) = &mut self.guest {
            v.flee(self.x);
        }
    }
    /// Fast asleep, for as long as you like.
    pub fn deep(&self) -> bool {
        self.lulled && !self.awake() && self.body == Body::Rest && !self.errs()
    }
    /// On its paws, or behind an icon, from where it comes when it is called.
    fn settled(&self) -> bool {
        matches!(self.body, Body::Rest | Body::Behind)
    }
    pub fn poke(&mut self) {
        if !self.settled() {
            return;
        }
        self.wake();
        self.leaves_bowl();
        self.pokes += 1.0;
        let twice = self.hand.twice > 0.0;
        self.hand.twice = if twice { 0.0 } else { 0.38 };
        let of = if !self.awake() {
            if self.temper.pants() {
                skits::TOO_TIRED
            } else {
                skits::ROUSED
            }
        } else if let Some(i) = self.ware.as_mut().filter(|i| i.stage == Stage::Stands && !i.off) {
            // Seen in the act. Which glass?
            i.off = true;
            self.mind.scold(Act::Nudge);
            skits::INNOCENT
        } else if self.pokes > 4.5 {
            self.pokes = 2.0;
            self.mind.woe(0.7);
            self.temper.anger(0.3);
            if self.temper.spent() {
                skits::TOO_TIRED
            } else {
                skits::PESTERED
            }
        } else if self.temper.moody() {
            match self.temper.feels() {
                Feels::Spent => skits::TOO_TIRED,
                Feels::Touchy => skits::TOUCHY,
                _ => {
                    self.temper.anger(0.06);
                    skits::SNAPS
                }
            }
        } else if twice {
            skits::TRICKS
        } else {
            // You have noticed it.
            self.care.you = 4.0;
            self.mind.joy(0.25);
            skits::POKED
        };
        let hurt = self.temper.moody();
        self.scene(of, 1.0);
        self.upset = hurt;
    }
    /// It is another cat now, and says hello. One that sleeps goes on sleeping.
    pub fn dress(&mut self) {
        if self.body == Body::Rest && self.awake() && !self.leaving {
            self.shows = false;
            self.puts_off();
            self.leaves_bowl();
            self.scene(skits::POKED, 1.0);
        }
    }
    /// The wheel turns over it: a brush. One notch is 1.
    pub fn brush(&mut self, much: f32, h: &Habits) {
        if self.body != Body::Rest || self.low || self.leaving {
            return;
        }
        self.hand.brush += much.abs().min(2.0);
        if self.awake() && self.trip.is_none() && self.hand.brush > 1.0 {
            self.puts_off();
        }
        if self.motes.len() < 14 {
            let (x, up) = (self.dice.between(-1.0, 1.0), self.dice.between(-50.0, -22.0));
            self.mote(if self.awake() { Bit::Dust } else { Bit::Heart }, (x * 20.0, up), (x * 30.0, -14.0), 6.0, 0.8, h);
        }
        // Asleep it lets you, and sleeps on.
        if !self.awake() || self.trip.is_some() {
            return;
        }
        if self.temper.bristles() {
            return self.refuse();
        }
        self.temper.calm(much.abs().min(2.0) * 0.02);
        if self.hand.brush > 8.0 {
            self.hand.brush = 0.0;
            self.mind.joy(0.8);
            self.noticed();
            self.mind.whims.soothe(0.1);
            self.needs.comb(0.12);
            self.care.you = 5.0;
            for i in 0..5 {
                let a = i as f32 * 1.257;
                self.mote(Bit::Star, (a.sin() * 30.0, -42.0 - a.cos() * 34.0), (a.sin() * 16.0, a.cos() * -16.0), 9.0, 0.9, h);
            }
            self.scene(skits::BRUSHED, 1.0);
        } else if self.act != Act::Purr && self.hand.brush > 1.0 {
            self.plan.clear();
            self.basks();
        } else if self.act == Act::Purr {
            self.left = self.left.max(1.0);
        }
    }
    /// Not now. It strikes at the hand, once, and then it wants to be left alone.
    fn refuse(&mut self) {
        self.petted = 0.0;
        if self.hand.enough <= 0.0 {
            self.hand.enough = 4.0;
            self.react(skits::SNAPS);
        }
    }
    pub fn grab(&mut self) {
        // What it carried it will find again.
        self.drops_errand();
        self.leaves_bowl();
        self.care.asking = None;
        (self.flung, self.upset, self.twist, self.slide) = (None, false, 0.0, 0.0);
        (self.hand.snug, self.hand.thrown, self.hand.grip) = (0.0, 0.0, None);
        self.trip = None;
        self.plan.clear();
        self.wake();
        self.says = None;
        self.shakes = 0.0;
        (self.nook, self.veil) = (None, None);
        self.body = Body::Held { vx: 0.0, vy: 0.0 };
        (self.perch, self.mount) = (None, None);
        self.act(Act::Dangle, 0.0);
        if self.temper.bristles() {
            // Not again!
            self.speak(Act::Hiss);
        }
    }
    /// The hand moves; `x`, `y` is the scruff.
    pub fn carry(&mut self, x: f32, y: f32, dt: f32, w: &World, h: &Habits) {
        let Body::Held { vx, vy } = self.body else { return };
        // The hand may go to another screen. The cat stays on this one.
        let (nx, ny) = (x.clamp(w.left + 12.0 * h.s, w.right - 12.0 * h.s), y.clamp(w.top, w.bottom));
        let dt = dt.max(0.004);
        let (ox, oy) = self.hand.grip.replace((nx, ny)).unwrap_or((nx, ny));
        let (mx, my) = ((nx - ox) / dt, (ny - oy) / dt);
        let soft = 1.0 - (-dt * 18.0).exp();
        let (vx, vy) = (vx + (mx - vx) * soft, vy + (my - vy) * soft);
        self.body = Body::Held { vx, vy };
        (self.x, self.y) = self.hangs((nx, ny), h);
        self.swing -= (mx * 0.00016).clamp(-0.25, 0.25) / h.s;
        let way = if vx.abs() > 420.0 * h.s { vx.signum() } else { 0.0 };
        if way != 0.0 && way != self.last_way {
            self.last_way = way;
            self.shakes += 1.0;
            self.temper.anger(0.03);
            self.temper.tire(0.012);
        }
    }
    /// Where its paws would be, with the skin of its neck in this place. It swings around that.
    fn hangs(&self, hand: (f32, f32), h: &Habits) -> (f32, f32) {
        let (s, c) = self.rot.sin_cos();
        // The skin is as long on a kitten, and all below it is not.
        let (mid, up) = (30.0 * self.shape.small(), 12.0 + 20.0 * self.shape.small());
        (hand.0 - self.faces * (6.0 * c + up * s) * h.s, hand.1 + (mid + up * c - 6.0 * s) * h.s)
    }
    pub fn let_go(&mut self, w: &World, h: &Habits) {
        let Body::Held { vx, vy } = self.body else { return };
        self.low = false;
        self.x = self.x.clamp(w.left + 12.0 * h.s, w.right - 12.0 * h.s);
        if (w.base..w.base + 140.0 * w.k).contains(&self.y) {
            // The hand is lower than its paws can be: it stands at the end of the screen.
            self.y = w.base;
        }
        // Onto whatever is right below its paws.
        let under_it = |p: &Perch| (p.x0..p.x1).contains(&self.x) && self.y < p.y + 12.0 * w.k;
        self.perch = w.room().and_then(|d| d.perches.iter().flatten().copied().filter(under_it).min_by(|a, b| a.y.total_cmp(&b.y))).map(|p| p.spot);
        let g = self.level(w);
        let top = g[under(&g, self.x)].y;
        let most = 1500.0 * h.s.max(0.6);
        self.body = Body::Air { vx: vx.clamp(-most, most) * 0.7, vy: vy.clamp(-most, most) * 0.7 };
        let high = vy < -760.0 * h.s.max(0.6) && !self.dizzy();
        let force = (vx.hypot(vy) / most).min(1.0);
        self.flung = Some(Fling { force, up: high && vx.abs() < 0.6 * vy.abs(), snug: self.hand.snug > SNUG, dizzy: self.dizzy(), bumps: 0, slammed: vy > 0.9 * most && vy > 1.5 * vx.abs() });
        // It leaves your hand any way up, and turns round in the air.
        self.twist = if force > 0.35 && !high { 1.0 } else { 0.0 };
        self.near = 0.0;
        if self.dizzy() {
            self.mind.woe(0.8);
            self.hurt(0.2);
        } else if self.hand.snug > SNUG {
            self.mind.joy(0.7);
        }
        self.hand.thrown = if high { TAU } else { 0.0 };
        self.scene(
            if high {
                skits::ACROBAT
            } else if self.hand.snug > SNUG {
                skits::CUDDLED
            } else {
                skits::DROPPED
            },
            1.0,
        );
        self.act(Act::Fall, 0.0);
        // Only just below an edge, or where there is nothing in front to stand on: a hop, and it is up.
        if self.y > top + 1.0 && (self.y - top < 14.0 * w.k || w.indoors(self.x) || w.base - top < 3.0) {
            self.hand.thrown = 0.0;
            self.flung = self.flung.filter(|f| f.dizzy);
            self.twist = 0.0;
            self.launch(self.x, top, w);
        }
    }
    /// It has come down after you let go of it. What it does now depends on how that was, and on what was before.
    /// How many seconds it lies there first.
    fn brought_down(&mut self, f: Fling, hard: f32, w: &World) -> f32 {
        let blow = f.blow(hard);
        let fun = f.up && f.bumps == 0 && !self.temper.moody() && !self.temper.pants();
        self.temper.thrown(blow, fun);
        let stun = if f.stuns() { 1.4 + 1.6 * blow } else { 0.0 };
        if fun {
            // Once round in the air: that was fun. Once.
            return 0.0;
        }
        let rough = blow >= ROUGH || stun > 0.0;
        let of = match self.temper.feels() {
            Feels::Spent => skits::WORN,
            Feels::Furious if rough => skits::FURIOUS,
            Feels::Cross if rough => skits::OFFENDED,
            _ if rough => skits::SHAKEN,
            // Put down gently, but that does not make up for everything.
            Feels::Cross | Feels::Furious => skits::SULKING,
            Feels::Touchy if !f.snug => skits::TOUCHY,
            _ => return stun,
        };
        self.react(of);
        if rough {
            self.hurt(0.25 + 0.25 * blow);
        }
        if stun > 0.0 {
            for i in 0..5 {
                let a = i as f32 * 1.257;
                self.motes.push(Mote {
                    kind: Bit::Star,
                    x: self.x + a.sin() * 26.0 * w.k,
                    y: self.y - (24.0 + a.cos() * 18.0) * w.k,
                    vx: a.sin() * 46.0 * w.k,
                    vy: a.cos() * -40.0 * w.k,
                    size: 9.0,
                    age: 0.0,
                    life: 0.6,
                });
            }
        }
        stun
    }
    /// What one can sit on there: right on it, or as high above it as a cat is.
    fn up_there(x: f32, y: f32, w: &World) -> Option<Perch> {
        let slack = 5.0 * w.k;
        let over = |p: &Perch| (p.x0 - slack..p.x1 + slack).contains(&x) && (p.y - 60.0 * w.k..p.y + 8.0 * w.k).contains(&y) && !p.spot.deep();
        w.room()?.perches.iter().flatten().copied().filter(over).min_by(|a, b| (a.y - y).abs().total_cmp(&(b.y - y).abs()))
    }
    /// Somebody clicked there: on the floor, on a place higher up, or on something to play with.
    pub fn come(&mut self, x: f32, y: f32, w: &World, h: &Habits) {
        if !self.settled() {
            return;
        }
        self.wake();
        self.stops = 0;
        let Some(d) = w.room() else { return self.go(x, (x - self.x).abs() > 260.0, Act::Sit, 6.0) };
        let slack = 5.0 * w.k;
        let on = |t: &&Seen| (t.at.0 - x).abs() < t.half.0 + slack && (t.at.1 - y).abs() < t.half.1 + slack;
        self.go(x, (x - self.x).abs() > 260.0, Act::Sit, 6.0);
        if let Some(t) = d.loose.iter().flatten().filter(on).min_by(|a, b| (a.at.0 - x).abs().total_cmp(&(b.at.0 - x).abs())) {
            let what: &'static [Prop] = std::slice::from_ref(&Prop::ALL[t.what as usize]);
            match d.bob.filter(|_| t.what == Prop::Bob) {
                Some(bob) => {
                    self.go(bob - 30.0 * h.s, true, Act::Crouch, 0.4);
                    self.plan.extend([Step::Face(1.0), Step::Do(Act::Box, 2.6)]);
                }
                None => {
                    self.trip = None;
                    self.plan.extend([Step::At(what, Act::Swipe, 0.9), Step::Do(Act::Tilt, 1.6), Step::Do(Act::Sit, 4.0)]);
                }
            }
            self.left = 0.0;
            return;
        }
        if let Some(p) = d.perch(Spot::Carton).filter(|p| (p.x0..p.x1).contains(&x) && (p.y - 8.0 * w.k..p.y + 34.0 * w.k).contains(&y)) {
            // If it fits, it sits.
            self.plan.extend([Step::Mount(p.spot), Step::Do(Act::Peek, 12.0)]);
            (self.trip, self.left) = (None, 0.0);
            return;
        }
        if let Some(p) = Cat::up_there(x, y, w) {
            if self.beyond(&p, w) {
                return self.pines(x);
            }
            self.plan.extend([Step::Mount(p.spot), Step::Do(Act::Sit, 8.0)]);
            (self.trip, self.left) = (None, 0.0);
        }
    }
    /// The playroom is there: in it goes.
    pub fn move_in(&mut self, w: &World) {
        let Some(d) = w.den else { return };
        (self.guest, self.ware, self.bye) = (None, None, None);
        self.wake();
        self.says = None;
        self.bored = 9.0;
        self.stops = 0;
        if self.settled() {
            // Not to the cushion yet: to the middle, to have a look round.
            self.go(d.x0 + (d.x1 - d.x0) * 0.46, true, Act::Wave, 2.2);
            self.plan.extend([Step::Do(Act::Listen, 3.4), Step::Do(Act::Sniff, 2.0)]);
        }
    }
    /// The playroom goes away: out, and back to the corner.
    pub fn move_out(&mut self, w: &World, h: &Habits) {
        self.wake();
        (self.ball, self.stops, self.bored) = (None, 0, 25.0);
        (self.guest, self.ware, self.bye) = (None, None, None);
        self.plan.clear();
        (self.perch, self.mount) = (None, None);
        self.daze = 0.0;
        if self.held() {
            return;
        }
        self.go(home(w, h), true, Act::Sit, 8.0);
        let g = w.grounds();
        if self.body == Body::Rest && !self.low && g[under(&g, self.x)].y - self.y > 14.0 {
            // The floor goes away under it: out, towards its corner.
            let way = (home(w, h) - self.x).signum();
            let x = (self.x + way * 70.0 * h.s).clamp(w.left + 12.0 * h.s, w.right - 12.0 * h.s);
            self.faces = way;
            self.launch(x, g[under(&g, x)].y, w);
        }
    }
    /// Into view, from below its corner.
    pub fn enter(&mut self, w: &World, h: &Habits) {
        let g = w.grounds();
        // Home may be far from the side. Then it runs there, and says hello after that.
        let near = side(w, h, 56.0 * h.s);
        let far = (home(w, h) - near).abs() > 90.0 * w.k;
        let x = if far { near } else { home(w, h) };
        match far {
            true => self.go(home(w, h), true, Act::Wave, 2.0),
            false => self.scene(skits::HELLO, 1.0),
        }
        (self.x, self.y) = (if h.home_right { w.right - 6.0 } else { w.left + 6.0 }, w.base);
        self.launch(x, g[under(&g, x)].y, w);
    }
    /// It was about to leave, and is wanted after all.
    pub fn stay(&mut self) {
        self.leaving = false;
    }
    /// The program ends: off the screen.
    pub fn leave(&mut self, w: &World, h: &Habits) {
        self.move_out(w, h);
        self.leaving = true;
    }
    pub fn dizzy(&self) -> bool {
        self.shakes > 7.0
    }
    /// Something happens there because you have clicked it. The cat comes to see it, and what it does then is `what`.
    ///
    /// It looks from up there if that is where you clicked, and otherwise from the floor.
    pub fn marvel(&mut self, x: f32, y: f32, what: Act, w: &World, h: &Habits) {
        if !self.settled() {
            return;
        }
        let long = if matches!(what, Act::Vibe | Act::Dance) { 9.0 } else { 2.6 };
        let k = w.k;
        // Into a box it goes in any case, and onto what is soft.
        let nest = w.room().and_then(|d| [Spot::Carton, Spot::Pouf].into_iter().find_map(|s| d.perch(s)));
        if nest.is_some_and(|p| (p.x0 - 8.0 * k..p.x1 + 8.0 * k).contains(&x) && (p.y - 60.0 * k..p.y + 34.0 * k).contains(&y)) {
            let p = nest.map_or(y, |p| p.y);
            return self.come(x, p, w, h);
        }
        self.wake();
        self.stops = 0;
        let far = (x - self.x).abs() > 260.0;
        if let Some(p) = Cat::up_there(x, y, w) {
            if self.beyond(&p, w) {
                return self.pines(x);
            }
            self.go(x, far, Act::Sit, 0.0);
            self.plan.extend([Step::Mount(p.spot), Step::Do(what, long), Step::Do(Act::Sit, 5.0)]);
            (self.trip, self.left) = (None, 0.0);
            return;
        }
        self.go(x, far, what, long);
        self.plan.extend([Step::Do(Act::Sit, 4.0)]);
        self.left = 0.0;
    }
    pub fn come_home(&mut self, w: &World, h: &Habits) {
        if self.settled() {
            self.stops = 0;
            self.wake();
            self.done = true;
            if let Some(b) = &mut self.ball {
                b.fun = 0.0;
            }
            self.go(home(w, h), true, Act::Sit, 6.0);
        }
    }
    pub fn nap(&mut self, w: &World, h: &Habits) {
        if self.settled() {
            self.wake();
            // Whatever it was out for can wait until it has slept.
            self.stays_in();
            self.stops = 0;
            self.done = true;
            if let Some(b) = &mut self.ball {
                b.fun = 0.0;
            }
            self.go(home(w, h), false, Act::Sleep, 600.0);
        }
    }
    /// For a walk in front of the bar.
    pub fn stroll_below(&mut self, w: &World) {
        if self.body == Body::Rest && !self.low && w.room().is_none() {
            self.wake();
            self.trip = None;
            self.scene(skits::BELOW, 1.0);
        }
    }
    pub fn go_out(&mut self) {
        self.plan.clear();
        self.wake();
        self.bored = 0.0;
        self.left = 0.0;
    }
    /// Somebody drops by, now.
    pub fn invite(&mut self, w: &World, h: &Habits, night: bool) {
        let fly = if night { Kind::Firefly } else { Kind::Butterfly };
        // Behind an icon it comes out for them.
        self.rise |= self.body == Body::Behind;
        self.puts_off();
        let bird = if w.room().is_some() || night { 0.0 } else { 1.4 };
        // Sooner somebody who has not been here for a while.
        let odds = [(Some(Kind::Mouse), 2.6), (Some(fly), 1.6), (Some(Kind::Bird), bird), (Some(Kind::Ladybug), 1.0), (Some(Kind::Bubbles), 1.0), (None, 1.2)];
        let kind = self.dice.pick(&odds.map(|(k, much)| (k, much * k.map_or(1.0, |k| 0.3 + 0.7 * self.mind.whims.curious(k)))));
        self.wake();
        match kind {
            Some(k) => self.meet(k, w, h),
            None => {
                // No animal: something rolls in, or falls from the sky.
                let fish = self.dice.roll() < 0.4;
                let (left, right) = w.room().map_or((w.left, w.right), |d| (d.x0, d.x1));
                let side = if self.x - left > right - self.x { -1.0 } else { 1.0 };
                let x = (self.x + side * if fish { 90.0 } else { 420.0 } * h.s).clamp(left + 20.0 * h.s, right - 20.0 * h.s);
                match fish {
                    true => self.give(Toy::Fish, (x, self.y - 260.0 * h.s), (0.0, 0.0)),
                    false => self.give(Toy::Yarn, (x, self.y - 60.0 * h.s), (-side * 420.0 * h.s, -120.0 * h.s)),
                }
                // Only for a short game.
                if let Some(b) = &mut self.ball {
                    b.fun = 22.0;
                }
            }
        }
    }
    pub fn meet(&mut self, kind: Kind, w: &World, h: &Habits) {
        let n = self.mind.nature;
        let zest = match h.mood {
            Mood::Calm => 0.6,
            Mood::Normal => 1.0,
            Mood::Lively => 1.4,
        };
        // Who comes all the time is hardly worth a hunt, and nothing to be afraid of.
        let new = self.mind.whims.curious(kind);
        // Never twice in a row the same with the same one.
        let last = self.before[kind as usize];
        let odds = kind.manners().map(|m| {
            let much = match m {
                Manner::Hunts => self.mind.keen() * zest * (0.3 + 0.7 * new),
                Manner::Wary => (1.0 - n.nosy * 0.4) * (0.3 + 0.7 * new),
                Manner::Fond => (1.0 + n.fond * 0.4) * (2.0 - new),
                Manner::Plays => 1.0 + n.playful * 0.4,
            };
            (m, if last == Some(m) { 0.0 } else { much })
        });
        let manner = self.dice.pick(&odds);
        self.meet_as(kind, manner, w, h);
    }
    pub fn meet_as(&mut self, kind: Kind, manner: Manner, w: &World, h: &Habits) {
        (self.manner, self.before[kind as usize]) = (manner, Some(manner));
        self.mind.whims.met(kind);
        (self.along, self.fled, self.bye) = (0.0, 0, None);
        self.ware = None;
        self.guest = Some(Guest::new(kind, self.x, w, h.s, &mut self.dice));
        self.seen = 0.0;
        self.stops = 0;
        self.rise = self.low;
    }
    /// The one that is here, and when the next one comes.
    fn host(&mut self, dt: f32, w: &World, h: &Habits, s: &Sense) {
        let Some(v) = &mut self.guest else {
            self.visit -= dt;
            let ready = self.body == Body::Rest && !self.low && self.ball.is_none() && self.awake() && !self.napping && !self.leaving && self.act != Act::Purr;
            if self.visit <= 0.0 && ready && self.ware.is_none() && h.guests && s.idle < 60.0 {
                self.visit = self.dice.between(150.0, 400.0)
                    * match h.mood {
                        Mood::Calm => 1.6,
                        Mood::Normal => 1.0,
                        Mood::Lively => 0.6,
                    };
                self.invite(w, h, s.night);
            }
            return;
        };
        let after = self.seen > 0.7 && self.trip.is_some() && self.manner == Manner::Hunts;
        v.step(dt, &w.grounds(), (self.x, self.y), after, h.s, &mut self.dice);
        if v.held > 0.0 && v.kind != Kind::Mouse {
            // On the tip of its nose. It does not get there all at once.
            let p = &self.shape;
            // The ladybug climbs on, over the nose and up between the ears.
            let (ahead, up, quick) = if v.kind == Kind::Ladybug { (1.0, -14.0, 2.2) } else { (11.0, 1.0, 16.0) };
            let k = 1.0 - (-dt * quick).exp();
            v.x += (self.x + (p.head_x + ahead) * self.face * h.s - v.x) * k;
            v.y += (self.y + (p.head_y + up) * h.s - v.y) * k;
        }
        let paws = (self.x + self.faces * 18.0 * h.s, self.y - 62.0 * h.s);
        let hits = matches!(self.body, Body::Air { .. }) || matches!(self.act, Act::Box | Act::Swipe | Act::Cheer);
        let burst = if hits { v.burst(paws.0, paws.1, h.s) } else { None };
        // The hand can burst them, too.
        let burst = burst.or_else(|| v.burst(s.pointer.0, s.pointer.1, h.s * 0.6));
        if self.low && !self.rise && !v.off {
            v.flee(self.x);
        }
        if v.gone {
            self.guest = None;
        }
        if let Some(at) = burst {
            self.spray(at, h);
        }
    }
    /// A bubble was there.
    fn spray(&mut self, (x, y): (f32, f32), h: &Habits) {
        for i in 0..5 {
            let a = i as f32 * 1.257;
            self.mote(Bit::Drop, ((x - self.x) / h.s, (y - self.y) / h.s), (a.sin() * 34.0, a.cos() * -34.0), 4.5, 0.4, h);
        }
    }
    /// What it does about somebody who is here. False while it does not care.
    fn greet(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits) -> bool {
        if !self.awake() || self.act == Act::Purr {
            return false;
        }
        let Some(v) = self.guest.as_ref().filter(|v| !v.off) else {
            // It has gone, or is about to.
            if self.trip.is_none() {
                if let Some(of) = self.bye.take() {
                    self.scene(of, 1.0);
                }
            }
            return false;
        };
        let ((x, y), kind, held, sat, dodged, age) = (v.target(self.x), v.kind, v.held, v.sat, v.dodged, v.age);
        let d = x - self.x;
        let near = d.abs() / h.s;
        if self.seen == 0.0 {
            // Has it noticed?
            if near > 430.0 {
                return false;
            }
            self.puts_off();
            self.trip = None;
            self.plan.clear();
            self.act(if kind == Kind::Mouse && self.manner != Manner::Fond { Act::Crouch } else { Act::LookUp }, 0.7);
            self.says = Some((9, 0.0));
        }
        self.seen += dt;
        // In the middle of a turn it goes on turning the same way.
        if self.trip.is_none() && d.abs() > 5.0 && !matches!(self.act, Act::Spin | Act::Circle | Act::Flat | Act::Flip) {
            self.faces = d.signum();
        }
        if self.seen < 0.7 {
            return true;
        }
        if self.manner != Manner::Hunts {
            self.receive(dt, w, g, h);
            return true;
        }
        match kind {
            Kind::Mouse => {
                if held > 0.0 {
                    self.act(Act::Pounce, 0.5);
                    self.t = self.t.max(1.05);
                    return true;
                }
                let same = under(g, x) == under(g, self.x) && (y - self.y).abs() < 30.0 * h.s;
                if near < 40.0 && same {
                    self.trip = None;
                    if self.act != Act::Swipe {
                        self.act(Act::Swipe, 0.5);
                    } else if self.t > 0.13 {
                        let got = dodged > 0 && self.dice.roll() < 0.4;
                        if let Some(v) = &mut self.guest {
                            if got {
                                (v.held, v.x, v.y) = (1.7, self.x + self.faces * 32.0 * h.s, self.y);
                            } else if dodged > 3 {
                                v.flee(self.x);
                            } else {
                                v.dodge(h.s);
                            }
                        }
                        if got {
                            self.scene(skits::LETGO, 1.0);
                        } else if dodged > 3 {
                            self.scene(skits::ESCAPED, 1.0);
                        } else {
                            self.act(Act::Crouch, 0.25);
                        }
                    }
                } else if self.act != Act::Crouch || self.t > 0.22 {
                    self.go(x - d.signum() * 22.0 * h.s, true, Act::Crouch, 0.2);
                }
                true
            }
            Kind::Butterfly | Kind::Firefly if held > 0.0 => {
                // Not a whisker moves.
                self.trip = None;
                self.act(Act::Sit, 0.5);
                if held < 0.1 {
                    if let Some(v) = &mut self.guest {
                        v.flee(self.x);
                    }
                    self.scene(skits::TICKLED, 1.0);
                }
                true
            }
            Kind::Butterfly | Kind::Firefly | Kind::Bubbles => {
                if kind != Kind::Bubbles && !sat && age > 7.0 && self.trip.is_none() && near < 60.0 && self.dice.roll() < dt * 0.35 {
                    if let Some(v) = &mut self.guest {
                        (v.held, v.sat) = (3.2, true);
                    }
                    return true;
                }
                let b = Ball { kind: Toy::Feather, x, y, vx: 0.0, vy: 0.0, roll: 0.0, held: false, fun: 40.0, age: 0.0, way: 1.0, rest: 0.0, still: 0.0, idle: 0.0, scares: 0, works: Works::new(1.0) };
                self.stalk(w, h, b)
            }
            Kind::Bird => {
                if near < 74.0 {
                    if let Some(v) = &mut self.guest {
                        v.flee(self.x);
                    }
                    self.scene(skits::FLEWOFF, 1.0);
                    self.plan.push_front(Step::Do(Act::Pounce, 1.4));
                } else if self.trip.is_none() && (self.act != Act::Crouch || self.t > 0.9) {
                    self.go(x - d.signum() * 60.0 * h.s, false, Act::Crouch, 0.8);
                    if let Some(t) = &mut self.trip {
                        t.gait = Gait::Sneak;
                    }
                }
                true
            }
            Kind::Ladybug => {
                if near > 40.0 {
                    if self.trip.is_none() {
                        self.go(x - d.signum() * 27.0 * h.s, false, Act::Sniff, 0.4);
                        self.aim = Some(x);
                    }
                } else if self.trip.is_none() {
                    // Nose to nose, until one of them has enough.
                    let long = age > 12.0;
                    self.act(if long { Act::Swipe } else { Act::Sniff }, 0.5);
                    if long && self.t > 0.2 {
                        if let Some(v) = &mut self.guest {
                            v.flee(self.x);
                        }
                        self.scene(skits::FLEWOFF, 1.0);
                    }
                }
                true
            }
        }
    }
    /// Somebody is here, and it has something else in mind than to catch them. See `Kind::manners`.
    fn receive(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits) {
        let Some(v) = &mut self.guest else { return };
        let ((x, y), kind, held) = (v.target(self.x), v.kind, v.held);
        let d = x - self.x;
        let near = d.abs() / h.s;
        // Down from the shelf it goes to them, too.
        let level = self.perch.is_some() || under(g, x) == under(g, self.x) && (y - self.y).abs() < 30.0 * h.s;
        self.bye = Some(match (kind, self.manner) {
            (Kind::Bird, Manner::Wary) => skits::FLEWOFF,
            (_, Manner::Wary) => skits::RELIEVED,
            (Kind::Butterfly, Manner::Plays) => skits::GIDDY_YET,
            (_, Manner::Plays) => skits::APPLAUSE,
            (Kind::Firefly, _) => skits::DROWSY,
            (Kind::Bubbles, _) => skits::SOAKED,
            _ => skits::FAREWELL,
        });
        match (kind, self.manner) {
            (Kind::Bird, m) => {
                // The bird is no fool.
                if near < 70.0 {
                    v.way = d.signum();
                } else if near > 130.0 {
                    v.way = -d.signum();
                }
                self.amuse(if m == Manner::Wary { skits::EXCITED } else { skits::DUET }, w, g, h);
            }
            (Kind::Butterfly | Kind::Firefly, Manner::Plays) => self.amuse(if kind == Kind::Butterfly { skits::WHIRLED } else { skits::JIG }, w, g, h),
            (Kind::Butterfly | Kind::Firefly, _) => {
                if held > 0.0 {
                    // Its eyes close, that is how lovely this is.
                    return self.act(if kind == Kind::Butterfly { Act::Blink } else { Act::Chin }, 0.3);
                }
                if v.sat {
                    return v.flee(self.x);
                }
                if v.age > 6.0 && near < 60.0 && self.trip.is_none() && self.dice.roll() < dt * 0.6 {
                    (v.held, v.sat) = (5.0, true);
                }
                self.amuse(if kind == Kind::Butterfly { skits::SPELLBOUND } else { skits::DREAMY }, w, g, h);
            }
            (Kind::Bubbles, Manner::Wary) => {
                self.along += dt;
                if self.along > 2.2 && near < 260.0 {
                    // One bursts, all by itself.
                    self.along = 0.0;
                    if let Some(at) = v.burst(x, y, h.s * 0.1) {
                        self.spray(at, h);
                    }
                    self.scene(skits::BANG, 1.0);
                }
                self.amuse(skits::UNEASY, w, g, h);
            }
            (Kind::Bubbles, _) => {
                if !self.plan.is_empty() || (self.left > 0.0 && self.act != Act::LookUp) {
                    return self.amuse(skits::SOAPY, w, g, h);
                }
                if self.trip.is_some() {
                    return;
                }
                if near > 60.0 {
                    return self.go(x - d.signum() * 20.0 * h.s, false, Act::LookUp, 0.4);
                }
                let form = self.shape.fitted();
                let nose = (self.x + (form.head_x + NOSE) * self.face * h.s, self.y + (form.head_y + 8.0) * h.s);
                v.sink(self.x, nose, 46.0 * h.s * dt);
                match v.burst(nose.0, nose.1, h.s * 0.5) {
                    Some(at) => {
                        self.spray(at, h);
                        self.scene(skits::SOAPY, 1.0);
                    }
                    None => self.act(Act::LookUp, 0.3),
                }
            }
            (Kind::Mouse | Kind::Ladybug, Manner::Wary) => {
                // The small one is not afraid at all.
                let (close, far) = if kind == Kind::Mouse { (78.0, 140.0) } else { (48.0, 66.0) };
                if near > if kind == Kind::Mouse { 54.0 } else { 40.0 } {
                    v.way = -d.signum();
                } else {
                    v.rest = v.rest.max(0.3);
                }
                if self.trip.is_some() {
                    return;
                }
                if near > close {
                    return self.amuse(skits::DAUNTED, w, g, h);
                }
                let (left, right) = w.room().map_or((w.left, w.right), |d| (d.x0, d.x1));
                let to = (self.x - d.signum() * far * h.s).clamp(left + 24.0 * h.s, right - 24.0 * h.s);
                if self.fled < 3 && (to - self.x).abs() > far * 0.5 * h.s {
                    if self.act != Act::Startle {
                        self.act(Act::Startle, 0.5);
                    } else if self.t > 0.35 {
                        self.fled += 1;
                        self.go(to, true, Act::Arch, 1.2);
                    }
                    return;
                }
                // No further. All it can do is look large.
                self.along += dt;
                if self.along > 2.6 {
                    return v.flee(self.x);
                }
                self.act(if self.along < 1.2 { Act::Arch } else { Act::Hiss }, 0.3);
            }
            (Kind::Mouse, _) => {
                if near < 170.0 && level {
                    // It waits, and looks up at the cat.
                    v.rest = v.rest.max(0.3);
                    v.way = -d.signum();
                }
                if self.trip.is_some() {
                    return;
                }
                if near > 170.0 || !level {
                    return self.amuse(skits::EXPECTS, w, g, h);
                }
                if near > 64.0 || self.perch.is_some() {
                    self.go(x - d.signum() * 55.0 * h.s, false, Act::Sniff, 1.0);
                    self.aim = Some(x);
                    return;
                }
                self.along += dt;
                if self.along > 7.0 {
                    return v.flee(self.x);
                }
                self.amuse(skits::MATES, w, g, h);
            }
            (Kind::Ladybug, _) => {
                if held > 0.0 {
                    // Not a whisker moves.
                    return self.act(Act::Sit, 0.3);
                }
                if near < 100.0 && self.act != Act::Chin {
                    // It waits for the cat to lie down.
                    v.rest = v.rest.max(0.2);
                }
                if self.trip.is_some() {
                    return;
                }
                if !level || self.perch.is_some() || !(20.0..56.0).contains(&near) {
                    return self.go(x - d.signum() * 42.0 * h.s, false, Act::Chin, 0.4);
                }
                // The chin is on the ground, and up it climbs.
                let nose = self.x + (self.shape.fitted().head_x + NOSE) * self.face * h.s;
                if self.act == Act::Chin && self.t > 0.8 {
                    (v.way, v.rest) = ((nose - v.x).signum(), v.rest.min(0.0));
                    if (nose - v.x).abs() < 5.0 * h.s {
                        (v.held, v.sat) = (5.0, true);
                    }
                }
                self.act(Act::Chin, 0.3);
            }
        }
    }
    /// One of these little scenes after another, right where it is.
    fn amuse(&mut self, of: &[Skit], w: &World, g: &[Ground], h: &Habits) {
        if self.trip.is_none() && self.left <= 0.0 {
            if self.plan.is_empty() {
                self.scene(of, 1.0);
            }
            self.follow(w, g, h);
        }
    }
    /// There is something that it means to push over.
    fn busy(&self) -> bool {
        self.ware.as_ref().is_some_and(Item::whole)
    }
    /// Somebody has put something down close to it, on the same ground and with room on both sides. False if there is none.
    fn set_up(&mut self, w: &World, g: &[Ground], h: &Habits) -> bool {
        let (left, right) = (w.left, w.right);
        let inward = ((left + right) / 2.0 - self.x).signum();
        for (far, way) in [70.0, 100.0, 140.0, 190.0, 250.0].into_iter().flat_map(|f| [(f, inward), (f, -inward)]) {
            let x = self.x + way * far * h.s;
            let (back, on) = (x - way * 60.0 * h.s, x + way * 56.0 * h.s);
            let i = under(g, x);
            let fits = |x: f32| x > left + 12.0 * h.s && x < right - 12.0 * h.s && under(g, x) == i;
            if fits(back) && fits(on) && (g[i].y - self.y).abs() < 60.0 * w.k {
                let kind = Ware::ALL[(self.dice.roll() * 2.0) as usize % 2];
                self.ware = Some(Item::new(kind, x, g[i].y, way));
                (self.shoves, self.swipes) = (2 + (self.dice.roll() < 0.4) as u32, self.dice.roll() < 0.35);
                self.plan.clear();
                self.faces = way;
                self.act(Act::Tilt, 0.9);
                return true;
            }
        }
        false
    }
    /// What happens to it, whatever the cat does.
    fn keep(&mut self, dt: f32, w: &World, h: &Habits) {
        self.mischief -= dt;
        let Some(i) = &mut self.ware else { return };
        let g = w.grounds();
        if i.stage == Stage::Stands {
            let y = g[under(&g, i.x)].y;
            // The bar has changed below it, or the cat has better things to do.
            i.off |= (y - i.y).abs() > 40.0 * w.k || i.age > 45.0 || self.ball.is_some() || self.leaving || self.lulled;
            i.y = if i.off { i.y } else { y };
        }
        let broke = i.step(dt, h.s, &mut self.dice);
        let (x, y) = (i.x, i.y);
        if i.gone() || x < w.left - 40.0 || x > w.right + 40.0 {
            self.ware = None;
        }
        if broke && !w.indoors(x) {
            self.events.push(Event::Touch(x, y, 0.5));
        }
        if broke && self.body == Body::Rest && self.awake() && !self.shows {
            self.trip = None;
            self.puts_off();
            self.scene(skits::SMASHED, 1.0);
        }
    }
    /// It stands there. It could lie there. False when there is nothing to do about it.
    fn prank(&mut self, w: &World, g: &[Ground], h: &Habits) -> bool {
        let Some(i) = self.ware.as_mut().filter(|i| i.whole()) else { return false };
        if self.low || !matches!(self.act, Act::Purr) && !self.plan.is_empty() {
            return false;
        }
        if self.act == Act::Purr || matches!(self.act, Act::Sleep | Act::Dream | Act::Upside) {
            return false;
        }
        if i.stage == Stage::Falls || self.trip.is_some() {
            return true;
        }
        self.faces = i.way;
        let spot = i.x - i.way * (31.0 + i.kind.size().0) * h.s;
        let last = self.shoves <= 1;
        let mut over = None;
        match self.act {
            Act::Nudge if self.left > 0.0 => {
                // As far as the paw reaches: see its pose.
                i.shove(self.x + i.way * (self.shape.fitted().fn_x + 4.0) * h.s, h.s);
                if last && self.t > 1.6 {
                    over = Some(1.0);
                }
            }
            Act::Swipe if self.left > 0.0 => over = (self.t > 0.12).then_some(1.9),
            // It has a look first.
            Act::Tilt | Act::Sniff if self.left > 0.0 => {}
            _ => {
                if self.act == Act::Nudge {
                    self.shoves = self.shoves.saturating_sub(1).max(1);
                }
                if (spot - self.x).abs() > 4.0 * h.s + 2.0 {
                    self.go(spot, false, if self.act == Act::Tilt { Act::Sniff } else { Act::Stand }, if self.act == Act::Tilt { 1.0 } else { 0.05 });
                } else if self.shoves <= 1 && self.swipes {
                    self.act(Act::Swipe, 0.6);
                } else {
                    self.act(Act::Nudge, 2.7);
                    self.t = 0.0;
                }
            }
        }
        if let (Some(hard), Some(i)) = (over, &mut self.ware) {
            // Over the front of the bar, if there is one to fall from.
            let edge = w.base - i.y > 14.0 * w.k && self.dice.roll() < 0.6;
            let floor = if edge { w.base } else { g[under(g, i.x)].y };
            i.topple(floor, hard, h.s);
        }
        true
    }
    pub fn toss(&mut self, kind: Toy, w: &World, h: &Habits) {
        let way = if self.x > (w.left + w.right) / 2.0 { -1.0 } else { 1.0 };
        self.give(kind, (self.x + way * 30.0 * h.s, self.y - 110.0 * h.s), (way * 420.0 * w.k, -200.0 * w.k));
    }
    /// Somebody lays a cucumber down behind it. In a moment it will turn round.
    pub fn surprise(&mut self, w: &World, h: &Habits) {
        let (left, right) = w.room().map_or((w.left, w.right), |d| (d.x0, d.x1));
        let edge = 26.0 * h.s;
        let behind = self.x - self.faces * 48.0 * h.s;
        // In a corner there is no behind.
        let x = if (left + edge..right - edge).contains(&behind) { behind } else { self.x + self.faces * 48.0 * h.s };
        let g = self.level(w);
        let y = g[under(&g, x)].y - Toy::Cucumber.radius() * h.s;
        self.give(Toy::Cucumber, (x, y), (0.0, 0.0));
        if self.game.knew < 2 {
            self.mind.woe(0.4);
            self.temper.anger(0.12);
            self.hurt(0.12);
        }
        if self.trip.take().is_some() && self.body == Body::Rest {
            // On its way somewhere it would walk off without ever seeing it.
            self.act(Act::Stand, 1.0);
        }
        if let Some(b) = &mut self.ball {
            b.rest = 0.9;
        }
    }
    /// A toy comes out of the box at this place, this fast.
    pub fn give(&mut self, kind: Toy, at: (f32, f32), v: (f32, f32)) {
        self.game.knew = if kind == Toy::Cucumber { self.mind.whims.cucumber() } else { 0 };
        // That one again. It need not even get up for it.
        let snubs = self.snubs(kind);
        self.game.offered = snubs;
        if !snubs && kind != Toy::Cucumber {
            self.granted(Wish::Play);
            self.noticed();
            // It wanted to play, and now it does.
            self.urge.take_if(|u| matches!(u, Urge::Play | Urge::Beg(Wish::Play)));
        }
        if !snubs {
            self.stops = 0;
            self.plan.clear();
            self.rise = self.low;
        }
        (self.done, self.lost, self.grip) = (false, false, 0.0);
        let fun = self.fun(kind);
        self.ball = Some(Ball {
            kind,
            x: at.0,
            y: at.1,
            vx: v.0,
            vy: v.1,
            roll: 0.0,
            held: false,
            fun,
            age: 0.0,
            way: if v.0 < 0.0 { -1.0 } else { 1.0 },
            rest: 0.0,
            still: 0.0,
            idle: 0.0,
            scares: self.game.knew,
            works: Works::new(v.0),
        });
        if snubs {
            return;
        }
        self.wake();
        if !self.awake() {
            self.act(Act::Stretch, 1.2);
        }
    }

    // Time goes by.

    pub fn step(&mut self, dt: f32, w: &World, h: &Habits, s: &Sense) {
        self.clock += dt;
        self.t += dt;
        self.left -= dt;
        self.bored -= dt * self.mind.roams();
        self.itch -= dt;
        self.alone -= dt * self.mind.itchy() * (1.0 - 0.5 * self.mind.whims.fill);
        self.shyness -= dt;
        self.stands(dt, true);
        self.declines();
        let wild = matches!(self.body, Body::Air { .. }) || matches!(self.act, Act::Run | Act::Hop | Act::Pounce | Act::Box | Act::Swipe | Act::Kick | Act::Catch | Act::Spin | Act::Skid);
        if !self.deep() {
            self.mind.live(dt, self.awake(), wild, s.idle < 60.0);
            // Flying through the air by your hand is counted when it comes down.
            self.temper.live(dt, self.awake(), wild && self.flung.is_none());
            self.tires(dt, w, s);
            self.digest(dt, wild && self.flung.is_none());
        } else {
            self.mind.rests(dt);
        }
        let toy = self.ball.map(|b| b.kind).filter(|t| *t != Toy::Cucumber && matches!(self.act, Act::Swipe | Act::Pounce | Act::Box));
        if let Some(much) = toy.filter(|t| self.brisk(*t)).map(|t| self.eager(t).min(1.0)) {
            // A game that bores it is no favour.
            self.earn(Deed::Play, much);
        }
        self.foiled(dt, h, s);
        self.upset &= self.left > 0.0 || self.trip.is_some() || !self.plan.is_empty() || self.body != Body::Rest;
        self.chase_rest -= dt;
        self.breath -= dt;
        self.struck -= dt;
        self.nerves -= dt;
        self.grip -= dt;
        self.daze -= dt;
        self.hidden -= dt;
        self.pokes = (self.pokes - dt * 0.35).max(0.0);
        self.shakes = (self.shakes - dt * 1.6).max(0.0);
        self.roll_ball(dt, w, &w.grounds(), h, s);
        self.host(dt, w, h, s);
        self.keep(dt, w, h);
        self.call(dt, h, s);
        if self.still && !self.leaving && matches!(self.body, Body::Ready { .. }) {
            // Not now. It was going to leap down, or up, or on.
            self.low &= self.rise || (w.base - self.y).abs() < 3.0;
            self.body = Body::Rest;
        }
        let g = self.level(w);
        match self.body {
            Body::Held { .. } => {}
            Body::Air { vx, vy } => self.fly(dt, vx, vy, w, &g, h),
            Body::Ready { x, y, left } => {
                // Before a leap down it is still on the upper level.
                if (g[under(&g, self.x)].y - self.y).abs() < 14.0 {
                    self.y = self.stand(dt, &g).unwrap_or(self.y);
                }
                if left <= 0.0 {
                    if self.rise {
                        (self.low, self.rise) = (false, false);
                    }
                    // Up to a new place, on where it is, or down.
                    let stays = self.perched(w).filter(|p| (p.y - y).abs() < 2.0).map(|p| p.spot);
                    self.perch = self.mount.take().or(stays);
                    self.launch(x, y, w);
                } else {
                    self.body = Body::Ready { x, y, left: left - dt };
                }
            }
            Body::Climb { slip, to } => self.climb(dt, slip, to, w, h),
            Body::Behind => self.lurk(dt, w, h, s),
            Body::Rest => match self.stand(dt, &g) {
                Some(y) => {
                    self.y = y;
                    if self.still && !self.leaving {
                        self.wait();
                    } else {
                        self.live(dt, w, &g, h, s);
                    }
                    if self.body == Body::Rest {
                        self.pats(dt, w, h);
                    }
                }
                None => {
                    // What it stood on is gone.
                    self.body = Body::Air { vx: 0.0, vy: 0.0 };
                    self.puts_off();
                    self.scene(skits::DROPPED, 1.0);
                    self.act(Act::Fall, 0.0);
                }
            },
        }
        if !self.leaving && !self.errs() {
            self.x = self.x.clamp(w.left + 6.0, w.right - 6.0);
        }
        if self.body == Body::Rest && self.perch.is_some() && !self.perched(w).is_some_and(|p| (p.x0..=p.x1).contains(&self.x)) {
            self.perch = None;
        }
        self.feel(dt, h, s);
        self.senses(dt, h, s);
        self.form(dt, h, s);
        self.air(dt, h);
    }

    /// Follow the ground up and down. `None` when it is suddenly far below.
    fn stand(&self, dt: f32, g: &[Ground]) -> Option<f32> {
        let to = g[under(g, self.x)].y;
        if to - self.y > 14.0 {
            return None;
        }
        Some(self.y + (to - self.y) * (1.0 - (-dt * 16.0).exp()))
    }

    /// An icon where it could hide: not the one with the pointer on it, and not where it is.
    fn cover<'a>(&mut self, w: &'a World, from: f32, far: f32) -> Option<&'a Icon> {
        let all: Vec<&Icon> = w.icons.iter().filter(|i| !i.under(self.pointer) && (from * w.k..far * w.k).contains(&(i.mid() - self.x).abs())).collect();
        (!all.is_empty()).then(|| all[(self.dice.roll() * all.len() as f32) as usize % all.len()])
    }
    /// Behind an icon: down, up for a look, and away when you find it.
    fn lurk(&mut self, dt: f32, w: &World, h: &Habits, s: &Sense) {
        let Some(mut n) = self.nook else {
            self.body = Body::Air { vx: 0.0, vy: 0.0 };
            return;
        };
        if self.still && !self.leaving && n.dive.is_none() {
            return;
        }
        let icon = w.icons.iter().find(|i| (i.mid() - n.mid).abs() < 4.0 * w.k && (i.top - n.top).abs() < 4.0 * w.k);
        n.time -= dt;
        n.felt = if icon.is_some_and(|i| i.under(s.pointer)) { n.felt + dt } else { 0.0 };
        if n.felt > 0.1 && !self.leaving {
            return self.found(n, w, h);
        }
        // Somebody wants something from it, or the icon is no longer there.
        let called = self.beds || self.trip.is_some() || !self.plan.is_empty() || self.ball.is_some() || self.guest.is_some() || self.leaving;
        if called || icon.is_none() || !h.hides || w.room().is_some() || n.time <= 0.0 {
            if !called && icon.is_some() {
                // You have not seen for a while what it was about.
                match n.up < 0.01 && self.may_bring(w, s) {
                    true => self.brings(),
                    false => self.scene(skits::TADA, 1.0),
                }
            }
            return self.pop_out(n, w, h);
        }
        if let Some(t) = n.dive {
            return self.dive(n, t + dt, dt, h);
        }
        let near = (s.pointer.0 - n.mid).hypot(s.pointer.1 - n.top) < 105.0 * w.k;
        if near && !n.wholly {
            // Somebody comes. Down, and quiet for a moment.
            if n.want > 0.5 {
                (n.want, n.left) = (0.0, 0.0);
            }
            n.left = n.left.max(self.dice.between(0.9, 2.0));
        }
        n.left -= dt;
        if n.left <= 0.0 && !n.wholly && (n.up - n.want).abs() < 0.01 {
            if n.want > 0.5 {
                (n.want, n.left) = (0.0, self.dice.between(0.8, 2.4));
            } else if n.looks == 0 {
                n.time = 0.0;
            } else {
                // Not always where you saw it last.
                if self.dice.roll() < 0.5 {
                    if let Some(i) = self.cover(w, 6.0, 190.0) {
                        (n.mid, n.top) = (i.mid(), i.top);
                        self.x = n.mid;
                    }
                }
                (n.want, n.left, n.looks) = (1.0, self.dice.between(2.0, 4.6), n.looks - 1);
                n.shy = self.dice.between(0.25, 0.6);
            }
        }
        if n.wholly && n.left <= 0.0 {
            // Where can it be? Sometimes it tells you.
            n.left = self.dice.between(7.0, 16.0);
            if self.dice.roll() < 0.5 {
                self.says = Some((self.dice.pick(&[(2, 1.0), (1, 1.0), (words::MEW_SOFT, 1.0)]), 0.0));
            }
        }
        // Up it comes slowly, ears first, and down it goes at once.
        let was = n.up;
        if n.want > n.up && n.up >= EARS && n.shy > 0.0 {
            n.shy -= dt;
        } else {
            let speed = if n.want > n.up { 4.0 } else { 6.0 };
            n.up += (n.want - n.up).clamp(-speed * dt, speed * dt);
        }
        if was < 1.0 && n.up >= 1.0 {
            (self.shape.high, self.shape.wide) = (1.12, 0.94);
        }
        let line = n.top;
        self.x += (n.mid - self.x) * (1.0 - (-dt * 14.0).exp());
        self.y = line + (1.0 - n.up) * DEEP * h.s;
        self.act(Act::Peek, 1.0);
        let half = icon.map_or(16.0 * w.k, |i| (i.x1 - i.x0) / 2.0);
        (self.nook, self.veil) = (Some(n), Some(Neck { line, mid: n.mid, half, pull: 0.0 }));
    }
    /// Head first behind the icon. The tail is the last to go, and waves.
    fn dive(&mut self, mut n: Nook, t: f32, dt: f32, h: &Habits) {
        let line = n.top;
        let was = self.y;
        n.dive = Some(t);
        if t < GATHERS {
            self.act(Act::Crouch, 1.0);
            self.x += (n.mid - self.faces * 8.0 * h.s - self.x) * (1.0 - (-dt * 12.0).exp());
        } else {
            self.act(Act::Jump, 1.0);
            // Its nose comes down in the middle, and that is in front of it. The tail is behind it.
            let beside = if self.y > line + 45.0 * h.s { 14.0 } else { -14.0 };
            self.x += (n.mid + self.faces * beside * h.s - self.x) * (1.0 - (-dt * 12.0).exp());
            let u = t - GATHERS;
            let (v, grav) = HOP;
            let drop = TAIL.0 + (line - n.from) / h.s;
            // When only the tail is left.
            let then = (v + (v * v + 2.0 * grav * drop).sqrt()) / grav;
            let down = if u < then { u * (grav * u / 2.0 - v) } else { drop + (u - then) * TAIL.1 };
            self.y = n.from + down * h.s;
        }
        let deep = (self.y - line) / h.s;
        if was <= line && deep > 0.0 {
            self.graze(line, h);
        }
        n.up = (1.0 - deep / DEEP).max(0.02);
        if deep >= SUNK {
            (n.dive, n.up) = (None, 0.0);
            self.y = line + DEEP * h.s;
            self.act(Act::Peek, 1.0);
        }
        self.nook = Some(n);
    }
    /// It brushes against both sides of the icon.
    fn graze(&mut self, line: f32, h: &Habits) {
        let up = (line - self.y) / h.s;
        let side = self.veil.map_or(16.0, |v| v.half / h.s);
        for way in [-1.0, 1.0] {
            for (far, rise) in [(26.0, -10.0), (12.0, -24.0)] {
                self.mote(Bit::Dust, (way * side * 0.85 + self.veil.map_or(0.0, |v| (v.mid - self.x) / h.s), up - 2.0), (way * far, rise), 5.0, 0.42, h);
            }
        }
    }
    /// Up on the bar again.
    fn pop_out(&mut self, n: Nook, w: &World, h: &Habits) {
        let g = w.grounds();
        if self.y > n.top {
            // Long and thin through the gap.
            self.graze(n.top, h);
            (self.shape.high, self.shape.wide) = (1.22, 0.8);
        }
        (self.nook, self.low, self.rise) = (None, false, false);
        self.hidden = self.dice.between(90.0, 260.0);
        // From where it can be seen: nobody waits for a cat below the screen.
        self.x = n.mid;
        self.launch(n.mid, g[under(&g, n.mid)].y, w);
    }
    /// The pointer is on its icon: out, and away from there.
    fn found(&mut self, n: Nook, w: &World, h: &Habits) {
        self.scene(skits::FOUND, 1.0);
        self.pop_out(n, w, h);
        self.says = Some((9, 0.0));
        self.stops = 0;
        let far = self.dice.between(420.0, 760.0) * h.s;
        // Where there is more room, mostly.
        let right = n.mid - w.left < w.right - n.mid;
        let way = if right == (self.dice.roll() < 0.8) { 1.0 } else { -1.0 };
        let x = n.mid + way * far;
        let mut x = if (w.left + 40.0 * h.s..w.right - 40.0 * h.s).contains(&x) { x } else { n.mid - way * far };
        if self.dice.roll() < 0.4 {
            // Behind another one. Find it again!
            if let Some(i) = self.cover(w, 150.0, 9999.0) {
                x = i.mid();
                self.plan = [Step::Hide(true)].into();
            }
        }
        self.trip = Some(Trip { x, gait: Gait::Run, then: Act::Stand, time: 0.05 });
    }
    /// Behind an icon, now.
    pub fn hide(&mut self, w: &World, wholly: bool) -> bool {
        if self.body != Body::Rest || self.low || self.leaving || w.room().is_some() {
            return false;
        }
        let Some(x) = self.cover(w, 6.0, 9999.0).map(|i| i.mid()) else { return false };
        self.wake();
        self.scene(if wholly { skits::GONE } else { skits::HIDE }, 1.0);
        let gait = if (x - self.x).abs() > 380.0 * w.k { Gait::Run } else { Gait::Trot };
        self.trip = Some(Trip { x, gait, then: Act::Stand, time: 0.05 });
        true
    }

    /// Up the front of the bar, in pulls, or of whatever a kitten cannot jump onto. Down it only ever jumps.
    fn climb(&mut self, dt: f32, slip: f32, to: f32, w: &World, h: &Habits) {
        let speed = 120.0 * h.s.max(0.4) * (0.35 + (self.t * 11.0).cos().abs());
        self.act(Act::Climb, 1.0);
        let g = w.grounds();
        let g = g[under(&g, to)];
        self.x += (to - self.x) * (1.0 - (-dt * 10.0).exp());
        self.y -= speed * dt;
        // Up the curtain, in the playroom.
        let rod = self.mount.and_then(|s| w.room()?.perch(s));
        if self.mount.is_some() && (rod.is_none() || self.y < slip) {
            let rest = std::mem::take(&mut self.plan);
            self.scene(skits::DROPPED, 1.0);
            // Once more, and then it knows where to hold on.
            self.plan.extend(self.mount.take().filter(|_| rod.is_some()).map(Step::Mount).into_iter().chain(rest));
            (self.body, self.daze) = (Body::Air { vx: 0.0, vy: 0.0 }, 15.0);
            self.act(Act::Fall, 0.0);
        } else if let Some(p) = rod {
            if self.y - p.y < 34.0 * h.s {
                self.perch = self.mount.take();
                let x = (self.x + ((p.x0 + p.x1) / 2.0 - self.x).signum() * 10.0 * w.k).clamp(p.x0, p.x1);
                self.launch(x, p.y, w);
            }
        } else if self.y < slip || self.low && w.base - g.y > REACH * w.k {
            // Not this time.
            (self.body, self.daze) = (Body::Air { vx: 0.0, vy: 0.0 }, 2.6);
            self.act(Act::Fall, 0.0);
        } else if self.y - g.y < 34.0 * h.s {
            // Paws over the edge, and the rest follows.
            (self.low, self.rise) = (false, false);
            self.launch(to + self.faces * 4.0 * h.s, g.y, w);
        }
    }
    /// From in front of the bar to the upper level: to where it can climb, and up.
    fn ascend(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits) {
        if self.daze > 0.0 {
            // That did not happen.
            self.act(if self.daze > 1.6 { Act::LookBack } else { Act::Bib }, 0.1);
            return;
        }
        let up = w.grounds();
        // A cushion on the floor is nothing to climb.
        let flat = |g: &Ground| (g.y - w.base).abs() < 13.0 * w.k;
        if let Some(t) = self.trip {
            // Where it wants to go may be no higher than this.
            if flat(&up[under(&up, t.x.clamp(w.left, w.right))]) {
                self.travel(dt, t, w, g, h);
                if self.trip.is_none() {
                    (self.low, self.rise) = (false, false);
                }
                return;
            }
        } else if flat(&up[under(&up, self.x)]) && !up.iter().any(|g| g.island) {
            (self.low, self.rise) = (false, false);
            return;
        }
        // The nearest place to climb, not through the floor of the playroom.
        let at = |g: &Ground| g.seat(self.x, 20.0 * h.s);
        let good = |g: &&Ground| !flat(g) && w.base - g.y <= REACH * w.k && !w.indoors(at(g));
        let Some(x) = up.iter().filter(good).map(at).min_by(|a, b| (a - self.x).abs().total_cmp(&(b - self.x).abs())) else {
            // Nowhere. To the side, then, where the floor is.
            if flat(&up[under(&up, self.x)]) || self.x < w.left + 30.0 * h.s || self.x > w.right - 30.0 * h.s {
                (self.low, self.rise) = (false, false);
                return;
            }
            let side = if h.home_right { w.right } else { w.left };
            return self.stroll(dt, side, Gait::Trot, w, g, h);
        };
        if (x - self.x).abs() > 3.0 {
            return self.stroll(dt, x, Gait::Walk, w, g, h);
        }
        let top = up[under(&up, x)].y;
        if !self.shows && self.dice.roll() < 0.25 && self.y - top <= self.leap(w) {
            self.act(Act::Crouch, 1.0);
            self.body = Body::Ready { x: self.x + self.faces, y: top, left: 0.42 };
        } else {
            let slip = if !self.shows && self.dice.roll() < 0.12 { self.y + (top - self.y) * 0.4 } else { f32::MIN };
            self.body = Body::Climb { slip, to: self.x };
            self.t = 0.0;
            self.act(Act::Climb, 1.0);
        }
    }
    /// On the way to something else: what was planned stays as it is.
    fn stroll(&mut self, dt: f32, x: f32, gait: Gait, w: &World, g: &[Ground], h: &Habits) {
        let (trip, plan) = (self.trip, std::mem::take(&mut self.plan));
        self.travel(dt, Trip { x, gait, then: Act::Stand, time: 0.05 }, w, g, h);
        (self.trip, self.plan) = (trip, plan);
    }
    fn launch(&mut self, x: f32, y: f32, w: &World) {
        let grav = GRAVITY * w.k;
        let far = (x - self.x).abs();
        let up = (self.y - y).max(0.0) + (8.0 + far / w.k * 0.16).min(34.0) * w.k;
        let vy = -(2.0 * grav * up).sqrt();
        let time = (-vy + (vy * vy + 2.0 * grav * (y - self.y)).max(0.0).sqrt()) / grav;
        self.body = Body::Air { vx: (x - self.x) / time.max(0.05), vy };
        self.act(Act::Jump, 0.0);
    }

    fn fly(&mut self, dt: f32, mut vx: f32, mut vy: f32, w: &World, g: &[Ground], h: &Habits) {
        vy += GRAVITY * w.k * dt;
        let was = self.y;
        // One that slips off something in the room comes down inside, however close to its end that was.
        let den = w.room().filter(|_| self.act == Act::Fall && self.flung.is_none() && w.indoors(self.x));
        self.x += vx * dt;
        self.x = den.map_or(self.x, |d| self.x.clamp(d.x0, d.x1));
        self.y += vy * dt;
        if (self.x < w.left + 12.0 * h.s && vx < 0.0) || (self.x > w.right - 12.0 * h.s && vx > 0.0) {
            if let Some(f) = self.flung.as_mut().filter(|_| vx.abs() > 380.0 * h.s) {
                // Against the wall.
                f.bumps += 1;
                f.slammed |= vx.abs() > 920.0 * h.s.max(0.6);
                self.shape.wide = 0.76;
                for up in [-52.0, -34.0, -16.0] {
                    self.mote(Bit::Star, (vx.signum() * 14.0, up), (-vx.signum() * 50.0, up + 30.0), 9.0, 0.5, h);
                }
            }
            vx = -vx * 0.4;
        }
        let mut y = g[under(g, self.x)].y;
        if vy > 0.0 && self.y >= w.base && was > y + 2.0 && y < w.base {
            // Past the edge, down to the end of the screen. There it stands in front of the bar, and comes up when it likes.
            (y, self.low, self.rise) = (w.base, true, self.trip.is_some());
        }
        if vy > 0.0 && self.y >= y && was <= y + vy * dt + 2.0 {
            let hard = (vy / (1100.0 * w.k)).clamp(0.15, 1.0);
            self.y = y;
            self.body = Body::Rest;
            self.veil = None;
            for way in [-1.0, 1.0] {
                self.mote(Bit::Dust, (way * 16.0, -3.0), (way * 26.0, -5.0), 6.0 * hard + 2.0, 0.45, h);
            }
            let soft = w.nest.is_some_and(|n| n.up && (self.x - n.x).abs() <= n.half);
            if !self.low && (g[under(g, self.x)].island || soft) && !self.inside(w) {
                self.events.push(Event::Touch(self.x, self.y, hard));
            } else if self.inside(w) {
                self.events.push(Event::Thud(self.x, self.y, 0.2 + hard * 0.5));
            }
            let stun = match self.flung.take() {
                Some(f) => self.brought_down(f, if soft { hard * 0.4 } else { hard }, w),
                None => 0.0,
            };
            self.impact = if self.act == Act::Fall && self.trip.is_none() { hard } else { 0.0 };
            self.slide = 0.0;
            if stun > 0.0 {
                self.trip = None;
                self.act(Act::Flat, stun);
            } else if self.impact > 0.0 {
                self.act(Act::Land, landing_time(hard));
                // What is left of the throw.
                self.slide = if self.perch.is_none() && vx.abs() > 90.0 * h.s { vx } else { 0.0 };
            } else {
                self.act(Act::Land, 0.13);
            }
            if self.act != Act::Land || self.impact == 0.0 {
                self.shape.high = 1.0 - 0.3 * hard;
                self.shape.wide = 1.0 + 0.24 * hard;
            }
            return;
        }
        // Below everything, for example after the screen has changed.
        if self.y > w.floor + 300.0 {
            (self.y, vy) = (w.top, 0.0);
        }
        self.body = Body::Air { vx, vy };
        // How long until it is down there.
        let grav = GRAVITY * w.k;
        let left = (-vy + (vy * vy + 2.0 * grav * (y - self.y)).max(0.0).sqrt()) / grav;
        self.near = if vy > 0.0 { (1.0 - left / 0.26).clamp(0.0, 1.0) } else { 0.0 };
        if !self.flung.is_some_and(|f| f.stuns()) {
            // However little time there is, it gets its paws below it.
            self.twist = (self.twist - dt * 2.8).max(0.0).min(if vy > 0.0 { (left / 0.16 - 0.4).clamp(0.0, 1.0) } else { 1.0 });
        }
        if vy > 60.0 * w.k {
            self.act(if self.trip.is_some() && vx.abs() > 30.0 { Act::Jump } else { Act::Fall }, 0.0);
        }
        if let Some(way) = self.horror().filter(|_| !self.plan.is_empty()) {
            // It leaps back from it, with its face to it.
            self.faces = way;
        } else if vx.abs() > 20.0 {
            self.faces = vx.signum();
        }
    }

    /// Right here, with whatever needs no way.
    fn wait(&mut self) {
        if matches!(self.act, Act::Land | Act::Flat) && self.left > 0.0 {
            return;
        }
        if self.trip.take().is_some() {
            self.puts_off();
            self.plan.clear();
        }
        (self.mount, self.aim, self.rise, self.aloft, self.push) = (None, None, false, false, 0.0);
        if self.lulled && self.petted <= 1.0 {
            return self.act(Act::Sleep, 1.0);
        }
        if self.lulled {
            self.wake();
        }
        if self.petted > 1.0 && self.hand.enough <= 0.0 {
            (self.shows, self.left) = (false, 0.0);
            self.puts_off();
            self.plan.clear();
            return self.basks();
        }
        if !self.awake() && self.plan.is_empty() {
            self.left = self.left.max(1.0);
            return;
        }
        if skits::goes(self.act) {
            self.act(Act::Stand, 0.4);
        }
        while self.left <= 0.0 {
            match self.plan.pop_front() {
                Some(Step::Do(a, time)) if !skits::goes(a) => {
                    let (a, time) = self.fits(a, time);
                    self.t = 0.0;
                    self.act(a, time);
                    self.speak(a);
                }
                Some(Step::Turn) => self.faces = -self.faces,
                Some(Step::Face(way)) => self.faces = way,
                Some(Step::You) => self.faces = self.hand_side(),
                Some(Step::Away) => self.faces = -self.hand_side(),
                Some(Step::Eye) => self.faces = self.horror().unwrap_or(self.faces),
                Some(_) => {}
                None => {
                    self.shows = false;
                    self.scene(skits::WAITING, 1.0);
                }
            }
        }
    }
    /// On the ground, with time to do something.
    fn live(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        if self.act == Act::Land && self.slide != 0.0 {
            // On over the ground with its paws out, but not over its edge.
            let to = g[under(g, self.x)].seat(self.x + self.slide * dt, 24.0 * h.s);
            self.x = if (to - self.x) * self.slide > 0.0 { to } else { self.x };
            self.slide *= (-dt * 8.0).exp();
        }
        if matches!(self.act, Act::Land | Act::Flat) && self.left > 0.0 {
            return;
        }
        let door = side(w, h, 42.0 * h.s);
        let there = (self.x - door).abs() <= 40.0 * h.s || self.x < w.left || self.x > w.right;
        if self.leaving && !there && self.trip.is_none() {
            self.plan.clear();
            self.go(door, true, Act::Stand, 1.0);
            return;
        }
        if self.leaving && there {
            // Past the corner and away.
            let (way, speed) = (if h.home_right { 1.0 } else { -1.0 }, 340.0 * h.s.max(0.5));
            self.trip = None;
            self.x += way * speed * dt;
            self.faces = way;
            self.stride += speed * dt / (self.bound() * h.s * self.shape.small());
            self.act(Act::Run, 1.0);
            return;
        }
        if self.minds(dt, w, g, h, s) {
            return;
        }
        if self.lulled {
            if self.petted <= 1.0 {
                if self.low {
                    self.rise = true;
                    return self.ascend(dt, w, g, h);
                }
                if self.tucked() {
                    return self.hop_down(self.x + 40.0 * w.k, w, h);
                }
                self.plan.clear();
                if self.beds {
                    let t = self.trip.filter(|t| t.then == Act::Sleep).unwrap_or(Trip { x: home(w, h), gait: Gait::Walk, then: Act::Sleep, time: 1.0 });
                    self.trip = Some(t);
                    (self.aloft, self.aim) = (false, None);
                    self.travel(dt, t, w, g, h);
                    // It is there, or there is no way.
                    self.beds = self.trip.is_some();
                    return;
                }
                self.trip = self.aside(w, g, h, 34.0, Act::Sleep);
                match self.trip {
                    Some(t) => self.travel(dt, t, w, g, h),
                    None => self.act(Act::Sleep, 1.0),
                }
                return;
            }
            self.wake();
        }
        if self.hand.enough > 0.0 {
            self.petted = self.petted.min(0.9);
        }
        if self.trip.is_none() && !self.shows {
            self.ruffle();
        }
        if self.petted > 1.0 && self.trip.is_none() && self.temper.bristles() {
            self.refuse();
        }
        if self.petted > 1.0 && self.trip.is_none() {
            // A gentle hand makes up for a lot.
            self.temper.calm(dt * 0.1);
            self.weary(dt, h);
        }
        if self.petted > 1.0 && self.trip.is_none() {
            if self.act != Act::Purr {
                self.mind.joy(1.0);
                self.earn(Deed::Stroke, 1.0);
                self.mind.whims.felt(self.game.at, 0.08);
                self.noticed();
            }
            self.mind.whims.soothe(dt * 0.04);
            self.puts_off();
            self.plan.clear();
            (self.shows, self.napping) = (false, false);
            self.basks();
        }
        if self.low && self.rise {
            return self.ascend(dt, w, g, h);
        }
        if self.napping && s.idle < 1.0 {
            // You are back.
            self.left = self.left.min(1.6);
        }
        // What it eats comes first, and so does what has to come out.
        let own = !self.shows && !self.upset && self.care.at.is_none() && !self.errs();
        if !own || self.ball.is_some() {
            // By then it has forgotten who was here.
            self.bye = None;
        }
        if own && self.play(w, g, h) {
            // Toys come first.
        } else if own && self.greet(dt, w, g, h) {
            // Then guests.
        } else if own && self.prank(w, g, h) {
            // Then what stands there and should not.
        } else if self.trip.is_none() && self.left <= 0.0 {
            if self.act == Act::Purr && self.plan.is_empty() {
                // Mostly it just goes on lying there. Now and then it has something to say to that, but not one that you have stroked in its sleep.
                match self.basks.take() {
                    Some((a, since)) if self.dice.roll() < if matches!(a, Act::Sleep | Act::Dream | Act::Upside) { 2.0 } else if matches!(a, Act::Sit | Act::Stand) { 0.6 } else { 0.85 } => {
                        let (t, time) = (since + self.t, self.dice.between(5.0, 11.0));
                        self.act(a, time);
                        self.t = t;
                    }
                    _ => self.scene(skits::PETTED, 1.0),
                }
            }
            if self.left <= 0.0 && !self.follow(w, g, h) {
                self.shows = false;
                // It has done what it was about.
                self.urge = None;
                self.decide(w, g, h, s);
            }
        } else if self.trip.is_none() && own && !self.temper.moody() {
            self.hunt(dt, w, h, s);
        }
        if self.trip.is_none() && self.plan.is_empty() && self.act != Act::Peek && self.petted <= 1.0 && self.free() {
            // You may have put it down on a round corner.
            self.trip = self.aside(w, g, h, 24.0, if self.awake() { Act::Sit } else { self.act });
        }
        if self.trip.is_none() {
            self.push = 0.0;
        }
        if self.act == Act::Skid && self.trip.is_none() {
            // On over the ground, but not over its edge.
            let to = self.x + self.faces * 280.0 * h.s.max(0.5) * (1.0 - self.t / 0.62).max(0.0) * dt;
            let to = g[under(g, self.x)].seat(to, 24.0 * h.s);
            self.x = if (to - self.x) * self.faces > 0.0 { to } else { self.x };
        }
        if let Some(t) = self.trip {
            self.travel(dt, t, w, g, h);
        } else if matches!(self.act, Act::Swipe | Act::Dig | Act::Rake | Act::Dance) && self.t % 0.385 < dt && g[under(g, self.x)].island && !self.inside(w) {
            self.events.push(Event::Touch(self.x + self.faces * 30.0 * h.s, self.y, 0.35));
        } else if self.act == Act::Flip && (0.0..dt).contains(&(self.t % 2.1 - 0.84)) && !self.inside(w) {
            // Back on its paws.
            self.events.push(Event::Touch(self.x, self.y, 0.6));
        } else if self.act == Act::Tap && self.hare && self.t % 2.4 < 1.65 && (0.0..dt).contains(&(self.t % 2.4 % 0.55 - THUMP)) && !self.inside(w) {
            self.events.push(Event::Touch(self.x, self.y, 0.4));
        }
    }
    /// The wrong way, or far too quickly: its fur stands on end.
    fn ruffle(&mut self) {
        let of = if self.hand.spark > 1.5 {
            skits::CHARGED
        } else if self.hand.against > 105.0 {
            skits::RUFFLED
        } else {
            return;
        };
        (self.hand.spark, self.hand.against, self.hand.enough, self.petted) = (0.0, 0.0, 3.5, 0.0);
        self.mind.woe(0.5);
        self.temper.anger(0.16);
        self.puts_off();
        self.scene(of, 1.0);
    }
    /// Stroked again. It may not want that for ever, and a belly is not always an invitation.
    fn weary(&mut self, dt: f32, h: &Habits) {
        let most = match h.mood {
            Mood::Calm => 18.0,
            Mood::Normal => 13.0,
            Mood::Lively => 9.0,
        } * self.mind.patience();
        self.hand.fond += dt;
        let (of, rest) = if self.act == Act::Belly && self.dice.roll() < 0.5 {
            (skits::TRAP, 3.5)
        } else if self.hand.fond > most {
            (skits::ENOUGH, 6.0)
        } else {
            return;
        };
        (self.hand.fond, self.hand.enough, self.petted) = (0.0, rest, 0.0);
        self.puts_off();
        self.scene(of, 1.0);
    }

    /// Nothing to play with.
    fn free(&self) -> bool {
        self.ball.is_none() && self.guest.is_none() && !self.busy() && !self.leaving
    }
    /// The few steps from a round corner, or from the side of the screen, to where it is flat.
    fn aside(&self, w: &World, g: &[Ground], h: &Habits, half: f32, then: Act) -> Option<Trip> {
        if self.low || w.room().is_some() {
            return None;
        }
        let x = match w.nest.filter(|n| n.up) {
            // Half on the cushion is no way to sit. So is right beside it.
            Some(n) if (self.x - n.x).abs() < n.half + 24.0 * h.s => {
                if (self.x - n.x).abs() < 14.0 * h.s {
                    return None;
                }
                n.x
            }
            _ => g[under(g, self.x)].seat(self.x, half * h.s),
        };
        ((x - self.x).abs() > 4.0 * h.s).then_some(Trip { x, gait: Gait::Walk, then, time: self.left.max(2.0) })
    }

    fn travel(&mut self, dt: f32, mut t: Trip, w: &World, g: &[Ground], h: &Habits) {
        if self.temper.spent() && !self.leaving {
            // Nothing left to run with.
            t.gait = Gait::Walk;
        }
        let edge = 16.0 * h.s;
        let mut x = t.x.clamp(w.left + edge, w.right - edge);
        let here;
        let mut g = g;
        if let Some(p) = self.perched(w) {
            if !self.aloft || p.spot.deep() {
                return self.hop_down(x, w, h);
            }
            // Along what it sits on, and not a step further.
            x = x.clamp((p.x0 + edge * 0.6).min(p.x1), (p.x1 - edge * 0.6).max(p.x0));
            here = [Ground { x0: w.left, x1: w.right, y: p.y, island: false, flat: (w.left, w.right) }];
            g = &here;
        }
        if let Some(d) = w.room().filter(|_| !self.low) {
            x = x.clamp(d.x0 + edge, d.x1 - edge);
        } else if !self.low && self.free() {
            x = g[under(g, x)].seat(x, 24.0 * h.s);
        }
        let (i, j) = (under(g, self.x), under(g, x));
        let way = (x - self.x).signum();
        let mut to = x;
        let mut leap = None;
        if i != j {
            let next = if j > i { g[i + 1] } else { g[i - 1] };
            let here = g[i];
            if self.y - next.y > REACH * w.k {
                // A panel has grown there. Too high.
                // And if there is a bowl behind it, that is nothing to wait for.
                (self.trip, self.care.at) = (None, None);
                self.plan.clear();
                self.act(Act::Sit, 4.0);
                return;
            }
            let border = if way > 0.0 { here.x1 } else { here.x0 };
            let climb = (self.y - next.y).max(0.0) / w.k;
            // To jump it needs a run-up, and to climb it has to be there.
            let back = if climb > 12.0 && climb * w.k <= self.leap(w) { 36.0 * w.k } else { 11.0 * w.k };
            let half = (here.x1 - here.x0) / 2.0;
            to = border - way * back.min(half);
            let inside = (17.0 * w.k).min((next.x1 - next.x0) / 2.0);
            leap = Some((border + way * inside, next.y, climb > 12.0 || (next.y - self.y) > 12.0 * w.k));
        }
        let left = to - self.x;
        let (speed, stride) = if self.hare { crate::hare::speed(t.gait) } else { t.gait.speed() };
        let hops = self.hare && !Gait::ALL.iter().any(|g| g.act() == self.act);
        if hops {
            // From where it sits.
            self.stride = 0.0;
        }
        // One that hops comes down where it wants to be, and not in the middle of a hop.
        let fit = if self.hare { crate::hare::fit(self.stride, left.abs() / (stride * h.s * self.shape.small())) } else { 1.0 };
        let speed = speed * if self.hare { crate::hare::beat(t.gait, self.stride) * fit.min(1.0) } else { 1.0 };
        // It sets off gently, turns before it goes, and slows down where it means to stay.
        self.push = (self.push + dt * 5.0).min(1.0);
        let ahead = (to - self.x).signum() * self.face;
        // Unless it means to skid.
        let skids = if let Some(Step::Do(Act::Skid, secs)) = self.plan.front() { Some(*secs) } else { None };
        let brake = if leap.is_none() && skids.is_none() && !self.hare { ((to - self.x).abs() / (26.0 * h.s)).clamp(0.4, 1.0) } else { 1.0 };
        // Nobody wants to wait for a cat that is leaving.
        let speed = speed * if self.leaving { 1.8 } else { 1.0 };
        // So does one that carries a belly.
        let speed = speed * self.needs.nimble() * h.s.max(0.5) * (0.3 + 0.7 * self.push) * (0.5 + ahead * 0.5).clamp(0.12, 1.0) * brake;
        // Past the point to jump from is as good as there.
        let there = left.abs() <= speed * dt + 1.0 || (leap.is_some() && left * way < 0.0);
        if !there {
            let d = left.signum() * speed * dt;
            self.x += d;
            self.faces = d.signum();
            // Short legs take more steps.
            self.stride += d.abs() / (stride * fit * h.s * self.shape.small());
            self.act(t.gait.act(), 1.0);
        } else if let Some((lx, ..)) = leap.filter(|l| self.y - l.1 > self.leap(w)) {
            // Paw over paw.
            self.faces = way;
            (self.body, self.t) = (Body::Climb { slip: f32::MIN, to: lx }, 0.0);
            self.act(Act::Climb, 1.0);
        } else if let Some((lx, ly, high)) = leap {
            self.faces = way;
            self.act(Act::Crouch, 1.0);
            self.body = Body::Ready {
                x: lx,
                y: ly,
                left: if high {
                    0.42
                } else if t.gait == Gait::Run {
                    0.05
                } else {
                    0.16
                },
            };
        } else if let Some(secs) = skids {
            self.trip = None;
            self.plan.pop_front();
            self.act(Act::Skid, secs);
        } else {
            self.trip = None;
            self.aloft = false;
            self.act(t.then, t.time);
            if matches!(t.then, Act::Swipe | Act::Box | Act::Nudge | Act::Pounce) {
                self.t = 0.0;
            }
            // Look into the screen, not out of it.
            let middle = w.room().map_or((w.left + w.right) / 2.0, |d| (d.x0 + d.x1) / 2.0);
            if let Some(x) = self.aim.take() {
                self.faces = if x < self.x { -1.0 } else { 1.0 };
            } else if self.plan.is_empty() && !matches!(t.then, Act::Swipe | Act::Pounce | Act::Box) {
                self.faces = if self.x > middle { -1.0 } else { 1.0 };
            }
        }
    }

    fn decide(&mut self, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        if self.low {
            self.rise = true;
            return;
        }
        if !self.asked && self.tend(w, g, h, s) {
            return;
        }
        let at = home(w, h);
        let away = self.out(w, h);
        let zest = match h.mood {
            Mood::Calm => 0.25,
            Mood::Normal => 1.0,
            Mood::Lively => 2.2,
        };
        if s.idle > 240.0 {
            // Nobody there. Time to sleep. Whoever sleeps already does not get up later only to say hello.
            self.napping |= self.awake();
            let how = self.dice.pick(&[(Act::Sleep, 3.0), (Act::Dream, 1.0), (Act::Upside, 0.6)]);
            match away {
                true => self.go(at, false, how, 60.0),
                false if !self.awake() => self.left = 60.0,
                false => self.act(how, 60.0),
            }
            return;
        }
        if self.asked {
            self.asked = false;
            if !self.set_up(w, g, h) {
                // No place for it.
                self.plan = skits::show(Act::Nudge, false).into();
                self.shows = true;
            }
            return;
        }
        if self.napping {
            self.napping = false;
            return self.scene(skits::HELLO, zest);
        }
        if !self.awake() {
            if self.temper.pants() {
                // It needs that now.
                self.left = 5.0;
                return;
            }
            if !self.slept(s) {
                return self.slumbers();
            }
            // First of all it stretches, then it washes, and then it wants to see and do something.
            self.itch = self.itch.min(14.0);
            self.alone = self.alone.min(45.0);
            return self.scene(skits::WAKE, zest);
        }
        match self.temper.feels() {
            Feels::Spent => return self.react(skits::WORN),
            _ if self.temper.pants() => return self.react(skits::RESTING),
            Feels::Fine => {}
            Feels::Furious => return self.avenge(w, g, h, s),
            _ => return self.react(skits::SULKING),
        }
        let room = w.room();
        if room.is_some() && !self.inside(w) {
            // It was carried out. Back in.
            self.go(at, true, Act::Sit, 4.0);
            return;
        }
        if self.itch <= 0.0 {
            self.itch = self.dice.between(40.0, 85.0);
            self.urge = Some(Urge::Wash);
            return self.scene(skits::CLEAN, zest);
        }
        if self.mind.drowsy() {
            // No games and no walks any more: home, and there it dozes until its eyes close.
            self.stops = 0;
            if away && room.is_none() {
                return self.go(at, false, Act::Yawn, 2.1);
            }
            return self.scene(skits::SLEEPY, zest);
        }
        if self.alone <= 0.0 {
            self.alone = match h.mood {
                Mood::Calm => self.dice.between(150.0, 300.0),
                Mood::Normal => self.dice.between(60.0, 130.0),
                Mood::Lively => self.dice.between(28.0, 65.0),
            };
            if room.is_some() {
                // There are other things to play with.
                self.alone *= 1.6;
            }
            let of = if room.is_none() && self.zooms() { skits::ZOOMIES } else { skits::SOLO };
            self.scene(of, zest);
            self.urge = Some(Urge::Play);
            let here = g[under(g, self.x)];
            if here.x1 - here.x0 < 170.0 * h.s && self.plan.iter().any(|s| matches!(s, Step::Go(..) | Step::Leap)) {
                // No room for that on a cushion. Down from it first.
                let middle = room.map_or((w.left + w.right) / 2.0, |d| (d.x0 + d.x1) / 2.0);
                let x = self.x + (middle - self.x).signum() * 130.0 * h.s;
                self.trip = Some(Trip { x, gait: Gait::Walk, then: Act::Stand, time: 0.05 });
                (self.aloft, self.aim) = (false, None);
            }
            return;
        }
        if self.mischief <= 0.0 && self.ware.is_none() && room.is_none() {
            let there = h.guests && s.idle < 60.0 && self.set_up(w, g, h);
            self.mischief = match h.mood {
                _ if !there => 20.0,
                Mood::Calm => self.dice.between(400.0, 800.0),
                Mood::Normal => self.dice.between(170.0, 380.0),
                Mood::Lively => self.dice.between(90.0, 200.0),
            };
            // Told off often enough it lets that be, mostly.
            self.mischief /= self.mind.fancy(Act::Nudge);
            if there {
                return;
            }
        }
        if self.shyness <= 0.0 && s.idle < 20.0 && self.mind.misses_you() {
            // The more it thinks of you, the sooner it is back.
            self.shyness = self.dice.between(240.0, 480.0)
                * match self.mind.bond.level() {
                    Level::Wary => 2.0,
                    Level::Used | Level::Trusts => 1.0,
                    Level::Clings => 0.6,
                    _ => 0.4,
                };
            self.urge = Some(Urge::Seek);
            return self.seek(w, g, h, s);
        }
        let isles: Vec<&Ground> = match room {
            Some(d) => g.iter().filter(|g| g.island && g.x0 >= d.x0 - 1.0 && g.x1 <= d.x1 + 1.0).collect(),
            None => g.iter().filter(|g| g.island && w.floor - g.y < REACH * w.k).collect(),
        };
        // What the cushion lies on is still one.
        let mut isles = isles;
        isles.dedup_by_key(|g| g.flat);
        if self.bored <= 0.0 {
            self.bored = match h.mood {
                Mood::Calm => self.dice.between(150.0, 320.0),
                Mood::Normal => self.dice.between(45.0, 110.0),
                Mood::Lively => self.dice.between(12.0, 35.0),
            };
            self.stops = 1 + self.dice.between(0.0, 3.0) as u32;
            if room.is_some() {
                // More to see here than on a bar.
                self.bored = self.bored.min(26.0) * 0.6;
                self.stops += 1;
            }
        }
        if self.stops > 0 {
            self.stops -= 1;
            if h.hides && self.hidden <= 0.0 && self.dice.roll() < 0.4 {
                let wholly = self.dice.roll() < 0.45;
                if self.hide(w, wholly) {
                    self.urge = Some(Urge::Stroll);
                    return;
                }
            }
            self.urge = Some(Urge::Stroll);
            if room.is_none() && w.deep() && self.dice.roll() < 0.42 {
                return self.scene(skits::BELOW, zest);
            }
            let gait = self.dice.pick(&[(Gait::Walk, 5.0), (Gait::Run, 2.2), (Gait::Trot, 2.0), (Gait::Hop, 0.7)]);
            let x = match room {
                Some(d) if self.dice.roll() < 0.88 => {
                    // To one of the things that stand here, close enough for the paws.
                    let floor = w.grounds();
                    // Some of it begins wherever it is.
                    let far = |spot: Spot, much: f32| if d.perch(spot).is_some_and(|p| !self.beyond(&p, w)) && self.perch != Some(spot) { much } else { 0.0 };
                    let rest = |p: Prop, much: f32| if d.loose[p as usize].is_some() { much } else { 0.0 };
                    let near = |x: Option<f32>, by: f32| x.map(|x| x - by * h.s);
                    let tree = |x: Option<f32>, much: f32| if x.is_some() { much } else { 0.0 };
                    let (of, x) = self.dice.pick(&[
                        ((skits::POST, near(d.post, 29.0)), tree(d.post, 1.0)),
                        ((skits::PANE, Some(d.pane)), 0.5),
                        ((skits::CHEST, Some(d.chest - 16.0 * h.s)), 0.5),
                        ((skits::BOB, near(d.bob, 30.0)), tree(d.bob, 0.9)),
                        ((skits::SILL, None), far(Spot::Sill, 1.6)),
                        ((skits::SHELF, None), far(Spot::Shelf, 1.4)),
                        ((skits::CLOSET, None), far(Spot::Closet, 1.6)),
                        ((skits::ROD, None), far(Spot::Rod, 0.8)),
                        ((skits::RUMMAGE, None), far(Spot::Chest, if self.ball.is_none() { 0.8 } else { 0.0 })),
                        ((skits::CARTON, None), far(Spot::Carton, 1.4)),
                        ((skits::POUF, None), far(Spot::Pouf, 1.4)),
                        ((skits::DOLL, None), rest(Prop::Doll, 1.2)),
                        ((skits::BALL, None), rest(Prop::Ball, 1.3)),
                    ]);
                    self.scene(of, zest);
                    let Some(x) = x else {
                        if self.perch.is_some() && !matches!(self.plan.front(), Some(Step::Mount(_))) {
                            // First down to where that is.
                            self.hop_down(home(w, h), w, h);
                        }
                        return;
                    };
                    // Not up on the tree to scratch it from below.
                    if of == skits::POST {
                        x.min(floor[under(&floor, d.chest)].x1 - 2.0 * h.s)
                    } else {
                        x
                    }
                }
                _ if isles.is_empty() => {
                    // Only a taskbar: go for a walk along it.
                    self.scene(skits::OUT, zest);
                    self.haunt(w)
                }
                _ => {
                    let i = isles[(self.dice.roll() * isles.len() as f32) as usize % isles.len()];
                    // Nothing to look over in a room.
                    let of = if room.is_none() && self.dice.roll() < 0.13 { skits::EDGE } else { skits::OUT };
                    self.scene(of, zest);
                    let x = self.dice.between(i.flat.0, i.flat.1);
                    i.seat(x, if room.is_some() { 20.0 } else { 40.0 } * h.s)
                }
            };
            // A long way is not one for a stroll.
            let gait = if gait == Gait::Walk && (x - self.x).abs() > 700.0 * h.s { Gait::Trot } else { gait };
            self.trip = Some(Trip { x, gait, then: Act::Stand, time: 0.05 });
            (self.aloft, self.aim) = (false, None);
            return;
        }
        if away {
            self.go(at, false, Act::Sit, 5.0);
            if let Some(t) = self.trip.as_mut().filter(|t| (t.x - self.x).abs() > 700.0 * h.s) {
                t.gait = Gait::Trot;
            }
            return;
        }
        // What it lacks is on its mind, also when it does not ask for it.
        let lacks = s.idle < 60.0 && (self.needs_you(Wish::Eat) || self.needs_you(Wish::Drink));
        if lacks && self.dice.roll() < 0.25 {
            return self.prowls(g, w, h);
        }
        let sleepy = if h.mood == Mood::Lively { 0.6 } else { 2.0 };
        let own = skits::QUIRKS[h.kind % skits::QUIRKS.len()].1;
        // A kitten has not been on the internet yet.
        let memes = if self.diary.kitten() { 0.0 } else { 1.0 };
        let of = self.dice.pick(&[(skits::IDLE, 9.0), (skits::CLEAN, 2.6), (skits::BED, sleepy * self.mind.bed()), (own, 2.2), (skits::MEMES, memes)]);
        self.scene(of, zest);
    }

    /// It misses you. So it goes to where your hand is, as near as it can get, and looks up.
    fn seek(&mut self, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        self.scene(skits::MISSING, 1.0);
        self.sought();
        if w.room().is_some() {
            // From in there you can see it well enough.
            return;
        }
        let edge = 40.0 * h.s;
        let x = s.pointer.0.clamp(w.left + edge, w.right - edge);
        let to = &g[under(g, x)];
        // Not onto a panel that stands there, and not for two steps.
        if w.floor - to.y < REACH * w.k && (x - self.x).abs() > 60.0 * h.s {
            self.stops = 0;
            let gait = if (x - self.x).abs() > 500.0 * h.s { Gait::Run } else { Gait::Trot };
            self.trip = Some(Trip { x: to.seat(x, edge), gait, then: Act::Stand, time: 0.05 });
            (self.aloft, self.aim) = (false, None);
        }
    }

    /// Now and then the pointer is too tempting.
    fn hunt(&mut self, dt: f32, w: &World, h: &Habits, s: &Sense) {
        // Nor while it waits for your hand to come and take what it has brought.
        if self.low || self.care.shows > 0.0 {
            return;
        }
        let (dx, dy) = (s.pointer.0 - self.x, s.pointer.1 - (self.y - 30.0 * h.s));
        let moving = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) > 1.0;
        let near = dx.abs() > 50.0 * h.s && dx.abs() < 330.0 * w.k && dy.abs() < 95.0 * w.k;
        let keen = match h.mood {
            Mood::Calm => 0.12,
            Mood::Normal => 0.45,
            Mood::Lively => 1.2,
        } * self.mind.keen()
            * self.mind.whims.pointer();
        // Something rushes by, right under its nose.
        let speed = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) / dt.max(0.001) / w.k;
        if !self.inside(w) && self.flinches(speed, dx, dy, h) {
            return;
        }
        if h.hunts && self.nerves <= 0.0 && self.awake() && speed > 4200.0 && dx.abs() < 85.0 * h.s && dy.abs() < 60.0 * h.s {
            self.nerves = self.dice.between(40.0, 100.0);
            self.puts_off();
            self.scene(skits::FRIGHT, 1.0);
            return;
        }
        if h.hunts
            && !self.inside(w)
            && near
            && moving
            && self.chase_rest <= 0.0
            // Something that goes round and round it is a game of its own.
            && self.hand.turns.abs() < 4.0
            && matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx | Act::Tilt | Act::Listen | Act::LookUp)
            && self.dice.roll() < keen * dt
        {
            self.chase_rest = self.dice.between(18.0, 45.0);
            self.puts_off();
            self.mind.whims.after_pointer();
            // Straight at it, or on tiptoe.
            let sly = dx.abs() < 190.0 * h.s && self.dice.roll() < 0.5;
            let then = self.dice.pick(&[(Act::Swipe, 3.0), (Act::Pounce, if sly { 5.0 } else { 1.0 }), (Act::Box, 0.3 * skits::UPRIGHT)]);
            self.scene(skits::LOST, 1.0);
            if self.dice.roll() < 0.5 {
                self.plan.clear();
            }
            self.trip = Some(Trip { x: s.pointer.0 - dx.signum() * 24.0 * h.s, gait: if sly { Gait::Sneak } else { Gait::Run }, then, time: 1.5 });
        }
    }

    /// Run after the toy that is out. False when there is nothing to run after.
    fn play(&mut self, w: &World, g: &[Ground], h: &Habits) -> bool {
        let Some(b) = self.ball else { return false };
        // It cannot any more, or it does not care for your toys. Only that green thing is still a fright.
        if b.kind != Toy::Cucumber && (self.temper.spent() || self.temper.feels() == Feels::Furious) {
            if self.trip.is_some() || matches!(self.act, Act::Crouch | Act::Eat | Act::Swipe) || self.grip > 0.0 {
                self.grip = 0.0;
                self.react(if self.temper.spent() { skits::WORN } else { skits::SULKING });
            }
            return false;
        }
        if !self.done && !self.cares(b) {
            return false;
        }
        if b.fun <= 0.0 && !self.done {
            self.done = true;
            self.mind.whims.warm(b.kind, 0.05);
            self.scene(skits::PLAYED, 1.0);
        }
        if b.fun <= 0.0 || self.act == Act::Purr || (self.act == Act::Stretch && self.left > 0.0) {
            return false;
        }
        self.game.on = true;
        if b.kind != Toy::Cucumber && self.lounges(b.kind) {
            return false;
        }
        if b.kind == Toy::Mouse && !b.held {
            return self.chase(w, g, h, b);
        }
        if self.grip > 0.0 && (self.left > 0.0 || !self.plan.is_empty()) {
            // It has the toy between its paws.
            let x = self.x + self.faces * 24.0 * h.s;
            if let Some(b) = self.ball.as_mut().filter(|b| !b.held) {
                (b.vx, b.rest) = ((x - b.x) * 6.0, 0.3);
            }
            return false;
        }
        if b.kind.led() {
            return self.stalk(w, h, b);
        }
        let d = b.x - self.x;
        let level = (b.y + b.radius() * h.s - self.y).abs() < 26.0 * h.s;
        let same = under(g, b.x) == under(g, self.x);
        if b.kind == Toy::Cucumber {
            // The edge of its cushion or of an island is no protection.
            return self.dread(w, h, b, level);
        }
        if b.held {
            // Watch it, ready to go.
            self.trip = None;
            self.faces = d.signum();
            let please = [Act::Plead, Act::LookUp, Act::Chatter, Act::Plead, Act::LookUp, Act::Beg][(self.clock / 2.6) as usize % 6];
            self.act(if d.abs() < 60.0 * h.s { please } else { Act::Crouch }, 0.5);
            return true;
        }
        if self.act == Act::Eat {
            if self.t > 2.6 {
                self.ball = None;
                self.mind.whims.snack();
                self.scene(skits::FED, 1.0);
                return false;
            }
            return true;
        }
        if d.abs() < 40.0 * h.s && level && same {
            self.trip = None;
            if b.kind == Toy::Fish {
                if b.vx.abs() < 40.0 * h.s {
                    self.faces = d.signum();
                    self.act(Act::Eat, 3.0);
                }
            } else if self.act != Act::Swipe && self.grip < -3.0 && b.vx.abs() < 260.0 * h.s && self.dice.roll() < 0.3 {
                // This time it does not let go at once.
                self.faces = d.signum();
                self.caught(b.kind);
                return false;
            } else if self.act != Act::Swipe {
                self.faces = d.signum();
                self.act(Act::Swipe, 0.5);
            } else if self.t > 0.12 {
                let (vx, vy) = (self.dice.between(170.0, 560.0), self.dice.between(120.0, 420.0));
                let way = if self.dice.roll() < 0.8 { self.faces } else { -self.faces };
                if let Some(b) = &mut self.ball {
                    (b.vx, b.vy) = (way * vx * h.s * 1.6, -vy * h.s * 1.6);
                }
                self.act(Act::Crouch, 0.35);
            }
        } else if self.act != Act::Crouch || self.t > 0.35 {
            let then = if b.kind == Toy::Fish { Act::Sit } else { Act::Crouch };
            self.go(b.x - d.signum() * 24.0 * h.s, self.brisk(b.kind), then, 0.3);
        }
        true
    }

    /// The mouse. Hard to get, and harder to keep.
    fn chase(&mut self, w: &World, g: &[Ground], h: &Habits, b: Ball) -> bool {
        let d = b.x - self.x;
        let near = d.abs() / h.s;
        let busy = self.left > 0.0 || !self.plan.is_empty();
        if self.grip > 0.0 {
            if busy && b.works.hold > 0.0 {
                // Between its paws it still runs.
                let x = self.x + self.faces * 24.0 * h.s;
                if let Some(b) = &mut self.ball {
                    b.vx = (x - b.x) * 12.0;
                }
            } else {
                self.slip(h);
            }
            return false;
        }
        if b.works.free > 0.0 && busy {
            return false;
        }
        let level = (b.y + b.radius() * h.s - self.y).abs() < 26.0 * h.s;
        let same = under(g, b.x) == under(g, self.x);
        if self.act == Act::Swipe && self.trip.is_none() {
            if self.t <= 0.12 {
                return true;
            }
            // A tired mouse is easier.
            let luck = self.dice.roll() * (0.45 + 0.55 * b.wound());
            let hit = near < 46.0 && level;
            let (way, fast, up) = (self.faces, self.dice.between(300.0, 560.0), self.dice.between(120.0, 260.0));
            let Some(b) = self.ball.as_mut() else { return false };
            if hit && luck < 0.11 {
                b.works.hold = self.dice.between(0.4, 1.3);
                self.caught(Toy::Mouse);
                return false;
            }
            if hit && luck < 0.46 {
                (b.vx, b.vy, b.way) = (way * fast * h.s, -up * h.s, way);
                b.works.reel(&mut self.dice);
            } else if hit {
                // It was there a moment ago.
                b.way = if self.dice.roll() < 0.6 { -way } else { way };
                (b.vx, b.vy) = (b.way * fast * 0.8 * h.s, -up * h.s);
                b.works.bolt(&mut self.dice);
            }
            self.act(Act::Crouch, 0.25);
        } else if near < 40.0 && level && same {
            self.trip = None;
            self.faces = if d == 0.0 { self.faces } else { d.signum() };
            self.act(Act::Swipe, 0.5);
        } else if (64.0..170.0).contains(&near) && level && same && self.breath <= 0.0 && self.perch.is_none() && self.awake() && self.brisk(b.kind) {
            self.breath = self.dice.between(0.7, 1.8);
            let to = b.x + b.vx * 0.2 - d.signum() * 16.0 * h.s;
            if self.dice.roll() < 0.55 && under(g, to) == under(g, self.x) && (to - self.x).abs() < 210.0 * h.s {
                // With all four paws, to where it should be by then.
                let long = if self.diary.kitten() { 0.3 } else { 0.38 };
                self.trip = None;
                self.faces = d.signum();
                self.body = Body::Air { vx: (to - self.x) / long, vy: -GRAVITY * w.k * long / 2.0 };
                self.act(Act::Jump, 0.0);
            }
        } else if self.act != Act::Crouch || self.t > 0.18 {
            let brisk = self.brisk(b.kind);
            self.go(b.x - d.signum() * 20.0 * h.s, true, Act::Crouch, 0.2);
            if let Some(t) = self.trip.as_mut().filter(|_| !brisk) {
                t.gait = Gait::Trot;
            }
        }
        true
    }
    /// Out between its paws, and gone.
    fn slip(&mut self, h: &Habits) {
        self.grip = 0.0;
        let way = if self.dice.roll() < 0.5 { self.faces } else { -self.faces };
        let (fast, up, free) = (self.dice.between(420.0, 600.0), self.dice.between(200.0, 340.0), self.dice.between(0.45, 1.0));
        if let Some(b) = &mut self.ball {
            (b.way, b.vx, b.vy) = (way, way * fast * h.s, -up * h.s);
            b.works.bolt(&mut self.dice);
            b.works.free = free;
            b.works.slips += 1;
        }
        self.mote(Bit::Star, (self.faces * 26.0, -20.0), (way * 40.0, -50.0), 8.0, 0.5, h);
        self.scene(skits::FUMBLED, 1.0);
    }

    /// That green thing. It has to go near it, and up in the air again, until it knows that it is only a vegetable.
    fn dread(&mut self, w: &World, h: &Habits, b: Ball, level: bool) -> bool {
        let d = b.x - self.x;
        let near = d.abs() / h.s;
        // Still in the middle of the fright.
        if !self.plan.is_empty() || (self.left > 0.0 && self.trip.is_none() && matches!(self.act, Act::Land | Act::Arch | Act::Hiss)) {
            if let Some(way) = self.horror().filter(|_| self.trip.is_none()) {
                // Whatever it does now, it does not take its eyes off it.
                self.faces = way;
            }
            return false;
        }
        if b.rest > 0.0 && !b.held {
            // It has not seen it yet.
            return true;
        }
        let comes = b.vx * d < 0.0 && b.vx.abs() > 60.0 * h.s;
        let new = b.scares == 0 && near < 170.0;
        let close = (comes || b.held) && near < 90.0;
        let about = (b.y - self.y).abs() < 120.0 * h.s;
        if self.act == Act::Startle && self.trip.is_none() {
            if self.t > 0.16 {
                self.shy_away(w, h, d);
            }
            return true;
        }
        if about && self.breath <= 0.0 && (new && level || close) {
            return self.startle(d);
        }
        if b.held {
            self.trip = None;
            self.faces = d.signum();
            self.act(if near < 150.0 { Act::Arch } else { Act::Crouch }, 0.0);
            return true;
        }
        if near > 56.0 || !level {
            if self.trip.is_none() {
                // Slowly, slowly.
                // Beside it on what it lies on: from below it would never get at it.
                let g = self.level(w);
                let on = g[under(&g, b.x)];
                let beside = [-1.0, 1.0].map(|side| b.x + side * d.signum() * 46.0 * h.s);
                let fits = |x: &f32| (w.left..w.right).contains(x) && (g[under(&g, *x)].y - on.y).abs() < 20.0 * h.s;
                let x = beside.into_iter().find(fits).unwrap_or(beside[0]);
                self.go(x, false, Act::Sniff, 1.7);
                // Its nose belongs to that thing, wherever the middle of the screen is.
                self.aim = Some(b.x);
                if let Some(t) = self.trip.as_mut().filter(|_| near < 260.0) {
                    t.gait = Gait::Sneak;
                }
            }
            return true;
        }
        if self.trip.is_some() || (self.act == Act::Sniff && self.left > 0.0) {
            return true;
        }
        self.faces = d.signum();
        if self.act == Act::Swipe {
            if self.t > 0.12 {
                let kick = self.dice.between(170.0, 330.0);
                let way = self.faces;
                if let Some(b) = &mut self.ball {
                    (b.vx, b.vy) = (way * kick * h.s * 1.6, -150.0 * h.s);
                    b.scares += 1;
                    if b.scares > 4 {
                        // Enough of it.
                        (b.fun, self.done) = (0.0, true);
                    }
                }
                match self.done {
                    true => self.scene(skits::UNIMPRESSED, 1.0),
                    false => self.act(Act::Crouch, 0.5),
                }
            }
        } else if b.scares < 2 && self.dice.roll() < 0.6 {
            // Did it move?
            self.startle(d);
        } else if self.act != Act::Crouch || self.t > 0.5 {
            self.act(Act::Swipe, 0.5);
        }
        true
    }
    fn startle(&mut self, d: f32) -> bool {
        (self.trip, self.faces) = (None, d.signum());
        self.act(Act::Startle, 0.4);
        self.t = 0.0;
        if let Some(b) = &mut self.ball {
            b.scares += 1;
        }
        true
    }
    /// Straight up, and away from what is at `d`; over it if there is no other way.
    fn shy_away(&mut self, w: &World, h: &Habits, d: f32) {
        let (left, right) = w.room().map_or((w.left, w.right), |d| (d.x0, d.x1));
        let edge = 24.0 * h.s;
        let away = self.x - d.signum() * 100.0 * h.s;
        let to = if (left + edge..right - edge).contains(&away) { away } else { (self.x + d + d.signum() * 90.0 * h.s).clamp(left + edge, right - edge) };
        let grav = GRAVITY * w.k;
        let high = (self.dice.between(80.0, 120.0) * h.s).min(self.leap(w));
        let vy = -(2.0 * grav * high).sqrt();
        self.breath = 2.2;
        self.nerves = self.nerves.max(20.0);
        self.puts_off();
        self.scene(skits::SPOOKED, 1.0);
        self.body = Body::Air { vx: (to - self.x) / (-2.0 * vy / grav), vy };
        self.act(Act::Arch, 0.0);
        self.mote(Bit::Drop, (d.signum() * 14.0, -70.0), (d.signum() * 22.0, -30.0), 9.0, 0.6, h);
    }

    /// Something dances on the end of your hand: get below it, and leap.
    fn stalk(&mut self, w: &World, h: &Habits, b: Ball) -> bool {
        if b.still > 7.0 {
            if !self.lost {
                self.lost = true;
                self.scene(skits::LOST, 1.0);
            }
            return false;
        }
        self.lost = false;
        let d = b.x - self.x;
        let up = (self.y - b.y) / h.s;
        let near = d.abs() / h.s;
        // From up there its paws reach a bit further.
        let most = (52.0 + self.leap(w) / h.s).min(250.0);
        if d.abs() > 6.0 {
            self.faces = if self.trip.is_none() { d.signum() } else { self.faces };
        }
        let paws = matches!(self.act, Act::Swipe | Act::Box | Act::Dig | Act::Rake);
        if paws && self.t < if self.act == Act::Swipe { 0.45 } else { 0.9 } && self.trip.is_none() {
            return true;
        }
        if near < 44.0 && up < 84.0 {
            self.trip = None;
            if paws || self.breath > 0.0 {
                self.act(Act::Crouch, 0.3);
            } else {
                self.breath = self.dice.between(0.5, 1.1);
                self.t = 0.0;
                // Up on its hind legs only for what is high.
                let a = match b.kind {
                    Toy::Laser => self.dice.pick(&[(Act::Swipe, 2.0), (Act::Dig, 0.6), (Act::Rake, 0.6)]),
                    _ => self.dice.pick(&[(Act::Swipe, 3.0), (Act::Box, if up > 55.0 { 1.0 } else { skits::UPRIGHT })]),
                };
                self.act(a, 0.9);
                self.bat(h);
                if b.kind == Toy::Laser && self.futile() {
                    return false;
                }
            }
        } else if near < 95.0 && (84.0..most).contains(&up) {
            self.trip = None;
            if self.breath > 0.0 {
                self.act(Act::Crouch, 0.3);
            } else if self.act != Act::Crouch {
                self.act(Act::Crouch, 0.4);
            } else if self.t > 0.3 {
                // High enough for the paws, and there in the moment it hangs in the air.
                let rise = ((up - 52.0) * h.s).max(20.0);
                let grav = GRAVITY * w.k;
                let vy = -(2.0 * grav * rise).sqrt();
                self.breath = self.dice.between(0.9, 1.7);
                self.body = Body::Air { vx: d / (-vy / grav).max(0.1) * 0.9, vy };
                self.act(Act::Jump, 0.0);
            }
        } else if near >= 44.0 {
            self.go(b.x - d.signum() * 26.0 * h.s, near > 130.0 && self.brisk(b.kind), Act::Crouch, 0.4);
        } else {
            // Out of reach. It can only stare.
            self.trip = None;
            self.act(Act::Sit, 0.5);
        }
        true
    }
    /// A paw hits what hangs there.
    fn bat(&mut self, h: &Habits) {
        let (way, kick) = (self.faces, self.dice.between(260.0, 480.0));
        if let Some(b) = self.ball.as_mut().filter(|b| b.kind == Toy::Feather) {
            b.vx += way * kick * h.s;
            b.vy -= kick * 0.6 * h.s;
        }
        self.mote(Bit::Star, (way * 34.0, -62.0), (way * 30.0, -26.0), 8.0, 0.5, h);
    }

    fn roll_ball(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        let paws = matches!(self.body, Body::Air { .. }).then_some((self.x + self.faces * 18.0 * h.s, self.y - 62.0 * h.s));
        // How far away the cat is, if it comes for the mouse.
        let rushes = match self.body {
            Body::Air { .. } => true,
            _ => self.act == Act::Swipe || self.trip.as_ref().is_some_and(|t| t.gait == Gait::Run),
        };
        let (cx, cy) = (self.x, self.y);
        let Some(b) = &mut self.ball else { return };
        b.age = if b.held { 0.0 } else { b.age + dt };
        if b.age >= STAYS || b.idle >= IDLES {
            return self.put_away();
        }
        let (left, right) = w.room().map_or((w.left, w.right), |d| (d.x0, d.x1));
        let r = b.radius() * h.s;
        if b.kind.led() {
            let to = (s.pointer.0.clamp(left + r, right - r), s.pointer.1);
            let low = g[under(g, b.x)].y - r * 0.6;
            let was = (b.x, b.y);
            if b.kind == Toy::Laser {
                (b.x, b.y) = (to.0, to.1.clamp(low - 230.0 * w.k, low + r * 0.4));
            } else {
                // Hangs below the hand on a string that gives.
                let to = (to.0, (to.1 + 46.0 * w.k).clamp(low - 230.0 * w.k, low));
                let n = 4.0;
                for _ in 0..4 {
                    b.vx += ((to.0 - b.x) * 130.0 - b.vx * 7.0) * dt / n;
                    b.vy += ((to.1 - b.y) * 130.0 - b.vy * 7.0) * dt / n;
                    b.x += b.vx * dt / n;
                    b.y = (b.y + b.vy * dt / n).min(low);
                }
                b.roll = (b.vx * 0.0011 / h.s).clamp(-0.9, 0.9);
            }
            b.still = if (b.x - was.0).hypot(b.y - was.1) > 0.6 { 0.0 } else { b.still + dt };
            // The toy does not get higher than that, and a hand up there does something else.
            let far = s.pointer.1 < low - 330.0 * w.k;
            b.idle = if far || b.still > 0.0 { b.idle + dt } else { 0.0 };
            b.fun = 40.0;
            // Hit in the middle of a leap.
            if self.breath > 0.0 && paws.is_some_and(|p| (p.0 - b.x).hypot(p.1 - b.y) < 26.0 * h.s) && self.struck <= 0.0 {
                self.struck = 0.6;
                self.bat(h);
            }
            return;
        }
        b.fun -= dt;
        if b.held {
            return;
        }
        b.vy += GRAVITY * 0.8 * w.k * dt;
        let x = b.x + b.vx * dt;
        let here = g[under(g, b.x)].y;
        let there = g[under(g, x)].y;
        if x < left + r || x > right - r || (there < here && b.y + r > there + 4.0) {
            b.vx *= -0.6;
            b.way = -b.way;
        } else {
            b.x = x;
        }
        b.y += b.vy * dt;
        let y = g[under(g, b.x)].y - r;
        let down = b.y >= y;
        if down {
            let spring = if b.kind == Toy::Yarn { 0.48 } else { 0.22 };
            b.y = y;
            b.vy = if b.vy > 90.0 * w.k { -b.vy * spring } else { 0.0 };
            b.vx *= (-dt * if matches!(b.kind, Toy::Fish | Toy::Cucumber) { 5.0 } else { 1.3 }).exp();
            if b.vx.abs() < 7.0 {
                b.vx = 0.0;
            }
        }
        b.x = b.x.clamp(left + r, right - r);
        b.rest -= dt;
        match b.kind {
            Toy::Mouse => {
                let wound = b.wound();
                let cat = ((cx - b.x) / h.s, (cy - b.y - r) / h.s);
                let cat = (rushes && cat.1.abs() < 70.0).then_some(cat.0);
                let (speed, pull, leap) = b.works.step(dt, wound, down, cat, &mut b.way, &mut self.dice);
                if down {
                    b.vx += (b.way * speed * h.s - b.vx) * (1.0 - (-dt * pull).exp());
                }
                if leap > 0.0 {
                    b.vy = -leap * h.s;
                }
                let nose = if down { 0.0 } else { (-b.vy / h.s * 0.0016).clamp(-0.5, 0.5) };
                b.roll += (nose - b.roll) * (1.0 - (-dt * 18.0).exp());
                b.roll = if b.works.hold > 0.0 || down { b.works.shiver(wound) } else { b.roll };
            }
            Toy::Fish | Toy::Cucumber => b.roll = if down { level(b.roll) * (-dt * 10.0).exp() } else { b.roll + b.vx * dt / r * 0.5 },
            _ => b.roll += b.vx * dt / r,
        }
    }
    /// Nobody can see it: its time goes by all the same.
    pub(super) fn lies(&mut self, dt: f32) {
        if let Some(b) = self.ball.as_mut().filter(|b| !b.held) {
            b.age += dt;
        }
        self.ball.take_if(|b| b.age >= STAYS);
    }
    /// Its time is over, or you have clicked it away. In the middle of the game the cat wonders where it is.
    pub fn put_away(&mut self) {
        let Some(b) = self.ball.take() else { return };
        let plays = b.fun > 0.0 && self.game.off != Some(b.kind) && !self.done && !self.lost && !self.temper.spent() && self.temper.feels() != Feels::Furious;
        if plays && self.plan.is_empty() && self.awake() && !self.held() && !self.leaving {
            self.scene(skits::LOST, 1.0);
        }
    }
    /// The hand holds the yarn.
    pub fn hold_ball(&mut self, x: f32, y: f32, dt: f32, w: &World) {
        let fun = self.ball.map_or(0.0, |b| self.fun(b.kind));
        if let Some(b) = &mut self.ball {
            let (x, y) = (x.clamp(w.left + 8.0, w.right - 8.0), y.clamp(w.top, w.bottom));
            let dt = dt.max(0.004);
            let k = 1.0 - (-dt * 20.0).exp();
            b.vx += ((x - b.x) / dt - b.vx) * k;
            b.vy += ((y - b.y) / dt - b.vy) * k;
            b.roll += (x - b.x) * 0.03;
            if !b.held {
                // In your hand it is something new again, unless it knows it all too well.
                b.scares = self.game.knew;
                self.game.offered = true;
                b.works = Works::new(b.way);
            }
            (b.x, b.y, b.held, b.fun) = (x, y, true, fun);
            (self.done, self.grip) = (false, 0.0);
        }
    }
    pub fn throw_ball(&mut self, h: &Habits) {
        self.wake();
        if let Some(b) = &mut self.ball {
            let most = 1900.0 * h.s.max(0.6);
            b.held = false;
            b.vx = b.vx.clamp(-most, most);
            b.vy = b.vy.clamp(-most, most);
        }
    }

    /// What your hand does besides stroking: it holds, waits, and goes round.
    fn feel(&mut self, dt: f32, h: &Habits, s: &Sense) {
        let hand = &mut self.hand;
        hand.twice -= dt;
        hand.nosy -= dt;
        hand.enough -= dt;
        hand.brush = (hand.brush - dt * 0.8).max(0.0);
        hand.turns -= hand.turns.signum() * (dt * 1.1).min(hand.turns.abs());
        hand.work = if s.idle > 180.0 { 0.0 } else { hand.work + dt };
        if self.act != Act::Purr {
            hand.fond = (hand.fond - dt * 0.5).max(0.0);
        }
        if let Body::Held { vx, vy } = self.body {
            let gentle = vx.hypot(vy) < 260.0 * h.s && self.shakes < 1.5;
            if gentle {
                self.temper.calm(dt * 0.08);
            }
            // It has to calm down before it can enjoy that.
            let gentle = gentle && !self.temper.bristles();
            hand.snug = if gentle { hand.snug + dt } else { (hand.snug - dt * 3.0).max(0.0) };
            return;
        }
        hand.snug = 0.0;
        // Along the fur or against it, and how quickly.
        let (px, py) = ((s.pointer.0 - self.x) / h.s, (s.pointer.1 - self.y) / h.s);
        let way = (s.pointer.0 - self.pointer.0) / h.s;
        let on = self.below_hand(px, py);
        let hand = &mut self.hand;
        let fair = on && self.body == Body::Rest && !self.low && !self.hushed && !self.leaving && hand.enough <= 0.0;
        let fair = fair && matches!(self.act, Act::Purr | Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx | Act::Chin | Act::Proud | Act::Blep | Act::Tilt | Act::Listen);
        if fair && !self.ball.is_some_and(|b| b.kind.led()) {
            hand.against = (hand.against + (way * self.faces).clamp(-30.0, 30.0)).max(0.0);
            let quick = way.abs() / dt.max(0.001) > 520.0;
            hand.spark = (hand.spark + if quick { dt } else { -dt * 0.6 }).max(0.0);
        }
        hand.against = (hand.against - dt * 18.0).max(0.0);
        if !fair {
            hand.spark = (hand.spark - dt).max(0.0);
        }
        let calm = matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx | Act::Tilt | Act::Listen | Act::LookUp | Act::Blep | Act::Chin | Act::Proud);
        if !calm
            || self.shows
            || self.temper.moody()
            || self.low
            || self.leaving
            || self.body != Body::Rest
            || self.trip.is_some()
            || self.ball.is_some()
            || self.guest.is_some()
            || self.ware.as_ref().is_some_and(Item::whole)
        {
            (hand.still, hand.at) = (0.0, None);
            return;
        }
        let (dx, dy) = ((s.pointer.0 - self.x) / h.s, (s.pointer.1 - self.y) / h.s);
        let moved = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) / h.s;
        // A finger in front of its nose.
        let form = self.shape.fitted();
        let nose = ((form.head_x + 10.0) * self.face, form.head_y + 4.0);
        let there = (dx - nose.0).hypot(dy - nose.1) < 18.0 && moved < 0.3 && s.idle < 20.0;
        hand.still = if there { hand.still + dt } else { 0.0 };
        // Round and round.
        let far = dx.hypot(dy + 42.0);
        if !(36.0..320.0).contains(&far) {
            hand.at = None;
        } else if moved > 0.0 {
            let at = (dy + 42.0).atan2(dx);
            hand.turns += hand.at.map_or(0.0, |was| round(was, at));
            hand.at = Some(at);
        }
        if hand.turns.abs() > 2.2 * TAU {
            hand.turns = 0.0;
            self.puts_off();
            self.scene(skits::GIDDY, 1.0);
        } else if hand.still > 1.2 && hand.nosy <= 0.0 {
            hand.nosy = self.dice.between(20.0, 40.0);
            self.puts_off();
            self.scene(skits::FINGER, 1.0);
        } else if hand.work > WORK && s.idle < 20.0 {
            hand.work = 0.0;
            self.says = Some((14, -1.0));
            self.puts_off();
            self.scene(skits::PAUSE, 1.0);
        }
    }

    /// Eyes, and the hand on its fur.
    fn senses(&mut self, dt: f32, h: &Habits, s: &Sense) {
        let (dx, dy) = ((s.pointer.0 - self.x) / h.s, (s.pointer.1 - self.y) / h.s);
        let moved = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) / h.s;
        self.pointer = s.pointer;
        let on = self.below_hand(dx, dy);
        let on = on && !self.low && !self.ball.is_some_and(|b| b.kind.led());
        self.hushed &= on;
        self.petted = if on && !self.hushed && self.body == Body::Rest { (self.petted + moved.min(30.0) / 170.0).min(1.6) } else { self.petted };
        // It feels a slow hand, too, as long as that goes on.
        self.hand.goes = if on && moved > 0.0 { 0.12 } else { self.hand.goes - dt };
        self.petted = (self.petted + if on && self.hand.goes > 0.0 { dt * 0.1 } else { dt * -0.55 }).clamp(0.0, 1.6);
        // Look at the pointer, if it is near.
        let far = dx.hypot(dy + 55.0);
        let watching = matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx | Act::Beg | Act::Peek | Act::Crouch | Act::Dangle);
        // In the middle of a scene it knows itself where to look.
        let turns = matches!(self.plan.front(), Some(Step::Turn | Step::Eye | Step::Shun | Step::You | Step::Away | Step::Go(..) | Step::Leap));
        let guest = self.guest.as_ref().filter(|v| self.seen > 0.0 && !v.off).map(|v| v.target(self.x));
        let to = if let Some((x, y)) = guest.filter(|_| watching) {
            // Nobody is as interesting as that.
            (((x - self.x) / h.s * self.faces / 90.0).clamp(-0.55, 1.0), (((y - self.y) / h.s + 55.0) / 90.0).clamp(-1.0, 1.0))
        } else if watching && far < 520.0 && s.idle < 8.0 {
            if self.trip.is_none() && self.body == Body::Rest && dx.abs() > 45.0 && matches!(self.act, Act::Sit | Act::Stand) && self.horror().is_none() && !turns {
                self.faces = dx.signum();
            }
            ((dx * self.faces / 90.0).clamp(-0.55, 1.0), ((dy + 55.0) / 90.0).clamp(-1.0, 1.0))
        } else {
            (f32::NAN, f32::NAN)
        };
        let k = 1.0 - (-dt * 9.0).exp();
        let own = self.stance();
        let (tx, ty) = if to.0.is_nan() { (own.turn, own.nod) } else { to };
        self.glance = (tx - self.gaze.0).abs() + (ty - self.gaze.1).abs();
        self.gaze.0 += (tx - self.gaze.0) * k;
        self.gaze.1 += (ty - self.gaze.1) * k;
        self.blink -= dt;
        if self.blink < BLINK.0 - BLINK.1 {
            self.blink = self.dice.between(1.6, 5.5);
        }
    }

    /// The body flows into what it is doing.
    fn form(&mut self, dt: f32, h: &Habits, s: &Sense) {
        let k = |speed: f32| 1.0 - (-dt * speed).exp();
        let lands = self.act == Act::Land && self.impact > 0.0;
        let mut to = match self.act {
            Act::Fall => falling(self.t, self.near),
            Act::Land if lands => landing(self.t, self.impact, (self.slide.abs() / 420.0).min(1.0)),
            _ => self.stance(),
        };
        if self.act != Act::Fall {
            self.twist = (self.twist - dt * 14.0).max(0.0);
        }
        // Fur is up in no time, and takes a while to lie down again. Only a good shake is quicker.
        if to.puff < self.shape.puff && self.act != Act::Shake {
            to.puff = self.shape.puff;
            self.shape.puff = (self.shape.puff - dt * 0.4).max(0.0);
        }
        // Once round is back where it was.
        self.shape.spin = to.spin - round(self.shape.spin, to.spin);
        self.shape.roll = to.roll - round(self.shape.roll, to.roll);
        self.shape.flip = to.flip - round(self.shape.flip, to.flip);
        let quick = if matches!(self.body, Body::Air { .. }) { 12.0 } else { 34.0 };
        self.hand.thrown = (self.hand.thrown - dt * quick).max(0.0);
        // Once it walks, the paws are exactly where the ground is.
        let walks = matches!(self.act, Act::Walk | Act::Run | Act::Trot | Act::Sneak | Act::Hop);
        self.shape = self.shape.toward(
            &to,
            k(if walks {
                14.0 + 900.0 * self.t * self.t
            } else if lands {
                45.0
            } else {
                self.act.haste()
            }),
        );
        (self.shape.turn, self.shape.nod) = self.gaze;
        self.shape.young = self.diary.young();
        // Straight at you, or along the bar.
        let to = if self.fronts(h, s) { 0.0 } else { self.faces };
        self.face += (to - self.face) * k(9.0);
        let lean = match self.body {
            Body::Air { vx, vy } if self.act == Act::Jump => (vy / vx.abs().max(260.0)).atan().clamp(-0.85, 0.7),
            // Up with the front, and then down with it.
            Body::Behind => self.nook.and_then(|n| n.dive).map_or(0.0, |t| match t - GATHERS {
                u if u < 0.0 => 0.0,
                u if u < 0.1 => -0.45,
                // Bye!
                _ if self.nook.is_some_and(|n| self.y > n.top + 45.0 * h.s) => 1.35 + (t * 17.0).sin() * 0.4,
                _ => 1.35,
            }),
            _ => 0.0,
        };
        self.rot += round(self.rot, lean) * k(14.0);
        self.swing *= (-dt * 5.0).exp();
        if self.held() {
            // It struggles, unless it has no strength for that.
            let fights = if self.temper.bristles() { (self.clock * 21.0).sin() * 0.16 * (0.6 + 0.4 * (self.clock * 2.3).sin()) } else { 0.0 };
            self.rot = self.swing.clamp(-0.9, 0.9) * self.faces + (self.clock * 4.0).sin() * 0.03 + fights;
            if let Some(at) = self.hand.grip {
                (self.x, self.y) = self.hangs(at, h);
            }
        }
        if self.held() && self.dizzy() {
            self.shape.dizzy = 1.0;
        } else if self.act != Act::Flat {
            self.shape.dizzy = 0.0;
        }
    }
    /// The pose to paint: blinking and leaning are added on top.
    pub fn picture(&self) -> Pose {
        let mut p = self.shape;
        if !matches!(self.act, Act::Flat | Act::Purr) {
            self.temper.show(&mut p, self.clock);
            if self.awake() {
                self.mind.droop(&mut p, self.clock);
            }
        }
        p.rot += self.rot;
        if self.hand.thrown > 0.0 {
            p.flip += self.hand.thrown - TAU;
        }
        if self.twist > 0.0 {
            p.roll += 2.75 * self.twist * self.twist * (3.0 - 2.0 * self.twist);
        }
        if self.held() && self.hand.snug > SNUG && !self.dizzy() {
            (p.eye, p.glad, p.mouth) = (0.0, 1.0, 0.0);
        }
        if self.blink < BLINK.0 && p.eye > 0.3 {
            // Down quickly, shut for a moment, and up again more slowly.
            let t = (BLINK.0 - self.blink) / BLINK.1;
            let shut = (t / 0.3).min((1.0 - t) / 0.45).clamp(0.0, 1.0);
            p.eye *= 1.0 - shut;
            p.glad += (0.15 - p.glad) * shut;
        }
        p
    }

    fn mote(&mut self, kind: Bit, at: (f32, f32), v: (f32, f32), size: f32, life: f32, h: &Habits) {
        let s = h.s;
        // It is not as far up to the head of a kitten.
        let low = 1.0 - 0.25 * self.shape.young;
        self.motes.push(Mote { kind, x: self.x + at.0 * low * s, y: self.y + at.1 * low * s, vx: v.0 * s, vy: v.1 * s, size, age: 0.0, life });
    }
    /// Now and then it just says something, for no reason at all.
    fn call(&mut self, dt: f32, h: &Habits, s: &Sense) {
        self.quiet -= dt;
        let alone = self.trip.is_none() && self.plan.is_empty() && self.ball.is_none() && self.guest.is_none() && self.ware.is_none();
        let calm = self.body == Body::Rest && matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx);
        if self.quiet > 0.0 || !alone || !calm || self.says.is_some() || self.leaving || self.errs() || self.still || self.shows || self.upset {
            return;
        }
        let often = match h.mood {
            Mood::Calm => 1.6,
            Mood::Normal => 1.0,
            Mood::Lively => 0.6,
        };
        self.quiet = self.dice.between(70.0, 200.0) * often * if s.night { 2.0 } else { 1.0 };
        self.t = 0.0;
        self.act(Act::Meow, 1.5);
        // Now and then a longer one.
        let word = if self.dice.roll() < 0.25 { self.cry(&[(words::SING, 1.0)]) } else { self.cry(&words::CALLS) };
        self.says = Some((word, 0.0));
    }
    /// A word for what goes on for a while, once.
    fn hum(&mut self) {
        let word = match self.act {
            Act::Purr => words::PURR,
            Act::Eat => words::CRUNCH,
            _ => return self.hummed = None,
        };
        if self.hummed.replace(word) != Some(word) && self.says.is_none() {
            self.says = Some((word, 0.0));
        }
    }
    fn air(&mut self, dt: f32, h: &Habits) {
        for m in &mut self.motes {
            m.age += dt;
            m.x += m.vx * dt;
            m.y += m.vy * dt;
        }
        self.motes.retain(|m| m.age < m.life);
        if let Some(v) = &mut self.veil {
            v.pull = ((self.y - v.line) / (18.0 * h.s)).clamp(0.0, 1.0);
        }
        self.hum();
        if let Some((_, age)) = &mut self.says {
            *age += dt;
            if *age > 1.5 {
                self.says = None;
            }
        }
        self.puff -= dt;
        if self.puff > 0.0 {
            return;
        }
        let wide = self.dice.between(-1.0, 1.0);
        let head = self.shape.head_x * self.face * 0.8;
        match self.act {
            Act::Sleep | Act::Upside | Act::Dream if self.t > 1.5 => {
                self.puff = 1.5;
                self.mote(Bit::Z, (head + 16.0 * self.faces, -40.0), (7.0 * self.faces, -15.0), self.t.sin().abs() * 3.0 + 7.0, 2.4, h);
            }
            Act::Climb => {
                self.puff = 0.22;
                self.mote(Bit::Dust, (wide * 14.0, -64.0), (wide * 14.0, 26.0), 3.5, 0.4, h);
            }
            Act::Purr => {
                self.puff = 0.45;
                let up = self.shape.head_y - 29.0;
                self.mote(Bit::Heart, (head + wide * 22.0, up), (wide * 8.0, -20.0), 11.0, 1.2, h);
            }
            Act::Flat => {
                self.puff = 0.35;
                self.mote(Bit::Star, (head + wide * 24.0, -38.0), (wide * 14.0, -14.0), 11.0, 0.9, h);
            }
            Act::Blink | Act::Rub | Act::Belly => {
                self.puff = 1.1;
                self.mote(Bit::Heart, (head + wide * 20.0, if self.act == Act::Belly { -44.0 } else { -84.0 }), (wide * 7.0, -18.0), 9.0, 1.3, h);
            }
            Act::Dangle if self.hand.snug > SNUG => {
                self.puff = 0.6;
                self.mote(Bit::Heart, (wide * 24.0, -90.0), (wide * 8.0, -18.0), 10.0, 1.2, h);
            }
            Act::Fluff if self.t < 1.2 => {
                self.puff = 0.16;
                self.mote(Bit::Star, (wide * 30.0, -40.0 - wide.abs() * 20.0), (wide * 34.0, -16.0), 6.5, 0.4, h);
            }
            Act::Cry if self.t > 0.7 => {
                // What runs down its cheeks has to go somewhere.
                self.puff = 0.3;
                self.mote(Bit::Drop, (head + wide.signum() * 15.0, -38.0), (wide.signum() * 9.0, 44.0), 6.0, 0.55, h);
            }
            Act::Dance | Act::Sing | Act::Vibe | Act::Bongo => {
                self.puff = 0.5;
                self.mote(Bit::Note, (wide.signum() * 26.0 + wide * 8.0, -66.0), (wide * 12.0, -22.0), 13.0, 1.3, h);
            }
            Act::Sulk | Act::Hiss | Act::Arch if self.t > 0.3 => {
                self.puff = if self.act == Act::Sulk { 2.2 } else { 0.8 };
                self.mote(Bit::Huff, (head + self.faces * 17.0, -82.0), (0.0, -5.0), 11.0, 0.9, h);
            }
            Act::Startle if self.t < 0.3 => {
                self.puff = 0.12;
                self.mote(Bit::Drop, (head + wide * 24.0, -76.0), (wide * 46.0, -34.0), 7.0, 0.5, h);
            }
            Act::Flip if (0.84..0.95).contains(&(self.t % 2.1)) => {
                self.puff = 0.04;
                self.mote(Bit::Dust, (wide * 24.0, -3.0), (wide * 32.0, -5.0), 5.5, 0.45, h);
            }
            Act::Land if self.slide.abs() > 60.0 => {
                self.puff = 0.03;
                self.mote(Bit::Dust, (self.faces * (20.0 + wide * 9.0), -2.0), (self.faces * 46.0, -13.0 + wide * 8.0), 6.0, 0.4, h);
            }
            Act::Skid if self.t < 0.6 => {
                self.puff = 0.05;
                self.mote(Bit::Dust, (self.faces * (18.0 + wide * 8.0), -2.0), (self.faces * 50.0, -12.0 + wide * 8.0), 6.0, 0.4, h);
            }
            Act::Catch => {
                self.puff = 0.03;
                if let Some((x, y)) = fly(self.t) {
                    self.mote(Bit::Dust, (x * self.faces, y), (0.0, 0.0), 3.2, 0.12, h);
                }
            }
            // Those drops are water.
            Act::Drink if !self.laps() => {
                self.puff = 0.55;
                self.mote(Bit::Drop, (self.faces * 27.0, -14.0), (wide * 26.0, -16.0), 5.0, 0.4, h);
            }
            Act::Sneeze if (0.85..1.0).contains(&self.t) => {
                self.puff = 0.05;
                self.mote(Bit::Dust, (self.faces * 28.0, -36.0), (self.faces * 70.0, wide * 22.0), 5.0, 0.45, h);
            }
            Act::Dig | Act::Rake | Act::Claw => {
                self.puff = 0.2;
                let up = if self.act == Act::Claw { -58.0 } else { -3.0 };
                self.mote(Bit::Dust, (self.faces * 24.0, up), (-self.faces * 34.0 + wide * 12.0, -16.0), 4.0, 0.45, h);
            }
            Act::Run if self.body == Body::Rest => {
                self.puff = 0.16;
                self.mote(Bit::Dust, (-24.0 * self.faces, -2.0), (-20.0 * self.faces, -6.0), 4.5, 0.4, h);
            }
            Act::Tap if self.hare && self.t % 2.4 < 1.65 && (THUMP..THUMP + 0.1).contains(&(self.t % 2.4 % 0.55)) => {
                self.puff = 0.04;
                self.mote(Bit::Dust, (-6.0 * self.faces + wide * 12.0, -2.0), (wide * 34.0, -6.0), 5.0, 0.4, h);
            }
            _ if self.temper.pants() && self.awake() && self.body == Body::Rest => {
                self.puff = 0.9;
                self.mote(Bit::Drop, (head + wide.signum() * 17.0, self.shape.head_y - 14.0), (wide.signum() * 16.0, -12.0), 5.5, 0.6, h);
            }
            Act::Dangle | Act::Sit | Act::Stand | Act::Grumpy | Act::SideEye | Act::Tap if self.temper.bristles() => {
                self.puff = 1.6;
                self.mote(Bit::Huff, (head + self.faces * 17.0, self.shape.head_y - 26.0), (0.0, -5.0), 11.0, 0.9, h);
            }
            _ => self.puff = 0.2,
        }
    }
}

/// Its own corner, or the cushion while there is one. With islands it is the flat end of the last one on that side, however
/// far from the corner that is: at the bottom of the screen it would sit in front of other windows.
pub fn home(w: &World, h: &Habits) -> f32 {
    if let Some(d) = w.room() {
        return d.bed;
    }
    if let Some(n) = w.nest {
        return n.x;
    }
    // As far as it reaches when it sleeps on its back.
    let half = 56.0 * h.s;
    let corner = if h.home_right { w.right } else { w.left };
    let g = w.grounds();
    let wide = |g: &&Ground| g.flat.1 - g.flat.0;
    let isles = || g.iter().filter(|g| g.island);
    let last = isles().filter(|g| wide(g) >= 2.0 * half).min_by(|a, b| (a.seat(corner, half) - corner).abs().total_cmp(&(b.seat(corner, half) - corner).abs()));
    match last.or_else(|| isles().max_by(|a, b| wide(a).total_cmp(&wide(b)))) {
        // Not over the side of the screen either.
        Some(g) => g.seat(corner, half).clamp(w.left + half, w.right - half),
        None => side(w, h, half),
    }
}
/// So far from its side of the screen.
fn side(w: &World, h: &Habits, far: f32) -> f32 {
    if h.home_right {
        w.right - far
    } else {
        w.left + far
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bond::Bond;
    use crate::world::{sample, Island};
    use std::collections::HashSet;

    const H: Habits = Habits { s: 0.8, home_right: true, mood: Mood::Lively, hunts: true, kind: 1, guests: false, hides: true };
    const FAR: Sense = Sense { pointer: (300.0, 200.0), idle: 0.0, night: false };

    fn run(c: &mut Cat, w: &World, h: &Habits, s: &Sense, secs: f32, mut look: impl FnMut(&Cat)) {
        for _ in 0..(secs * 60.0) as usize {
            c.step(1.0 / 60.0, w, h, s);
            look(c);
        }
    }

    #[test]
    fn it_sits_in_its_corner() {
        let w = sample();
        let c = Cat::new(&w, &H, 1);
        assert_eq!((c.x, c.y, c.act), (1178.0 - 56.0 * H.s, 1032.0, Act::Sit));
        let left = Habits { home_right: false, ..H };
        assert_eq!(Cat::new(&w, &left, 1).x, 332.0 + 56.0 * H.s);
    }
    #[test]
    fn it_visits_islands_and_comes_back() {
        let w = sample();
        for seed in 1..12 {
            let mut c = Cat::new(&w, &H, seed * 7919);
            let (mut on, mut back, mut touched) = (0, false, 0);
            run(&mut c, &w, &H, &FAR, 240.0, |c| {
                let g = w.grounds();
                let here = g[under(&g, c.x)];
                if c.body == Body::Rest && !c.low {
                    on += (here.island && (c.y - here.y).abs() < 1.5) as u32;
                    back |= on > 0 && !c.out(&w, &H);
                    assert!((c.y - here.y).abs() < 14.0, "seed {seed}: in the air at {} {}", c.x, c.y);
                }
                assert!(c.x > 0.0 && c.x < 1920.0 && c.y < w.floor + 1.0 && c.y > 700.0, "seed {seed}: {} {}", c.x, c.y);
            });
            touched += c.events.len();
            assert!(on > 60 && back && touched > 0, "seed {seed}: {on} {back} {touched}");
        }
    }
    #[test]
    fn it_walks_in_front_of_the_bar_and_climbs_up_again() {
        // On islands, and on a plain taskbar.
        for w in [sample(), World { islands: vec![], floor: 1020.0, ..sample() }] {
            let (mut below, mut climbed, mut leapt, mut slipped) = (0, 0, 0, 0);
            for seed in 1..9 {
                let mut c = Cat::new(&w, &H, seed * 7919);
                let (mut was, mut low) = (Act::Sit, 0.0);
                run(&mut c, &w, &H, &FAR, 300.0, |c| {
                    below += (c.low && c.body == Body::Rest && c.y > w.base - 1.0) as u32;
                    climbed += (c.act == Act::Climb && was != Act::Climb) as u32;
                    leapt += (c.act == Act::Jump && was != Act::Jump && !c.low) as u32;
                    slipped += (c.daze > 0.0) as u32;
                    low = if c.low { low + 1.0 / 60.0 } else { 0.0 };
                    was = c.act;
                    assert!(low < 60.0, "seed {seed}: stays down");
                    assert!(c.y <= w.base + 1.0 && c.x > 0.0 && c.x < 1920.0, "seed {seed}: {} {}", c.x, c.y);
                });
            }
            assert!(below > 600 && climbed > 8 && leapt > 0 && slipped > 0, "{below} {climbed} {leapt} {slipped}");
        }
    }
    #[test]
    fn it_comes_up_when_it_is_needed() {
        let below = |w: &World, x: f32| {
            let mut c = Cat::new(w, &H, 5);
            (c.x, c.y, c.low) = (x, w.base, true);
            c
        };
        let w = sample();
        let mut c = below(&w, 600.0);
        c.come_home(&w, &H);
        run(&mut c, &w, &H, &FAR, 14.0, |_| {});
        assert!(!c.out(&w, &H), "{}", c.x);
        // A toy lies on an island.
        let mut c = below(&w, 600.0);
        c.give(Toy::Yarn, (800.0, 980.0), (0.0, 0.0));
        run(&mut c, &w, &H, &FAR, 12.0, |_| {});
        assert!(!c.low);
        // The room opens above it.
        let w = with_room();
        let mut c = below(&w, 900.0);
        c.move_in(&w);
        run(&mut c, &w, &H, &FAR, 16.0, |_| {});
        assert!(!c.low && w.indoors(c.x), "{} {}", c.x, c.y);
        // A hand over it does not stop it: it is in front of things to click.
        let w = sample();
        let mut c = below(&w, 600.0);
        c.plan.push_back(Step::Do(Act::Sniff, 2.0));
        for i in 0..60 {
            let s = Sense { pointer: (c.x + (i as f32 * 0.5).sin() * 20.0, c.y - 50.0), ..FAR };
            c.step(1.0 / 60.0, &w, &H, &s);
        }
        assert!(c.act != Act::Purr);
    }
    #[test]
    fn guests_come_and_go() {
        for w in [sample(), with_room()] {
            for kind in Kind::ALL {
                let (mut near, mut held, mut busy) = (false, 0, HashSet::new());
                for seed in 1..17 {
                    let mut c = Cat::new(&w, &H, seed * 7919);
                    c.meet(kind, &w, &H);
                    let mut there = true;
                    run(&mut c, &w, &H, &FAR, 45.0, |c| {
                        if let Some(v) = &c.guest {
                            assert!(v.x.is_finite() && v.y.is_finite() && v.y < w.floor + 2.0, "{kind:?} {} {}", v.x, v.y);
                            let (x, y) = v.target(c.x);
                            near |= (x - c.x).hypot(y - c.y + 40.0) < 90.0 * H.s;
                            held += (v.held > 0.0) as u32;
                            busy.insert(c.act);
                        }
                        there = c.guest.is_some();
                    });
                    assert!(!there, "{kind:?} stays for ever, seed {seed}");
                }
                assert!(near && busy.len() > 3, "{kind:?}: {near} {busy:?}");
                assert!(held > 0 || !matches!(kind, Kind::Mouse | Kind::Butterfly | Kind::Firefly), "{kind:?}");
            }
        }
    }
    #[test]
    fn every_guest_is_met_in_three_ways() {
        for w in [sample(), with_room()] {
            for kind in Kind::ALL {
                let mut ways: Vec<HashSet<Act>> = vec![];
                for manner in kind.manners() {
                    let (mut acts, mut nose, mut nearest, mut ran, mut gone) = (HashSet::new(), 0, f32::MAX, 0, 0);
                    for seed in 1..13 {
                        let mut c = Cat::new(&w, &H, seed * 7919);
                        run(&mut c, &w, &H, &FAR, 1.0, |_| {});
                        c.meet_as(kind, manner, &w, &H);
                        run(&mut c, &w, &H, &FAR, 45.0, |c| {
                            let Some(v) = c.guest.as_ref().filter(|v| !v.off) else { return };
                            assert!(v.x.is_finite() && v.y.is_finite() && v.y < w.floor + 2.0, "{kind:?} {manner:?} {} {}", v.x, v.y);
                            nose += (v.held > 0.0) as u32;
                            nearest = nearest.min((v.target(c.x).0 - c.x).abs() / H.s);
                            ran = ran.max(c.fled);
                            if c.seen > 0.8 {
                                acts.insert(c.act);
                            }
                        });
                        gone += c.guest.is_none() as u32;
                        assert!(c.bye.is_none(), "{kind:?} {manner:?} {seed}: never said goodbye");
                    }
                    println!("{kind:?} {manner:?}: nose {nose}, nearest {nearest:.0}, ran {ran}, {acts:?}");
                    assert_eq!(gone, 12, "{kind:?} {manner:?} stays for ever");
                    assert!(acts.len() > 2, "{kind:?} {manner:?}: {acts:?}");
                    match (kind, manner) {
                        (Kind::Butterfly | Kind::Firefly | Kind::Ladybug, Manner::Fond) => assert!(nose > 0, "{kind:?}: never on its nose"),
                        (Kind::Mouse, Manner::Fond) => assert!(nearest < 65.0 && acts.contains(&Act::Sniff), "{nearest}"),
                        (Kind::Mouse | Kind::Ladybug, Manner::Wary) => assert!(ran > 0 && acts.contains(&Act::Arch), "{ran}"),
                        (Kind::Bubbles, Manner::Wary) => assert!(acts.contains(&Act::Startle)),
                        (Kind::Bubbles, Manner::Fond) => assert!(acts.contains(&Act::Sneeze)),
                        (Kind::Bird, Manner::Plays) => assert!(acts.contains(&Act::Sing)),
                        (Kind::Bird, Manner::Wary) => assert!(acts.contains(&Act::Chatter)),
                        _ => {}
                    }
                    assert!(!ways.contains(&acts));
                    ways.push(acts);
                }
            }
        }
    }
    #[test]
    fn no_guest_is_met_twice_in_a_row_in_the_same_way() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 5);
        for kind in Kind::ALL {
            let mut all = HashSet::new();
            for _ in 0..40 {
                let last = c.before[kind as usize];
                c.meet(kind, &w, &H);
                assert!(last != Some(c.manner) && kind.manners().contains(&c.manner));
                all.insert(c.manner);
            }
            assert_eq!(all.len(), 3, "{kind:?}");
        }
    }
    #[test]
    fn it_never_falls_out_of_the_screen() {
        let bare = World { islands: vec![], ..sample() };
        let taskbar = World { islands: vec![], floor: 1020.0, ..sample() };
        // The bar at the top of the screen.
        let above = World { islands: vec![], floor: 60.0, base: 60.0, ..sample() };
        for (i, w) in [sample(), bare, taskbar, above, with_room()].iter().enumerate() {
            for x in [2.0, 200.0, 340.0, 717.0, 900.0, 1500.0, 1918.0] {
                for (y, throw) in [(1079.0, 0.0), (1062.0, 0.0), (1040.0, 0.0), (1030.0, 0.0), (1010.0, 40.0), (1040.0, -40.0), (700.0, 0.0)] {
                    let mut c = Cat::new(w, &H, 5);
                    c.grab();
                    for k in 0..12 {
                        c.carry(x + throw * (k - 11) as f32, y, 1.0 / 60.0, w, &H);
                    }
                    let from = c.y;
                    c.let_go(w, &H);
                    let at = format!("world {i}, dropped at {x} {y}, thrown {throw}");
                    run(&mut c, w, &H, &FAR, 3.0, |c| {
                        assert!(c.y <= w.base.max(from) + 1.0, "{at}: under the screen, {}", c.y);
                        assert!(c.y > w.top + 1.0 || i == 3, "{at}: back from the top");
                    });
                    assert!(c.body == Body::Rest, "{at}: {:?} {}", c.body, c.y);
                    // And up again, to where it can be stroked.
                    run(&mut c, w, &H, &FAR, 25.0, |_| {});
                    assert!(c.y <= w.base + 1.0);
                }
            }
        }
    }
    /// The bar of Smooth with an island in the corner, as it is found on a real screen.
    fn corner() -> World {
        let isle = |x0: f32, x1: f32| Island { flat: (x0 + 14.0, x1 - 15.0), ..Island::new(x0, x1, 1016.0) };
        World { islands: vec![isle(403.0, 888.0), isle(1254.0, 1411.0), isle(1603.0, 1907.0)], k: 1.2, ..sample() }
    }
    #[test]
    fn its_place_is_flat() {
        for s in [0.4, 0.48, 0.8] {
            for home_right in [true, false] {
                let h = Habits { s, home_right, ..H };
                let at = |w: &World| {
                    let c = Cat::new(w, &h, 3);
                    (c.x, c.y)
                };
                // An island in the corner: on it, clear of its round end and of the side of the screen.
                let (x, y) = at(&corner());
                assert!(y == 1016.0 && if home_right { x + 56.0 * s <= 1892.01 && x > 1800.0 } else { x - 56.0 * s >= 416.99 && x < 480.0 }, "{x}");
                // None in the corner: on the last one.
                let mut w = corner();
                w.islands.remove(if home_right { 2 } else { 0 });
                let (x, y) = at(&w);
                assert!(y == 1016.0 && w.islands.iter().any(|i| x - 56.0 * s >= i.flat.0 - 0.01 && x + 56.0 * s <= i.flat.1 + 0.01), "{x}");
                // One that is too small is passed over, unless there is nothing better.
                let small = Island { flat: (1880.0, 1890.0), ..Island::new(1870.0, 1900.0, 1016.0) };
                w.islands.push(small);
                assert!((at(&w).0 - 1885.0).abs() > 50.0);
                let (x, y) = at(&World { islands: vec![small], ..corner() });
                assert!(y == 1016.0 && x <= 1885.0 && x > 1860.0, "{x}");
                // No island at all: all of it is on the screen.
                let (x, y) = at(&World { islands: vec![], ..corner() });
                assert!(y == 1080.0 && x >= 56.0 * s && x <= 1920.0 - 56.0 * s && !(200.0..1700.0).contains(&x), "{x}");
            }
        }
    }
    #[test]
    fn it_lies_on_its_cushion() {
        let taskbar = World { islands: vec![], floor: 1020.0, ..sample() };
        let bare = World { islands: vec![], ..sample() };
        for (n, plain) in [sample(), corner(), taskbar, bare].into_iter().enumerate() {
            for (s, mood) in [(0.4, Mood::Calm), (0.5, Mood::Lively), (0.68, Mood::Normal), (0.9, Mood::Lively)] {
                let h = Habits { s, mood, ..H };
                let place = crate::nest::plan(&plain, &h, false).unwrap();
                let mut w = World { nest: Some(crate::world::Nest { up: true, ..place }), ..plain.clone() };
                let mut c = Cat::new(&w, &h, 40 + n as u64);
                assert!(c.x == place.x && (c.y - w.bare(place.x) + place.lift).abs() < 0.1, "{n}: {}", c.y);
                let (mut on, mut trips) = (0, 0);
                for i in 0..60 * 400 {
                    // As in the program: it comes and goes with the cat.
                    let up = (c.x - place.x).abs() < 260.0 * w.k;
                    trips += (up && !w.nest.unwrap().up) as u32;
                    w.nest = Some(crate::world::Nest { up, sink: if i % 90 < 10 { 3.0 } else { 0.0 }, ..place });
                    c.step(1.0 / 60.0, &w, &h, &FAR);
                    c.events.clear();
                    assert!(c.y <= w.base + 1.0 && c.x > 0.0 && c.x < 1920.0, "{n}: {} {}", c.x, c.y);
                    on += (up && c.body == Body::Rest && !c.low && (c.x - place.x).abs() < place.half) as u32;
                }
                assert!(on > 60 * 15, "{n} {s}: on it for {} s, back {trips} times", on / 60);
                // Sent to sleep it goes there, from wherever it is, once it has its paws on the ground.
                let mut told = false;
                // The whole bar is a walk of three quarters of a minute.
                for _ in 0..60 * 60 {
                    w.nest = Some(crate::world::Nest { up: (c.x - place.x).abs() < 260.0 * w.k, sink: 0.0, ..place });
                    c.step(1.0 / 60.0, &w, &h, &FAR);
                    if c.body == Body::Rest && !told {
                        c.nap(&w, &h);
                        told = true;
                    }
                }
                let top = w.grounds()[under(&w.grounds(), place.x)].y;
                assert!(!c.awake() && (c.x - place.x).abs() < 3.0 && (c.y - top).abs() < 1.0, "{n} {s}: {} {} {:?}", c.x, c.y, c.act);
            }
        }
    }
    #[test]
    fn it_is_mostly_on_all_fours() {
        let (mut up, mut all, mut kinds) = (0, 0, HashSet::new());
        for kind in 0..skits::QUIRKS.len() {
            let w = sample();
            let h = Habits { kind, mood: Mood::Lively, ..H };
            let mut c = Cat::new(&w, &h, 900 + kind as u64);
            for i in 0..60 * 1500 {
                if i % (60 * 40) == 0 {
                    c.poke();
                }
                c.step(1.0 / 60.0, &w, &h, &FAR);
                c.events.clear();
                all += 1;
                if skits::on_all_fours(c.act).is_some() {
                    up += 1;
                    kinds.insert(format!("{:?}", c.act));
                }
            }
        }
        let part = up as f32 / all as f32 * 100.0;
        println!("on two legs: {part:.2} % of the time, {kinds:?}");
        // Now and then, but not never.
        assert!(part < 0.8 && kinds.len() >= 3, "{part} {kinds:?}");
        for a in Act::ALL {
            assert!(skits::on_all_fours(*a).is_none_or(|b| skits::on_all_fours(b).is_none()));
        }
        // Asked for one it does it.
        let (w, h) = (sample(), H);
        let mut c = Cat::new(&w, &h, 5);
        run(&mut c, &w, &h, &FAR, 2.0, |_| {});
        c.perform(Act::Dance, &w);
        let mut dances = false;
        run(&mut c, &w, &h, &FAR, 2.0, |c| dances |= c.act == Act::Dance);
        assert!(dances);
    }
    /// Sung to sleep, until it is.
    fn put_to_bed(c: &mut Cat, w: &World, h: &Habits) {
        c.lull();
        for _ in 0..60 * 60 {
            c.step(1.0 / 60.0, w, h, &FAR);
            if c.deep() && !c.beds {
                return;
            }
        }
        panic!("not asleep: {} {:?} {:?}", c.x, c.act, c.body);
    }
    /// From wherever it is, and whatever it is doing there.
    #[test]
    fn it_sleeps_fast_where_its_bed_is() {
        let place = crate::nest::plan(&sample(), &H, false).unwrap();
        let cushion = World { nest: Some(crate::world::Nest { up: true, ..place }), ..sample() };
        for (i, w) in [sample(), with_room(), cushion, apps()].iter().enumerate() {
            for seed in 1..12 {
                let mut c = Cat::new(w, &H, seed);
                run(&mut c, w, &H, &FAR, 7.0 * seed as f32, |_| {});
                put_to_bed(&mut c, w, &H);
                assert!(!c.out(w, &H) && !c.low, "world {i}, {seed}: {} and not {}", c.x, home(w, &H));
                let x = c.x;
                run(&mut c, w, &H, &FAR, 60.0, |c| assert!(c.deep() && (c.x - x).abs() < 40.0));
            }
        }
        // Brushed or looked at on its way it still gets there.
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        c.x = w.left + 300.0;
        c.lull();
        run(&mut c, &w, &QUIET, &FAR, 1.0, |_| {});
        assert!(c.lulled && c.awake() && c.out(&w, &QUIET));
        c.brush(1.0, &QUIET);
        c.still = true;
        run(&mut c, &w, &QUIET, &FAR, 2.0, |_| {});
        c.still = false;
        run(&mut c, &w, &QUIET, &FAR, 60.0, |_| {});
        assert!(c.deep() && !c.out(&w, &QUIET));
    }
    #[test]
    fn it_leaves_the_round_corners() {
        let (w, h) = (corner(), Habits { s: 0.48, ..H });
        for asleep in [false, true] {
            for x in [1255.0, 1408.0, 1605.0, 1905.0, 1918.0] {
                let mut c = Cat::new(&w, &h, 11);
                (c.x, c.y) = (x, 1016.0);
                if asleep {
                    (c.lulled, c.hushed) = (true, true);
                } else {
                    c.act(Act::Sit, 6.0);
                }
                run(&mut c, &w, &h, &FAR, 3.0, |_| {});
                let on = w.islands.iter().any(|i| c.x >= i.flat.0 + 10.0 && c.x <= i.flat.1 - 10.0);
                assert!(on && (c.x - x).abs() < 45.0 && c.awake() != asleep, "{asleep} {x}: {} {:?}", c.x, c.act);
            }
        }
    }
    #[test]
    fn it_leaves_and_comes_back() {
        for home_right in [true, false] {
            let h = Habits { home_right, ..H };
            let (w, bare) = (sample(), World { islands: vec![], ..sample() });
            let mut c = Cat::new(&w, &h, 21);
            run(&mut c, &w, &h, &FAR, 30.0, |_| {});
            // The bar goes, and the cat with it.
            c.leave(&bare, &h);
            let mut off = false;
            run(&mut c, &bare, &h, &FAR, 9.0, |c| off |= c.x > w.right + 60.0 * w.k || c.x < w.left - 60.0 * w.k);
            assert!(off, "{}", c.x);
            let mut c = Cat::new(&w, &h, 22);
            c.enter(&w, &h);
            run(&mut c, &w, &h, &FAR, 6.0, |c| assert!(c.y <= w.base + 1.0));
            assert!(c.body == Body::Rest && !c.low && !c.out(&w, &h), "{} {}", c.x, c.y);
        }
    }
    #[test]
    fn it_stays_on_the_main_screen() {
        for w in [sample(), with_room()] {
            // The hand carries it, and then a ball, to screens on every side.
            for (x, y) in [(2600.0, 500.0), (-900.0, 500.0), (900.0, 1900.0), (900.0, -700.0), (2600.0, 1900.0)] {
                let mut c = Cat::new(&w, &H, 9);
                let inside = |c: &Cat| {
                    assert!((w.left..=w.right).contains(&c.x) && c.y >= w.top && c.y <= w.bottom + 64.0 * H.s, "{} {}", c.x, c.y);
                    if let Some(b) = &c.ball {
                        assert!((w.left..=w.right).contains(&b.x) && b.y <= w.bottom + 1.0, "ball {} {}", b.x, b.y);
                    }
                };
                c.grab();
                for i in 0..40 {
                    let k = i as f32 / 39.0;
                    c.carry(900.0 + (x - 900.0) * k, 900.0 + (y - 900.0) * k, 1.0 / 60.0, &w, &H);
                    inside(&c);
                }
                c.let_go(&w, &H);
                run(&mut c, &w, &H, &FAR, 6.0, inside);
                assert!(c.body == Body::Rest || c.y > 900.0);
                c.give(Toy::Yarn, (900.0, 900.0), (0.0, 0.0));
                for i in 0..40 {
                    c.hold_ball(900.0 + (x - 900.0) * i as f32 / 39.0, y, 1.0 / 60.0, &w);
                    inside(&c);
                }
                c.throw_ball(&H);
                run(&mut c, &w, &H, &FAR, 6.0, inside);
            }
        }
    }
    #[test]
    fn it_stays_below_its_menu() {
        // Whatever it was doing, and whatever goes on around it.
        let h = Habits { guests: true, ..H };
        let (mut busy, mut low, mut stopped) = (HashSet::new(), 0, 0);
        for w in [sample(), with_room(), apps()] {
            for seed in 1..25 {
                let mut c = Cat::new(&w, &h, seed * 131);
                run(&mut c, &w, &h, &FAR, 5.0 + seed as f32 * 7.3, |_| {});
                if seed % 4 == 0 {
                    c.give(Toy::ALL[seed as usize / 4 % Toy::ALL.len()], (c.x + 60.0, c.y - 40.0), (90.0, 0.0));
                }
                if seed % 4 == 1 {
                    c.meet(Kind::Mouse, &w, &h);
                }
                run(&mut c, &w, &h, &FAR, 1.0, |_| {});
                stopped += c.trip.is_some() as i32;
                c.still = true;
                // It may be in the middle of a leap.
                let leaps = matches!(c.body, Body::Air { .. } | Body::Climb { .. });
                run(&mut c, &w, &h, &FAR, if leaps { 4.0 } else { 0.0 }, |_| {});
                assert!(matches!(c.body, Body::Rest | Body::Ready { .. } | Body::Behind), "{:?}", c.body);
                let (x, y) = (c.x, c.y);
                low += c.low as i32;
                run(&mut c, &w, &h, &FAR, 60.0, |c| {
                    assert!(c.x == x && (c.y - y).abs() < 3.0 * w.k && c.body != Body::Held { vx: 0.0, vy: 0.0 }, "{seed} {:?} {} {}", c.act, c.x - x, c.y - y);
                    busy.insert(c.act);
                });
                c.dress();
                run(&mut c, &w, &h, &FAR, 5.0, |c| assert_eq!(c.x, x));
                // Then life goes on.
                c.still = false;
                let mut far = 0.0f32;
                run(&mut c, &w, &h, &FAR, 400.0, |c| far = far.max((c.x - x).abs()));
                assert!(far > 30.0, "{seed}: {far} {:?} {:?}", c.act, c.body);
            }
        }
        assert!(busy.len() > 12 && low > 0 && stopped > 5, "{busy:?} {low} {stopped}");
    }
    #[test]
    fn asleep_it_sleeps_on_below_its_menu() {
        let w = sample();
        let mut c = sitting(&w, &H);
        put_to_bed(&mut c, &w, &H);
        c.still = true;
        run(&mut c, &w, &H, &FAR, 60.0, |c| assert_eq!(c.act, Act::Sleep));
        c.dress();
        run(&mut c, &w, &H, &FAR, 5.0, |c| assert_eq!(c.act, Act::Sleep));
        c.still = false;
        run(&mut c, &w, &H, &FAR, 60.0, |c| assert_eq!(c.act, Act::Sleep));
        // Poked it gets up.
        c.still = true;
        c.poke();
        run(&mut c, &w, &H, &FAR, 8.0, |_| {});
        assert!(c.awake());
    }
    #[test]
    fn it_sleeps_until_you_want_it() {
        for w in [sample(), with_room()] {
            let asleep = || {
                let h = Habits { guests: true, ..H };
                let mut c = Cat::new(&w, &h, 12);
                run(&mut c, &w, &h, &FAR, 20.0, |_| {});
                while c.body != Body::Rest || c.low {
                    run(&mut c, &w, &h, &FAR, 0.5, |_| {});
                }
                c.lull();
                // The hand goes away over it, and is busy elsewhere for a long time.
                for i in 0..60 {
                    c.step(1.0 / 60.0, &w, &h, &Sense { pointer: (c.x + (i as f32 * 0.9).sin() * 9.0, c.y - 20.0), ..FAR });
                }
                put_to_bed(&mut c, &w, &h);
                let at = c.x;
                run(&mut c, &w, &h, &FAR, 900.0, |c| assert!(c.act == Act::Sleep && c.guest.is_none() && c.ball.is_none()));
                assert_eq!(c.x, at);
                c
            };
            // Also when it is told so in the middle of a leap.
            let mut c = Cat::new(&w, &H, 3);
            c.launch(c.x + 4.0, c.y, &w);
            c.lull();
            run(&mut c, &w, &H, &FAR, 30.0, |_| {});
            assert!(c.lulled && c.act == Act::Sleep);
            let mut c = asleep();
            c.poke();
            assert!(!c.lulled);
            run(&mut c, &w, &H, &FAR, 3.0, |_| {});
            assert!(c.act != Act::Sleep);
            let mut c = asleep();
            c.give(Toy::Yarn, (c.x + 60.0, c.y - 40.0), (0.0, 0.0));
            run(&mut c, &w, &H, &FAR, 3.0, |_| {});
            assert!(c.awake());
            let mut c = asleep();
            c.grab();
            assert!(!c.lulled);
            let mut c = asleep();
            for i in 0..240 {
                c.step(1.0 / 60.0, &w, &H, &Sense { pointer: (c.x + (i as f32 * 0.4).sin() * 22.0, c.y - 20.0), ..FAR });
            }
            assert!(!c.lulled && c.act == Act::Purr, "{:?}", c.act);
        }
    }
    #[test]
    fn fast_asleep_nothing_goes_on_inside_it() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        (c.needs.full, c.needs.wet) = (0.05, 0.05);
        c.mind.lonely = 0.9;
        c.serve(Fill::Water, c.x + 200.0);
        put_to_bed(&mut c, &w, &QUIET);
        let (needs, bond, x) = (c.needs.clone(), c.mind.bond.clone(), c.x);
        let night = Sense { night: true, idle: 0.0, ..FAR };
        run(&mut c, &w, &QUIET, &night, 3.0 * 3600.0, |c| assert!(c.deep() && !c.outside()));
        assert_eq!((&c.needs, &c.mind.bond, c.x), (&needs, &bond, x));
        // Only the bowl does not wait for it.
        assert!(c.dishes[1].is_none());
        // And then everything goes on where it was.
        c.poke();
        c.serve(Fill::Water, c.x + 200.0);
        let mut drank = false;
        run(&mut c, &w, &QUIET, &night, 40.0, |c| drank |= c.needs.wet > 0.2);
        assert!(drank && !c.lulled);
    }
    #[test]
    fn it_comes_up_to_sleep_fast() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        c.stroll_below(&w);
        run(&mut c, &w, &QUIET, &FAR, 20.0, |_| {});
        for _ in 0..40 {
            if c.low {
                break;
            }
            c.stroll_below(&w);
            run(&mut c, &w, &QUIET, &FAR, 1.0, |_| {});
        }
        assert!(c.low);
        put_to_bed(&mut c, &w, &QUIET);
        assert!(!c.low, "{:?} {:?}", c.act, c.body);
        // From there into a nap.
        c.nap(&w, &QUIET);
        run(&mut c, &w, &QUIET, &FAR, 20.0, |_| {});
        assert!(!c.lulled && !c.deep() && !c.awake(), "{:?}", c.act);
    }
    #[test]
    fn nobody_drops_by_uninvited() {
        let w = sample();
        for (guests, idle) in [(true, 0.0), (false, 0.0), (true, 100.0)] {
            let h = Habits { guests, ..H };
            let mut c = Cat::new(&w, &h, 77);
            let mut came = false;
            run(&mut c, &w, &h, &Sense { idle, ..FAR }, 900.0, |c| came |= c.guest.is_some() || c.ball.is_some());
            assert_eq!(came, guests && idle == 0.0);
        }
    }
    #[test]
    fn it_crosses_all_islands() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 3);
        c.go(60.0, true, Act::Sit, 100.0);
        run(&mut c, &w, &H, &FAR, 14.0, |_| {});
        assert!((c.x - 60.0).abs() < 8.0 && c.y == w.floor, "{} {}", c.x, c.y);
    }
    /// With the legs of a rabbit: it gets just as far, and it never stops in the middle of a hop.
    #[test]
    fn one_that_hops_comes_down_where_it_wants_to_be() {
        let w = sample();
        for gait in Gait::ALL {
            for (i, far) in [23.0f32, 61.0, -88.0, 140.0, -170.0].into_iter().enumerate() {
                let mut c = Cat::new(&w, &H, 3 + i as u64);
                (c.hare, c.x, c.y) = (true, 520.0, 1032.0);
                c.go(520.0 + far, false, Act::Sit, 100.0);
                c.trip.as_mut().unwrap().gait = gait;
                let (mut last, mut hops) = (0.0, 0.0f32);
                run(&mut c, &w, &H, &FAR, 9.0, |c| {
                    if c.act == gait.act() {
                        (last, hops) = (c.stride, hops.max(c.stride));
                    }
                });
                // As near as what it gets on in one moment.
                assert!((c.x - 520.0 - far).abs() < 6.0 && c.act == Act::Sit, "{gait:?} {far}: {} {:?}", c.x, c.act);
                assert!(hops > 0.5 && (last - last.round()).abs() < 0.09, "{gait:?} {far}: stopped at {last}");
            }
        }
        // And from one island to the next.
        let mut c = Cat::new(&w, &H, 3);
        c.hare = true;
        c.go(60.0, true, Act::Sit, 100.0);
        run(&mut c, &w, &H, &FAR, 14.0, |_| {});
        assert!((c.x - 60.0).abs() < 8.0 && c.y == w.floor, "{} {}", c.x, c.y);
    }
    /// Three times in a row, and each of them can be felt where it sits. A cat only taps.
    #[test]
    fn a_rabbit_thumps() {
        let w = sample();
        for hare in [true, false] {
            let mut c = Cat::new(&w, &H, 3);
            c.hare = hare;
            c.act(Act::Tap, 2.3);
            c.events.clear();
            run(&mut c, &w, &H, &FAR, 2.2, |_| {});
            assert_eq!(c.events.iter().filter(|e| matches!(e, Event::Touch(..))).count(), if hare { 3 } else { 0 });
        }
    }
    /// It has a life of its own like all the others, and it is never in the air for no reason.
    #[test]
    fn a_rabbit_gets_through_the_day() {
        let w = sample();
        for seed in 1..7 {
            let mut c = Cat::new(&w, &H, seed * 7919);
            c.hare = true;
            let mut on = 0;
            run(&mut c, &w, &H, &FAR, 240.0, |c| {
                let g = w.grounds();
                let here = g[under(&g, c.x)];
                if c.body == Body::Rest && !c.low {
                    on += (here.island && (c.y - here.y).abs() < 1.5) as u32;
                    assert!((c.y - here.y).abs() < 14.0, "seed {seed}: in the air at {} {}", c.x, c.y);
                }
                assert!(c.picture().all().iter().all(|v| v.is_finite()), "seed {seed}: {:?}", c.act);
            });
            assert!(on > 60, "seed {seed}: {on}");
        }
    }
    #[test]
    fn an_island_that_leaves_drops_it() {
        let mut w = sample();
        let mut c = Cat::new(&w, &H, 5);
        c.go(870.0, true, Act::Sit, 100.0);
        run(&mut c, &w, &H, &FAR, 12.0, |_| {});
        assert!((c.y - 1022.0).abs() < 1.0);
        // A panel grows under it and takes it along.
        w.islands[1].top = 500.0;
        run(&mut c, &w, &H, &FAR, 1.0, |_| {});
        assert!((c.y - 500.0).abs() < 1.0);
        w.islands.clear();
        run(&mut c, &w, &H, &FAR, 2.0, |_| {});
        assert!((c.y - w.floor).abs() < 1.0);
    }
    #[test]
    fn nobody_jumps_onto_a_tall_panel() {
        let mut w = sample();
        w.islands[2].top = 400.0;
        let mut c = Cat::new(&w, &H, 9);
        (c.x, c.y) = (200.0, w.floor);
        c.go(1100.0, true, Act::Sit, 5.0);
        run(&mut c, &w, &H, &FAR, 8.0, |c| assert!(c.y > 900.0));
    }
    #[test]
    fn a_thrown_cat_lands() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 5);
        c.grab();
        for i in 0..20 {
            c.carry(1500.0 - i as f32 * 20.0, 400.0, 1.0 / 60.0, &w, &H);
            c.step(1.0 / 60.0, &w, &H, &FAR);
        }
        assert!(c.held() && c.act == Act::Dangle);
        c.let_go(&w, &H);
        run(&mut c, &w, &H, &FAR, 3.0, |_| {});
        let g = w.grounds();
        assert!(!c.held() && (c.y - g[under(&g, c.x)].y).abs() < 1.0);
    }
    /// Picked up and thrown to the side, `fast` units a second. Then so many seconds go by. What it did, in order.
    fn thrown(c: &mut Cat, w: &World, fast: f32, secs: f32) -> Vec<Act> {
        c.grab();
        let way = if c.x > (w.left + w.right) / 2.0 { -1.0 } else { 1.0 };
        let (x, y) = (c.x, c.y - 330.0);
        for i in 0..16 {
            c.carry(x + way * fast * i as f32 / 60.0, y, 1.0 / 60.0, w, &QUIET);
            c.step(1.0 / 60.0, w, &QUIET, &FAR);
        }
        c.let_go(w, &QUIET);
        let mut seen = vec![];
        run(c, w, &QUIET, &FAR, secs, |c| {
            if seen.last() != Some(&c.act) {
                seen.push(c.act);
            }
        });
        seen
    }
    /// Nothing that a cat does when it is pleased.
    fn pleased(a: &Act) -> bool {
        matches!(
            a,
            Act::Cheer | Act::Wave | Act::Bow | Act::Wink | Act::Dance | Act::Sing | Act::Rub | Act::Knead | Act::Beg | Act::Purr | Act::Happy | Act::Flip | Act::Proud | Act::Blink | Act::Belly
        )
    }
    #[test]
    fn thrown_it_is_shaken_then_cross_then_worn_out() {
        for (w, seed) in [(sample(), 5), (World { islands: vec![], floor: 1020.0, ..sample() }, 6), (sample(), 7), (sample(), 8)] {
            let mut c = Cat::new(&w, &QUIET, seed);
            run(&mut c, &w, &QUIET, &FAR, 1.0, |_| {});
            let all: Vec<Vec<Act>> = (0..7).map(|_| thrown(&mut c, &w, 1700.0, 9.0)).collect();
            assert!(!all.iter().flatten().any(pleased), "{all:?}");
            // It comes down on its paws every time.
            assert!(all.iter().all(|a| a.contains(&Act::Land) && !a.contains(&Act::Flat)), "{all:?}");
            // The first time it has to shake itself. It does not hiss yet.
            assert!(all[0].contains(&Act::Shake) && !all[0].contains(&Act::Hiss), "{all:?}");
            // Then it hisses, and strikes at you.
            assert!(all[1].contains(&Act::Hiss) && all[1..4].iter().any(|a| a.contains(&Act::Swipe)), "{all:?}");
            // At last there is nothing left but to lie there.
            assert!(all[6].iter().any(|a| matches!(a, Act::Sprawl | Act::Flop | Act::Nod)) && !all[6].contains(&Act::Hiss), "{all:?}");
            let p = c.picture();
            assert!(c.temper.pants() && (p.tongue > 0.2 || p.eye < 0.3), "{all:?}");
            // Left in peace it sleeps, and then it is itself again.
            let mut slept = false;
            run(&mut c, &w, &QUIET, &FAR, 180.0, |c| slept |= !c.awake());
            assert!(slept && !c.temper.moody() && !c.temper.pants(), "{:?}", c.temper);
            let mut good = false;
            for _ in 0..8 {
                c.poke();
                run(&mut c, &w, &QUIET, &FAR, 6.0, |c| good |= pleased(&c.act));
            }
            assert!(good);
        }
    }
    #[test]
    fn put_down_gently_it_does_not_mind() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        for _ in 0..4 {
            c.grab();
            let (x, y) = (c.x, c.y - 90.0);
            for i in 0..40 {
                c.carry(x + i as f32, y, 1.0 / 60.0, &w, &QUIET);
                c.step(1.0 / 60.0, &w, &QUIET, &FAR);
            }
            c.let_go(&w, &QUIET);
            run(&mut c, &w, &QUIET, &FAR, 6.0, |c| assert!(!matches!(c.act, Act::Flat | Act::Hiss | Act::Sulk), "{:?}", c.act));
            assert!(!c.temper.moody() && c.temper.cross < 0.05, "{:?}", c.temper);
        }
    }
    #[test]
    fn a_cross_cat_wants_no_hand_until_it_has_calmed_down() {
        let w = sample();
        for (cross, most) in [(0.9, true), (0.0, false)] {
            let mut c = sitting(&w, &QUIET);
            c.temper.cross = cross;
            // A click, and it strikes at you.
            c.poke();
            let mut seen = vec![];
            run(&mut c, &w, &QUIET, &FAR, 3.0, |c| seen.push(c.act));
            assert_eq!(seen.contains(&Act::Hiss), most, "{seen:?}");
            // Stroked, it does not purr.
            let mut c = sitting(&w, &QUIET);
            c.temper.cross = cross;
            let hand = |c: &Cat, t: f32| (c.x + (t * 24.0).sin() * 16.0 * H.s, c.y - 40.0 * H.s);
            let seen = led(&mut c, &w, &QUIET, 2.5, hand);
            assert!(seen.contains(&Act::Purr) != most && seen.contains(&Act::Hiss) == most, "{seen:?}");
            // Later it does, and then all is forgiven much sooner than by itself.
            run(&mut c, &w, &QUIET, &FAR, 45.0, |_| {});
            // In front of the bar nobody can stroke it.
            while c.body != Body::Rest || c.low {
                run(&mut c, &w, &QUIET, &FAR, 0.5, |_| {});
            }
            let was = c.temper.cross;
            c.act(Act::Sit, 9.0);
            c.plan.clear();
            c.trip = None;
            let seen = led(&mut c, &w, &QUIET, 4.0, hand);
            assert!(seen.contains(&Act::Purr) && (!most || c.temper.cross < was * 0.5), "{was} {:?} {seen:?}", c.temper);
        }
    }
    #[test]
    fn worn_out_it_leaves_the_toys_alone_and_does_not_run() {
        let bar = World { islands: vec![], floor: 1020.0, ..sample() };
        let mut c = sitting(&bar, &QUIET);
        c.temper.tire(1.0);
        c.toss(Toy::Yarn, &bar, &QUIET);
        run(&mut c, &bar, &QUIET, &FAR, 9.0, |c| assert!(!matches!(c.act, Act::Run | Act::Swipe | Act::Hop), "{:?}", c.act));
        // Chasing the dot of light for long enough does it, too.
        let mut c = sitting(&bar, &QUIET);
        c.give(Toy::Laser, (900.0, 900.0), (0.0, 0.0));
        let mut gave_up = None;
        for i in 0..240 * 60 {
            let t = i as f32 / 60.0;
            let s = Sense { pointer: (960.0 + (t * 1.1).sin() * 700.0, 1010.0), ..FAR };
            if c.ball.is_none() {
                // Out of the box again.
                c.give(Toy::Laser, (900.0, 900.0), (0.0, 0.0));
            }
            c.step(1.0 / 60.0, &bar, &QUIET, &s);
            if c.temper.spent() && c.act == Act::Sprawl {
                gave_up = Some(t);
                break;
            }
        }
        assert!(gave_up.is_some_and(|t| t > 30.0), "{gave_up:?} {:?}", c.temper);
    }
    #[test]
    fn a_cat_lands_on_its_paws_unless_it_is_slammed() {
        let w = sample();
        // Where the hand is, how fast it goes, and whether that knocks it over.
        for (x, y, vx, vy, shaken, flat) in [
            (600.0, 300.0, 0.0, 0.0, false, false),
            (600.0, 700.0, 1700.0, 0.0, false, false),
            (900.0, 850.0, -1700.0, 0.0, false, false),
            (600.0, 600.0, 1300.0, -500.0, false, false),
            (600.0, 600.0, 900.0, 900.0, false, false),
            (600.0, 700.0, 1700.0, 0.0, true, true),
            (600.0, 300.0, 0.0, 1900.0, false, true),
            (1450.0, 500.0, 1900.0, 0.0, false, true),
        ] {
            let mut c = sitting(&w, &QUIET);
            c.grab();
            for i in 0..14 {
                let t = i as f32 / 60.0;
                c.carry(x + vx * t, y + vy * t, 1.0 / 60.0, &w, &QUIET);
                c.step(1.0 / 60.0, &w, &QUIET, &FAR);
            }
            c.shakes = if shaken { 9.0 } else { 0.0 };
            c.let_go(&w, &QUIET);
            let (mut down, mut fell) = (0.0, false);
            run(&mut c, &w, &QUIET, &FAR, 2.4, |c| {
                if c.act == Act::Land {
                    // The right way up by then, and never past the end of what it stands on.
                    assert!(c.twist < 0.3, "{x} {y} {vx} {vy}: {}", c.twist);
                    down += 1.0 / 60.0;
                }
                assert!(c.x > w.left && c.x < w.right);
                fell |= c.act == Act::Flat;
            });
            assert_eq!(fell, flat, "{x} {y} {vx} {vy}");
            assert!(flat || (0.3..1.0).contains(&down), "{x} {y} {vx} {vy}: {down}");
        }
    }
    #[test]
    fn against_the_wall_is_worse() {
        let w = sample();
        let hit = |x: f32| {
            let mut c = sitting(&w, &QUIET);
            c.grab();
            for i in 0..10 {
                c.carry(x + i as f32 * 22.0, 500.0, 1.0 / 60.0, &w, &QUIET);
                c.step(1.0 / 60.0, &w, &QUIET, &FAR);
            }
            c.let_go(&w, &QUIET);
            run(&mut c, &w, &QUIET, &FAR, 1.4, |_| {});
            c.temper.cross
        };
        let (free, wall) = (hit(700.0), hit(w.right - 260.0));
        assert!(wall > free, "{free} {wall}");
    }
    #[test]
    fn its_lids_close_and_open_again() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        (c.blink, c.left) = (0.16, 60.0);
        let mut eyes = vec![];
        run(&mut c, &w, &QUIET, &FAR, 0.4, |c| eyes.push(c.picture().eye));
        // Open, half way down, shut, half way up, open: not from one picture to the next.
        let shut = eyes.iter().position(|e| *e < 0.05).unwrap();
        let half = |of: &[f32]| of.iter().filter(|e| (0.1..0.9).contains(*e)).count();
        assert!(half(&eyes[..shut]) >= 2 && half(&eyes[shut..]) >= 3, "{eyes:?}");
        assert!(eyes[0] > 0.95 && eyes[eyes.len() - 1] > 0.95, "{eyes:?}");
    }
    #[test]
    fn shaking_makes_it_dizzy() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 5);
        c.grab();
        for i in 0..60 {
            c.carry(900.0 + if i / 5 % 2 == 0 { 90.0 } else { -90.0 } * ((i % 5) as f32 / 2.5 - 1.0), 600.0, 1.0 / 60.0, &w, &H);
            c.step(1.0 / 60.0, &w, &H, &FAR);
        }
        assert!(c.dizzy());
        c.let_go(&w, &H);
        let mut flat = false;
        run(&mut c, &w, &H, &FAR, 2.0, |c| flat |= c.act == Act::Flat);
        assert!(flat);
    }
    #[test]
    fn stroking_makes_it_purr() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 5);
        for i in 0..90 {
            let s = Sense { pointer: (c.x + (i as f32 * 0.5).sin() * 20.0, c.y - 50.0), ..FAR };
            c.step(1.0 / 60.0, &w, &H, &s);
        }
        assert_eq!(c.act, Act::Purr);
    }
    /// Whatever it lies like, it goes on lying like that below your hand, and afterwards.
    #[test]
    fn stroked_it_stays_as_it_is() {
        let w = sample();
        for act in [Act::Loaf, Act::Sphinx, Act::Chin, Act::Side, Act::Sprawl, Act::Sleep, Act::Upside, Act::Stand, Act::Sit] {
            let mut stays = 0;
            for seed in 0..8 {
                let mut c = sitting(&w, &QUIET);
                (0..seed).for_each(|_| _ = c.dice.roll());
                c.act(act, 60.0);
                run(&mut c, &w, &QUIET, &FAR, 1.5, |_| {});
                assert_eq!(c.act, act);
                let was = c.shape;
                let mut purrs = false;
                for i in 0..150 {
                    let s = Sense { pointer: (c.x + (i as f32 * 0.4).sin() * 16.0 * H.s, c.y - 18.0 * H.s), ..FAR };
                    c.step(1.0 / 60.0, &w, &QUIET, &s);
                    purrs |= c.act == Act::Purr;
                    let p = c.shape;
                    let off = [(p.hip_x, was.hip_x), (p.hip_y, was.hip_y), (p.chest_y, was.chest_y), (p.head_x, was.head_x), (p.head_y, was.head_y), (p.fn_x, was.fn_x)];
                    assert!(off.iter().all(|(a, b)| (a - b).abs() < 5.0) && (p.roll - was.roll).abs() < 0.3, "{act:?} {off:?}");
                }
                assert!(purrs && c.act == Act::Purr && c.shape.glad > 0.8 && c.shape.eye < 0.2, "{act:?} {:?}", c.act);
                run(&mut c, &w, &QUIET, &FAR, 3.0, |_| {});
                stays += (c.act == act) as u32;
            }
            // Now and then it gets up to thank you, but not out of its sleep.
            assert!(stays >= if matches!(act, Act::Sleep | Act::Upside) { 8 } else { 3 }, "{act:?} {stays}");
        }
    }
    #[test]
    fn a_slow_hand_is_felt_and_one_that_rests_is_not() {
        let w = sample();
        // Units in a second.
        for (speed, purrs) in [(55.0, true), (0.0, false)] {
            let mut c = sitting(&w, &QUIET);
            c.act(Act::Loaf, 60.0);
            let seen = led(&mut c, &w, &QUIET, 4.0, |c, t| (c.x + ((t * speed / 40.0).fract() * -36.0 + 18.0) * c.faces * H.s, c.y - 20.0 * H.s));
            assert_eq!(seen.contains(&Act::Purr), purrs, "{speed} {seen:?}");
        }
    }
    #[test]
    fn it_plays_with_yarn_until_it_has_had_enough() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 21);
        c.toss(Toy::Yarn, &w, &H);
        let (mut hits, mut was) = (0, false);
        run(&mut c, &w, &H, &FAR, 45.0, |c| {
            let now = c.act == Act::Swipe;
            hits += (now && !was) as u32;
            was = now;
        });
        assert!(hits >= 5, "{hits}");
        run(&mut c, &w, &H, &FAR, 60.0, |_| {});
        assert!(c.ball.is_none());
    }
    fn with_room() -> World {
        use crate::world::Den;
        let mut w = sample();
        let at = |x: f32| 500.0 + x;
        w.furnish(
            Den { x0: at(0.0), x1: at(760.0), bed: at(120.0), post: Some(at(479.0)), pane: at(230.0), chest: at(378.0), bob: Some(at(645.0)), ..Default::default() },
            &[
                Island::new(at(0.0), at(60.0), 975.0),
                Island::new(at(60.0), at(180.0), 955.0),
                Island::new(at(180.0), at(560.0), 975.0),
                Island::new(at(560.0), at(650.0), 900.0),
                Island::new(at(650.0), at(742.0), 830.0),
                Island::new(at(742.0), at(760.0), 975.0),
            ],
        );
        w
    }
    #[test]
    fn it_moves_into_the_room_and_out_again() {
        let w = with_room();
        let mut c = Cat::new(&sample(), &H, 11);
        c.move_in(&w);
        run(&mut c, &w, &H, &FAR, 10.0, |_| {});
        assert!(w.indoors(c.x), "{}", c.x);
        // It stays, whatever it does there, and climbs to the top now and then.
        let mut high = false;
        for i in 0..4 {
            // One cat in ten takes longer than a quarter of an hour for that.
            if i == 0 || !high {
                run(&mut c, &w, &H, &FAR, 900.0, |c| {
                    assert!(w.indoors(c.x), "{}", c.x);
                    high |= c.body == Body::Rest && c.y < 840.0;
                });
            }
        }
        assert!(high && c.events.iter().all(|e| !matches!(e, Event::Touch(x, ..) if w.indoors(*x))));
        // The room goes at once, wherever the cat is and whatever it does.
        for i in 0..40 {
            run(&mut c, &w, &H, &FAR, 0.37 * i as f32, |_| {});
            let mut c = c.clone();
            let plain = sample();
            c.move_out(&plain, &H);
            assert!(c.body != Body::Rest, "{i}: stands on nothing");
            let (mut t, mut home) = (0.0, f32::MAX);
            run(&mut c, &plain, &H, &FAR, 14.0, |c| {
                assert!(c.y <= plain.base + 1.0);
                t += 1.0 / 60.0;
                if !c.out(&plain, &H) {
                    home = home.min(t);
                }
            });
            // Straight to its corner, without dawdling.
            assert!(home < 9.0, "{i}: {home} {}", c.x);
        }
    }
    /// The room as it is, with a cat of the ordinary size, and things that move.
    fn play_in_the_room(c: &mut Cat, r: &mut crate::room::Stage, h: &Habits, secs: f32, mut each: impl FnMut(&Cat, &World)) {
        for i in 0..(secs * 60.0) as u32 {
            if i % 6 == 0 {
                r.furnish();
            }
            c.step(1.0 / 60.0, &r.world, h, &FAR);
            assert!(c.x.is_finite() && c.y.is_finite() && r.world.indoors(c.x), "{} {}", c.x, c.y);
            r.step(1.0 / 60.0, &std::mem::take(&mut c.events), h);
            each(c, &r.world);
        }
    }
    fn kitten(w: &World, h: &Habits, seed: u64) -> Cat {
        let mut c = Cat::new(w, h, seed);
        c.diary = Diary::newborn();
        c
    }
    /// How far it rises in one leap that it takes by itself, and what it does all the while.
    fn watch(c: &Cat, was: &mut Option<f32>) -> f32 {
        let up = matches!(c.body, Body::Air { vy, .. } if vy < 0.0) && c.act == Act::Jump;
        let from = *was.get_or_insert(c.y);
        if !up {
            *was = None;
        }
        from - c.y
    }
    #[test]
    fn a_kitten_climbs_where_it_cannot_jump() {
        use crate::decor::Slot;
        let h = Habits { s: 0.68 * crate::config::SIZE * 1.25 / 100.0, guests: false, ..H };
        let (mut been, mut highest, mut climbs, mut top) = (HashSet::new(), 0.0f32, 0, 0);
        for seed in 0..9 {
            let mut r = crate::room::Stage::new();
            [Slot::Corner, Slot::Tree, Slot::Curtain].into_iter().for_each(|s| r.decor.put(s, Some(seed as usize % 3)));
            r.furnish();
            let mut c = kitten(&r.world, &h, 700 + seed * 2);
            let (mut was, mut act, mut long) = (None, Act::Sit, 0.0);
            play_in_the_room(&mut c, &mut r, &h, 600.0, |c, w| {
                if let Some(p) = c.perched(w).filter(|_| c.body == Body::Rest) {
                    been.insert(format!("{:?}", p.spot));
                }
                highest = highest.max(watch(c, &mut was) / w.k);
                climbs += (c.act == Act::Climb && act != Act::Climb) as u32;
                act = c.act;
                assert!(skits::as_a_kitten(c.act).is_none(), "{:?}", c.act);
                long = if matches!(c.body, Body::Air { .. } | Body::Climb { .. } | Body::Ready { .. }) { long + 1.0 / 60.0 } else { 0.0 };
                assert!(long < 4.0, "{:?} {:?}", c.body, c.act);
                let floor = w.islands.iter().map(|i| i.top).fold(0.0, f32::max);
                top += (c.body == Body::Rest && floor - c.y > 60.0 * w.k) as u32;
            });
        }
        println!("{been:?}, {highest} high, {climbs} climbs, {top} at the top");
        // The chest, the box and the beanbag, and nothing at the wall. And all of the tree.
        assert!(been.len() == 3 && ["Sill", "Shelf", "Rod", "Closet"].iter().all(|s| !been.contains(*s)), "{been:?}");
        assert!(highest < 62.0 && climbs > 5 && top > 60, "{highest} {climbs} {top}");
    }
    #[test]
    fn a_kitten_cries_below_what_is_too_high() {
        let h = Habits { s: 0.68 * crate::config::SIZE * 1.25 / 100.0, guests: false, ..H };
        for grown in [false, true] {
            for n in 0..2 {
                let mut r = crate::room::Stage::new();
                r.furnish();
                let mut c = kitten(&r.world, &h, 31);
                if grown {
                    c.diary = Diary::default();
                }
                play_in_the_room(&mut c, &mut r, &h, 8.0, |_, _| {});
                let p = r.world.room().unwrap().perch(Spot::Sill).unwrap();
                let (x, y) = ((p.x0 + p.x1) / 2.0, p.y - 4.0);
                c.still = false;
                if n == 0 { c.come(x, y, &r.world, &h) } else { c.marvel(x, y, Act::Dance, &r.world, &h) }
                let (mut up, mut cries, mut near) = (false, false, false);
                play_in_the_room(&mut c, &mut r, &h, 9.0, |c, _| {
                    up |= c.perch == Some(Spot::Sill);
                    cries |= c.act == Act::Plead;
                    near |= (c.x - x).abs() < 40.0;
                });
                assert_eq!((up, cries), (grown, !grown), "{n}");
                assert!(near, "{n}");
            }
        }
    }
    /// On the bar and in front of it, with panels on it, with toys and with everything you could ask for.
    #[test]
    fn a_kitten_gets_along_on_the_bar() {
        let bar = World { islands: vec![], floor: 1020.0, ..sample() };
        let h = Habits { s: 0.34, ..H };
        for (i, w) in [sample(), bar, corner()].iter().enumerate() {
            let (mut ups, mut lows) = (0, 0);
            for seed in 0..6 {
                let mut c = kitten(w, &h, 60 + seed);
                let mut was = (Act::Sit, false);
                let mut air = None;
                let mut each = |c: &Cat| {
                    assert!(skits::as_a_kitten(c.act).is_none(), "{:?}", c.act);
                    ups += (was.1 && !c.low) as u32;
                    lows += c.low as u32;
                    if was == (Act::Crouch, true) && c.act == Act::Jump && !c.low {
                        let g = w.grounds();
                        assert!(w.base - g[under(&g, c.x)].y <= LEAPS.0 * w.k, "world {i}: it jumps up from below");
                    }
                    let rise = watch(c, &mut air);
                    assert!(c.ball.is_none() || rise < 75.0 * w.k, "world {i}: {rise} after a toy");
                    was = (c.act, c.low);
                };
                run(&mut c, w, &h, &FAR, 240.0, &mut each);
                c.give(Toy::Mouse, (c.x + 60.0, c.y - 60.0), (0.0, 0.0));
                run(&mut c, w, &h, &FAR, 20.0, &mut each);
                for a in Act::ALL.iter().copied().filter(|a| !matches!(a, Act::Fall | Act::Land | Act::Dangle)) {
                    c.perform(a, w);
                    run(&mut c, w, &h, &FAR, 1.0, &mut each);
                }
                run(&mut c, w, &h, &FAR, 30.0, &mut each);
                assert!(!c.low || c.body != Body::Rest || c.y <= w.base + 1.0);
            }
            println!("world {i}: {ups} times up, {lows}");
            assert!(ups > 0, "world {i}");
        }
    }
    #[test]
    fn it_gets_everywhere_in_the_room() {
        use crate::decor::Slot;
        let h = Habits { s: crate::config::SIZE * 1.25 / 100.0, guests: false, ..H };
        let (mut been, mut touched, mut slept) = (HashSet::new(), HashSet::new(), 0);
        for seed in 0..9 {
            let mut r = crate::room::Stage::new();
            // Every corner and every tree there is, and curtains of each kind.
            [Slot::Corner, Slot::Tree, Slot::Curtain].into_iter().for_each(|s| r.decor.put(s, Some(seed as usize % 3)));
            r.furnish();
            let mut c = Cat::new(&r.world, &h, 500 + seed * 2);
            let mut long = 0.0;
            play_in_the_room(&mut c, &mut r, &h, 600.0, |c, w| {
                if c.body == Body::Rest {
                    if let Some(p) = c.perched(w) {
                        been.insert(format!("{:?}", p.spot));
                        assert!((p.x0 - 1.0..=p.x1 + 1.0).contains(&c.x) && (c.y - p.y).abs() < 20.0, "{p:?} {} {}", c.x, c.y);
                    }
                }
                // It never hangs about in the air.
                long = if matches!(c.body, Body::Air { .. } | Body::Climb { .. } | Body::Ready { .. }) { long + 1.0 / 60.0 } else { 0.0 };
                assert!(long < 4.0, "{:?} {:?}", c.body, c.act);
                slept += (c.act == Act::Peek) as u32;
            });
            touched.extend(Prop::ALL.into_iter().filter(|p| r.touched(*p)).map(|p| p as u8));
        }
        println!("{been:?} {touched:?}");
        assert_eq!(been.len(), 7, "{been:?}");
        assert!(slept > 0 && touched.contains(&(Prop::Ball as u8)) && touched.contains(&(Prop::Doll as u8)), "{touched:?}");
    }
    /// The room with this in its corner.
    fn stage(corner: usize) -> crate::room::Stage {
        let mut r = crate::room::Stage::new();
        r.decor.put(crate::decor::Slot::Corner, Some(corner));
        r.furnish();
        r
    }
    #[test]
    fn it_comes_to_where_you_click() {
        let h = Habits { s: 0.5, guests: false, ..H };
        for corner in 0..3 {
            let d = stage(corner).world.room().unwrap();
            for p in d.perches.iter().flatten().filter(|p| p.spot != Spot::Chest) {
                let mut r = stage(corner);
                let mut c = Cat::new(&r.world, &h, 5);
                c.come((p.x0 + p.x1) / 2.0, p.y - if p.spot.deep() { -8.0 } else { 45.0 }, &r.world, &h);
                let mut there = false;
                play_in_the_room(&mut c, &mut r, &h, 16.0, |c, _| there |= c.perch == Some(p.spot) && c.body == Body::Rest);
                assert!(there, "{p:?}");
            }
        }
        let d = stage(0).world.room().unwrap();
        for t in d.loose.iter().flatten() {
            let mut r = stage(0);
            let mut c = Cat::new(&r.world, &h, 5);
            c.come(t.at.0, t.at.1, &r.world, &h);
            let mut hit = false;
            for _ in 0..12 * 60 {
                r.furnish();
                c.step(1.0 / 60.0, &r.world, &h, &FAR);
                r.step(1.0 / 60.0, &std::mem::take(&mut c.events), &h);
                hit |= r.touched(t.what);
            }
            assert!(hit, "{:?}", t.what);
        }
    }
    /// It comes to see what a thing does: up to where you clicked, into the box, or to it on the floor.
    #[test]
    fn it_comes_to_see_what_happens() {
        let h = Habits { s: 0.5, guests: false, ..H };
        for corner in [0, 1, 2, 4] {
            let d = stage(corner).world.room().unwrap();
            let floor = (d.x0 + (d.x1 - d.x0) * 0.3, stage(corner).world.floor - 4.0, None);
            let up = d.perches.iter().flatten().filter(|p| p.spot != Spot::Chest).map(|p| ((p.x0 + p.x1) / 2.0, p.y - if p.spot.deep() { -8.0 } else { 20.0 }, Some(p.spot)));
            for (x, y, spot) in up.chain([floor]) {
                let mut r = stage(corner);
                let mut c = Cat::new(&r.world, &h, 5);
                c.marvel(x, y, Act::Wave, &r.world, &h);
                let mut there = false;
                play_in_the_room(&mut c, &mut r, &h, 16.0, |c, _| there |= c.perch == spot && c.body == Body::Rest && (c.x - x).abs() < 60.0);
                assert!(there, "{corner} {spot:?}");
            }
        }
    }
    #[test]
    fn it_comes_from_anywhere_to_anywhere() {
        let h = Habits { s: 0.5, guests: false, ..H };
        for corner in [1, 2] {
            let d = stage(corner).world.room().unwrap();
            let all: Vec<Perch> = d.perches.iter().flatten().copied().collect();
            for (from, to) in all.iter().flat_map(|a| all.iter().map(move |b| (a, b))).filter(|(a, b)| a.spot != b.spot && b.spot != Spot::Chest) {
                let mut r = stage(corner);
                let mut c = Cat::new(&r.world, &h, 70 + to.spot as u64);
                c.grab();
                (c.x, c.y) = ((from.x0 + from.x1) / 2.0, from.y - 10.0);
                c.let_go(&r.world, &h);
                play_in_the_room(&mut c, &mut r, &h, 1.5, |_, _| {});
                assert_eq!(c.perch, Some(from.spot));
                c.plan.clear();
                c.come((to.x0 + to.x1) / 2.0, to.y - if to.spot.deep() { -8.0 } else { 45.0 }, &r.world, &h);
                let mut there = false;
                play_in_the_room(&mut c, &mut r, &h, 22.0, |c, _| there |= c.body == Body::Rest && c.perch == Some(to.spot));
                assert!(there, "from {:?} to {:?}: {:?} {} {}", from.spot, to.spot, c.perch, c.x, c.y);
            }
        }
    }
    #[test]
    fn you_can_put_it_on_the_shelf() {
        let h = Habits { s: 0.5, guests: false, ..H };
        for (spot, corner) in [(Spot::Sill, 0), (Spot::Shelf, 0), (Spot::Rod, 0), (Spot::Closet, 0), (Spot::Carton, 1), (Spot::Pouf, 2)] {
            let mut r = stage(corner);
            let p = r.world.room().unwrap().perch(spot).unwrap();
            let mut c = Cat::new(&r.world, &h, 5);
            c.grab();
            c.carry((p.x0 + p.x1) / 2.0, p.y - 60.0 * h.s - 12.0, 1.0, &r.world, &h);
            c.body = Body::Held { vx: 0.0, vy: 0.0 };
            c.let_go(&r.world, &h);
            play_in_the_room(&mut c, &mut r, &h, 0.6, |_, _| {});
            assert_eq!((c.perch, c.body), (Some(spot), Body::Rest));
            // And when the room goes it is on its way at once.
            c.move_out(&sample(), &h);
            assert!(c.perch.is_none() && c.body != Body::Rest);
        }
    }
    #[test]
    fn what_you_take_away_it_does_not_stand_on() {
        use crate::decor::Slot;
        let h = Habits { s: 0.5, guests: false, ..H };
        for (slot, style, spot) in [(Slot::Corner, 1, Some(Spot::Carton)), (Slot::Corner, 2, Some(Spot::Pouf)), (Slot::Curtain, 0, Some(Spot::Rod)), (Slot::Tree, 0, None)] {
            let mut r = crate::room::Stage::new();
            r.decor.put(slot, Some(style));
            r.furnish();
            let g = r.world.grounds();
            let at = |s: Spot| r.world.room().unwrap().perch(s).map(|p| ((p.x0 + p.x1) / 2.0, p.y)).unwrap();
            // The highest ground in the room is the tree.
            let d = r.world.room().unwrap();
            let top = g.iter().filter(|g| g.x0 >= d.x0 && g.x1 <= d.x1).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
            let (x, y) = spot.map_or(((top.x0 + top.x1) / 2.0, top.y), at);
            let mut c = Cat::new(&r.world, &h, 5);
            c.grab();
            (c.x, c.y) = (x, y - 10.0);
            c.let_go(&r.world, &h);
            play_in_the_room(&mut c, &mut r, &h, 1.0, |_, _| {});
            assert_eq!(c.perch, spot);
            r.decor.put(slot, None);
            let mut down = false;
            play_in_the_room(&mut c, &mut r, &h, 1.4, |c, w| {
                let g = w.grounds();
                down |= c.body == Body::Rest && c.perch.is_none() && (c.y - g[under(&g, c.x)].y).abs() < 3.0;
            });
            assert!(down, "{slot:?}: {:?} {:?} {}", c.perch, c.body, c.y);
        }
    }
    #[test]
    fn it_finds_its_way_back_into_the_room() {
        let w = with_room();
        let mut c = Cat::new(&sample(), &H, 11);
        run(&mut c, &w, &H, &FAR, 20.0, |_| {});
        assert!(w.indoors(c.x));
    }
    #[test]
    fn every_toy_is_played_with() {
        let w = with_room();
        for toy in Toy::ALL {
            let mut c = Cat::new(&w, &H, 77);
            c.give(toy, (900.0, 900.0), (120.0, -100.0));
            let (mut hits, mut leaps, mut ate) = (0, 0, false);
            let mut was = Act::Sit;
            for i in 0..60 * 30 {
                let a = i as f32 / 60.0;
                let s = Sense { pointer: (880.0 + (a * 0.9).sin() * 120.0, 800.0 + (a * 1.7).sin() * 160.0), ..FAR };
                c.step(1.0 / 60.0, &w, &H, &s);
                assert!(c.x.is_finite() && c.y.is_finite() && w.indoors(c.x), "{toy:?} {} {}", c.x, c.y);
                if let Some(b) = c.ball {
                    assert!(w.indoors(b.x) && b.y < 990.0, "{toy:?} {} {}", b.x, b.y);
                }
                let paws = |a| matches!(a, Act::Swipe | Act::Box | Act::Dig | Act::Rake);
                hits += (paws(c.act) && !paws(was)) as u32;
                leaps += (c.act == Act::Jump && was != Act::Jump) as u32;
                ate |= c.act == Act::Eat;
                was = c.act;
            }
            match toy {
                Toy::Fish => assert!(ate && c.ball.is_none()),
                Toy::Cucumber => assert!(hits > 0, "{hits}"),
                Toy::Feather | Toy::Laser => assert!(hits > 0 && leaps > 2 && hits + leaps > 6, "{toy:?} {hits} {leaps}"),
                _ => assert!(hits > 3, "{toy:?} {hits}"),
            }
        }
    }
    #[test]
    fn the_mouse_is_hard_to_catch_and_to_hold() {
        let taskbar = World { islands: vec![], floor: 1020.0, ..sample() };
        for (n, w) in [sample(), with_room(), taskbar].iter().enumerate() {
            let (mut swipes, mut caught, mut held, mut slips, mut turns, mut fast, mut air, mut time) = (0, 0, 0.0f32, 0, 0, 0.0f32, 0, 0);
            for seed in 1..13 {
                let mut c = Cat::new(w, &H, seed * 977);
                let at = c.x + 120.0 * H.s * if seed % 2 == 0 { 1.0 } else { -1.0 };
                c.give(Toy::Mouse, (at.clamp(w.left + 60.0, w.right - 60.0), c.y - 40.0), (120.0, -100.0));
                let (mut act, mut gripped, mut way, mut most) = (c.act, false, 1.0, 0.0f32);
                run(&mut c, w, &H, &FAR, 34.0, |c| {
                    let b = c.ball.unwrap();
                    assert!(b.x.is_finite() && (w.left..=w.right).contains(&b.x) && b.y < w.bottom + 2.0, "{} {}", b.x, b.y);
                    swipes += (c.act == Act::Swipe && act != Act::Swipe) as u32;
                    let grip = c.grip > 0.0 && b.works.hold > 0.0;
                    caught += (grip && !gripped) as u32;
                    held += grip as u32 as f32 / 60.0;
                    turns += (b.way != way) as u32;
                    fast = fast.max(b.vx.abs() / H.s);
                    air += (b.vy < -40.0) as u32;
                    time += 1;
                    if grip {
                        most = most.max((b.x - c.x).abs() / H.s);
                    }
                    (act, gripped, way) = (c.act, grip, b.way);
                });
                assert!(most < 80.0, "it holds what is not there: {most}");
                slips += c.ball.unwrap().works.slips;
                // The spring runs down, and then it lies still.
                run(&mut c, w, &H, &FAR, 9.0, |_| {});
                let b = c.ball.unwrap();
                assert!(b.fun <= 0.0 && b.vx.abs() < 8.0, "{}", b.vx);
            }
            let time = time as f32 / 60.0;
            println!(
                "world {n}: {swipes} swipes, {caught} caught, {slips} slipped, held {:.0} %, turns {:.1}/s, fastest {fast:.0}, up {:.0} %",
                held / time * 100.0,
                turns as f32 / time,
                air as f32 / time / 0.6
            );
            assert!(caught > 5 && swipes > caught * 4 && slips * 10 >= caught * 8, "{n}: {swipes} {caught} {slips}");
            assert!(held < time * 0.25 && turns as f32 > time * 0.8 && fast > 380.0, "{n}: {held} {turns} {fast}");
        }
    }
    #[test]
    fn a_cucumber_is_a_fright() {
        let taskbar = World { islands: vec![], floor: 1020.0, ..sample() };
        // On its cushion, too, where it is a little higher than what lies beside it.
        let soft = |w: World| World { nest: crate::nest::plan(&w, &H, false).map(|n| crate::world::Nest { up: true, ..n }), ..w };
        for (n, w) in [sample(), with_room(), taskbar.clone(), corner(), soft(sample()), soft(taskbar), soft(corner())].iter().enumerate() {
            for seed in 0..12 {
                let mut c = Cat::new(w, &H, 300 + seed);
                run(&mut c, w, &H, &FAR, 6.0 + seed as f32, |_| {});
                if c.body != Body::Rest {
                    continue;
                }
                if n > 3 && seed < 6 {
                    c = Cat::new(w, &H, 300 + seed);
                }
                let from = c.y;
                c.surprise(w, &H);
                let b = c.ball.unwrap();
                assert!((b.x - c.x).abs() > 20.0 * H.s && b.x > w.left && b.x < w.right, "{n} {seed}");
                // Up it goes, within a few seconds, and away from it.
                let (mut top, mut t, mut first) = (from, 0.0, f32::MAX);
                let (mut hiss, mut hits, mut was) = (false, 0, Act::Sit);
                run(&mut c, w, &H, &FAR, 60.0, |c| {
                    t += 1.0 / 60.0;
                    if matches!(c.body, Body::Air { .. }) && c.act == Act::Arch {
                        first = first.min(t);
                        top = top.min(c.y);
                    }
                    hiss |= matches!(c.act, Act::Hiss | Act::Arch);
                    hits += (c.act == Act::Swipe && was != Act::Swipe) as u32;
                    was = c.act;
                    assert!(c.x > w.left && c.x < w.right && c.y <= w.base + 1.0, "{n} {seed}: {} {}", c.x, c.y);
                });
                assert!(first < 6.0 && top < from - 60.0 * H.s && hiss, "{n} {seed}: {first} s, {} high", from - top);
                // In the end it is not afraid of vegetables.
                assert!(hits > 0 && c.ball.is_none_or(|b| b.scares >= 2), "{n} {seed}: {hits}");
            }
        }
    }
    #[test]
    fn it_sniffs_with_its_nose() {
        let taskbar = World { islands: vec![], floor: 1020.0, ..sample() };
        let mut sniffs = [0; 2];
        for (n, w) in [sample(), with_room(), taskbar, corner()].iter().enumerate() {
            for seed in 0..36 {
                let mut c = Cat::new(w, &H, 300 + seed);
                run(&mut c, w, &H, &FAR, 6.0 + (seed % 12) as f32, |_| {});
                if c.body != Body::Rest {
                    continue;
                }
                let bug = seed % 2 == 1;
                match bug {
                    true => c.meet(Kind::Ladybug, w, &H),
                    false => c.surprise(w, &H),
                }
                let mut wrong = 0;
                run(&mut c, w, &H, &FAR, 40.0, |c| {
                    let at = match bug {
                        true => c.guest.as_ref().map(|g| g.x),
                        false => c.ball.filter(|b| !c.done && b.rest <= 0.0).map(|b| b.x),
                    };
                    let Some(d) = at.map(|x| (x - c.x) / H.s) else { return };
                    if c.act == Act::Sniff && c.trip.is_none() && c.plan.is_empty() && (12.0..60.0).contains(&d.abs()) {
                        sniffs[bug as usize] += 1;
                        // A ladybug may walk past under its nose. It sees that in the next moment.
                        wrong = if d.signum() == c.faces { 0 } else { wrong + 1 };
                        assert!(wrong <= bug as u32, "{n} {seed}: it sniffs with its back to it, {d}");
                    }
                });
            }
        }
        assert!(sniffs.iter().all(|n| *n > 300), "{sniffs:?}");
    }
    /// What it says in so many seconds, and what it does meanwhile.
    fn listen(c: &mut Cat, w: &World, h: &Habits, secs: f32) -> Vec<(usize, Act)> {
        let mut before = None;
        (0..(secs * 60.0) as u32)
            .filter_map(|_| {
                c.step(1.0 / 60.0, w, h, &FAR);
                let now = c.says.filter(|s| s.1 > 0.0).map(|s| s.0);
                let new = now.filter(|_| now != before);
                before = now;
                new.map(|s| (s, c.act))
            })
            .collect()
    }
    #[test]
    fn it_calls_now_and_then_but_not_in_its_sleep() {
        for w in [sample(), with_room()] {
            let mut calls = 0;
            for seed in 0..4 {
                let all = listen(&mut Cat::new(&w, &H, 900 + seed), &w, &H, 900.0);
                calls += all.iter().filter(|(s, a)| *a == Act::Meow && (*s == words::SING || words::CALLS.iter().any(|c| c.0 == *s))).count();
            }
            // An hour in all. Often enough to be noticed, and not a nuisance.
            assert!((10..90).contains(&calls), "{calls}");
            let mut c = Cat::new(&w, &H, 900);
            put_to_bed(&mut c, &w, &H);
            let all = listen(&mut c, &w, &H, 600.0);
            assert!(all.is_empty(), "{all:?}");
        }
    }
    /// Hungry all the time, it still is to be heard, and what it lacks is still to be seen.
    #[test]
    fn a_hungry_one_still_mews() {
        let w = sample();
        let (mut cries, mut signs) = (0, 0);
        for seed in 0..12 {
            let mut c = sitting(&w, &QUIET);
            c.dice = Dice::new(seed + 1);
            for _ in 0..4 {
                c.needs.full = 0.3;
                (c.says, c.quiet, c.body) = (None, 0.0, Body::Rest);
                c.act(Act::Sit, 9.0);
                c.says = None;
                c.call(0.0, &QUIET, &FAR);
                match c.says.map(|s| words::WORDS[s.0]) {
                    Some(words::Word::Noise(..)) => cries += 1,
                    Some(words::Word::Picture(_)) => signs += 1,
                    None => {}
                }
            }
        }
        assert!(cries >= 12 && signs >= 12, "{cries} {signs}");
    }
    #[test]
    fn what_it_does_has_a_word() {
        let w = sample();
        for (act, word) in [(Act::Purr, words::PURR), (Act::Eat, words::CRUNCH), (Act::Yawn, words::YAWN), (Act::Hiss, 4), (Act::Sneeze, 5), (Act::Hiccup, 7), (Act::Arch, words::GRR), (Act::Grumpy, words::GRR)] {
            let mut c = sitting(&w, &QUIET);
            c.says = None;
            c.perform(act, &w);
            let all = listen(&mut c, &w, &QUIET, 1.4);
            assert_eq!(all.iter().filter(|a| a.0 == word).count(), 1, "{act:?}: {all:?}");
        }
    }
    #[test]
    fn toys_go_back_into_the_box() {
        for w in [sample(), with_room()] {
            for toy in Toy::ALL.into_iter().filter(|t| *t != Toy::Fish) {
                let mut c = Cat::new(&w, &H, 77);
                c.give(toy, (900.0, 900.0), (120.0, -100.0));
                // Nobody plays with the ones on the end of your hand here.
                run(&mut c, &w, &H, &FAR, if toy.led() { IDLES } else { STAYS } - 1.0, |_| {});
                assert!(c.ball.is_some_and(|b| b.there() == 1.0), "{toy:?} is gone too early");
                if !toy.led() {
                    // Your hand takes it, however long, and then it begins again.
                    for _ in 0..60 * 90 {
                        c.hold_ball(900.0, 850.0, 1.0 / 60.0, &w);
                        c.step(1.0 / 60.0, &w, &H, &FAR);
                    }
                    assert!(c.ball.is_some_and(|b| b.held), "{toy:?} is gone out of the hand");
                    c.throw_ball(&H);
                    run(&mut c, &w, &H, &FAR, STAYS - 1.0, |_| {});
                    assert!(c.ball.is_some(), "{toy:?} is gone too early after that");
                }
                let mut fades = false;
                run(&mut c, &w, &H, &FAR, 1.1, |c| fades |= c.ball.is_some_and(|b| b.there() < 0.5));
                assert!(fades && c.ball.is_none(), "{toy:?} is still there");
            }
        }
    }
    /// As long as your hand plays, one on the end of it has the whole minute.
    #[test]
    fn a_hand_that_plays_keeps_its_toy() {
        let w = sample();
        for toy in [Toy::Feather, Toy::Laser] {
            let mut c = Cat::new(&w, &H, 77);
            c.give(toy, (900.0, 900.0), (0.0, 0.0));
            let mut gone = 0.0;
            for i in 0..60 * 70 {
                let a = i as f32 / 60.0;
                c.step(1.0 / 60.0, &w, &H, &Sense { pointer: (900.0 + (a * 1.3).sin() * 200.0, 900.0), ..FAR });
                if c.ball.is_none() {
                    gone = a;
                    break;
                }
            }
            assert!((STAYS - 1.0..STAYS + 1.0).contains(&gone), "{toy:?} {gone}");
        }
    }
    #[test]
    fn a_toy_goes_as_well_when_nobody_can_see_it() {
        let w = sample();
        for toy in Toy::ALL {
            let mut c = Cat::new(&w, &H, 77);
            c.give(toy, (900.0, 900.0), (0.0, 0.0));
            c.ages(STAYS - 1.0);
            assert!(c.ball.is_some(), "{toy:?}");
            c.ages(1.5);
            assert!(c.ball.is_none(), "{toy:?}");
        }
    }
    #[test]
    fn it_hisses_at_the_cucumber_and_not_the_other_way() {
        let taskbar = World { islands: vec![], floor: 1020.0, ..sample() };
        for (n, w) in [sample(), with_room(), taskbar, corner()].iter().enumerate() {
            for seed in 0..36 {
                let mut c = Cat::new(w, &H, 300 + seed);
                run(&mut c, w, &H, &FAR, 6.0 + (seed % 12) as f32, |_| {});
                if c.body != Body::Rest {
                    continue;
                }
                c.surprise(w, &H);
                // The pointer that has brought it is still there, and the cat likes to look at pointers.
                let x = c.ball.unwrap().x;
                let near = [FAR, Sense { pointer: (x, c.y - 60.0), ..FAR }, Sense { pointer: (x + 90.0, c.y - 60.0), ..FAR }][seed as usize % 3];
                let mut cross = 0;
                run(&mut c, w, &H, &near, 40.0, |c| {
                    let Some(b) = c.ball.filter(|_| !c.done) else { return };
                    let d = b.x - c.x;
                    if matches!(c.act, Act::Arch | Act::Hiss | Act::Startle) && d.abs() > 12.0 {
                        cross += 1;
                        assert!(d.signum() == c.faces, "{n} {seed}: {:?} {:?} with its back to it, {d}", c.act, c.body);
                    }
                });
                // In one of the scenes it only starts, leaps and cowers.
                assert!(cross > 10, "{n} {seed}: {cross}");
            }
        }
    }
    #[test]
    fn it_shows_what_you_ask_for() {
        let asked = || Act::ALL.iter().copied().filter(|a| !matches!(a, Act::Fall | Act::Land | Act::Dangle));
        let place = crate::nest::plan(&sample(), &H, false).unwrap();
        let cushion = World { nest: Some(crate::world::Nest { up: true, ..place }), ..sample() };
        for (i, w) in [sample(), with_room(), cushion].iter().enumerate() {
            for a in asked() {
                // While it sleeps, plays, or has a guest.
                for busy in 0..4 {
                    let mut c = Cat::new(w, &H, 40 + busy);
                    run(&mut c, w, &H, &FAR, 6.0, |_| {});
                    match busy {
                        1 => c.lull(),
                        2 => c.give(Toy::Yarn, (c.x - 90.0, c.y - 60.0), (0.0, 0.0)),
                        3 => c.meet(Kind::Mouse, w, &H),
                        _ => {}
                    }
                    run(&mut c, w, &H, &FAR, 0.7, |_| {});
                    c.perform(a, w);
                    let mut seen = 0;
                    run(&mut c, w, &H, &FAR, if matches!(a, Act::Climb | Act::Nudge) { 8.0 } else { 3.0 }, |c| seen += (c.act == a) as u32);
                    assert!(seen > 12, "world {i}, busy {busy}, {a:?}: {seen}");
                }
            }
        }
    }
    #[test]
    fn it_knocks_things_over() {
        let bar = World { islands: vec![], floor: 1020.0, ..sample() };
        let soft = World { nest: crate::nest::plan(&bar, &H, false).map(|n| crate::world::Nest { up: true, ..n }), ..bar.clone() };
        let (mut kinds, mut low) = (HashSet::new(), 0);
        for (n, w) in [sample(), bar, soft, corner()].iter().enumerate() {
            for seed in 0..12 {
                let mut c = Cat::new(w, &H, 900 + seed);
                run(&mut c, w, &H, &FAR, 5.0, |_| {});
                c.perform(Act::Nudge, w);
                let (mut stood, mut broke, mut from, mut far, mut react) = (false, 0.0f32, None, 0.0f32, HashSet::new());
                let mut t = 0.0;
                run(&mut c, w, &H, &FAR, 45.0, |c| {
                    t += 1.0 / 60.0;
                    let Some(i) = &c.ware else { return };
                    match i.stage {
                        Stage::Stands => {
                            stood = true;
                            let x = *from.get_or_insert(i.x);
                            far = far.max((i.x - x).abs() / H.s);
                            assert!((c.x - i.x) * i.way < 0.0 || c.trip.is_some() || i.off, "{n} {seed}: the cat is beyond it");
                        }
                        Stage::Broken => {
                            if broke == 0.0 {
                                broke = t;
                                kinds.insert(i.kind);
                                low += (i.y > c.y + 10.0) as u32;
                            }
                            react.insert(c.act);
                        }
                        _ => {}
                    }
                });
                assert!(stood && broke > 0.0 && broke < 32.0, "{n} {seed}: stood {stood}, broke after {broke} s");
                assert!(far > 5.0 && react.contains(&Act::Startle), "{n} {seed}: pushed {far}, {react:?}");
                assert!(c.ware.is_none());
            }
        }
        assert!(kinds.len() == 2 && low > 3, "{kinds:?} {low}");
    }
    #[test]
    fn a_click_stops_it_in_time() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 6);
        run(&mut c, &w, &H, &FAR, 5.0, |_| {});
        c.perform(Act::Nudge, &w);
        for _ in 0..1200 {
            c.step(1.0 / 60.0, &w, &H, &FAR);
            if c.act == Act::Nudge {
                break;
            }
        }
        assert_eq!(c.act, Act::Nudge);
        c.poke();
        assert!(skits::INNOCENT.iter().any(|s| c.plan.iter().eq(s.1.iter())));
        let mut broke = false;
        run(&mut c, &w, &H, &FAR, 4.0, |c| broke |= c.ware.as_ref().is_some_and(|i| i.stage != Stage::Stands));
        assert!(!broke && c.ware.is_none());
    }
    #[test]
    fn mischief_comes_by_itself_if_things_may_drop_by() {
        let w = sample();
        for guests in [true, false] {
            let h = Habits { guests, ..H };
            let mut c = Cat::new(&w, &h, 21);
            let (mut n, mut was) = (0, false);
            run(&mut c, &w, &h, &FAR, 1200.0, |c| {
                let broken = c.ware.as_ref().is_some_and(|i| i.stage == Stage::Broken);
                n += (broken && !was) as u32;
                was = broken;
            });
            println!("broken in 20 minutes: {n}");
            assert!(if guests { (3..16).contains(&n) } else { n == 0 }, "{n}");
        }
    }
    #[test]
    fn after_the_show_it_has_a_life_of_its_own() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 8);
        c.perform(Act::Dance, &w);
        run(&mut c, &w, &H, &FAR, 12.0, |_| {});
        assert!(!c.shows);
        c.give(Toy::Yarn, (c.x - 90.0, c.y - 60.0), (0.0, 0.0));
        let mut plays = false;
        run(&mut c, &w, &H, &FAR, 8.0, |c| plays |= c.act == Act::Swipe);
        assert!(plays);
        // A click ends it before its time.
        c.perform(Act::Sleep, &w);
        run(&mut c, &w, &H, &FAR, 1.0, |_| {});
        assert_eq!(c.act, Act::Sleep);
        c.poke();
        assert!(!c.shows);
    }
    #[test]
    fn it_does_many_different_things() {
        // An hour or so with each breed: on the bar, and in the room.
        let mut all = HashSet::new();
        for kind in 0..skits::QUIRKS.len() {
            let h = Habits { kind, ..H };
            let mut own = HashSet::new();
            for (w, seed) in [(sample(), 31), (with_room(), 97)] {
                let mut c = Cat::new(&w, &h, seed + kind as u64 * 7919);
                run(&mut c, &w, &h, &FAR, 900.0, |c| {
                    own.insert(c.act);
                });
            }
            assert!(own.len() > 38, "{kind}: {}", own.len());
            all.extend(own);
        }
        assert!(all.len() > 58, "{}", all.len());
    }
    #[test]
    fn it_washes_and_plays_by_itself_before_long() {
        // Longest wait, in seconds, whatever its mood: on the bar, and in the room.
        for (mood, most) in [(Mood::Calm, 420.0), (Mood::Normal, 240.0), (Mood::Lively, 180.0)] {
            for (w, seed) in [(sample(), 3), (with_room(), 4), (sample(), 5)] {
                let h = Habits { mood, ..H };
                let mut c = Cat::new(&w, &h, seed);
                let (mut washed, mut played, mut waits) = (0.0f32, 0.0f32, (0.0f32, 0.0f32));
                let (mut times, mut seen) = ((0, 0), HashSet::new());
                let (mut was, mut hid) = (c.act, false);
                run(&mut c, &w, &h, &FAR, 1500.0, |c| {
                    let (wash, play) = (skits::washes(c.act), matches!(c.act, Act::Circle | Act::Catch | Act::Bat | Act::Skid | Act::Crouch | Act::Pounce | Act::Spin));
                    times.0 += (wash && !skits::washes(was)) as u32;
                    times.1 += (play && was != c.act) as u32;
                    washed = if wash || !c.awake() || c.drowsy() { 0.0 } else { washed + 1.0 / 60.0 };
                    played = if play || !c.awake() || c.drowsy() { 0.0 } else { played + 1.0 / 60.0 };
                    waits = (waits.0.max(washed), waits.1.max(played));
                    hid |= c.low;
                    was = c.act;
                    seen.insert(c.act);
                });
                println!("{mood:?} {seed}: washed {} times, waited {:.0}; played {} times, waited {:.0}; {}", times.0, waits.0, times.1, waits.1, seen.len());
                assert!(waits.0 < most && waits.1 < most, "{mood:?} {seed}: {waits:?}");
            }
        }
    }
    #[test]
    fn it_leaves_its_cushion_for_a_race() {
        let bar = World { islands: vec![], floor: 1020.0, ..sample() };
        let w = World { nest: crate::nest::plan(&bar, &H, false).map(|n| crate::world::Nest { up: true, ..n }), ..bar };
        assert!(w.nest.is_some());
        let (mut far, mut slid) = (0.0f32, 0.0f32);
        for seed in 0..6 {
            let mut c = Cat::new(&w, &QUIET, seed);
            let at = c.x;
            for _ in 0..8 {
                // Only games, one after the other.
                (c.alone, c.itch, c.bored, c.stops) = (0.0, 99.0, 99.0, 0);
                run(&mut c, &w, &QUIET, &FAR, 12.0, |c| {
                    far = far.max((c.x - at).abs() / H.s);
                    if c.act == Act::Skid {
                        slid = slid.max((c.x - at).abs() / H.s);
                    }
                });
            }
        }
        assert!(far > 150.0 && slid > 90.0, "{far} {slid}");
    }
    #[test]
    fn it_skids_but_not_off_its_ground() {
        let w = sample();
        let wide = w.grounds().into_iter().max_by(|a, b| (a.x1 - a.x0).total_cmp(&(b.x1 - b.x0))).unwrap();
        let middle = (wide.x0 + wide.x1) / 2.0;
        for (at, way) in [(middle, 1.0f32), (w.right - 30.0, 1.0), (w.left + 30.0, -1.0)] {
            let mut c = sitting(&w, &QUIET);
            (c.x, c.faces) = (at, way);
            c.y = w.grounds()[under(&w.grounds(), at)].y;
            run(&mut c, &w, &QUIET, &FAR, 0.2, |_| {});
            c.plan.clear();
            let from = c.x;
            c.act(Act::Skid, 1.1);
            let mut fell = false;
            run(&mut c, &w, &QUIET, &FAR, 1.0, |c| fell |= c.body != Body::Rest);
            assert!(!fell && (c.x - from) * way >= 0.0, "{at}: {from} {}", c.x);
            assert!(at != middle || (c.x - from).abs() > 15.0, "{from} {}", c.x);
        }
    }
    #[test]
    fn it_does_not_repeat_itself() {
        let mut c = Cat::new(&sample(), &H, 5);
        let mut last = VecDeque::new();
        for _ in 0..200 {
            c.scene(skits::IDLE, 1.0);
            last = c.plan.clone();
        }
        assert!(!last.is_empty() && c.lately.iter().collect::<HashSet<_>>().len() > 4);
    }
    #[test]
    fn clicking_too_often_makes_it_cross() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 5);
        let mut cross = false;
        for _ in 0..12 {
            c.poke();
            run(&mut c, &w, &H, &FAR, 0.4, |c| cross |= matches!(c.act, Act::Hiss | Act::Sulk | Act::Arch | Act::Box));
        }
        assert!(cross);
    }
    /// It sits there and has nothing in mind.
    fn sitting(w: &World, h: &Habits) -> Cat {
        let mut c = Cat::new(w, h, 5);
        run(&mut c, w, h, &FAR, 1.0, |_| {});
        c.plan.clear();
        c.act(Act::Sit, 60.0);
        run(&mut c, w, h, &FAR, 1.0, |_| {});
        assert_eq!(c.act, Act::Sit);
        c
    }
    /// What it does while the hand goes where `at` says.
    fn led(c: &mut Cat, w: &World, h: &Habits, secs: f32, at: impl Fn(&Cat, f32) -> (f32, f32)) -> HashSet<Act> {
        let mut seen = HashSet::new();
        for i in 0..(secs * 60.0) as usize {
            let pointer = at(c, i as f32 / 60.0);
            c.step(1.0 / 60.0, w, h, &Sense { pointer, ..FAR });
            seen.insert(c.act);
        }
        seen
    }
    const QUIET: Habits = Habits { mood: Mood::Normal, hunts: false, ..H };

    #[test]
    fn it_comes_to_you_when_it_misses_you() {
        let bar = World { islands: vec![], floor: 1020.0, ..sample() };
        for (w, at) in [(sample(), 500.0), (bar.clone(), 420.0), (bar, 1500.0)] {
            for (lonely, idle, comes) in [(1.0, 0.0, true), (0.0, 0.0, false), (1.0, 200.0, false)] {
                let s = Sense { pointer: (at, 300.0), idle, night: false };
                let mut c = sitting(&w, &QUIET);
                (c.mind.lonely, c.shyness, c.itch, c.alone, c.bored) = (lonely, 0.0, 99.0, 99.0, 99.0);
                c.left = 0.0;
                let mut asked = false;
                run(&mut c, &w, &QUIET, &s, 14.0, |c| {
                    let near = (c.x - at).abs() < 130.0;
                    asked |= near && matches!(c.act, Act::LookUp | Act::Rub | Act::Wave | Act::Flop);
                });
                assert_eq!(asked, comes, "{at} {lonely} {idle}: {}", c.x);
                // Once is enough for a while.
                assert!(!comes || c.shyness > 200.0);
            }
        }
    }
    #[test]
    fn a_stroke_teaches_it_and_a_shake_does_too() {
        let w = sample();
        let often = |c: &Cat| {
            let mut c = c.clone();
            (0..3000)
                .filter(|_| {
                    c.lately.clear();
                    c.scene(skits::POKED, 1.0);
                    c.plan.front().is_some_and(|s| matches!(s, Step::Do(Act::Wave, _)))
                })
                .count()
        };
        let plain = often(&sitting(&w, &QUIET));
        let mut good = sitting(&w, &QUIET);
        let mut bad = good.clone();
        for _ in 0..10 {
            for (c, nice) in [(&mut good, true), (&mut bad, false)] {
                c.plan = [Step::Do(Act::Wave, 1.0), Step::Do(Act::Sit, 30.0)].into();
                (c.left, c.trip) = (0.0, None);
                (c.itch, c.alone, c.bored) = (99.0, 99.0, 99.0);
                (c.hand.fond, c.hand.enough) = (0.0, 0.0);
                // Each time on another day.
                (c.temper, c.upset) = (Temper::default(), false);
                run(c, &w, &QUIET, &FAR, 1.8, |_| {});
                if nice {
                    led(c, &w, &QUIET, 1.5, |c, t| (c.x + (t * 24.0).sin() * 16.0 * H.s, c.y - 40.0 * H.s));
                } else {
                    c.grab();
                    c.shakes = 9.0;
                    c.let_go(&w, &QUIET);
                    c.shakes = 0.0;
                }
                run(c, &w, &QUIET, &FAR, 4.0, |_| {});
            }
        }
        assert!(good.mind.bond.points() > 20.5 && bad.mind.bond.points() == 20.0, "{} {}", good.mind.bond.points(), bad.mind.bond.points());
        let (more, less) = (often(&good), often(&bad));
        assert!(more * 10 > plain * 13 && less * 10 < plain * 8, "{less} {plain} {more}");
    }
    #[test]
    fn caught_with_a_paw_on_the_glass_it_mends_its_ways() {
        let mut m = Mind::default();
        (0..6).for_each(|_| m.scold(Act::Nudge));
        assert!(m.fancy(Act::Nudge) < 0.5);
    }
    #[test]
    fn whatever_it_is_like_it_stays_a_cat() {
        let w = sample();
        for seed in 0..10 {
            let mut c = Cat::new(&w, &H, 5 + seed * 7919);
            c.mind = Mind::born(seed * 104_729);
            // The most loved cat, and one that nobody was ever kind to.
            c.mind.bond = Bond::of(if seed % 2 == 0 { 100.0 } else { 0.0 });
            for a in Act::ALL {
                c.mind.did(*a);
                if seed % 2 == 0 {
                    c.mind.joy(1.0)
                } else {
                    c.mind.woe(1.0)
                }
                c.mind.live(4.0, true, false, true);
            }
            let (mut seen, mut slept) = (HashSet::new(), 0.0);
            run(&mut c, &w, &H, &FAR, 1200.0, |c| {
                assert!(c.x > 0.0 && c.x < 1920.0 && c.y < w.floor + 1.0);
                seen.insert(c.act);
                slept += !c.awake() as u32 as f32 / 60.0;
            });
            assert!(seen.len() > 34 && slept < 900.0, "{seed}: {} {slept}", seen.len());
        }
    }
    #[test]
    fn two_clicks_ask_for_a_trick() {
        let w = sample();
        let tricks: Vec<Act> = skits::TRICKS.iter().filter_map(|s| if let Step::Do(a, _) = s.1[0] { Some(a) } else { None }).collect();
        for gap in [0.15, 0.8] {
            let mut c = sitting(&w, &QUIET);
            c.poke();
            run(&mut c, &w, &QUIET, &FAR, gap, |_| {});
            c.poke();
            let plan = c.plan.clone();
            let trick = skits::TRICKS.iter().any(|s| plan.iter().eq(s.1.iter()));
            assert_eq!(trick, gap < 0.3, "{gap}");
            run(&mut c, &w, &QUIET, &FAR, 0.2, |_| {});
            assert!(!trick || tricks.contains(&c.act));
        }
    }
    #[test]
    fn a_somersault_goes_once_round_and_ends_on_its_paws() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        c.scene(&[(1.0, &[Step::Do(Act::Flip, 1.85), Step::Do(Act::Sit, 9.0)])], 1.0);
        let (mut over, mut high, mut dips) = (false, 0.0f32, 0);
        run(&mut c, &w, &QUIET, &FAR, 1.8, |c| {
            over |= c.picture().flip.cos() < -0.9;
            high = high.max(c.shape.air);
            dips += c.events.len();
        });
        assert!(over && high > 35.0 && dips > 0, "{over} {high} {dips}");
        run(&mut c, &w, &QUIET, &FAR, 2.0, |_| {});
        assert!(c.act == Act::Sit && c.picture().flip.cos() > 0.999 && c.shape.air < 0.5);
    }
    #[test]
    fn a_brush_makes_it_shine() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        let mut brushed = false;
        for _ in 0..12 {
            c.brush(1.0, &QUIET);
            brushed |= skits::BRUSHED.iter().any(|s| c.plan.iter().eq(s.1.iter()));
            run(&mut c, &w, &QUIET, &FAR, 0.12, |_| {});
        }
        assert!(brushed);
        // Asleep it stays asleep.
        put_to_bed(&mut c, &w, &QUIET);
        (0..20).for_each(|_| c.brush(1.0, &QUIET));
        run(&mut c, &w, &QUIET, &FAR, 1.0, |_| {});
        assert!(c.lulled && c.act == Act::Sleep);
    }
    #[test]
    fn it_sniffs_a_finger_and_follows_circles() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        let nose = |c: &Cat| (c.x + (c.shape.head_x + 10.0) * c.face * H.s, c.y + (c.shape.head_y + 4.0) * H.s);
        let at = nose(&c);
        let seen = led(&mut c, &w, &QUIET, 2.6, |_, _| at);
        assert!(seen.contains(&Act::Sniff), "{seen:?}");
        // Passing by is no finger.
        let mut c = sitting(&w, &QUIET);
        let seen = led(&mut c, &w, &QUIET, 2.6, |c, t| (c.x - 300.0 + t * 200.0, c.y - 200.0));
        assert!(!seen.contains(&Act::Sniff) && !seen.contains(&Act::Spin), "{seen:?}");
        let mut c = sitting(&w, &QUIET);
        let seen = led(&mut c, &w, &QUIET, 6.0, |c, t| (c.x + (t * 6.3).cos() * 72.0 * H.s, c.y - 42.0 * H.s + (t * 6.3).sin() * 72.0 * H.s));
        assert!(seen.contains(&Act::Spin) && seen.contains(&Act::Flat), "{seen:?}");
    }
    #[test]
    fn it_has_enough_of_stroking_some_day() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        let hand = |c: &Cat, t: f32| (c.x + (t * 24.0).sin() * 16.0 * H.s, c.y - 40.0 * H.s);
        let seen = led(&mut c, &w, &QUIET, 8.0, hand);
        assert!(c.act == Act::Purr && !seen.contains(&Act::Hiss), "{seen:?}");
        led(&mut c, &w, &QUIET, 7.0, hand);
        assert!(c.act != Act::Purr && c.hand.enough > 0.0, "{:?}", c.act);
    }
    #[test]
    fn its_fur_stands_up_when_stroked_the_wrong_way() {
        let w = sample();
        // From the tail to the head, lifted, and again. The other way round it only likes it.
        for against in [true, false] {
            let mut c = sitting(&w, &QUIET);
            let mut puff = 0.0f32;
            for i in 0..240 {
                let k = (i % 40) as f32 / 40.0;
                let x = if against { k * 60.0 - 30.0 } else { 30.0 - k * 60.0 } * c.faces;
                // On the way back the hand is above it.
                let pointer = if i % 40 == 39 { (c.x - x * H.s, c.y - 150.0 * H.s) } else { (c.x + x * H.s, c.y - 40.0 * H.s) };
                c.step(1.0 / 60.0, &w, &QUIET, &Sense { pointer, ..FAR });
                puff = puff.max(c.shape.puff);
            }
            assert_eq!(puff > 0.5, against, "{puff}");
        }
    }
    #[test]
    fn rubbed_quickly_it_crackles_and_calms_down() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        let seen = led(&mut c, &w, &QUIET, 4.0, |c, t| (c.x + (t * 60.0).sin() * 26.0 * H.s, c.y - 40.0 * H.s));
        assert!(seen.contains(&Act::Fluff), "{seen:?}");
        assert!(c.shape.puff > 0.3);
        run(&mut c, &w, &QUIET, &FAR, 14.0, |_| {});
        assert!(c.shape.puff < 0.05, "{}", c.shape.puff);
    }
    #[test]
    fn a_belly_can_be_a_trap() {
        let w = sample();
        let mut trapped = 0;
        for i in 0..20 {
            let mut c = sitting(&w, &QUIET);
            c.dice = Dice::new(77 + i * 991);
            c.act(Act::Belly, 60.0);
            let seen = led(&mut c, &w, &QUIET, 3.0, |c, t| (c.x + (t * 24.0).sin() * 16.0 * H.s, c.y - 30.0 * H.s));
            trapped += seen.contains(&Act::Kick) as u32;
        }
        assert!((3..18).contains(&trapped), "{trapped}");
    }
    #[test]
    fn it_likes_to_be_held_gently() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        c.grab();
        let (x, y) = (c.x - 200.0, c.y - 200.0);
        for _ in 0..240 {
            c.carry(x, y, 1.0 / 60.0, &w, &QUIET);
            c.step(1.0 / 60.0, &w, &QUIET, &FAR);
        }
        assert!(c.hand.snug > SNUG && c.picture().glad == 1.0 && c.motes.iter().any(|m| m.kind == Bit::Heart));
        c.let_go(&w, &QUIET);
        assert!(skits::CUDDLED.iter().any(|s| c.plan.iter().eq(s.1.iter())) && c.hand.thrown == 0.0);
    }
    #[test]
    fn thrown_up_it_turns_over_once() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        c.grab();
        let (x, y) = (c.x - 200.0, c.y - 60.0);
        for i in 0..14 {
            c.carry(x, y - i as f32 * 18.0, 1.0 / 60.0, &w, &QUIET);
            c.step(1.0 / 60.0, &w, &QUIET, &FAR);
        }
        c.let_go(&w, &QUIET);
        let mut over = false;
        run(&mut c, &w, &QUIET, &FAR, 2.0, |c| over |= c.picture().flip.cos() < -0.9);
        assert!(over && c.hand.thrown == 0.0 && c.picture().flip.cos() > 0.999);
    }
    #[test]
    fn it_tells_you_to_take_a_break() {
        let w = sample();
        let mut c = sitting(&w, &QUIET);
        c.hand.work = WORK - 1.0;
        let mut said = false;
        run(&mut c, &w, &QUIET, &FAR, 3.0, |c| said |= c.says.is_some_and(|s| s.0 == 14));
        assert!(said && c.hand.work < 10.0);
        // Whoever was away has had one.
        c.hand.work = WORK - 1.0;
        run(&mut c, &w, &QUIET, &Sense { idle: 200.0, ..FAR }, 0.1, |_| {});
        assert_eq!(c.hand.work, 0.0);
    }
    #[test]
    fn a_rushing_pointer_frightens_it() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 5);
        c.nerves = 0.0;
        let mut fright = false;
        for i in 0..40 {
            let s = Sense { pointer: (c.x - 900.0 + (i % 12) as f32 * 160.0, c.y - 40.0), ..FAR };
            c.step(1.0 / 60.0, &w, &H, &s);
            fright |= c.act == Act::Startle;
        }
        assert!(fright);
    }
    #[test]
    fn it_runs_off_the_screen_at_the_end() {
        let w = sample();
        for right in [true, false] {
            let h = Habits { home_right: right, ..H };
            let mut c = Cat::new(&w, &h, 5);
            c.leave(&w, &h);
            run(&mut c, &w, &h, &FAR, 6.0, |_| {});
            assert!(if right { c.x > w.right + 60.0 } else { c.x < w.left - 60.0 }, "{}", c.x);
        }
    }
    /// First one can see that it is sleepy, then it sleeps for a good while, and then it is up again, and stretches.
    #[test]
    fn it_is_sleepy_then_it_sleeps_and_then_it_is_rested() {
        for seed in 1..9 {
            let w = sample();
            let mut c = sitting(&w, &QUIET);
            (c.dice, c.mind.sleepy) = (Dice::new(seed * 0x9e37_79b9_7f4a), 0.75);
            let full = |c: &mut Cat| (c.needs.full, c.needs.wet) = (0.9, 0.9);
            let (mut signs, mut lids, mut sleepy, mut games) = (0, 1.0f32, 0.0, 0);
            let mut was = c.act;
            while c.awake() || c.mind.sleepy < 0.7 {
                full(&mut c);
                run(&mut c, &w, &QUIET, &FAR, 0.5, |c| {
                    let new = c.act != was;
                    was = c.act;
                    signs += (new && matches!(c.act, Act::Yawn | Act::Nod | Act::Blink)) as u32;
                    if c.drowsy() {
                        sleepy += 1.0 / 60.0;
                        lids = lids.min(if matches!(c.act, Act::Sit | Act::Loaf) { c.picture().eye } else { 1.0 });
                        games += (new && matches!(c.act, Act::Pounce | Act::Catch | Act::Skid)) as u32;
                    }
                });
                assert!(sleepy < 900.0, "{seed}: {:?} {}", c.act, c.mind.sleepy);
            }
            assert!(sleepy > 60.0 && signs >= 2 && lids < 0.72 && games <= 1, "{seed}: {sleepy} {signs} {lids} {games}");
            let (mut slept, mut how) = (0.0, HashSet::new());
            while !c.awake() {
                full(&mut c);
                run(&mut c, &w, &QUIET, &FAR, 0.5, |c| _ = how.insert(c.act));
                slept += 0.5;
                assert!(slept < 45.0 * 60.0);
            }
            assert!(slept > 10.0 * 60.0 && c.mind.sleepy < 0.1 && how.len() >= 3, "{seed}: {slept} {} {how:?}", c.mind.sleepy);
            let mut stretched = false;
            run(&mut c, &w, &QUIET, &FAR, 9.0, |c| stretched |= matches!(c.act, Act::Stretch | Act::Rake));
            assert!(stretched, "{seed}");
        }
    }
    /// Hunger gets it up, unless it has only just fallen asleep.
    #[test]
    fn hunger_wakes_it() {
        for (sleepy, wakes) in [(0.4, true), (0.9, false)] {
            let w = sample();
            let mut c = sitting(&w, &QUIET);
            (c.mind.sleepy, c.needs.full, c.care.asks) = (sleepy, 0.3, 0.0);
            c.act(Act::Sleep, 5.0);
            let mut asks = false;
            run(&mut c, &w, &QUIET, &FAR, 40.0, |c| asks |= c.care.asking.is_some());
            assert_eq!(asks, wakes, "{sleepy}: {:?}", c.act);
        }
    }
    #[test]
    fn it_sleeps_while_nobody_is_there() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 2);
        run(&mut c, &w, &H, &Sense { idle: 900.0, ..FAR }, 90.0, |_| {});
        assert!(!c.awake() && !c.out(&w, &H));
        // It is up at once. Later it may well go back to bed.
        run(&mut c, &w, &H, &FAR, 6.0, |_| {});
        assert!(c.awake());
    }
    #[test]
    fn a_taskbar_alone_is_enough() {
        let w = World { islands: vec![], floor: 1020.0, ..sample() };
        let mut c = Cat::new(&w, &H, 4);
        let mut far = 0.0f32;
        run(&mut c, &w, &H, &FAR, 200.0, |c| far = far.max(1900.0 - c.x));
        assert!(far > 200.0 && c.y <= 1020.5);
        // A single narrow island at the very edge is no trouble either.
        let w = World { islands: vec![Island::new(1880.0, 1915.0, 1032.0)], ..sample() };
        let mut c = Cat::new(&w, &H, 4);
        run(&mut c, &w, &H, &FAR, 100.0, |c| assert!(c.x < 1920.0));
    }

    /// The bar as it is with nine apps on it.
    fn apps() -> World {
        let icons = (0..9).map(|i| Icon::plain(413 + i * 52, 1021, 47, 43)).collect();
        World { islands: vec![Island::new(403.0, 888.0, 1016.0), Island::new(898.0, 1240.0, 1013.0), Island::new(1599.0, 1910.0, 1016.0)], icons, ..sample() }
    }
    /// The taskbar of Windows: no islands, and the buttons side by side.
    fn tasks() -> World {
        let icons = (0..9).map(|i| Icon::plain(768 + i * 55, 1020, 55, 60)).collect();
        World { islands: vec![], floor: 1020.0, icons, ..sample() }
    }
    const SMALL: Habits = Habits { s: 0.5, mood: Mood::Normal, hunts: false, ..H };
    fn hidden(w: &World, seed: u64, wholly: bool) -> Cat {
        let mut c = Cat::new(w, &SMALL, seed);
        assert!(c.hide(w, wholly));
        for _ in 0..2400 {
            c.step(1.0 / 60.0, w, &SMALL, &FAR);
            if c.gone() {
                return c;
            }
        }
        panic!("seed {seed}: never behind anything, but at {} {} {:?}", c.x, c.y, c.act);
    }
    /// Nobody has seen it for a while. When it comes out it has something in its mouth.
    #[test]
    fn it_comes_out_from_behind_with_coins() {
        for w in [apps(), tasks()] {
            for seed in 1..8 {
                let mut c = hidden(&w, seed, true);
                c.care.due = Some(3);
                let laid = (0..60 * 120).find_map(|_| {
                    c.step(1.0 / 60.0, &w, &SMALL, &FAR);
                    assert!(!c.outside());
                    c.care.laid.take()
                });
                assert!(laid.is_some_and(|l| l.1 == 3), "seed {seed}: {:?} {}", c.act, c.x);
            }
        }
    }
    #[test]
    fn it_dives_behind_the_icon() {
        for w in [apps(), tasks()] {
            for seed in 1..12 {
                let mut c = Cat::new(&w, &SMALL, seed * 7919);
                assert!(c.hide(&w, true));
                (0..2400).find(|_| {
                    c.step(1.0 / 60.0, &w, &SMALL, &FAR);
                    c.body == Body::Behind
                });
                let (from, line) = (c.y, c.veil().unwrap().line.unwrap());
                let (mut steps, mut top, mut last) = (0, c.y, c.y);
                while !c.gone() {
                    c.step(1.0 / 60.0, &w, &SMALL, &FAR);
                    // No leaps from one picture to the next, but where nobody sees it.
                    assert!(c.gone() || (c.y - last).abs() < 12.0 * SMALL.s, "seed {seed}: {last} {}", c.y);
                    (steps, top) = (steps + 1, top.min(c.y));
                    last = if c.gone() { last } else { c.y };
                    assert!(steps < 150, "seed {seed}: it is stuck");
                }
                // Up first, and then all the way down, tail and all.
                assert!(top < from - 10.0 * SMALL.s && last > line + 95.0 * SMALL.s, "seed {seed}: {from} {top} {line} {last}");
                assert!(steps > 50, "seed {seed}: over in {steps} pictures");
            }
        }
    }
    #[test]
    fn it_is_gone_until_you_find_it() {
        it_is_gone_until_you_find_it_on(apps());
        it_is_gone_until_you_find_it_on(tasks());
    }
    fn it_is_gone_until_you_find_it_on(w: World) {
        let mut meows = 0;
        for seed in 1..20 {
            let mut c = hidden(&w, seed * 7919, true);
            let (mut said, mut was) = (0, false);
            run(&mut c, &w, &SMALL, &FAR, 45.0, |c| {
                assert!(c.gone() && c.low() && c.veil().is_some_and(|v| v.line.is_some()));
                said += (c.says.is_some() && !was) as u32;
                was = c.says.is_some();
            });
            assert!(said <= 7);
            meows += said;
            let at = c.x;
            let icon = w.icons.iter().find(|i| (i.mid() - at).abs() < 1.0).unwrap();
            // Close by is not on it.
            let beside = Sense { pointer: (icon.mid(), icon.top - 40.0), ..FAR };
            run(&mut c, &w, &SMALL, &beside, 2.0, |c| assert!(c.gone()));
            let on = Sense { pointer: (icon.mid(), icon.top + 12.0), ..FAR };
            let mut far = 0.0f32;
            run(&mut c, &w, &SMALL, &on, 0.4, |_| {});
            assert!(!c.gone() && c.body != Body::Behind && !c.low(), "seed {seed}: it stays");
            run(&mut c, &w, &SMALL, &on, 4.0, |c| far = far.max((c.x - at).abs()));
            assert!(far > 120.0, "seed {seed}: only {far} away");
        }
        // Now and then it meows, and not every time.
        assert!((15..80).contains(&meows), "{meows}");
    }
    #[test]
    fn it_looks_over_an_icon_and_ducks() {
        it_looks_over_an_icon_and_ducks_on(apps());
        it_looks_over_an_icon_and_ducks_on(tasks());
    }
    fn it_looks_over_an_icon_and_ducks_on(w: World) {
        let (mut ducked, mut moved) = (0, 0);
        for seed in 1..20 {
            let mut c = hidden(&w, seed * 7919, false);
            let first = c.x;
            let up = |c: &Cat| c.nook.is_some_and(|n| n.up > 0.98 && n.want > 0.5);
            let mut looks = 0;
            for _ in 0..600 {
                c.step(1.0 / 60.0, &w, &SMALL, &FAR);
                if up(&c) {
                    looks += 1;
                    break;
                }
            }
            assert!(looks > 0 && c.veil().unwrap().paws && c.act == Act::Peek, "seed {seed}");
            moved += ((c.x - first).abs() > 20.0) as u32;
            // Near, but not on the icon.
            let n = c.nook.unwrap();
            let near = Sense { pointer: (n.mid, n.top - 50.0), ..FAR };
            run(&mut c, &w, &SMALL, &near, 0.5, |_| {});
            ducked += c.gone() as u32;
            run(&mut c, &w, &SMALL, &near, 5.0, |c| assert!(c.gone(), "seed {seed}: it comes up in front of you"));
            // Nobody comes any more: up again, and out in the end.
            let (mut again, mut out) = (false, false);
            run(&mut c, &w, &SMALL, &FAR, 50.0, |c| {
                again |= up(c);
                out |= c.body == Body::Rest && !c.low && c.veil.is_none();
            });
            assert!(again && out, "seed {seed}: {again} {out}");
        }
        assert!(ducked == 19 && moved > 3, "{ducked} {moved}");
    }
    #[test]
    fn it_comes_out_when_it_is_wanted() {
        it_comes_out_when_it_is_wanted_on(apps());
        it_comes_out_when_it_is_wanted_on(tasks());
    }
    fn it_comes_out_when_it_is_wanted_on(w: World) {
        let out = |c: &mut Cat, w: &World, h: &Habits, what: &str| {
            // What it does then is its own business: it may well leap down in front of the bar.
            let mut there = false;
            run(c, w, h, &FAR, 1.5, |c| there |= c.body == Body::Rest && !c.low() && c.nook.is_none() && c.veil.is_none() && c.y <= w.floor.min(1016.5).max(w.bare(c.x)) + 0.5);
            assert!(there, "{what}: {} {} {:?}", c.x, c.y, c.body);
        };
        let mut c = hidden(&w, 3, true);
        c.come_home(&w, &SMALL);
        out(&mut c, &w, &SMALL, "home");
        run(&mut c, &w, &SMALL, &FAR, 12.0, |_| {});
        assert!(!c.out(&w, &SMALL));
        let mut c = hidden(&w, 4, true);
        c.perform(Act::Dance, &w);
        out(&mut c, &w, &SMALL, "a dance");
        let mut c = hidden(&w, 5, true);
        c.poke();
        out(&mut c, &w, &SMALL, "a click");
        let mut c = hidden(&w, 6, true);
        c.toss(Toy::Yarn, &w, &SMALL);
        out(&mut c, &w, &SMALL, "a toy");
        let mut c = hidden(&w, 7, true);
        c.invite(&w, &SMALL, false);
        run(&mut c, &w, &SMALL, &FAR, 0.3, |_| {});
        assert!(!c.low());
        // The app is closed, or the switch turned off.
        let mut c = hidden(&w, 8, true);
        out(&mut c, &World { icons: vec![], ..w.clone() }, &SMALL, "no icon");
        let mut c = hidden(&w, 9, true);
        out(&mut c, &w, &Habits { hides: false, ..SMALL }, "not allowed");
        let mut c = hidden(&w, 10, true);
        c.leave(&w, &SMALL);
        run(&mut c, &w, &SMALL, &FAR, 9.0, |_| {});
        assert!(c.x > w.right + 60.0, "it does not leave: {}", c.x);
    }
    #[test]
    fn now_and_then_it_hides_by_itself() {
        now_and_then_it_hides_by_itself_on(apps());
        now_and_then_it_hides_by_itself_on(tasks());
    }
    fn now_and_then_it_hides_by_itself_on(w: World) {
        for hides in [true, false] {
            let h = Habits { hides, mood: Mood::Lively, ..SMALL };
            let (mut looks, mut gone, mut behind, mut all) = (0, 0, 0, 0);
            for seed in 1..9 {
                let mut c = Cat::new(&w, &h, seed * 7919);
                let mut was = Body::Rest;
                run(&mut c, &w, &h, &FAR, 900.0, |c| {
                    if c.body == Body::Behind && was != Body::Behind {
                        let wholly = c.nook.unwrap().wholly;
                        (looks, gone) = (looks + !wholly as u32, gone + wholly as u32);
                    }
                    behind += (c.body == Body::Behind) as u32;
                    all += 1;
                    was = c.body;
                });
            }
            assert_eq!(hides, looks > 0 && gone > 0, "{looks} {gone}");
            // It is a game, and not where it lives.
            assert!(behind as f32 / (all as f32) < 0.4, "{behind} of {all}");
            println!("hides {hides}: {looks} looks, {gone} gone in 2 hours, {:.0} % of the time", behind as f32 / all as f32 * 100.0);
        }
    }
}
