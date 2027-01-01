//! What it does about what it needs: it asks you, eats and drinks as much as it has room for, goes out when it has to, and minds the dirt.
use super::*;
use crate::body::{aged, Build, Pace, Toil};
use crate::bond::{Deed, Level};
use crate::clock::*;
use crate::pantry::Food;
use crate::will::{Feel, Wish};

/// What is in a bowl.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fill {
    Food(Food),
    Water,
}
/// A bowl on the bar. There is one for food and one for water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dish {
    pub fill: Fill,
    pub x: f32,
    /// How much is left of it, from 1 to 0, for how long it has been there, and for how long with nothing in it.
    pub left: f32,
    pub age: f32,
    bare: f32,
    /// The cat has not looked at it yet.
    fresh: bool,
    /// For how long it has waited for a cat that wants it and is still busy, and whether the cat has shown that it does not want it.
    kept: f32,
    told: bool,
}
impl Dish {
    pub fn new(fill: Fill, x: f32) -> Dish {
        Dish { fill, x, left: 1.0, age: 0.0, bare: 0.0, fresh: true, kept: 0.0, told: false }
    }
    pub fn empty(&self) -> bool {
        self.left < 0.03
    }
    /// Nobody has had any of it: this can go back into the fridge.
    pub fn untouched(&self) -> Option<Food> {
        match self.fill {
            Fill::Food(f) if self.left > 0.97 => Some(f),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Errand {
    /// On its way to the corner, away behind it for so long, and back.
    Off,
    Gone(f32),
    Back,
    /// With coins in its mouth on its way to you, or rather to this place, for so many seconds.
    Brings(Option<f32>, f32),
}
/// How it was when you stopped looking after it. That is what it goes on from, and what is written down.
#[derive(Clone, Debug)]
struct Kept {
    needs: Needs,
    mind: Mind,
}
#[derive(Clone, Debug)]
pub struct Care {
    /// What it has not touched. Whoever keeps the fridge takes this.
    pub back: Vec<Food>,
    /// You do not look after it: here is what waits meanwhile.
    kept: Option<Box<Kept>>,
    /// What it is after.
    after: Option<Wish>,
    /// Seconds until it thinks about it again.
    think: f32,
    /// Seconds until it may ask again, how often it did in vain, and what it asks for right now.
    pub(super) asks: f32,
    pub(super) vain: u32,
    pub asking: Option<(Wish, f32)>,
    pub(super) errand: Option<Errand>,
    /// It has to go, and that is what it is out for, or one of the things.
    relieves: bool,
    /// The bowl it is at or on its way to, how hungry it came there, and how much it had of it.
    pub(super) at: Option<usize>,
    came: f32,
    had: f32,
    /// The bowls it was called away from, how hungry it had come there, and how much it had had. It goes back to them.
    pub(super) later: [Option<(f32, f32)>; 2],
    /// It is on its way to this bowl, and will not touch it.
    refuses: Option<usize>,
    /// So long it looks straight at you.
    pub you: f32,
    /// Seconds until a toy can be snatched away from it again.
    snatched: f32,
    /// How quickly its hair gets shaggy, and how quickly its breed gets hungry and thirsty.
    pub hair: f32,
    pub born: Pace,
    /// The coins it has found for you and not brought yet, and since when.
    pub due: Option<u32>,
    since: f32,
    /// What it has in its mouth.
    pub load: Option<u32>,
    /// It has just put so many down there. Whoever keeps them takes this.
    pub laid: Option<(f32, u32)>,
    /// So long it shows you what it has brought.
    pub(super) shows: f32,
    /// The highest level of its affection up to now.
    best: Option<u32>,
}
impl Default for Care {
    fn default() -> Care {
        Care { back: vec![], kept: None, after: None, think: 1.0, asks: 30.0, vain: 0, asking: None, errand: None, relieves: false, at: None, came: 0.0, had: 0.0, later: [None; 2], refuses: None, you: 0.0, snatched: 0.0, hair: 1.0, born: (1.0, 1.0), due: None, since: 0.0, load: None, laid: None, shows: 0.0, best: None }
    }
}

/// Below this it is not interested in a bowl it did not ask for.
const PECKISH: f32 = 0.12;
/// So hungry it gets up for a bowl it smells in its sleep.
const STIRS: f32 = 0.5;
/// Less hungry than that it lies down after a meal.
const SNACK: f32 = 0.35;
/// So far from the middle of a bowl it stands: its head hides a part of it, but not what is in it.
const REACH: f32 = 32.0;
/// Seconds for a whole portion, and for a whole bowl of water.
const EATS: f32 = 6.0;
const DRINKS: f32 = 7.0;
/// An empty bowl puts itself away after so many.
const BARE: f32 = 2.5;
/// Seconds after which it puts down what it carries, wherever it is.
const CARRIES: f32 = 25.0;
/// So much it has to want to sleep before it goes to bed: see `Feel::weigh`. An ordinary cat is about 0.83 sleepy by then.
const TO_BED: f32 = 0.62;
/// So it cannot be put off any longer, whatever else it would like.
const EXHAUSTED: f32 = 0.95;

impl Cat {
    /// `REACH`, and a kitten has a shorter neck.
    fn reach(&self) -> f32 {
        let eats = pose(Act::Eat, 0.0, 0.0).aged(self.diary.young());
        REACH - eats.head_x + eats.fitted().head_x
    }
    fn build(&self) -> Build {
        let (born, aged) = (self.care.born, aged(self.diary.months));
        let pace = (born.0 * aged.0, born.1 * aged.1);
        // Large and bare breeds need more than they eat, plump and old cats less, and a kitten puts a lot of it into growing.
        let burns = 1.0 - 0.15 * self.mind.nature.lazy + HEARTY * (pace.0 - 1.0) + GROWS * self.diary.young();
        Build { burns, hair: self.care.hair, pace }
    }
    /// All that pulls at it right now.
    pub fn feels(&self) -> Feel {
        let (n, m) = (&self.needs, &self.mind);
        Feel {
            hunger: n.hunger(),
            thirst: n.thirst(),
            sleepy: m.sleepy,
            restless: m.restless,
            lonely: m.lonely,
            shaggy: 1.0 - n.fur,
            cross: self.temper.cross,
            glad: self.temper.glad,
            worn: self.temper.worn,
            trust: m.bond.trust(),
            nature: m.own(),
        }
    }
    /// The same cat again, somewhere else: all that it keeps.
    pub fn carry_on(&mut self, was: Cat) {
        let mut was = was;
        was.drops_errand();
        was.leaves_bowl();
        let mut care = was.care;
        (care.asking, care.you) = (None, 0.0);
        (self.mind, self.needs, self.temper, self.care, self.diary, self.dishes) = (was.mind, was.needs, was.temper, care, was.diary, was.dishes);
    }
    /// Nobody looks after it from now on, or somebody does again. Meanwhile it lacks nothing, and whatever happens to it leaves no trace.
    pub fn spare(&mut self, on: bool) {
        if on == self.spared() {
            return;
        }
        if let Some(k) = self.care.kept.take() {
            let hour = self.mind.hour;
            (self.needs, self.mind) = (k.needs, k.mind);
            self.mind.hour = hour;
            return;
        }
        let easy = Needs::at_ease(self.needs.shape);
        let needs = std::mem::replace(&mut self.needs, easy);
        self.stays_in();
        let c = &mut self.care;
        c.kept = Some(Box::new(Kept { needs, mind: self.mind.clone() }));
        // Is it outside right now? Then it comes back with nothing.
        (c.due, c.laid, c.asking, c.vain, c.refuses, c.shows) = (None, None, None, 0, None, 0.0);
        (0..2).for_each(|i| self.clear(i));
    }
    pub fn spared(&self) -> bool {
        self.care.kept.is_some()
    }
    /// The mind that is to be written down.
    pub fn lasting(&self) -> &Mind {
        self.care.kept.as_ref().map_or(&self.mind, |k| &k.mind)
    }
    /// What it keeps while the program is not there, besides its mind.
    pub fn write_care(&self) -> String {
        let best = self.care.best.map_or(String::new(), |b| format!("best = {b}\n"));
        let needs = self.care.kept.as_ref().map_or(&self.needs, |k| &k.needs);
        format!("{}{}cross = {:.3}\nglad = {:.3}\n{best}", needs.write(), self.diary.write(), self.temper.cross, self.temper.glad)
    }
    pub fn read_care(&mut self, text: &str) {
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            self.needs.read(k, v);
            self.diary.read(k, v);
            let part = v.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0));
            match (k, part) {
                ("cross", Some(v)) => self.temper.cross = v,
                ("glad", Some(v)) => self.temper.glad = v,
                ("best", _) => self.care.best = v.parse().ok().map(|n: u32| n.min(Level::Family as u32)),
                _ => {}
            }
        }
    }
    /// For a trial that has no time.
    #[cfg(test)]
    pub fn hurry(&mut self) {
        if let Some(Errand::Gone(left)) = &mut self.care.errand {
            *left = left.min(2.0);
        }
        self.care.since = self.care.since.max(PUTS_OFF);
    }
    /// It is outside, behind the corner. Nothing of it can be seen.
    pub fn outside(&self) -> bool {
        matches!(self.care.errand, Some(Errand::Gone(_)))
    }
    /// And what it does there is nothing to look at.
    pub fn relieves(&self) -> bool {
        self.outside() && self.care.relieves
    }
    /// How eagerly it looks for coins, and the more so the more agile it is. Not at all while it has other worries.
    /// Fast asleep it is as when it fell asleep, and what comes of it waits in the purse.
    pub fn zeal(&self) -> f32 {
        let worries = self.temper.moody() || self.needs.starving() || self.needs.thirst() >= PARCHED;
        if worries { 0.0 } else { crate::purse::zeal(self.mind.bond.level()) * self.needs.quick() }
    }
    /// So many levels fonder of you than it has ever been. Only once for each of them.
    pub fn warms(&mut self) -> u32 {
        let now = self.mind.bond.level() as u32;
        // One that you had before anybody counted begins where it is.
        let best = self.care.best.get_or_insert(now);
        let more = now.saturating_sub(*best);
        *best += more;
        more
    }
    /// It has something for you, and you are there.
    pub(super) fn may_bring(&self, w: &World, s: &Sense) -> bool {
        self.care.due.is_some() && s.idle < 60.0 && w.room().is_none() && !self.lulled && !self.leaving && !self.temper.moody()
    }
    /// It has them in its mouth now.
    pub(super) fn brings(&mut self) {
        self.care.load = self.care.due;
        self.care.errand = Some(Errand::Brings(None, 0.0));
    }
    pub(super) fn errs(&self) -> bool {
        self.care.errand.is_some()
    }
    /// It is awake, but one can see that it would like to sleep.
    pub fn drowsy(&self) -> bool {
        self.awake() && self.mind.drowsy() && !self.lulled
    }
    /// Its sleep is over for today, or it is hungry, and not so fast asleep that it would not notice.
    pub(super) fn slept(&self, s: &Sense) -> bool {
        let calls = |w: Wish| self.needs_you(w) && self.care.asks <= 0.0;
        let hungry = s.idle < 60.0 && self.mind.sleepy < SOUND && (calls(Wish::Eat) || calls(Wish::Drink));
        self.mind.sleepy <= RESTED || hungry
    }
    /// It sleeps on. Now and then it dreams, its paws twitch, and it lies down in another way. Who trusts you shows you its belly.
    pub(super) fn slumbers(&mut self) {
        // First it only dozes. Dreams come once the worst of it is over.
        let dreams = if self.mind.sleepy < 0.65 { 1.2 } else { 0.3 };
        let belly = 0.35 + 0.65 * self.mind.bond.trust().max(0.0);
        let how = self.dice.pick(&[
            (Act::Sleep, if self.act == Act::Sleep { 0.6 } else { 2.4 }),
            (Act::Dream, if self.act == Act::Dream { 0.1 } else { dreams }),
            (Act::Upside, if self.act == Act::Upside { 0.1 } else { belly }),
        ]);
        let time = match how {
            // As in life: a few minutes of dreams after a longer while without.
            Act::Dream => self.dice.between(60.0, 120.0),
            Act::Upside => self.dice.between(70.0, 160.0),
            _ => self.dice.between(120.0, 280.0),
        };
        self.act(how, time);
    }
    /// It needs this from you.
    pub fn needs_you(&self, w: Wish) -> bool {
        match w {
            Wish::Eat => self.needs.hunger() >= HUNGRY && !self.serves(0),
            Wish::Drink => self.needs.thirst() >= THIRSTY && !self.serves(1),
            Wish::Wash => self.needs.shaggy(),
            _ => false,
        }
    }
    #[cfg(test)]
    pub fn trip_on(&self) -> bool {
        self.trip.is_some() || self.errs()
    }
    /// It has asked you for this, and still has to do without.
    pub fn waits_for(&self, w: Wish) -> bool {
        self.care.vain > 0 && self.needs_you(w)
    }
    /// There is something in this bowl.
    fn serves(&self, i: usize) -> bool {
        self.dishes[i].is_some_and(|d| !d.empty())
    }

