//! What it is tired of, what it would rather have, and what it has got used to.
//!
//! Nothing stays new. A toy wears off while it plays with it, all toys together wear off when there is too much of them, and both come
//! back while they are out of sight, sooner if there is something else meanwhile. The same goes for a dish, a visitor and a fright.
//! And it remembers: when there is something to eat here, where the bowl stands, and in which places it was well off.
use crate::guests::Kind;
use crate::life::Dice;
use crate::mind::Nature;
use crate::pantry::Food;
use crate::toys::Toy;

const MINUTE: f32 = 60.0;
/// Something it has not seen for a long time is even better than new.
const NEW: f32 = -0.25;
/// Seconds of playing with one toy, and with any of them, until it has had all it can take.
const WEARS: f32 = 170.0;
const FILLS: f32 = 420.0;
/// Half of that is gone after so long.
const TOY_BACK: f32 = 14.0 * MINUTE;
/// The same one every day is no surprise any more, however long the break was. That comes slowly, and goes slowly.
const STALES: f32 = 1200.0;
const STALE_BACK: f32 = 120.0 * MINUTE;
const FILL_BACK: f32 = 8.0 * MINUTE;
// Meals are hours apart.
const DISH_BACK: f32 = 240.0 * MINUTE;
const GUEST_BACK: f32 = 15.0 * MINUTE;
const POINTER_BACK: f32 = 8.0 * MINUTE;
const SORE_BACK: f32 = 12.0 * MINUTE;
const FEAR_BACK: f32 = 40.0 * MINUTE;
const HOME_BACK: f32 = 180.0 * MINUTE;
/// From here on it plays with all it has. Below `BORED` it does not even get up, and it takes `AGAIN` to change its mind.
pub const KEEN: f32 = 0.45;
pub const BORED: f32 = 0.15;
pub const AGAIN: f32 = 0.35;
/// The screen from left to right, in so many pieces.
const PLACES: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Whims {
    /// How tired it is of each toy, from `NEW` to 1, and how much more or less it cares for it than it was born to.
    worn: [f32; Toy::ALL.len()],
    warmth: [f32; Toy::ALL.len()],
    stale: [f32; Toy::ALL.len()],
    /// The same for playing at all, from 0 to 1, and for how many seconds it has not played with you.
    pub fill: f32,
    pub since: f32,
    /// Running after the pointer.
    pointer: f32,
    /// How rough your hands were lately, from 0 to 1.
    pub sore: f32,
    /// How well it knows that a cucumber is only a vegetable.
    knows: f32,
    dishes: [f32; Food::ALL.len()],
    guests: [f32; Kind::ALL.len()],
    /// How likely there is something to eat at every hour, from 0 to 1.
    meals: [f32; 24],
    /// Whether asking helps, from -1 to 1.
    begs: f32,
    /// Where the bowl was the last time, from 0 at the left of the screen to 1.
    pub bowl: Option<f32>,
    /// How well off it was in every place, from -1 to 1.
    home: [f32; PLACES],
}
impl Default for Whims {
    fn default() -> Whims {
        Whims {
            worn: [NEW; Toy::ALL.len()],
            warmth: [0.0; Toy::ALL.len()],
            stale: [0.0; Toy::ALL.len()],
            fill: 0.0,
            since: 0.0,
            pointer: 0.0,
            sore: 0.0,
            knows: 0.0,
            dishes: [0.0; Food::ALL.len()],
            guests: [0.0; Kind::ALL.len()],
            meals: [0.0; 24],
            begs: 0.0,
            bowl: None,
            home: [0.0; PLACES],
        }
    }
}

fn fade(v: &mut f32, dt: f32, half: f32) {
    *v *= 0.5f32.powf(dt / half);
}
fn nudge(v: &mut f32, by: f32) {
    *v = (*v + by * if by > 0.0 { 1.0 - *v } else { 1.0 + *v }).clamp(-1.0, 1.0);
}
fn place(at: f32) -> usize {
    ((at.clamp(0.0, 1.0) * PLACES as f32) as usize).min(PLACES - 1)
}
/// How much it was born to care for this toy, from -1 to 1. It follows from its nature, so there is no need to write it down.
fn born(n: Nature, t: Toy) -> f32 {
    if n == Nature::default() {
        return 0.0;
    }
    let seed = [n.lazy, n.playful, n.fond, n.nosy].iter().fold(7u64, |s, v| s.wrapping_mul(31).wrapping_add(((v + 1.0) * 1000.0).round() as u64));
    let mut dice = Dice::new(seed.wrapping_mul(97) + t as u64 * 7919);
    (0..8).for_each(|_| _ = dice.roll());
    let tilt = match t {
        Toy::Mouse => 0.3 * n.playful,
        Toy::Laser => 0.2 * n.playful - 0.2 * n.lazy,
        Toy::Feather => 0.25 * n.nosy,
        Toy::Fish => 0.3 * n.lazy,
        _ => 0.0,
    };
    (dice.between(-0.7, 0.7) + tilt).clamp(-1.0, 1.0)
}

