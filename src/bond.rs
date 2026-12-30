//! What it thinks of you, from 0 to 100. The higher, the harder it is to climb, and only neglect takes any of it away.
use crate::clock::{AGAIN, HOUR, NEGLECT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Feed,
    Play,
    Comb,
    Water,
    Stroke,
}
impl Deed {
    pub const ALL: [Deed; 5] = [Deed::Feed, Deed::Play, Deed::Comb, Deed::Water, Deed::Stroke];
    /// What it is worth to a cat that does not know you.
    fn worth(self) -> f32 {
        match self {
            Deed::Feed | Deed::Play => 2.5,
            Deed::Comb => 2.0,
            Deed::Water => 1.5,
            Deed::Stroke => 1.0,
        }
    }
}
/// How it treats you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Wary,
    Used,
    Trusts,
    Clings,
    Adores,
    Family,
}

impl Level {
    pub fn name(self, vi: bool) -> &'static str {
        if vi {
            ["dè chừng", "quen mặt", "tin bạn", "quấn bạn", "mê bạn", "ruột thịt"][self as usize]
        } else {
            ["wary", "used to you", "trusts you", "clings to you", "adores you", "family"][self as usize]
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bond {
    points: f32,
    /// How long ago it was treated to each of them.
    ago: [f32; Deed::ALL.len()],
}
impl Default for Bond {
    fn default() -> Bond {
        Bond::of(20.0)
    }
}
impl Bond {
    pub fn of(points: f32) -> Bond {
        Bond { points: points.clamp(0.0, 100.0), ago: [AGAIN; Deed::ALL.len()] }
    }
    /// From before there were points: trust from -1 to 1.
    pub fn from_trust(t: f32) -> Bond {
        Bond::of(if t < 0.0 { 20.0 + t * 20.0 } else { 20.0 + t * 80.0 })
    }
    pub fn points(&self) -> f32 {
        self.points
    }
    pub fn level(&self) -> Level {
        match self.points {
            p if p < 20.0 => Level::Wary,
            p if p < 40.0 => Level::Used,
            p if p < 60.0 => Level::Trusts,
            p if p < 80.0 => Level::Clings,
            p if p < 95.0 => Level::Adores,
            _ => Level::Family,
        }
    }
    /// The same from -1 to 1, 0 is a new cat.
    pub fn trust(&self) -> f32 {
        if self.points < 20.0 {
            self.points / 20.0 - 1.0
        } else {
            (self.points - 20.0) / 80.0
        }
    }
    /// You were good to it. `much` is more than 1 for something special.
    pub fn earn(&mut self, d: Deed, much: f32) {
        let ago = &mut self.ago[d as usize];
        if *ago < AGAIN {
            return;
        }
        *ago = 0.0;
        let left = (1.0 - self.points / 100.0).powi(2).max(0.01);
        self.points = (self.points + d.worth() * much * left).min(100.0);
    }
    pub fn live(&mut self, dt: f32, starving: bool) {
        self.ago.iter_mut().for_each(|a| *a = (*a + dt).min(AGAIN));
        self.points = (self.points - starving as u8 as f32 * NEGLECT * dt / HOUR).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_higher_the_harder() {
        let gain = |from: f32| {
            let mut b = Bond::of(from);
            b.earn(Deed::Feed, 1.0);
            b.points() - from
        };
        assert!(gain(20.0) > 1.0 && gain(20.0) > 3.0 * gain(60.0) && gain(60.0) > 3.0 * gain(90.0) && gain(99.0) > 0.0);
        let mut b = Bond::of(99.99);
        b.earn(Deed::Feed, 1.8);
        assert_eq!(b.points(), 100.0);
    }
    #[test]
    fn clicking_all_day_does_not_help() {
        let mut b = Bond::default();
        b.earn(Deed::Stroke, 1.0);
        let once = b.points();
        (0..500).for_each(|_| {
            b.earn(Deed::Stroke, 1.0);
            b.live(1.0, false);
        });
        assert_eq!(b.points(), once);
        // Something else still counts, and later so does this.
        b.earn(Deed::Comb, 1.0);
        let two = b.points();
        b.live(AGAIN, false);
        b.earn(Deed::Stroke, 1.0);
        assert!(two > once && b.points() > two);
    }
    #[test]
    fn only_neglect_costs_anything() {
        let mut b = Bond::of(50.0);
        b.live(100.0 * HOUR, false);
        assert_eq!(b.points(), 50.0);
        b.live(HOUR, true);
        assert!((b.points() - 49.0).abs() < 0.01);
        b.live(100.0 * HOUR, true);
        assert_eq!((b.points(), b.level()), (0.0, Level::Wary));
    }
    /// Somebody who does all of it whenever it counts, for so many hours with the program on.
    #[test]
    fn it_takes_days_to_be_adored() {
        let mut b = Bond::default();
        let mut hours = vec![];
        for to in [40.0, 60.0, 80.0] {
            while b.points() < to {
                // Hungry about once an hour, and in the mood for the rest about as often.
                for d in Deed::ALL {
                    b.earn(d, 1.0);
                }
                b.live(3.0 * HOUR, false);
                hours.push(3.0);
                assert!(hours.len() < 2000);
            }
            hours.push(0.0);
        }
        let all: f32 = hours.iter().sum();
        assert!((25.0..150.0).contains(&all), "{all}");
    }
    #[test]
    fn an_old_cat_keeps_what_it_thought() {
        assert_eq!([-1.0, 0.0, 1.0].map(|t| Bond::from_trust(t).points()), [0.0, 20.0, 100.0]);
        assert!((Bond::from_trust(0.4).trust() - 0.4).abs() < 1e-5);
    }
}
