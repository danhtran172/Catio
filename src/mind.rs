//! What goes on in its head: what it needs, what it was born with, and what it has learned from you.
//!
//! No network and no model from elsewhere. It learns the way a cat does: whatever it did right before something nice happened it does
//! more often from then on, and what ended badly less often. All of it is a handful of numbers in a file that you can read.
use crate::life::Dice;
use crate::pose::Act;
use crate::skits::{on_all_fours, Step};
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
    /// What it needs, from 0, not at all, to 1.
    pub sleepy: f32,
    pub restless: f32,
    pub lonely: f32,
    /// What it thinks of you, from -1 to 1.
    pub trust: f32,
    /// What has paid off, from -1 to 1, one for each of `Act::ALL`.
    taste: Vec<f32>,
    /// How often you have time for it, for every hour of the day, from 0 to 1.
    hours: [f32; 24],
    /// Which hour it is.
    pub hour: usize,
    /// What it did of its own accord, and how long ago.
    lately: VecDeque<(Act, f32)>,
    savour: f32,
}

impl Default for Mind {
    /// Nothing special about it, and nothing learned yet.
    fn default() -> Mind {
        Mind { nature: Nature::default(), sleepy: 0.5, restless: 0.5, lonely: 0.3, trust: 0.0, taste: vec![0.0; Act::ALL.len()], hours: [0.0; 24], hour: 0, lately: VecDeque::new(), savour: 0.0 }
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

    // Time goes by.

    /// `wild`: it runs and leaps about. `here`: you are at the computer.
    pub fn live(&mut self, dt: f32, awake: bool, wild: bool, here: bool, night: bool) {
        let n = self.nature;
        self.savour -= dt;
        self.lately.iter_mut().for_each(|l| l.1 += dt);
        self.lately.retain(|l| l.1 < RECALL);
        let tired = if !awake { -1.0 / 240.0 } else { (1.0 + n.lazy * 0.5) * if night { 1.8 } else { 1.0 } / (0.75 * HOUR) + if wild { 1.0 / 400.0 } else { 0.0 } };
        self.sleepy = near(self.sleepy + dt * tired);
        self.restless = near(self.restless + dt * if wild { -1.0 / 30.0 } else { (1.0 + n.playful * 0.5) / 900.0 });
        // At the hours at which you usually have time it waits for you.
        let miss = (1.0 + n.fond * 0.5) * (0.6 + self.hours[self.hour % 24] * 1.6) / if here { 1800.0 } else { 2.0 * HOUR };
        self.lonely = near(self.lonely + dt * miss);
        // It does not bear a grudge for ever.
        if self.trust < 0.0 {
            self.trust = (self.trust + dt / (8.0 * HOUR)).min(0.0);
        }
    }
    /// So many seconds have passed while it was not there.
    pub fn away(&mut self, secs: f32) {
        let secs = secs.max(0.0);
        let days = secs / 24.0 / HOUR;
        self.sleepy = near(self.sleepy - secs / HOUR);
        self.restless = near(self.restless + secs / (4.0 * HOUR));
        self.lonely = near(self.lonely + secs / (8.0 * HOUR));
        // What is not repeated fades, bad things sooner than good ones.
        self.trust *= if self.trust < 0.0 { 0.5f32 } else { 0.99 }.powf(days);
        self.taste.iter_mut().for_each(|t| *t *= 0.97f32.powf(days));
        self.hours.iter_mut().for_each(|h| *h *= 0.93f32.powf(days));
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
        nudge(&mut self.trust, much * 0.03);
        nudge(&mut self.hours[self.hour % 24], much * 0.12);
        self.learn(much * 0.22);
    }
    /// And that was not nice.
    pub fn woe(&mut self, much: f32) {
        nudge(&mut self.trust, -much * 0.06);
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
    /// How gladly it goes to bed.
    pub fn bed(&self) -> f32 {
        (0.3 + 1.4 * self.sleepy) * (1.0 + self.nature.lazy * 0.4)
    }
    /// How quickly it gets tired of doing nothing.
    pub fn itchy(&self) -> f32 {
        0.75 + 0.5 * self.restless
    }
    /// How quickly it wants to see something else.
    pub fn roams(&self) -> f32 {
        (1.0 + self.nature.nosy * 0.35) * (1.25 - 0.5 * self.sleepy)
    }
    /// How keen it is on things that move.
    pub fn keen(&self) -> f32 {
        (0.5 + self.restless) * (1.0 + self.nature.playful * 0.4)
    }
    /// How long it lets you stroke it.
    pub fn patience(&self) -> f32 {
        (1.0 + self.trust * 0.5) * (1.0 + self.nature.fond * 0.25)
    }
    /// It would like you to notice it.
    pub fn misses_you(&self) -> bool {
        self.trust > -0.25 && self.lonely > 0.72 - self.nature.fond * 0.12
    }

    // What it keeps: one `name = value` a line, as in the settings.

    pub fn write(&self, now: u64) -> String {
        let n = self.nature;
        let mut to = format!(
            "seen = {now}\nlazy = {:.3}\nplayful = {:.3}\nfond = {:.3}\nnosy = {:.3}\nsleepy = {:.3}\nrestless = {:.3}\nlonely = {:.3}\ntrust = {:.4}\n",
            n.lazy, n.playful, n.fond, n.nosy, self.sleepy, self.restless, self.lonely, self.trust
        );
        for (h, v) in self.hours.iter().enumerate().filter(|h| *h.1 > 0.005) {
            to += &format!("hour {h} = {v:.3}\n");
        }
        for (a, v) in Act::ALL.iter().zip(&self.taste).filter(|t| t.1.abs() > 0.005) {
            to += &format!("likes {a:?} = {v:.3}\n");
        }
        to
    }
    /// `None` if this was never a mind. A line that makes no sense is passed over.
    pub fn parse(text: &str, now: u64) -> Option<Mind> {
        let mut m = Mind::default();
        let mut seen = None;
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            if k == "seen" {
                seen = v.parse::<u64>().ok();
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
                "trust" => m.trust = both,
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
        // A clock that was set back must not make it forget anything.
        m.away(now.saturating_sub(seen?) as f32);
        Some(m)
    }

    /// In words, for `purrch --mind`.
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
            "Born:      {}; {}; {}; {}\nNow:       sleepy {:.0}%, restless {:.0}%, misses you {:.0}%\nTrust:     {:+.0}%\nPays off:  {}\nDoes not:  {}\nYour time: {}",
            much(n.lazy, "lively", "lazy"),
            much(n.playful, "earnest", "playful"),
            much(n.fond, "aloof", "fond of company"),
            much(n.nosy, "settled", "curious"),
            self.sleepy * 100.0,
            self.restless * 100.0,
            self.lonely * 100.0,
            self.trust * 100.0,
            list(by.iter().filter(|t| t.1 > 0.0).take(6).map(name).collect()),
            list(by.iter().rev().filter(|t| t.1 < 0.0).take(6).map(name).collect()),
            list(hours.iter().map(|h| format!("{}:00", h.0)).collect()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(m.taste.iter().chain([&m.trust]).all(|t| t.is_finite() && t.abs() <= 1.0));
        assert!([m.sleepy, m.restless, m.lonely].iter().chain(&m.hours).all(|v| (0.0..=1.0).contains(v)));
        for a in Act::ALL {
            // Nothing is ever given up altogether.
            assert!((0.3..3.1).contains(&m.fancy(*a)));
        }
        assert!(m.patience() > 0.3);
    }
    #[test]
    fn it_forgives() {
        let mut m = Mind::default();
        (0..30).for_each(|_| m.woe(1.0));
        assert!(m.trust < -0.8 && !m.misses_you());
        (0..9 * 60).for_each(|_| m.live(60.0, true, false, true, false));
        assert_eq!(m.trust, 0.0);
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
        let back = Mind::parse(&m.write(1000), 1000).unwrap();
        assert_eq!(back.write(1000), m.write(1000));
        assert!(back.fancy(Act::Wave) > 1.0 && back.fancy(Act::Nudge) < 1.0 && back.hours[21] > 0.0);
        // Nonsense is passed over, and a file without a beginning is none.
        assert_eq!(Mind::parse("seen = 5\ntrust = NaN\nlikes Dragon = 1\nhour 99 = 1\n???", 5), Some(Mind::default()));
        assert_eq!(Mind::parse("", 5), None);
        assert!(m.tell().contains("Wave") && m.tell().contains("Nudge") && m.tell().contains("21:00"));
    }
    #[test]
    fn it_misses_you_after_a_day_and_fades_slowly() {
        let mut m = Mind::default();
        (0..10).for_each(|_| {
            m.did(Act::Wave);
            m.joy(1.0);
            m.live(4.0, true, false, true, false);
        });
        let (trust, wave) = (m.trust, m.fancy(Act::Wave));
        let day = Mind::parse(&m.write(0), 24 * 3600).unwrap();
        assert!(day.misses_you() && day.trust > trust * 0.95 && day.fancy(Act::Wave) > 1.0 + (wave - 1.0) * 0.9);
        // A clock that was set back changes nothing.
        assert_eq!(Mind::parse(&m.write(5000), 10).unwrap().write(0), m.write(0));
    }
}