impl Whims {
    /// `out`: the toy that it plays with right now. The others get interesting again all the sooner.
    pub fn live(&mut self, dt: f32, out: Option<Toy>, n: Nature) {
        let sooner = 1.0 + 0.3 * n.nosy;
        for (_, w) in self.worn.iter_mut().enumerate().filter(|w| out.is_none_or(|t| t as usize != w.0)) {
            let half = TOY_BACK / sooner / if out.is_some() { 2.5 } else { 1.0 };
            *w = NEW + (*w - NEW) * 0.5f32.powf(dt / half);
        }
        self.stale.iter_mut().for_each(|s| fade(s, dt, STALE_BACK));
        if out.is_none() {
            fade(&mut self.fill, dt, FILL_BACK);
            self.since += dt;
        }
        fade(&mut self.pointer, dt, POINTER_BACK);
        fade(&mut self.sore, dt, SORE_BACK);
        fade(&mut self.knows, dt, FEAR_BACK);
        self.dishes.iter_mut().for_each(|d| fade(d, dt, DISH_BACK));
        self.guests.iter_mut().for_each(|g| fade(g, dt, GUEST_BACK));
        self.home.iter_mut().for_each(|p| fade(p, dt, HOME_BACK));
    }

    // Toys.

    /// It plays with it. `much` is 1 when it does so with all it has. In your hand it stays interesting for longer.
    pub fn play(&mut self, t: Toy, dt: f32, much: f32, with_you: bool, n: Nature) {
        let quick = much * if with_you { 0.7 } else { 1.0 };
        let w = &mut self.worn[t as usize];
        // Curious cats are through with it sooner, playful ones later.
        *w = (*w + dt * quick * (1.0 + 0.3 * n.nosy) * (1.0 - 0.3 * n.playful) / WEARS).min(1.0);
        let s = &mut self.stale[t as usize];
        *s = (*s + dt * quick / STALES).min(1.0);
        self.fill = (self.fill + dt * quick * (1.0 + 0.4 * n.lazy) * (1.0 - 0.4 * n.playful) / FILLS).min(1.0);
        self.since = 0.0;
    }
    /// It has eaten this one up. The next is not half as good.
    pub fn snack(&mut self) {
        let w = &mut self.worn[Toy::Fish as usize];
        *w = (*w + 0.35).min(1.0);
    }
    pub fn likes(&self, t: Toy, n: Nature) -> f32 {
        (born(n, t) + self.warmth[t as usize]).clamp(-1.0, 1.0)
    }
    /// How much it cares for this toy now, as far as the toy goes: 1 is all it has, and 0 is nothing.
    pub fn draws(&self, t: Toy, n: Nature) -> f32 {
        // Something to eat is not a game.
        let full = if t == Toy::Fish { 0.0 } else { self.fill };
        0.85 + 0.25 * self.likes(t, n) - self.worn[t as usize] - 0.5 * self.stale[t as usize] - 0.75 * full
    }
    /// The one that it would like best. A fish is no toy, and that green thing even less.
    pub fn best(&self, n: Nature, but: Option<Toy>) -> Toy {
        let all = Toy::ALL.into_iter().filter(|t| !matches!(t, Toy::Fish | Toy::Cucumber) && Some(*t) != but);
        all.max_by(|a, b| self.draws(*a, n).total_cmp(&self.draws(*b, n))).unwrap_or(Toy::Yarn)
    }
    /// It was fun with this one, or it was not.
    pub fn warm(&mut self, t: Toy, by: f32) {
        let w = &mut self.warmth[t as usize];
        nudge(w, by);
        *w = w.clamp(-0.6, 0.6);
    }

    // Other things that wear off.

