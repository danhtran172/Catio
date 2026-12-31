//! The one breed that looks like a rabbit. It has the skeleton of a cat, so it does whatever a cat does; but how it gets about, how it sits and what it does when it is
//! glad or alarmed it has from the rabbits: here is what is different.
//!
//! Its ears are long, and `ear_l` and `ear_r` mean something else for them: 0 is up, 1 laid down on its back, and -1.7 pulled down before its face.
use crate::pose::{foot, pose as cats, Act, Pose};
use crate::skits::Gait;
use std::f32::consts::{PI, TAU};

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// Up from `a` to `b`, and down again from `c` to `d`.
fn hold(a: f32, b: f32, c: f32, d: f32, x: f32) -> f32 {
    ease(a, b, x) - ease(c, d, x)
}
/// Half a wave from `a` to `b`, and nothing elsewhere.
fn hump(a: f32, b: f32, x: f32) -> f32 {
    (((x - a) / (b - a)).clamp(0.0, 1.0) * PI).sin()
}

/// Units in a second, and in one stride: see `Gait::speed`.
pub fn speed(g: Gait) -> (f32, f32) {
    match g {
        Gait::Walk => (62.0, 31.8),
        Gait::Run => (330.0, 129.5),
        Gait::Trot => (128.0, 64.2),
        Gait::Sneak => (36.0, 25.4),
        Gait::Hop => (140.0, 73.3),
    }
}
/// A rabbit does not glide along: it gathers itself, and off it goes. How fast it is right now, `at` strides into it; on average that is 1.
pub fn beat(g: Gait, at: f32) -> f32 {
    let much = match g {
        Gait::Walk | Gait::Sneak => 0.62,
        Gait::Trot | Gait::Hop => 0.55,
        Gait::Run => 0.12,
    };
    // Slowest when it has just gathered itself. It spends more time there, and the root makes up for that.
    (1.0 - much * (at * TAU).cos()) / (1.0f32 - much * much).sqrt()
}
/// How much shorter or longer the hops have to be, with so far to go, for the last one to end where it wants to be: with all four paws on the ground.
pub fn fit(at: f32, left: f32) -> f32 {
    let on = at.rem_euclid(1.0);
    // However near it is, one hop it takes, if only a tiny one.
    let to = (on + left).round().max(if on.max(left) > 0.1 { 1.0 } else { 0.0 });
    (left / (to - on).max(1e-3)).clamp(0.2, 1.7)
}

