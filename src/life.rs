//! What the cat wants, and how it gets there. Nothing in here knows about Windows, so all of it can be tried out in tests.
use crate::cat::Bit;
use crate::guests::{Guest, Kind};
use crate::pose::{pose, round, Act, Pose};
use crate::skits::{self, wild, Gait, Skit, Step};
use crate::toys::{level, Toy};
use crate::world::{under, Ground, World};
use std::collections::VecDeque;

const GRAVITY: f32 = 2300.0;
/// Higher than this, in units of the interface, no cat jumps.
const REACH: f32 = 170.0;

/// Chance, but the same one every time for the same seed.
#[derive(Clone, Debug)]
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
    /// Which of the breeds it is.
    pub kind: usize,
    /// Somebody may drop by.
    pub guests: bool,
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Body {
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
    },
}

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
    /// The mouse runs this way, and rests for so long.
    pub way: f32,
    rest: f32,
    /// Seconds since a toy that follows the pointer moved.
    still: f32,
}
impl Ball {
    pub fn radius(&self) -> f32 {
        self.kind.radius()
    }
}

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
    /// The scenes it has played lately.
    lately: VecDeque<usize>,
    /// How many more islands before it goes home.
    stops: u32,
    /// Seconds until it feels like going out.
    bored: f32,
    stride: f32,
    /// From 0, when it sets off, to 1 at full speed.
    push: f32,
    /// Down in front of the bar, and on its way up from there.
    low: bool,
    rise: bool,
    /// Seconds it needs after a slip.
    daze: f32,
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
    puff: f32,
    pub motes: Vec<Mote>,
    pub events: Vec<Event>,
    pub ball: Option<Ball>,
    pub guest: Option<Guest>,
    /// Seconds until the next one.
    visit: f32,
    /// It has noticed the one that is here.
    seen: f32,
    dice: Dice,
    napping: bool,
    /// Sung to sleep: only you can wake it.
    pub lulled: bool,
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
            lately: VecDeque::new(),
            stops: 0,
            bored: 14.0,
            stride: 0.0,
            push: 0.0,
            low: false,
            rise: false,
            daze: 0.0,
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
            puff: 0.0,
            motes: vec![],
            events: vec![],
            ball: None,
            guest: None,
            visit: 100.0,
            seen: 0.0,
            dice: Dice::new(seed),
            napping: false,
            lulled: false,
            hushed: false,
            breath: 0.0,
            struck: 0.0,
            grip: 0.0,
            done: false,
            lost: false,
            leaving: false,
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
            vec![Ground { x0: w.left, x1: w.right, y: w.base, island: false }]
        } else {
            w.grounds()
        }
    }
    /// Pictures a second that are enough right now.
    pub fn pace(&self) -> f32 {
        let still = self.body == Body::Rest && self.trip.is_none() && self.guest.is_none();
        let ball = self.ball.is_some_and(|b| b.kind.led() || b.held || b.kind == Toy::Mouse || b.vx.abs() + b.vy.abs() > 1.0);
        match self.act {
            // Slow steps move it by less than a dot at a time.
            Act::Walk | Act::Sneak => 36.0,
            Act::Trot | Act::Climb => 45.0,
            Act::Run | Act::Hop | Act::Jump | Act::Fall | Act::Dangle => 60.0,
            _ if !still || ball || self.t < 0.6 => 48.0,
            Act::Shake | Act::Spin | Act::Roll | Act::Scratch | Act::Kick | Act::Box | Act::Startle | Act::Pounce | Act::Dance => 48.0,
            // It breathes slowly, and the letters over it rise slowly.
            Act::Sleep | Act::Upside => 7.0,
            _ if !self.motes.is_empty() || self.says.is_some() || self.glance > 0.25 => 24.0,
            Act::Loaf | Act::Side | Act::Sprawl | Act::Sphinx => 9.0,
            Act::Sit | Act::Stand | Act::Peek | Act::Proud | Act::Sulk => 14.0,
            _ => 24.0,
        }
    }
    pub fn behind(&self) -> bool {
        self.act == Act::Peek
    }
    /// How dark its shadow is: less the higher it is above the ground.
    pub fn shadow(&self, w: &World, h: &Habits) -> f32 {
        let g = self.level(w);
        (1.0 - (g[under(&g, self.x)].y - self.y).abs() / (45.0 * h.s)).clamp(0.0, 1.0)
    }
    pub fn held(&self) -> bool {
        matches!(self.body, Body::Held { .. })
    }
    pub fn out(&self, w: &World, h: &Habits) -> bool {
        (self.x - home(w, h)).abs() > 40.0 * h.s
    }
    fn awake(&self) -> bool {
        !matches!(self.act, Act::Sleep | Act::Dream | Act::Upside)
    }

    fn act(&mut self, a: Act, time: f32) {
        if self.act != a {
            self.act = a;
            self.t = 0.0;
        }
        self.left = time;
    }
    /// There, and nothing else after that.
    fn go(&mut self, x: f32, run: bool, then: Act, time: f32) {
        self.plan.clear();
        self.rise = self.low;
        let gait = if run { Gait::Run } else { Gait::Walk };
        self.trip = Some(Trip { x, gait, then, time });
    }
    /// One of these scenes, but not one it has just played. It begins as soon as the paws are on the ground.
    fn scene(&mut self, of: &[Skit], zest: f32) {
        let id = |s: &Skit| s.1.as_ptr() as usize;
        let odds: Vec<(Skit, f32)> = of.iter().map(|s| (*s, s.0 * if self.lately.contains(&id(s)) { 0.12 } else { 1.0 } * if wild(s.1) { zest } else { 1.0 })).collect();
        let s = self.dice.pick(&odds);
        self.lately.push_back(id(&s));
        if self.lately.len() > 7 {
            self.lately.pop_front();
        }
        self.plan = s.1.iter().copied().collect();
        (self.trip, self.left) = (None, 0.0);
    }
    /// The next step of the scene. False when it is over.
    fn follow(&mut self, w: &World, g: &[Ground], h: &Habits) -> bool {
        while let Some(s) = self.plan.pop_front() {
            match s {
                Step::Turn => self.faces = -self.faces,
                Step::Face(way) => self.faces = way,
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
                    self.act(a, time);
                    self.speak(a);
                    return true;
                }
                Step::Go(far, gait) => {
                    // Only as far as this ground reaches.
                    let (g, free) = (g[under(g, self.x)], 20.0 * h.s);
                    let mid = (g.x0 + g.x1) / 2.0;
                    let x = (self.x + self.faces * far * h.s).clamp((g.x0 + free).min(mid), (g.x1 - free).max(mid));
                    if (x - self.x).abs() > 14.0 * h.s {
                        self.trip = Some(Trip { x, gait, then: Act::Stand, time: 0.05 });
                        return true;
                    }
                }
            }
        }
        false
    }
    fn speak(&mut self, a: Act) {
        let word = match a {
            Act::Meow => (self.dice.between(0.0, 3.99) as usize, 0.0),
            Act::Hiss => (4, 0.0),
            Act::Sneeze => (5, -0.85),
            Act::Chatter => (6, 0.0),
            Act::Hiccup => (7, 0.0),
            Act::Tilt if self.dice.roll() < 0.4 => (8, -0.3),
            Act::Startle => (9, 0.0),
            Act::Sulk => (10, -0.5),
            _ => return,
        };
        self.says = Some(word);
    }

    // What the user does.

    /// A click.
    fn wake(&mut self) {
        (self.napping, self.lulled, self.hushed) = (false, false, false);
    }
    /// To sleep, right here, until somebody wants something from it.
    pub fn lull(&mut self) {
        if self.low || self.held() {
            return;
        }
        self.plan.clear();
        (self.trip, self.says) = (None, None);
        (self.stops, self.pokes, self.petted) = (0, 0.0, 0.0);
        (self.lulled, self.hushed) = (true, true);
        // The rest of the toys can lie there.
        self.ball = self.ball.filter(|b| !b.kind.led());
        if let Some(v) = &mut self.guest {
            v.flee(self.x);
        }
        // In the middle of a leap it lands first.
        if self.awake() && self.body == Body::Rest {
            self.act(Act::Sleep, 1.0);
        }
    }
    pub fn poke(&mut self) {
        if self.body != Body::Rest {
            return;
        }
        self.wake();
        self.pokes += 1.0;
        let of = if !self.awake() {
            skits::ROUSED
        } else if self.pokes > 4.5 {
            self.pokes = 2.0;
            skits::PESTERED
        } else {
            skits::POKED
        };
        self.scene(of, 1.0);
    }
    pub fn grab(&mut self) {
        self.trip = None;
        self.plan.clear();
        self.wake();
        self.says = None;
        self.shakes = 0.0;
        self.body = Body::Held { vx: 0.0, vy: 0.0 };
        self.act(Act::Dangle, 0.0);
    }
    /// The hand moves; `x`, `y` is the scruff.
    pub fn carry(&mut self, x: f32, y: f32, dt: f32, w: &World, h: &Habits) {
        let Body::Held { vx, vy } = self.body else { return };
        // The hand may go to another screen. The cat stays on this one.
        let (nx, ny) = (x.clamp(w.left + 12.0 * h.s, w.right - 12.0 * h.s), y.clamp(w.top, w.bottom) + 60.0 * h.s);
        let dt = dt.max(0.004);
        let (mx, my) = ((nx - self.x) / dt, (ny - self.y) / dt);
        let soft = 1.0 - (-dt * 18.0).exp();
        let (vx, vy) = (vx + (mx - vx) * soft, vy + (my - vy) * soft);
        self.body = Body::Held { vx, vy };
        (self.x, self.y) = (nx, ny);
        self.swing -= (mx * 0.00016).clamp(-0.25, 0.25) / h.s;
        let way = if vx.abs() > 420.0 * h.s { vx.signum() } else { 0.0 };
        if way != 0.0 && way != self.last_way {
            self.last_way = way;
            self.shakes += 1.0;
        }
    }
    pub fn let_go(&mut self, w: &World, h: &Habits) {
        let Body::Held { vx, vy } = self.body else { return };
        self.low = false;
        self.x = self.x.clamp(w.left + 12.0 * h.s, w.right - 12.0 * h.s);
        if (w.base..w.base + 140.0 * w.k).contains(&self.y) {
            // The hand is lower than its paws can be: it stands at the end of the screen.
            self.y = w.base;
        }
        let g = w.grounds();
        let top = g[under(&g, self.x)].y;
        let most = 1500.0 * h.s.max(0.6);
        self.body = Body::Air { vx: vx.clamp(-most, most) * 0.7, vy: vy.clamp(-most, most) * 0.7 };
        self.scene(skits::DROPPED, 1.0);
        self.act(Act::Fall, 0.0);
        // Only just below an edge, or where there is nothing in front to stand on: a hop, and it is up.
        if self.y > top + 1.0 && (self.y - top < 14.0 * w.k || w.indoors(self.x) || w.base - top < 3.0) {
            self.launch(self.x, top, w);
        }
    }
    /// Somebody clicked there.
    pub fn come(&mut self, x: f32) {
        if self.body == Body::Rest {
            self.wake();
            self.stops = 0;
            self.go(x, (x - self.x).abs() > 260.0, Act::Sit, 6.0);
        }
    }
    /// The playroom is there: in it goes.
    pub fn move_in(&mut self, w: &World) {
        let Some(d) = w.den else { return };
        self.guest = None;
        self.wake();
        self.says = None;
        self.bored = 9.0;
        self.stops = 0;
        if self.body == Body::Rest {
            // Not to the cushion yet: to the middle, to have a look round.
            self.go(d.x0 + (d.x1 - d.x0) * 0.46, true, Act::Cheer, 2.2);
            self.plan.extend([Step::Do(Act::Meerkat, 3.4), Step::Do(Act::Sniff, 2.0)]);
        }
    }
    /// The playroom goes away: out, and back to the corner.
    pub fn move_out(&mut self, w: &World, h: &Habits) {
        self.wake();
        (self.ball, self.stops, self.bored) = (None, 0, 25.0);
        self.guest = None;
        self.plan.clear();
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
    /// The program ends: off the screen.
    pub fn leave(&mut self, w: &World, h: &Habits) {
        self.move_out(w, h);
        self.leaving = true;
    }
    pub fn dizzy(&self) -> bool {
        self.shakes > 5.0
    }
    pub fn come_home(&mut self, w: &World, h: &Habits) {
        if self.body == Body::Rest {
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
        if self.body == Body::Rest {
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
        let bird = if w.room().is_some() || night { 0.0 } else { 1.4 };
        let kind = self.dice.pick(&[(Some(Kind::Mouse), 2.6), (Some(fly), 1.6), (Some(Kind::Bird), bird), (Some(Kind::Ladybug), 1.0), (Some(Kind::Bubbles), 1.0), (None, 1.2)]);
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
            if self.visit <= 0.0 && ready && h.guests && s.idle < 60.0 {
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
        let after = self.seen > 0.7 && self.trip.is_some();
        v.step(dt, &w.grounds(), (self.x, self.y), after, h.s, &mut self.dice);
        if v.held > 0.0 && v.kind.flies() {
            // On the tip of its nose.
            let p = &self.shape;
            v.x = self.x + (p.head_x + 11.0) * self.face * h.s;
            v.y = self.y + (p.head_y + 1.0) * h.s;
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
        if let Some((x, y)) = burst {
            for i in 0..5 {
                let a = i as f32 * 1.257;
                self.mote(Bit::Drop, ((x - self.x) / h.s, (y - self.y) / h.s), (a.sin() * 34.0, a.cos() * -34.0), 4.5, 0.4, h);
            }
        }
    }
    /// What it does about somebody who is here. False while it does not care.
    fn greet(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits) -> bool {
        let Some(v) = &self.guest else { return false };
        if v.off || !self.awake() || self.act == Act::Purr {
            return false;
        }
        let ((x, y), kind, held, sat, dodged, age) = (v.target(self.x), v.kind, v.held, v.sat, v.dodged, v.age);
        let d = x - self.x;
        let near = d.abs() / h.s;
        if self.seen == 0.0 {
            // Has it noticed?
            if near > 430.0 {
                return false;
            }
            self.trip = None;
            self.plan.clear();
            self.act(if kind == Kind::Mouse { Act::Crouch } else { Act::LookUp }, 0.7);
            self.says = Some((9, 0.0));
        }
        self.seen += dt;
        if self.trip.is_none() && d.abs() > 5.0 {
            self.faces = d.signum();
        }
        if self.seen < 0.7 {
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
                let b = Ball { kind: Toy::Feather, x, y, vx: 0.0, vy: 0.0, roll: 0.0, held: false, fun: 40.0, way: 1.0, rest: 0.0, still: 0.0 };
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
    pub fn toss(&mut self, w: &World, h: &Habits) {
        let way = if self.x > (w.left + w.right) / 2.0 { -1.0 } else { 1.0 };
        self.give(Toy::Yarn, (self.x + way * 30.0 * h.s, self.y - 110.0 * h.s), (way * 420.0 * w.k, -200.0 * w.k));
    }
    /// A toy comes out of the box at this place, this fast.
    pub fn give(&mut self, kind: Toy, at: (f32, f32), v: (f32, f32)) {
        self.stops = 0;
        self.plan.clear();
        (self.done, self.lost, self.grip) = (false, false, 0.0);
        self.rise = self.low;
        self.ball = Some(Ball { kind, x: at.0, y: at.1, vx: v.0, vy: v.1, roll: 0.0, held: false, fun: 40.0, way: if v.0 < 0.0 { -1.0 } else { 1.0 }, rest: 0.0, still: 0.0 });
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
        self.bored -= dt;
        self.chase_rest -= dt;
        self.breath -= dt;
        self.struck -= dt;
        self.nerves -= dt;
        self.grip -= dt;
        self.daze -= dt;
        self.pokes = (self.pokes - dt * 0.35).max(0.0);
        self.shakes = (self.shakes - dt * 1.6).max(0.0);
        self.roll_ball(dt, w, &w.grounds(), h, s);
        self.host(dt, w, h, s);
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
                    self.launch(x, y, w);
                } else {
                    self.body = Body::Ready { x, y, left: left - dt };
                }
            }
            Body::Climb { slip } => self.climb(dt, slip, w, h),
            Body::Rest => match self.stand(dt, &g) {
                Some(y) => {
                    self.y = y;
                    self.live(dt, w, &g, h, s);
                }
                None => {
                    // What it stood on is gone.
                    self.body = Body::Air { vx: 0.0, vy: 0.0 };
                    self.scene(skits::DROPPED, 1.0);
                    self.act(Act::Fall, 0.0);
                }
            },
        }
        if !self.leaving {
            self.x = self.x.clamp(w.left + 6.0, w.right - 6.0);
        }
        self.senses(dt, h, s);
        self.form(dt);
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

    /// Up the front of the bar, in pulls. Down it only ever jumps.
    fn climb(&mut self, dt: f32, slip: f32, w: &World, h: &Habits) {
        let speed = 120.0 * h.s.max(0.4) * (0.35 + (self.t * 11.0).cos().abs());
        self.act(Act::Climb, 1.0);
        let g = w.grounds();
        let g = g[under(&g, self.x)];
        self.y -= speed * dt;
        if self.y < slip || w.base - g.y > REACH * w.k {
            // Not this time.
            (self.body, self.daze) = (Body::Air { vx: 0.0, vy: 0.0 }, 2.6);
            self.act(Act::Fall, 0.0);
        } else if self.y - g.y < 34.0 * h.s {
            // Paws over the edge, and the rest follows.
            (self.low, self.rise) = (false, false);
            self.launch(self.x + self.faces * 4.0 * h.s, g.y, w);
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
        let flat = |g: &Ground| (g.y - w.base).abs() < 3.0;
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
        let free = 20.0 * h.s;
        let at = |g: &Ground| {
            let mid = (g.x0 + g.x1) / 2.0;
            self.x.clamp((g.x0 + free).min(mid), (g.x1 - free).max(mid))
        };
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
        if self.dice.roll() < 0.25 {
            self.act(Act::Crouch, 1.0);
            self.body = Body::Ready { x: self.x + self.faces, y: top, left: 0.42 };
        } else {
            let slip = if self.dice.roll() < 0.12 { self.y + (top - self.y) * 0.4 } else { f32::MIN };
            self.body = Body::Climb { slip };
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
        self.x += vx * dt;
        self.y += vy * dt;
        if self.x < w.left + 12.0 * h.s || self.x > w.right - 12.0 * h.s {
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
            self.shape.high = 1.0 - 0.3 * hard;
            self.shape.wide = 1.0 + 0.24 * hard;
            for way in [-1.0, 1.0] {
                self.mote(Bit::Dust, (way * 16.0, -3.0), (way * 26.0, -5.0), 6.0 * hard + 2.0, 0.45, h);
            }
            if !self.low && g[under(g, self.x)].island && !self.inside(w) {
                self.events.push(Event::Touch(self.x, self.y, hard));
            }
            if self.dizzy() {
                self.trip = None;
                self.act(Act::Flat, 3.0);
            } else if self.act == Act::Fall && self.trip.is_none() {
                self.act(Act::Land, 0.35);
            } else {
                self.act(Act::Land, 0.13);
            }
            return;
        }
        // Below everything, for example after the screen has changed.
        if self.y > w.floor + 300.0 {
            (self.y, vy) = (w.top, 0.0);
        }
        self.body = Body::Air { vx, vy };
        if vy > 60.0 * w.k {
            self.act(if self.trip.is_some() && vx.abs() > 30.0 { Act::Jump } else { Act::Fall }, 0.0);
        }
        if vx.abs() > 20.0 {
            self.faces = vx.signum();
        }
    }

    /// On the ground, with time to do something.
    fn live(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        if matches!(self.act, Act::Land | Act::Flat) && self.left > 0.0 {
            return;
        }
        if self.leaving && (!self.out(w, h) || self.x < w.left || self.x > w.right) {
            // Past its corner and away.
            let (way, speed) = (if h.home_right { 1.0 } else { -1.0 }, 340.0 * h.s.max(0.5));
            self.trip = None;
            self.x += way * speed * dt;
            self.faces = way;
            self.stride += speed * dt / (82.0 * h.s);
            self.act(Act::Run, 1.0);
            return;
        }
        if self.lulled {
            if self.petted <= 1.0 {
                self.plan.clear();
                self.trip = None;
                self.act(Act::Sleep, 1.0);
                return;
            }
            self.wake();
        }
        if self.petted > 1.0 && self.trip.is_none() {
            self.plan.clear();
            self.act(Act::Purr, 1.4);
        }
        if self.low && self.rise {
            return self.ascend(dt, w, g, h);
        }
        if self.napping && s.idle < 1.0 {
            // You are back.
            self.left = self.left.min(1.6);
        }
        if self.play(w, g, h) {
            // Toys come first.
        } else if self.greet(dt, w, g, h) {
            // Then guests.
        } else if self.trip.is_none() && self.left <= 0.0 {
            if self.act == Act::Purr && self.plan.is_empty() {
                self.scene(skits::PETTED, 1.0);
            }
            if !self.follow(w, g, h) {
                self.decide(w, g, h, s);
            }
        } else if self.trip.is_none() {
            self.hunt(dt, w, h, s);
        }
        if self.trip.is_none() {
            self.push = 0.0;
        }
        if let Some(t) = self.trip {
            self.travel(dt, t, w, g, h);
        } else if matches!(self.act, Act::Swipe | Act::Dig | Act::Rake | Act::Dance) && self.t % 0.385 < dt && g[under(g, self.x)].island && !self.inside(w) {
            self.events.push(Event::Touch(self.x + self.faces * 30.0 * h.s, self.y, 0.35));
        }
    }

    fn travel(&mut self, dt: f32, t: Trip, w: &World, g: &[Ground], h: &Habits) {
        let edge = 16.0 * h.s;
        let mut x = t.x.clamp(w.left + edge, w.right - edge);
        if let Some(d) = w.room().filter(|_| !self.low) {
            x = x.clamp(d.x0 + edge, d.x1 - edge);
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
                self.trip = None;
                self.plan.clear();
                self.act(Act::Sit, 4.0);
                return;
            }
            let border = if way > 0.0 { here.x1 } else { here.x0 };
            let climb = (self.y - next.y).max(0.0) / w.k;
            let back = if climb > 12.0 { 36.0 * w.k } else { 11.0 * w.k };
            let half = (here.x1 - here.x0) / 2.0;
            to = border - way * back.min(half);
            let inside = (17.0 * w.k).min((next.x1 - next.x0) / 2.0);
            leap = Some((border + way * inside, next.y, climb > 12.0 || (next.y - self.y) > 12.0 * w.k));
        }
        let left = to - self.x;
        let (speed, stride) = t.gait.speed();
        // It sets off gently, turns before it goes, and slows down where it means to stay.
        self.push = (self.push + dt * 5.0).min(1.0);
        let ahead = (to - self.x).signum() * self.face;
        let brake = if leap.is_none() { ((to - self.x).abs() / (26.0 * h.s)).clamp(0.4, 1.0) } else { 1.0 };
        let speed = speed * h.s.max(0.5) * (0.3 + 0.7 * self.push) * (0.5 + ahead * 0.5).clamp(0.12, 1.0) * brake;
        // Past the point to jump from is as good as there.
        let there = left.abs() <= speed * dt + 1.0 || (leap.is_some() && left * way < 0.0);
        if !there {
            let d = left.signum() * speed * dt;
            self.x += d;
            self.faces = d.signum();
            self.stride += d.abs() / (stride * h.s);
            self.act(t.gait.act(), 1.0);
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
        } else {
            self.trip = None;
            self.act(t.then, t.time);
            // Look into the screen, not out of it.
            let middle = w.room().map_or((w.left + w.right) / 2.0, |d| (d.x0 + d.x1) / 2.0);
            if self.plan.is_empty() && !matches!(t.then, Act::Swipe | Act::Pounce | Act::Box) {
                self.faces = if self.x > middle { -1.0 } else { 1.0 };
            }
        }
    }

    fn decide(&mut self, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        if self.low {
            self.rise = true;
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
            // Nobody there. Time to sleep.
            self.napping = true;
            let how = self.dice.pick(&[(Act::Sleep, 3.0), (Act::Dream, 1.0), (Act::Upside, 0.6)]);
            match away {
                true => self.go(at, false, how, 60.0),
                false if !self.awake() => self.left = 60.0,
                false => self.act(how, 60.0),
            }
            return;
        }
        if self.napping {
            self.napping = false;
            return self.scene(skits::HELLO, zest);
        }
        if !self.awake() {
            return self.scene(skits::WAKE, zest);
        }
        let room = w.room();
        if room.is_some() && !self.inside(w) {
            // It was carried out. Back in.
            self.go(at, true, Act::Sit, 4.0);
            return;
        }
        let isles: Vec<&Ground> = match room {
            Some(d) => g.iter().filter(|g| g.island && g.x0 >= d.x0 - 1.0 && g.x1 <= d.x1 + 1.0).collect(),
            None => g.iter().filter(|g| g.island && w.floor - g.y < REACH * w.k).collect(),
        };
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
            if room.is_none() && w.deep() && self.dice.roll() < 0.42 {
                return self.scene(skits::BELOW, zest);
            }
            let gait = self.dice.pick(&[(Gait::Walk, 5.0), (Gait::Run, 2.2), (Gait::Trot, 2.0), (Gait::Hop, 0.7)]);
            let x = match room {
                Some(d) if self.dice.roll() < 0.62 => {
                    // To one of the things that stand here, close enough for the paws.
                    let (of, x) = self.dice.pick(&[
                        ((skits::POST, d.post - 29.0 * h.s), 1.4),
                        ((skits::BOWL, d.bowl - 17.0 * h.s), 1.2),
                        ((skits::PANE, d.pane), 1.2),
                        ((skits::CHEST, d.chest - 16.0 * h.s), 0.8),
                        ((skits::BOB, d.bob - 30.0 * h.s), 1.0),
                    ]);
                    self.scene(of, zest);
                    // Not up on the tree to scratch it from below.
                    if of == skits::POST {
                        x.min(g[under(g, d.chest)].x1 - 2.0 * h.s)
                    } else {
                        x
                    }
                }
                _ if isles.is_empty() => {
                    // Only a taskbar: go for a walk along it.
                    self.scene(skits::OUT, zest);
                    self.dice.between(w.left + (w.right - w.left) * 0.1, w.right - (w.right - w.left) * 0.1)
                }
                _ => {
                    let i = isles[(self.dice.roll() * isles.len() as f32) as usize % isles.len()];
                    // Nothing to look over in a room.
                    let of = if room.is_none() && self.dice.roll() < 0.13 { skits::EDGE } else { skits::OUT };
                    self.scene(of, zest);
                    let free = (i.x1 - i.x0) * 0.5 - 20.0 * h.s;
                    let mid = (i.x0 + i.x1) / 2.0;
                    if free > 0.0 {
                        mid + self.dice.between(-free, free)
                    } else {
                        mid
                    }
                }
            };
            // A long way is not one for a stroll.
            let gait = if gait == Gait::Walk && (x - self.x).abs() > 700.0 * h.s { Gait::Trot } else { gait };
            self.trip = Some(Trip { x, gait, then: Act::Stand, time: 0.05 });
            return;
        }
        if away {
            self.go(at, false, Act::Sit, 5.0);
            if let Some(t) = self.trip.as_mut().filter(|t| (t.x - self.x).abs() > 700.0 * h.s) {
                t.gait = Gait::Trot;
            }
            return;
        }
        let sleepy = if h.mood == Mood::Lively { 0.6 } else { 2.0 } * if s.night { 2.2 } else { 1.0 };
        let own = skits::QUIRKS[h.kind % skits::QUIRKS.len()].1;
        let of = self.dice.pick(&[(skits::IDLE, 9.0), (skits::CLEAN, 2.6), (skits::BED, sleepy), (own, 2.2)]);
        self.scene(of, zest);
    }

    /// Now and then the pointer is too tempting.
    fn hunt(&mut self, dt: f32, w: &World, h: &Habits, s: &Sense) {
        if self.low {
            return;
        }
        let (dx, dy) = (s.pointer.0 - self.x, s.pointer.1 - (self.y - 30.0 * h.s));
        let moving = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) > 1.0;
        let near = dx.abs() > 50.0 * h.s && dx.abs() < 330.0 * w.k && dy.abs() < 95.0 * w.k;
        let keen = match h.mood {
            Mood::Calm => 0.12,
            Mood::Normal => 0.45,
            Mood::Lively => 1.2,
        };
        // Something rushes by, right under its nose.
        let speed = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) / dt.max(0.001) / w.k;
        if h.hunts && self.nerves <= 0.0 && self.awake() && speed > 4200.0 && dx.abs() < 85.0 * h.s && dy.abs() < 60.0 * h.s {
            self.nerves = self.dice.between(40.0, 100.0);
            self.scene(skits::FRIGHT, 1.0);
            return;
        }
        if h.hunts
            && !self.inside(w)
            && near
            && moving
            && self.chase_rest <= 0.0
            && matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx | Act::Tilt | Act::Listen | Act::LookUp)
            && self.dice.roll() < keen * dt
        {
            self.chase_rest = self.dice.between(18.0, 45.0);
            // Straight at it, or on tiptoe.
            let sly = dx.abs() < 190.0 * h.s && self.dice.roll() < 0.5;
            let then = self.dice.pick(&[(Act::Swipe, 3.0), (Act::Pounce, if sly { 5.0 } else { 1.0 }), (Act::Box, 1.0)]);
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
        if b.fun <= 0.0 && !self.done {
            self.done = true;
            self.scene(skits::PLAYED, 1.0);
        }
        if b.fun <= 0.0 || self.act == Act::Purr || (self.act == Act::Stretch && self.left > 0.0) {
            return false;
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
        if b.held {
            // Watch it, ready to go.
            self.trip = None;
            self.faces = d.signum();
            let please = [Act::Cheer, Act::Beg, Act::Meerkat][(self.clock / 2.6) as usize % 3];
            self.act(if d.abs() < 60.0 * h.s { please } else { Act::Crouch }, 0.5);
            return true;
        }
        if self.act == Act::Eat {
            if self.t > 2.6 {
                self.ball = None;
                self.scene(skits::FED, 1.0);
                return false;
            }
            return true;
        }
        if b.kind == Toy::Mouse && b.rest > 0.0 && self.act != Act::Swipe && d.abs() < 90.0 * h.s {
            // Caught! It waits for it to move again.
            self.trip = None;
            self.act(Act::Crouch, 0.4);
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
                self.scene(skits::CAUGHT, 1.0);
                self.grip = 6.0;
                return false;
            } else if self.act != Act::Swipe {
                self.faces = d.signum();
                self.act(Act::Swipe, 0.5);
            } else if self.t > 0.12 {
                let (vx, vy) = (self.dice.between(170.0, 560.0), self.dice.between(120.0, 420.0));
                let way = if self.dice.roll() < 0.8 { self.faces } else { -self.faces };
                let rest = self.dice.between(0.7, 1.6);
                if let Some(b) = &mut self.ball {
                    if b.kind == Toy::Mouse {
                        (b.rest, b.way, b.vx, b.vy) = (rest, way, 0.0, -90.0 * h.s);
                    } else {
                        b.vx = way * vx * h.s * 1.6;
                        b.vy = -vy * h.s * 1.6;
                    }
                }
                self.act(Act::Crouch, 0.35);
            }
        } else if self.act != Act::Crouch || self.t > 0.35 {
            let then = if b.kind == Toy::Fish { Act::Sit } else { Act::Crouch };
            self.go(b.x - d.signum() * 24.0 * h.s, true, then, 0.3);
        }
        true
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
                let other = if b.kind == Toy::Laser { [Act::Dig, Act::Rake] } else { [Act::Box, Act::Box] };
                let a = self.dice.pick(&[(Act::Swipe, 2.0), (other[0], 0.6), (other[1], 0.6)]);
                self.act(a, 0.9);
                self.bat(h);
            }
        } else if near < 95.0 && (84.0..250.0).contains(&up) {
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
            self.go(b.x - d.signum() * 26.0 * h.s, near > 130.0, Act::Crouch, 0.4);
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
        let turn = self.dice.roll();
        let paws = matches!(self.body, Body::Air { .. }).then_some((self.x + self.faces * 18.0 * h.s, self.y - 62.0 * h.s));
        let Some(b) = &mut self.ball else { return };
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
            b.vx *= (-dt * if b.kind == Toy::Fish { 5.0 } else { 1.3 }).exp();
            if b.vx.abs() < 7.0 {
                b.vx = 0.0;
            }
        }
        b.x = b.x.clamp(left + r, right - r);
        match b.kind {
            Toy::Mouse => {
                b.rest -= dt;
                b.roll = 0.0;
                if down && b.rest <= 0.0 && b.fun > 0.0 {
                    // It changes its mind now and then.
                    if turn < dt * 0.35 {
                        b.way = -b.way;
                    }
                    let to = b.way * 230.0 * h.s;
                    b.vx += (to - b.vx) * (1.0 - (-dt * 7.0).exp());
                } else if down {
                    b.vx *= (-dt * 9.0).exp();
                }
            }
            Toy::Fish => b.roll = if down { level(b.roll) * (-dt * 10.0).exp() } else { b.roll + b.vx * dt / r * 0.5 },
            _ => b.roll += b.vx * dt / r,
        }
        // Nobody played with it for a while: it is put away.
        if b.fun < -45.0 {
            self.ball = None;
        }
    }
    /// The hand holds the yarn.
    pub fn hold_ball(&mut self, x: f32, y: f32, dt: f32, w: &World) {
        if let Some(b) = &mut self.ball {
            let (x, y) = (x.clamp(w.left + 8.0, w.right - 8.0), y.clamp(w.top, w.bottom));
            let dt = dt.max(0.004);
            let k = 1.0 - (-dt * 20.0).exp();
            b.vx += ((x - b.x) / dt - b.vx) * k;
            b.vy += ((y - b.y) / dt - b.vy) * k;
            b.roll += (x - b.x) * 0.03;
            (b.x, b.y, b.held, b.fun) = (x, y, true, 40.0);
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

    /// Eyes, and the hand on its fur.
    fn senses(&mut self, dt: f32, h: &Habits, s: &Sense) {
        let (dx, dy) = ((s.pointer.0 - self.x) / h.s, (s.pointer.1 - self.y) / h.s);
        let moved = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) / h.s;
        self.pointer = s.pointer;
        let on = dx.abs() < 34.0 && (-95.0..2.0).contains(&dy);
        let on = on && !self.low && !self.ball.is_some_and(|b| b.kind.led());
        self.hushed &= on;
        self.petted = if on && !self.hushed && self.body == Body::Rest { (self.petted + moved.min(30.0) / 170.0).min(1.6) } else { self.petted };
        self.petted = (self.petted - dt * 0.55).max(0.0);
        // Look at the pointer, if it is near.
        let far = dx.hypot(dy + 55.0);
        let watching = matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx | Act::Beg | Act::Peek | Act::Crouch | Act::Dangle);
        let to = if watching && far < 520.0 && s.idle < 8.0 {
            if self.trip.is_none() && self.body == Body::Rest && dx.abs() > 45.0 && matches!(self.act, Act::Sit | Act::Stand) {
                self.faces = dx.signum();
            }
            ((dx * self.faces / 90.0).clamp(-0.55, 1.0), ((dy + 55.0) / 90.0).clamp(-1.0, 1.0))
        } else {
            (f32::NAN, f32::NAN)
        };
        let k = 1.0 - (-dt * 9.0).exp();
        let own = pose(self.act, self.t, self.stride);
        let (tx, ty) = if to.0.is_nan() { (own.turn, own.nod) } else { to };
        self.glance = (tx - self.gaze.0).abs() + (ty - self.gaze.1).abs();
        self.gaze.0 += (tx - self.gaze.0) * k;
        self.gaze.1 += (ty - self.gaze.1) * k;
        self.blink -= dt;
        if self.blink < -0.13 {
            self.blink = self.dice.between(1.6, 5.5);
        }
    }

    /// The body flows into what it is doing.
    fn form(&mut self, dt: f32) {
        let k = |speed: f32| 1.0 - (-dt * speed).exp();
        let to = pose(self.act, self.t, self.stride);
        // Once round is back where it was.
        self.shape.spin = to.spin - round(self.shape.spin, to.spin);
        self.shape.roll = to.roll - round(self.shape.roll, to.roll);
        // Once it walks, the paws are exactly where the ground is.
        let walks = matches!(self.act, Act::Walk | Act::Run | Act::Trot | Act::Sneak | Act::Hop);
        self.shape = self.shape.toward(&to, k(if walks { 14.0 + 900.0 * self.t * self.t } else { self.act.haste() }));
        (self.shape.turn, self.shape.nod) = self.gaze;
        self.face += (self.faces - self.face) * k(9.0);
        let lean = match self.body {
            Body::Air { vx, vy } if self.act == Act::Jump => (vy / vx.abs().max(260.0)).atan().clamp(-0.85, 0.7),
            _ => 0.0,
        };
        self.rot += round(self.rot, lean) * k(14.0);
        self.swing *= (-dt * 5.0).exp();
        if self.held() {
            self.rot = self.swing.clamp(-0.9, 0.9) * self.faces + (self.clock * 4.0).sin() * 0.03;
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
        p.rot += self.rot;
        if self.blink < 0.0 && p.eye > 0.3 {
            p.eye = 0.0;
            p.glad = 0.35;
        }
        p
    }

    fn mote(&mut self, kind: Bit, at: (f32, f32), v: (f32, f32), size: f32, life: f32, h: &Habits) {
        let s = h.s;
        self.motes.push(Mote { kind, x: self.x + at.0 * s, y: self.y + at.1 * s, vx: v.0 * s, vy: v.1 * s, size, age: 0.0, life });
    }
    fn air(&mut self, dt: f32, h: &Habits) {
        for m in &mut self.motes {
            m.age += dt;
            m.x += m.vx * dt;
            m.y += m.vy * dt;
        }
        self.motes.retain(|m| m.age < m.life);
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
                self.mote(Bit::Heart, (head + wide * 22.0, -86.0), (wide * 8.0, -20.0), 11.0, 1.2, h);
            }
            Act::Flat => {
                self.puff = 0.35;
                self.mote(Bit::Star, (head + wide * 24.0, -38.0), (wide * 14.0, -14.0), 11.0, 0.9, h);
            }
            Act::Blink | Act::Rub | Act::Belly => {
                self.puff = 1.1;
                self.mote(Bit::Heart, (head + wide * 20.0, if self.act == Act::Belly { -44.0 } else { -84.0 }), (wide * 7.0, -18.0), 9.0, 1.3, h);
            }
            Act::Dance => {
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
            Act::Drink => {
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
            _ => self.puff = 0.2,
        }
    }
}

/// Its own corner, or the cushion while there is one.
pub fn home(w: &World, h: &Habits) -> f32 {
    if let Some(d) = w.room() {
        return d.bed;
    }
    let from = 42.0 * h.s;
    if h.home_right {
        w.right - from
    } else {
        w.left + from
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{sample, Island};
    use std::collections::HashSet;

    const H: Habits = Habits { s: 0.8, home_right: true, mood: Mood::Lively, hunts: true, kind: 1, guests: false };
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
        assert_eq!((c.x, c.y, c.act), (home(&w, &H), w.floor, Act::Sit));
        let left = Habits { home_right: false, ..H };
        assert!(Cat::new(&w, &left, 1).x < 100.0);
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
                for seed in 1..9 {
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
    #[test]
    fn it_stays_on_the_main_screen() {
        for w in [sample(), with_room()] {
            // The hand carries it, and then a ball, to screens on every side.
            for (x, y) in [(2600.0, 500.0), (-900.0, 500.0), (900.0, 1900.0), (900.0, -700.0), (2600.0, 1900.0)] {
                let mut c = Cat::new(&w, &H, 9);
                let inside = |c: &Cat| {
                    assert!((w.left..=w.right).contains(&c.x) && c.y >= w.top && c.y <= w.bottom + 60.0 * H.s, "{} {}", c.x, c.y);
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
                let at = c.x;
                // The hand goes away over it, and is busy elsewhere for a long time.
                for i in 0..60 {
                    c.step(1.0 / 60.0, &w, &h, &Sense { pointer: (c.x + (i as f32 * 0.9).sin() * 9.0, c.y - 20.0), ..FAR });
                }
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
    #[test]
    fn it_plays_with_yarn_until_it_has_had_enough() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 21);
        c.toss(&w, &H);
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
            Den { x0: at(0.0), x1: at(760.0), bed: at(120.0), post: at(479.0), bowl: at(186.0), pane: at(230.0), chest: at(378.0), bob: at(645.0) },
            &[
                Island { x0: at(0.0), x1: at(60.0), top: 975.0 },
                Island { x0: at(60.0), x1: at(180.0), top: 955.0 },
                Island { x0: at(180.0), x1: at(560.0), top: 975.0 },
                Island { x0: at(560.0), x1: at(650.0), top: 900.0 },
                Island { x0: at(650.0), x1: at(742.0), top: 830.0 },
                Island { x0: at(742.0), x1: at(760.0), top: 975.0 },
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
        run(&mut c, &w, &H, &FAR, 300.0, |c| {
            assert!(w.indoors(c.x), "{}", c.x);
            high |= c.body == Body::Rest && c.y < 840.0;
        });
        assert!(high && c.events.iter().all(|Event::Touch(x, ..)| !w.indoors(*x)));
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
                Toy::Feather | Toy::Laser => assert!(hits > 0 && leaps > 2 && hits + leaps > 6, "{toy:?} {hits} {leaps}"),
                _ => assert!(hits > 3, "{toy:?} {hits}"),
            }
        }
    }
    #[test]
    fn it_does_many_different_things() {
        // An hour or so with each breed: on the bar, and in the room.
        let mut all = HashSet::new();
        for kind in 0..12 {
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
            run(&mut c, &w, &h, &FAR, 2.0, |_| {});
            assert!(if right { c.x > w.right + 60.0 } else { c.x < w.left - 60.0 }, "{}", c.x);
        }
    }
    #[test]
    fn it_sleeps_while_nobody_is_there() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 2);
        run(&mut c, &w, &H, &Sense { idle: 900.0, ..FAR }, 90.0, |_| {});
        assert!(!c.awake() && !c.out(&w, &H));
        run(&mut c, &w, &H, &FAR, 62.0, |_| {});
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
        let w = World { islands: vec![Island { x0: 1880.0, x1: 1915.0, top: 1032.0 }], ..sample() };
        let mut c = Cat::new(&w, &H, 4);
        run(&mut c, &w, &H, &FAR, 100.0, |c| assert!(c.x < 1920.0));
    }
}
