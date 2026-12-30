//! What goes on in its head: what it needs, what it was born with, and what it has learned from you.
//!
//! No network and no model from elsewhere. It learns the way a cat does: whatever it did right before something nice happened it does
//! more often from then on, and what ended badly less often. All of it is a handful of numbers in a file that you can read.
use crate::bond::Bond;
use crate::clock::{DROWSY, SLEEPS, TIRES};
use crate::life::Dice;
use crate::pose::{Act, Pose};
use crate::skits::{on_all_fours, Step};
use crate::whims::{rhythm, Whims};
use std::collections::VecDeque;

const HOUR: f32 = 3600.0;
/// For so many seconds it still connects what it did with what came of it.
const RECALL: f32 = 12.0;
/// Nice things right after one another count as one.
const SAVOUR: f32 = 3.0;

/// Born with it, each from -1 to 1. It never changes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nature {
    pub lazy: f32,
    pub playful: f32,
    pub fond: f32,
    pub nosy: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mind {
    pub nature: Nature,
    /// How far it is from grown up: see `diary::youth`. That is written down there.
    pub young: f32,
    /// On how many days it was here with you, and the last of them. See `sys::today`.
    pub days: u32,
    pub day: u32,
    /// What it needs, from 0, not at all, to 1.
    pub sleepy: f32,
    pub restless: f32,
    pub lonely: f32,
    /// What it thinks of you.
    pub bond: Bond,
    /// What has paid off, from -1 to 1, one for each of `Act::ALL`.
    taste: Vec<f32>,
    /// How often you have time for it, for every hour of the day, from 0 to 1.
    hours: [f32; 24],
    /// Which hour it is.
    pub hour: usize,
    /// What it did of its own accord, and how long ago.
    lately: VecDeque<(Act, f32)>,
    savour: f32,
    /// What it is tired of, and what it has got used to.
    pub whims: Whims,
}

impl Default for Mind {
    /// Nothing special about it, and nothing learned yet.
    fn default() -> Mind {
        Mind {
            nature: Nature::default(),
            young: 0.0,
            days: 0,
            day: 0,
            sleepy: 0.2,
            restless: 0.5,
            lonely: 0.3,
            bond: Bond::default(),
            taste: vec![0.0; Act::ALL.len()],
            hours: [0.0; 24],
            hour: 0,
            lately: VecDeque::new(),
            savour: 0.0,
            whims: Whims::default(),
        }
    }
}

fn near(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}
/// What every scene is made of says nothing about it.
fn plain(a: Act) -> bool {
    matches!(a, Act::Sit | Act::Stand | Act::Purr | Act::Walk | Act::Run | Act::Sleep | Act::Dream | Act::Upside)
}
/// Up or down, but the closer to the end, the less.
fn nudge(v: &mut f32, by: f32) {
    let room = if by > 0.0 { 1.0 - *v } else { 1.0 + *v };
    *v = (*v + by * room).clamp(-1.0, 1.0);
}

impl Mind {
    /// A new cat, not like any other.
    pub fn born(seed: u64) -> Mind {
        let mut dice = Dice::new(seed);
        // The first few throws of a small seed are all alike.
        (0..8).for_each(|_| _ = dice.roll());
        // Mostly in the middle, now and then a real character.
        let mut trait_ = || dice.between(-1.0, 1.0) * 0.6 + dice.between(-1.0, 1.0) * 0.4;
        Mind { nature: Nature { lazy: trait_(), playful: trait_(), fond: trait_(), nosy: trait_() }, ..Mind::default() }
    }

    /// What it is like right now. Whatever a kitten was born with, it wants to play, to be with you, and to see everything.
    pub fn own(&self) -> Nature {
        let (n, k) = (self.nature, 0.6 * self.young);
        let more = |v: f32, to: f32| v + (to - v).max(0.0) * k;
        Nature { lazy: n.lazy, playful: more(n.playful, 1.0), fond: more(n.fond, 0.8), nosy: more(n.nosy, 0.9) }
    }

    // Time goes by.