    pub fn after_pointer(&mut self) {
        self.pointer = (self.pointer + 0.22).min(1.0);
    }
    /// 1 is as tempting as ever.
    pub fn pointer(&self) -> f32 {
        1.0 - 0.9 * self.pointer
    }
    pub fn hurt(&mut self, much: f32) {
        self.sore += much * (1.0 - self.sore);
    }
    /// You make up for it.
    pub fn soothe(&mut self, much: f32) {
        self.sore = (self.sore - much).max(0.0);
    }
    /// Another cucumber. Tells how many frights it is ahead of the first one.
    pub fn cucumber(&mut self) -> u32 {
        let knew = self.knows;
        self.knows = (self.knows + 1.2).min(4.0);
        knew as u32
    }
    /// How new such a visitor is, from 0 to 1.
    pub fn curious(&self, k: Kind) -> f32 {
        1.0 - self.guests[k as usize]
    }
    pub fn met(&mut self, k: Kind) {
        let g = &mut self.guests[k as usize];
        *g += 0.35 * (1.0 - *g);
    }
    /// It ate so much of a portion of this.
    pub fn ate(&mut self, f: Food, part: f32) {
        for (i, d) in self.dishes.iter_mut().enumerate() {
            *d = if i == f as usize { (*d + 0.28 * part).min(1.0) } else { *d * (1.0 - 0.5 * part) };
        }
    }
    /// The same dish again and again: 1 is more than enough of it.
    pub fn dull(&self, f: Food) -> f32 {
        // Nobody gets tired of what there is nothing else for.
        self.dishes.get(f as usize).copied().unwrap_or(0.0)
    }

    // What it has learned about you.

    /// There was a meal at this hour, and it was hungry.
    pub fn fed(&mut self, hour: usize) {
        for (h, m) in self.meals.iter_mut().enumerate() {
            // What does not happen any more is forgotten.
            *m = if h == hour % 24 { *m + 0.3 * (1.0 - *m) } else { *m * 0.99 };
        }
    }
    /// How surely it counts on a meal now, from 0 to 1. Once is not a habit.
    pub fn due(&self, hour: usize) -> f32 {
        ((self.meals[hour % 24] - 0.4) / 0.5).clamp(0.0, 1.0)
    }
    /// It asked for something, and got it, or did not.
    pub fn asked(&mut self, got: bool) {
        nudge(&mut self.begs, if got { 0.15 } else { -0.2 });
    }
    /// How long it waits until it asks again. 1 for a cat that has learned nothing yet.
    pub fn waits(&self) -> f32 {
        1.0 - 0.4 * self.begs
    }
    /// It was well off there, or not at all.
    pub fn felt(&mut self, at: f32, by: f32) {
        nudge(&mut self.home[place(at)], by);
    }
    pub fn homely(&self, at: f32) -> f32 {
        self.home[place(at)]
    }

    // In the file of its mind.

