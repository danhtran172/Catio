//! What it does about being tired of things: it plays with less and less of itself, turns its back on a toy, asks for another one,
//! wants something else to eat, waits where the bowl always is, and keeps out of reach of a hand that was rough.
use super::*;
use crate::clock::{ASKS, MINUTE};
use crate::pantry::Food;
use crate::whims::{AGAIN, BORED, KEEN};
use crate::will::Wish;

/// It would like to play with you again after so long.
const MISSES_GAMES: f32 = 12.0 * MINUTE;
/// So long it waits for what it has asked for, and for you to notice it.
const HOPES: f32 = 150.0;
const NOTICE: f32 = 45.0;
/// So often it strikes at a dot of light before that is too stupid.
const FUTILE: u32 = 14;

#[derive(Clone, Debug, Default)]
pub struct Game {
    /// It has turned its back on this one, and there it is again.
    pub(super) off: Option<Toy>,
    pub(super) offered: bool,
    /// It plays right now.
    pub(super) on: bool,
    /// In the middle of the game it does something else for a moment, and seconds until it may do so again.
    lounge: bool,
    rest: f32,
    /// How often it struck and got nothing.
    vain: u32,
    /// How many frights it is ahead with this cucumber.
    pub(super) knew: u32,
    /// Seconds until it shies away from your hand again.
    flinch: f32,
    /// Where it is, from the left end of the screen to the right, and for how long you have not been there.
    pub(super) at: f32,
    idle: f32,
    /// What it has asked you for, and seconds it goes on hoping.
    asked: Option<(Wish, f32)>,
    toy: Option<Toy>,
    /// How often it asked for a game in vain, and seconds until it does so again: longer every time.
    begged: u32,
    patience: f32,
    /// It has come to you. Seconds until it does something about it.
    sought: Option<f32>,
    /// The last hour at which it has waited for its meal.
    pub(super) hoped: Option<usize>,
}

impl Cat {
    /// How much it cares for this toy right now: 1 is all it has, and from `BORED` down it does not get up for it.
    pub fn eager(&self, t: Toy) -> f32 {
        let m = &self.mind;
        let over = |v: f32, from: f32| ((v - from) / (1.0 - from)).max(0.0);
        // Who is hungry has no head for games. A fish is another matter.
        let empty = over(self.needs.hunger(), 0.6) * if t == Toy::Fish { -0.5 } else { 0.3 };
        m.whims.draws(t, m.nature) + 0.12 * self.temper.glad - 0.6 * over(m.sleepy, 0.65) - empty
    }
    pub(super) fn brisk(&self, t: Toy) -> bool {
        self.eager(t) >= KEEN
    }
    /// It does not even look up.
    pub(super) fn snubs(&self, t: Toy) -> bool {
        t != Toy::Cucumber && self.eager(t) < if self.game.off == Some(t) { AGAIN } else { BORED }
    }
    /// How many seconds it will care for it if nobody moves it.
    pub(super) fn fun(&self, t: Toy) -> f32 {
        let e = if t == Toy::Cucumber { 1.0 } else { self.eager(t) };
        // Something it has longed for lasts a little longer.
        40.0 * if e > 1.15 { 1.2 } else { (0.3 + 0.9 * e).clamp(0.35, 1.0) }
    }

