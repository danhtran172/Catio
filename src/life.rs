//! What the cat wants, and how it gets there. Nothing in here knows about Windows, so all of it can be tried out in tests.
use crate::cat::Bit;
use crate::pose::{pose, round, Act, Pose};
use crate::toys::{level, Toy};
use crate::world::{under, Ground, World};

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
}

/// What the cat can sense besides the ground.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sense {
    pub pointer: (f32, f32),
    /// Seconds since the user touched anything.
    pub idle: f32,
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
    run: bool,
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
    /// How many more islands before it goes home.
    stops: u32,
    /// Seconds until it feels like going out.
    bored: f32,
    stride: f32,
    pub shape: Pose,
    pub clock: f32,
    rot: f32,
    swing: f32,
    gaze: (f32, f32),
    blink: f32,
    /// Strokes of the hand.
    petted: f32,
    pointer: (f32, f32),
    chase_rest: f32,
    /// Shakes of the hand that holds it.
    shakes: f32,
    last_way: f32,
    pub says: Option<(usize, f32)>,
    puff: f32,
    pub motes: Vec<Mote>,
    pub events: Vec<Event>,
    pub ball: Option<Ball>,
    dice: Dice,
    napping: bool,
    /// Seconds until it can leap at something again.
    breath: f32,
    /// Seconds until a leap counts as a hit again.
    struck: f32,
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
            stops: 0,
            bored: 14.0,
            stride: 0.0,
            shape: pose(Act::Sit, 0.0, 0.0),
            clock: 0.0,
            rot: 0.0,
            swing: 0.0,
            gaze: (0.0, 0.0),
            blink: 3.0,
            petted: 0.0,
            pointer: (0.0, 0.0),
            chase_rest: 10.0,
            shakes: 0.0,
            last_way: 0.0,
            says: None,
            puff: 0.0,
            motes: vec![],
            events: vec![],
            ball: None,
            dice: Dice::new(seed),
            napping: false,
            breath: 0.0,
            struck: 0.0,
            leaving: false,
        }
    }

    /// Pictures a second that are enough right now.
    pub fn pace(&self) -> f32 {
        let still = self.body == Body::Rest && self.trip.is_none();
        let ball = self.ball.is_some_and(|b| b.kind.led() || b.held || b.kind == Toy::Mouse || b.vx.abs() + b.vy.abs() > 1.0);
        match self.act {
            Act::Walk if !ball => 40.0,
            _ if !still || ball || self.t < 0.6 => 60.0,
            _ if !self.motes.is_empty() || self.says.is_some() => 30.0,
            Act::Sleep => 10.0,
            Act::Loaf => 12.0,
            Act::Sit | Act::Stand | Act::Peek => 20.0,
            _ => 30.0,
        }
    }
    pub fn behind(&self) -> bool {
        self.act == Act::Peek
    }
    /// How dark its shadow is: less the higher it is above the ground.
    pub fn shadow(&self, w: &World, h: &Habits) -> f32 {
        let g = w.grounds();
        (1.0 - (g[under(&g, self.x)].y - self.y).abs() / (45.0 * h.s)).clamp(0.0, 1.0)
    }
    pub fn held(&self) -> bool {
        matches!(self.body, Body::Held { .. })
    }
    pub fn out(&self, w: &World, h: &Habits) -> bool {
        (self.x - home(w, h)).abs() > 40.0 * h.s
    }
    fn awake(&self) -> bool {
        self.act != Act::Sleep
    }

    fn act(&mut self, a: Act, time: f32) {
        if self.act != a {
            self.act = a;
            self.t = 0.0;
        }
        self.left = time;
    }
    fn go(&mut self, x: f32, run: bool, then: Act, time: f32) {
        self.trip = Some(Trip { x, run, then, time });
    }

    // What the user does.

    /// A click.
    pub fn poke(&mut self) {
        if self.body != Body::Rest {
            return;
        }
        self.trip = None;
        self.napping = false;
        if !self.awake() {
            self.act(Act::Stretch, 2.2);
            return;
        }
        let a = self.dice.pick(&[(Act::Wave, 3.0), (Act::Cheer, 2.0), (Act::Meow, 3.0)]);
        self.t = 0.0;
        self.act(a, if a == Act::Meow { 1.5 } else { 1.9 });
        if a == Act::Meow {
            self.says = Some((self.dice.between(0.0, 3.99) as usize, 0.0));
        }
    }
    pub fn grab(&mut self) {
        self.trip = None;
        self.napping = false;
        self.says = None;
        self.shakes = 0.0;
        self.body = Body::Held { vx: 0.0, vy: 0.0 };
        self.act(Act::Dangle, 0.0);
    }
    /// The hand moves; `x`, `y` is the scruff.
    pub fn carry(&mut self, x: f32, y: f32, dt: f32, h: &Habits) {
        let Body::Held { vx, vy } = self.body else { return };
        let (nx, ny) = (x, y + 60.0 * h.s);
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
    pub fn let_go(&mut self, h: &Habits) {
        let Body::Held { vx, vy } = self.body else { return };
        let most = 1500.0 * h.s.max(0.6);
        self.body = Body::Air { vx: vx.clamp(-most, most) * 0.7, vy: vy.clamp(-most, most) * 0.7 };
        self.act(Act::Fall, 0.0);
    }
    /// Somebody clicked there.
    pub fn come(&mut self, x: f32) {
        if self.body == Body::Rest {
            self.napping = false;
            self.stops = 0;
            self.go(x, (x - self.x).abs() > 260.0, Act::Sit, 6.0);
        }
    }
    /// The playroom is there: in it goes.
    pub fn move_in(&mut self, w: &World) {
        let Some(d) = w.den else { return };
        self.napping = false;
        self.says = None;
        self.bored = 9.0;
        self.stops = 0;
        if self.body == Body::Rest {
            // Not to the cushion yet: to the middle, to have a look round.
            self.go(d.x0 + (d.x1 - d.x0) * 0.46, true, Act::Cheer, 2.2);
        }
    }
    /// The playroom goes away: out, and back to the corner.
    pub fn move_out(&mut self, w: &World, h: &Habits) {
        (self.ball, self.stops, self.bored, self.napping) = (None, 0, 25.0, false);
        if self.body == Body::Rest {
            self.go(home(w, h), true, Act::Sit, 8.0);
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
            self.napping = false;
            if let Some(b) = &mut self.ball {
                b.fun = 0.0;
            }
            self.go(home(w, h), true, Act::Sit, 6.0);
        }
    }
    pub fn nap(&mut self, w: &World, h: &Habits) {
        if self.body == Body::Rest {
            self.stops = 0;
            if let Some(b) = &mut self.ball {
                b.fun = 0.0;
            }
            self.go(home(w, h), false, Act::Sleep, 600.0);
        }
    }
    pub fn go_out(&mut self) {
        self.napping = false;
        self.bored = 0.0;
        self.left = 0.0;
    }
    pub fn toss(&mut self, w: &World, h: &Habits) {
        let way = if self.x > (w.left + w.right) / 2.0 { -1.0 } else { 1.0 };
        self.give(Toy::Yarn, (self.x + way * 30.0 * h.s, self.y - 110.0 * h.s), (way * 420.0 * w.k, -200.0 * w.k));
    }
    /// A toy comes out of the box at this place, this fast.
    pub fn give(&mut self, kind: Toy, at: (f32, f32), v: (f32, f32)) {
        self.stops = 0;
        self.ball = Some(Ball { kind, x: at.0, y: at.1, vx: v.0, vy: v.1, roll: 0.0, held: false, fun: 40.0, way: if v.0 < 0.0 { -1.0 } else { 1.0 }, rest: 0.0, still: 0.0 });
        self.napping = false;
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
        self.shakes = (self.shakes - dt * 1.6).max(0.0);
        let g = w.grounds();
        self.roll_ball(dt, w, &g, h, s);
        match self.body {
            Body::Held { .. } => {}
            Body::Air { vx, vy } => self.fly(dt, vx, vy, w, &g, h),
            Body::Ready { x, y, left } => {
                self.y = self.stand(dt, &g).unwrap_or(self.y);
                if left <= 0.0 {
                    self.launch(x, y, w);
                } else {
                    self.body = Body::Ready { x, y, left: left - dt };
                }
            }
            Body::Rest => match self.stand(dt, &g) {
                Some(y) => {
                    self.y = y;
                    self.live(dt, w, &g, h, s);
                }
                None => {
                    // What it stood on is gone.
                    self.body = Body::Air { vx: 0.0, vy: 0.0 };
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
        let y = g[under(g, self.x)].y;
        if vy > 0.0 && self.y >= y && was <= y + vy * dt + 2.0 {
            let hard = (vy / (1100.0 * w.k)).clamp(0.15, 1.0);
            self.y = y;
            self.body = Body::Rest;
            self.shape.high = 1.0 - 0.3 * hard;
            self.shape.wide = 1.0 + 0.24 * hard;
            for way in [-1.0, 1.0] {
                self.mote(Bit::Dust, (way * 16.0, -3.0), (way * 26.0, -5.0), 6.0 * hard + 2.0, 0.45, h);
            }
            if g[under(g, self.x)].island && !w.indoors(self.x) {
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
        if self.petted > 1.0 && self.trip.is_none() {
            self.act(Act::Purr, 1.4);
        }
        if self.play(w, g, h) {
            // Toys come first.
        } else if self.trip.is_none() && self.left <= 0.0 {
            self.decide(w, g, h, s);
        } else if self.trip.is_none() {
            self.hunt(dt, w, h, s);
        }
        if let Some(t) = self.trip {
            self.travel(dt, t, w, g, h);
        } else if self.act == Act::Swipe && self.t % 0.385 < dt && g[under(g, self.x)].island && !w.indoors(self.x) {
            self.events.push(Event::Touch(self.x + self.faces * 30.0 * h.s, self.y, 0.35));
        }
    }

    fn travel(&mut self, dt: f32, t: Trip, w: &World, g: &[Ground], h: &Habits) {
        let edge = 16.0 * h.s;
        let mut x = t.x.clamp(w.left + edge, w.right - edge);
        if let Some(d) = w.room() {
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
        let speed = if t.run { 250.0 } else { 78.0 } * h.s.max(0.5) * 1.35;
        // Past the point to jump from is as good as there.
        let there = left.abs() <= speed * dt + 1.0 || (leap.is_some() && left * way < 0.0);
        if !there {
            let d = left.signum() * speed * dt;
            self.x += d;
            self.faces = d.signum();
            self.stride += d.abs() / (if t.run { 82.0 } else { 31.0 } * h.s);
            self.act(if t.run { Act::Run } else { Act::Walk }, 1.0);
        } else if let Some((lx, ly, high)) = leap {
            self.faces = way;
            self.act(Act::Crouch, 1.0);
            self.body = Body::Ready {
                x: lx,
                y: ly,
                left: if high {
                    0.42
                } else if t.run {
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
            if !matches!(t.then, Act::Swipe) {
                self.faces = if self.x > middle { -1.0 } else { 1.0 };
            }
        }
    }

    fn decide(&mut self, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        let at = home(w, h);
        let away = self.out(w, h);
        if s.idle > 240.0 {
            // Nobody there. Time to sleep.
            self.napping = true;
            match away {
                true => self.go(at, false, Act::Sleep, 60.0),
                false => self.act(Act::Sleep, 60.0),
            }
            return;
        }
        if self.napping {
            self.napping = false;
            self.act(Act::Stretch, 2.2);
            return;
        }
        if self.act == Act::Sleep {
            self.act(Act::Stretch, 2.2);
            return;
        }
        let room = w.room();
        if room.is_some() && !w.indoors(self.x) {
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
            let run = self.dice.roll() < 0.3;
            if isles.is_empty() {
                // Only a taskbar: go for a walk along it.
                let x = self.dice.between(w.left + (w.right - w.left) * 0.1, w.right - (w.right - w.left) * 0.1);
                let then = self.dice.pick(&[(Act::Sit, 3.0), (Act::Groom, 2.0), (Act::Swipe, 2.0), (Act::Loaf, 1.0), (Act::Stretch, 1.0)]);
                let time = self.span(then);
                self.go(x, run, then, time);
                return;
            }
            let i = isles[(self.dice.roll() * isles.len() as f32) as usize % isles.len()];
            // Nothing to look over in a room.
            let peek = if room.is_some() { 0.0 } else { 2.5 };
            let then = self.dice.pick(&[(Act::Sit, 3.0), (Act::Groom, 2.0), (Act::Swipe, 3.0), (Act::Loaf, 2.0), (Act::Knead, 2.0), (Act::Stretch, 1.0), (Act::Peek, peek), (Act::Sit, 0.01)]);
            let room = (i.x1 - i.x0) * 0.5 - 20.0 * h.s;
            let mid = (i.x0 + i.x1) / 2.0;
            let x = if room > 0.0 { mid + self.dice.between(-room, room) } else { mid };
            let time = self.span(then);
            self.go(x, run, then, time);
            return;
        }
        if away {
            self.go(at, false, Act::Sit, 5.0);
            return;
        }
        let sleepy = if h.mood == Mood::Lively { 0.6 } else { 2.0 };
        let next = self.dice.pick(&[(Act::Sit, 4.0), (Act::Loaf, 3.0), (Act::Groom, 2.0), (Act::Sleep, sleepy), (Act::Stretch, 0.7), (Act::Knead, 0.6)]);
        let time = self.span(next);
        self.act(next, time);
    }
    fn span(&mut self, a: Act) -> f32 {
        let (from, to) = match a {
            Act::Sleep => (30.0, 80.0),
            Act::Loaf => (14.0, 32.0),
            Act::Sit => (6.0, 15.0),
            Act::Groom => (3.5, 6.0),
            Act::Stretch => (2.2, 2.4),
            Act::Swipe => (1.1, 2.3),
            Act::Peek => (4.0, 8.0),
            Act::Eat => (2.4, 3.0),
            _ => (3.0, 5.0),
        };
        self.dice.between(from, to)
    }

    /// Now and then the pointer is too tempting.
    fn hunt(&mut self, dt: f32, w: &World, h: &Habits, s: &Sense) {
        let (dx, dy) = (s.pointer.0 - self.x, s.pointer.1 - (self.y - 30.0 * h.s));
        let moving = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) > 1.0;
        let near = dx.abs() > 50.0 * h.s && dx.abs() < 330.0 * w.k && dy.abs() < 95.0 * w.k;
        let keen = match h.mood {
            Mood::Calm => 0.12,
            Mood::Normal => 0.45,
            Mood::Lively => 1.2,
        };
        if h.hunts && !w.indoors(self.x) && near && moving && self.chase_rest <= 0.0 && matches!(self.act, Act::Sit | Act::Stand | Act::Loaf) && self.dice.roll() < keen * dt {
            self.chase_rest = self.dice.between(18.0, 45.0);
            self.go(s.pointer.0 - dx.signum() * 24.0 * h.s, true, Act::Swipe, 1.5);
        }
    }

    /// Run after the toy that is out. False when there is nothing to run after.
    fn play(&mut self, w: &World, g: &[Ground], h: &Habits) -> bool {
        let Some(b) = self.ball else { return false };
        if b.fun <= 0.0 || self.act == Act::Purr || (self.act == Act::Stretch && self.left > 0.0) {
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
            self.act(if d.abs() < 60.0 * h.s { Act::Cheer } else { Act::Crouch }, 0.5);
            return true;
        }
        if self.act == Act::Eat {
            if self.t > 2.6 {
                self.ball = None;
                self.act(Act::Purr, 2.4);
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
            return false;
        }
        let d = b.x - self.x;
        let up = (self.y - b.y) / h.s;
        let near = d.abs() / h.s;
        if d.abs() > 6.0 {
            self.faces = if self.trip.is_none() { d.signum() } else { self.faces };
        }
        if self.act == Act::Swipe && self.t < 0.45 && self.trip.is_none() {
            return true;
        }
        if near < 44.0 && up < 84.0 {
            self.trip = None;
            if self.act == Act::Swipe || self.breath > 0.0 {
                self.act(Act::Crouch, 0.3);
            } else {
                self.breath = self.dice.between(0.5, 1.1);
                self.t = 0.0;
                self.act(Act::Swipe, 0.5);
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
    pub fn hold_ball(&mut self, x: f32, y: f32, dt: f32) {
        if let Some(b) = &mut self.ball {
            let dt = dt.max(0.004);
            let k = 1.0 - (-dt * 20.0).exp();
            b.vx += ((x - b.x) / dt - b.vx) * k;
            b.vy += ((y - b.y) / dt - b.vy) * k;
            b.roll += (x - b.x) * 0.03;
            (b.x, b.y, b.held, b.fun) = (x, y, true, 40.0);
        }
    }
    pub fn throw_ball(&mut self, h: &Habits) {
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
        let on = on && !self.ball.is_some_and(|b| b.kind.led());
        self.petted = if on && self.body == Body::Rest { (self.petted + moved.min(30.0) / 170.0).min(1.6) } else { self.petted };
        self.petted = (self.petted - dt * 0.55).max(0.0);
        // Look at the pointer, if it is near.
        let far = dx.hypot(dy + 55.0);
        let watching = matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Peek | Act::Crouch | Act::Dangle);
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
        self.shape = self.shape.toward(&to, k(self.act.haste()));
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
            Act::Sleep if self.t > 1.5 => {
                self.puff = 1.5;
                self.mote(Bit::Z, (head + 16.0 * self.faces, -40.0), (7.0 * self.faces, -15.0), self.t.sin().abs() * 3.0 + 7.0, 2.4, h);
            }
            Act::Purr => {
                self.puff = 0.45;
                self.mote(Bit::Heart, (head + wide * 22.0, -86.0), (wide * 8.0, -20.0), 11.0, 1.2, h);
            }
            Act::Flat => {
                self.puff = 0.35;
                self.mote(Bit::Star, (head + wide * 24.0, -38.0), (wide * 14.0, -14.0), 11.0, 0.9, h);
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

    const H: Habits = Habits { s: 0.8, home_right: true, mood: Mood::Lively, hunts: true };
    const FAR: Sense = Sense { pointer: (300.0, 200.0), idle: 0.0 };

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
                if c.body == Body::Rest {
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
            c.carry(1500.0 - i as f32 * 20.0, 400.0, 1.0 / 60.0, &H);
            c.step(1.0 / 60.0, &w, &H, &FAR);
        }
        assert!(c.held() && c.act == Act::Dangle);
        c.let_go(&H);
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
            c.carry(900.0 + if i / 5 % 2 == 0 { 90.0 } else { -90.0 } * ((i % 5) as f32 / 2.5 - 1.0), 600.0, 1.0 / 60.0, &H);
            c.step(1.0 / 60.0, &w, &H, &FAR);
        }
        assert!(c.dizzy());
        c.let_go(&H);
        let mut flat = false;
        run(&mut c, &w, &H, &FAR, 2.0, |c| flat |= c.act == Act::Flat);
        assert!(flat);
    }
    #[test]
    fn stroking_makes_it_purr() {
        let w = sample();
        let mut c = Cat::new(&w, &H, 5);
        for i in 0..90 {
            let s = Sense { pointer: (c.x + (i as f32 * 0.5).sin() * 20.0, c.y - 50.0), idle: 0.0 };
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
            Den { x0: at(0.0), x1: at(760.0), bed: at(120.0), open: true },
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
        let mut w = with_room();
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
        w.den.as_mut().unwrap().open = false;
        c.move_out(&w, &H);
        run(&mut c, &w, &H, &FAR, 12.0, |_| {});
        assert!(!w.indoors(c.x) && !c.out(&w, &H), "{}", c.x);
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
                let s = Sense { pointer: (880.0 + (a * 0.9).sin() * 120.0, 800.0 + (a * 1.7).sin() * 160.0), idle: 0.0 };
                c.step(1.0 / 60.0, &w, &H, &s);
                assert!(c.x.is_finite() && c.y.is_finite() && w.indoors(c.x), "{toy:?} {} {}", c.x, c.y);
                if let Some(b) = c.ball {
                    assert!(w.indoors(b.x) && b.y < 990.0, "{toy:?} {} {}", b.x, b.y);
                }
                hits += (c.act == Act::Swipe && was != Act::Swipe) as u32;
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
        assert!(c.act == Act::Sleep && !c.out(&w, &H));
        run(&mut c, &w, &H, &FAR, 62.0, |_| {});
        assert_ne!(c.act, Act::Sleep);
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