    /// Inside it time goes by, whatever it does.
    pub(super) fn digest(&mut self, dt: f32, wild: bool) {
        if self.needs.starving() || self.needs.thirst() > PARCHED {
            // Nobody is glad on an empty belly.
            self.temper.glad *= 0.5f32.powf(dt / 60.0);
        }
        let toil = match self.act {
            _ if !self.awake() => Toil::Sleep,
            _ if wild => Toil::Run,
            Act::Walk | Act::Trot | Act::Sneak | Act::Climb => Toil::Walk,
            _ => Toil::Rest,
        };
        self.mind.young = self.diary.young();
        let (b, raised) = (self.build(), !self.spared());
        if raised {
            self.needs.live(dt, toil, b);
            if toil == Toil::Run {
                self.diary.ran += dt;
            }
        }
        let c = &mut self.care;
        c.asks -= dt;
        c.you -= dt;
        c.snatched -= dt;
        c.shows -= dt;
        c.since = if c.due.is_some() { c.since + dt } else { 0.0 };
        c.asking = c.asking.map(|(w, t)| (w, t - dt)).filter(|a| a.1 > 0.0);
        self.mind.bond.live(dt, self.needs.starving());
        if wild && self.needs.shape > 2.0 {
            // All of that has to be carried.
            self.temper.tire(dt / 75.0 * 0.4 * (self.needs.shape - 2.0));
        }
    }
    /// Nobody can see it: a bowl does not stay for long, whatever the cat does, and neither does a toy.
    pub fn ages(&mut self, dt: f32) {
        self.lies(dt);
        self.stands(dt, false);
    }
    /// It would take some of this: it is not full, does not sleep too well, and is not tired of it.
    fn takes(&self, i: usize) -> bool {
        let up = self.awake() || self.shows || i == 1 || self.needs.hunger() >= STIRS;
        up && !self.lulled && self.dishes[i].is_some_and(|d| !self.full_for(d.fill))
    }
    fn full_for(&self, fill: Fill) -> bool {
        match fill {
            Fill::Food(f) => self.appetite(f) < PECKISH,
            Fill::Water => self.needs.thirst() < PECKISH,
        }
    }
    /// It does not want what stands there, and shows that at once, whatever else it is about. Otherwise nobody knows why it does not come.
    pub(super) fn declines(&mut self) {
        if self.leaving || self.outside() {
            return;
        }
        for i in 0..2 {
            let word = [words::NO_MORE, words::NO_WATER][i];
            let idle = self.care.at != Some(i) && !self.takes(i);
            let Some(d) = self.dishes[i].as_mut().filter(|d| idle && !d.told && !d.empty() && d.age > 0.5) else { continue };
            if self.says.is_some_and(|s| s.0 == word && s.1 > 1.0) {
                d.told = true;
            } else if self.says.is_none() {
                self.says = Some((word, 0.0));
            }
        }
    }
    /// So does one that it can see, unless it wants that and is only busy. It comes as soon as it is done.
    pub(super) fn stands(&mut self, dt: f32, here: bool) {
        for i in 0..2 {
            let new = self.dishes[i].is_some_and(|d| d.fresh);
            // A meal that has to wait for a moment is still there after that. Asleep it does not come back so soon.
            let waits = here && !self.leaving && self.takes(i) && (new || self.care.later[i].is_some() && self.awake());
            let Some(d) = &mut self.dishes[i] else { continue };
            if waits && d.kept < DISH_WAITS {
                d.kept += dt;
            } else {
                d.age += dt;
            }
            d.bare = if d.empty() { d.bare + dt } else { 0.0 };
            if d.age < DISH_STAYS && d.bare < BARE {
                continue;
            }
            if self.care.at == Some(i) && self.care.had > 0.0 {
                // What it had until now was its meal.
                self.dined(i);
            }
            self.clear(i);
        }
    }
    /// You are good to it. That counts as long as it is not cross with you.
    pub(super) fn earn(&mut self, d: Deed, much: f32) {
        if !self.spared() && (d == Deed::Feed || !self.temper.moody()) {
            self.mind.bond.earn(d, much);
        }
        self.temper.cheer(much * if d == Deed::Feed { 0.35 } else { 0.22 });
    }

    // What you do for it.

    /// You put a bowl there.
    pub fn serve(&mut self, fill: Fill, x: f32) {
        let i = (fill == Fill::Water) as usize;
        self.granted(if i == 0 { Wish::Eat } else { Wish::Drink });
        self.dishes[i] = Some(Dish::new(fill, x));
        self.care.later[i] = None;
        if self.care.at == Some(i) {
            self.care.at = None;
        }
        self.care.think = self.care.think.min(0.25);
    }
    /// The bowl is gone. What nobody has touched is kept.
    pub fn clear(&mut self, i: usize) {
        self.care.back.extend(self.dishes[i].take().and_then(|d| d.untouched()));
        self.care.later[i] = None;
        if self.care.at.take_if(|a| *a == i).is_some() {
            self.trip = None;
            self.left = 0.0;
        }
    }
    /// It sees what you have in your hand.
    pub fn smell(&mut self, f: Food) {
        if self.body != Body::Rest || !self.awake() || self.leaving || self.errs() || self.appetite(f) < 0.4 {
            return;
        }
        self.puts_off();
        self.plan.clear();
        (self.trip, self.shows, self.upset) = (None, false, false);
        self.act(Act::Plead, 4.0);
        // That it would like to eat, and not what.
        self.says = Some((words::HUNGRY, -0.2));
        self.care.you = 5.0;
    }
    /// The comb goes over it.
    pub fn comb(&mut self, much: f32, h: &Habits) {
        if self.body != Body::Rest || self.low || self.leaving || self.errs() {
            return;
        }
        let shaggy = self.needs.fur < 0.6;
        self.needs.comb(much * 0.045);
        // A comb soothes sooner than a hand, even one that is really cross.
        self.temper.calm(much * 0.05);
        if self.needs.fur > 0.97 && shaggy || self.hand.brush + much > 8.0 && self.needs.fur > 0.6 {
            self.earn(Deed::Comb, 1.0);
        }
        if !self.temper.bristles() {
            self.brush(much, h);
        }
        self.care.you = 2.0;
    }

    // What it does about it.

