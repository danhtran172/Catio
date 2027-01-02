//! What goes on inside the cat. How full and how thirsty it is one can look up, and the rest nobody is told: how full it is, how thirsty, how badly it has to go, how its fur is, and how fat.
//! Time only goes by here while the cat is there.
use crate::clock::*;
use crate::pantry::Food;

/// As thin as a cat gets that has enough to eat, whatever it does. From `TRIM` more than that on running does all it can.
const SLIM: f32 = 1.7;
const TRIM: f32 = 0.8;

/// What it was born with that makes a difference here. 1 is an ordinary cat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    /// How much it burns.
    pub burns: f32,
    /// How quickly its fur gets shaggy.
    pub hair: f32,
    /// How quickly it gets hungry, and thirsty.
    pub pace: Pace,
    /// You have chosen what it looks like, so it keeps the weight it has: see `figure`.
    pub set: bool,
}
impl Default for Build {
    fn default() -> Build {
        Build { burns: 1.0, hair: 1.0, pace: (1.0, 1.0), set: false }
    }
}
/// How quickly it gets hungry, and how quickly thirsty. An ordinary grown cat is 1.
pub type Pace = (f32, f32);
/// What its breed makes of it: large, lively and bare ones are hungry sooner, calm ones later.
pub fn born(breed: &str) -> Pace {
    match breed {
        "sphynx" => (1.3, 1.3),
        "mainecoon" => (1.2, 1.1),
        "bengal" => (1.2, 1.15),
        "abyssinian" | "devon" => (1.15, 1.05),
        "siamese" => (1.1, 1.0),
        "van" => (1.05, 1.2),
        "bobtail" => (1.05, 1.0),
        "ragdoll" => (0.9, 1.0),
        "fold" => (0.9, 0.95),
        "munchkin" => (0.9, 0.9),
        "persian" => (0.85, 1.1),
        "british" => (0.85, 0.95),
        _ => (1.0, 1.0),
    }
}
/// And its age, in months: kittens are always hungry, old cats eat less and drink more.
pub fn aged(months: f64) -> Pace {
    const AT: [(f32, Pace); 5] = [(2.0, (1.25, 1.2)), (12.0, (1.05, 1.05)), (36.0, (1.0, 1.0)), (84.0, (0.9, 1.1)), (120.0, (0.8, 1.3))];
    let m = (months as f32).clamp(AT[0].0, AT[4].0);
    let i = AT.iter().rposition(|a| a.0 <= m).unwrap_or(0).min(3);
    let ((a, p), (b, q)) = (AT[i], AT[i + 1]);
    let u = (m - a) / (b - a);
    (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u)
}
/// What it is doing, as far as the body cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toil {
    Sleep,
    Rest,
    Walk,
    Run,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// How full it is: 0 is an empty stomach, 1 is enough, and a little more goes in.
    pub full: f32,
    /// How rich that is.
    rich: f32,
    pub wet: f32,
    /// How agile it is, from 0 to 1. Good food does that, and it finds coins the faster.
    pub agile: f32,
    /// 1 is neat, 0 is a mop.
    pub fur: f32,
    /// How fat it is, from 0, skin and bones, over 2, just right, to 4.
    pub shape: f32,
    /// How fit the life of the last hours has made it, from 0 to 1. It goes by how agile it was and how much it moved, and slowly. Nobody is told.
    pub fit: f32,
    /// What it has eaten and not digested yet, and what has to come out again, in stomachs.
    eaten: f32,
    bowel: f32,
}
impl Default for Body {
    /// Fed, watered and combed.
    fn default() -> Body {
        Body { full: 0.9, rich: 1.0, wet: 0.9, agile: 0.0, fur: 1.0, shape: 2.0, fit: USUAL, eaten: 0.0, bowel: 0.0 }
    }
}
impl Body {
    /// A cat that has just come to you: soon hungry, so that you get to know that side of it, too.
    pub fn new_here() -> Body {
        Body { full: 0.5, wet: 0.6, ..Body::default() }
    }
    /// One that lacks nothing, and is as fat as this.
    pub fn at_ease(shape: f32) -> Body {
        Body { shape, ..Body::default() }
    }
    pub fn live(&mut self, dt: f32, toil: Toil, b: Build) {
        let (slow, had) = (if toil == Toil::Sleep { 0.5 } else { 1.0 }, self.shape);
        // What one stomach holds is that much of a shape.
        let worth = 1.0 / PORTION / SHAPE;
        // More than enough is digested in no time, and stays with it.
        let over = (self.full - 1.0).max(0.0) * (1.0 - 0.5f32.powf(dt / SETTLES));
        self.full -= over;
        self.shape += over * worth * self.rich;
        // It lives on the rest. Rich food is more than it needs, and one that has been sluggish for long needs less. A fat one needs more.
        let used = (dt * slow * b.pace.0 / EMPTIES).min(self.full);
        self.full -= used;
        let lean = ((self.shape - SLIM) / TRIM).clamp(0.0, 1.0);
        let spare = (self.rich - b.burns) * 0.6 + SLUGGISH * (USUAL - self.fit) - CARRIED * (self.shape - 2.0).max(0.0);
        self.shape += used * EMPTIES / LIVES * worth * spare.clamp(-1.0, 1.0) * if spare < 0.0 { lean } else { 1.0 };
        // An empty stomach saves what it can.
        let moves = match toil {
            Toil::Run => RUNS,
            Toil::Walk => WALKS,
            _ => 0.0,
        };
        let aim = if self.full <= 0.0 { 0.0 } else { SUPPLE * self.agile + moves };
        self.fit += (aim - self.fit) * (1.0 - 0.5f32.powf(dt / FORGETS));
        let off = match toil {
            Toil::Run => dt / RUNS_OFF,
            Toil::Walk => dt / WALKS_OFF,
            _ => 0.0,
        } * b.burns;
        // Games make it slim, not skinny. Only an empty stomach does that.
        self.shape -= off * lean;
        // Moving makes hungry and thirsty.
        self.full -= off * 0.25;
        self.wet -= off * 0.35 + dt * slow * b.pace.1 / DRIES;
        self.agile *= 0.5f32.powf(dt * slow / STIFFENS);
        if self.full <= 0.0 {
            self.shape -= dt * slow / STARVES;
        }
        if b.set {
            self.shape = had;
        }
        self.fur -= dt * b.hair / SHAGS;
        let on = (dt / PASSES).min(self.eaten);
        self.eaten -= on;
        self.bowel += on;
        self.bound();
    }
    fn bound(&mut self) {
        self.full = self.full.clamp(0.0, 2.0);
        self.wet = self.wet.clamp(0.0, 1.0);
        self.agile = self.agile.clamp(0.0, 1.0);
        self.fur = self.fur.clamp(0.0, 1.0);
        self.shape = self.shape.clamp(0.0, 4.0);
        self.fit = self.fit.clamp(0.0, 1.0);
        self.rich = self.rich.clamp(1.0, 1.5);
        self.eaten = self.eaten.clamp(0.0, 2.0);
        self.bowel = self.bowel.clamp(0.0, 1.0);
    }

