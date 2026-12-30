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
}
impl Default for Build {
    fn default() -> Build {
        Build { burns: 1.0, hair: 1.0, pace: (1.0, 1.0) }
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
    const AT: [(f32, Pace); 5] = [(2.0, (1.5, 1.3)), (12.0, (1.1, 1.05)), (36.0, (1.0, 1.0)), (84.0, (0.9, 1.1)), (120.0, (0.8, 1.3))];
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
}
impl Default for Body {
    /// Fed, watered and combed.
    fn default() -> Body {
        Body { full: 0.9, rich: 1.0, wet: 0.9, agile: 0.0, fur: 1.0, shape: 2.0 }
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
        let slow = if toil == Toil::Sleep { 0.5 } else { 1.0 };
        // What one stomach holds is that much of a shape.
        let worth = 1.0 / PORTION / SHAPE;
        // More than enough is digested in no time, and stays with it.
        let over = (self.full - 1.0).max(0.0) * (1.0 - 0.5f32.powf(dt / SETTLES));
        self.full -= over;
        self.shape += over * worth * self.rich;
        // It lives on the rest. Rich food is more than it needs, and a lazy cat needs less.
        let used = (dt * slow * b.pace.0 / EMPTIES).min(self.full);
        self.full -= used;
        self.shape += used * worth * (self.rich - b.burns).clamp(-0.6, 0.6) * 0.6;
        let off = match toil {
            Toil::Run => dt / RUNS_OFF,
            Toil::Walk => dt / WALKS_OFF,
            _ => 0.0,
        } * b.burns;
        // Games make it slim, not skinny. Only an empty stomach does that.
        self.shape -= off * ((self.shape - SLIM) / TRIM).clamp(0.0, 1.0);
        // Moving makes hungry and thirsty.
        self.full -= off * 0.25;
        self.wet -= off * 0.35 + dt * slow * b.pace.1 / DRIES;
        self.agile *= 0.5f32.powf(dt * slow / STIFFENS);
        if self.full <= 0.0 {
            self.shape -= dt * slow / STARVES;
        }
        self.fur -= dt * b.hair / SHAGS;
        self.bound();
    }
    fn bound(&mut self) {
        self.full = self.full.clamp(0.0, 2.0);
        self.wet = self.wet.clamp(0.0, 1.0);
        self.agile = self.agile.clamp(0.0, 1.0);
        self.fur = self.fur.clamp(0.0, 1.0);
        self.shape = self.shape.clamp(0.0, 4.0);
        self.rich = self.rich.clamp(1.0, 1.5);
    }

    // What it feels of that, from 0 to 1.

    pub fn hunger(&self) -> f32 {
        (1.0 - self.full).clamp(0.0, 1.0)
    }
    pub fn thirst(&self) -> f32 {
        1.0 - self.wet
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
        format!("full = {:.4}\nrich = {:.3}\nwet = {:.4}\nagile = {:.4}\nfur = {:.4}\nshape = {:.4}\n", self.full, self.rich, self.wet, self.agile, self.fur, self.shape)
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
        pass(&mut a, 2.0 * HOUR, Toil::Rest);
        pass(&mut z, 2.0 * HOUR, Toil::Sleep);
        assert!(a.hunger() > HUNGRY && z.hunger() < 0.5 && a.thirst() > 0.8 && z.thirst() < 0.55, "{a:?} {z:?}");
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
        assert!(at.windows(2).all(|p| p[1].0 <= p[0].0 && p[1].1 <= p[0].1) && at[0] == (1.5, 1.3) && at[5] == (1.0, 1.0));
        assert!(aged(110.0).0 < aged(60.0).0 && aged(110.0).1 > aged(60.0).1 && aged(120.0) == aged(900.0));
        let after = |pace: Pace| {
            let mut b = Body::default();
            (0..1080).for_each(|_| b.live(5.0, Toil::Rest, Build { pace, ..Build::default() }));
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
        assert!((b.agile - 0.25).abs() < 1e-4 && (b.quick() - 1.125).abs() < 1e-4);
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
        let some = at(0.85).wants(Food::Kibble);
        assert!((0.2..0.8).contains(&some), "{some}");
        assert!(at(1.2).stuffed(Food::Kibble) && !at(1.2).stuffed(Food::Salmon) && at(1.6).stuffed(Food::Salmon));
    }
    #[test]
    fn three_portions_too_many_are_one_shape() {
        let mut b = Body { full: 1.0, ..Body::default() };
        for _ in 0..3 {
            b.eat(Food::Kibble, 1.0);
            pass(&mut b, 45.0 * MINUTE, Toil::Rest);
            // Without what it lived on meanwhile.
            b.full = 1.0;
        }
        assert!((2.8..3.1).contains(&b.shape), "{b:?}");
        // The belly is there at once.
        let mut b = Body { full: 1.0, ..Body::default() };
        b.eat(Food::Kibble, 1.0);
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
    #[test]
    fn fed_when_hungry_it_stays_as_it_is() {
        for (f, from, to) in [(Food::Kibble, 1.85, 2.15), (Food::Milk, 1.8, 2.2), (Food::Porridge, 1.85, 2.15), (Food::Salmon, 2.2, 3.6)] {
            let mut b = Body::default();
            for _ in 0..12 * 60 {
                pass(&mut b, MINUTE, Toil::Rest);
                if b.hunger() > HUNGRY {
                    b.eat(f, b.wants(f));
                }
            }
            // The best of food makes fat, even in ordinary meals.
            assert!((from..to).contains(&b.shape), "{f:?} {b:?}");
        }
    }
    #[test]
    fn nothing_leaves_its_bounds() {
        let mut b = Body::default();
        for i in 0..3000 {
            b.live(30.0, [Toil::Sleep, Toil::Rest, Toil::Walk, Toil::Run][i / 40 % 4], Build { burns: 0.7, hair: 1.6, pace: (1.95, 1.7) });
            if i % 7 == 0 && i % 900 < 500 {
                b.eat(Food::ALL[i % 6], 1.0);
            }
            b.drink(if i % 11 == 0 { 0.7 } else { 0.0 });
            assert!((0.0..=2.0).contains(&b.full) && (0.0..=1.0).contains(&b.wet) && (0.0..=4.0).contains(&b.shape) && (0.4..=1.0).contains(&b.nimble()), "{b:?}");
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
        assert!(b.full == a.write().lines().next().unwrap()[7..].parse().unwrap() && b.shape == 4.0);
    }
}