    /// Something may have become urgent, or there is a bowl it has not seen yet. True if it goes there now.
    pub(super) fn minds(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits, s: &Sense) -> bool {
        if self.errand(dt, w, g, h, s) {
            return true;
        }
        if self.lulled {
            return false;
        }
        self.dine(dt);
        if self.trip.is_none() && self.act == Act::Shake {
            if let Some(i) = self.care.refuses.take() {
                self.says = Some(([words::NO_MORE, words::NO_WATER][i], 0.0));
            }
        }
        self.care.think -= dt;
        if self.care.think > 0.0 || self.leaving || self.low {
            return false;
        }
        self.care.think = 0.5;
        if self.shows || self.upset || self.care.at.is_some() || self.petted > 1.0 || self.held() {
            return false;
        }
        let asleep = !self.awake();
        for i in 0..2 {
            let Some(d) = self.dishes[i].as_mut().filter(|d| d.fresh && !d.empty()) else { continue };
            // Asleep it does not see it. It has a nose, though.
            if asleep && self.needs.hunger() < STIRS && i == 0 {
                continue;
            }
            d.fresh = false;
            let _ = (g, s);
            return self.fetch(i, true, h);
        }
        false
    }
    /// To where it has found something.
    fn goes_out(&mut self) {
        self.wake();
        self.plan.clear();
        (self.trip, self.upset, self.stops, self.petted, self.left) = (None, false, 0, 0.0, 0.0);
        self.leaves_bowl();
        (self.care.errand, self.care.relieves) = (Some(Errand::Off), self.needs.heavy());
    }
    /// Not outside yet? Then it does not go.
    pub(super) fn stays_in(&mut self) {
        if matches!(self.care.errand, Some(Errand::Off | Errand::Brings(..))) {
            self.drops_errand();
        }
        self.care.load = None;
        self.leaves_bowl();
    }
    /// Something came in between. It has not forgotten the coins, and goes for them as soon as it has nothing else to do.
    pub(super) fn drops_errand(&mut self) {
        if self.care.errand.take().is_some() && self.care.due.is_some() {
            self.care.since = self.care.since.max(PUTS_OFF + 0.01);
        }
        self.care.load = None;
    }
    /// The same with a bowl: there is something left in it, and it comes back for that.
    pub(super) fn leaves_bowl(&mut self) {
        let Some(i) = self.care.at.take() else { return };
        if self.serves(i) {
            self.care.later[i] = Some((self.care.came, self.care.had));
        }
    }
    /// Something else has its attention, and what it is out for has to wait until that is over.
    fn held_up(&self) -> bool {
        !self.plan.is_empty() || self.left > 0.0 && self.act != Act::Run
    }
    /// And this takes longer. With what is urgent it does not stay for that.
    fn tempted(&self) -> bool {
        !self.care.relieves && (self.ball.is_some_and(|b| !self.snubs(b.kind)) || self.guest.as_ref().is_some_and(|v| !v.off))
    }
    /// Off to this bowl. One that is full only has a look at it, and that only if it is `new`.
    fn fetch(&mut self, i: usize, new: bool, h: &Habits) -> bool {
        let again = self.care.later[i].take();
        let Some(d) = self.dishes[i].filter(|d| !d.empty()) else { return false };
        let full = self.full_for(d.fill);
        if full && !new {
            return false;
        }
        self.napping = false;
        self.puts_off();
        self.plan.clear();
        (self.shows, self.stops) = (false, 0);
        let side = if (d.x - self.x).abs() < 6.0 { self.faces } else { (d.x - self.x).signum() };
        let then = match d.fill {
            _ if full => Act::Sniff,
            // Milk it laps up.
            Fill::Food(Food::Milk) | Fill::Water => Act::Drink,
            Fill::Food(_) => Act::Eat,
        };
        if then == Act::Sniff {
            // Very kind of you. But no.
            self.care.refuses = Some(i);
            self.plan = [Step::Do(Act::Sniff, 1.6), Step::Do(Act::Shake, 1.2), Step::Away, Step::Go(80.0, Gait::Walk), Step::Do(Act::Wash, 3.6)].into();
        } else {
            self.care.refuses = None;
            self.care.at = Some(i);
            self.care.came = if i == 0 { self.needs.hunger() } else { self.needs.thirst() };
            self.care.had = 0.0;
            if let Some((came, had)) = again {
                // It is still the same meal.
                (self.care.came, self.care.had) = (came, had);
            }
        }
        let gait = if self.care.came > 0.5 && then != Act::Sniff && !self.temper.spent() { Gait::Run } else { Gait::Walk };
        self.trip = Some(Trip { x: d.x - side * self.reach() * h.s, gait, then: if then == Act::Sniff { Act::Stand } else { then }, time: 0.6 });
        (self.aloft, self.aim, self.left) = (false, Some(d.x), 0.0);
        true
    }
    /// What it drinks there is milk.
    pub(super) fn laps(&self) -> bool {
        self.care.at == Some(0)
    }
    /// Bite by bite.
    fn dine(&mut self, dt: f32) {
        let Some(i) = self.care.at else { return };
        if self.trip.is_some() || self.body != Body::Rest {
            return;
        }
        let Some(d) = self.dishes[i].as_mut().filter(|_| matches!(self.act, Act::Eat | Act::Drink)) else {
            // Something came in between.
            self.leaves_bowl();
            return;
        };
        self.left = 0.6;
        let more = match d.fill {
            Fill::Food(f) => {
                let bite = (dt / EATS).min(d.left);
                self.needs.eat(f, bite);
                self.diary.ate += bite;
                d.left -= bite;
                self.care.had += bite;
                !d.empty() && self.needs.fancies(f, self.mind.whims.dull(f)) > PECKISH
            }
            Fill::Water => {
                let sip = (dt / DRINKS).min(d.left);
                self.needs.drink(sip);
                d.left -= sip;
                self.care.had += sip;
                !d.empty() && self.needs.thirst() > 0.03
            }
        };
        if !more {
            self.dined(i);
        }
    }
    /// That was what it had from this bowl.
    fn dined(&mut self, i: usize) {
        let Some(d) = &mut self.dishes[i] else { return };
        // If it leaves some, that is because it has had enough. It shows that below.
        d.told = true;
        let (fill, all) = (d.fill, d.empty());
        (self.care.at, self.care.vain, self.care.asking, self.left) = (None, 0, None, 0.0);
        self.care.asks = self.care.asks.max(60.0);
        self.mind.joy(0.8 * self.care.had.min(1.0));
        self.mind.whims.felt(self.game.at, 0.1);
        match fill {
            Fill::Food(f) => {
                // Less cross than before. But a meal does not make up for everything.
                self.temper.calm(1.0);
                if self.care.came > 0.4 {
                    self.earn(Deed::Feed, f.thanks() * self.care.had.min(1.0) * (1.0 - 0.5 * self.mind.whims.dull(f)));
                    self.mind.whims.fed(self.mind.hour);
                }
                self.mind.whims.ate(f, self.care.had.min(1.0));
                // Afterwards it washes, and then it would like to lie down.
                self.mind.sleepy = (self.mind.sleepy + LULLS * self.care.had * f.fills() as f32 / 100.0).min(1.0);
                self.itch = self.itch.min(12.0);
                self.mind.whims.soothe(0.25);
                // One small bowl is not a full belly: it may well want another, and does not lie down on that.
                self.scene(if all && self.needs.hunger() < SNACK { skits::SATED } else { skits::LEAVES }, 1.0);
                self.care.you = 4.0;
                // It liked it. Or better still: that was enough.
                self.says = Some((if self.needs.hunger() < HUNGRY { words::FED } else { words::TASTY }, -0.3));
            }
            Fill::Water => {
                if self.care.came > 0.4 {
                    self.earn(Deed::Water, 1.0);
                }
                self.scene(skits::SOAKED, 1.0);
                if self.needs.thirst() < THIRSTY {
                    self.care.you = 4.0;
                    self.says = Some((words::QUENCHED, -0.3));
                }
            }
        }
    }
    /// Off the screen and back. True while it is about that.
    fn errand(&mut self, dt: f32, w: &World, g: &[Ground], h: &Habits, s: &Sense) -> bool {
        let Some(e) = self.care.errand else { return false };
        if self.leaving || w.room().is_some() {
            self.drops_errand();
            return false;
        }
        let door = w.left + 42.0 * h.s;
        let speed = 330.0 * h.s.max(0.5);
        let run = |c: &mut Cat, way: f32| {
            c.x += way * speed * dt;
            c.faces = way;
            c.stride += speed * dt / (c.bound() * h.s * c.shape.small());
            c.act(Act::Run, 1.0);
        };
        match e {
            Errand::Off | Errand::Brings(..) if self.low => {
                self.rise = true;
                return false;
            }
            Errand::Off if self.x > w.left && self.tempted() => {
                self.drops_errand();
                (self.trip, self.left) = (None, 0.0);
                return false;
            }
            Errand::Off if self.trip.is_some() => return false,
            Errand::Off if self.x > w.left && self.held_up() => return false,
            Errand::Off if self.x > door + 40.0 * h.s => {
                self.plan.clear();
                (self.shows, self.upset) = (false, false);
                self.trip = Some(Trip { x: door, gait: Gait::Run, then: Act::Stand, time: 0.02 });
                (self.aloft, self.aim) = (false, None);
                return false;
            }
            Errand::Off => {
                self.trip = None;
                run(self, -1.0);
                if self.x < w.left - 75.0 * h.s {
                    let (from, to) = if self.care.relieves { BUSY } else { FETCHES };
                    self.care.errand = Some(Errand::Gone(self.dice.between(from, to)));
                    (self.says, self.motes) = (None, vec![]);
                }
            }
            Errand::Gone(left) if left > 0.0 => {
                self.act(Act::Stand, 1.0);
                self.care.errand = Some(Errand::Gone(left - dt));
            }
            Errand::Gone(_) => {
                if std::mem::take(&mut self.care.relieves) {
                    self.needs.relieve();
                }
                self.care.load = self.care.due.filter(|_| self.may_bring(w, s));
                self.care.errand = Some(Errand::Back);
            }
            Errand::Back => {
                run(self, 1.0);
                if self.x > w.left + 30.0 * h.s {
                    if self.care.load.is_some() && !self.lulled {
                        self.brings();
                        return false;
                    }
                    (self.care.errand, self.care.load) = (None, None);
                    let far = self.x + self.dice.between(0.25, 0.6) * (w.right - w.left);
                    self.trip = Some(Trip { x: far, gait: Gait::Run, then: Act::Stand, time: 0.05 });
                    (self.aloft, self.aim) = (false, None);
                }
            }
            Errand::Brings(to, t) => {
                self.care.errand = Some(Errand::Brings(to, t + dt));
                let plays = self.ball.is_some() || self.guest.is_some();
                if t < CARRIES && !plays && (self.trip.is_some() || !self.plan.is_empty() || to.is_some() && self.held_up()) {
                    return false;
                }
                if let Some(x) = to.filter(|x| t < CARRIES && !plays && (x - self.x).abs() > 30.0 * h.s) {
                    // It was called away. On to where it was going.
                    self.trip = Some(Trip { x, gait: Gait::Trot, then: Act::Stand, time: 0.3 });
                    (self.aloft, self.aim) = (false, None);
                    return false;
                }
                if to.is_none() && !plays {
                    // Beside your hand, on the side it comes from, and not up on a panel.
                    let x = s.pointer.0.clamp(w.left + 80.0 * h.s, w.right - 80.0 * h.s);
                    let far = 70.0 * h.s;
                    let x = if (x - self.x).abs() < far { self.x } else { x - (x - self.x).signum() * far };
                    let to = &g[under(g, x)];
                    let x = if w.floor - to.y < super::REACH * w.k { to.seat(x, 40.0 * h.s) } else { w.left + 0.3 * (w.right - w.left) };
                    self.care.errand = Some(Errand::Brings(Some(x), t));
                    self.left = 0.0;
                    if (x - self.x).abs() > 6.0 * h.s {
                        self.trip = Some(Trip { x, gait: Gait::Trot, then: Act::Stand, time: 0.3 });
                        (self.aloft, self.aim) = (false, None);
                    }
                    return false;
                }
                self.lays(w, h);
            }
        }
        true
    }
    /// There you are.
    fn lays(&mut self, w: &World, h: &Habits) {
        self.care.errand = None;
        let Some(n) = self.care.load.take() else { return };
        // Beside its paws, and not on them. The coins are as large as the interface.
        let ahead = self.x + self.faces * (26.0 * h.s + 26.0 * w.k);
        self.care.laid = Some((ahead.clamp(w.left, w.right), n));
        (self.care.due, self.care.since) = (None, 0.0);
        if self.ball.is_none() && self.guest.is_none() {
            (self.care.you, self.care.shows) = (9.0, 9.0);
            self.scene(skits::BRINGS, 1.0);
            self.says = Some((words::COIN, 0.0));
        }
    }
    /// You have picked them up.
    pub fn thanked(&mut self) {
        self.care.shows = 0.0;
        // Nor when the hand is gone as quickly as it came.
        self.nerves = self.nerves.max(20.0);
    }
    /// It has nothing to do. What does it want most? True if it goes for that.
    pub(super) fn tend(&mut self, w: &World, g: &[Ground], h: &Habits, s: &Sense) -> bool {
        let f = self.feels();
        let (wish, much) = f.wants(self.care.after);
        self.care.after = Some(wish);
        let here = s.idle < 60.0;
        let room = w.room().is_some();
        // What stands there is nibbled at even when something else is on its mind.
        for i in 0..2 {
            let need = if i == 0 { f.hunger } else { f.thirst };
            let left = self.care.later[i].is_some() && self.awake();
            if (need > 0.45 || left) && self.fetch(i, false, h) {
                return true;
            }
        }
        // It needs nobody for that, and leaves nothing for you to do.
        if self.needs.heavy() && !room && self.awake() && !self.low && self.free() && self.care.asking.is_none() {
            self.goes_out();
            return true;
        }
        for w in [wish, Wish::Eat, Wish::Drink] {
            if f.asks(w) && self.needs_you(w) && self.care.asks <= 0.0 && here && self.awake() && !self.temper.moody() {
                self.beg(w);
                return true;
            }
        }
        if self.care.since > PUTS_OFF && self.may_bring(w, s) && self.awake() && !self.low && self.free() && self.care.asking.is_none() {
            self.goes_out();
            return true;
        }
        if here && !room && self.awake() && !self.temper.moody() && !self.serves(0) && self.awaits(g, w, h) {
            return true;
        }
        if here && !room && self.awake() && !self.temper.moody() && !matches!(wish, Wish::Eat | Wish::Drink) && self.begs_to_play(wish == Wish::Play) {
            return true;
        }
        // When you do not look it sleeps all the same.
        let bed = match h.mood {
            Mood::Calm => 0.85,
            Mood::Normal => 1.0,
            Mood::Lively => 1.12,
        } * TO_BED;
        let bed = f.weigh(Wish::Sleep) > bed && (!matches!(wish, Wish::Play | Wish::Company) || f.sleepy > EXHAUSTED);
        if bed && self.awake() && !self.low && !self.temper.moody() {
            if self.out(w, h) && !room {
                // Those who adore you sleep where your hand is.
                if here && self.mind.bond.level() >= Level::Adores && self.dice.roll() < 0.4 {
                    self.seek(w, g, h, s);
                    self.scene_after(skits::BED);
                } else {
                    self.go(home(w, h), false, Act::Yawn, 2.0);
                }
                return true;
            }
            self.scene(skits::BED, 1.0);
            return true;
        }
        if much < 0.35 || !self.awake() || !here {
            return false;
        }
        match wish {
            Wish::Play if !self.temper.moody() => {
                // Its own game comes sooner.
                self.alone = self.alone.min(0.0);
                false
            }
            Wish::Company if self.shyness <= 0.0 => false,
            Wish::Wash => {
                self.itch = self.itch.min(0.0);
                false
            }
            _ => false,
        }
    }
    /// Another scene in place of the one it has, but it still goes where it was going.
    fn scene_after(&mut self, of: &[Skit]) {
        let trip = self.trip;
        self.scene(of, 1.0);
        self.trip = trip;
    }
    /// It cannot say it, so it looks at you, and calls.
    fn beg(&mut self, w: Wish) {
        self.care.vain += 1;
        self.care.asks = ASKS * self.mind.whims.waits();
        self.hopes(w);
        if self.care.vain > 3 {
            // You will not do it, then. It sleeps, and tries again later.
            (self.care.vain, self.care.asks) = (0, GIVES_UP);
            return self.scene(skits::GIVES_UP, 1.0);
        }
        (self.care.asking, self.care.you) = (Some((w, 11.0)), 11.0);
        self.scene(skits::BEGS, 1.0);
        self.urge = Some(Urge::Beg(w));
    }
    /// The picture that takes turns with what it calls: what it asks you for, or else the food or the water that it lacks.
    pub(super) fn plea(&self) -> Option<usize> {
        if self.care.shows > 0.0 {
            return Some(words::COIN);
        }
        let lacks = || {
            let (eat, drink) = (self.needs_you(Wish::Eat), self.needs_you(Wish::Drink));
            // Only one of them, the worse one.
            let first = if self.needs.hunger() >= self.needs.thirst() { Wish::Eat } else { Wish::Drink };
            match (eat, drink) {
                (true, true) => Some(first),
                (true, false) => Some(Wish::Eat),
                (false, true) => Some(Wish::Drink),
                _ => None,
            }
        };
        self.care.asking.map(|a| a.0).or_else(lacks).and_then(|w| match w {
            Wish::Eat => Some(words::HUNGRY),
            Wish::Drink => Some(words::THIRSTY),
            Wish::Play => Some(words::TOYS + self.craves().unwrap_or(Toy::Yarn) as usize),
            _ => None,
        })
    }