    /// `wild`: it runs and leaps about. `here`: you are at the computer.
    pub fn live(&mut self, dt: f32, awake: bool, wild: bool, here: bool, night: bool) {
        let n = self.own();
        self.savour -= dt;
        self.lately.iter_mut().for_each(|l| l.1 += dt);
        self.lately.retain(|l| l.1 < RECALL);
        let lively = rhythm(self.hour);
        // Around noon and at night it is soon tired and sleeps for long, and in the morning and in the evening it is the other way round.
        let tired = if awake {
            (1.0 + n.lazy * 0.35 + self.young * 0.4) * if night { 1.4 } else { 1.0 } * (1.0 - 0.3 * lively) / TIRES + if wild { 1.0 / 900.0 } else { 0.0 }
        } else {
            -(1.0 - n.lazy * 0.15) * if night { 0.75 } else { 1.0 } * (1.0 + 0.3 * lively) / SLEEPS
        };
        self.sleepy = near(self.sleepy + dt * tired);
        self.restless = near(self.restless + dt * if wild { -1.0 / 30.0 } else { (1.0 + n.playful * 0.5) * (1.0 + 0.5 * lively) / 900.0 });
        // At the hours at which you usually have time it waits for you.
        let miss = (1.0 + n.fond * 0.5) * (0.6 + self.hours[self.hour % 24] * 1.6) / if here { 1800.0 } else { 2.0 * HOUR } * if awake { 1.0 } else { 0.4 };
        self.lonely = near(self.lonely + dt * miss);
    }
    /// Awake, but not for long any more.
    pub fn drowsy(&self) -> bool {
        self.sleepy >= DROWSY
    }
    /// Its lids get heavy. They close by and by, and then it pulls itself together, and its ears hang a little.
    pub fn droop(&self, p: &mut Pose, clock: f32) {
        let d = ((self.sleepy - DROWSY) / (1.0 - DROWSY)).clamp(0.0, 1.0);
        if d <= 0.0 || p.eye < 0.2 {
            return;
        }
        // Down for most of the time, and up again quickly.
        let wave = (clock / 5.2).fract();
        let down = (wave / 0.8).min((1.0 - wave) / 0.2);
        // To be seen from the first minute on, but it does not come at once.
        let heavy = (d * 8.0).min(1.0);
        p.eye = p.eye.min(1.0 - heavy * (0.35 + 0.2 * d + (0.25 + 0.15 * d) * down));
        p.ear_l = p.ear_l.max(0.22 * d);
        p.ear_r = p.ear_r.max(0.22 * d);
        p.wag *= 1.0 - 0.6 * d;
    }
    /// Fast asleep, for as long as you want it to be. That does it good, too.
    pub fn rests(&mut self, dt: f32) {
        self.sleepy = near(self.sleepy - dt / SLEEPS);
    }
    // What it learns.

    /// It does this, because it wants to.
    pub fn did(&mut self, a: Act) {
        if !plain(a) {
            self.lately.push_back((a, 0.0));
        }
    }
    fn learn(&mut self, much: f32) {
        for (a, ago) in &self.lately {
            nudge(&mut self.taste[*a as usize], much * (-ago / 5.0).exp());
        }
        // Each deed pays off once.
        self.lately.clear();
    }
    /// You are nice to it. `much` is 1 for a good stroke.
    pub fn joy(&mut self, much: f32) {
        self.lonely = near(self.lonely - much * 0.45);
        if self.savour > 0.0 {
            return;
        }
        self.savour = SAVOUR;
        nudge(&mut self.hours[self.hour % 24], much * 0.12);
        self.learn(much * 0.22);
    }
    /// And that was not nice. It learns from it, and is cross for a while, but it thinks no less of you.
    pub fn woe(&mut self, much: f32) {
        self.learn(-much * 0.22);
    }
    /// Seen while doing this, and told not to.
    pub fn scold(&mut self, a: Act) {
        nudge(&mut self.taste[a as usize], -0.3);
        self.lately.clear();
    }

    // What follows from it. Everything here is 1 for a cat without any character.