    // What it feels of that, from 0 to 1.

    pub fn hunger(&self) -> f32 {
        (1.0 - self.full).clamp(0.0, 1.0)
    }
    pub fn thirst(&self) -> f32 {
        1.0 - self.wet
    }
    /// It has to go.
    pub fn heavy(&self) -> bool {
        self.bowel >= HEAVY
    }
    /// And has gone.
    pub fn relieve(&mut self) {
        self.bowel = 0.0;
    }
    pub fn starving(&self) -> bool {
        self.full <= 0.0
    }
    /// Nothing more goes in.
    #[cfg(test)]
    pub fn stuffed(&self, f: Food) -> bool {
        self.wants(f) < 0.12
    }
    /// How much of a portion it eats of this: all of it when it is hungry, a few bites when it is not, and nothing when it is full.
    /// For something good there is always a little more room.
    pub fn wants(&self, f: Food) -> f32 {
        let brim = 1.12 + 0.4 * f.tasty();
        ((brim - self.full) * 100.0 / f.fills() as f32).clamp(0.0, 1.0)
    }
    /// The same, when it has had this one too often: 1 is every day. That matters to it as long as it can afford to be choosy.
    pub fn fancies(&self, f: Food, dull: f32) -> f32 {
        self.wants(f) - 1.2 * dull * (1.0 - self.hunger() / 0.8).clamp(0.0, 1.0)
    }
    pub fn eat(&mut self, f: Food, part: f32) {
        let more = f.fills() as f32 / 100.0 * part.max(0.0);
        self.rich = (self.rich * self.full + f.rich() * more) / (self.full + more).max(0.01);
        self.full += more;
        self.eaten += more;
        self.wet += f.wets() as f32 / 100.0 * part;
        self.agile += f.agile() as f32 / 100.0 * part.max(0.0);
        self.bound();
    }
    /// How much faster it finds coins for that.
    pub fn quick(&self) -> f32 {
        1.0 + (FASTER - 1.0) * self.agile
    }
    /// Such a part of a whole bowl.
    pub fn drink(&mut self, part: f32) {
        self.wet += WATER as f32 / 100.0 * part;
        self.bound();
    }
    pub fn comb(&mut self, much: f32) {
        self.fur += much;
        self.bound();
    }
    /// It looks shaggy.
    pub fn shaggy(&self) -> bool {
        self.fur < 0.3
    }

