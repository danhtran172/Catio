//! What it makes of all it feels. Hunger, thirst, sleep, the wish to play and to be with you pull at it all the time, some more,
//! some less. It weighs them against each other and does what matters most to it right now. Nobody sees any of that but in what it does.
use crate::clock::{HUNGRY, THIRSTY};
use crate::mind::Nature;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    Eat,
    Drink,
    Sleep,
    Play,
    Company,
    Wash,
}
impl Wish {
    pub const ALL: [Wish; 6] = [Wish::Eat, Wish::Drink, Wish::Sleep, Wish::Play, Wish::Company, Wish::Wash];
}

/// Everything that counts, from 0 to 1 where nothing else is said.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Feel {
    pub hunger: f32,
    pub thirst: f32,
    pub sleepy: f32,
    pub restless: f32,
    pub lonely: f32,
    /// 0 is neat.
    pub shaggy: f32,
    pub cross: f32,
    pub glad: f32,
    pub worn: f32,
    /// What it thinks of you, from -1 to 1.
    pub trust: f32,
    pub night: bool,
    pub nature: Nature,
}

/// Little of it is nothing at all, and much of it is more than twice as bad as half.
fn grows(v: f32, from: f32, power: f32) -> f32 {
    ((v - from) / (1.0 - from)).clamp(0.0, 1.0).powf(power)
}
impl Feel {
    /// How strongly it wants this: from about 0.35 on it gets up for it, and at 1 it drops everything else.
    pub fn weigh(&self, w: Wish) -> f32 {
        let n = self.nature;
        let empty = grows(self.hunger, 0.25, 1.6);
        let dry = grows(self.thirst, 0.25, 1.7);
        // Who is hungry has no head for games, and does not sleep well. But in the end every cat sleeps.
        let free = (1.0 - 0.6 * empty.max(dry)) * (1.0 - self.cross);
        match w {
            Wish::Eat => 1.05 * empty,
            Wish::Drink => dry,
            Wish::Sleep => 0.9 * self.sleepy.max(self.worn).powi(2) * (1.0 + 0.3 * n.lazy) * if self.night { 1.2 } else { 1.0 } * (1.0 - 0.25 * empty),
            Wish::Play => (1.0 + 0.3 * self.glad) * 0.75 * self.restless.powi(2) * (1.0 + 0.4 * n.playful) * free * (1.0 - self.worn),
            Wish::Company => (1.0 + 0.3 * self.glad) * 0.8 * self.lonely.powi(2) * (1.0 + 0.4 * n.fond) * (0.6 + 0.4 * self.trust) * free,
            Wish::Wash => 0.45 * grows(self.shaggy, 0.4, 1.0),
        }
    }
    /// What matters most, and how much. What it is after already keeps a little ahead, or it would run to and fro.
    pub fn wants(&self, after: Option<Wish>) -> (Wish, f32) {
        let of = |w: Wish| self.weigh(w) * if after == Some(w) { 1.2 } else { 1.0 };
        Wish::ALL.into_iter().map(|w| (w, of(w))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
    }
    /// It would ask you for this one if it could talk.
    pub fn asks(&self, w: Wish) -> bool {
        match w {
            Wish::Eat => self.hunger >= HUNGRY,
            Wish::Drink => self.thirst >= THIRSTY,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EASY: Feel = Feel {
        hunger: 0.1,
        thirst: 0.1,
        sleepy: 0.2,
        restless: 0.3,
        lonely: 0.2,
        shaggy: 0.0,
        cross: 0.0,
        glad: 0.0,
        worn: 0.0,
        trust: 0.0,
        night: false,
        nature: Nature { lazy: 0.0, playful: 0.0, fond: 0.0, nosy: 0.0 },
    };

    #[test]
    fn a_cat_that_has_everything_wants_nothing() {
        assert!(EASY.wants(None).1 < 0.2, "{:?}", EASY.wants(None));
    }
    #[test]
    fn what_is_worst_comes_first() {
        let first = |f: Feel| f.wants(None).0;
        assert_eq!(first(Feel { hunger: 0.8, ..EASY }), Wish::Eat);
        assert_eq!(first(Feel { hunger: 0.6, thirst: 0.95, ..EASY }), Wish::Drink);
        assert_eq!(first(Feel { sleepy: 0.9, restless: 0.6, ..EASY }), Wish::Sleep);
        assert_eq!(first(Feel { restless: 1.0, ..EASY }), Wish::Play);
        assert_eq!(first(Feel { lonely: 1.0, ..EASY }), Wish::Company);
        // An empty stomach before everything else.
        let all = Feel { hunger: 1.0, thirst: 1.0, sleepy: 1.0, restless: 1.0, lonely: 1.0, shaggy: 1.0, ..EASY };
        assert_eq!(first(all), Wish::Eat);
    }
    #[test]
    fn one_thing_weighs_on_the_other() {
        let play = |f: Feel| f.weigh(Wish::Play);
        let keen = Feel { restless: 0.9, ..EASY };
        assert!(play(Feel { hunger: 1.0, ..keen }) < 0.6 * play(keen) && play(Feel { cross: 0.9, ..keen }) < 0.2 * play(keen) && play(Feel { worn: 1.0, ..keen }) == 0.0);
        // Two cats, the same evening.
        let evening = Feel { sleepy: 0.75, restless: 0.8, ..EASY };
        let of = |lazy: f32, playful: f32| Feel { nature: Nature { lazy, playful, ..Nature::default() }, ..evening }.wants(None).0;
        assert_eq!((of(1.0, -1.0), of(-1.0, 1.0)), (Wish::Sleep, Wish::Play));
    }
    #[test]
    fn it_does_not_run_to_and_fro() {
        let f = Feel { hunger: 0.80, thirst: 0.80, ..EASY };
        assert!((f.weigh(Wish::Eat) - f.weigh(Wish::Drink)).abs() < 0.1);
        assert_eq!((f.wants(Some(Wish::Eat)).0, f.wants(Some(Wish::Drink)).0), (Wish::Eat, Wish::Drink));
    }
}