    /// How much more or less often it does this one than it would.
    pub fn fancy(&self, a: Act) -> f32 {
        (self.taste[a as usize] * 1.1).exp()
    }
    /// What it would do on its hind legs it mostly does on all fours, and that is what it remembers.
    fn feels(&self, a: Act) -> f32 {
        let (up, down) = (self.taste[a as usize], on_all_fours(a).map_or(0.0, |b| self.taste[b as usize]));
        if down.abs() > up.abs() {
            down
        } else {
            up
        }
    }
    /// The same for a scene. What it feels most strongly about decides.
    pub fn likes(&self, steps: &[Step]) -> f32 {
        let of = |s: &Step| match s {
            Step::Do(a, _) | Step::At(_, a, _) if !plain(*a) => self.feels(*a),
            _ => 0.0,
        };
        (steps.iter().map(of).fold(0.0f32, |m, t| if t.abs() > m.abs() { t } else { m }) * 1.1).exp()
    }
    /// How gladly it takes a nap for no reason at all. One that is wide awake does not.
    pub fn bed(&self) -> f32 {
        ((self.sleepy - 0.4) / 0.6).max(0.0) * (1.0 + self.nature.lazy * 0.4)
    }
    /// How quickly it gets tired of doing nothing.
    pub fn itchy(&self) -> f32 {
        0.75 + 0.5 * self.restless
    }
    /// How quickly it wants to see something else.
    pub fn roams(&self) -> f32 {
        (1.0 + self.own().nosy * 0.35) * (1.25 - 0.5 * self.sleepy)
    }
    /// How keen it is on things that move.
    pub fn keen(&self) -> f32 {
        (0.5 + self.restless) * (1.0 + self.own().playful * 0.4)
    }
    /// How long it lets you stroke it.
    pub fn patience(&self) -> f32 {
        (1.0 + self.bond.trust() * 0.5) * (1.0 + self.own().fond * 0.25)
    }
    /// It would like you to notice it.
    pub fn misses_you(&self) -> bool {
        self.bond.trust() > -0.25 && self.lonely > 0.72 - self.own().fond * 0.12
    }

    // What it keeps: one `name = value` a line, as in the settings.