    /// Time goes by for what it is tired of.
    pub(super) fn tires(&mut self, dt: f32, w: &World, s: &Sense) {
        let at = |x: f32| ((x - w.left) / (w.right - w.left).max(1.0)).clamp(0.0, 1.0);
        (self.game.at, self.game.idle) = (at(self.x), s.idle);
        if let Some(d) = self.dishes[0] {
            self.mind.whims.bowl = Some(at(d.x));
        }
        let n = self.mind.nature;
        let toy = self.ball.filter(|b| std::mem::take(&mut self.game.on) && b.kind != Toy::Cucumber);
        self.mind.whims.live(dt, toy.map(|b| b.kind), n);
        if let Some(b) = toy.filter(|b| b.kind != Toy::Fish) {
            let much = if self.game.lounge { 0.4 } else { 1.0 };
            self.mind.whims.play(b.kind, dt, much, b.held || b.kind.led(), n);
        }
        self.game.rest -= dt;
        self.game.flinch -= dt;
        self.game.patience -= dt;
        if let Some((_, left)) = &mut self.game.asked {
            *left -= dt;
            if *left <= 0.0 {
                self.game.asked = None;
                self.mind.whims.asked(false);
            }
        }
        if let Some(left) = &mut self.game.sought {
            *left -= dt;
            if *left <= 0.0 {
                self.game.sought = None;
                if s.idle < 60.0 {
                    // Then it will have to be seen some other way.
                    self.mischief = self.mischief.min(8.0);
                }
            }
        }
    }
    /// You have noticed it.
    pub(super) fn noticed(&mut self) {
        (self.game.sought, self.game.begged, self.game.patience) = (None, 0, 0.0);
        self.urge.take_if(|u| *u == Urge::Seek);
    }
    /// There it is, what it has asked for.
    pub(super) fn granted(&mut self, w: Wish) {
        if self.game.asked.take_if(|a| a.0 == w).is_some() {
            self.mind.whims.asked(true);
        }
        if self.care.asking.is_some_and(|a| a.0 == w) {
            self.care.asking = None;
        }
        self.urge.take_if(|u| *u == Urge::Beg(w));
    }
    pub(super) fn hopes(&mut self, w: Wish) {
        self.game.asked = Some((w, HOPES));
    }
    /// What it wants to play with, while it asks for that.
    pub(super) fn craves(&self) -> Option<Toy> {
        self.game.toy
    }

    // The toy that is out.

    /// Does it care for this one? If not, it goes about its own business.
    pub(super) fn cares(&mut self, b: Ball) -> bool {
        if !self.snubs(b.kind) {
            self.game.off = self.game.off.filter(|t| *t != b.kind);
            return true;
        }
        let again = self.game.off == Some(b.kind);
        let offered = std::mem::take(&mut self.game.offered);
        (self.game.off, self.game.lounge) = (Some(b.kind), false);
        if !self.awake() || again && !offered {
            return false;
        }
        self.grip = 0.0;
        self.puts_off();
        self.scene(if again || offered { skits::UNMOVED } else { skits::TIRED_OF }, 1.0);
        let other = self.mind.whims.best(self.mind.nature, Some(b.kind));
        if self.brisk(other) && self.game.idle < 60.0 && self.game.asked.is_none() && !self.temper.spent() && self.dice.roll() < 0.6 {
            // Not this one. That one!
            self.plan.extend([Step::You, Step::Do(Act::Meow, 1.6), Step::Do(Act::Plead, 3.6), Step::Do(Act::Sit, 3.0)]);
            self.wishes(other, 20.0);
        }
        false
    }
    fn wishes(&mut self, t: Toy, long: f32) {
        self.game.toy = Some(t);
        (self.care.asking, self.care.you) = (Some((Wish::Play, long)), long);
        self.care.asks = self.care.asks.max(ASKS * self.mind.whims.waits());
        self.hopes(Wish::Play);
    }
    /// It has nothing to do, and you have not played with it for a long time. True if it asks you for that.
    /// `now`: there is nothing it wants more. Otherwise it waits twice as long.
    pub(super) fn begs_to_play(&mut self, now: bool) -> bool {
        let t = self.mind.whims.best(self.mind.nature, None);
        if self.mind.whims.since < MISSES_GAMES * if now { 1.0 } else { 2.0 } || self.care.asks > 0.0 || self.game.patience > 0.0 || self.ball.is_some() || self.game.idle > 60.0 || !self.brisk(t) {
            return false;
        }
        self.scene(skits::BEGS, 1.0);
        self.wishes(t, 11.0);
        self.game.begged += 1;
        self.game.patience = ASKS * (1 << self.game.begged.min(4)) as f32;
        true
    }
    /// In the middle of the game it lies down and watches, the more often the less it cares. True while it does.
    pub(super) fn lounges(&mut self, t: Toy) -> bool {
        if self.game.lounge && (self.left > 0.0 || !self.plan.is_empty()) {
            return true;
        }
        self.game.lounge = false;
        let e = self.eager(t);
        if t == Toy::Fish || e >= KEEN || self.game.rest > 0.0 || self.grip > 0.0 {
            return false;
        }
        self.game.rest = self.dice.between(2.5, 5.0);
        if self.dice.roll() < 0.35 + 0.5 * (KEEN - e) / (KEEN - BORED) {
            self.scene(skits::LAZES, 1.0);
            self.game.lounge = true;
            self.game.rest += 5.0;
        }
        self.game.lounge
    }
    /// It has struck at a light, and there was nothing. True if that was once too often.
    pub(super) fn futile(&mut self) -> bool {
        self.game.vain += 1;
        if self.game.vain < FUTILE {
            return false;
        }
        self.game.vain = 0;
        self.temper.anger(0.07);
        self.mind.whims.warm(Toy::Laser, -0.06);
        self.scene(skits::LOST, 1.0);
        self.game.lounge = true;
        true
    }
    /// It has really got it between its paws. After a long hunt for a light that is twice as good.
    pub(super) fn caught(&mut self, t: Toy) {
        self.mind.whims.warm(t, 0.03);
        if std::mem::take(&mut self.game.vain) > 5 {
            self.temper.cheer(0.3);
        }
        self.scene(skits::CAUGHT, 1.0);
        self.grip = 6.0;
    }

