//! What drives the wind-up mouse: a spring, a bent wheel and no sense at all.
use crate::life::Dice;
use std::f32::consts::{PI, TAU};

/// What it is up to for a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Whim {
    /// Straight on, as fast as it can.
    Dash,
    /// This way and that way.
    Zigzag,
    /// Round and round on the spot.
    Whirl,
    /// Like a flea.
    Hop,
    /// The wheels jam. It only shakes.
    Jam,
}
/// Lengths are in units of the cat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Works {
    whim: Whim,
    /// Seconds until the next whim, and until it turns or hops again.
    left: f32,
    tick: f32,
    fast: f32,
    /// Seconds until it can dodge again.
    luck: f32,
    /// The cat has it, for so many seconds.
    pub hold: f32,
    /// The cat has just lost it, and needs so many seconds to understand that.
    pub free: f32,
    /// How often it has slipped out of its paws.
    pub slips: u32,
    /// Where it looks: 0 to the right, half a turn to the left, by way of the front.
    pub turn: f32,
    /// How far the key has gone round.
    pub key: f32,
}
impl Works {
    pub fn new(way: f32) -> Works {
        Works { whim: Whim::Dash, left: 0.5, tick: 0.0, fast: 360.0, luck: 0.6, hold: 0.0, free: 0.0, slips: 0, turn: if way < 0.0 { PI } else { 0.0 }, key: 0.0 }
    }
    /// Off, and fast.
    pub fn bolt(&mut self, dice: &mut Dice) {
        (self.whim, self.left, self.fast) = (Whim::Dash, dice.between(0.45, 0.9), dice.between(430.0, 560.0));
        (self.hold, self.luck) = (0.0, dice.between(0.7, 1.3));
    }
    /// Hit by a paw.
    pub fn reel(&mut self, dice: &mut Dice) {
        (self.whim, self.left, self.hold) = (Whim::Whirl, dice.between(0.4, 0.8), 0.0);
    }
    /// `wound` is how much of the spring is left, `down` whether its wheels touch the ground, and `cat` how far away one is that comes for it.
    /// The speed it wants, how hard it pulls, and how fast it leaps, if it does.
    pub fn step(&mut self, dt: f32, wound: f32, down: bool, cat: Option<f32>, way: &mut f32, dice: &mut Dice) -> (f32, f32, f32) {
        for t in [&mut self.left, &mut self.tick, &mut self.luck, &mut self.hold, &mut self.free] {
            *t = (*t - dt).max(-1.0);
        }
        self.key += dt * wound * 16.0;
        let mut leap = 0.0;
        if self.hold > 0.0 {
            return (0.0, 0.0, 0.0);
        }
        if let Some(d) = cat.filter(|d| d.abs() < 88.0 && self.luck <= 0.0 && down && wound > 0.3) {
            if dice.roll() < 0.72 {
                // Away from it, or right between its legs.
                *way = if dice.roll() < 0.55 { -d.signum() } else { d.signum() };
                self.bolt(dice);
                if dice.roll() < 0.4 {
                    leap = dice.between(190.0, 300.0);
                }
            } else {
                self.luck = dice.between(0.4, 0.9);
            }
        } else if self.left <= 0.0 {
            let roll = dice.roll();
            (self.whim, self.left) = match roll {
                r if r < 0.36 => (Whim::Dash, dice.between(0.4, 1.2)),
                r if r < 0.60 => (Whim::Zigzag, dice.between(0.6, 1.4)),
                r if r < 0.74 => (Whim::Whirl, dice.between(0.35, 0.8)),
                r if r < 0.90 => (Whim::Hop, dice.between(0.5, 1.1)),
                _ => (Whim::Jam, dice.between(0.2, 0.45)),
            };
            self.fast = dice.between(270.0, 460.0);
            self.tick = 0.0;
            if dice.roll() < 0.45 {
                *way = -*way;
            }
        }
        let (speed, pull) = match self.whim {
            Whim::Dash => (self.fast, 9.0),
            Whim::Zigzag => {
                if self.tick <= 0.0 && down {
                    self.tick = dice.between(0.09, 0.26);
                    *way = -*way;
                }
                (self.fast * 0.85, 16.0)
            }
            Whim::Whirl => (55.0, 7.0),
            Whim::Hop => {
                if self.tick <= 0.0 && down && wound > 0.3 {
                    self.tick = dice.between(0.12, 0.3);
                    leap = dice.between(150.0, 340.0);
                    if dice.roll() < 0.5 {
                        *way = -*way;
                    }
                }
                (self.fast * 0.7, 12.0)
            }
            Whim::Jam => (0.0, 14.0),
        };
        if self.whim == Whim::Whirl && wound > 0.0 {
            self.turn = (self.turn + dt * (8.0 + 16.0 * wound)).rem_euclid(TAU);
        } else {
            let to = if *way < 0.0 { PI } else { 0.0 };
            let off = (to - self.turn + PI).rem_euclid(TAU) - PI;
            self.turn += off * (1.0 - (-dt * 26.0).exp());
        }
        (speed * wound, pull, leap * wound)
    }
    /// How it shakes, as an angle.
    pub fn shiver(&self, wound: f32) -> f32 {
        let much = match self.whim {
            _ if self.hold > 0.0 => 0.24,
            Whim::Jam => 0.09,
            _ => 0.025,
        };
        (self.key * 5.0).sin() * much * wound
    }
}