    /// It looks straight at you, and not at what is beside it.
    pub(super) fn fronts(&self, h: &Habits, s: &Sense) -> bool {
        if self.body != Body::Rest || self.low || self.trip.is_some() || self.care.at.is_some() || self.horror().is_some() {
            return false;
        }
        let could = matches!(
            self.under(),
            Act::Sit
                | Act::Stand
                | Act::Purr
                | Act::Plead
                | Act::Meow
                | Act::Blink
                | Act::Happy
                | Act::Cheer
                | Act::Tilt
                | Act::Proud
                | Act::Loaf
                | Act::Blep
                | Act::Wink
                | Act::Shy
                | Act::Beckon
                | Act::Wave
                | Act::Grumpy
        );
        if !could || self.guest.is_some() || self.ball.is_some_and(|b| self.game.off != Some(b.kind)) || self.ware.is_some() {
            return false;
        }
        let (dx, dy) = ((s.pointer.0 - self.x) / h.s, (s.pointer.1 - self.y) / h.s + 45.0);
        // One that lies there does not get up and turn round only because a hand comes, nor below it.
        let lies = self.under() == Act::Loaf;
        self.care.you > 0.0 || !lies && (self.act == Act::Purr || s.idle < 6.0 && dx.hypot(dy) < 110.0)
    }
    /// The toy is gone, right before it had it.
    pub(super) fn foiled(&mut self, dt: f32, h: &Habits, s: &Sense) {
        let Some(b) = self.ball.filter(|b| b.kind.led()) else { return };
        let fast = (s.pointer.0 - self.pointer.0).hypot(s.pointer.1 - self.pointer.1) / h.s / dt.max(0.004);
        let near = (b.x - self.x).hypot(b.y - self.y + 30.0 * h.s) < 95.0 * h.s;
        if near && fast > 1500.0 && self.care.snatched <= 0.0 && matches!(self.act, Act::Pounce | Act::Swipe | Act::Box | Act::Jump) {
            self.care.snatched = 1.5;
            self.mind.whims.warm(b.kind, -0.05);
            self.temper.anger(0.13);
        }
    }
    /// It has had it. After the hand that did it!
    pub(super) fn avenge(&mut self, w: &World, g: &[Ground], h: &Habits, s: &Sense) {
        let d = s.pointer.0 - self.x;
        let high = self.y - s.pointer.1;
        let there = h.hunts && s.idle < 5.0 && w.room().is_none() && d.abs() < 900.0 * w.k && (-60.0 * w.k..220.0 * w.k).contains(&high);
        if !there || self.dice.roll() < 0.3 {
            return self.react(skits::SULKING);
        }
        let x = s.pointer.0.clamp(w.left + 40.0 * h.s, w.right - 40.0 * h.s);
        let to = &g[under(g, x)];
        self.react(match self.mind.bond.level() {
            // A bite, and then it is sorry.
            l if l >= Level::Clings => skits::NIPS,
            l if l < Level::Trusts => skits::BITES,
            _ => skits::FURIOUS,
        });
        if d.abs() > 45.0 * h.s {
            self.trip = Some(Trip { x: to.seat(x - d.signum() * 26.0 * h.s, 24.0 * h.s), gait: Gait::Run, then: Act::Swipe, time: 0.6 });
            (self.aloft, self.aim) = (false, Some(x));
        }
        self.temper.calm(0.12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::sample;

    const H: Habits = Habits { s: 0.5, home_right: true, mood: Mood::Normal, hunts: false, kind: 1, guests: false, hides: false };
    const HERE: Sense = Sense { pointer: (-900.0, -900.0), idle: 1.0, night: false };

    fn cat(seed: u64) -> (Cat, World) {
        let w = sample();
        let mut c = Cat::new(&w, &H, seed);
        c.care.asks = 1e9;
        (c, w)
    }
    /// Lets so many seconds pass, or fewer if this comes true. Tells when it did.
    fn until(c: &mut Cat, w: &World, s: &Sense, secs: f32, mut so: impl FnMut(&Cat) -> bool) -> Option<f32> {
        (0..(secs * 60.0) as u32).find_map(|i| {
            c.step(1.0 / 60.0, w, &H, s);
            so(c).then_some(i as f32 / 60.0)
        })
    }
    fn bowl(c: &mut Cat, w: &World, f: Food) {
        c.serve(Fill::Food(f), (w.left + w.right) / 2.0);
    }

    #[test]
    fn a_hungry_cat_runs_to_the_bowl_and_empties_it() {
        for seed in 1..8 {
            let (mut c, w) = cat(seed);
            c.needs.full = 0.2;
            let (bond, fat) = (c.mind.bond.points(), c.needs.looks());
            bowl(&mut c, &w, Food::Kibble);
            let mut ate = false;
            let done = until(&mut c, &w, &HERE, 60.0, |c| {
                ate |= c.act == Act::Eat;
                c.dishes[0].is_none()
            });
            assert!(done.is_some() && ate, "{seed}: {:?} {:?}", c.dishes, c.act);
            assert!((0.36..0.41).contains(&c.needs.full), "{seed}: {}", c.needs.full);
            assert!(c.mind.bond.points() > bond && c.needs.looks() <= fat + 0.01);
        }
    }
    /// One bowl of kibble is not a meal. Another one, and one more, and it eats them all.
    #[test]
    fn it_eats_one_bowl_after_the_other() {
        for seed in 1..12 {
            let (mut c, w) = cat(seed);
            c.needs.full = 0.2;
            for n in 1..=3 {
                bowl(&mut c, &w, Food::Kibble);
                assert!(until(&mut c, &w, &HERE, DISH_STAYS + 1.0, |c| c.dishes[0].is_none()).is_some());
                assert!(c.needs.full > 0.17 + 0.2 * n as f32, "{seed} {n}: {}", c.needs.full);
            }
        }
    }
    /// A kitten has the same two bowls, and laps up its milk.
    #[test]
    fn a_kitten_empties_its_bowl_too() {
        for (f, act) in [(Food::Milk, Act::Drink), (Food::Porridge, Act::Eat)] {
            for seed in 1..5 {
                let (mut c, w) = cat(seed);
                c.diary.months = 1.0;
                (c.needs.full, c.needs.wet) = (0.2, 0.3);
                bowl(&mut c, &w, f);
                let (mut ate, mut drops) = (false, false);
                let done = until(&mut c, &w, &HERE, 60.0, |c| {
                    ate |= c.act == act;
                    drops |= c.motes.iter().any(|m| m.kind == crate::cat::Bit::Drop);
                    c.dishes[0].is_none()
                });
                assert!(done.is_some() && ate && !drops, "{f:?} {seed}: {:?} {:?}", c.dishes, c.act);
                assert!(c.needs.full > 0.4 && c.needs.wet > 0.35, "{f:?} {seed}: {:?}", c.needs);
            }
        }
    }
    /// Nobody looks after it: nothing changes, nothing is asked for, and afterwards all is as it was.
    #[test]
    fn one_that_is_spared_stays_as_it_is() {
        for seed in 1..5 {
            let (mut c, w) = cat(seed);
            c.care.asks = 0.0;
            (c.needs.full, c.needs.wet, c.needs.fur, c.needs.shape) = (0.1, 0.1, 0.1, 3.0);
            c.care.due = Some(3);
            bowl(&mut c, &w, Food::Kibble);
            let (needs, mind, care) = (c.needs.clone(), c.lasting().write(0), c.write_care());
            c.spare(true);
            c.spare(true);
            assert!(c.dishes == [None; 2] && c.needs.hunger() < 0.2 && c.needs.shape == 3.0);
            let bond = c.mind.bond.points();
            let bothers = until(&mut c, &w, &HERE, 1200.0, |c| c.errs() || c.needs_you(Wish::Eat) || c.needs_you(Wish::Drink) || c.needs_you(Wish::Wash));
            assert_eq!(bothers, None, "{seed}");
            c.earn(Deed::Stroke, 1.0);
            c.mind.joy(1.0);
            assert_eq!((c.mind.bond.points(), c.needs.shape, c.diary.ran), (bond, 3.0, 0.0));
            // What is written down is the cat you had. Read again it is the same one, spared or not.
            let lines = |t: &str| t.lines().filter(|l| !l.starts_with("cross") && !l.starts_with("glad")).map(String::from).collect::<Vec<_>>();
            assert_eq!((c.lasting().write(0), lines(&c.write_care())), (mind.clone(), lines(&care)));
            c.spare(false);
            assert_eq!((&c.needs, c.mind.write(0)), (&needs, mind), "{seed}");
        }
    }
    /// It is outside at that moment. It comes back, and has nothing for you.
    #[test]
    fn one_that_is_outside_comes_back_when_it_is_spared() {
        let (mut c, w) = cat(3);
        c.care.due = Some(3);
        c.goes_out();
        assert!(until(&mut c, &w, &HERE, 40.0, |c| c.outside()).is_some());
        c.spare(true);
        assert!(until(&mut c, &w, &HERE, 40.0, |c| !c.errs() && c.x > w.left).is_some() && c.care.laid.is_none());
    }
    #[test]
    fn one_that_is_full_only_smells_at_it() {
        for seed in 1..8 {
            let (mut c, w) = cat(seed);
            c.needs.full = 1.3;
            bowl(&mut c, &w, Food::Kibble);
            let mut sniffed = false;
            let ate = until(&mut c, &w, &HERE, 60.0, |c| {
                sniffed |= c.act == Act::Sniff;
                c.act == Act::Eat
            });
            assert!(ate.is_none() && sniffed, "{seed}");
            assert!(c.dishes[0].is_none());
        }
    }
    /// Enough to eat, or to drink, and one sees that. One that does not take any shows that, too, and of what.
    #[test]
    fn it_shows_when_it_has_had_enough() {
        for (i, fill) in [Fill::Food(Food::Kibble), Fill::Water].into_iter().enumerate() {
            for seed in 1..16 {
                for (had, word) in [(0.35, [words::FED, words::QUENCHED][i]), (1.3, [words::NO_MORE, words::NO_WATER][i])] {
                    let (mut c, w) = cat(seed);
                    if i == 0 {
                        c.needs.full = had;
                    } else {
                        c.needs.wet = had.min(1.0);
                    }
                    c.serve(fill, (w.left + w.right) / 2.0);
                    // Long enough to be seen.
                    let seen = until(&mut c, &w, &HERE, 60.0, |c| c.says.is_some_and(|s| s.0 == word && s.1 > 1.2));
                    assert!(seen.is_some(), "{fill:?} {had} {seed}: {:?} {:?}", c.says, c.act);
                }
            }
        }
        // A small bite for an empty stomach is not enough.
        let (mut c, w) = cat(3);
        c.needs.full = 0.0;
        bowl(&mut c, &w, Food::Kibble);
        c.dishes[0].as_mut().unwrap().left = 0.3;
        let mut said = vec![];
        until(&mut c, &w, &HERE, 20.0, |c| {
            said.extend(c.says.map(|s| s.0));
            false
        });
        assert!(said.contains(&words::TASTY) && !said.contains(&words::FED), "{said:?}");
    }
    /// A few minutes after a meal it runs off the screen, once, and comes back. Nothing is left for you to do.
    #[test]
    fn it_goes_out_after_a_meal_and_nobody_has_to_clean_up() {
        for seed in 1..9 {
            let (mut c, w) = cat(seed);
            c.needs.full = 0.2;
            // Not the first meal since it was out.
            c.needs.read("bowel", "0.55");
            assert!(until(&mut c, &w, &HERE, 120.0, |c| c.outside()).is_none(), "{seed}: on an empty stomach");
            bowl(&mut c, &w, Food::Pate);
            assert!(until(&mut c, &w, &HERE, 60.0, |c| c.care.had > 0.9).is_some(), "{seed}");
            // It may sleep on it first.
            let gone = until(&mut c, &w, &HERE, 3600.0, |c| c.outside());
            assert!(gone.is_some_and(|t| t > 120.0) && c.relieves() && c.x < w.left, "{seed}: {gone:?} {}", c.x);
            let mut said = false;
            let back = until(&mut c, &w, &HERE, 40.0, |c| {
                said |= c.says.is_some();
                !c.outside()
            });
            assert!(back.is_some_and(|t| (BUSY.0 - 0.2..BUSY.1 + 0.2).contains(&t)) && !said && !c.needs.heavy() && !c.relieves(), "{seed}: {back:?}");
            assert!(until(&mut c, &w, &HERE, 20.0, |c| !c.errs() && c.x > w.left).is_some() && c.care.asking.is_none() && c.care.laid.is_none(), "{seed}");
            assert!(until(&mut c, &w, &HERE, 900.0, |c| c.outside()).is_none(), "{seed}: twice");
        }
    }
    /// It has to go, and there are coins to be had: one way for both.
    #[test]
    fn it_brings_coins_from_there_too() {
        let hand = Sense { pointer: (900.0, 500.0), ..HERE };
        let (mut c, w) = cat(3);
        bowl(&mut c, &w, Food::Kibble);
        c.needs.read("bowel", "1");
        c.care.due = Some(3);
        // It may sleep on it first.
        assert!(until(&mut c, &w, &hand, 900.0, |c| c.relieves()).is_some());
        assert!(until(&mut c, &w, &hand, 90.0, |c| c.care.laid.is_some()).is_some());
        assert!(c.care.laid.unwrap().1 == 3 && !c.needs.heavy() && !c.errs());
    }
    /// It stands closer to the bowl, so that its nose is in it, and it is as small as it is old.
    #[test]
    fn a_kitten_reaches_its_bowl() {
        for seed in 1..6 {
            for diary in [Diary::newborn(), Diary::of("months = 5"), Diary::default()] {
                let (mut c, w) = cat(seed);
                c.diary = diary;
                c.needs.full = 0.2;
                bowl(&mut c, &w, Food::Kibble);
                let at = (w.left + w.right) / 2.0;
                let ate = until(&mut c, &w, &HERE, 60.0, |c| c.care.had > 0.5);
                assert!(ate.is_some() && c.shape.young == c.diary.young(), "{seed}");
                let nose = c.x + (c.shape.fitted().head_x + 13.0) * c.faces * H.s;
                assert!((nose - at).abs() < 14.0 * H.s, "{seed} {}: {}", c.diary.months, (nose - at) / H.s);
            }
        }
    }
    /// The hand has it by the skin of its neck, however large it is.
    #[test]
    fn a_kitten_hangs_from_the_hand() {
        let up = |months: f64| {
            let (mut c, w) = cat(3);
            c.diary.months = months;
            until(&mut c, &w, &HERE, 1.0, |_| false);
            c.grab();
            (0..120).for_each(|_| c.carry(600.0, 400.0, 1.0 / 60.0, &w, &H));
            until(&mut c, &w, &HERE, 1.0, |_| false);
            (c.y - 400.0) / H.s
        };
        let (kitten, cat) = (up(1.0), up(12.0));
        assert!(kitten < 0.8 * cat && kitten > 0.5 * cat, "{kitten} {cat}");
    }
    #[test]
    fn one_that_is_peckish_leaves_some() {
        let (mut c, w) = cat(3);
        c.needs.full = 1.02;
        bowl(&mut c, &w, Food::Kibble);
        until(&mut c, &w, &HERE, DISH_STAYS, |c| c.care.had > 0.0 && c.care.at.is_none());
        let left = c.dishes[0].unwrap().left;
        assert!((0.2..0.8).contains(&left), "{left}");
        // The rest does not stay either.
        assert!(until(&mut c, &w, &HERE, DISH_STAYS, |c| c.dishes[0].is_none()).is_some());
    }
    /// Food or water, used or not: half a minute, and it is gone.
    #[test]
    fn a_bowl_stays_for_half_a_minute() {
        for (i, fill) in [Fill::Food(Food::Kibble), Fill::Water].into_iter().enumerate() {
            for full in [0.1f32, 1.3] {
                let (mut c, w) = cat(3);
                (c.needs.full, c.needs.wet) = (full, full.min(1.0));
                c.nap(&w, &H);
                until(&mut c, &w, &HERE, 20.0, |_| false);
                // So far away that it cannot be there in time.
                c.serve(fill, w.right - 40.0);
                c.care.think = 1e9;
                c.dishes[i].as_mut().unwrap().fresh = false;
                let gone = until(&mut c, &w, &HERE, 60.0, |c| c.dishes[i].is_none()).unwrap();
                assert!((gone - DISH_STAYS).abs() < 0.1, "{gone}");
            }
        }
        // It has just begun to eat. What it had counts, and it does not go on eating from nothing.
        let (mut c, w) = cat(3);
        c.needs.full = 0.1;
        bowl(&mut c, &w, Food::Kibble);
        until(&mut c, &w, &HERE, 20.0, |c| c.care.had > 0.3);
        let (bond, full) = (c.mind.bond.points(), c.needs.full);
        c.dishes[0].as_mut().unwrap().age = DISH_STAYS;
        until(&mut c, &w, &HERE, 0.1, |_| false);
        assert!(c.dishes[0].is_none() && c.care.at.is_none() && c.act != Act::Eat && c.mind.bond.points() > bond, "{:?}", c.act);
        assert!((c.needs.full - full).abs() < 0.02, "{}", c.needs.full);
        // On its way there it stops.
        let (mut c, w) = cat(3);
        c.needs.full = 0.1;
        c.serve(Fill::Food(Food::Kibble), w.right - 40.0);
        assert!(until(&mut c, &w, &HERE, 5.0, |c| c.care.at.is_some() && c.trip.is_some()).is_some());
        c.dishes[0].as_mut().unwrap().age = DISH_STAYS;
        assert_eq!(until(&mut c, &w, &HERE, 20.0, |c| c.act == Act::Eat), None);
    }
    /// What it can be about when you put a bowl down.
    fn busy(c: &mut Cat, w: &World, how: usize) -> &'static str {
        let what = ["asked", "asked to lie", "asked to sleep", "a toy", "an errand", "in the hand", "poked", "nothing"][how];
        match how {
            0 => c.perform(Act::Dance, w),
            1 => c.perform(Act::Loaf, w),
            2 => c.perform(Act::Upside, w),
            3 => c.toss(Toy::Yarn, w, &H),
            4 => {
                c.care.due = Some(3);
                c.goes_out();
            }
            5 => c.grab(),
            6 => (0..4).for_each(|_| c.poke()),
            _ => {}
        }
        until(c, w, &HERE, 1.0, |_| false);
        if how == 5 {
            c.let_go(w, &H);
        }
        what
    }
    /// It does what it is about, and then it eats. The bowl waits for that, however long it takes.
    #[test]
    fn it_eats_as_soon_as_it_is_done() {
        for seed in 1..7 {
            for how in 0..8 {
                for full in [0.2, 0.7] {
                    let (mut c, w) = cat(seed);
                    c.needs.full = full;
                    let what = busy(&mut c, &w, how);
                    bowl(&mut c, &w, Food::Kibble);
                    let mut early = false;
                    let ate = until(&mut c, &w, &HERE, 150.0, |c| {
                        early |= c.shows && c.care.at.is_some();
                        c.care.had > 0.1
                    });
                    assert!(ate.is_some() && !early, "{seed} {what} {full}: {:?} {:?}", c.act, c.dishes);
                }
            }
        }
    }
    /// It wants none, whatever it is about, and even asleep: one sees that at once, and long enough.
    #[test]
    fn it_always_shows_that_it_wants_none() {
        for seed in 1..7 {
            for how in 0..10 {
                for (i, fill) in [Fill::Food(Food::Kibble), Fill::Water].into_iter().enumerate() {
                    let (mut c, w) = cat(seed);
                    (c.needs.full, c.needs.wet) = (1.3, 1.0);
                    let what = match how {
                        8 => {
                            c.mind.sleepy = 0.7;
                            c.act(Act::Sleep, 60.0);
                            "asleep"
                        }
                        9 => {
                            c.lull();
                            until(&mut c, &w, &HERE, 5.0, |_| false);
                            "deep asleep"
                        }
                        _ => busy(&mut c, &w, how),
                    };
                    c.serve(fill, (w.left + w.right) / 2.0);
                    let word = [words::NO_MORE, words::NO_WATER][i];
                    // From outside nobody can see it.
                    let far = if how == 4 { 25.0 } else { 6.0 };
                    let seen = until(&mut c, &w, &HERE, far, |c| !c.outside() && c.says.is_some_and(|s| s.0 == word && s.1 > 1.0));
                    assert!(seen.is_some(), "{seed} {what} {fill:?}: {:?} {:?}", c.act, c.says);
                }
            }
        }
        // One that does want it says nothing of that kind, before or after.
        for seed in 1..7 {
            let (mut c, w) = cat(seed);
            c.needs.full = 0.9;
            c.serve(Fill::Food(Food::Pate), (w.left + w.right) / 2.0);
            assert_eq!(until(&mut c, &w, &HERE, 40.0, |c| c.says.is_some_and(|s| s.0 == words::NO_MORE)), None, "{seed}");
            assert!(c.care.back.is_empty());
        }
    }
    /// What it has not touched is not lost, and what it has had a bite of is.
    #[test]
    fn what_nobody_touched_goes_back() {
        let (mut c, w) = cat(3);
        c.needs.full = 1.6;
        bowl(&mut c, &w, Food::Kibble);
        c.serve(Fill::Water, w.left + 300.0);
        c.needs.wet = 1.0;
        let gone = until(&mut c, &w, &HERE, 60.0, |c| c.dishes == [None; 2]);
        assert!(gone.is_some_and(|t| t < DISH_STAYS + 1.0) && c.care.back == [Food::Kibble], "{gone:?} {:?}", c.care.back);
        // Out of sight, too, and even if it is hungry.
        c.care.back.clear();
        c.needs.full = 0.1;
        bowl(&mut c, &w, Food::Tuna);
        c.ages(DISH_STAYS);
        assert!(c.dishes[0].is_none() && c.care.back == [Food::Tuna]);
        // Another one instead, or you do not look after it any more.
        bowl(&mut c, &w, Food::Mix);
        c.clear(0);
        bowl(&mut c, &w, Food::Pate);
        c.spare(true);
        assert_eq!(c.care.back, [Food::Tuna, Food::Mix, Food::Pate]);
        let (mut c, w) = cat(3);
        c.needs.full = 0.2;
        bowl(&mut c, &w, Food::Kibble);
        assert!(until(&mut c, &w, &HERE, 30.0, |c| c.care.had > 0.1).is_some());
        c.clear(0);
        assert!(c.care.back.is_empty());
    }
    /// Something keeps it from coming for ever. Then the bowl does not stay for ever.
    #[test]
    fn a_bowl_does_not_wait_for_ever() {
        let (mut c, w) = cat(3);
        c.needs.full = 0.3;
        bowl(&mut c, &w, Food::Kibble);
        let mut gone = 0.0;
        while c.dishes[0].is_some() && gone < 900.0 {
            // What you asked it for never comes to an end.
            (c.shows, c.left) = (true, 9.0);
            until(&mut c, &w, &HERE, 1.0, |_| false);
            gone += 1.0;
        }
        assert!((gone - DISH_WAITS - DISH_STAYS).abs() < 2.0 && c.care.back == [Food::Kibble], "{gone}");
    }
    /// With nothing in its belly it stays here. For coins it goes, and is soon back.
    #[test]
    fn it_goes_only_for_coins_and_comes_back() {
        for seed in 1..8 {
            let (mut c, w) = cat(seed);
            assert_eq!(until(&mut c, &w, &HERE, 800.0, |c| c.errs()), None, "{seed}");
            c.goes_out();
            assert!(!c.care.relieves);
            assert!(until(&mut c, &w, &HERE, 40.0, |c| c.outside()).is_some(), "{seed}: {:?} {}", c.act, c.x);
            let mut words = 0;
            let back = until(&mut c, &w, &HERE, 20.0, |c| {
                words += (c.outside() && c.says.is_some_and(|s| s.1 >= 0.0)) as u32;
                !c.errs()
            });
            assert!(back.is_some() && c.x > w.left && words == 0, "{seed}: {back:?}");
        }
    }
    /// The same, and it has all it needs meanwhile.
    fn fed(c: &mut Cat, w: &World, s: &Sense, secs: f32, mut so: impl FnMut(&Cat) -> bool) -> Option<f32> {
        (0..secs as u32).find_map(|i| {
            (c.needs.full, c.needs.wet) = (0.9, 0.9);
            until(c, w, s, 1.0, &mut so).map(|t| t + i as f32)
        })
    }
    /// It has found some, and there is no other occasion: it goes and gets them, and puts them down near your hand.
    #[test]
    fn it_brings_you_what_it_has_found() {
        let hand = Sense { pointer: (900.0, 500.0), ..HERE };
        for seed in 1..10 {
            let (mut c, w) = cat(seed);
            until(&mut c, &w, &hand, PUTS_OFF + 30.0, |_| false);
            assert!(!c.errs());
            c.care.due = Some(3);
            let gone = fed(&mut c, &w, &hand, 400.0, |c| c.outside());
            assert!(gone.is_some_and(|t| t > PUTS_OFF - 1.0), "{seed}: {gone:?} {:?}", c.act);
            let mut out = 0.0;
            let back = until(&mut c, &w, &hand, 20.0, |c| {
                out += c.outside() as u8 as f32 / 60.0;
                !c.outside()
            });
            assert!(back.is_some() && (FETCHES.0 - 0.1..FETCHES.1 + 0.1).contains(&out), "{out}");
            assert_eq!(c.care.load, Some(3));
            let there = until(&mut c, &w, &hand, 30.0, |c| c.care.laid.is_some());
            let (x, n) = c.care.laid.take().unwrap();
            assert!(there.is_some() && n == 3 && (x - 900.0).abs() < 110.0, "{seed}: {x}");
            assert_eq!((c.care.load, c.care.due, c.errs()), (None, None, false));
            assert_eq!(c.says.map(|s| s.0), Some(words::COIN));
            // One pile, and not another one.
            assert!(until(&mut c, &w, &hand, 60.0, |c| c.care.laid.is_some() || c.care.load.is_some()).is_none());
        }
    }
    /// Your hand comes quickly to pick them up, and that is nothing to be afraid of.
    #[test]
    fn it_does_not_shy_from_the_hand_it_waits_for() {
        for seed in 1..10 {
            let (mut c, w) = cat(seed);
            let h = Habits { hunts: true, s: 1.0, ..H };
            let mut s = Sense { pointer: (900.0, 500.0), ..HERE };
            c.care.due = Some(3);
            c.goes_out();
            for _ in 0..60 * 80 {
                c.step(1.0 / 60.0, &w, &h, &s);
                if c.care.laid.is_some() {
                    break;
                }
            }
            let (x, _) = c.care.laid.take().unwrap();
            c.nerves = 0.0;
            for i in 0..60 * 6 {
                // In a flash it is down on the pile, and later it is gone again, right past its nose.
                let (come, go) = (((36.0 - i as f32) / 6.0).clamp(0.0, 1.0), (i as f32 - 240.0).max(0.0));
                s.pointer = (x + (480.0 * come - 100.0 * go) * c.faces, c.y - 10.0 - 360.0 * come);
                if i == 60 * 4 {
                    c.thanked();
                }
                c.step(1.0 / 60.0, &w, &h, &s);
                assert!(!matches!(c.act, Act::Startle | Act::Crab | Act::Hiss | Act::Fluff | Act::Flat | Act::Crouch | Act::Run), "{seed}: {:?} at {i}", c.act);
            }
        }
    }
    #[test]
    fn nobody_there_and_it_keeps_them() {
        let (mut c, w) = cat(5);
        c.care.due = Some(3);
        // You left while it was on its way.
        c.goes_out();
        let away = Sense { idle: 300.0, ..HERE };
        let mut brought = until(&mut c, &w, &away, 120.0, |c| c.care.load.is_some() || c.care.laid.is_some());
        assert!(!c.errs());
        brought = brought.or(fed(&mut c, &w, &away, 800.0, |c| c.errs() || c.care.laid.is_some()));
        assert_eq!((brought, c.care.due), (None, Some(3)));
    }
    /// What comes in between, on the way to the bowl or in the middle of the meal: it does that, and then it eats. Not so hungry that
    /// it would go there again anyway.
    #[test]
    fn a_meal_can_wait_but_is_not_forgotten() {
        for seed in 1..6 {
            for eats in [false, true] {
                for how in 0..7 {
                    let (mut c, w) = cat(seed);
                    c.needs.full = 0.62;
                    bowl(&mut c, &w, Food::Kibble);
                    assert!(until(&mut c, &w, &HERE, 20.0, |c| if eats { c.care.had > 0.05 } else { c.trip.is_some() && c.care.at.is_some() }).is_some());
                    let left = c.dishes[0].unwrap().left;
                    match how {
                        0 => c.poke(),
                        1 => c.perform(Act::Flip, &w),
                        2 => c.come(w.left + 200.0, w.floor, &w, &H),
                        3 => {
                            c.grab();
                            until(&mut c, &w, &HERE, 40.0, |_| false);
                            c.let_go(&w, &H);
                        }
                        4 => c.toss(Toy::Yarn, &w, &H),
                        5 => {
                            c.poke();
                            c.toss(Toy::Yarn, &w, &H);
                        }
                        _ => c.surprise(&w, &H),
                    }
                    let mut shown = false;
                    let done = until(&mut c, &w, &HERE, 120.0, |c| {
                        shown |= c.act == Act::Flip;
                        c.care.had > 0.05 && c.care.at.is_none() && c.care.later == [None; 2]
                    });
                    assert!(done.is_some() && c.care.had > 0.2, "{seed} {eats} {how}: {:?} {:?} {left}", c.dishes, c.needs.hunger());
                    assert!(how != 1 || shown, "{seed} {eats}: it did not do what you asked for");
                }
            }
        }
    }
    /// Nor the coins. On its way to them it answers you first, or plays, and then it goes.
    #[test]
    fn coins_can_wait_but_are_not_forgotten() {
        let hand = Sense { pointer: (900.0, 500.0), ..HERE };
        for seed in 1..6 {
            for back in [false, true] {
                for how in 0..5 {
                    let (mut c, w) = cat(seed);
                    c.care.due = Some(3);
                    c.goes_out();
                    if back {
                        assert!(until(&mut c, &w, &hand, 80.0, |c| matches!(c.care.errand, Some(Errand::Brings(Some(_), _)))).is_some());
                    }
                    until(&mut c, &w, &hand, 0.5, |_| false);
                    let mut did = false;
                    match how {
                        0 => c.poke(),
                        1 => c.perform(Act::Flip, &w),
                        2 => {
                            c.grab();
                            until(&mut c, &w, &hand, 1.0, |_| false);
                            c.let_go(&w, &H);
                        }
                        3 => c.come(w.left + 500.0, w.floor, &w, &H),
                        // With coins in its mouth it puts them down for that: see below.
                        _ if back => continue,
                        _ => c.toss(Toy::Yarn, &w, &H),
                    }
                    let laid = fed(&mut c, &w, &hand, 200.0, |c| {
                        did |= !c.outside() && matches!(how, 1) && c.act == Act::Flip || how == 4 && c.act == Act::Swipe;
                        c.care.laid.is_some()
                    });
                    let (x, _) = c.care.laid.unwrap_or_else(|| panic!("{seed} {back} {how}: {laid:?} {:?}", c.care.errand));
                    assert!((x - 900.0).abs() < 130.0, "{seed} {back} {how}: {x}");
                    assert!(did || !matches!(how, 1 | 4), "{seed} {back} {how}");
                }
            }
        }
    }
    /// It is in a hurry now. A toy does not keep it, and a click only for a moment.
    #[test]
    fn what_is_urgent_waits_for_no_toy() {
        let (mut c, w) = cat(3);
        c.needs.read("bowel", "1");
        c.goes_out();
        assert!(c.care.relieves);
        until(&mut c, &w, &HERE, 0.5, |_| false);
        c.toss(Toy::Yarn, &w, &H);
        assert!(until(&mut c, &w, &HERE, 30.0, |c| c.act == Act::Swipe || c.outside()).is_some() && c.outside());
    }
    /// The same with all that it does by itself.
    #[test]
    fn whatever_it_was_about_it_does_later() {
        for seed in 1..6 {
            for urge in [Urge::Wash, Urge::Play, Urge::Stroll, Urge::Beg(Wish::Eat)] {
                let (mut c, w) = cat(seed);
                c.needs.fur = 1.0;
                (c.itch, c.alone, c.bored, c.shyness, c.mischief) = (1e9, 1e9, 1e9, 1e9, 1e9);
                match urge {
                    Urge::Wash => c.itch = 0.0,
                    Urge::Play => c.alone = 0.0,
                    Urge::Stroll => c.bored = 0.0,
                    _ => (c.needs.full, c.care.asks) = (0.3, 0.0),
                }
                assert!(until(&mut c, &w, &HERE, 60.0, |c| c.urge == Some(urge)).is_some(), "{seed} {urge:?}");
                // In the middle of a leap a click does nothing.
                assert!(until(&mut c, &w, &HERE, 5.0, |c| c.t > 0.3 && c.body == Body::Rest && c.urge.is_some()).is_some());
                c.poke();
                assert_eq!(c.urge, None, "{seed} {urge:?} {:?} {:?}", c.body, c.act);
                assert!(until(&mut c, &w, &HERE, 40.0, |c| c.urge == Some(urge)).is_some(), "{seed} {urge:?}: forgotten");
                // Left alone it comes to an end, and does not begin again.
                assert!(until(&mut c, &w, &HERE, 90.0, |c| c.urge.is_none()).is_some(), "{seed} {urge:?}");
                assert!(urge == Urge::Stroll || until(&mut c, &w, &HERE, 20.0, |c| c.urge == Some(urge)).is_none(), "{seed} {urge:?}: again");
            }
        }
    }
    /// Picked up, sung to sleep, or the room opens: what it carried is still to be found.
    #[test]
    fn what_it_carried_is_not_lost() {
        let hand = Sense { pointer: (1500.0, 500.0), ..HERE };
        for how in 0..3 {
            let (mut c, w) = cat(6);
            c.care.due = Some(3);
            c.goes_out();
            assert!(until(&mut c, &w, &hand, 80.0, |c| matches!(c.care.errand, Some(Errand::Brings(..)))).is_some());
            until(&mut c, &w, &hand, 0.4, |_| false);
            assert!(c.care.load.is_some());
            match how {
                0 => c.grab(),
                1 => c.lull(),
                _ => {
                    let was = c.clone();
                    c = Cat::new(&w, &H, 9);
                    c.carry_on(was);
                }
            }
            assert_eq!((c.care.load, c.care.due, c.care.laid), (None, Some(3), None), "{how}");
        }
        // With a toy it has no time for that. They lie where it was.
        let (mut c, w) = cat(6);
        c.care.due = Some(3);
        c.goes_out();
        until(&mut c, &w, &hand, 80.0, |c| matches!(c.care.errand, Some(Errand::Brings(..))));
        c.toss(Toy::Yarn, &w, &H);
        assert!(until(&mut c, &w, &hand, 3.0, |c| c.care.laid.is_some()).is_some());
    }
    #[test]
    fn it_warms_to_you_once_for_every_level() {
        let (mut c, _) = cat(2);
        // An old friend gets nothing for what has been.
        c.mind.bond = crate::bond::Bond::of(65.0);
        assert_eq!(c.warms(), 0);
        c.mind.bond = crate::bond::Bond::of(81.0);
        assert_eq!((c.warms(), c.warms()), (1, 0));
        c.mind.bond = crate::bond::Bond::of(30.0);
        assert_eq!(c.warms(), 0);
        // Not even after a night without power.
        let (mut d, _) = cat(3);
        d.read_care(&c.write_care());
        d.mind.bond = crate::bond::Bond::of(81.0);
        assert_eq!(d.warms(), 0);
        d.mind.bond = crate::bond::Bond::of(100.0);
        assert_eq!(d.warms(), 1);
    }
    #[test]
    fn with_worries_it_looks_for_nothing() {
        let (mut c, w) = cat(2);
        assert_eq!(c.zeal(), 0.75);
        c.mind.bond = crate::bond::Bond::of(70.0);
        assert_eq!(c.zeal(), 1.25);
        // To be agile helps, but not against worries.
        c.needs.agile = 1.0;
        assert_eq!(c.zeal(), 1.25 * FASTER);
        c.needs.full = 0.0;
        assert_eq!(c.zeal(), 0.0);
        (c.needs.full, c.needs.wet) = (1.0, 0.02);
        assert_eq!(c.zeal(), 0.0);
        (c.needs.wet, c.temper.cross) = (1.0, 0.9);
        assert_eq!(c.zeal(), 0.0);
        c.temper.cross = 0.0;
        c.lull();
        until(&mut c, &w, &HERE, 20.0, |_| false);
        assert!(c.deep() && c.zeal() > 1.25, "{}", c.zeal());
        c.needs.full = 0.0;
        assert!(c.deep() && c.zeal() == 0.0);
    }
    /// Whatever waits to be brought, and wherever it was when you sent it to bed: it lies there until you wake it, and then it brings all of it at once.
    #[test]
    fn fast_asleep_it_fetches_nothing() {
        let hand = Sense { pointer: (900.0, 500.0), ..HERE };
        let h = Habits { guests: true, ..H };
        for seed in 1..10 {
            let (mut c, w) = cat(seed);
            let mut p = crate::purse::Purse::default();
            p.cheer(1);
            c.care.due = p.due();
            match seed % 3 {
                0 => {}
                1 => c.goes_out(),
                _ => {
                    c.goes_out();
                    assert!(until(&mut c, &w, &hand, 80.0, |c| if seed % 2 == 0 { c.outside() } else { c.care.load.is_some() }).is_some());
                }
            }
            c.lull();
            assert!(until(&mut c, &w, &hand, 60.0, |c| c.deep() && !c.beds).is_some(), "{seed}");
            let x = c.x;
            for _ in 0..2 * 3600 * 20 + 1200 {
                p.live(0.05, c.zeal(), c.deep());
                c.care.due = p.due();
                c.step(0.05, &w, &h, &hand);
                assert!(c.deep() && c.act == Act::Sleep && c.x == x && c.care.laid.is_none() && c.guest.is_none(), "{seed} {:?} {}", c.act, c.x - x);
            }
            let all = p.due().unwrap();
            assert!(all >= 3 * crate::clock::PILE, "{all}");
            c.poke();
            let mut fed = None;
            for _ in 0..600 * 20 {
                (c.needs.full, c.needs.wet) = (0.9, 0.9);
                c.step(0.05, &w, &H, &hand);
                fed = c.care.laid.take();
                if fed.is_some() {
                    break;
                }
            }
            assert_eq!(fed.map(|f| f.1), Some(all), "{seed} {:?}", c.act);
        }
    }
    /// Some hours with cats that are looked after, by somebody who picks up what they bring. It is as much as it should be,
    /// and being good to them does not make it more.
    #[test]
    fn so_many_coins_an_hour() {
        let hand = Sense { pointer: (900.0, 500.0), ..HERE };
        let many: Vec<_> = [(1, 25.0, 4.5), (2, 50.0, 6.0), (3, 70.0, 7.5)]
            .into_iter()
            .map(|(seed, points, much)| {
                std::thread::spawn(move || {
                    let (mut c, w) = cat(seed);
                    let mut p = crate::purse::Purse::default();
                    // Only what it finds. The piles for the time together are the same for all.
                    let mut few = 0;
                    let n = |x: f32| match seed {
                        1 => -x,
                        2 => 0.0,
                        _ => x,
                    };
                    c.mind.nature = crate::mind::Nature { lazy: n(-0.6), playful: n(0.5), fond: n(0.6), nosy: n(0.4) };
                    let hours = 5;
                    for i in 0..hours * 3600 * 20 {
                        c.mind.bond = crate::bond::Bond::of(points);
                        (c.needs.full, c.needs.wet, c.needs.fur) = (0.9, 0.9, 1.0);
                        p.live(0.05, c.zeal(), c.deep());
                        p.cheer(c.warms());
                        c.care.due = p.due();
                        if i % 200 == 0 {
                            c.comb(1.0, &H);
                            c.brush(1.0, &H);
                        }
                        c.step(0.05, &w, &H, &hand);
                        if let Some((x, n)) = c.care.laid.take() {
                            p.lay(x / w.right, n, &[]);
                            few += p.pick(0).filter(|p| p.n == FEW).map_or(0, |p| p.n);
                        }
                    }
                    (few as f32 / hours as f32, much)
                })
            })
            .collect();
        for t in many {
            let (got, much) = t.join().unwrap();
            println!("{got} of {much}");
            assert!((got / much - 1.0).abs() < 0.15, "{got} of {much}");
        }
    }
    /// It asks a few times, with a long while in between, then it gives up. And not at all if nobody is there.
    #[test]
    fn it_asks_now_and_then_and_not_the_wall() {
        for (idle, some) in [(1.0, true), (90.0, false)] {
            let (mut c, w) = cat(4);
            c.care.asks = 0.0;
            let (mut asked, mut was) = (vec![], None);
            for i in 0..(50 * 60 * 20) {
                (c.needs.full, c.needs.wet) = (0.3, 0.9);
                c.step(1.0 / 20.0, &w, &H, &Sense { idle, ..HERE });
                if c.care.asking.is_some() && was.is_none() {
                    asked.push(i as f32 / 20.0);
                }
                was = c.care.asking;
            }
            assert_eq!(!asked.is_empty(), some, "{asked:?}");
            assert!(asked.len() <= 6 && asked.windows(2).all(|a| a[1] - a[0] >= ASKS - 1.0), "{asked:?}");
        }
    }
    /// Hungry or thirsty, it cries, and it shows the same one picture, also between the times it asks. Never both in one bubble.
    #[test]
    fn hunger_and_thirst_are_a_cry_and_one_picture() {
        let cry = |s: usize| matches!(words::WORDS[s], words::Word::Noise(..));
        for (full, wet, word) in [(0.3, 0.9, words::HUNGRY), (0.9, 0.2, words::THIRSTY), (0.1, 0.3, words::HUNGRY), (0.3, 0.1, words::THIRSTY)] {
            for seed in 1..12 {
                let (mut c, w) = cat(seed);
                (c.needs.full, c.needs.wet) = (full, wet);
                let of = if word == words::HUNGRY { Wish::Eat } else { Wish::Drink };
                assert!(c.needs_you(of), "{full} {wet}");
                c.says = None;
                c.beg(of);
                let mut said = vec![];
                until(&mut c, &w, &HERE, 9.0, |c| {
                    said.extend(c.says.map(|s| s.0));
                    false
                });
                assert!(said.contains(&word) && said.iter().all(|s| *s == word || cry(*s)), "{word} {seed}: {said:?}");
                assert!(said.iter().any(|s| cry(*s)), "{word} {seed}: {said:?}");
                // It no longer asks. Whatever it calls means that all the same.
                c.care.asking = None;
                (c.needs.full, c.needs.wet) = (full, wet);
                let mut says = |a| {
                    c.speak(a);
                    c.says.unwrap().0
                };
                assert_eq!(says(Act::Plead), word);
                assert!(cry(says(Act::Meow)));
                assert_eq!(says(Act::Meow), word);
                assert!(cry(says(Act::Meow)));
                // And once it has had enough it is a cat like any other.
                (c.needs.full, c.needs.wet) = (1.0, 1.0);
                for _ in 0..4 {
                    c.speak(Act::Meow);
                    assert!(c.says.is_some_and(|s| cry(s.0)));
                }
            }
        }
    }
    /// The same life makes some breeds fatter than others, and old and lazy cats fatter than young and lively ones.
    #[test]
    fn who_gets_fat_is_a_matter_of_breed_age_and_character() {
        let burns = |breed: &str, months: f64, lazy: f32| {
            let (mut c, _) = cat(3);
            c.care.born = crate::body::born(breed);
            c.diary.months = months;
            c.mind.nature.lazy = lazy;
            c.build().burns
        };
        let plain = burns("moggy", 36.0, 0.0);
        assert!((plain - 1.0).abs() < 1e-4);
        assert!(burns("persian", 36.0, 0.0) < plain && burns("british", 36.0, 0.0) < plain && burns("sphynx", 36.0, 0.0) > plain && burns("bengal", 36.0, 0.0) > plain);
        assert!(burns("moggy", 100.0, 0.0) < plain && burns("moggy", 36.0, 1.0) < plain && burns("moggy", 36.0, -1.0) > plain);
        // A kitten grows of it, and the less so the older it gets.
        assert!([1.0, 3.0, 6.0, 12.0, 60.0].map(|m| burns("moggy", m, 0.0)).windows(2).all(|b| b[1] < b[0]));
    }
    #[test]
    fn many_portions_too_many_show_and_running_takes_them_off() {
        let (mut c, w) = cat(6);
        for _ in 0..10 {
            c.needs.full = c.needs.full.min(1.4);
            c.needs.eat(Food::Mix, 1.0);
        }
        let fat = c.needs.looks();
        assert!(fat > 2.3, "{fat}");
        until(&mut c, &w, &HERE, 1.0, |_| false);
        (0..(1.5 * RUNS_OFF) as u32).for_each(|_| c.digest(1.0, true));
        assert!(c.needs.looks() < fat - 0.5 && c.needs.looks().round() == 2.0, "{fat} {}", c.needs.looks());
    }
    /// Teasing makes it cross. It does not cost what it thinks of you, and it passes.
    #[test]
    fn teasing_costs_no_affection_and_passes() {
        let (mut c, w) = cat(9);
        let was = c.mind.bond.points();
        for _ in 0..6 {
            c.temper.anger(0.3);
            until(&mut c, &w, &HERE, 3.0, |_| false);
        }
        assert!(c.temper.moody() && c.mind.bond.points() >= was);
        assert!(until(&mut c, &w, &HERE, 200.0, |c| !c.temper.moody()).is_some());
        assert!(c.mind.bond.points() >= was);
    }
    #[test]
    fn it_is_the_same_cat_afterwards() {
        let (mut c, w) = cat(2);
        c.needs.shape = 3.2;
        c.temper.anger(0.4);
        let mut back = Cat::new(&w, &H, 1);
        back.read_care(&c.write_care());
        assert_eq!(back.write_care(), c.write_care());
        // What an older one has written, and nonsense.
        back.read_care("heaps = 900\ngut = 1.2\ncoming = 0.5\ncross = NaN\nglad\nfull = x");
        assert_eq!(back.write_care(), c.write_care());
    }
    #[test]
    fn it_looks_at_you_when_it_asks_and_along_the_bar_when_it_walks() {
        let (mut c, w) = cat(7);
        c.beg(Wish::Eat);
        until(&mut c, &w, &HERE, 3.0, |_| false);
        assert!(c.face.abs() < 0.1, "{}", c.face);
        c.needs.full = 0.1;
        bowl(&mut c, &w, Food::Pate);
        until(&mut c, &w, &HERE, 30.0, |c| c.act == Act::Eat);
        until(&mut c, &w, &HERE, 1.0, |_| false);
        assert!(c.face.abs() > 0.9, "{}", c.face);
    }
}