    // Everything else it gets tired of, or used to.

    /// How much of a portion it would eat of this. The same thing every day it leaves, unless it is really hungry.
    pub fn appetite(&self, f: Food) -> f32 {
        self.needs.fancies(f, self.mind.whims.dull(f))
    }
    /// At this hour there is always something to eat. It goes where the bowl always is, and looks at you.
    pub(super) fn awaits(&mut self, g: &[Ground], w: &World, h: &Habits) -> bool {
        let hour = self.mind.hour;
        let Some(at) = self.mind.whims.bowl.filter(|_| self.mind.whims.due(hour) > 0.3 && self.game.hoped != Some(hour) && self.needs.hunger() > 0.3) else { return false };
        self.game.hoped = Some(hour);
        let x = w.left + at * (w.right - w.left);
        self.stops = 0;
        self.urge = Some(Urge::Await);
        self.go(g[under(g, x)].seat(x, 30.0 * h.s), false, Act::Sit, 2.0);
        self.plan.extend([Step::Do(Act::Sniff, 1.6), Step::You, Step::Do(Act::LookUp, 3.0), Step::Do(Act::Sit, 6.0), Step::Do(Act::Tap, 2.4), Step::Do(Act::Loaf, 12.0)]);
        true
    }
    /// Hungry or thirsty, it goes to where the bowl always is, and nobody has filled it.
    pub(super) fn prowls(&mut self, g: &[Ground], w: &World, h: &Habits) {
        self.scene(skits::PROWLS, 1.0);
        let Some(at) = self.mind.whims.bowl.filter(|_| w.room().is_none()) else { return };
        let x = w.left + at * (w.right - w.left);
        let to = &g[under(g, x)];
        if w.floor - to.y < REACH * w.k && (x - self.x).abs() > 50.0 * h.s {
            self.trip = Some(Trip { x: to.seat(x, 40.0 * h.s), gait: Gait::Trot, then: Act::Stand, time: 0.05 });
            (self.aloft, self.aim) = (false, None);
        }
    }
    /// Somewhere along the bar, sooner where it was well off.
    pub(super) fn haunt(&mut self, w: &World) -> f32 {
        let far = w.right - w.left;
        let odds = [(); 3].map(|_| {
            let at = self.dice.between(0.1, 0.9);
            (at, (2.2 * self.mind.whims.homely(at)).exp())
        });
        w.left + self.dice.pick(&odds) * far
    }
    /// You were rough. It does not forget that at once, and neither does it forget where that was.
    pub(super) fn hurt(&mut self, much: f32) {
        self.mind.whims.hurt(much);
        self.mind.whims.felt(self.game.at, -much * 0.5);
    }
    /// A hand comes quickly, and the last one was rough: away from it. A slow one it lets come near.
    pub(super) fn flinches(&mut self, speed: f32, dx: f32, dy: f32, h: &Habits) -> bool {
        let near = dx.abs() < 130.0 * h.s && dy.abs() < 110.0 * h.s;
        let calm = matches!(self.act, Act::Sit | Act::Stand | Act::Loaf | Act::Sphinx | Act::Tilt | Act::Listen | Act::LookUp);
        if !near || !calm || speed < 500.0 || self.game.flinch > 0.0 || self.mind.whims.sore < 0.3 {
            return false;
        }
        self.game.flinch = self.dice.between(10.0, 20.0);
        self.puts_off();
        self.scene(skits::FLINCHES, 1.0);
        true
    }
    /// It has come to you, and now it is your turn.
    pub(super) fn sought(&mut self) {
        self.game.sought = Some(NOTICE);
    }
    /// Now and then there is suddenly too much cat in the cat.
    pub(super) fn zooms(&mut self) -> bool {
        self.mind.restless > 0.75 && self.dice.roll() < 0.17
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::care::Fill;
    use crate::world::sample;

    const H: Habits = Habits { s: 0.5, home_right: true, mood: Mood::Normal, hunts: false, kind: 1, guests: false, hides: false };
    const HERE: Sense = Sense { pointer: (-900.0, -900.0), idle: 1.0, night: false };

    fn cat(seed: u64) -> (Cat, World) {
        let w = sample();
        // The first throws of small seeds are all alike.
        let mut c = Cat::new(&w, &H, seed * 0x9e37_79b9_7f4a);
        c.care.asks = 1e9;
        (c, w)
    }
    fn run(c: &mut Cat, w: &World, s: &Sense, secs: f32, mut see: impl FnMut(&Cat)) {
        for _ in 0..(secs * 60.0) as u32 {
            c.step(1.0 / 60.0, w, &H, s);
            see(c);
        }
    }
    /// Throws it, and counts the blows until it is put away. It never gets hungry or tired here.
    fn game(c: &mut Cat, w: &World, t: Toy) -> u32 {
        c.toss(t, w, &H);
        let (mut hits, mut was) = (0, false);
        let mut left = 62.0 * 60.0;
        while c.ball.is_some() && left > 0.0 {
            (c.needs, c.mind.sleepy, c.temper.worn) = (Needs::default(), 0.3, 0.0);
            c.step(1.0 / 60.0, w, &H, &HERE);
            let now = c.act == Act::Swipe || c.grip > 0.0;
            hits += (now && !was) as u32;
            was = now;
            left -= 1.0;
        }
        hits
    }

    #[test]
    fn the_same_toy_again_and_again_is_a_bore() {
        for seed in 1..6 {
            let (mut c, w) = cat(seed);
            let hits: Vec<u32> = (0..8).map(|_| game(&mut c, &w, Toy::Yarn)).collect();
            assert!(hits[0] >= 5 && hits[4..].iter().sum::<u32>() < hits[0], "{seed}: {hits:?}");
            // Another one is something else.
            assert!(c.eager(Toy::Mouse) > c.eager(Toy::Yarn) + 0.3);
            assert!(game(&mut c, &w, Toy::Mouse) >= 2, "{seed}");
            // After a good while it is fun again.
            (0..60).for_each(|_| c.mind.whims.live(60.0, None, c.mind.nature));
            assert!(game(&mut c, &w, Toy::Yarn) >= 5, "{seed}");
        }
    }
    #[test]
    fn with_other_toys_in_between_it_plays_for_longer() {
        let played = |toys: &[Toy]| -> u32 {
            (1..5)
                .map(|seed| {
                    let (mut c, w) = cat(seed);
                    (0..9).map(|i| game(&mut c, &w, toys[i % toys.len()])).filter(|h| *h > 0).count() as u32
                })
                .sum()
        };
        let (one, two) = (played(&[Toy::Yarn]), played(&[Toy::Yarn, Toy::Mouse]));
        assert!(two as f32 > one as f32 * 1.3, "{one} {two}");
    }
    /// It says so in its way: a picture of the toy that it would like instead.
    #[test]
    fn tired_of_one_it_asks_for_another() {
        let mut asked = 0;
        for seed in 1..9 {
            let (mut c, w) = cat(seed);
            (0..150).for_each(|_| c.mind.whims.play(Toy::Yarn, 1.0, 1.0, false, c.mind.nature));
            c.toss(Toy::Yarn, &w, &H);
            let mut signs = vec![];
            run(&mut c, &w, &HERE, 60.0, |c| signs.extend(c.says.map(|s| s.0).filter(|s| (words::TOYS..words::COIN).contains(s))));
            signs.dedup();
            assert!(!signs.contains(&(words::TOYS + Toy::Yarn as usize)) && signs.iter().all(|s| *s < words::WORDS.len()));
            asked += !signs.is_empty() as u32;
        }
        assert!(asked >= 3, "{asked}");
    }
    #[test]
    fn it_sleeps_on_when_it_is_only_that_again() {
        let (mut c, w) = cat(3);
        (0..400).for_each(|_| c.mind.whims.play(Toy::Yarn, 1.0, 1.0, false, c.mind.nature));
        c.act(Act::Sleep, 60.0);
        c.toss(Toy::Yarn, &w, &H);
        run(&mut c, &w, &HERE, 5.0, |c| assert!(!c.awake()));
        c.toss(Toy::Mouse, &w, &H);
        run(&mut c, &w, &HERE, 5.0, |_| {});
        assert!(c.awake());
    }
    #[test]
    fn it_knows_a_cucumber_in_the_end() {
        let frights = |c: &mut Cat, w: &World| {
            let (mut n, mut was) = (0, false);
            c.surprise(w, &H);
            run(c, w, &HERE, 62.0, |c| {
                let now = c.act == Act::Startle;
                n += (now && !was) as u32;
                was = now;
            });
            n
        };
        let (mut first, mut last) = (0, 0);
        for seed in 1..21 {
            let (mut c, w) = cat(seed);
            first += frights(&mut c, &w);
            (0..2).for_each(|_| _ = frights(&mut c, &w));
            last += frights(&mut c, &w);
        }
        // Now and then there is one that jumps once more.
        assert!(first >= 20 && last * 5 < first, "{first} {last}");
    }
    #[test]
    fn the_same_dish_every_time_is_left_unless_it_is_hungry() {
        let (mut c, w) = cat(4);
        (0..5).for_each(|_| c.mind.whims.ate(Food::Tuna, 1.0));
        c.needs.full = 0.8;
        assert!(c.appetite(Food::Tuna) < 0.12 && c.appetite(Food::Mix) > 0.5);
        c.needs.full = 0.1;
        assert!(c.appetite(Food::Tuna) > 0.8);
        c.serve(Fill::Food(Food::Tuna), (w.left + w.right) / 2.0);
        run(&mut c, &w, &HERE, 40.0, |_| {});
        assert!(c.needs.full > 0.4, "{}", c.needs.full);
    }
    #[test]
    fn at_the_usual_hour_it_waits_where_the_bowl_was() {
        let (mut c, w) = cat(2);
        c.mind.hour = 18;
        (0..5).for_each(|_| c.mind.whims.fed(18));
        c.mind.whims.bowl = Some(0.25);
        c.needs.full = 0.6;
        let x = w.left + 0.25 * (w.right - w.left);
        let mut there = false;
        run(&mut c, &w, &HERE, 90.0, |c| there |= (c.x - x).abs() < 80.0 && c.act == Act::LookUp);
        assert!(there);
    }
    /// After rough hands it keeps away from a quick one, but a slow one may come. And that passes.
    #[test]
    fn a_rough_hand_is_remembered() {
        let quick = |c: &mut Cat, by: f32| {
            let mut fled = false;
            for i in 0..240 {
                if c.trip.is_none() && c.plan.is_empty() {
                    c.act(Act::Sit, 5.0);
                }
                let s = Sense { pointer: (c.x + 100.0 - i as f32 * by, c.y - 20.0), ..HERE };
                c.step(1.0 / 60.0, &sample(), &H, &s);
                fled |= c.game.flinch > 0.0;
            }
            fled
        };
        let (mut c, _) = cat(6);
        assert!(!quick(&mut c, 20.0));
        c.hurt(0.6);
        assert!(!quick(&mut c, 0.3));
        assert!(quick(&mut c, 20.0));
        (0..60).for_each(|_| c.mind.whims.live(60.0, None, c.mind.nature));
        c.game.flinch = 0.0;
        assert!(!quick(&mut c, 20.0));
    }
    /// A few hours with somebody who is there most of the time, to look at: `cargo test hours_with -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn hours_with_different_cats() {
        for (name, nature) in [
            ("plain", crate::mind::Nature::default()),
            ("lazy", crate::mind::Nature { lazy: 0.8, playful: -0.5, fond: 0.1, nosy: -0.3 }),
            ("wild", crate::mind::Nature { lazy: -0.6, playful: 0.8, fond: 0.4, nosy: 0.6 }),
        ] {
            let w = sample();
            let h = Habits { guests: true, hunts: true, ..H };
            let mut c = Cat::new(&w, &h, 0x51f1_5e11);
            c.mind.nature = nature;
            let mut dice = Dice::new(0x77aa_1234_9911);
            let mut log = String::new();
            let mut spent = std::collections::BTreeMap::<String, f32>::new();
            let (mut asked, mut was, mut meals) = (vec![], None, 0);
            let mut game: Option<(Toy, f32, f32)> = None;
            for hour in 16..22 {
                c.mind.hour = hour;
                for i in 0..3600 * 20 {
                    let t = i as f32 / 20.0;
                    if hour < 20 && i % (420 * 20) == 200 {
                        // Mostly the same toy, now and then another one.
                        let toy = if dice.roll() < 0.7 { Toy::Yarn } else { Toy::Mouse };
                        c.toss(toy, &w, &h);
                        game = Some((toy, c.eager(toy), 0.0));
                    }
                    if c.needs.hunger() > 0.5 && c.dishes[0].is_none() {
                        c.serve(Fill::Food(Food::Kibble), 900.0);
                        meals += 1;
                    }
                    if c.needs.thirst() > 0.5 && c.dishes[1].is_none() {
                        c.serve(Fill::Water, 1000.0);
                    }
                    let away = (2400.0..3000.0).contains(&t);
                    let s = Sense { pointer: (400.0 + (t * 0.05).sin() * 300.0, 300.0), idle: if away { t - 2400.0 } else { 2.0 }, night: false };
                    c.step(1.0 / 20.0, &w, &h, &s);
                    if let Some(g) = game.as_mut() {
                        g.2 += if c.game.on { 0.05 } else { 0.0 };
                        if c.ball.is_none() {
                            log += &format!(" {}{:.0}%:{:.0}s", if g.0 == Toy::Yarn { "Y" } else { "M" }, g.1 * 100.0, g.2);
                            game = None;
                        }
                    }
                    *spent.entry(format!("{:?}", c.act)).or_default() += 0.05;
                    if c.care.asking.map(|a| a.0) != was {
                        was = c.care.asking.map(|a| a.0);
                        asked.extend(was.map(|w| format!("{hour}:{:02.0} {w:?}", t / 60.0)));
                    }
                }
                log += " |";
            }
            let mut spent: Vec<_> = spent.into_iter().collect();
            spent.sort_by(|a, b| b.1.total_cmp(&a.1));
            let top: Vec<String> = spent.iter().take(16).map(|(a, s)| format!("{a} {:.0}%", s / 216.0)).collect();
            println!("== {name}\ngames:{log}\nasked: {asked:?}\nmeals {meals} shape {:.2} bond {:.1}\n{}\n{}\n", c.needs.shape, c.mind.bond.points(), top.join(", "), c.mind.tell());
        }
    }
}