/// Gathered, its back round, its large feet flat on the ground.
fn sits(breath: f32) -> Pose {
    Pose {
        front: 0.22,
        hip_x: -10.0,
        hip_y: -18.0 - breath * 0.2,
        hip_r: 17.0 + breath * 0.35,
        chest_x: 6.5,
        chest_y: -20.0,
        chest_r: 12.6 + breath * 0.3,
        head_x: 14.5,
        head_y: -41.0 + breath * 0.5,
        turn: 0.3,
        fn_x: 14.5,
        ff_x: 12.5,
        bn_x: -5.0,
        bf_x: -4.0,
        spread: 4.8,
        hind: 10.0,
        tail_a: -2.2,
        bend: 0.0,
        curl: 0.0,
        tail_at: 8.0,
        wag: 0.05,
        ..Pose::default()
    }
}
/// On its hind feet, its paws before its chest.
fn upright(breath: f32) -> Pose {
    Pose {
        front: 0.5,
        hip_x: -3.0,
        hip_y: -19.0,
        hip_r: 16.4,
        chest_x: 1.0,
        chest_y: -38.0,
        chest_r: 11.8 + breath * 0.3,
        head_x: 4.0,
        head_y: -60.0 + breath * 0.5,
        turn: 0.15,
        fn_x: 12.0,
        fn_y: -33.0,
        ff_x: 12.0,
        ff_y: -33.0,
        spread: 4.6,
        bn_x: 3.0,
        bf_x: 2.0,
        hind: 9.5,
        tail_a: 2.9,
        bend: 0.0,
        curl: 0.0,
        tail_at: 10.0,
        ..Pose::default()
    }
}
/// Hops: both hind feet push, it flies, the front paws come down one after the other, and the hind feet land before them. `high` is how high it goes.
fn hops(at: f32, reach: (f32, f32), high: f32) -> Pose {
    const DUTY: f32 = 0.30;
    let p = at.rem_euclid(1.0);
    let back = foot(at, DUTY, reach.0, 9.0);
    let (near, far) = (foot(at + 0.42, DUTY, reach.1, 11.0), foot(at + 0.36, DUTY, reach.1, 11.0));
    let off = hump(0.31, 0.57, p);
    // Up with the front as it pushes off, down with it as it lands, and then the hind part comes after, over a round back.
    let rears = hump(0.10, 0.52, p);
    let tips = hump(0.55, 0.99, p);
    let low = hump(-0.18, 0.24, p) + hump(0.82, 1.24, p);
    Pose {
        front: -0.15,
        hip_x: -12.0 - 5.0 * rears + 4.0 * tips,
        hip_y: -21.0 - 9.0 * tips + 2.6 * low + 0.5 * rears,
        hip_r: 16.0,
        chest_x: 8.5 + 3.5 * rears - 1.5 * tips,
        chest_y: -22.0 - 9.0 * rears + 2.5 * tips + 1.6 * low,
        chest_r: 12.4,
        arch: 5.0 * tips,
        head_x: 18.0 + 4.0 * rears,
        head_y: -42.5 - 10.0 * rears + 3.0 * tips + 2.0 * low,
        nod: -0.12 * rears + 0.18 * tips,
        turn: 0.6,
        air: high * off,
        fn_x: 15.0 + near.0,
        fn_y: near.1,
        ff_x: 14.0 + far.0,
        ff_y: far.1,
        bn_x: -8.5 + back.0,
        bn_y: back.1,
        bf_x: -7.5 + back.0,
        bf_y: back.1,
        spread: 4.6,
        hind: 7.6,
        // They lag behind: down on the way up, and up on the way down.
        ear_l: 0.30 + 0.42 * hump(0.16, 0.64, p) - 0.24 * hump(0.60, 1.0, p),
        ear_r: 0.34 + 0.42 * hump(0.20, 0.68, p) - 0.24 * hump(0.64, 1.0, p),
        tail_a: -2.0,
        bend: 0.0,
        curl: 0.0,
        tail_at: 6.0,
        wag: 0.05,
        pupil: 0.72,
        ..Pose::default()
    }
}
/// One small step: the front paws reach out one after the other, and then the hind part comes after them in one hop.
fn steps(at: f32, reach: f32, lift: f32) -> Pose {
    const DUTY: f32 = 0.68;
    let p = at.rem_euclid(1.0);
    let (near, far, back) = (foot(at + 0.68, DUTY, reach, 6.0), foot(at + 0.59, DUTY, reach, 6.0), foot(at + 0.16, DUTY, reach, lift));
    let long = hold(0.05, 0.40, 0.50, 0.90, p);
    let up = hump(0.46, 0.90, p);
    Pose {
        front: -0.2,
        hip_x: -12.0 - 3.5 * long + 1.5 * up,
        hip_y: -19.0 - 1.0 * long - 6.0 * up,
        hip_r: 16.6,
        chest_x: 7.0 + 4.0 * long,
        chest_y: -20.0 + 1.4 * long,
        chest_r: 12.4,
        arch: 3.5 * up,
        head_x: 15.5 + 5.0 * long,
        head_y: -41.0 + 3.0 * long + 1.2 * up,
        nod: 0.12 * long,
        turn: 0.62,
        fn_x: 15.0 + near.0,
        fn_y: near.1,
        ff_x: 14.0 + far.0,
        ff_y: far.1,
        bn_x: -12.5 + back.0,
        bn_y: back.1,
        bf_x: -11.5 + back.0,
        bf_y: back.1,
        spread: 4.6,
        hind: 8.6,
        ear_l: 0.10 + 0.22 * hump(0.5, 1.0, p),
        ear_r: 0.14 + 0.22 * hump(0.54, 1.0, p),
        tail_a: -2.1,
        bend: 0.0,
        curl: 0.0,
        tail_at: 7.0,
        wag: 0.05,
        ..Pose::default()
    }
}

