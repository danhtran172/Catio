//! The skeleton and what it does. A pose is a list of numbers, so one flows into the next, whatever the two are.
//!
//! A cat is about 100 units high. It stands on y = 0 and looks to the right; up is negative.
use crate::figure::Figure;
use std::f32::consts::{PI, TAU};

macro_rules! pose {
    ($($(#[$m:meta])* $f:ident = $v:expr),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Pose { $($(#[$m])* pub $f: f32),+ }
        impl Default for Pose {
            /// Standing still.
            fn default() -> Self { Pose { $($f: $v),+ } }
        }
        impl Pose {
            /// `t` of the way to another pose.
            pub fn toward(&self, to: &Pose, t: f32) -> Pose { Pose { $($f: self.$f + (to.$f - self.$f) * t),+ } }
            pub fn all(&self) -> Vec<f32> { vec![$(self.$f),+] }
        }
    };
}
pose! {
    /// The whole cat turned (radians, clockwise) and squashed.
    rot = 0.0, wide = 1.0, high = 1.0,
    /// Turned towards you, and rolled over (radians).
    front = 0.0, roll = 0.0,
    /// Turned round on the spot, and how high the back is humped.
    spin = 0.0, arch = 0.0,
    /// Bent sideways from the nose to the tip of the tail, towards you: radians to a unit.
    coil = 0.0,
    hip_x = -15.0, hip_y = -27.0, hip_r = 14.0,
    chest_x = 9.0, chest_y = -28.5, chest_r = 13.0,
    head_x = 14.0, head_y = -56.0, head_a = 0.0,
    /// How far the head is beside the body, towards you, on a cat of the usual size.
    head_z = 0.0,
    /// Where the face looks: -1 to 1 across, -1 to 1 down.
    turn = 0.35, nod = 0.0,
    /// How far the ears lean out.
    ear_l = 0.0, ear_r = 0.0,
    /// Paws: front near, front far, back near, back far.
    fn_x = 11.0, fn_y = 0.0, ff_x = 9.0, ff_y = 0.0,
    bn_x = -17.0, bn_y = 0.0, bf_x = -15.0, bf_y = 0.0,
    /// How far apart the paws are: half of it, front and back.
    spread = 6.2, hind = 6.8,
    /// 0 hides the legs under the body.
    legs = 1.0,
    /// The tail: its direction, how it bends along the way, how long it is, where on the hip it begins.
    tail_a = -1.95, bend = 0.1, curl = 0.75, tail_l = 46.0, tail_at = 3.5, wag = 0.12,
    /// 1 draws the tail before the body instead of behind it.
    tail_front = 0.0,
    eye = 1.0,
    /// Closed eyes: 0 asleep, 1 delighted.
    glad = 0.0,
    pupil = 0.62,
    mouth = 0.0,
    /// Eyes that go round.
    dizzy = 0.0,
    /// One eye shut, and the tip of the tongue out: 0 to 1.
    wink = 0.0, tongue = 0.0,
    /// The lids slant: 1 cross, -1 worried. Where the pupils go, from -1 to 1. The lips: 1 a broad smile, -1 a frown.
    brow = 0.0, aside = 0.0, lips = 0.0,
    /// The mouth of somebody who has to smile and does not want to: one straight line from cheek to cheek. 0 to 1.
    prim = 0.0,
    /// Eyes full of water that runs down, and a mouth far larger than a cat's should be: 0 to 1.
    tears = 0.0, gape = 0.0,
    /// Where the pupils go, from -1 (down) to 1: up until there is hardly anything left of them.
    aloft = 0.0,
    /// A thread of drool, and a tongue that hangs far out of the mouth: 0 to 1.
    drool = 0.0, loll = 0.0,
    /// A drop that has let go of the thread, from there to the floor, the puddle it makes, and spit that flies out of the mouth: 0 to 1.
    drip = 0.0, pool = 0.0, spray = 0.0,
    /// Each pupil goes its own way, away from the nose; a jaw that drops as far as it can; and cheeks like cushions: 0 to 1.
    stray = 0.0, howl = 0.0, jowl = 0.0,
    /// It is not quite here: the third lid slides over the eyes from the nose, and the lower one comes up. 0 to 1.
    haw = 0.0,
    /// A mouth so wide open that there is hardly any face left: 0 to 1.
    pop = 0.0,
    /// The light it has seen, behind it, and the little wheel on its forehead that goes round while it thinks: 0 to 1.
    halo = 0.0, wheel = 0.0,
    /// Head over heels (radians), and how far the whole cat is off the ground.
    flip = 0.0, air = 0.0,
    /// Held by the skin of its neck, 0 to 1.
    scruff = 0.0,
    /// How far the fur stands on end, and how far the lips are off the teeth: 0 to 1.
    puff = 0.0, snarl = 0.0,
    /// How far beside the middle it walks when it turns: a circle of this size.
    ring = 0.0,
    /// How far it is from grown up: 1 a kitten of a month, 0 a cat. All the other numbers are those of a cat: see `fitted`.
    young = 0.0,
    /// How much longer its back is than that of others, and its legs: see `Figure::long` and `Figure::legs`.
    long = 0.0, lanky = 0.0,
}
/// How far the chin is below the middle of the head.
const CHIN: f32 = 14.4;
impl Pose {
    pub fn aged(self, young: f32) -> Pose {
        Pose { young, ..self }
    }
    pub fn built(self, f: Figure) -> Pose {
        Pose { long: f.long(), lanky: f.legs(), ..self }
    }
    /// The same pose with a longer back. Hips and shoulders move apart along it, and take the paws below them along.
    fn drawn_out(&self) -> Pose {
        let mut p = *self;
        if p.long <= 0.0 {
            return p;
        }
        // One that sits up gets taller. One whose chest is down on the floor cannot get any lower.
        let (x, y) = ((p.chest_x - p.hip_x) * p.long, ((p.chest_y - p.hip_y) * p.long).min(0.0));
        for v in [&mut p.chest_x, &mut p.head_x, &mut p.fn_x, &mut p.ff_x] {
            *v += x;
        }
        for v in [&mut p.chest_y, &mut p.head_y] {
            *v += y;
        }
        for v in [&mut p.fn_y, &mut p.ff_y] {
            // Those that stand still do.
            *v += y * ((-*v - 4.0) / 12.0).clamp(0.0, 1.0);
        }
        // Its middle stays where it was.
        for v in [&mut p.hip_x, &mut p.chest_x, &mut p.head_x, &mut p.fn_x, &mut p.ff_x, &mut p.bn_x, &mut p.bf_x] {
            *v -= x / 2.0;
        }
        // Rolled up it makes a larger ring.
        p.coil /= 1.0 + 0.5 * p.long;
        p
    }
    /// The body of a kitten is that much smaller than its head would have it.
    pub fn small(&self) -> f32 {
        1.0 - 0.36 * self.young
    }
    /// The same pose on the body it really has. The head of a kitten is as large as that of a cat, in these units, and everything below it is small.
    pub fn fitted(&self) -> Pose {
        let mut p = self.drawn_out();
        if self.young <= 0.0 {
            return p;
        }
        let k = self.small();
        for v in [
            &mut p.hip_x, &mut p.hip_y, &mut p.hip_r, &mut p.chest_x, &mut p.chest_y, &mut p.chest_r, &mut p.head_x, &mut p.head_z, &mut p.arch, &mut p.fn_x, &mut p.fn_y, &mut p.ff_x, &mut p.ff_y,
            &mut p.bn_x, &mut p.bn_y, &mut p.bf_x, &mut p.bf_y, &mut p.spread, &mut p.hind, &mut p.tail_at, &mut p.ring,
        ] {
            *v *= k;
        }
        // What lies on the ground still does.
        p.head_y = (p.head_y + CHIN) * k - CHIN;
        // A short one, and it bends as far.
        p.tail_l *= k * (1.0 - 0.18 * self.young);
        p.coil /= k;
        p
    }
}

macro_rules! acts {
    ($($(#[$m:meta])* $a:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Act { $($(#[$m])* $a),+ }
        impl Act {
            pub const ALL: &'static [Act] = &[$(Act::$a),+];
        }
    };
}
acts! {
    Stand,
    Walk,
    Run,
    Sit,
    Groom,
    Loaf,
    Sleep,
    Stretch,
    /// Low, with the hips swaying, right before a jump.
    Crouch,
    Jump,
    Fall,
    Land,
    /// Held by the scruff.
    Dangle,
    Flat,
    Wave,
    Cheer,
    Swipe,
    Knead,
    Meow,
    Purr,
    /// Looks over an edge from behind, paws on it.
    Peek,
    /// Head down over something tasty.
    Eat,
    // From here on: see `antics`.
    Yawn,
    /// Slowly, the way cats say that they like you.
    Blink,
    Tilt,
    Listen,
    LookUp,
    /// At birds.
    Chatter,
    /// Falls asleep while it sits.
    Nod,
    Hiccup,
    Sneeze,
    Sulk,
    Proud,
    Beckon,
    /// Gives you a paw.
    Five,
    Wash,
    Bib,
    Flank,
    Leg,
    Scratch,
    Shake,
    Sphinx,
    Side,
    Dream,
    Belly,
    /// Asleep on its back.
    Upside,
    Sprawl,
    Flop,
    Roll,
    Shy,
    Sniff,
    LookBack,
    Rub,
    Arch,
    Hiss,
    Startle,
    Beg,
    Meerkat,
    Dance,
    Box,
    /// At a post, upright.
    Claw,
    Trot,
    Sneak,
    Hop,
    Spin,
    Pounce,
    /// At the ground.
    Rake,
    Dig,
    Kick,
    Drink,
    /// Up the front of the bar, seen from behind.
    Climb,
    Wink,
    /// Forgot its tongue outside.
    Blep,
    Sing,
    Bow,
    /// With very large eyes.
    Plead,
    /// Holds its tail and combs it.
    Tail,
    /// Backwards, once round.
    Flip,
    Shiver,
    /// One paw on the ground, again and again: it is waiting.
    Tap,
    /// Whatever stands there has to go over the edge.
    Nudge,
    /// Its head on its paws.
    Chin,
    /// Sideways on the tips of its toes, twice as large as before.
    Crab,
    /// All its fur stands up, and it does not know why.
    Fluff,
    /// Round and round on the same spot.
    Circle,
    /// Too fast to stop.
    Skid,
    /// Claps its paws around a fly, and has a look.
    Catch,
    /// At the tip of its own tail.
    Bat,
    // Cats that everybody has seen on the internet: see `antics::meme`.
    /// Round and round, at full speed.
    Oiia,
    /// Mouth shut, mouth open.
    Pop,
    Cry,
    Huh,
    /// Happy, happy, happy.
    Happy,
    /// Its head goes with the music.
    Vibe,
    Grumpy,
    /// Shouted at over dinner.
    Scolded,
    /// Its eyes alone turn to you.
    SideEye,
    /// A smile, because one has to.
    Polite,
    Shock,
    /// Left paw, right paw, on the drums.
    Bongo,
    /// It has seen something tasty, and its mouth waters.
    Drool,
    /// Something is stuck in its throat.
    Cough,
    /// Its eyes roll up, and there is light.
    Ascend,
    /// Please wait.
    Load,
}
impl Act {
    /// How quickly the body gets into it, per second.
    pub fn haste(self) -> f32 {
        match self {
            Act::Walk | Act::Run | Act::Land | Act::Swipe | Act::Trot | Act::Sneak | Act::Hop => 26.0,
            Act::Startle
            | Act::Shake
            | Act::Sneeze
            | Act::Spin
            | Act::Box
            | Act::Scratch
            | Act::Dig
            | Act::Kick
            | Act::Chatter
            | Act::Pounce
            | Act::Flip
            | Act::Shiver
            | Act::Crab
            | Act::Circle
            | Act::Skid
            | Act::Oiia
            | Act::Pop
            | Act::Happy
            | Act::Shock
            | Act::Bongo
            | Act::Cough
            | Act::Catch => 24.0,
            Act::Jump | Act::Fall | Act::Dangle | Act::Crouch | Act::Flat => 18.0,
            Act::Loaf | Act::Sleep | Act::Stretch | Act::Sphinx | Act::Side | Act::Dream | Act::Upside | Act::Sprawl | Act::Sulk | Act::Chin => 6.0,
            _ => 11.0,
        }
    }
}

fn ease(a: f32, b: f32, t: f32) -> f32 {
    let k = ((t - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// The front paws reach for the ground, the rump is still up, and it looks where it is going.
fn reaching() -> Pose {
    Pose {
        hip_x: -13.0,
        hip_y: -43.0,
        chest_x: 9.0,
        chest_y: -29.0,
        head_x: 21.0,
        head_y: -45.0,
        nod: 0.6,
        arch: 3.0,
        fn_x: 21.0,
        ff_x: 14.0,
        bn_x: -19.0,
        bn_y: -19.0,
        bf_x: -11.0,
        bf_y: -16.0,
        spread: 8.0,
        tail_a: -1.35,
        bend: -0.35,
        curl: 0.5,
        tail_l: 49.0,
        wag: 0.25,
        ear_l: 0.35,
        ear_r: 0.35,
        pupil: 0.9,
        ..Pose::default()
    }
}
/// In the air on its way down: all four legs out, and `near` the ground (0 to 1) it gets its paws below it.
pub fn falling(t: f32, near: f32) -> Pose {
    let s = (t * 17.0).sin();
    let free = Pose {
        hip_x: -17.0,
        hip_y: -31.0,
        chest_x: 11.0,
        chest_y: -30.0,
        head_x: 19.0,
        head_y: -52.0,
        nod: 0.4,
        fn_x: 28.0 + s * 3.0,
        fn_y: -9.0 - s * 3.0,
        ff_x: 17.0 - s * 3.0,
        ff_y: -5.0 + s * 3.0,
        bn_x: -31.0 - s * 3.0,
        bn_y: -11.0 + s * 3.0,
        bf_x: -20.0 + s * 3.0,
        bf_y: -7.0 - s * 3.0,
        spread: 9.0,
        hind: 9.0,
        tail_a: -1.9 + s * 0.35,
        bend: -0.3,
        curl: 0.8,
        wag: 0.3,
        ear_l: 0.45,
        ear_r: 0.45,
        pupil: 0.9,
        ..Pose::default()
    };
    free.toward(&reaching(), ease(0.0, 0.85, near))
}
/// How long it takes to come down and get up again.
pub fn landing_time(hard: f32) -> f32 {
    0.32 + 0.5 * hard
}
/// Down on the front paws, then on all four, deep into the knees, and up again. `hard` and `slide`, how far it is carried on, are 0 to 1.
pub fn landing(t: f32, hard: f32, slide: f32) -> Pose {
    let u = t / landing_time(hard);
    let deep = Pose {
        hip_x: -15.0 - 2.0 * slide,
        hip_y: -27.0 + 11.0 * hard,
        chest_x: 8.0 - 3.0 * slide,
        chest_y: -28.0 + 14.5 * hard,
        head_x: 18.0 - 2.0 * slide,
        head_y: -54.0 + 26.0 * hard,
        nod: 0.3,
        fn_x: 21.0 + 7.0 * slide,
        ff_x: 14.0 + 7.0 * slide,
        bn_x: -23.0 + 9.0 * slide,
        bf_x: -14.0 + 9.0 * slide,
        spread: 6.2 + 3.5 * hard,
        hind: 6.8 + 3.0 * hard,
        wide: 1.0 + 0.12 * hard,
        high: 1.0 - 0.1 * hard,
        // The tail goes on up when the rest has stopped.
        tail_a: -1.75,
        bend: 0.25,
        curl: 0.5,
        tail_l: 49.0,
        wag: 0.3,
        ear_l: 0.5 * hard,
        ear_r: 0.5 * hard,
        eye: 1.0 - 0.75 * hard,
        pupil: 0.8,
        lips: -0.4 * hard,
        ..Pose::default()
    };
    // A little too far up, and back.
    let up = Pose { hip_y: -28.5, chest_y: -31.0, head_y: -59.0, high: 1.03, wide: 0.98, spread: 6.8, pupil: 0.75, ..Pose::default() };
    let down = reaching().toward(&deep, ease(0.02, 0.19, u));
    down.toward(&up, ease(0.5, 0.82, u)).toward(&Pose::default(), ease(0.82, 1.0, u))
}

pub fn sitting() -> Pose {
    Pose {
        hip_x: -8.0,
        hip_y: -16.5,
        hip_r: 17.5,
        chest_x: 1.0,
        chest_y: -29.0,
        chest_r: 13.5,
        head_x: 4.0,
        head_y: -55.0,
        turn: 0.25,
        front: 0.45,
        fn_x: 9.0,
        ff_x: 8.0,
        bn_x: 1.0,
        bf_x: 0.0,
        spread: 4.8,
        hind: 11.0,
        tail_a: 2.75,
        bend: 1.0,
        curl: 0.4,
        tail_at: 12.0,
        tail_l: 46.0,
        wag: 0.1,
        ..Pose::default()
    }
}

/// Where a paw is, `at` strides into the walk: how far ahead, and how high. It is on the ground for `duty` of a stride, and there it
/// stays where it is while the cat moves on over it. Then it swings ahead in an arc and is slowing down already when it lands.
pub fn foot(at: f32, duty: f32, reach: f32, lift: f32) -> (f32, f32) {
    let p = at.rem_euclid(1.0);
    if p < duty {
        return (reach * (1.0 - 2.0 * p / duty), 0.0);
    }
    let q = (p - duty) / (1.0 - duty);
    let m = (-2.0 * (1.0 - duty) / duty).max(-1.7);
    let (q2, q3) = (q * q, q * q * q);
    let x = -(2.0 * q3 - 3.0 * q2 + 1.0) + (3.0 * q2 - 2.0 * q3) + m * (q3 - 2.0 * q2 + q) + m * (q3 - q2);
    (reach * x, -lift * (PI * q.powf(0.85)).sin().max(0.0))
}

/// What the body does `t` seconds into something. `stride` counts steps, so that paws do not slide.
pub fn pose(act: Act, t: f32, stride: f32) -> Pose {
    let breath = (t * 2.2).sin();
    let base = Pose { chest_r: 13.0 + breath * 0.3, head_y: -56.0 + breath * 0.5, ..Pose::default() };
    match act {
        Act::Stand => base,
        Act::Walk => {
            // One paw after the other: back, front, and then the other side.
            let step = |shift: f32, lift: f32| foot(stride + shift, 0.62, 12.0, lift);
            let (bn, fnear, bf, ffar) = (step(0.0, 5.5), step(0.75, 6.5), step(0.5, 5.5), step(0.25, 6.5));
            let a = stride * TAU;
            // The hips sink on the side whose leg swings, the shoulders a little later, and the head stays calm.
            let (hips, chest) = ((2.0 * a - 0.6).sin(), (2.0 * a + 1.0).sin());
            Pose {
                front: -0.2,
                roll: a.sin() * 0.05,
                fn_x: 12.0 + fnear.0,
                fn_y: fnear.1,
                ff_x: 11.0 + ffar.0,
                ff_y: ffar.1,
                bn_x: -16.0 + bn.0,
                bn_y: bn.1,
                bf_x: -15.0 + bf.0,
                bf_y: bf.1,
                hip_x: -15.0 + a.cos() * 0.6,
                hip_y: -27.4 + hips * 0.9,
                chest_y: -28.2 + chest * 0.9,
                head_x: 15.5 + (2.0 * a + 0.4).cos() * 0.8,
                head_y: -54.5 + (2.0 * a + 0.2).sin() * 0.8,
                head_a: -a.sin() * 0.03,
                turn: 0.62,
                spread: 5.0,
                hind: 5.6,
                tail_a: -1.95 + (a - 0.9).sin() * 0.09,
                bend: 0.1 + (a - 1.9).sin() * 0.16,
                curl: 0.75 + (a - 2.9).sin() * 0.25,
                wag: 0.06,
                ..base
            }
        }
        Act::Run => {
            // A gallop: the hind legs push, the front legs catch, and the back bends and stretches between them.
            let leg = |shift: f32, reach: f32, lift: f32| foot(stride + shift, 0.36, reach, lift);
            let (bn, bf, fnear, ffar) = (leg(0.0, 16.0, 9.0), leg(-0.09, 16.0, 9.0), leg(-0.48, 16.0, 11.0), leg(-0.58, 16.0, 11.0));
            let a = stride * TAU;
            let long = (a - 2.8).cos();
            let up = (2.0 * a - 0.4).cos();
            let pitch = (a - 0.5).sin();
            Pose {
                front: -0.25,
                hip_x: -16.0 - long * 3.4,
                hip_y: -25.5 - up * 1.8 + pitch * 1.8,
                chest_x: 12.5 + long * 3.0,
                chest_y: -25.5 - up * 1.8 - pitch * 2.0,
                arch: (-long).max(0.0) * 4.0,
                head_x: 25.0 + long * 2.4,
                head_y: -46.0 - up * 1.5 - pitch * 1.2,
                turn: 0.8,
                fn_x: 15.0 + fnear.0,
                fn_y: fnear.1,
                ff_x: 14.0 + ffar.0,
                ff_y: ffar.1,
                bn_x: -14.0 + bn.0,
                bn_y: bn.1,
                bf_x: -13.0 + bf.0,
                bf_y: bf.1,
                spread: 5.0,
                hind: 5.6,
                tail_a: -2.75 + pitch * 0.12,
                bend: 0.4 + (a - 1.6).sin() * 0.25,
                curl: -0.2 + (a - 2.6).sin() * 0.3,
                wag: 0.05,
                ear_l: 0.25,
                ear_r: 0.25,
                pupil: 0.8,
                ..base
            }
        }
        Act::Sit => Pose { chest_r: 13.5 + breath * 0.35, head_y: -55.0 + breath * 0.5, ..sitting() },
        Act::Groom => {
            let lick = (t * 7.0).sin();
            Pose {
                fn_x: 17.0,
                fn_y: -43.0 + lick * 2.5,
                spread: 6.0,
                head_x: 5.0,
                head_y: -53.0 + lick * 1.6,
                head_a: 0.2,
                turn: 0.35,
                nod: 0.6,
                eye: 0.0,
                glad: 0.15,
                mouth: 0.25 + lick * 0.2,
                ..sitting()
            }
        }
        Act::Loaf => Pose {
            hip_x: -12.0,
            hip_y: -14.5 - breath * 0.4,
            hip_r: 15.0 + breath * 0.4,
            chest_x: 8.0,
            chest_y: -13.0,
            chest_r: 13.0,
            head_x: 14.0,
            head_y: -31.0 + breath * 0.7,
            turn: 0.3,
            nod: 0.25,
            legs: 0.0,
            fn_x: 14.0,
            ff_x: 6.0,
            bn_x: -14.0,
            bf_x: -6.0,
            tail_a: 0.5,
            bend: -0.5,
            curl: -0.5,
            tail_at: 14.0,
            tail_l: 34.0,
            tail_front: 1.0,
            wag: 0.05,
            eye: 0.62,
            ..base
        },
        Act::Sleep => Pose {
            hip_x: -8.0,
            hip_y: -16.0 - breath * 0.6,
            hip_r: 17.0 + breath * 0.6,
            chest_x: 7.0,
            chest_y: -13.5,
            chest_r: 14.0,
            head_x: 13.0,
            head_y: -20.0 + breath * 0.5,
            head_a: 0.22,
            turn: 0.35,
            nod: 0.6,
            legs: 0.0,
            fn_x: 12.0,
            ff_x: 5.0,
            bn_x: -10.0,
            bf_x: -4.0,
            tail_a: 0.5,
            bend: -0.4,
            curl: -0.9,
            tail_at: 16.0,
            tail_l: 45.0,
            tail_front: 1.0,
            wag: 0.03,
            ear_l: -0.1,
            ear_r: 0.18,
            eye: 0.0,
            ..base
        },
        Act::Stretch => {
            let s = (t * 3.0).sin() * 1.2;
            Pose {
                hip_x: -16.0,
                hip_y: -32.0 - s,
                hip_r: 14.0,
                chest_x: 11.0,
                chest_y: -13.0,
                chest_r: 12.0,
                head_x: 21.0,
                head_y: -28.0 + s * 0.6,
                head_a: -0.12,
                fn_x: 35.0,
                ff_x: 29.0,
                bn_x: -19.0,
                bf_x: -12.0,
                tail_a: -1.6,
                bend: 0.4,
                curl: -1.4,
                eye: 0.0,
                glad: 0.8,
                mouth: if t > 0.5 && t < 1.5 { 0.8 } else { 0.0 },
                ear_l: 0.35,
                ear_r: 0.35,
                ..base
            }
        }
        Act::Eat => {
            let bite = (t * 9.0).sin();
            Pose {
                hip_x: -13.0,
                hip_y: -21.0,
                hip_r: 15.0,
                chest_x: 9.0,
                chest_y: -17.5,
                chest_r: 12.5,
                head_x: 22.0,
                head_y: -24.0 + bite * 1.3,
                turn: 0.55,
                nod: 1.1,
                fn_x: 13.0,
                ff_x: 8.0,
                bn_x: -14.0,
                bf_x: -7.0,
                tail_a: -2.5,
                wag: 0.3,
                eye: 0.0,
                glad: 0.9,
                mouth: 0.25 + bite * 0.25,
                ..base
            }
        }
        Act::Crouch => {
            let sway = (t * 19.0).sin() * 2.2;
            Pose {
                hip_x: -15.0 + sway,
                hip_y: -22.0,
                chest_x: 9.0,
                chest_y: -14.0,
                chest_r: 12.0,
                head_x: 19.0,
                head_y: -31.0,
                nod: -0.25,
                turn: 0.5,
                fn_x: 19.0,
                ff_x: 12.0,
                bn_x: -14.0,
                bf_x: -6.0,
                tail_a: -2.8,
                bend: 0.8,
                curl: 0.4,
                wag: 0.45,
                pupil: 0.86,
                ear_l: 0.12,
                ear_r: 0.12,
                ..base
            }
        }
        Act::Jump => Pose {
            hip_x: -18.0,
            hip_y: -24.0,
            chest_x: 11.0,
            chest_y: -29.0,
            chest_r: 12.5,
            head_x: 21.0,
            head_y: -53.0,
            turn: 0.6,
            nod: -0.2,
            fn_x: 32.0,
            fn_y: -28.0,
            ff_x: 26.0,
            ff_y: -21.0,
            bn_x: -34.0,
            bn_y: -8.0,
            bf_x: -28.0,
            bf_y: -4.0,
            tail_a: 2.75,
            bend: 0.4,
            curl: 0.2,
            wag: 0.1,
            pupil: 0.8,
            ear_l: 0.2,
            ear_r: 0.2,
            wide: 1.03,
            ..base
        },
        Act::Fall => Pose {
            hip_x: -15.0,
            hip_y: -33.0,
            chest_x: 9.0,
            chest_y: -28.0,
            head_x: 16.0,
            head_y: -51.0,
            nod: 0.4,
            fn_x: 22.0,
            fn_y: -4.0,
            ff_x: 13.0,
            ff_y: -2.0,
            bn_x: -26.0,
            bn_y: -14.0,
            bf_x: -17.0,
            bf_y: -11.0,
            tail_a: -1.9,
            bend: -0.3,
            curl: 0.8,
            wag: 0.3,
            pupil: 0.8,
            ..base
        },
        Act::Land => Pose {
            hip_x: -14.0,
            hip_y: -18.0,
            chest_x: 9.0,
            chest_y: -16.0,
            head_x: 15.0,
            head_y: -38.0,
            nod: 0.3,
            fn_x: 18.0,
            ff_x: 9.0,
            bn_x: -22.0,
            bf_x: -13.0,
            tail_a: -2.3,
            wide: 1.12,
            high: 0.88,
            eye: 0.0,
            glad: 0.9,
            ..base
        },
        Act::Dangle => {
            // By the scruff, as its mother did it: the back level, and everything else hangs down.
            let s = (t * 5.0).sin();
            Pose {
                scruff: 1.0,
                hip_x: -14.0,
                hip_y: -33.0,
                chest_x: 12.0,
                chest_y: -38.0,
                head_x: 28.0,
                head_y: -45.0,
                turn: 0.22,
                nod: 0.45,
                fn_x: 13.0 + s * 1.4,
                fn_y: -4.0,
                ff_x: 17.0 - s * 1.4,
                ff_y: -6.0,
                bn_x: -12.0 - s * 1.8,
                bn_y: -1.5,
                bf_x: -7.0 + s * 1.8,
                bf_y: -3.5,
                tail_a: 2.2,
                bend: -0.5,
                curl: -0.6,
                tail_l: 34.0,
                wag: 0.25,
                pupil: 0.84,
                ear_l: 0.35,
                ear_r: 0.35,
                ..base
            }
        }
        Act::Flat => {
            // On its back, paws in the air.
            let s = (t * 6.0).sin();
            Pose {
                front: 0.1,
                roll: 2.75,
                hip_x: -14.0,
                hip_y: -25.0,
                hip_r: 13.0,
                chest_x: 5.0,
                chest_y: -25.0,
                chest_r: 12.0,
                head_x: 22.0,
                head_y: -26.0,
                turn: 0.0,
                head_a: -3.95 + s * 0.08,
                nod: -1.5,
                fn_x: 9.0 + s * 1.5,
                fn_y: 0.0,
                ff_x: 6.0 - s * 1.5,
                ff_y: 0.0,
                bn_x: -17.0 - s * 1.5,
                bn_y: 0.0,
                bf_x: -14.0 + s * 1.5,
                bf_y: 0.0,
                tail_a: 2.9,
                bend: 0.5,
                curl: 0.3,
                tail_at: 6.0,
                tail_l: 40.0,
                dizzy: 1.0,
                ear_l: 0.4,
                ear_r: 0.4,
                mouth: 0.35,
                ..base
            }
        }
        Act::Wave => {
            let s = (t * 9.0).sin();
            Pose { fn_x: 6.0, fn_y: -50.0 - s * 3.0, front: 0.75, spread: 24.0 + s * 3.0, head_a: -0.1, head_x: 3.0, ..sitting() }
        }
        Act::Cheer => {
            let s = (t * 8.0).sin();
            Pose {
                front: 0.8,
                hip_x: -1.0,
                hip_y: -20.0,
                hip_r: 14.5,
                chest_x: 0.0,
                chest_y: -35.0 - s,
                chest_r: 12.5,
                head_x: 2.0,
                head_y: -60.0 - s * 1.5,
                turn: 0.1,
                fn_x: 6.0,
                fn_y: -52.0 - s * 4.0,
                ff_x: 6.0,
                ff_y: -52.0 + s * 4.0,
                spread: 24.0,
                bn_x: 3.0,
                bf_x: 1.0,
                hind: 8.0,
                tail_a: 2.6,
                bend: 1.2,
                curl: 0.6,
                tail_at: 10.0,
                mouth: 0.5,
                ..base
            }
        }
        Act::Swipe => {
            // Quick out, slow back.
            let k = (t * 2.6).fract();
            let out = if k < 0.22 { k / 0.22 } else { 1.0 - (k - 0.22) / 0.78 };
            Pose {
                chest_y: -23.0,
                hip_y: -24.0,
                head_x: 17.0 + out * 2.0,
                head_y: -47.0 + out * 2.0,
                nod: 0.55,
                turn: 0.65,
                fn_x: 17.0 + out * 19.0,
                fn_y: -17.0 + out * 15.0,
                pupil: 0.85,
                wag: 0.4,
                tail_a: -2.3,
                ..base
            }
        }
        Act::Knead => {
            let s = (t * 6.0).sin();
            Pose {
                chest_y: -22.0 + s.abs(),
                hip_y: -25.0,
                head_x: 14.0,
                head_y: -47.0 + s.abs() * 1.5,
                fn_x: 17.0,
                fn_y: -(s.max(0.0)) * 8.0,
                ff_x: 7.0,
                ff_y: -((-s).max(0.0)) * 8.0 - 1.0,
                eye: 0.0,
                glad: 1.0,
                nod: 0.35,
                ..base
            }
        }
        Act::Meow => {
            let s = (t * 14.0).sin() * 0.12;
            Pose { mouth: 0.9 + s, head_a: -0.16, nod: -0.45, eye: 0.0, glad: 0.9, chest_y: -30.0, head_y: -58.0, ..base }
        }
        Act::Purr => Pose { head_a: 0.12 * (t * 2.4).sin(), head_y: -57.0 + breath, eye: 0.0, glad: 1.0, wag: 0.2, ..sitting() },
        Act::Peek => Pose {
            front: 1.0,
            hip_x: -12.0,
            hip_y: 12.0,
            chest_x: -8.0,
            chest_y: 4.0,
            head_x: 0.0,
            head_y: -17.0 + breath,
            turn: 0.0,
            nod: 0.1,
            fn_x: 13.0,
            ff_x: 13.0,
            spread: 15.5,
            tail_l: 1.0,
            pupil: 0.8,
            ..base
        },
        _ => crate::antics::antic(act, t, stride),
    }
}

/// The shortest way round from one angle to another.
pub fn round(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pose_is_sound() {
        for a in Act::ALL.iter().copied() {
            for i in 0..200 {
                let p = pose(a, i as f32 * 0.05, i as f32 * 0.07);
                assert!(p.all().iter().all(|v| v.is_finite() && v.abs() < 120.0), "{a:?}");
                assert!((0.0..=1.0).contains(&p.eye) && (0.0..=1.2).contains(&p.mouth), "{a:?}");
                // On the ground: no paw goes through the floor.
                assert!([p.fn_y, p.ff_y, p.bn_y, p.bf_y].iter().all(|y| *y <= 0.01), "{a:?}");
            }
        }
    }
    #[test]
    fn every_antic_has_a_pose_of_its_own() {
        for (i, a) in Act::ALL.iter().enumerate() {
            for b in &Act::ALL[i + 1..] {
                assert!((0..20).any(|k| pose(*a, k as f32 * 0.1, 0.1) != pose(*b, k as f32 * 0.1, 0.1)), "{a:?} {b:?}");
            }
        }
        assert!(Act::ALL.len() >= 84);
    }
    #[test]
    fn paws_do_not_slide() {
        use crate::skits::Gait;
        for g in Gait::ALL {
            let (mut on, mut sum) = (0, 0.0);
            for i in 0..400 {
                let (a, b) = (i as f32 / 400.0, (i + 1) as f32 / 400.0);
                let (p, q) = (pose(g.act(), 1.0, a), pose(g.act(), 1.0, b));
                for (x0, y0, x1, y1) in [(p.fn_x, p.fn_y, q.fn_x, q.fn_y), (p.bn_x, p.bn_y, q.bn_x, q.bn_y), (p.ff_x, p.ff_y, q.ff_x, q.ff_y), (p.bf_x, p.bf_y, q.bf_x, q.bf_y)] {
                    if y0 == 0.0 && y1 == 0.0 {
                        // Seen from where you are, a paw goes back as far as the cat goes ahead.
                        on += 1;
                        sum += (x0 - x1) * (crate::cat::ASIDE + p.front).cos() * 400.0;
                    }
                }
            }
            let (_, stride) = g.speed();
            assert!(on > 300 && (sum / on as f32 / stride - 1.0).abs() < 0.03, "{g:?}: {} instead of {stride}", sum / on as f32);
        }
    }
    /// The body of a kitten is small all over: its paws are on the ground where those of a cat are, and its chin as well.
    #[test]
    fn a_kitten_does_the_same_on_a_smaller_body() {
        for a in Act::ALL {
            let p = pose(*a, 0.4, 0.3);
            assert_eq!(p.fitted(), p);
            let (y, f) = (p.aged(1.0), p.aged(1.0).fitted());
            let k = y.small();
            assert!((0.5..0.8).contains(&k) && (f.head_y + CHIN - (p.head_y + CHIN) * k).abs() < 1e-3);
            for (v, w) in [(p.fn_x, f.fn_x), (p.bn_y, f.bn_y), (p.hip_y, f.hip_y), (p.chest_r, f.chest_r), (p.coil, f.coil * k * k)] {
                assert!((v * k - w).abs() < 1e-3, "{a:?}");
            }
            assert_eq!((f.eye, f.roll, f.mouth), (p.eye, p.roll, p.mouth));
        }
    }
    #[test]
    fn a_walking_cat_always_stands_on_two_paws() {
        for i in 0..100 {
            let p = pose(Act::Walk, 1.0, i as f32 / 100.0);
            assert!([p.fn_y, p.ff_y, p.bn_y, p.bf_y].iter().filter(|y| **y == 0.0).count() >= 2);
        }
    }
    #[test]
    fn poses_flow() {
        let (a, b) = (pose(Act::Sit, 0.0, 0.0), pose(Act::Run, 0.0, 0.0));
        assert_eq!((a.toward(&b, 0.0), a.toward(&b, 1.0).legs), (a, b.legs));
        let half = a.toward(&b, 0.5);
        assert!((half.head_x - (a.head_x + b.head_x) / 2.0).abs() < 1e-4);
    }
    #[test]
    fn angles_go_the_short_way() {
        assert!((round(3.0, -3.0) - (TAU - 6.0)).abs() < 1e-4);
    }
}