    pub fn write(&self) -> String {
        let mut to = format!(
            "full of games = {:.3}\nlast game = {:.0}\npointer = {:.3}\nsore = {:.3}\nknows cucumbers = {:.3}\nbegs = {:.3}\n",
            self.fill, self.since, self.pointer, self.sore, self.knows, self.begs
        );
        if let Some(b) = self.bowl {
            to += &format!("bowl at = {b:.3}\n");
        }
        let mut list = |what: &str, all: Vec<(String, f32)>| all.iter().filter(|a| a.1.abs() > 0.005).for_each(|(n, v)| to += &format!("{what} {n} = {v:.3}\n"));
        let toys = |of: &[f32]| Toy::ALL.iter().zip(of).map(|(t, v)| (format!("{t:?}"), *v)).collect();
        list("tired of", toys(&self.worn));
        list("warms to", toys(&self.warmth));
        list("used to", toys(&self.stale));
        list("sick of", Food::ALL.iter().zip(&self.dishes).map(|(f, v)| (f.id().into(), *v)).collect());
        list("met", Kind::ALL.iter().zip(&self.guests).map(|(k, v)| (format!("{k:?}"), *v)).collect());
        list("meal", self.meals.iter().enumerate().map(|(i, v)| (i.to_string(), *v)).collect());
        list("place", self.home.iter().enumerate().map(|(i, v)| (i.to_string(), *v)).collect());
        to
    }
    /// A line of the file. False if it is about something else.
    pub fn read(&mut self, k: &str, v: &str) -> bool {
        let v = v.parse::<f32>().ok().filter(|v| v.is_finite());
        let of = |to: Option<&mut f32>, from: f32| {
            if let (Some(to), Some(v)) = (to, v) {
                *to = v.clamp(from, 1.0);
            }
            true
        };
        match k {
            "full of games" => return of(Some(&mut self.fill), 0.0),
            "pointer" => return of(Some(&mut self.pointer), 0.0),
            "sore" => return of(Some(&mut self.sore), 0.0),
            "begs" => return of(Some(&mut self.begs), -1.0),
            "last game" => {
                self.since = v.unwrap_or(0.0).max(0.0);
                return true;
            }
            "knows cucumbers" => {
                self.knows = v.unwrap_or(0.0).clamp(0.0, 4.0);
                return true;
            }
            "bowl at" => {
                self.bowl = v.map(|v| v.clamp(0.0, 1.0));
                return true;
            }
            _ => {}
        }
        let toy = |n: &str| Toy::ALL.iter().position(|t| format!("{t:?}") == n);
        for (what, from) in [("tired of ", NEW), ("warms to ", -0.6), ("used to ", 0.0), ("sick of ", 0.0), ("met ", 0.0), ("meal ", 0.0), ("place ", -1.0)] {
            let Some(n) = k.strip_prefix(what) else { continue };
            let to = match what {
                "tired of " => toy(n).map(|i| &mut self.worn[i]),
                "warms to " => toy(n).map(|i| &mut self.warmth[i]),
                "used to " => toy(n).map(|i| &mut self.stale[i]),
                "sick of " => Food::ALL.iter().position(|f| f.id() == n).map(|i| &mut self.dishes[i]),
                "met " => Kind::ALL.iter().position(|k| format!("{k:?}") == n).map(|i| &mut self.guests[i]),
                "meal " => n.parse::<usize>().ok().and_then(|i| self.meals.get_mut(i)),
                _ => n.parse::<usize>().ok().and_then(|i| self.home.get_mut(i)),
            };
            return of(to, from);
        }
        false
    }
    /// In words, for `catio --mind`.
    pub fn tell(&self, n: Nature) -> String {
        let toys = Toy::ALL.into_iter().filter(|t| *t != Toy::Cucumber);
        let toys: Vec<String> = toys.map(|t| format!("{} {:.0}%", t.name(false).to_lowercase(), self.draws(t, n).clamp(0.0, 1.0) * 100.0)).collect();
        let meals: Vec<String> = (0..24).filter(|h| self.due(*h) > 0.0).map(|h| format!("{h}:00")).collect();
        format!("Would play: {}\nMeals at:  {}", toys.join(", "), if meals.is_empty() { "no habit yet".into() } else { meals.join(", ") })
    }
}

