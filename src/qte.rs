//! The little games at the stove, about ten seconds each: a different one for every food, and one button for all of them. Press at the right moment!
//! Kibble is poured while the bag is above the bowl. What belongs into the mix is taken from the belt, and the cucumbers are not. One tin is cut while the
//! blade is in the green, the other one is pulled open and let go in time. The mackerel is pulled up as soon as it bites, and the salmon leaps into the net.
//! Whoever is right in the middle gets twice as much, and whoever presses at the wrong moment loses a second.
//! The first time each of them is easy. Whoever gets all of it finds it much harder the next time: quicker, and with less room for the right moment (`Craft`).
//! And so it is within one game: the first portion is easy to get, and each one after it is another matter (`RISES`).
use crate::life::Dice;
use crate::pantry::Food;

/// Whether there is a coin to win: for all of it, or not at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Prize {
    #[default]
    None,
    There,
    Won,
    Missed,
}
/// What the fish is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Away,
    /// It only looks at it. Who pulls now has nothing.
    Sniffs,
    Bites,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Kibble,
    Fish,
    /// Every cat knows that these are dangerous.
    Cucumber,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub x: f32,
    pub what: What,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Game {
    /// The bag at `bag` goes to and fro above the bowl at `bowl`, which is on its way to `to`. `wide` is half of the good place.
    /// What was poured is `falls` seconds old and worth so much.
    Pour { bag: f32, speed: f32, bowl: f32, to: f32, wide: f32, falls: Option<(f32, u32)>, got: u32 },
    /// The blade goes around the tin: `at`, and the good place around `green`, in turns.
    Open { at: f32, speed: f32, green: f32, wide: f32, cuts: u32 },
    /// The fish changes its mind in `next` seconds. A bite lasts for `wide` of them. `near` is how close it is to the hook, and `up` how far it has
    /// been pulled up, both from 0 to 1.
    Bite { mood: Mood, next: f32, wide: f32, near: f32, up: f32, pulls: u32 },
    /// They come along on a belt from the right, the next one in `next` seconds, and are good around `MARK`. What was taken is `falls` seconds old.
    Sort { items: Vec<Item>, speed: f32, wide: f32, next: f32, bad: u32, falls: Option<(f32, Item)>, got: u32 },
    /// As long as the button is `held` the `pull` gets stronger, up to 1, where it slips. It has to be let go around `green`.
    Pull { pull: f32, held: bool, speed: f32, green: f32, wide: f32, got: u32 },
    /// The salmon is under water for `wait` seconds. Then it leaps, and is at `at` of its way, from 0 to 1. The net is around `net` on the way of a
    /// `high` leap, and below it a low one goes by. `had` is how long ago one landed in it.
    Leap { wait: f32, at: f32, speed: f32, high: bool, net: f32, to: f32, wide: f32, had: Option<f32>, got: u32 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Miss,
    /// It was too late for that one. That costs nothing but the time it took.
    Late,
    Good,
    Best,
}
/// Something happened there, so many seconds ago.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    pub x: f32,
    pub hit: Hit,
    pub age: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Qte {
    pub food: Food,
    pub game: Game,
    /// Seconds that are left, and that there were.
    pub left: f32,
    pub all: f32,
    /// How many portions, once it is over.
    pub won: Option<u32>,
    /// All of it is done, for so many seconds. One may look at it for a moment.
    pub full: Option<f32>,
    pub prize: Prize,
    /// There was no room for what was won.
    pub spills: bool,
    pub pops: Vec<Pop>,
    dice: Dice,
}

/// What the wrong moment costs, in seconds.
pub const MISS: f32 = 1.0;
/// This part of the good place counts twice.
pub const BEST: f32 = 0.35;
/// How long it falls into the bowl.
pub const FALLS: f32 = 0.32;
/// How long one sees that it is done.
pub const RESTS: f32 = 0.7;
/// How long something that happened can be seen.
pub const POPS: f32 = 0.7;
/// Where things are taken from the belt.
pub const MARK: f32 = 0.36;
/// So long the water moves before the salmon leaps.
pub const WARNS: f32 = 0.35;
/// A caught salmon stays in the net for so long.
pub const HOLDS: f32 = 0.45;
/// How hard it gets in the end. It begins with 0.
pub const HARDEST: u32 = 5;
/// How quick it is each time, and how large the good place. The largest step is the one after the first time, where everybody notices it. The last ones are
/// small: there even somebody good gets all of it only now and then, and nobody could do much more.
const QUICK: [f32; HARDEST as usize + 1] = [0.90, 1.06, 1.16, 1.24, 1.30, 1.35];
const ROOM: [f32; HARDEST as usize + 1] = [1.18, 0.80, 0.66, 0.57, 0.51, 0.47];
/// How much quicker it gets with everything that went right, and how much of the good place is left.
const HURRIES: f32 = 1.05;
const SHRINKS: f32 = 0.97;
/// The same with every portion that is done, on top of that, if there is another one to win: two have to be worth more than one.
const RISES: (f32, f32) = (1.12, 0.78);
/// How far the bag goes.
const ENDS: (f32, f32) = (0.10, 0.90);

/// The shorter way from `b` to `a` around the tin, in turns.
fn apart(a: f32, b: f32) -> f32 {
    (a - b + 0.5).rem_euclid(1.0) - 0.5
}
/// How good that is, so far away from the middle.
fn judge(off: f32, wide: f32) -> Hit {
    if off > wide {
        Hit::Miss
    } else if off <= wide * BEST {
        Hit::Best
    } else {
        Hit::Good
    }
}
fn points(hit: Hit) -> u32 {
    match hit {
        Hit::Best => 2,
        Hit::Good => 1,
        _ => 0,
    }
}

impl Qte {
    /// The same with a coin in it.
    pub fn with_coin(food: Food, hard: u32, dice: &mut Dice) -> Qte {
        Qte { prize: Prize::There, ..Qte::new(food, hard, dice) }
    }
    /// `hard`: from 0 to `HARDEST`.
    pub fn new(food: Food, hard: u32, dice: &mut Dice) -> Qte {
        let h = hard.min(HARDEST) as usize;
        let (quick, room) = (QUICK[h], ROOM[h]);
        let mut dice = Dice::new(1 + (dice.roll() * 1.0e6) as u64);
        (0..8).for_each(|_| _ = dice.roll());
        let pour = |speed, wide| Game::Pour { bag: ENDS.0, speed, bowl: 0.6, to: 0.6, wide, falls: None, got: 0 };
        let open = |speed, wide| Game::Open { at: 0.0, speed, green: 0.4, wide, cuts: 0 };
        let sort = |speed, wide| Game::Sort { items: vec![], speed, wide, next: 0.0, bad: 0, falls: None, got: 0 };
        let pull = |speed, wide| Game::Pull { pull: 0.0, held: false, speed, green: 0.7, wide, got: 0 };
        let leap = |speed, wide| Game::Leap { wait: 0.8, at: 0.0, speed, high: true, net: 0.5, to: 0.5, wide, had: None, got: 0 };
        let bite = |wide| Game::Bite { mood: Mood::Away, next: 1.0, wide, near: 0.0, up: 0.0, pulls: 0 };
        let (game, all) = match food {
            // Nobody cooks for a kitten.
            Food::Kibble | Food::Milk | Food::Porridge => (pour(0.80 * quick, 0.100 * room), 13.0),
            Food::Mix => (sort(0.47 * quick, 0.080 * room), 13.0),
            Food::Pate => (open(0.54 * quick, 0.051 * room), 13.0),
            Food::Tuna => (pull(0.66 * quick, 0.095 * room), 14.0),
            Food::Mackerel => (bite(0.50 * room.powf(0.79)), 14.5),
            Food::Salmon => (leap(1.05 * quick.sqrt(), 0.121 * room.powf(1.2)), 15.0),
        };
        Qte { food, game, left: all, all, won: None, full: None, prize: Prize::None, spills: false, pops: vec![], dice }
    }
    /// What it takes for one portion, for two and so on. The last one is the end of it.
    pub fn steps(&self) -> &'static [u32] {
        steps(self.food)
    }
    /// How far it is with that.
    pub fn got(&self) -> u32 {
        match &self.game {
            Game::Pour { got, .. } => *got,
            Game::Open { cuts, .. } => *cuts,
            Game::Bite { pulls, .. } => *pulls,
            Game::Sort { got, .. } | Game::Pull { got, .. } | Game::Leap { got, .. } => *got,
        }
    }
    /// What it would be worth now.
    pub fn worth(&self) -> u32 {
        self.steps().iter().filter(|s| self.got() >= **s).count() as u32
    }
    pub fn over(&self) -> bool {
        self.won.is_some()
    }
    /// That was it. The coin is for all of it.
    fn ends(&mut self) {
        self.won = Some(self.worth());
        if self.prize == Prize::There {
            self.prize = if self.worth() == self.steps().len() as u32 { Prize::Won } else { Prize::Missed };
        }
    }
    /// There were `had` portions before this. With every new one the next is harder to get.
    fn rises(&mut self, had: u32) {
        let n = self.worth();
        if n <= had || n == self.steps().len() as u32 {
            return;
        }
        let (quicker, less) = (RISES.0.powi((n - had) as i32), RISES.1.powi((n - had) as i32));
        match &mut self.game {
            Game::Pour { speed, wide, .. } | Game::Open { speed, wide, .. } | Game::Sort { speed, wide, .. } | Game::Pull { speed, wide, .. } | Game::Leap { speed, wide, .. } => {
                *speed *= quicker;
                *wide *= less;
            }
            Game::Bite { wide, .. } => *wide *= less,
        }
    }
    fn pop(&mut self, x: f32, hit: Hit) {
        self.pops.push(Pop { x, hit, age: 0.0 });
        if hit == Hit::Miss {
            self.left -= MISS;
        }
    }
    /// Somebody pulls at it.
    pub fn held(&self) -> bool {
        matches!(self.game, Game::Pull { held: true, .. })
    }
    /// `hold`: the button is still down.
    pub fn step(&mut self, dt: f32, hold: bool) {
        self.pops.iter_mut().for_each(|p| p.age += dt);
        self.pops.retain(|p| p.age < POPS);
        if self.over() {
            return;
        }
        if let Some(t) = &mut self.full {
            *t += dt;
            if *t >= RESTS {
                self.ends();
            }
            return;
        }
        self.left -= dt;
        let had = self.worth();
        let mut news = None;
        let mut falling = false;
        let most = steps(self.food).last().copied().unwrap_or(1);
        let dice = &mut self.dice;
        match &mut self.game {
            Game::Pour { bag, speed, bowl, to, wide, falls, got } => {
                *bowl += (*to - *bowl) * (1.0 - (-dt * 12.0).exp());
                if let Some((age, worth)) = falls {
                    // The bag waits for it.
                    *age += dt;
                    falling = true;
                    if *age >= FALLS {
                        news = Some((*bag, [Hit::Miss, Hit::Good, Hit::Best][*worth as usize]));
                        if *worth > 0 {
                            *got += *worth;
                            *speed *= HURRIES;
                            *wide *= SHRINKS;
                            // Somewhere else, so that nobody can do it with closed eyes.
                            let far = dice.between(0.2, 0.42);
                            *to = if *to + far > 0.8 || *to - far > 0.2 && dice.roll() < 0.5 { *to - far } else { *to + far }.clamp(0.2, 0.8);
                        }
                        *falls = None;
                    }
                } else {
                    *bag += *speed * dt;
                    if *bag < ENDS.0 || *bag > ENDS.1 {
                        *bag = bag.clamp(ENDS.0, ENDS.1);
                        *speed = -*speed;
                    }
                }
            }
            Game::Open { at, speed, .. } => *at = (*at + *speed * dt).rem_euclid(1.0),
            Game::Bite { mood, next, wide, near, up, pulls } => {
                let there = if *mood == Mood::Away { 0.0 } else { 1.0 };
                *near += (there - *near) * (1.0 - (-dt * 14.0).exp());
                *up += (*pulls as f32 / most as f32 - *up) * (1.0 - (-dt * 8.0).exp());
                *next -= dt;
                if *next <= 0.0 {
                    let was = *mood;
                    (*mood, *next) = match was {
                        Mood::Away if dice.roll() < 0.4 => (Mood::Sniffs, dice.between(0.35, 0.6)),
                        Mood::Away => (Mood::Bites, *wide),
                        // Sometimes it bites after all.
                        Mood::Sniffs if dice.roll() < 0.5 => (Mood::Bites, *wide),
                        _ => (Mood::Away, dice.between(0.5, 1.3)),
                    };
                    if was == Mood::Bites {
                        news = Some((0.5, Hit::Late));
                    }
                }
            }
            Game::Sort { items, speed, next, bad, falls, .. } => {
                items.iter_mut().for_each(|i| i.x -= *speed * dt);
                items.retain(|i| i.x > -0.1);
                *falls = falls.map(|f| (f.0 + dt, f.1)).filter(|f| f.0 < FALLS);
                *next -= dt;
                if *next <= 0.0 {
                    // Never too close to each other, and not always just as far.
                    *next += dice.between(0.21, 0.36) / *speed;
                    let roll = dice.roll();
                    let what = if roll < 0.38 && *bad < 2 { What::Cucumber } else if roll < 0.6 { What::Fish } else { What::Kibble };
                    *bad = if what == What::Cucumber { *bad + 1 } else { 0 };
                    items.push(Item { x: 1.08, what });
                }
            }
            Game::Pull { pull, held, speed, green, wide, got } => {
                if *held && hold {
                    *pull += *speed * dt;
                    if *pull >= 1.0 {
                        // It slipped out of the hand.
                        *held = false;
                        news = Some((1.0, Hit::Miss));
                    }
                } else if *held {
                    *held = false;
                    // Who only touches it has not pulled yet.
                    if *pull > 0.12 {
                        let hit = judge((*pull - *green).abs(), *wide);
                        news = Some((*pull, hit));
                        if hit != Hit::Miss {
                            *got += points(hit);
                            *speed *= HURRIES;
                            *wide *= SHRINKS;
                            *green = dice.between(0.40, 0.80);
                        }
                    }
                } else {
                    *pull = (*pull - 4.0 * dt).max(0.0);
                }
            }
            Game::Leap { wait, at, speed, high, net, to, had, .. } => {
                *had = had.map(|t| t + dt).filter(|t| *t < HOLDS);
                if had.is_none() {
                    *net += (*to - *net) * (1.0 - (-dt * 9.0).exp());
                }
                if *wait > 0.0 {
                    *wait -= dt;
                    if *wait <= 0.0 {
                        (*at, *high) = (0.0, dice.roll() > 0.3);
                    }
                } else {
                    *at += *speed * dt;
                    if *at >= 1.0 {
                        (*at, *wait) = (0.0, dice.between(0.45, 1.0));
                    }
                }
            }
        }
        if let Some((x, hit)) = news {
            self.pop(x, hit);
        }
        self.rises(had);
        if self.worth() == self.steps().len() as u32 {
            self.full = Some(0.0);
        } else if self.left <= 0.0 && !falling {
            // What still falls counts.
            self.ends();
        }
    }
    /// The space bar, or a click: once for every time it goes down.
    pub fn press(&mut self) {
        if self.over() || self.full.is_some() || self.left <= 0.0 {
            return;
        }
        let had = self.worth();
        let dice = &mut self.dice;
        let (x, hit) = match &mut self.game {
            Game::Pour { bag, bowl, wide, falls, .. } => {
                if falls.is_none() {
                    let hit = judge((*bag - *bowl).abs(), *wide);
                    *falls = Some((0.0, points(hit)));
                }
                // One sees it when it is down.
                return;
            }
            Game::Open { at, speed, green, wide, cuts } => {
                let (x, hit) = (*at, judge(apart(*at, *green).abs(), *wide));
                if hit != Hit::Miss {
                    *cuts += points(hit);
                    // A little quicker and smaller, and it is somewhere else.
                    *speed *= HURRIES;
                    *wide *= SHRINKS;
                    *green = (*at + dice.between(0.32, 0.62)).rem_euclid(1.0);
                }
                (x, hit)
            }
            Game::Sort { items, speed, wide, falls, got, .. } => {
                // Whatever is nearest to the mark.
                let near = (0..items.len()).min_by(|a, b| (items[*a].x - MARK).abs().total_cmp(&(items[*b].x - MARK).abs()));
                let hit = near.map_or(Hit::Miss, |i| if items[i].what == What::Cucumber { Hit::Miss } else { judge((items[i].x - MARK).abs(), *wide) });
                if let Some(i) = near.filter(|_| hit != Hit::Miss) {
                    *falls = Some((0.0, items.remove(i)));
                    *got += points(hit);
                    *speed *= 1.03;
                    *wide *= SHRINKS;
                }
                (MARK, hit)
            }
            Game::Pull { pull, held, .. } => {
                // It counts when it is let go.
                (*pull, *held) = (0.0, true);
                return;
            }
            Game::Leap { wait, at, speed, high, net, to, wide, had, got } => {
                let hit = if *wait <= 0.0 && *high { judge((*at - *net).abs(), *wide) } else { Hit::Miss };
                let x = *net;
                if hit != Hit::Miss {
                    *got += points(hit);
                    *speed *= 1.03;
                    *wide *= SHRINKS;
                    (*had, *at, *wait) = (Some(0.0), 0.0, HOLDS + dice.between(0.45, 0.8));
                    *to = dice.between(0.32, 0.72);
                }
                (x, hit)
            }
            Game::Bite { mood, next, wide, pulls, .. } => {
                let hit = if *mood == Mood::Bites { Hit::Good } else { Hit::Miss };
                if hit == Hit::Good {
                    *pulls += 1;
                    *wide *= SHRINKS;
                }
                // It has to get over that.
                (*mood, *next) = (Mood::Away, dice.between(0.5, 1.3));
                (0.5, hit)
            }
        };
        self.pop(x, hit);
        self.rises(had);
        if self.worth() == self.steps().len() as u32 {
            self.full = Some(0.0);
        }
    }
    /// For the pictures: somewhere in the middle of it, just after a miss, or all of it done.
    pub fn stage(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        let some = self.steps()[0].min(4);
        let most = self.steps()[self.steps().len() - 1];
        self.left = self.all * [1.0, 0.6, 0.2, 0.4][n];
        let have = if n == 3 { most } else { some };
        match &mut self.game {
            Game::Pour { bag, bowl, to, falls, got, .. } => {
                (*bowl, *to, *got) = (0.4, 0.4, have);
                *bag = if n == 2 { 0.7 } else { 0.41 };
                *falls = (n == 1).then_some((FALLS * 0.6, 2));
            }
            Game::Open { at, green, cuts, .. } => (*at, *green, *cuts) = (0.16, if n == 1 { 0.2 } else { 0.55 }, have),
            Game::Sort { .. } | Game::Pull { .. } | Game::Leap { .. } => {}
            Game::Bite { mood, near, up, pulls, next, wide } => {
                *mood = [Mood::Away, Mood::Bites, Mood::Sniffs, Mood::Away][n];
                *next = *wide * 0.6;
                (*near, *up, *pulls) = (1.0, have as f32 / most as f32 * 0.6, have);
            }
        }
        match &mut self.game {
            Game::Sort { items, falls, got, .. } => {
                let all = [What::Kibble, What::Cucumber, What::Fish, What::Kibble];
                *items = all.into_iter().enumerate().map(|(i, what)| Item { x: 0.12 + i as f32 * 0.27, what }).collect();
                *falls = (n == 1).then_some((FALLS * 0.5, Item { x: MARK, what: What::Fish }));
                *got = have;
            }
            Game::Pull { pull, held, green, got, .. } => (*pull, *held, *green, *got) = ([0.0, 0.68, 0.3, 0.0][n], n == 1, 0.7, have),
            Game::Leap { wait, at, high, net, had, got, .. } => {
                (*wait, *at, *high, *net, *got) = (if n == 3 { 0.3 } else { 0.0 }, [0.0, 0.34, 0.5, 0.0][n], n == 1, 0.42, have);
                *had = (n == 3).then_some(0.1);
            }
            _ => {}
        }
        self.full = (n == 3).then_some(0.4);
        self.pops.push(Pop { x: if matches!(self.game, Game::Open { .. }) { 0.16 } else { 0.41 }, hit: [Hit::Good, Hit::Good, Hit::Miss, if self.steps().len() == 1 { Hit::Good } else { Hit::Best }][n], age: 0.12 });
    }
    /// Whether somebody who never misses the right moment would press now, and whether they would hold it down.
    #[cfg(test)]
    pub fn clever(&self) -> (bool, bool) {
        let best = |off: f32, wide: f32| judge(off.abs(), wide) == Hit::Best;
        match &self.game {
            Game::Pour { bag, bowl, to, wide, falls, .. } => (falls.is_none() && (bowl - to).abs() < 0.01 && best(bag - bowl, *wide), false),
            Game::Open { at, green, wide, .. } => (best(apart(*at, *green), *wide), false),
            Game::Bite { mood, .. } => (*mood == Mood::Bites, false),
            Game::Sort { items, wide, .. } => (items.iter().any(|i| i.what != What::Cucumber && best(i.x - MARK, *wide)), false),
            Game::Pull { pull, held, green, wide, .. } => (!held, !held || !best(pull - green, *wide)),
            Game::Leap { wait, at, high, net, wide, .. } => (*wait <= 0.0 && *high && best(at - net, *wide), false),
        }
    }
}
/// See `Qte::steps`.
pub fn steps(f: Food) -> &'static [u32] {
    match f {
        Food::Kibble | Food::Milk | Food::Porridge => &[2, 5, 8],
        Food::Mix => &[4, 7, 11],
        Food::Pate => &[3, 8],
        Food::Tuna => &[3, 7],
        Food::Mackerel => &[5],
        Food::Salmon => &[5],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    fn made(food: Food, hard: u32, seed: u64, coin: bool) -> (Qte, Dice) {
        let mut d = Dice::new(seed * 977 + 5);
        (0..9).for_each(|_| _ = d.roll());
        (if coin { Qte::with_coin(food, hard, &mut d) } else { Qte::new(food, hard, &mut d) }, d)
    }
    /// Somebody who needs `late` seconds to see something, and who misses the right moment by as much as `sloppy` seconds.
    fn plays(food: Food, hard: u32, seed: u64, late: f32, sloppy: f32, coin: bool) -> (u32, f32, Prize) {
        let (mut q, mut d) = made(food, hard, seed, coin);
        // Seconds until the button goes down, and up again.
        let (mut plan, mut lets_go) = (None::<f32>, None::<f32>);
        let (mut was, mut leaps, mut seen) = (Mood::Away, false, None::<f32>);
        for i in 0..3000 {
            if let Some(won) = q.won {
                return (won, i as f32 * DT, q.prize);
            }
            // One knows when it will be there, more or less.
            let slip = d.between(-sloppy, sloppy);
            let fooled = d.roll() < sloppy;
            match &q.game {
                Game::Pour { bag, speed, to, falls, .. } => {
                    if plan.is_none() && falls.is_none() {
                        let ahead = (to - bag) * speed.signum();
                        let wall = if *speed > 0.0 { ENDS.1 } else { ENDS.0 };
                        let way = if ahead > 0.06 { ahead } else { (wall - bag).abs() + (wall - to).abs() };
                        plan = Some((way / speed.abs() + slip).max(0.0));
                    }
                }
                Game::Open { at, speed, green, .. } => {
                    if plan.is_none() {
                        plan = Some((apart(*green, *at).rem_euclid(1.0) / speed + slip).max(0.0));
                    }
                }
                Game::Bite { mood, .. } => {
                    if *mood != was {
                        if (*mood == Mood::Bites || *mood == Mood::Sniffs && fooled) && plan.is_none() {
                            plan = Some((late + slip).max(0.1));
                        }
                        was = *mood;
                    }
                }
                Game::Sort { items, speed, .. } => {
                    // One after the other, and each of them once. `seen` is where the last one is that was looked at.
                    seen = seen.map(|x| x - speed * DT);
                    if plan.is_none() {
                        if let Some(i) = items.iter().find(|i| i.x > MARK + 0.05 && seen.is_none_or(|x| i.x > x + 0.01)) {
                            seen = Some(i.x);
                            if i.what != What::Cucumber || fooled {
                                plan = Some(((i.x - MARK) / speed + slip).max(0.0));
                            }
                        }
                    }
                }
                Game::Pull { held, green, speed, .. } => {
                    if !held && plan.is_none() {
                        plan = Some(late);
                        // To let go in time is harder than to press in time.
                        lets_go = Some(late + green / speed + 1.4 * slip);
                    }
                }
                Game::Leap { wait, at, high, net, speed, .. } => {
                    let now = *wait <= 0.0;
                    if now && !leaps && (*high || fooled) && plan.is_none() {
                        plan = Some(((net - at) / speed + slip).max(0.1));
                    }
                    leaps = now;
                }
            }
            plan = plan.map(|t| t - DT);
            lets_go = lets_go.map(|t| t - DT);
            if plan.is_some_and(|t| t <= 0.0) {
                q.press();
                plan = None;
            }
            q.step(DT, lets_go.is_some_and(|t| t > 0.0));
        }
        panic!("{food:?} never ends");
    }
    const GOOD: (f32, f32) = (0.24, 0.06);
    const FAIR: (f32, f32) = (0.32, 0.14);
    const SLOW: (f32, f32) = (0.42, 0.22);
    /// Which part of all there is, on average.
    fn yields(food: Food, hard: u32, (late, sloppy): (f32, f32)) -> f32 {
        (0..200).map(|s| plays(food, hard, s, late, sloppy, false).0).sum::<u32>() as f32 / 200.0 / steps(food).len() as f32
    }
    /// How often somebody gets that many portions or more.
    fn gets(food: Food, hard: u32, (late, sloppy): (f32, f32), many: u32) -> f32 {
        (0..400).filter(|s| plays(food, hard, *s, late, sloppy, false).0 >= many).count() as f32 / 400.0
    }
    /// What somebody gets who cooks it over and over, while it gets harder and easier: on average, and how hard it is then.
    fn settles(food: Food, (late, sloppy): (f32, f32)) -> (f32, f32) {
        let (mut all, mut hard, mut c) = (0, 0, crate::pantry::Craft::default());
        for s in 0..1000 {
            let won = plays(food, c.hard(food), s, late, sloppy, false).0;
            if s >= 200 {
                (all, hard) = (all + won, hard + c.hard(food));
            }
            c.made(food, won);
        }
        (all as f32 / 800.0 / steps(food).len() as f32, hard as f32 / 800.0)
    }
    /// `cargo test how_hard -- --ignored --nocapture`. What they settle at is what `life::days` reckons with.
    #[test]
    #[ignore = "to look at"]
    fn how_hard_it_is() {
        for (name, who) in [("good", GOOD), ("fair", FAIR), ("slow", SLOW)] {
            for f in Food::ALL {
                let all: Vec<f32> = (0..=HARDEST).map(|h| yields(f, h, who)).collect();
                let (much, hard) = settles(f, who);
                println!("{name} {f:?}: {all:.2?}, settles at {much:.2}, {hard:.1} hard");
                let parts = |h| (1..=steps(f).len() as u32).map(|n| format!("{:.0}", gets(f, h, who, n) * 100.0)).collect::<Vec<_>>().join("/");
                println!("    one, two, three portions in %: {}", (0..=HARDEST).map(parts).collect::<Vec<_>>().join("  "));
            }
        }
    }
    /// The first time is easy for everybody. Then it gets harder step by step, and in the end an ordinary one gets little of it, and somebody good still more than half.
    #[test]
    fn it_begins_easily_and_gets_harder() {
        let mut wrong = vec![];
        for f in Food::ALL {
            let of = |who| (0..=HARDEST).map(|h| yields(f, h, who)).collect::<Vec<f32>>();
            let (good, fair, slow) = (of(GOOD), of(FAIR), of(SLOW));
            let end = HARDEST as usize;
            let steps = |all: &[f32]| all.windows(2).all(|y| y[1] < y[0] + 0.03);
            let secs = (0..=HARDEST).map(|h| (0..200).map(|s| plays(f, h, s, FAIR.0, FAIR.1, false).1).sum::<f32>() / 200.0);
            println!("{f:?}: good {good:.2?} fair {fair:.2?} slow {slow:.2?}, {:.1?} s", secs.clone().collect::<Vec<_>>());
            let first = good[0] > 0.93 && fair[0] > 0.7 && slow[0] > 0.35;
            let last = (0.5..0.85).contains(&good[end]) && (0.04..0.45).contains(&fair[end]);
            if !(first && last && steps(&good) && steps(&fair) && steps(&slow) && fair[end] < fair[0] - 0.3 && secs.clone().all(|s| (4.0..14.5).contains(&s))) {
                wrong.push(f);
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
    /// Whoever has just got all of it notices that it is harder now, and that the second portion is another matter than the first.
    #[test]
    fn the_next_one_is_much_harder_than_the_last() {
        for f in Food::ALL {
            let most = steps(f).len() as u32;
            let all: Vec<f32> = (0..=HARDEST).map(|h| [GOOD, FAIR].map(|who| gets(f, h, who, most)).iter().sum::<f32>() / 2.0).collect();
            println!("{f:?} all of it {all:.2?}");
            assert!(all[1] < all[0] - 0.08 && all[2] < all[0] - 0.24 && all[3] < all[0] - 0.33 && all[end()] < 0.5, "{f:?} {all:.2?}");
            for (h, n) in (1..=HARDEST).flat_map(|h| (1..most).map(move |n| (h, n))) {
                let (one, two) = (gets(f, h, FAIR, n), gets(f, h, FAIR, n + 1));
                assert!(two < 0.8 * one, "{f:?} {h} {n}: {one} {two}");
            }
        }
    }
    fn end() -> usize {
        HARDEST as usize
    }
    #[test]
    fn the_better_the_harder() {
        // Step by step from kibble to salmon, over all the times one cooks them. For somebody slow two that are next to each other may be about the same.
        for (who, about) in [(FAIR, 0.01), (SLOW, 0.06)] {
            let all = Food::ALL.map(|f| (0..=HARDEST).map(|h| yields(f, h, who)).sum::<f32>() / (HARDEST + 1) as f32);
            println!("{all:.2?}");
            assert!(all.windows(2).all(|y| y[0] + about > y[1]) && all[0] > all[5] + 0.15, "{all:.2?} {who:?}");
        }
    }
    #[test]
    fn who_does_nothing_gets_nothing_and_who_presses_all_the_time_hardly_more() {
        for (f, hard) in Food::ALL.into_iter().flat_map(|f| [(f, 0), (f, HARDEST)]) {
            for every in [None, Some(6), Some(20)] {
                let mut all = 0;
                for seed in 0..40 {
                    let (mut q, _) = made(f, hard, seed, false);
                    let mut n = 0;
                    while !q.over() {
                        n += 1;
                        if every.is_some_and(|e| n % e == 0) {
                            q.press();
                        }
                        q.step(DT, every.is_some_and(|e| n % e < e / 2));
                        assert!(n < 20 * 60, "{f:?}");
                    }
                    all += q.won.unwrap();
                }
                println!("{f:?} {hard} {every:?} {all}");
                // At most one portion each time.
                assert!(all <= if every.is_none() { 0 } else { 40 }, "{f:?} {hard} {every:?} {all}");
            }
        }
    }
    #[test]
    fn the_coin_is_for_all_of_it() {
        for (f, hard) in Food::ALL.into_iter().flat_map(|f| [(f, 0), (f, HARDEST)]) {
            for s in 0..100 {
                let (won, secs, prize) = plays(f, hard, s, FAIR.0, FAIR.1, true);
                assert!(secs < 18.0 && prize == if won == steps(f).len() as u32 { Prize::Won } else { Prize::Missed });
                // It is the same game without one.
                assert_eq!(plays(f, hard, s, FAIR.0, FAIR.1, false), (won, secs, Prize::None));
            }
        }
    }
    #[test]
    fn a_miss_costs_a_second_and_the_middle_counts_twice() {
        let mut q = Qte::new(Food::Pate, 0, &mut Dice::new(3));
        q.press();
        assert!(q.won.is_none() && q.got() == 0 && q.left == q.all - MISS && q.pops[0].hit == Hit::Miss);
        let Game::Open { at, green, .. } = &mut q.game else { panic!() };
        *at = *green;
        q.press();
        assert_eq!(q.got(), 2);
        // It counts when it is down, and one cannot pour twice at once.
        let mut q = Qte::new(Food::Kibble, 0, &mut Dice::new(3));
        for (off, got) in [(0.0, 2), (0.08, 3), (0.2, 3)] {
            let Game::Pour { bag, bowl, to, .. } = &mut q.game else { panic!() };
            (*bowl, *bag) = (*to, *to - off);
            let was = q.got();
            q.press();
            q.press();
            assert_eq!(q.got(), was);
            (0..25).for_each(|_| q.step(DT, false));
            assert_eq!(q.got(), got);
        }
        // A fish that only looks is not to be had, and one that bites is.
        let mut q = Qte::new(Food::Mackerel, 0, &mut Dice::new(3));
        for (what, pulls) in [(Mood::Sniffs, 0), (Mood::Away, 0), (Mood::Bites, 1)] {
            let Game::Bite { mood, .. } = &mut q.game else { panic!() };
            *mood = what;
            q.press();
            assert!(q.got() == pulls && matches!(q.game, Game::Bite { mood: Mood::Away, .. }));
        }
        // A cucumber stays on the belt, and a fish does not.
        let mut q = Qte::new(Food::Mix, 0, &mut Dice::new(3));
        for (what, x, got) in [(What::Cucumber, MARK, 0), (What::Fish, MARK + 0.1, 0), (What::Fish, MARK, 2)] {
            let Game::Sort { items, .. } = &mut q.game else { panic!() };
            *items = vec![Item { x, what }];
            q.press();
            let Game::Sort { items, .. } = &q.game else { panic!() };
            assert!(q.got() == got && items.is_empty() == (got > 0));
        }
        // To touch it costs nothing. Too much of it does, and too little.
        let mut q = Qte::new(Food::Tuna, 0, &mut Dice::new(3));
        for (to, got, hit) in [(0.05, 0, None), (0.4, 0, Some(Hit::Miss)), (1.05, 0, Some(Hit::Miss)), (0.7, 2, Some(Hit::Best))] {
            q.pops.clear();
            q.press();
            let Game::Pull { speed, .. } = q.game else { panic!() };
            (0..(to / speed / 0.001) as u32).for_each(|_| q.step(0.001, true));
            q.step(0.001, false);
            assert!(q.got() == got && q.pops.last().map(|p| p.hit) == hit, "{to} {q:?}");
        }
        // A low leap goes by under the net.
        let mut q = Qte::new(Food::Salmon, 0, &mut Dice::new(3));
        for (is_high, much) in [(false, 0), (true, 2)] {
            let Game::Leap { wait, at, high, net, .. } = &mut q.game else { panic!() };
            (*wait, *at, *high) = (0.0, *net, is_high);
            q.press();
            assert_eq!(q.got(), much);
        }
    }
    #[test]
    fn who_never_misses_the_moment_gets_everything() {
        for f in Food::ALL {
            for seed in 0..40 {
                let (mut q, _) = made(f, seed as u32 % (HARDEST + 1), seed, true);
                while !q.over() {
                    let (press, hold) = q.clever();
                    if press {
                        q.press();
                    }
                    q.step(DT, hold);
                }
                assert!(q.won == Some(steps(f).len() as u32) && q.prize == Prize::Won, "{f:?}");
            }
        }
    }
}
