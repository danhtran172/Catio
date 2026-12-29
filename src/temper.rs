//! How it feels right now, from what has just happened to it: cross, or worn out. Nothing of this is kept anywhere, and nothing depends
//! on what kind of cat it is. A minute or two of peace and it is over.
use crate::pose::Pose;

/// From here on it shows that it is annoyed, hisses, and strikes.
const TOUCHY: f32 = 0.25;
const CROSS: f32 = 0.5;
const FURIOUS: f32 = 0.72;
/// So worn that it cannot go on, and so rested that it can again.
const SPENT: f32 = 0.75;
const RESTED: f32 = 0.35;
/// A throw that is worth a reaction. A cat that is only let fall lands on its paws, and that was that.
pub const ROUGH: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feels {
    Fine,
    Touchy,
    Cross,
    Furious,
    /// Too tired to be angry.
    Spent,
}

/// The way it left your hand.
#[derive(Clone, Copy, Debug)]
pub struct Fling {
    /// How fast, from 0 to 1.
    pub force: f32,
    /// Straight up, for the fun of it.
    pub up: bool,
    /// It was held gently before.
    pub snug: bool,
    pub dizzy: bool,
    /// How often it has hit the side of the screen.
    pub bumps: u32,
    /// Flung down, or against the wall, with full force.
    pub slammed: bool,
}
impl Fling {
    /// Whatever else happens, a cat lands on its paws. Not if its head spins, and not if it is slammed against something.
    pub fn stuns(&self) -> bool {
        self.dizzy || self.slammed
    }
    /// How bad it was, from 0 to 1. `hard`: how it came down, as well from 0 to 1.
    pub fn blow(&self, hard: f32) -> f32 {
        // Whatever a cat jumps down from by itself is nothing.
        let fall = ((hard - 0.45) / 0.55).clamp(0.0, 1.0);
        let all = 0.55 * self.force + 0.35 * fall + 0.15 * self.bumps.min(3) as f32 + if self.dizzy { 0.4 } else { 0.0 };
        (all * if self.snug { 0.5 } else { 1.0 }).min(1.0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Temper {
    /// Both from 0 to 1.
    pub cross: f32,
    pub worn: f32,
    spent: bool,
}

impl Temper {
    /// `wild`: it runs and leaps about.
    pub fn live(&mut self, dt: f32, awake: bool, wild: bool) {
        // Half of it is gone after so many seconds.
        self.cross *= 0.5f32.powf(dt / 35.0);
        self.tire(dt * if wild { 1.0 / 75.0 } else { -1.0 / if awake { 70.0 } else { 35.0 } });
    }
    pub fn tire(&mut self, much: f32) {
        self.worn = (self.worn + much).clamp(0.0, 1.0);
        self.spent = self.worn > if self.spent { RESTED } else { SPENT };
    }
    /// The angrier it is already, the less there is to add.
    pub fn anger(&mut self, much: f32) {
        self.cross += (1.0 - self.cross) * much;
    }
    pub fn calm(&mut self, much: f32) {
        self.cross = (self.cross - much).max(0.0);
    }
    /// It has come down after a throw like that.
    pub fn thrown(&mut self, blow: f32, fun: bool) {
        if fun {
            self.anger(0.18);
            self.tire(0.1);
        } else if blow >= ROUGH {
            self.anger(0.15 + 0.3 * blow);
            self.tire(0.08 + 0.16 * blow);
        }
    }
    pub fn feels(&self) -> Feels {
        match self.cross {
            _ if self.spent => Feels::Spent,
            c if c >= FURIOUS => Feels::Furious,
            c if c >= CROSS => Feels::Cross,
            c if c >= TOUCHY => Feels::Touchy,
            _ => Feels::Fine,
        }
    }
    pub fn spent(&self) -> bool {
        self.spent
    }
    /// It wants to be left alone: no hand on its fur.
    pub fn bristles(&self) -> bool {
        matches!(self.feels(), Feels::Cross | Feels::Furious)
    }
    /// It is not in the mood for whatever it does otherwise.
    pub fn moody(&self) -> bool {
        self.feels() != Feels::Fine
    }
    /// One can see it breathe.
    pub fn pants(&self) -> bool {
        self.worn > 0.4
    }

    /// It shows, whatever it is doing: flat ears and narrow eyes, or a tongue that hangs out and sides that heave.
    pub fn show(&self, p: &mut Pose, clock: f32) {
        // Closed eyes stay closed, and a cat that sleeps has forgotten all about it.
        if p.eye > 0.2 {
            let c = ((self.cross - 0.15) / 0.6).clamp(0.0, 1.0) * if self.spent { 0.3 } else { 1.0 };
            if c > 0.0 {
                // Wide open eyes cannot look angry: the lids slant only once they come down.
                p.eye = p.eye.min(1.0 - 0.4 * c);
                p.brow = p.brow.max(p.brow * (1.0 - c) + 0.9 * c);
                p.lips = p.lips * (1.0 - c) - 0.7 * c;
                p.ear_l = p.ear_l.max(0.6 * c);
                p.ear_r = p.ear_r.max(0.6 * c);
                p.wag = p.wag.max(0.5 * c);
                p.pupil *= 1.0 - 0.3 * c;
            }
        }
        let w = ((self.worn - 0.4) / 0.4).clamp(0.0, 1.0);
        if w > 0.0 {
            let breath = (clock * 11.0).sin();
            p.chest_r += 0.8 * w * breath;
            p.hip_r += 0.5 * w * breath;
            p.head_y += w * (1.6 + 0.9 * breath);
            if p.eye > 0.2 {
                p.eye = p.eye.min(1.0 - 0.45 * w);
                p.ear_l = p.ear_l.max(0.35 * w);
                p.ear_r = p.ear_r.max(0.35 * w);
                p.mouth = p.mouth.max(w * (0.5 + 0.14 * breath));
                p.tongue = p.tongue.max(w * (0.75 + 0.2 * breath));
                p.wag *= 1.0 - 0.8 * w;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HARD: Fling = Fling { force: 1.0, up: false, snug: false, dizzy: false, bumps: 0, slammed: false };

    #[test]
    fn it_gets_worse_with_every_throw() {
        let mut t = Temper::default();
        let mut seen = vec![];
        for _ in 0..5 {
            t.thrown(HARD.blow(1.0), false);
            seen.push(t.feels());
            t.live(6.0, true, false);
        }
        // First it is annoyed, then it hisses, then it strikes, and in the end it just lies there.
        assert_eq!(seen, [Feels::Touchy, Feels::Cross, Feels::Furious, Feels::Furious, Feels::Spent]);
    }
    #[test]
    fn how_bad_it_was_counts() {
        // Put down, let fall from the top of the screen, thrown, thrown against the wall.
        let down = Fling { force: 0.1, ..HARD }.blow(0.3);
        let fall = Fling { force: 0.0, ..HARD }.blow(1.0);
        let wall = Fling { bumps: 1, force: 0.8, ..HARD }.blow(1.0);
        assert!(down < 0.1 && fall > down && fall < ROUGH && HARD.blow(0.5) > ROUGH && wall > Fling { force: 0.8, ..HARD }.blow(1.0), "{down} {fall} {wall}");
        let mut t = Temper::default();
        t.thrown(fall, false);
        assert!(!t.moody() && t.cross == 0.0);
        // However fast it was: only a head that spins, or a wall, knocks it over.
        assert!(!HARD.stuns() && Fling { dizzy: true, ..HARD }.stuns() && Fling { slammed: true, ..HARD }.stuns());
    }
    #[test]
    fn it_gets_over_it() {
        let mut t = Temper::default();
        (0..6).for_each(|_| t.thrown(1.0, false));
        assert_eq!(t.feels(), Feels::Spent);
        let mut rests = 0;
        while t.spent() {
            t.live(1.0, false, false);
            rests += 1;
        }
        // Rested, it remembers that it is angry. And then not even that.
        assert!((15..40).contains(&rests) && t.bristles(), "{rests} {t:?}");
        t.live(120.0, true, false);
        assert!(!t.moody() && !t.pants());
    }
    #[test]
    fn it_shows() {
        let of = |cross, worn| {
            let mut p = Pose::default();
            let mut t = Temper { cross, ..Temper::default() };
            t.tire(worn);
            t.show(&mut p, 0.0);
            p
        };
        let (fine, cross, worn) = (of(0.0, 0.0), of(0.9, 0.0), of(0.0, 0.9));
        assert_eq!(fine, Pose::default());
        assert!(cross.brow > 0.8 && cross.eye < 0.7 && cross.ear_l > 0.5 && cross.tongue == 0.0);
        assert!(worn.tongue > 0.5 && worn.eye < 0.7 && worn.brow <= 0.0);
        let mut asleep = Pose { eye: 0.0, ..Pose::default() };
        Temper { cross: 1.0, ..Temper::default() }.show(&mut asleep, 0.0);
        assert!(asleep.brow == 0.0);
    }
}