/// How lively a cat is at this hour: at dawn and in the evening it hunts, around noon it dozes. The night is taken care of elsewhere.
pub fn rhythm(hour: usize) -> f32 {
    match hour % 24 {
        5..=8 => 0.8,
        17..=21 => 1.0,
        11..=15 => -0.6,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: Nature = Nature { lazy: 0.0, playful: 0.0, fond: 0.0, nosy: 0.0 };
    /// Seconds of playing until it cares less than this.
    fn until(w: &mut Whims, t: Toy, below: f32, n: Nature) -> f32 {
        let mut s = 0.0;
        while w.draws(t, n) > below {
            w.live(1.0, Some(t), n);
            w.play(t, 1.0, 1.0, false, n);
            s += 1.0;
            assert!(s < 3000.0);
        }
        s
    }

    #[test]
    fn a_toy_wears_off_and_comes_back() {
        let mut w = Whims::default();
        let keen = until(&mut w, Toy::Yarn, KEEN, N);
        let all = keen + until(&mut w, Toy::Yarn, BORED, N);
        assert!((60.0..150.0).contains(&keen) && (100.0..240.0).contains(&all), "{keen} {all}");
        // Too soon, and later.
        (0..60).for_each(|_| w.live(1.0, None, N));
        assert!(w.draws(Toy::Yarn, N) < AGAIN);
        (0..40).for_each(|_| w.live(60.0, None, N));
        assert!(w.draws(Toy::Yarn, N) > 0.9);
    }
    #[test]
    fn another_toy_is_fun_when_this_one_is_not() {
        let mut w = Whims::default();
        until(&mut w, Toy::Yarn, BORED, N);
        assert!(w.draws(Toy::Mouse, N) > KEEN && w.best(N, None) != Toy::Yarn);
        // Changing them all the time it plays far longer than with one, but not for ever.
        let one = until(&mut Whims::default(), Toy::Yarn, BORED, N);
        let (mut w, mut all) = (Whims::default(), 0.0);
        loop {
            let t = w.best(N, None);
            if w.draws(t, N) <= BORED {
                break;
            }
            for _ in 0..30 {
                w.live(1.0, Some(t), N);
                w.play(t, 1.0, 1.0, false, N);
            }
            all += 30.0;
            assert!(all < 3000.0);
        }
        assert!(all > 2.0 * one, "{all} {one}");
    }
    #[test]
    fn one_cat_is_not_like_the_other() {
        let playful = Nature { playful: 0.9, ..N };
        let nosy = Nature { nosy: 0.9, ..N };
        let of = |n: Nature| {
            // As if it cared for all of them alike.
            let mut w = Whims::default();
            (0..60).for_each(|_| w.play(Toy::Yarn, 1.0, 1.0, false, n));
            w.worn[0]
        };
        assert!(of(playful) < of(N) && of(N) < of(nosy));
        let likes = |n: Nature| Toy::ALL.map(|t| born(n, t));
        let (a, b) = (likes(Nature { lazy: 0.31, playful: -0.2, fond: 0.5, nosy: 0.1 }), likes(Nature { lazy: -0.4, playful: 0.6, fond: 0.0, nosy: -0.3 }));
        assert!(a != b && a.iter().chain(&b).all(|v| v.abs() <= 1.0) && likes(N) == [0.0; 6]);
    }
    #[test]
    fn it_gets_used_to_things() {
        let mut w = Whims::default();
        assert_eq!([w.cucumber(), w.cucumber(), w.cucumber()], [0, 1, 2]);
        (0..6).for_each(|_| w.met(Kind::Mouse));
        (0..5).for_each(|_| w.after_pointer());
        assert!(w.curious(Kind::Mouse) < 0.2 && w.curious(Kind::Bird) == 1.0 && w.pointer() < 0.2);
        (0..5).for_each(|_| w.ate(Food::Tuna, 1.0));
        assert!(w.dull(Food::Tuna) > 0.9);
        w.ate(Food::Kibble, 1.0);
        assert!(w.dull(Food::Tuna) < 0.6);
        (0..9).for_each(|_| w.ate(Food::Milk, 1.0));
        assert!(w.dull(Food::Milk) == 0.0 && w.dull(Food::Tuna) < 0.01);
        (0..300).for_each(|_| w.live(60.0, None, N));
        assert!(w.cucumber() == 0 && w.curious(Kind::Mouse) > 0.95 && w.pointer() > 0.95);
    }
    #[test]
    fn it_learns_your_hours_and_whether_asking_helps() {
        let mut w = Whims::default();
        w.fed(18);
        assert_eq!(w.due(18), 0.0);
        (0..5).for_each(|_| w.fed(18));
        assert!(w.due(18) > 0.8 && w.due(9) == 0.0);
        (0..60).for_each(|_| w.fed(9));
        assert!(w.due(9) == 1.0 && w.due(18) < 0.2);
        (0..5).for_each(|_| w.asked(true));
        assert!(w.waits() < 0.85);
        (0..9).for_each(|_| w.asked(false));
        assert!(w.waits() > 1.1);
    }
    #[test]
    fn what_is_written_is_read() {
        let mut w = Whims::default();
        w.play(Toy::Mouse, 70.0, 1.0, false, N);
        w.warm(Toy::Laser, -0.2);
        w.ate(Food::Salmon, 1.0);
        w.met(Kind::Ladybug);
        (0..3).for_each(|_| w.fed(7));
        w.felt(0.9, -0.4);
        w.cucumber();
        w.asked(true);
        w.bowl = Some(0.4);
        let mut back = Whims::default();
        for (k, v) in w.write().lines().map(|l| l.split_once('=').unwrap()) {
            assert!(back.read(k.trim(), v.trim()), "{k}");
        }
        assert_eq!(back.write(), w.write());
        assert!(!back.read("lazy", "1") && back.read("tired of Dragon", "1") && back.read("meal 99", "1") && back.read("fill", "NaN") == false);
        back.read("full of games", "NaN");
        assert_eq!(back.write(), w.write());
    }
}