/// The same as `pose::pose`, for this one.
pub fn pose(act: Act, t: f32, stride: f32) -> Pose {
    let breath = (t * 2.6).sin();
    // Now and then one ear turns, because there was something.
    let flick = hump(2.9, 3.15, t % 4.3) + hump(3.2, 3.4, t % 4.3) * 0.7;
    let own = match act {
        Act::Stand => Pose { front: 0.0, hip_x: -13.0, hip_y: -19.5, chest_x: 8.5, chest_y: -21.5, head_x: 18.0, head_y: -43.5 + breath * 0.5, bn_x: -9.0, bf_x: -8.0, ff_x: 14.0, fn_x: 16.0, ear_r: 0.05 + 0.4 * flick, turn: 0.45, ..sits(breath) },
        Act::Sit => Pose { ear_l: 0.02, ear_r: 0.10 + 0.4 * flick, ..sits(breath) },
        Act::Walk => steps(stride, 11.55, 8.0),
        Act::Sneak => {
            // Flat on the ground, with its ears down so that nobody sees them.
            let p = steps(stride, 9.23, 5.0);
            Pose { hip_y: p.hip_y + 2.5, chest_y: p.chest_y + 5.5, head_y: p.head_y + 12.0, head_x: p.head_x + 3.0, ear_l: 0.86, ear_r: 0.92, pupil: 0.86, arch: 0.0, ..p }
        }
        Act::Hop => hops(stride, (12.0, 12.0), 13.0),
        // Pleased with itself.
        Act::Trot => {
            let p = hops(stride, (10.5, 10.5), 8.0);
            Pose { eye: 0.0, glad: 1.0, head_y: p.head_y - 1.5, nod: p.nod - 0.12, ear_l: p.ear_l - 0.2, ear_r: p.ear_r - 0.2, ..p }
        }
        Act::Run => {
            // Twice off the ground in every stride: once stretched out as far as it goes, and once with its hind feet far ahead of the front ones.
            const DUTY: f32 = 0.20;
            let p = stride.rem_euclid(1.0);
            let back = foot(stride, DUTY, 13.6, 12.0);
            let (near, far) = (foot(stride - 0.47, DUTY, 13.6, 13.0), foot(stride - 0.54, DUTY, 13.6, 13.0));
            let a = stride * TAU;
            let long = (a - 2.1).cos();
            Pose {
                front: -0.25,
                hip_x: -14.0 - 5.0 * long,
                hip_y: -21.5 - 3.5 * (-long).max(0.0),
                hip_r: 15.4,
                chest_x: 11.0 + 5.0 * long,
                chest_y: -22.5 - 3.0 * (a - 1.3).cos(),
                chest_r: 12.0,
                arch: 6.0 * (-long).max(0.0),
                head_x: 22.0 + 5.0 * long,
                head_y: -38.0 - 3.0 * (a - 1.1).cos(),
                turn: 0.8,
                air: 10.0 * hump(0.21, 0.47, p) + 5.0 * hump(0.75, 0.99, p),
                fn_x: 17.0 + near.0,
                fn_y: near.1,
                ff_x: 15.0 + far.0,
                ff_y: far.1,
                bn_x: -8.0 + back.0,
                bn_y: back.1,
                bf_x: -6.5 + back.0,
                bf_y: back.1,
                spread: 4.6,
                hind: 7.4,
                ear_l: 0.86 + 0.10 * (a - 3.0).cos(),
                ear_r: 0.92 + 0.10 * (a - 3.4).cos(),
                pupil: 0.82,
                tail_a: -2.3,
                bend: 0.0,
                curl: 0.0,
                tail_at: 6.0,
                wag: 0.05,
                ..Pose::default()
            }
        }
        // All of it goes into its hind legs.
        Act::Crouch => Pose {
            hip_x: -11.0 + (t * 23.0).sin() * 0.9,
            hip_y: -16.5,
            chest_y: -16.5,
            chest_x: 7.5,
            head_x: 17.0,
            head_y: -33.0,
            nod: -0.12,
            turn: 0.5,
            bn_x: -3.0,
            bf_x: -2.0,
            ear_l: 0.55,
            ear_r: 0.62,
            pupil: 0.84,
            ..sits(0.0)
        },
        // As long as it can be, its feet far behind it and its paws at its chest.
        Act::Jump => Pose {
            hip_x: -17.0,
            hip_y: -23.0,
            hip_r: 15.0,
            chest_x: 11.0,
            chest_y: -28.0,
            chest_r: 12.0,
            head_x: 21.0,
            head_y: -46.0,
            nod: -0.1,
            turn: 0.6,
            fn_x: 23.0,
            fn_y: -17.0,
            ff_x: 19.0,
            ff_y: -14.0,
            bn_x: -38.0,
            bn_y: -7.0,
            bf_x: -34.0,
            bf_y: -4.0,
            spread: 4.6,
            hind: 7.4,
            ear_l: 0.80,
            ear_r: 0.88,
            pupil: 0.82,
            tail_a: -2.4,
            bend: 0.0,
            curl: 0.0,
            tail_at: 5.0,
            wide: 1.03,
            ..Pose::default()
        },
        // It leaps for joy: up, its hind part to one side and its head to the other, and down as if nothing had been. And once more, but smaller. The first one lands when a cat
        // is back on its paws: see `Act::Flip` in `life`.
        Act::Flip => {
            let x = t % 2.1;
            let leap = |from: f32, to: f32| {
                let u = ((x - from) / (to - from)).clamp(0.0, 1.0);
                (4.0 * u * (1.0 - u), (u * PI).sin(), (u * TAU).sin())
            };
            let ((up, bent, _), (more, back, _)) = (leap(0.26, 0.84), leap(1.12, 1.50));
            let low = hold(0.0, 0.2, 0.23, 0.32, x) + hold(0.80, 0.87, 0.92, 1.12, x) + 0.7 * hold(1.47, 1.53, 1.56, 1.75, x);
            let (air, turn) = (bent + 0.6 * back, bent - 0.6 * back);
            let sit = sits(0.0);
            Pose {
                front: 0.15,
                air: 44.0 * up + 16.0 * more,
                roll: 0.95 * turn,
                spin: -0.55 * turn,
                coil: 0.016 * turn,
                rot: -0.30 * hump(0.24, 0.56, x) + 0.34 * hump(0.54, 0.86, x),
                hip_x: sit.hip_x - 5.0 * air,
                hip_y: sit.hip_y + 3.0 * low - 6.0 * air,
                chest_y: sit.chest_y + 3.5 * low - 8.0 * air,
                chest_x: sit.chest_x + 3.0 * air,
                head_x: sit.head_x + 3.0 * air,
                head_y: sit.head_y + 7.0 * low - 8.0 * air,
                head_a: -0.75 * turn,
                fn_x: sit.fn_x + 4.0 * air,
                fn_y: -15.0 * air,
                ff_x: sit.ff_x + 2.0 * air,
                ff_y: -12.0 * air,
                bn_x: sit.bn_x - 26.0 * air,
                bn_y: -9.0 * air,
                bf_x: sit.bf_x - 20.0 * air,
                bf_y: -14.0 * air,
                eye: 1.0 - air.clamp(0.0, 1.0),
                glad: 1.0,
                pupil: 0.8,
                ear_l: 0.75 * bent - 0.15 * low,
                ear_r: 0.35 * bent + 0.5 * back - 0.15 * low,
                ..sit
            }
        }
        // It does not like this, and all others below the ground shall know: three times its foot comes down, and then it listens.
        Act::Tap => {
            let x = t % 2.4;
            let up = if x < 1.65 { hold(0.0, 0.52, 0.56, 0.72, x / 0.55 % 1.0) } else { 0.0 };
            let hit = if x < 1.65 { hump(0.70, 0.98, x / 0.55 % 1.0) } else { 0.0 };
            let p = sits(breath);
            Pose {
                // Turned a little more to the side, or nobody would see its foot.
                front: -0.05,
                hip_y: p.hip_y - 10.0 * up + 2.2 * hit,
                hip_x: p.hip_x + 1.5 * up,
                chest_y: p.chest_y - 1.5 + 0.8 * hit,
                head_y: p.head_y - 4.0 + 2.4 * up - 2.2 * hit,
                bn_x: p.bn_x - 11.0 * up,
                bn_y: -14.0 * up,
                bf_x: p.bf_x - 9.0 * up,
                bf_y: -12.0 * up,
                ear_l: -0.05 + 0.12 * hit,
                ear_r: 0.02 + 0.16 * hit,
                brow: 0.55,
                pupil: 0.74,
                turn: 0.5,
                ..p
            }
        }
        // It has hardly any tail that could be combed, but ears: down with one, and both paws along it, again and again. Then the other one.
        Act::Tail => {
            let (x, s) = (t % 3.4, (t * 7.5).sin());
            let (one, two) = (hold(0.0, 0.3, 1.45, 1.75, x), hold(1.65, 1.95, 3.1, 3.4, x));
            Pose {
                front: 0.75,
                chest_y: -35.0,
                head_x: 5.0,
                head_y: -56.0 + s * 0.5,
                head_a: 0.30 * (one - two),
                nod: 0.35,
                turn: 0.15,
                fn_x: 19.0,
                fn_y: -40.0 - s * 5.0,
                ff_x: 19.0,
                ff_y: -40.0 - s * 5.0,
                spread: 9.0,
                ear_l: -1.62 * two + 0.1,
                ear_r: -1.62 * one + 0.1,
                eye: 0.0,
                glad: 0.8,
                ..upright(breath)
            }
        }
        // As tall as it can be, its nose in the air.
        Act::Meerkat => {
            let p = cats(act, t, stride);
            Pose { turn: p.turn, head_y: -62.0 + breath * 0.5, chest_y: -40.0, nod: -0.12, ear_l: -0.04, ear_r: 0.02 + 0.3 * flick, ..upright(breath) }
        }
        Act::Loaf => Pose { ear_l: 0.62, ear_r: 0.70, tail_front: 0.0, tail_a: -2.6, tail_at: 6.0, bend: 0.0, curl: 0.0, head_y: -29.5 + breath * 0.6, ..cats(act, t, stride) },
        // Not curled up: it sinks down where it sits, and its ears lie on its back.
        Act::Sleep => Pose {
            hip_x: -11.0,
            hip_y: -16.0 - breath * 0.5,
            hip_r: 16.6 + breath * 0.5,
            chest_x: 7.0,
            chest_y: -13.4,
            chest_r: 13.0,
            head_x: 18.0,
            head_y: -17.6 + breath * 0.3,
            turn: 0.35,
            nod: 0.12,
            legs: 0.0,
            fn_x: 14.0,
            ff_x: 8.0,
            bn_x: -10.0,
            bf_x: -6.0,
            ear_l: 0.92,
            ear_r: 1.0,
            eye: 0.0,
            ..sits(0.0)
        },
        // It lies low, its ears down.
        Act::Startle | Act::Scolded | Act::Hiss | Act::Arch => {
            let p = cats(act, t, stride);
            Pose { ear_l: p.ear_l.max(0.6), ear_r: p.ear_r.max(0.7), ..p }
        }
        // Whatever happens to the ears of a cat is less on such long ones.
        _ => {
            let p = cats(act, t, stride);
            Pose { ear_l: (p.ear_l * 0.8 + 0.08).min(1.2), ear_r: (p.ear_r * 0.8 + 0.12).min(1.2), ..p }
        }
    };
    // What there is of its tail does not lie round it.
    Pose { tail_front: 0.0, ..own }
}

