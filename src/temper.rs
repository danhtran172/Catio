//! How it feels right now, from what has just happened to it: cross, glad, or worn out. Nobody is told, one has to see it.
//!
//! Cross and glad are the two ends of one scale: furious, cross, touchy, fine, glad. Down it goes in a moment, and the better it felt the
//! deeper it falls. Up it goes one step after the other, and it stays on each for a while, whatever you do for it.
use crate::pose::Pose;

/// From here on it shows that it is annoyed, hisses, and strikes.
const TOUCHY: f32 = 0.25;
const CROSS: f32 = 0.5;
const FURIOUS: f32 = 0.72;
/// And from here on it is in high spirits.
#[cfg(test)]
const GLAD: f32 = 0.5;
/// So many seconds it stays at least on every step up, and after the last bad one nothing pleases it for so long.
const STAYS: f32 = 12.0;
const SORE: f32 = 45.0;
/// Seconds until the next nice thing counts.
const SAVOUR: f32 = 6.0;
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
    /// From 0 to 1, and always 0 while it is cross.
    pub glad: f32,
    /// How long it has been on this step.
    stays: f32,
    sore: f32,
    savour: f32,
}

impl Temper {
    /// `wild`: it runs and leaps about.
    pub fn live(&mut self, dt: f32, awake: bool, wild: bool) {
        self.stays += dt;
        self.savour -= dt;
        // Half of it is gone after so many seconds. High spirits last longer.
        self.ease(self.cross * (1.0 - 0.5f32.powf(dt / 35.0)));
        self.glad *= 0.5f32.powf(dt / 480.0);
        if self.cross < TOUCHY {
            self.sore = (self.sore - dt).max(0.0);
        }
        self.tire(dt * if wild { 1.0 / 75.0 } else { -1.0 / if awake { 70.0 } else { 35.0 } });
    }
    pub fn tire(&mut self, much: f32) {
        self.worn = (self.worn + much).clamp(0.0, 1.0);
        self.spent = self.worn > if self.spent { RESTED } else { SPENT };
    }
    /// The angrier it is already, the less there is to add. But who was glad takes it worse.
    pub fn anger(&mut self, much: f32) {
        self.cross += (1.0 - self.cross) * (much * (1.0 + 0.6 * self.glad)).min(1.0);
        self.glad = if self.cross >= TOUCHY { 0.0 } else { (self.glad - 3.0 * much).max(0.0) };
        self.stays = 0.0;
        if self.cross >= TOUCHY {
            self.sore = SORE;
        }
    }
    /// Where the step begins that it is on.
    fn step(&self) -> f32 {
        [FURIOUS, CROSS, TOUCHY].into_iter().find(|s| self.cross >= *s).unwrap_or(0.0)
    }
    /// Not further than to the next step, and only if it has been on this one for long enough.
    fn ease(&mut self, much: f32) {
        let (step, to) = (self.step(), (self.cross - much).max(0.0));
        if to >= step {
            self.cross = to;
        } else if self.stays < STAYS {
            self.cross = step;
        } else {
            // Just below it, however much that was.
            self.cross = to.max(step - 0.08);
            self.stays = 0.0;
        }
    }
    /// That does it good. It is less cross then, but not glad all at once.
    pub fn calm(&mut self, much: f32) {
        self.ease(much);
    }
    /// Something nice has happened. Nothing is, to a cat that is cross or was a moment ago.
    pub fn cheer(&mut self, much: f32) {
        if self.cross >= TOUCHY {
            return self.ease(much * 0.5);
        }
        if self.sore > 0.0 || self.savour > 0.0 {
            return;
        }
        self.savour = SAVOUR;
        self.glad += (1.0 - self.glad) * much;
    }
    #[cfg(test)]
    pub fn glad(&self) -> bool {
        self.glad >= GLAD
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
        // High spirits show less: a tail that will not keep still, ears up, and the corners of its mouth.
        let g = ((self.glad - 0.3) / 0.5).clamp(0.0, 1.0);
        if g > 0.0 && p.eye > 0.2 {
            p.lips = p.lips.max(0.45 * g);
            p.wag = p.wag.max(0.4 * g);
            p.pupil *= 1.0 + 0.12 * g;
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
        (0..120).for_each(|_| t.live(1.0, true, false));
        assert!(!t.moody() && !t.pants());
    }
    /// Seconds until this is so, with something nice every few seconds.
    fn until(t: &mut Temper, so: impl Fn(&Temper) -> bool) -> f32 {
        let mut secs = 0.0;
        while !so(t) {
            assert!(secs < 1200.0, "never: {t:?}");
            t.cheer(0.25);
            t.live(1.0, true, false);
            secs += 1.0;
        }
        secs
    }
    #[test]
    fn it_falls_in_a_moment_and_climbs_step_by_step() {
        let mut t = Temper { glad: 0.9, ..Temper::default() };
        assert!(t.glad());
        // Two bad moments are enough.
        t.anger(0.3);
        assert!(!t.glad() && t.moody());
        t.anger(0.3);
        assert!(t.bristles() && t.glad == 0.0);
        // Back it goes through everything in between, however kind you are.
        let mut seen = vec![t.feels()];
        let mut secs = 0.0;
        while !t.glad() {
            t.calm(1.0);
            t.cheer(1.0);
            t.live(1.0, true, false);
            secs += 1.0;
            assert!(secs < 1200.0);
            if seen.last() != Some(&t.feels()) {
                seen.push(t.feels());
            }
        }
        assert_eq!(seen, [Feels::Cross, Feels::Touchy, Feels::Fine]);
        assert!(secs > 60.0, "{secs}");
    }
    #[test]
    fn a_glad_cat_is_easier_to_annoy_than_a_cross_one_to_please() {
        let down = (1..).find(|n| {
            let mut t = Temper { glad: 1.0, ..Temper::default() };
            (0..*n).for_each(|_| t.anger(0.3));
            t.bristles()
        });
        let mut t = Temper::default();
        (0..down.unwrap()).for_each(|_| t.anger(0.3));
        let mut cross = Temper::default();
        (0..4).for_each(|_| cross.anger(0.3));
        // The same thing makes it crosser if it was glad.
        assert!(!t.bristles() || t.cross < 0.55, "{t:?}");
        assert_eq!(down, Some(2));
        assert!(until(&mut cross, |t| t.glad()) > 75.0);
        // From the middle it takes a few nice things as well.
        assert!((10.0..60.0).contains(&until(&mut Temper::default(), |t| t.glad())));
    }
    #[test]
    fn one_kind_deed_is_one_step() {
        let mut t = Temper::default();
        (0..6).for_each(|_| t.anger(0.4));
        assert_eq!(t.feels(), Feels::Furious);
        t.live(STAYS, true, false);
        t.calm(1.0);
        assert_eq!(t.feels(), Feels::Cross);
        t.calm(1.0);
        assert_eq!(t.feels(), Feels::Cross);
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
