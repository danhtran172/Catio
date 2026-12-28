//! The skeleton and what it does. A pose is a list of numbers, so one flows into the next, whatever the two are.
//!
//! A cat is about 100 units high. It stands on y = 0 and looks to the right; up is negative.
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
    hip_x = -15.0, hip_y = -27.0, hip_r = 14.0,
    chest_x = 9.0, chest_y = -28.5, chest_r = 13.0,
    head_x = 14.0, head_y = -56.0, head_a = 0.0,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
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
}
impl Act {
    #[cfg(test)]
    pub const ALL: [Act; 22] = [
        Act::Stand,
        Act::Walk,
        Act::Run,
        Act::Sit,
        Act::Groom,
        Act::Loaf,
        Act::Sleep,
        Act::Stretch,
        Act::Crouch,
        Act::Jump,
        Act::Fall,
        Act::Land,
        Act::Dangle,
        Act::Flat,
        Act::Wave,
        Act::Cheer,
        Act::Swipe,
        Act::Knead,
        Act::Meow,
        Act::Purr,
        Act::Peek,
        Act::Eat,
    ];
    /// How quickly the body gets into it, per second.
    pub fn haste(self) -> f32 {
        match self {
            Act::Walk | Act::Run | Act::Land | Act::Swipe => 26.0,
            Act::Jump | Act::Fall | Act::Dangle | Act::Crouch | Act::Flat => 18.0,
            Act::Loaf | Act::Sleep | Act::Stretch => 6.0,
            _ => 11.0,
        }
    }
}

fn sitting() -> Pose {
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

/// What the body does `t` seconds into something. `stride` counts steps, so that paws do not slide.
pub fn pose(act: Act, t: f32, stride: f32) -> Pose {
    let breath = (t * 2.2).sin();
    let base = Pose { chest_r: 13.0 + breath * 0.3, head_y: -56.0 + breath * 0.5, ..Pose::default() };
    match act {
        Act::Stand => base,
        Act::Walk => {
            let step = |shift: f32| {
                let a = (stride + shift) * TAU;
                (a.cos() * 7.5, -(a.sin().max(0.0)) * 6.5)
            };
            let (a, b, c, d) = (step(0.0), step(0.5), step(0.55), step(0.05));
            let bob = (stride * TAU * 2.0).sin();
            Pose {
                fn_x: 13.0 + a.0,
                fn_y: a.1,
                ff_x: 7.0 + b.0,
                ff_y: b.1 - 1.0,
                bn_x: -18.0 + c.0,
                bn_y: c.1,
                bf_x: -12.0 + d.0,
                bf_y: d.1 - 1.0,
                hip_y: -27.5 + bob * 1.2,
                chest_y: -28.5 - bob * 1.2,
                head_y: -55.5 - bob * 1.6,
                head_a: bob * 0.035,
                turn: 0.65,
                tail_a: -1.95 + (stride * TAU).sin() * 0.12,
                wag: 0.2,
                ..base
            }
        }
        Act::Run => {
            let a = stride * TAU;
            let (s, c) = (a.sin(), a.cos());
            Pose {
                rot: s * 0.13,
                hip_x: -18.0 - c * 3.0,
                hip_y: -25.0 - s * 2.0,
                chest_x: 13.0 + c * 3.0,
                chest_y: -25.0 + s * 2.0,
                head_x: 25.0 + c * 3.0,
                head_y: -47.0 + s * 2.0,
                turn: 0.8,
                fn_x: 19.0 + c * 16.0,
                fn_y: -4.0 - (s * 9.0).max(0.0),
                ff_x: 13.0 + (a - 0.5).cos() * 16.0,
                ff_y: -4.0 - ((a - 0.5).sin() * 9.0).max(0.0),
                bn_x: -21.0 - c * 15.0,
                bn_y: -4.0 - (-s * 9.0).max(0.0),
                bf_x: -16.0 - (a - 0.5).cos() * 15.0,
                bf_y: -4.0 - ((-(a - 0.5).sin()) * 9.0).max(0.0),
                tail_a: -2.7,
                bend: 0.5,
                curl: -0.2,
                wag: 0.35,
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
            let s = (t * 5.0).sin();
            Pose {
                front: 0.55,
                hip_x: 1.0,
                hip_y: -25.0,
                hip_r: 13.5,
                chest_x: 0.0,
                chest_y: -43.0,
                chest_r: 12.0,
                head_x: 2.0,
                head_y: -67.0,
                turn: 0.1,
                nod: 0.1,
                fn_x: 13.0 + s,
                fn_y: -36.0,
                ff_x: 13.0 - s,
                ff_y: -36.0,
                bn_x: 9.0 - s * 1.6,
                bn_y: -9.0,
                bf_x: 9.0 + s * 1.6,
                bf_y: -9.0,
                spread: 7.0,
                tail_a: 1.9,
                bend: -0.8,
                curl: -0.9,
                tail_at: 9.0,
                tail_l: 34.0,
                wag: 0.3,
                pupil: 0.84,
                ear_l: 0.3,
                ear_r: 0.3,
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
        for a in Act::ALL {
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