    /// What one sees: the fat, and the belly after a large meal.
    pub fn looks(&self) -> f32 {
        (self.shape + (self.full - 1.0).max(0.0) * 0.5).clamp(0.0, 4.0)
    }
    /// How much faster or slower it is for it.
    pub fn nimble(&self) -> f32 {
        1.0 - 0.17 * (self.shape - 2.0).max(0.0) - 0.06 * (2.0 - self.shape).max(0.0)
    }

    pub fn write(&self) -> String {
        format!("full = {:.4}\nrich = {:.3}\nwet = {:.4}\nagile = {:.4}\nfur = {:.4}\nshape = {:.4}\nfit = {:.4}\neaten = {:.3}\nbowel = {:.3}\n", self.full, self.rich, self.wet, self.agile, self.fur, self.shape, self.fit, self.eaten, self.bowel)
    }
    /// A line of a file, if it is about this.
    pub fn read(&mut self, k: &str, v: &str) {
        let Some(v) = v.parse::<f32>().ok().filter(|v| v.is_finite()) else { return };
        match k {
            "full" => self.full = v,
            "rich" => self.rich = v,
            "wet" => self.wet = v,
            "agile" => self.agile = v,
            "fur" => self.fur = v,
            "shape" => self.shape = v,
            "fit" => self.fit = v,
            "eaten" => self.eaten = v,
            "bowel" => self.bowel = v,
            _ => {}
        }
        self.bound();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(b: &mut Body, secs: f32, toil: Toil) {
        (0..(secs / 5.0) as usize).for_each(|_| b.live(5.0, toil, Build::default()));
    }
    #[test]
    fn it_gets_hungry_and_thirsty_and_slower_so_asleep() {
        let (mut a, mut z) = (Body::default(), Body::default());
        pass(&mut a, 1.3 * HOUR, Toil::Rest);
        pass(&mut z, 1.3 * HOUR, Toil::Sleep);
        assert!(a.hunger() > HUNGRY && z.hunger() < 0.55 && a.thirst() > 0.8 && z.thirst() < 0.55, "{a:?} {z:?}");
        pass(&mut a, 2.0 * HOUR, Toil::Rest);
        assert!(a.starving());
    }
    #[test]
    fn how_soon_it_is_hungry_is_a_matter_of_breed_and_age() {
        // Every breed that is named there is one, and none is far off.
        let named = ["sphynx", "mainecoon", "bengal", "abyssinian", "devon", "siamese", "van", "bobtail", "ragdoll", "fold", "munchkin", "persian", "british"];
        assert!(named.iter().all(|n| born(n) != (1.0, 1.0) && crate::breed::BREEDS.iter().any(|b| b.id == *n)));
        assert!(crate::breed::BREEDS.iter().map(|b| born(b.id)).all(|p| (0.8..=1.3).contains(&p.0) && (0.8..=1.3).contains(&p.1)));
        // Kittens eat most, old cats least, and those drink more than one in its best years.
        let at = [0.0, 2.0, 7.0, 12.0, 24.0, 36.0].map(aged);
        assert!(at.windows(2).all(|p| p[1].0 <= p[0].0 && p[1].1 <= p[0].1) && at[0] == (1.25, 1.2) && at[5] == (1.0, 1.0));
        assert!(aged(110.0).0 < aged(60.0).0 && aged(110.0).1 > aged(60.0).1 && aged(120.0) == aged(900.0));
        let after = |pace: Pace| {
            let mut b = Body::default();
            (0..720).for_each(|_| b.live(5.0, Toil::Rest, Build { pace, ..Build::default() }));
            b
        };
        let (calm, bare) = (after(born("british")), after(born("sphynx")));
        assert!(bare.full < calm.full - 0.1 && bare.wet < calm.wet - 0.05, "{bare:?} {calm:?}");
    }
    /// The numbers on the pictures are what it gets, whoever it is.
    #[test]
    fn what_it_says_on_the_food_is_in_it() {
        for f in Food::ALL.into_iter().chain(Food::SOFT) {
            let mut b = Body { full: 0.2, wet: 0.5, ..Body::default() };
            (0..10).for_each(|_| b.eat(f, 0.1));
            assert!((b.full - 0.2 - f.fills() as f32 / 100.0).abs() < 1e-4 && (b.wet - 0.5 - f.wets() as f32 / 100.0).abs() < 1e-4, "{f:?} {b:?}");
        }
        let mut b = Body { wet: 0.1, ..Body::default() };
        (0..10).for_each(|_| b.drink(0.1));
        assert!((b.wet - 0.1 - WATER as f32 / 100.0).abs() < 1e-4);
    }
    /// To be agile is worth something, and without it nothing is lost.
    #[test]
    fn good_food_makes_agile() {
        assert!(Food::ALL.windows(2).all(|f| f[1].agile() > f[0].agile()));
        let mut b = Body::default();
        assert_eq!((b.agile, b.quick()), (0.0, 1.0));
        b.eat(Food::Salmon, 0.5);
        assert!((b.agile - 0.11).abs() < 1e-4 && (b.quick() - 1.055).abs() < 1e-4);
        (0..9).for_each(|_| b.eat(Food::Salmon, 1.0));
        assert_eq!((b.agile, b.quick()), (1.0, FASTER));
        let mut z = b.clone();
        pass(&mut b, STIFFENS, Toil::Rest);
        pass(&mut z, STIFFENS, Toil::Sleep);
        assert!((b.agile - 0.5).abs() < 0.01 && (z.agile - 0.5f32.sqrt()).abs() < 0.01, "{b:?} {z:?}");
        pass(&mut b, 9.0 * STIFFENS, Toil::Rest);
        assert!(b.agile < 0.001 && b.quick() < 1.001);
    }
    /// Every food has its own height, and only the best comes near the top: otherwise nobody would need to cook that.
    #[test]
    fn the_better_the_food_the_more_agile_it_stays() {
        let on = Food::ALL.map(|f| {
            let (mut b, mut sum) = (Body::default(), 0.0);
            for _ in 0..24 * 60 {
                pass(&mut b, MINUTE, Toil::Rest);
                if b.hunger() > HUNGRY {
                    b.eat(f, b.wants(f));
                }
                sum += b.agile / 1440.0;
            }
            sum
        });
        assert!(on.windows(2).all(|a| a[1] > a[0] + 0.04) && on[0] < 0.1 && (0.55..0.9).contains(&on[5]), "{on:.2?}");
    }
    #[test]
    fn it_eats_what_it_has_room_for() {
        let at = |full: f32| Body { full, ..Body::default() };
        assert_eq!(at(0.2).wants(Food::Kibble), 1.0);
        let some = at(1.02).wants(Food::Kibble);
        assert!((0.2..0.8).contains(&some), "{some}");
        assert!(at(1.2).stuffed(Food::Kibble) && !at(1.2).stuffed(Food::Salmon) && at(1.6).stuffed(Food::Salmon));
    }
    #[test]
    fn two_stomachs_too_much_are_almost_one_shape() {
        let mut b = Body { full: 1.0, ..Body::default() };
        for _ in 0..3 {
            (0..3).for_each(|_| b.eat(Food::Kibble, 1.0));
            pass(&mut b, 45.0 * MINUTE, Toil::Rest);
            // Without what it lived on meanwhile.
            b.full = 1.0;
        }
        assert!((2.7..3.1).contains(&b.shape), "{b:?}");
        // The belly is there at once.
        let mut b = Body { full: 1.0, ..Body::default() };
        (0..3).for_each(|_| b.eat(Food::Kibble, 1.0));
        assert!(b.looks() > 2.2);
    }
    #[test]
    fn running_makes_it_thin_again_and_so_does_hunger() {
        let mut b = Body { shape: 3.0, ..Body::default() };
        pass(&mut b, RUNS_OFF, Toil::Run);
        assert!((1.9..2.2).contains(&b.shape), "{b:?}");
        // One that has enough to eat never gets thin of it.
        b.full = 1.0;
        (0..20).for_each(|_| {
            pass(&mut b, 5.0 * MINUTE, Toil::Run);
            b.full = 1.0;
        });
        assert!((1.6..1.9).contains(&b.shape), "{b:?}");
        let mut b = Body { shape: 3.0, ..Body::default() };
        pass(&mut b, RUNS_OFF, Toil::Run);
        assert!(b.hunger() > 0.3);
        let mut b = Body { full: 0.0, ..Body::default() };
        pass(&mut b, STARVES, Toil::Rest);
        assert!((0.9..1.1).contains(&b.shape), "{b:?}");
    }
    /// So many hours of it, fed whenever it is hungry. Of each it runs so many seconds, walks for almost six minutes, and sleeps a bit more than a third.
    fn lives(b: &mut Body, hours: usize, f: Food, runs: f32, of: Build) {
        for i in 0..hours * 60 {
            for (secs, toil) in [(runs / 60.0, Toil::Run), (5.7, Toil::Walk), (54.3 - runs / 60.0, if i % 60 < 21 { Toil::Sleep } else { Toil::Rest })] {
                b.live(secs, toil, of);
            }
            if b.hunger() > HUNGRY {
                b.eat(f, b.wants(f));
            }
        }
    }
    /// What one runs in an hour by itself, when nobody plays with it: see `life::days`.
    const LAZES: f32 = 198.0;
    fn after(hours: usize, f: Food, runs: f32) -> f32 {
        let mut b = Body::default();
        lives(&mut b, hours, f, runs, Build::default());
        b.shape
    }
    #[test]
    fn fed_when_hungry_it_stays_as_it_is() {
        for f in Food::ALL.into_iter().chain(Food::SOFT) {
            let b = after(12, f, 240.0);
            assert!((1.7..2.4).contains(&b), "{f:?} {b}");
        }
    }
    /// One that is never agile and hardly moves gets fat of the same meals. It takes long, and it does not go on for ever.
    #[test]
    fn a_sluggish_life_makes_it_fat_in_the_long_run() {
        let [soon, day, days, weeks] = [3, 24, 72, 300].map(|h| after(h, Food::Kibble, LAZES));
        assert!(soon < 2.15 && day > soon + 0.2 && days > 2.5 && weeks < 3.5 && (weeks - days).abs() < 0.4, "{soon} {day} {days} {weeks}");
        // Whoever plays with it has a slimmer one, and so has whoever cooks something that makes agile.
        let (plays, fish) = (after(72, Food::Kibble, 264.0), after(72, Food::Tuna, LAZES));
        assert!(plays < days - 0.4 && fish < days - 0.1, "{days} {plays} {fish}");
    }
    /// It is what it was for long that counts, not one good meal. And it can be made good again.
    #[test]
    fn it_gets_fit_again_but_not_at_once() {
        let mut b = Body::default();
        lives(&mut b, 72, Food::Kibble, LAZES, Build::default());
        let (fat, unfit) = (b.shape, b.fit);
        b.agile = 1.0;
        lives(&mut b, 1, Food::Kibble, LAZES, Build::default());
        assert!(b.fit < unfit + 0.1 && (b.shape - fat).abs() < 0.1, "{fat} {unfit} {b:?}");
        lives(&mut b, 24, Food::Tuna, 264.0, Build::default());
        assert!(b.fit > unfit + 0.2 && b.shape < fat - 0.4 && b.shape > 1.6, "{fat} {unfit} {b:?}");
    }
    /// One that starves gets thin at first. But it saves what it can, and then it gets fatter of the same meals.
    #[test]
    fn hunger_does_not_make_it_slim_for_long() {
        let mut b = Body { full: 0.0, ..Body::default() };
        pass(&mut b, STARVES, Toil::Rest);
        assert!(b.shape < 1.2 && b.fit < USUAL - 0.05, "{b:?}");
        let mut saves = Body { shape: 2.0, full: 1.0, agile: 0.0, ..b };
        let mut other = Body { fit: USUAL, ..saves.clone() };
        [&mut saves, &mut other].into_iter().for_each(|b| lives(b, 6, Food::Kibble, 120.0, Build::default()));
        assert!(saves.shape > other.shape + 0.02, "{saves:?} {other:?}");
    }
    /// Everything else goes on as ever.
    #[test]
    fn one_whose_figure_is_chosen_keeps_its_weight() {
        let set = Build { set: true, ..Build::default() };
        let (mut a, mut b) = (Body { shape: 2.6, ..Body::default() }, Body { shape: 2.6, ..Body::default() });
        for _ in 0..3 {
            [(&mut a, set), (&mut b, Build::default())].into_iter().for_each(|(b, of)| {
                (0..4).for_each(|_| b.eat(Food::Kibble, 1.0));
                (0..720).for_each(|i| b.live(5.0, if i % 3 == 0 { Toil::Run } else { Toil::Rest }, of));
            });
        }
        assert!(a.shape == 2.6 && b.shape != 2.6, "{a:?} {b:?}");
        assert_eq!((a.wet, a.agile, a.fur, a.bowel), (b.wet, b.agile, b.fur, b.bowel));
    }
    #[test]
    fn nothing_leaves_its_bounds() {
        let mut b = Body::default();
        for i in 0..3000 {
            b.live(30.0, [Toil::Sleep, Toil::Rest, Toil::Walk, Toil::Run][i / 40 % 4], Build { burns: 0.7, hair: 1.6, pace: (1.95, 1.7), set: false });
            if i % 7 == 0 && i % 900 < 500 {
                b.eat(Food::ALL[i % 6], 1.0);
            }
            b.drink(if i % 11 == 0 { 0.7 } else { 0.0 });
            assert!((0.0..=2.0).contains(&b.full) && (0.0..=1.0).contains(&b.wet) && (0.0..=4.0).contains(&b.shape) && (0.0..=1.0).contains(&b.fit) && (0.4..=1.0).contains(&b.nimble()), "{b:?}");
        }
    }
    #[test]
    fn what_is_written_is_read() {
        let mut a = Body::new_here();
        a.eat(Food::Tuna, 0.5);
        pass(&mut a, 300.0, Toil::Walk);
        let mut b = Body::default();
        a.write().lines().filter_map(|l| l.split_once(" = ")).for_each(|(k, v)| b.read(k, v));
        assert_eq!(a.write(), b.write());
        b.read("full", "NaN");
        b.read("shape", "900");
        // One from before anybody counted how fit it is begins in the middle.
        let mut old = Body::default();
        old.read("shape", "3.1");
        assert!(old.fit == USUAL && old.shape == 3.1 && !old.heavy());
        assert!(b.full == a.write().lines().next().unwrap()[7..].parse().unwrap() && b.shape == 4.0);
    }
}