/// What that is called, where it is something else than what a cat does.
pub fn called(act: Act) -> Option<(&'static str, &'static str)> {
    Some(match act {
        Act::Walk => ("Little hops", "Nhảy từng bước"),
        Act::Trot => ("Happy hops", "Nhảy tung tăng"),
        Act::Hop => ("Hops", "Nhảy cao"),
        Act::Run => ("Bounds", "Phi nước đại"),
        Act::Flip => ("Binky", "Nhảy xoắn"),
        Act::Tap => ("Thumps", "Giậm chân"),
        Act::Tail => ("Combs its ears", "Vuốt tai"),
        Act::Sleep => ("Sleeps", "Ngủ thu mình"),
        Act::Purr => ("Clicks its teeth", "Lách tách răng"),
        Act::Meow => ("Honks", "Kêu ụt ụt"),
        Act::Chatter => ("Sniffs the air", "Khịt khịt mũi"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::falling;

    #[test]
    fn every_pose_is_sound() {
        for a in Act::ALL.iter().copied() {
            for i in 0..200 {
                let p = pose(a, i as f32 * 0.05, i as f32 * 0.07);
                assert!(p.all().iter().all(|v| v.is_finite() && v.abs() < 120.0), "{a:?}");
                assert!((0.0..=1.0).contains(&p.eye) && (0.0..=1.2).contains(&p.mouth), "{a:?}");
                assert!([p.fn_y, p.ff_y, p.bn_y, p.bf_y].iter().all(|y| *y <= 0.01), "{a:?}");
                // Its ears have to be somewhere.
                assert!([p.ear_l, p.ear_r].iter().all(|e| (-1.8..=1.4).contains(e)), "{a:?} {} {}", p.ear_l, p.ear_r);
            }
        }
        assert!(falling(0.3, 0.0).ear_l < 1.4);
    }
    /// As with a cat: a paw on the ground stays where it is. And while it is on the ground the whole animal is not off it.
    #[test]
    fn paws_do_not_slide() {
        for g in Gait::ALL {
            let (_, stride) = speed(g);
            let (mut on, mut sum) = (0, 0.0);
            for i in 0..400 {
                let (p, q) = (pose(g.act(), 1.0, i as f32 / 400.0), pose(g.act(), 1.0, (i + 1) as f32 / 400.0));
                for (x0, y0, x1, y1) in [(p.fn_x, p.fn_y, q.fn_x, q.fn_y), (p.bn_x, p.bn_y, q.bn_x, q.bn_y), (p.ff_x, p.ff_y, q.ff_x, q.ff_y), (p.bf_x, p.bf_y, q.bf_x, q.bf_y)] {
                    if y0 == 0.0 && y1 == 0.0 {
                        on += 1;
                        sum += (x0 - x1) * (crate::cat::ASIDE + p.front).cos() * 400.0;
                        assert!(p.air < 0.6, "{g:?} {i}: {}", p.air);
                    }
                }
            }
            assert!(on > 200 && (sum / on as f32 / stride - 1.0).abs() < 0.03, "{g:?}: {} instead of {stride}", sum / on as f32);
        }
    }
    /// Its hind feet always go together, and it leaves the ground when it hops, and not when it takes a small step.
    #[test]
    fn it_hops() {
        for g in Gait::ALL {
            let all: Vec<Pose> = (0..100).map(|i| pose(g.act(), 1.0, i as f32 / 100.0)).collect();
            assert!(all.iter().all(|p| p.bn_y == p.bf_y), "{g:?}");
            assert_eq!(all.iter().any(|p| p.air > 4.0), matches!(g, Gait::Run | Gait::Hop | Gait::Trot), "{g:?}");
        }
    }
    /// On average it is as fast as it says, and it is slowest between two hops.
    #[test]
    fn it_gathers_itself_between_two_hops() {
        for g in Gait::ALL {
            let took: f32 = (0..1000).map(|i| 0.001 / beat(g, (i as f32 + 0.5) / 1000.0)).sum();
            assert!((took - 1.0).abs() < 0.01, "{g:?}: {took}");
            assert!(beat(g, 0.0) < beat(g, 0.5));
        }
    }
    /// However far it is, the last hop ends on the ground.
    #[test]
    fn it_does_not_stop_in_the_air() {
        for far in [0.9f32, 1.3, 2.5, 3.49, 7.77] {
            let (mut at, mut left) = (0.0f32, far);
            while left > 1e-4 {
                let d = left.min(0.01);
                at += d / fit(at, left);
                left -= d;
            }
            let off = (at - at.round()).abs();
            assert!(off < 0.03, "{far}: {at}");
        }
    }
}