    pub fn write(&self, now: u64) -> String {
        let n = self.nature;
        let mut to = format!(
            "seen = {now}\ndays = {}\nday = {}\nlazy = {:.3}\nplayful = {:.3}\nfond = {:.3}\nnosy = {:.3}\nsleepy = {:.3}\nrestless = {:.3}\nlonely = {:.3}\nbond = {:.3}\n",
            self.days,
            self.day,
            n.lazy,
            n.playful,
            n.fond,
            n.nosy,
            self.sleepy,
            self.restless,
            self.lonely,
            self.bond.points()
        );
        for (h, v) in self.hours.iter().enumerate().filter(|h| *h.1 > 0.005) {
            to += &format!("hour {h} = {v:.3}\n");
        }
        for (a, v) in Act::ALL.iter().zip(&self.taste).filter(|t| t.1.abs() > 0.005) {
            to += &format!("likes {a:?} = {v:.3}\n");
        }
        to + &self.whims.write()
    }
    /// `None` if this was never a mind. A line that makes no sense is passed over.
    /// However long the program was away, nothing went by for the cat.
    pub fn parse(text: &str) -> Option<Mind> {
        let mut m = Mind::default();
        let mut seen = false;
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            if k == "seen" {
                seen = v.parse::<u64>().is_ok();
                continue;
            }
            if let Some(n) = match k {
                "days" => Some(&mut m.days),
                "day" => Some(&mut m.day),
                _ => None,
            } {
                *n = v.parse().unwrap_or(0);
                continue;
            }
            if m.whims.read(k, v) {
                continue;
            }
            let Some(v) = v.parse::<f32>().ok().filter(|v| v.is_finite()) else { continue };
            let both = v.clamp(-1.0, 1.0);
            match k {
                "lazy" => m.nature.lazy = both,
                "playful" => m.nature.playful = both,
                "fond" => m.nature.fond = both,
                "nosy" => m.nature.nosy = both,
                "sleepy" => m.sleepy = near(v),
                "restless" => m.restless = near(v),
                "lonely" => m.lonely = near(v),
                // From before there were points. A file has one or the other.
                "trust" => m.bond = Bond::from_trust(both),
                "bond" => m.bond = Bond::of(v),
                _ => match k.split_once(' ') {
                    Some(("hour", h)) => {
                        if let Some(to) = h.parse::<usize>().ok().and_then(|h| m.hours.get_mut(h)) {
                            *to = near(v);
                        }
                    }
                    Some(("likes", a)) => {
                        if let Some(i) = Act::ALL.iter().position(|b| format!("{b:?}") == a) {
                            m.taste[i] = both;
                        }
                    }
                    _ => {}
                },
            }
        }
        seen.then_some(m)
    }

    /// It is here today. Every day counts once, and a day without it does not.
    pub fn dawn(&mut self, today: u32) {
        if today > self.day {
            (self.day, self.days) = (today, self.days + 1);
        }
    }
    /// In words, for `catio --mind`.
    pub fn tell(&self) -> String {
        let much = |v: f32, less: &'static str, more: &'static str| match v {
            v if v < -0.6 => format!("very {less}"),
            v if v < -0.2 => less.into(),
            v if v > 0.6 => format!("very {more}"),
            v if v > 0.2 => more.into(),
            _ => format!("neither {less} nor {more}"),
        };
        let n = self.nature;
        let mut by: Vec<(Act, f32)> = Act::ALL.iter().copied().zip(self.taste.iter().copied()).filter(|t| t.1.abs() > 0.03).collect();
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        let list = |of: Vec<String>| if of.is_empty() { "nothing yet".to_string() } else { of.join(", ") };
        let name = |t: &(Act, f32)| format!("{:?} {:+.0}%", t.0, (self.fancy(t.0) - 1.0) * 100.0);
        let mut hours: Vec<(usize, f32)> = self.hours.iter().copied().enumerate().filter(|h| h.1 > 0.05).collect();
        hours.sort_by(|a, b| b.1.total_cmp(&a.1));
        hours.truncate(4);
        hours.sort_by_key(|h| h.0);
        format!(
            "Born:      {}; {}; {}; {}\nNow:       sleepy {:.0}%, restless {:.0}%, misses you {:.0}%\nAffection: {:.0} of 100\nPays off:  {}\nDoes not:  {}\nYour time: {}\n{}",
            much(n.lazy, "lively", "lazy"),
            much(n.playful, "earnest", "playful"),
            much(n.fond, "aloof", "fond of company"),
            much(n.nosy, "settled", "curious"),
            self.sleepy * 100.0,
            self.restless * 100.0,
            self.lonely * 100.0,
            self.bond.points(),
            list(by.iter().filter(|t| t.1 > 0.0).take(6).map(name).collect()),
            list(by.iter().rev().filter(|t| t.1 < 0.0).take(6).map(name).collect()),
            list(hours.iter().map(|h| format!("{}:00", h.0)).collect()),
            self.whims.tell(n),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kitten_plays_more_and_is_soon_tired() {
        let (cat, kitten) = (Mind::default(), Mind { young: 1.0, ..Mind::default() });
        assert_eq!(cat.own(), cat.nature);
        assert!(kitten.keen() > 1.2 * cat.keen() && kitten.roams() > cat.roams() && kitten.patience() > cat.patience());
        let after = |mut m: Mind| {
            (0..200).for_each(|_| m.live(1.0, true, false, true, false));
            (m.sleepy, m.restless)
        };
        assert!(after(kitten.clone()).0 > after(cat.clone()).0 && after(kitten.clone()).1 > after(cat).1);
        // What it was born with stays, and nobody takes any of that away.
        let wild = Mind { nature: Nature { playful: 1.0, fond: 1.0, ..Nature::default() }, ..kitten };
        assert_eq!((wild.own().playful, wild.own().fond), (1.0, 1.0));
    }
    #[test]
    fn it_does_more_often_what_pays_off() {
        let mut m = Mind::default();
        for _ in 0..12 {
            m.did(Act::Wave);
            m.live(1.0, true, false, true, false);
            m.joy(1.0);
            m.live(20.0, true, false, true, false);
            m.did(Act::Meow);
            m.live(1.0, true, false, true, false);
            m.woe(1.0);
            m.live(20.0, true, false, true, false);
        }
        assert!(m.fancy(Act::Wave) > 1.8 && m.fancy(Act::Meow) < 0.6, "{} {}", m.fancy(Act::Wave), m.fancy(Act::Meow));
        assert!(m.likes(&[Step::Do(Act::Wave, 1.0), Step::Do(Act::Sit, 1.0)]) > 1.8);
        assert_eq!(m.fancy(Act::Dance), 1.0);
        // Cheering is waving, for a cat that stays on all fours.
        assert!(m.likes(&[Step::Do(Act::Cheer, 1.0)]) > 1.8);
    }
    #[test]
    fn only_days_together_count() {
        let mut m = Mind::default();
        for day in [10, 10, 11, 11, 20, 19, 20] {
            m.dawn(day);
        }
        assert_eq!(m.days, 3);
        let mut n = Mind::parse(&m.write(5)).unwrap();
        n.dawn(20);
        assert_eq!(n.days, 3);
    }
    #[test]
    fn what_was_long_ago_has_nothing_to_do_with_it() {
        let mut m = Mind::default();
        m.did(Act::Wave);
        m.live(RECALL + 1.0, true, false, true, false);
        m.joy(1.0);
        assert_eq!(m.fancy(Act::Wave), 1.0);
        // And one deed is not paid for twice.
        m.did(Act::Wave);
        m.live(SAVOUR, true, false, true, false);
        m.joy(1.0);
        let once = m.fancy(Act::Wave);
        m.live(SAVOUR + 0.1, true, false, true, false);
        m.joy(1.0);
        assert!(once > 1.0 && m.fancy(Act::Wave) == once);
    }
    #[test]
    fn nothing_leaves_its_bounds() {
        let mut m = Mind::born(3);
        for i in 0..4000 {
            m.did(Act::ALL[i % Act::ALL.len()]);
            m.live(4.0, i % 3 > 0, i % 5 == 0, true, i % 7 == 0);
            if i < 2000 {
                m.joy(1.0)
            } else {
                m.woe(1.0)
            }
        }
        assert!(m.taste.iter().all(|t| t.is_finite() && t.abs() <= 1.0));
        assert!([m.sleepy, m.restless, m.lonely].iter().chain(&m.hours).all(|v| (0.0..=1.0).contains(v)));
        for a in Act::ALL {
            // Nothing is ever given up altogether.
            assert!((0.3..3.1).contains(&m.fancy(*a)));
        }
        assert!(m.patience() > 0.3);
    }
    #[test]
    fn it_learns_from_a_scolding_but_thinks_no_less_of_you() {
        let mut m = Mind::default();
        let before = m.bond.clone();
        for _ in 0..30 {
            m.did(Act::Wave);
            m.woe(1.0);
            m.scold(Act::Nudge);
        }
        assert!(m.bond == before && m.fancy(Act::Wave) < 0.6);
    }
    #[test]
    fn it_waits_for_you_at_your_hours() {
        let wait = |hour: usize| {
            let mut m = Mind { hour: 20, ..Mind::default() };
            for _ in 0..20 {
                m.joy(1.0);
                m.live(4.0, true, false, true, false);
            }
            (m.hour, m.lonely) = (hour, 0.0);
            let mut t = 0;
            while !m.misses_you() {
                m.live(1.0, true, false, true, false);
                t += 1;
            }
            t
        };
        assert!(wait(20) * 2 < wait(9), "{} {}", wait(20), wait(9));
    }
    #[test]
    fn everyone_is_born_different() {
        let all: Vec<Nature> = (0..40).map(|i| Mind::born(i * 7919).nature).collect();
        for (i, a) in all.iter().enumerate() {
            assert!([a.lazy, a.playful, a.fond, a.nosy].iter().all(|v| v.abs() <= 1.0));
            assert!(!all[i + 1..].contains(a));
        }
        assert!(all.iter().any(|n| n.lazy > 0.4) && all.iter().any(|n| n.lazy < -0.4));
    }
    #[test]
    fn what_is_written_is_read() {
        let mut m = Mind { hour: 21, ..Mind::born(99) };
        m.did(Act::Wave);
        m.joy(1.0);
        m.scold(Act::Nudge);
        let back = Mind::parse(&m.write(1000)).unwrap();
        assert_eq!(back.write(1000), m.write(1000));
        assert!(back.fancy(Act::Wave) > 1.0 && back.fancy(Act::Nudge) < 1.0 && back.hours[21] > 0.0);
        // Nonsense is passed over, and a file without a beginning is none.
        assert_eq!(Mind::parse("seen = 5\ntrust = NaN\nlikes Dragon = 1\nhour 99 = 1\n???"), Some(Mind::default()));
        assert_eq!(Mind::parse(""), None);
        assert!(m.tell().contains("Wave") && m.tell().contains("Nudge") && m.tell().contains("21:00"));
    }
    /// Switched off for a month, or with a clock that was set back: it is the same cat at the same moment.
    #[test]
    fn nothing_goes_by_while_it_is_not_there() {
        let mut m = Mind::default();
        m.did(Act::Wave);
        m.joy(1.0);
        for seen in [0, 5000, 4_000_000_000] {
            let back = Mind::parse(&m.write(seen)).unwrap();
            assert_eq!(back.write(0), m.write(0));
        }
    }
    #[test]
    fn an_old_file_is_still_read() {
        let of = |t: &str| Mind::parse(&format!("seen = 5\n{t}")).unwrap().bond.points();
        assert_eq!((of("trust = 1"), of("trust = 0"), of("trust = -1"), of("bond = 63.5"), of("")), (100.0, 20.0, 0.0, 63.5, 20.0));
    }
}
