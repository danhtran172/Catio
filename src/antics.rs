//! Poses for everything a cat does besides sitting, walking and sleeping. See `pose`.
use crate::pose::{foot, sitting, Act, Pose};
use std::f32::consts::TAU;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Up between `a` and `b`, down again between `c` and `d`.
fn hold(a: f32, b: f32, c: f32, d: f32, x: f32) -> f32 {
    ease(a, b, x) - ease(c, d, x)
}
/// From one side to the other, with a rest on each.
fn sides(x: f32) -> f32 {
    (x.sin() * 2.6).clamp(-1.0, 1.0)
}

/// Radians a second when it goes round on the spot, and seconds for one hunt after a fly.
pub const ROUND: f32 = TAU / 3.0;
pub const FLY: f32 = 4.6;
/// Seconds for one hunt after its own tail.
pub const HUNT: f32 = 4.6;
/// Seconds for one song of the cat that spins.
pub const OIIA: f32 = 4.4;
/// Seconds until the drool has been let down and drawn up again.
pub const DROOL: f32 = 3.8;
/// Where the fly is that it wants to catch, as long as there is one: ahead, and down.
pub fn fly(t: f32) -> Option<(f32, f32)> {
    let x = t % FLY;
    let buzz = |c: f32| (24.0 + (c * 5.1).sin() * 9.0 + (c * 13.0).sin() * 2.0, -72.0 + (c * 7.3).cos() * 7.0);
    if x < 1.55 {
        return Some(buzz(x));
    }
    // It was never in there.
    (x > 3.05).then_some((24.0 - (x - 3.05) * 34.0, -46.0 - (x - 3.05) * 42.0))
}

/// On the belly, front paws ahead.
fn sphinx() -> Pose {
    Pose {
        hip_x: -13.0,
        hip_y: -15.5,
        hip_r: 15.0,
        chest_x: 8.0,
        chest_y: -16.0,
        head_x: 14.0,
        head_y: -41.0,
        fn_x: 30.0,
        ff_x: 27.0,
        bn_x: -3.0,
        bf_x: -6.0,
        hind: 13.0,
        tail_a: 0.5,
        bend: -0.5,
        curl: -0.5,
        tail_at: 14.0,
        tail_l: 38.0,
        tail_front: 1.0,
        wag: 0.05,
        ..Pose::default()
    }
}
/// On its side, belly towards you.
fn side() -> Pose {
    Pose {
        front: 0.15,
        roll: -1.3,
        hip_x: -15.0,
        hip_y: -25.0,
        hip_r: 14.0,
        chest_x: 7.0,
        chest_y: -25.0,
        chest_r: 12.5,
        head_x: 24.0,
        head_y: -28.0,
        head_a: 0.75,
        turn: 0.2,
        fn_x: 17.0,
        fn_y: 0.0,
        ff_x: 6.5,
        ff_y: -2.0,
        spread: 5.0,
        bn_x: -11.0,
        bn_y: 0.0,
        bf_x: -25.0,
        bf_y: -2.0,
        hind: 5.4,
        tail_a: 3.0,
        bend: 0.2,
        curl: 0.5,
        tail_at: 6.0,
        tail_l: 42.0,
        wag: 0.2,
        eye: 0.6,
        ..Pose::default()
    }
}
/// On its back.
fn back() -> Pose {
    Pose {
        front: 0.1,
        roll: 2.75,
        hip_x: -14.0,
        hip_y: -25.0,
        hip_r: 13.5,
        chest_x: 5.0,
        chest_y: -25.0,
        chest_r: 12.0,
        head_x: 22.0,
        head_y: -26.0,
        turn: 0.0,
        head_a: -3.95,
        nod: -1.5,
        fn_x: 11.0,
        fn_y: -5.0,
        ff_x: 6.0,
        ff_y: -7.0,
        bn_x: -18.0,
        bn_y: -2.0,
        bf_x: -14.0,
        bf_y: -4.0,
        tail_a: 2.9,
        bend: 0.5,
        curl: 0.3,
        tail_at: 6.0,
        tail_l: 40.0,
        eye: 0.0,
        glad: 1.0,
        ..Pose::default()
    }
}
/// On the hind legs.
fn upright() -> Pose {
    Pose {
        front: 0.6,
        hip_x: -2.0,
        hip_y: -20.5,
        hip_r: 14.8,
        chest_x: 0.0,
        chest_y: -38.0,
        chest_r: 12.3,
        head_x: 2.0,
        head_y: -63.0,
        turn: 0.15,
        fn_x: 11.0,
        fn_y: -36.0,
        ff_x: 11.0,
        ff_y: -36.0,
        spread: 5.5,
        bn_x: 3.0,
        bf_x: 1.0,
        hind: 8.5,
        tail_a: 2.6,
        bend: 1.0,
        curl: 0.6,
        tail_at: 10.0,
        ..Pose::default()
    }
}

pub fn antic(act: Act, t: f32, stride: f32) -> Pose {
    let breath = (t * 2.2).sin();
    let base = Pose { chest_r: 13.0 + breath * 0.3, head_y: -56.0 + breath * 0.5, ..Pose::default() };
    let sit = Pose { chest_r: 13.5 + breath * 0.35, head_y: -55.0 + breath * 0.5, ..sitting() };
    match act {
        // Sitting, with something on its mind.
        Act::Yawn => {
            let k = hold(0.2, 0.8, 1.5, 2.0, t);
            Pose { head_y: sit.head_y - k, nod: -0.75 * k, head_a: -0.12 * k, mouth: 1.1 * k, eye: (1.0 - k * 1.6).max(0.0), glad: 0.5, ear_l: 0.45 * k, ear_r: 0.45 * k, ..sit }
        }
        Act::Blink => {
            let k = hold(0.2, 1.0, 1.7, 2.6, t % 3.2);
            Pose { eye: (1.0 - k * 1.2).max(0.0), glad: 0.45, head_a: 0.08 * k, ..sit }
        }
        Act::Tilt => Pose { head_a: 0.4 * sides(t * 1.8), head_x: 4.0 + sides(t * 1.8) * 1.5, pupil: 0.78, front: 0.6, turn: 0.12, ..sit },
        Act::Listen => {
            let (a, b) = (sides(t * 2.1).max(0.0), sides(t * 3.1 + 2.0).max(0.0));
            Pose { ear_l: 0.6 * a, ear_r: 0.6 * b, turn: 0.2 + 0.25 * sides(t * 1.1), nod: -0.15, wag: 0.02, ..sit }
        }
        Act::LookUp => Pose { nod: -0.95, turn: 0.3 + 0.35 * (t * 0.9).sin(), head_x: 2.0, head_y: sit.head_y - 1.5, pupil: 0.76, ..sit },
        Act::Chatter => {
            let k = (t * 1.3).fract();
            let teeth = if k < 0.7 { 0.24 + 0.22 * (t * 44.0).sin() } else { 0.0 };
            Pose { nod: -0.55, turn: 0.45, head_x: 9.0, head_y: -53.0 + teeth * 1.5, chest_x: 4.0, mouth: teeth, pupil: 0.84, wag: 0.5, ..sit }
        }
        Act::Nod => {
            // The head sinks, and jerks up again.
            let c = (t / 2.8).fract();
            let d = if c < 0.86 { (c / 0.86).powi(2) } else { 1.0 - ease(0.86, 0.93, c) };
            Pose { head_x: 4.0 + d * 4.0, head_y: -55.0 + d * 10.0, nod: d * 0.85, eye: (0.75 * (1.0 - d * 1.35)).max(0.0), ear_l: d * 0.15, ear_r: d * 0.2, wag: 0.03, ..sit }
        }
        Act::Hiccup => {
            let k = hold(0.0, 0.05, 0.08, 0.26, (t / 1.15).fract());
            Pose { high: 1.0 + 0.09 * k, wide: 1.0 - 0.05 * k, head_y: -55.0 - 5.0 * k, mouth: 0.5 * k, pupil: 0.62 - 0.12 * k, ear_l: 0.25 * k, ear_r: 0.25 * k, ..sit }
        }
        Act::Sneeze => {
            let (up, out) = (hold(0.1, 0.75, 0.8, 0.88, t), hold(0.8, 0.88, 1.05, 1.5, t));
            Pose {
                head_x: 4.0 - up * 3.0 + out * 10.0,
                head_y: -55.0 - up * 3.0 + out * 13.0,
                nod: -0.7 * up + 1.0 * out,
                mouth: 0.35 * up + 0.8 * out,
                eye: (1.0 - up * 0.8 - out).max(0.0),
                glad: 0.2,
                ear_l: 0.2 * up + 0.5 * out,
                ear_r: 0.2 * up + 0.5 * out,
                chest_x: 1.0 + out * 3.0,
                ..sit
            }
        }
        // Its back towards you.
        Act::Sulk => Pose { spin: 2.55, turn: 0.35, nod: 0.25, ear_l: 0.4, ear_r: 0.4, eye: 0.5, wag: 0.55, head_y: -53.0 + breath * 0.5, ..sit },
        Act::Proud => Pose { chest_x: 3.0, chest_y: -31.0, chest_r: 14.4, head_x: 4.0, head_y: -59.0 + breath * 0.5, nod: -0.5, eye: 0.0, glad: 0.75, ..sit },
        Act::Beckon => {
            let s = (t * 7.0).sin();
            Pose { front: 0.75, fn_x: 9.0 + s * 2.0, fn_y: -55.0 - s * 5.0, spread: 21.0, head_a: 0.06 * s, eye: 0.0, glad: 1.0, ..sit }
        }
        Act::Five => {
            let k = hold(0.05, 0.3, 1.5, 1.9, t);
            Pose { front: 0.35, fn_x: 9.0 + 25.0 * k, fn_y: -36.0 * k, spread: 4.8 + 5.0 * k, head_x: 3.0, turn: 0.5, pupil: 0.72, mouth: 0.35 * k, ..sit }
        }

        // Keeping clean.
        Act::Wash => {
            let s = (t * 5.2).sin();
            Pose { front: 0.55, fn_x: 14.0 - s, fn_y: -60.0 + s * 8.0, spread: 14.0, head_a: 0.24, head_y: -53.0 + s, nod: 0.45, eye: 0.0, glad: 0.3, ear_r: 0.3 - s * 0.25, ..sit }
        }
        Act::Bib => {
            let s = (t * 7.5).sin();
            Pose { front: 0.6, chest_y: -28.0, head_x: 9.0, head_y: -46.0 + s * 2.2, nod: 1.1 + s * 0.12, turn: 0.2, eye: 0.0, glad: 0.15, mouth: 0.25 + s * 0.2, ..sit }
        }
        Act::Flank => {
            // Its head comes round beside the body, or it would be in it, and goes along the fur with every lick.
            let s = (t * 7.0).sin();
            Pose { front: 0.35, head_x: 0.5 - s * 1.2, head_y: -40.0 + s * 2.2, head_z: 20.0, turn: -1.25, nod: 0.85, head_a: 0.15, eye: 0.0, glad: 0.15, mouth: 0.25 + s * 0.2, ..sit }
        }
        Act::Leg => {
            let s = (t * 7.0).sin();
            Pose {
                front: 0.3,
                hip_x: -7.0,
                chest_x: 0.0,
                chest_y: -27.0,
                head_x: 11.0,
                head_y: -40.0 + s * 2.0,
                nod: 0.75,
                turn: 0.5,
                bn_x: 9.0,
                bn_y: -61.0,
                hind: 14.0,
                eye: 0.0,
                glad: 0.15,
                mouth: 0.25 + s * 0.2,
                ..sit
            }
        }
        Act::Scratch => {
            let s = if (t * 0.9).fract() < 0.75 { (t * 36.0).sin() } else { 0.0 };
            Pose {
                front: 0.3,
                chest_y: -27.0,
                head_x: 7.0,
                head_y: -50.0 + s * 0.8,
                head_a: 0.42,
                nod: 0.3,
                bn_x: 12.0 + s * 2.0,
                bn_y: -45.0 - s * 4.5,
                hind: 15.0,
                eye: 0.0,
                glad: 0.6,
                mouth: 0.2,
                ear_r: 0.35 + s * 0.12,
                ..sit
            }
        }
        Act::Shake => {
            let k = hold(0.05, 0.2, 0.9, 1.3, t);
            let s = (t * 34.0).sin() * k;
            Pose {
                roll: s * 0.24,
                head_a: -s * 0.42,
                ear_l: 0.45 * k + s * 0.4,
                ear_r: 0.45 * k - s * 0.4,
                eye: (1.0 - k * 1.5).max(0.0),
                glad: 0.3,
                wag: 0.12 + k * 0.7,
                bn_x: -20.0,
                fn_x: 14.0,
                chest_y: -26.5,
                ..base
            }
        }

        // Lying about.
        Act::Sphinx => Pose { head_y: -41.0 + breath * 0.5, eye: 0.85, ..sphinx() },
        Act::Side => Pose { hip_r: 14.0 + breath * 0.4, wag: 0.3, ..side() },
        Act::Dream => {
            // Chasing something in its sleep.
            let k = ease(0.35, 0.5, (t * 0.23).fract()) * (t * 17.0).sin();
            Pose {
                fn_x: 17.0 + k * 3.0,
                ff_x: 6.5 - k * 3.0,
                bn_x: -11.0 - k * 3.0,
                bf_x: -25.0 + k * 3.0,
                ear_l: 0.2 + k * 0.2,
                eye: 0.0,
                mouth: k.abs() * 0.12,
                hip_r: 14.0 + breath * 0.5,
                ..side()
            }
        }
        Act::Belly => {
            let s = (t * 2.6).sin();
            Pose { roll: 2.75 + s * 0.2, head_a: -3.95 - s * 0.24, fn_x: 11.0 + s * 2.0, ff_x: 6.0 - s * 2.0, bn_x: -18.0 - s * 2.0, bf_x: -14.0 + s * 2.0, mouth: 0.2, wag: 0.4, ..back() }
        }
        Act::Upside => Pose { hip_r: 13.5 + breath * 0.5, glad: 0.0, fn_y: -10.0, ff_y: -11.0, bn_y: -6.0, bf_y: -8.0, wag: 0.05, ear_l: 0.3, ear_r: 0.3, mouth: 0.1, ..back() },
        Act::Sprawl => Pose {
            hip_x: -14.0,
            hip_y: -13.5 - breath * 0.3,
            hip_r: 13.5,
            chest_x: 8.0,
            chest_y: -12.0,
            chest_r: 12.0,
            head_x: 22.0,
            head_y: -17.0 + breath * 0.4,
            nod: 0.2,
            turn: 0.3,
            fn_x: 38.0,
            ff_x: 33.0,
            spread: 12.0,
            bn_x: -37.0,
            bf_x: -34.0,
            hind: 12.0,
            tail_a: 3.1,
            bend: 0.0,
            curl: 0.4,
            tail_at: 12.0,
            wag: 0.2,
            eye: 0.42,
            ear_l: 0.35,
            ear_r: 0.35,
            ..base
        },
        Act::Flop => {
            // Over it goes, and shows its belly.
            let k = ease(0.1, 0.55, t);
            let s = (t * 3.0).sin() * k;
            sit.toward(&Pose { roll: -1.45 + s * 0.12, eye: 0.0, glad: 1.0, fn_y: -4.0, ff_y: -7.0 - s * 2.0, mouth: 0.2, wag: 0.5, ..side() }, k)
        }
        Act::Roll => {
            let k = ease(0.0, 1.5, t % 2.1) * TAU;
            // The floor is where its ears would be: while it is over, it holds its head up, whichever way that is, and lays them flat.
            let over = (1.0 - k.cos()) / 2.0;
            let up = 13.0 * over.sqrt();
            Pose {
                roll: -k,
                hip_x: -13.0,
                hip_y: -15.0,
                hip_r: 14.0,
                chest_x: 6.0,
                chest_y: -15.0,
                chest_r: 12.5,
                head_x: 22.0,
                head_y: -17.0 - up * k.cos(),
                head_z: up * k.sin(),
                turn: 0.35,
                nod: 0.1,
                ear_l: 2.0 * over,
                ear_r: 2.0 * over,
                fn_x: 17.0,
                ff_x: 13.0,
                bn_x: -21.0,
                bf_x: -17.0,
                tail_a: 3.0,
                bend: 0.3,
                tail_at: 10.0,
                eye: 0.0,
                glad: 1.0,
                mouth: 0.25,
                ..base
            }
        }
        Act::Shy => {
            // Paws over the eyes; one looks out now and then.
            let k = hold(0.55, 0.62, 0.8, 0.87, (t * 0.4).fract()) * 7.0;
            Pose { front: 0.7, head_x: 13.0, head_y: -26.5, turn: 0.1, nod: 0.3, fn_x: 28.0, fn_y: -20.6 - k, ff_x: 28.0, ff_y: -20.6, spread: 9.5, ear_l: 0.5, ear_r: 0.5, chest_y: -14.0, ..sphinx() }
        }

        // Standing about.
        Act::Sniff => {
            let s = (t * 15.0).sin();
            Pose {
                hip_y: -26.0,
                chest_x: 10.0,
                chest_y: -21.0,
                head_x: 25.0 + (t * 1.7).sin() * 3.0,
                head_y: -25.0 + s * 0.9,
                nod: 0.65,
                turn: 0.55,
                fn_x: 12.0,
                ff_x: 7.0,
                pupil: 0.74,
                ear_l: 0.1,
                ear_r: 0.1,
                tail_a: -1.7,
                ..base
            }
        }
        Act::LookBack => Pose { turn: -1.0, head_x: 9.0, head_y: base.head_y, nod: 0.05, tail_a: -2.0, pupil: 0.72, wag: 0.25, ..base },
        Act::Rub => {
            let s = (t * 3.4).sin();
            Pose {
                head_x: 20.0 + s * 4.0,
                head_y: -46.0 - s * 2.0,
                head_a: 0.45 * s,
                chest_x: 11.0 + s * 1.5,
                chest_y: -27.0,
                turn: 0.5,
                nod: 0.15,
                eye: 0.0,
                glad: 1.0,
                tail_a: -1.6,
                curl: 1.4,
                fn_x: 13.0,
                ear_l: 0.2,
                ear_r: 0.2,
                ..base
            }
        }
        Act::Arch => {
            // Seen from the side it is as large as it can be: on stiff legs, its back a bow, and all of it trembles.
            let up = ease(0.0, 0.18, t) + 0.12 * hold(0.05, 0.18, 0.2, 0.45, t);
            let s = (t * 27.0).sin() * 0.45;
            let sway = (t * 2.3).sin();
            let spit = 0.75 + 0.25 * (t * 5.0).sin();
            Pose {
                puff: ease(0.0, 0.16, t),
                front: -0.42,
                arch: 21.0 * up,
                hip_x: -11.0 + s + sway,
                hip_y: -29.0 - 5.0 * up,
                hip_r: 12.5,
                chest_x: 10.0 + s + sway,
                chest_y: -28.0 - 5.0 * up,
                chest_r: 11.5,
                head_x: 32.0 + sway * 1.4,
                head_y: -41.0 + sway * 0.5,
                head_a: 0.10,
                turn: 0.42,
                nod: 0.05,
                fn_x: 13.0,
                ff_x: 7.0,
                bn_x: -9.0,
                bf_x: -14.0,
                spread: 4.6,
                hind: 5.0,
                tail_a: -2.15,
                bend: 0.9,
                curl: -0.35,
                tail_l: 50.0,
                wag: 0.10,
                ear_l: 0.62,
                ear_r: 0.62,
                eye: 0.86,
                pupil: 0.95,
                brow: 0.45,
                lips: -0.7,
                mouth: 0.95 * spit * ease(0.1, 0.25, t),
                snarl: ease(0.08, 0.22, t),
                ..base
            }
        }
        Act::Hiss => {
            // Low in front and leaning back, all teeth.
            let s = (t * 30.0).sin() * 0.4;
            let lunge = hold(0.0, 0.08, 0.14, 0.4, t % 1.5);
            Pose {
                puff: 0.85,
                front: -0.15,
                arch: 7.0,
                hip_x: -15.0,
                hip_y: -27.0,
                hip_r: 13.0,
                chest_x: 5.0 + lunge * 3.0,
                chest_y: -21.0,
                head_x: 13.0 + s + lunge * 6.0,
                head_y: -38.0 + lunge * 3.0,
                turn: 0.4,
                nod: -0.12,
                fn_x: 15.0,
                ff_x: 9.0,
                tail_a: -2.6,
                bend: 1.1,
                curl: -0.6,
                wag: 0.5,
                ear_l: 1.3,
                ear_r: 1.3,
                eye: 0.66,
                pupil: 0.35,
                brow: 0.9,
                lips: -0.75,
                mouth: 0.85 + 0.15 * lunge,
                gape: 0.35,
                snarl: 1.0,
                ..base
            }
        }
        Act::Startle => {
            let a = (t / 0.42).min(1.0);
            let h = 4.0 * a * (1.0 - a) * 19.0;
            let low = ease(0.36, 0.5, t) * 5.0;
            Pose {
                puff: 1.0,
                arch: 11.0 - low,
                hip_y: -28.0 - h + low,
                chest_y: -28.0 - h + low,
                head_x: 10.0,
                head_y: -54.0 - h + low * 1.4,
                fn_x: 18.0,
                fn_y: -h,
                ff_x: 13.0,
                ff_y: -h,
                bn_x: -25.0,
                bn_y: -h,
                bf_x: -20.0,
                bf_y: -h,
                front: -0.2,
                tail_a: -1.75,
                tail_l: 48.0,
                curl: 0.0,
                ear_l: 0.8,
                ear_r: 0.8,
                pupil: 1.0,
                lips: -0.8,
                mouth: 0.4,
                ..base
            }
        }

        // On two legs.
        Act::Beg => {
            let s = (t * 5.0).sin();
            Pose {
                hip_y: -18.0,
                hip_r: 16.5,
                chest_y: -35.0,
                head_y: -60.0,
                head_a: 0.12,
                fn_y: -37.0 - s * 2.5,
                ff_y: -37.0 - s * 2.5,
                fn_x: 12.0,
                ff_x: 12.0,
                spread: 4.6,
                hind: 10.0,
                pupil: 0.86,
                ..upright()
            }
        }
        Act::Meerkat => Pose { chest_y: -41.0, head_y: -67.0 + breath * 0.5, turn: 0.15 + 0.75 * sides(t * 1.4), nod: -0.05, fn_y: -38.0, ff_y: -38.0, ..upright() },
        Act::Dance => {
            let (s, c) = ((t * 6.0).sin(), (t * 12.0).cos());
            Pose {
                front: 0.9,
                rot: s * 0.16,
                hip_x: -2.0 + s * 2.5,
                hip_y: -20.5 - c,
                head_x: 2.0 + s * 3.0,
                head_y: -62.0 - c * 1.5,
                head_a: s * 0.16,
                fn_y: -43.0 - s * 9.0,
                ff_y: -43.0 + s * 9.0,
                spread: 21.0,
                bn_y: -(s.max(0.0) * 7.0),
                bf_y: -((-s).max(0.0) * 7.0),
                eye: 0.0,
                glad: 1.0,
                mouth: 0.4,
                wag: 0.5,
                ..upright()
            }
        }
        Act::Box => {
            // Left, right, left.
            let s = (t * 13.0).sin();
            let (a, b) = (s.max(0.0), (-s).max(0.0));
            Pose {
                front: 0.2,
                hip_x: -8.0,
                chest_x: 4.0,
                chest_y: -36.0,
                head_x: 8.0,
                head_y: -59.0,
                turn: 0.6,
                fn_x: 17.0 + a * 14.0,
                fn_y: -43.0 - a * 4.0,
                ff_x: 17.0 + b * 14.0,
                ff_y: -43.0 - b * 4.0,
                spread: 7.0,
                bn_x: -5.0,
                bf_x: -9.0,
                pupil: 0.86,
                ear_l: 0.2,
                ear_r: 0.2,
                wag: 0.4,
                ..upright()
            }
        }
        Act::Claw => {
            let s = (t * 8.0).sin();
            Pose {
                front: -0.1,
                hip_x: -7.0,
                hip_y: -22.0,
                chest_x: 6.0,
                chest_y: -39.0,
                head_x: 9.0,
                head_y: -61.0,
                turn: 0.65,
                nod: -0.3,
                fn_x: 27.0,
                fn_y: -58.0 + s * 9.0,
                ff_x: 27.0,
                ff_y: -58.0 - s * 9.0,
                spread: 5.0,
                bn_x: -5.0,
                bf_x: -9.0,
                eye: 0.7,
                ear_l: 0.3,
                ear_r: 0.3,
                tail_a: -2.5,
                curl: 0.9,
                bend: 0.1,
                tail_at: 4.0,
                wag: 0.3,
                ..upright()
            }
        }

        // Ways to get about.
        Act::Trot => {
            // Two and two, across.
            let leg = |shift: f32| foot(stride + shift, 0.52, 11.5, 10.0);
            let (one, two) = (leg(0.0), leg(0.5));
            let a = stride * TAU;
            let bob = (2.0 * a - 1.0).cos();
            Pose {
                front: -0.2,
                fn_x: 13.0 + one.0,
                fn_y: one.1,
                ff_x: 12.0 + two.0,
                ff_y: two.1,
                bn_x: -16.0 + two.0,
                bn_y: two.1 * 0.8,
                bf_x: -15.0 + one.0,
                bf_y: one.1 * 0.8,
                spread: 5.0,
                hind: 5.6,
                hip_y: -28.0 + bob * 1.4,
                chest_y: -30.0 + bob * 1.4,
                head_x: 14.5,
                head_y: -58.5 + (2.0 * a - 1.5).cos() * 1.2,
                nod: -0.25,
                turn: 0.6,
                eye: 0.0,
                glad: 1.0,
                tail_a: -1.62 + (a - 0.8).sin() * 0.06,
                bend: (a - 1.8).sin() * 0.14,
                curl: 0.5 + (a - 2.8).sin() * 0.25,
                wag: 0.05,
                ..base
            }
        }
        Act::Sneak => {
            // Three paws on the ground, one that feels its way.
            let leg = |shift: f32| foot(stride + shift, 0.74, 11.0, 5.5);
            let (bn, fnear, bf, ffar) = (leg(0.0), leg(0.75), leg(0.5), leg(0.25));
            let a = stride * TAU;
            Pose {
                front: -0.2,
                hip_x: -17.0,
                hip_y: -19.5 + (2.0 * a).sin() * 0.7,
                chest_x: 10.0,
                chest_y: -15.6 + (2.0 * a + 1.6).sin() * 0.8,
                chest_r: 12.0,
                head_x: 23.0,
                head_y: -29.0,
                turn: 0.7,
                nod: -0.05,
                fn_x: 17.0 + fnear.0,
                fn_y: fnear.1,
                ff_x: 16.0 + ffar.0,
                ff_y: ffar.1,
                bn_x: -15.0 + bn.0,
                bn_y: bn.1,
                bf_x: -14.0 + bf.0,
                bf_y: bf.1,
                tail_a: 3.0,
                bend: 0.3,
                curl: 0.5,
                tail_at: 8.0,
                pupil: 0.86,
                ear_l: 0.3,
                ear_r: 0.3,
                wag: 0.15,
                ..base
            }
        }
        Act::Hop => {
            // All four at once, the hind legs a little later.
            let (f, b) = (foot(stride, 0.42, 11.0, 13.0), foot(stride - 0.07, 0.42, 11.0, 11.0));
            let p = stride.rem_euclid(1.0);
            let up = if p < 0.42 { 0.0 } else { ((p - 0.42) / 0.58 * std::f32::consts::PI).sin() };
            let low = if p < 0.42 { (p / 0.42 * std::f32::consts::PI).sin() } else { 0.0 };
            let pitch = (stride * TAU - 0.6).sin();
            Pose {
                front: -0.15,
                hip_y: -25.5 - up * 10.0 + low * 3.0 + pitch * 1.5,
                chest_y: -26.5 - up * 11.0 + low * 3.0 - pitch * 1.5,
                head_x: 16.0,
                head_y: -54.0 - up * 11.0 + low * 4.0,
                turn: 0.5,
                fn_x: 13.0 + f.0,
                fn_y: f.1,
                ff_x: 11.0 + f.0,
                ff_y: f.1,
                bn_x: -15.0 + b.0,
                bn_y: b.1,
                bf_x: -13.0 + b.0,
                bf_y: b.1,
                tail_a: -1.95 + up * 0.25 - low * 0.2,
                ear_l: up * 0.35,
                ear_r: up * 0.35,
                mouth: 0.25,
                ..base
            }
        }
        Act::Spin => {
            // There it is, right behind. Round and round after it, always a snap too late, until it has it. And then it gets away.
            let x = t % HUNT;
            let (from, to, soft) = (0.38, 3.35, 0.32);
            // How long it has been running, with a soft start and a soft stop.
            let run = |x: f32| {
                let u = (x - from).clamp(0.0, to - from);
                let (up, down) = (u.min(soft), (u - (to - from - soft)).max(0.0));
                u - up + up * up / (2.0 * soft) - down * down / (2.0 * soft)
            };
            let round = 3.0 * TAU * ((t / HUNT).floor() + run(x) / run(to));
            let go = hold(from, from + soft, to - soft, to, x);
            let bent = hold(0.0, 0.34, HUNT - 0.35, HUNT, x);
            let has = hold(to - 0.15, to + 0.1, HUNT - 0.5, HUNT - 0.35, x);
            // It snaps at it twice in every round.
            let snap = (round * 2.0).sin().max(0.0).powi(2) * go;
            let coil = 0.041 * bent + 0.004 * snap + 0.013 * has;
            // The paws run as fast as the ground goes by.
            let at = round / 0.043 / 40.0;
            let step = |shift: f32, lift: f32| {
                let (x, y) = foot(at + shift, 0.55, 11.0, lift);
                (x * go, y * go)
            };
            let (bn, fnear, bf, ffar) = (step(0.0, 7.0), step(0.5, 8.0), step(0.55, 7.0), step(0.05, 8.0));
            let chew = has * (t * 17.0).sin();
            Pose {
                spin: round,
                coil,
                ring: -19.0 * bent,
                roll: 0.12 * go,
                hip_x: -14.0,
                hip_y: -27.0 + bn.1 * 0.3,
                chest_x: 9.0,
                chest_y: -26.0 + fnear.1 * 0.3 + 2.5 * has,
                head_x: 27.0 + 4.5 * snap,
                head_y: -40.0 + 4.0 * snap + 4.0 * has + chew * 0.7,
                turn: 1.0 + 0.25 * bent,
                nod: 0.3 + 0.2 * snap + 0.1 * has,
                // One paw holds it.
                fn_x: 12.0 + fnear.0 + 10.0 * has,
                fn_y: fnear.1 - (12.0 - chew * 1.5) * has,
                ff_x: 11.0 + ffar.0,
                ff_y: ffar.1,
                bn_x: -15.0 + bn.0,
                bn_y: bn.1,
                bf_x: -15.0 + bf.0,
                bf_y: bf.1,
                spread: 5.4,
                hind: 6.0,
                tail_a: 3.0 + 0.05 * (t * 9.0).sin() * go - 0.20 * has,
                bend: 0.1,
                curl: 0.12 + 0.2 * has,
                tail_l: 50.0 + 7.0 * has,
                wag: 0.10 + 0.16 * go,
                ear_l: 0.25 * go,
                ear_r: 0.25 * go,
                pupil: 0.95,
                mouth: 0.12 + 0.55 * snap + has * (0.38 + 0.16 * (t * 17.0).sin()),
                ..base
            }
        }

        // Paws at work.
        Act::Pounce => {
            // It takes aim, leaps, and has it.
            let (air, down) = (hold(0.62, 0.78, 0.86, 1.02, t), ease(0.86, 1.02, t));
            let sway = (t * 21.0).sin() * 2.4 * (1.0 - ease(0.5, 0.62, t));
            Pose {
                rot: -0.12 * air + 0.1 * down,
                hip_x: -15.0 + sway,
                hip_y: -21.0 - air * 20.0 - down * 6.0,
                chest_x: 9.0 + down * 4.0,
                chest_y: -15.0 - air * 24.0 - down,
                chest_r: 12.2,
                head_x: 19.0 + down * 4.0,
                head_y: -32.0 - air * 24.0 + down * 2.0,
                turn: 0.55,
                nod: 0.8 * down - 0.2 * air,
                fn_x: 19.0 + air * 13.0 + down * 10.0,
                fn_y: -air * 19.0,
                ff_x: 13.0 + air * 15.0 + down * 13.0,
                ff_y: -air * 16.0,
                bn_x: -14.0 - air * 9.0,
                bn_y: -air * 9.0,
                bf_x: -7.0 - air * 11.0,
                bf_y: -air * 7.0,
                tail_a: -2.8 + down * 0.7,
                bend: 0.6,
                wag: 0.45,
                pupil: 0.87,
                ear_l: 0.15,
                ear_r: 0.15,
                ..base
            }
        }
        Act::Rake => {
            let s = (t * 8.0).sin();
            Pose {
                hip_x: -16.0,
                hip_y: -31.0,
                chest_x: 11.0,
                chest_y: -15.0,
                chest_r: 12.0,
                head_x: 20.0,
                head_y: -32.0 + s.abs(),
                nod: 0.3,
                turn: 0.5,
                fn_x: 31.0 + s * 6.0,
                fn_y: -s.max(0.0) * 3.0,
                ff_x: 26.0 - s * 6.0,
                ff_y: -(-s).max(0.0) * 3.0,
                bn_x: -19.0,
                bf_x: -12.0,
                tail_a: -1.7,
                curl: -0.9,
                bend: 0.3,
                wag: 0.3,
                ear_l: 0.3,
                ear_r: 0.3,
                pupil: 0.75,
                ..base
            }
        }
        Act::Dig => {
            let s = (t * 17.0).sin();
            Pose {
                hip_y: -28.0,
                chest_x: 9.0,
                chest_y: -20.0 + s.abs() * 0.6,
                head_x: 21.0,
                head_y: -31.0 + s.abs() * 1.5,
                nod: 0.75,
                turn: 0.5,
                fn_x: 17.0 + s * 8.0,
                fn_y: -(t * 17.0).cos().max(0.0) * 7.0,
                ff_x: 13.0 - s * 8.0,
                ff_y: -(-(t * 17.0).cos()).max(0.0) * 7.0,
                bn_x: -20.0,
                tail_a: -1.7,
                wag: 0.45,
                pupil: 0.8,
                ..base
            }
        }
        Act::Kick => {
            // Holds it tight, and the hind legs do the rest.
            let s = if (t * 0.8).fract() < 0.72 { (t * 24.0).sin() } else { 0.0 };
            Pose {
                roll: -1.5,
                head_x: 19.0,
                head_y: -20.0,
                head_a: 0.8,
                nod: 0.4,
                chest_x: 5.0,
                fn_x: 25.0,
                fn_y: -3.0,
                ff_x: 13.0,
                ff_y: -4.0,
                bn_x: 0.0 + s * 9.0,
                bn_y: 0.0,
                bf_x: -5.0 - s * 9.0,
                bf_y: 0.0,
                eye: 1.0,
                pupil: 0.88,
                ear_l: 0.55,
                ear_r: 0.55,
                mouth: 0.3,
                wag: 0.5,
                ..side()
            }
        }
        Act::Drink => {
            let s = (t * 11.0).sin();
            Pose {
                hip_x: -12.0,
                hip_y: -18.0,
                hip_r: 16.0,
                chest_x: 9.0,
                chest_y: -17.0,
                chest_r: 12.5,
                head_x: 23.0,
                head_y: -21.5 + s * 0.7,
                nod: 0.85,
                turn: 0.55,
                fn_x: 13.0,
                ff_x: 8.0,
                bn_x: -5.0,
                bf_x: -3.0,
                hind: 11.0,
                eye: 0.45,
                mouth: 0.22 + s * 0.18,
                tail_a: 2.9,
                bend: 0.4,
                tail_at: 11.0,
                wag: 0.15,
                ..base
            }
        }
        Act::Climb => {
            // One side reaches up while the other pulls.
            let s = (t * 11.0).sin();
            Pose {
                spin: -std::f32::consts::PI,
                front: 1.01,
                rot: 0.0,
                hip_x: 1.0,
                hip_y: -22.0 - s.abs() * 1.5,
                hip_r: 14.0,
                chest_x: 3.0,
                chest_y: -41.0 - s.abs(),
                chest_r: 12.6,
                head_x: 5.0,
                head_y: -64.0,
                head_a: s * 0.06,
                turn: 0.0,
                nod: -0.5,
                fn_x: 14.0,
                fn_y: -60.0 - s * 11.0,
                ff_x: 14.0,
                ff_y: -60.0 + s * 11.0,
                spread: 23.0,
                bn_x: 9.0,
                bn_y: -8.0 + s * 6.0,
                bf_x: 9.0,
                bf_y: -8.0 - s * 6.0,
                hind: 16.0,
                tail_a: 2.3,
                bend: 0.5 + s * 0.25,
                curl: 1.2,
                tail_at: 8.0,
                tail_l: 40.0,
                ear_l: 0.2,
                ear_r: 0.2,
                ..base
            }
        }

        // More to say, and more to show.
        Act::Wink => {
            let k = hold(0.3, 0.5, 1.2, 1.5, t % 2.6);
            Pose { front: 0.65, turn: 0.12, head_x: 3.0, head_a: 0.2 * k, nod: -0.1 * k, wink: k, mouth: 0.32 * k, ear_r: 0.25 * k, pupil: 0.74, ..sit }
        }
        Act::Blep => Pose { front: 0.6, turn: 0.1, head_a: 0.13 * sides(t * 0.8), tongue: ease(0.1, 0.4, t), mouth: 0.1, pupil: 0.78, wag: 0.04, ..sit },
        Act::Sing => {
            let s = (t * 3.0).sin();
            Pose {
                front: 0.55,
                chest_y: -30.5,
                chest_r: 14.2,
                head_x: 3.0 + s * 1.5,
                head_y: -57.0 - s.abs() * 1.5,
                head_a: 0.16 * s,
                nod: -0.75,
                mouth: 0.5 + 0.4 * (t * 5.5).sin(),
                eye: 0.0,
                glad: 1.0,
                // A paw on its heart.
                fn_x: 13.0,
                fn_y: -32.0 - s,
                spread: 4.0,
                wag: 0.35,
                ..sit
            }
        }
        Act::Bow => {
            let k = hold(0.3, 0.85, 1.6, 2.2, t % 2.9);
            Pose {
                front: 0.45,
                hip_x: -2.0 - 6.0 * k,
                chest_x: 8.0 * k,
                chest_y: -38.0 + 6.0 * k,
                head_x: 3.0 + 18.0 * k,
                head_y: -63.0 + 20.0 * k,
                nod: 1.1 * k,
                turn: 0.35,
                // One paw at the belly, one behind.
                fn_x: 11.0 + 5.0 * k,
                fn_y: -31.0 + 4.0 * k,
                ff_x: 9.0 - 17.0 * k,
                ff_y: -36.0 - 2.0 * k,
                spread: 6.5,
                eye: (1.0 - 1.4 * k).max(0.0),
                glad: 0.75,
                ..upright()
            }
        }
        Act::Plead => {
            let s = (t * 2.4).sin();
            Pose {
                front: 0.8,
                turn: 0.05,
                nod: -0.4,
                head_x: 5.0,
                head_y: -52.5 + s * 0.6,
                head_a: 0.1 * s,
                chest_y: -28.0,
                fn_x: 14.0,
                fn_y: -31.0 + s,
                ff_x: 14.0,
                ff_y: -31.0 + s,
                spread: 3.4,
                pupil: 1.0,
                ear_l: 0.5,
                ear_r: 0.5,
                wag: 0.05,
                ..sit
            }
        }
        Act::Tail => {
            let s = (t * 6.5).sin();
            Pose {
                front: 0.5,
                chest_x: 6.0,
                chest_y: -25.0,
                head_x: 13.0,
                head_y: -35.0 + s * 2.4,
                nod: 1.15,
                turn: 0.4,
                fn_x: 20.0 - s,
                fn_y: -7.0 - s,
                ff_x: 15.0,
                tail_front: 1.0,
                tail_l: 50.0,
                eye: 0.0,
                glad: 0.2,
                mouth: 0.25 + s * 0.2,
                ..sit
            }
        }
        Act::Flip => {
            // Down, up and over, and down again as if it were nothing.
            let x = t % 2.1;
            let u = ((x - 0.28) / 0.56).clamp(0.0, 1.0);
            let tuck = (u * std::f32::consts::PI).sin();
            let low = hold(0.0, 0.2, 0.24, 0.32, x) + hold(0.82, 0.87, 0.9, 1.15, x);
            let done = ease(1.05, 1.25, x) - ease(1.95, 2.1, x);
            Pose {
                flip: -TAU * ease(0.0, 1.0, u),
                air: 4.0 * u * (1.0 - u) * 46.0,
                high: 1.0 - 0.1 * low,
                wide: 1.0 + 0.07 * low,
                hip_y: -27.0 + 7.0 * low,
                chest_y: -28.5 + 8.0 * low - 2.0 * done,
                head_x: 14.0 - 3.0 * tuck,
                head_y: -56.0 + 11.0 * low + 9.0 * tuck - 2.0 * done,
                nod: 0.5 * tuck - 0.4 * done,
                fn_x: 11.0 + 3.0 * tuck,
                fn_y: -13.0 * tuck,
                ff_x: 9.0 + 3.0 * tuck,
                ff_y: -13.0 * tuck,
                bn_x: -17.0 + 8.0 * tuck,
                bn_y: -11.0 * tuck,
                bf_x: -15.0 + 8.0 * tuck,
                bf_y: -11.0 * tuck,
                eye: 1.0 - done,
                glad: 1.0,
                pupil: 0.8,
                ear_l: 0.35 * tuck,
                ear_r: 0.35 * tuck,
                ..base
            }
        }
        Act::Shiver => {
            let s = (t * 40.0).sin() * if (t * 0.6).fract() < 0.7 { 1.0 } else { 0.25 };
            Pose {
                front: 0.55,
                hip_x: -7.0 + s * 0.4,
                hip_r: 18.6,
                chest_x: 2.0 + s * 0.6,
                chest_y: -25.0,
                chest_r: 14.8,
                head_x: 6.0 + s * 0.8,
                head_y: -46.0,
                head_a: s * 0.03,
                nod: 0.35,
                fn_x: 8.0,
                ff_x: 7.0,
                spread: 3.6,
                tail_front: 1.0,
                tail_l: 44.0,
                pupil: 0.42,
                mouth: 0.14 + s.abs() * 0.12,
                ear_l: 0.6,
                ear_r: 0.6,
                wag: 0.0,
                ..sit
            }
        }
        Act::Tap => {
            // Three taps and a look at you.
            let x = t % 2.4;
            let up = if x < 1.65 { hold(0.0, 0.3, 0.35, 0.5, x / 0.55 % 1.0) } else { 0.0 };
            let you = hold(1.6, 1.8, 2.2, 2.4, x);
            Pose { front: 0.4, turn: 0.6 - 0.5 * you, head_a: -0.12 * you, nod: 0.1 - 0.15 * you, fn_x: 16.0, fn_y: -9.0 * up, ff_x: 9.0, eye: 0.55, ear_l: 0.3, ear_r: 0.3, wag: 0.6, ..sit }
        }
        Act::Nudge => {
            // It looks at you, and pushes all the same.
            let x = t % 2.8;
            let (you, push) = (hold(0.1, 0.3, 0.9, 1.1, x), hold(0.7, 1.9, 2.2, 2.6, x));
            Pose {
                hip_y: -25.0,
                chest_x: 10.0,
                chest_y: -23.0,
                head_x: 18.0 + push * 3.0,
                head_y: -47.0 + push * 3.0,
                turn: 0.65 - 0.6 * you,
                nod: 0.55 - 0.6 * you,
                fn_x: 18.0 + 19.0 * push,
                fn_y: -9.0 + 3.0 * push,
                pupil: 0.84,
                ear_l: 0.15,
                ear_r: 0.15,
                tail_a: -2.2,
                wag: 0.45,
                ..base
            }
        }
        Act::Circle => {
            // Heel to toe, with the paws of a walk.
            let at = t * 1.16;
            let step = |shift: f32, lift: f32| foot(at + shift, 0.62, 11.0, lift);
            let (bn, fnear, bf, ffar) = (step(0.0, 5.0), step(0.75, 6.0), step(0.5, 5.0), step(0.25, 6.0));
            let a = at * TAU;
            Pose {
                spin: -t * ROUND,
                ring: 20.0 * ease(0.0, 0.4, t),
                // Its nose goes ahead into the bend.
                coil: -0.026 * ease(0.0, 0.4, t),
                front: -0.2,
                fn_x: 12.0 + fnear.0,
                fn_y: fnear.1,
                ff_x: 11.0 + ffar.0,
                ff_y: ffar.1,
                bn_x: -14.0 + bn.0,
                bn_y: bn.1,
                bf_x: -14.0 + bf.0,
                bf_y: bf.1,
                hip_y: -26.0 + (2.0 * a - 0.6).sin() * 0.9,
                chest_y: -26.0 + (2.0 * a + 1.0).sin() * 0.9,
                head_x: 17.0,
                head_y: -47.0 + (2.0 * a + 0.2).sin() * 0.8,
                turn: 0.75,
                nod: 0.4,
                spread: 5.0,
                hind: 5.6,
                tail_a: -2.3,
                bend: 0.5,
                curl: 0.8,
                wag: 0.2,
                pupil: 0.72,
                ..base
            }
        }
        Act::Skid => {
            // All brakes, and then it was nothing.
            let k = 1.0 - ease(0.66, 0.95, t);
            let shake = (t * 46.0).sin() * 0.7 * k;
            Pose {
                front: -0.2 * k,
                rot: -0.16 * k,
                hip_x: -15.0 - 2.0 * k,
                hip_y: -27.0 + 9.0 * k,
                chest_x: 9.0 - 3.0 * k,
                chest_y: -28.5 + 2.0 * k + shake,
                head_x: 14.0 - 2.0 * k,
                head_y: -56.0 + 4.0 * k + shake,
                turn: 0.6,
                nod: 0.1,
                fn_x: 11.0 + 18.0 * k,
                ff_x: 9.0 + 15.0 * k,
                bn_x: -17.0 + 13.0 * k,
                bf_x: -15.0 + 7.0 * k,
                tail_a: -1.95 - 0.5 * k,
                wag: 0.3,
                pupil: 0.62 + 0.26 * k,
                ear_l: 0.5 * k,
                ear_r: 0.5 * k,
                mouth: 0.4 * k,
                ..base
            }
        }
        Act::Catch => {
            // It follows the fly, has it, opens its paws, and has nothing.
            let x = t % FLY;
            let (shut, look, open) = (hold(1.5, 1.6, 2.9, 3.05, x), hold(1.85, 2.15, 3.4, 3.7, x), hold(2.9, 3.05, 3.7, 4.0, x));
            let up = hold(1.36, 1.5, 1.8, 2.1, x);
            let (fx, fy) = fly(x).unwrap_or((24.0, -70.0));
            let near = 1.0 - ease(1.8, 2.1, x);
            Pose {
                front: 0.35,
                chest_y: -38.0 - 3.0 * up,
                head_x: 3.0 + 2.0 * look,
                head_y: -63.0 - 2.0 * up + 3.0 * look,
                head_a: 0.32 * open,
                turn: 0.35 + near * (fx - 24.0) * 0.02,
                nod: -0.35 * near + (fy + 70.0) * 0.02 * near + 0.75 * look,
                fn_x: 13.0 + 10.0 * up + 6.0 * look,
                fn_y: -36.0 - 24.0 * up - 4.0 * look,
                ff_x: 13.0 + 10.0 * up + 6.0 * look,
                ff_y: -36.0 - 24.0 * up - 4.0 * look,
                spread: 7.5 + 4.0 * hold(1.25, 1.4, 1.5, 1.58, x) - 5.2 * shut + 3.0 * open,
                pupil: 0.86 - 0.2 * open,
                mouth: 0.25 * up + 0.12 * open,
                wag: 0.4,
                ..upright()
            }
        }
        Act::Bat => {
            // The tail twitches. It was asking for it.
            let c = (t * 1.05).fract();
            let hit = hold(0.0, 0.1, 0.16, 0.34, c) + hold(0.4, 0.5, 0.56, 0.74, c);
            let far = (t * 6.6).sin();
            Pose {
                front: 0.45,
                chest_x: 5.0,
                chest_y: -26.0,
                head_x: 13.0 + hit * 2.0,
                head_y: -41.0 + hit * 3.0,
                nod: 0.75,
                turn: 0.35 + far * 0.15,
                head_a: 0.12 * far,
                fn_x: 19.0 + hit * 8.0,
                fn_y: -17.0 + hit * 13.0,
                ff_x: 11.0,
                tail_front: 0.86 + 0.1 * far,
                tail_l: 50.0,
                wag: 0.5,
                pupil: 0.88,
                ear_l: 0.1,
                ear_r: 0.1,
                mouth: 0.2 * hit,
                ..sit
            }
        }
        Act::Chin => Pose {
            chest_x: 9.0,
            chest_y: -14.5,
            chest_r: 13.0 + breath * 0.3,
            hip_r: 15.0 + breath * 0.4,
            head_x: 25.0,
            head_y: -20.5 + breath * 0.4,
            nod: 0.15,
            turn: 0.35 + 0.3 * sides(t * 0.55),
            fn_x: 34.0,
            ff_x: 30.0,
            eye: 0.52,
            pupil: 0.72,
            ear_l: 0.3,
            ear_r: 0.3,
            ..sphinx()
        },
        Act::Crab => {
            // Stiff little hops, now with the front legs, now with the hind ones.
            let s = t * 13.0;
            let (f, b) = (s.sin().max(0.0), (-s.sin()).max(0.0));
            Pose {
                puff: 1.0,
                front: -0.35,
                arch: 20.0,
                hip_x: -11.0,
                hip_y: -32.0 - b * 4.0,
                hip_r: 12.5,
                chest_x: 10.0,
                chest_y: -32.0 - f * 4.0,
                chest_r: 11.5,
                head_x: 31.0,
                head_y: -43.0 - f * 4.0,
                head_a: 0.12 * s.sin(),
                turn: 0.3,
                nod: 0.15,
                fn_x: 13.0 + f * 3.0,
                fn_y: -f * 8.0,
                ff_x: 7.0 + f * 3.0,
                ff_y: -f * 7.0,
                bn_x: -9.0 - b * 3.0,
                bn_y: -b * 8.0,
                bf_x: -14.0 - b * 3.0,
                bf_y: -b * 7.0,
                tail_a: -2.1,
                bend: 0.9,
                curl: 0.4,
                tail_l: 50.0,
                wag: 0.2,
                ear_l: 0.6,
                ear_r: 0.6,
                pupil: 0.9,
                lips: -0.7,
                mouth: 0.35,
                snarl: 0.6,
                brow: 0.3,
                ..base
            }
        }
        Act::Fluff => {
            // It pops up all at once, and it looks round at itself.
            let k = ease(0.1, 0.22, t);
            let pop = hold(0.1, 0.2, 0.24, 0.5, t);
            Pose {
                puff: k,
                front: 0.6,
                wide: 1.0 + 0.06 * pop,
                high: 1.0 + 0.07 * pop,
                head_y: sit.head_y - 1.5 * k,
                head_a: 0.12 * sides((t - 1.0).max(0.0) * 1.5),
                turn: 0.1 - 0.5 * hold(1.0, 1.3, 2.0, 2.3, t % 3.4),
                pupil: 0.5 + 0.2 * k,
                ear_l: 0.3 * k,
                ear_r: 0.3 * k,
                tail_a: 2.95,
                bend: 0.5,
                wag: 0.2,
                ..sit
            }
        }
        _ => meme(act, t, base, sit),
    }
}

/// The famous ones. It is the face that makes them, so the body keeps still where it can.
fn meme(act: Act, t: f32, base: Pose, sit: Pose) -> Pose {
    match act {
        Act::Oiia => {
            // It stands there and sings, and off it goes.
            let x = t % OIIA;
            let turns = TAU * 4.0 * ease(0.7, 4.0, x);
            let fast = hold(0.8, 1.4, 3.3, 3.9, x);
            Pose {
                spin: -turns,
                front: 0.7 * (1.0 - fast),
                turn: 0.1,
                head_x: 14.0 - 5.0 * fast,
                nod: -0.15,
                mouth: 0.3 + 0.5 * (t * 11.0).sin().max(0.0),
                gape: 0.35,
                pupil: 0.8,
                ear_l: 0.35 * fast,
                ear_r: 0.35 * fast,
                tail_a: -2.3,
                high: 1.0 + 0.03 * (t * 11.0).sin() * fast,
                ..base
            }
        }
        Act::Pop => {
            // Shut, and at once as wide as it goes, with its nose in the air.
            let k = hold(0.0, 0.14, 0.62, 0.76, (t * 1.9).fract());
            Pose {
                front: 0.75,
                turn: 0.05,
                chest_y: -28.5 - 1.5 * k,
                head_x: 5.0 + 1.5 * k,
                head_y: sit.head_y - 8.0 * k,
                nod: -1.55 * k,
                eye: 1.0 - 0.45 * k,
                brow: 0.55 * k,
                pupil: 0.62,
                mouth: k,
                pop: k,
                ear_l: 0.30 * k,
                ear_r: 0.30 * k,
                wag: 0.03,
                ..sit
            }
        }
        Act::Cry => {
            let sob = (t * 9.0).sin() * hold(0.0, 0.1, 0.5, 0.7, (t * 0.7).fract());
            Pose {
                front: 0.75,
                turn: 0.05,
                chest_y: -27.5,
                head_x: 5.0,
                head_y: sit.head_y + 2.5 + sob * 0.8,
                nod: 0.02,
                eye: 0.86,
                brow: -1.0,
                pupil: 1.0,
                tears: ease(0.1, 0.8, t),
                lips: -1.0,
                ear_l: 0.55,
                ear_r: 0.55,
                wag: 0.02,
                ..sit
            }
        }
        Act::Huh => {
            // The head comes closer: it must have misheard.
            let x = t % 3.0;
            let k = hold(0.15, 0.32, 2.2, 2.6, x);
            Pose {
                front: 0.7,
                turn: 0.1,
                chest_x: 1.0 + 3.0 * k,
                head_x: 4.0 + 6.0 * k,
                head_y: sit.head_y + 2.0 * k,
                head_a: 0.3 * k,
                lips: -0.45,
                mouth: 0.55 * hold(0.25, 0.4, 0.9, 1.2, x),
                gape: 0.2,
                pupil: 0.55,
                ear_r: 0.4 * k,
                wag: 0.03,
                ..sit
            }
        }
        Act::Happy => {
            // Up and down without an end.
            let s = (t * 8.4).sin();
            let up = s.abs();
            Pose {
                front: 0.7,
                turn: 0.05,
                air: 6.0 * up,
                high: 0.95 + 0.07 * up,
                wide: 1.03 - 0.05 * up,
                head_x: 5.0,
                head_y: sit.head_y - 2.0 * up,
                head_a: 0.1 * s,
                fn_y: -7.0 * s.max(0.0),
                ff_y: -7.0 * (-s).max(0.0),
                eye: 0.0,
                glad: 1.0,
                lips: 1.0,
                wag: 0.45,
                ..sit
            }
        }
        Act::Vibe => {
            // It nods from side to side, a little deeper in the middle.
            let s = (t * 6.6).sin();
            Pose { front: 0.75, turn: 0.05, head_x: 5.0 + 3.4 * s, head_y: sit.head_y + 1.8 * (1.0 - s * s), head_a: 0.3 * s, eye: 0.0, glad: 0.1, lips: 0.6, chest_x: 1.0 + 0.7 * s, wag: 0.25, ..sit }
        }
        Act::Grumpy => Pose {
            front: 0.75,
            turn: 0.05,
            nod: 0.12,
            chest_y: -26.5,
            chest_r: 14.6,
            head_x: 5.0,
            head_y: sit.head_y + 5.0,
            eye: 0.76,
            brow: 0.9,
            pupil: 0.55,
            lips: -1.0,
            ear_l: 0.3,
            ear_r: 0.3,
            wag: 0.03,
            ..sit
        },
        Act::Scolded => {
            // It leans back from all that noise, and has no idea what this is about.
            let blink = hold(1.9, 1.96, 2.0, 2.08, t % 2.7);
            Pose {
                front: 0.7,
                turn: 0.2,
                chest_x: -1.0,
                chest_y: -30.0,
                head_x: 0.0,
                head_y: sit.head_y - 1.5,
                head_a: -0.12,
                nod: -0.2,
                eye: 0.64 * (1.0 - blink),
                brow: -0.35,
                pupil: 0.5,
                mouth: 0.34 + 0.05 * (t * 3.0).sin(),
                gape: 0.3,
                ear_l: 0.5,
                ear_r: 0.2,
                fn_x: 13.0,
                wag: 0.04,
                ..sit
            }
        }
        Act::SideEye => {
            let k = hold(0.3, 0.5, 3.4, 3.8, t % 4.4);
            Pose { front: 0.75, turn: 0.05 + 0.5 * k, head_x: 4.0, head_a: 0.05 * k, eye: 1.0 - 0.36 * k, aside: k, pupil: 0.5, lips: -0.45 * k, ear_l: 0.15 * k, ear_r: 0.15 * k, wag: 0.02, ..sit }
        }
        Act::Polite => {
            // Upright, with round eyes that look right at you, and then only the mouth moves.
            let k = ease(0.0, 0.25, t);
            Pose {
                front: 0.80,
                turn: 0.0,
                chest_y: -30.0,
                head_x: 5.0,
                head_y: sit.head_y - 2.0 * k,
                nod: -0.06 * k,
                eye: 1.0 - 0.13 * k,
                pupil: 0.62 - 0.50 * k,
                prim: ease(0.25, 0.8, t),
                wag: 0.0,
                ..sit
            }
        }
        Act::Shock => {
            let k = ease(0.05, 0.16, t);
            let s = (t * 38.0).sin() * hold(0.05, 0.1, 0.5, 0.9, t);
            Pose {
                front: 0.75,
                turn: 0.05,
                high: 1.0 + 0.06 * hold(0.05, 0.14, 0.2, 0.45, t),
                chest_x: 0.0,
                head_x: 3.0 + s * 0.6,
                head_y: sit.head_y - 3.0 * k,
                pupil: 0.62 - 1.05 * k,
                lips: -0.9 * k,
                mouth: 0.95 * k,
                gape: 0.55 * k,
                puff: 0.35 * k,
                ear_l: -0.15 * k,
                ear_r: -0.15 * k,
                tail_a: 2.95,
                wag: 0.0,
                ..sit
            }
        }
        Act::Bongo => {
            // Two with the left, one with the right, and again.
            let c = (t * 1.5).fract() * 4.0;
            let hit = |at: f32| hold(at - 0.45, at - 0.2, at - 0.12, at, c);
            let (near, far) = (hit(1.0) + hit(2.0), hit(3.0) + hit(4.0));
            Pose {
                front: 0.75,
                turn: 0.05,
                chest_y: -28.0,
                head_x: 6.0,
                head_y: sit.head_y + 1.5 - 1.2 * (near + far),
                head_a: 0.07 * (near - far),
                fn_x: 17.0,
                fn_y: -3.0 - 19.0 * near,
                ff_x: 17.0,
                ff_y: -3.0 - 19.0 * far,
                spread: 8.5,
                lips: 0.7,
                pupil: 0.8,
                mouth: 0.0,
                wag: 0.3,
                ..sit
            }
        }
        Act::Drool => {
            // It stares up at it, and forgets to shut its mouth. The thread gets longer and longer, until the drop at its end lets go.
            let x = t % DROOL;
            let k = ease(0.1, 0.45, t);
            let snap = ease(2.75, 2.9, x);
            Pose {
                front: 0.8,
                turn: 0.03,
                chest_y: -30.5,
                head_x: 6.0,
                head_y: sit.head_y - 3.5 * k + 0.5 * (t * 1.7).sin(),
                head_a: 0.09 * k,
                nod: -0.36 * k,
                pupil: 0.62 + 0.53 * k,
                aloft: 0.49 * k,
                mouth: (0.62 + 0.10 * snap * (1.0 - ease(2.9, 3.3, x))) * k,
                howl: 0.3 * k,
                ear_l: 0.3 * k,
                ear_r: 0.3 * k,
                drool: k * (0.24 + 0.76 * ease(0.1, 2.7, x) * (1.0 - snap)),
                drip: ease(2.75, 2.76, x) * ((x - 2.75) / 0.4).clamp(0.0, 1.0),
                pool: 0.55 * ease(3.1, 3.35, t) + 0.45 * ease(3.1 + DROOL, 3.35 + DROOL, t),
                wag: 0.03,
                ..sit
            }
        }
        Act::Cough => {
            // It draws breath, and then it comes, three times. Each one goes through all of it.
            let x = t % 2.3;
            let at = [0.35, 0.75, 1.15];
            let hack = at.iter().map(|a| hold(*a, a + 0.07, a + 0.13, a + 0.36, x)).sum::<f32>();
            let breath = hold(0.0, 0.25, 0.3, 0.4, x);
            let k = ease(0.0, 0.15, t);
            Pose {
                front: 0.75,
                turn: 0.10,
                chest_x: 2.0 + 3.0 * hack,
                chest_y: -26.0 - 2.5 * breath + 2.5 * hack,
                head_x: 7.5 - 2.5 * breath + 5.0 * hack,
                head_y: sit.head_y + 4.0 * k - 5.0 * breath + 5.0 * hack,
                head_a: -0.20 * k + 0.05 * (t * 31.0).sin() * hack,
                nod: 0.05 * k - 0.30 * breath + 0.22 * hack,
                // Screwed up a little. One looks past you on the left and one on the right, but both of them ahead.
                eye: 1.0 - 0.36 * k,
                pupil: 0.62 + 0.14 * k,
                stray: 0.8 * k,
                mouth: k * (0.55 + 0.45 * hack),
                howl: k * (0.60 + 0.40 * hack),
                loll: 0.10 * hack,
                ear_l: 1.22 * k,
                ear_r: 1.05 * k,
                spray: at.iter().map(|a| ((x - a - 0.04) / 0.36).clamp(0.0, 1.0)).filter(|s| *s < 1.0).fold(0.0, f32::max),
                wide: 1.0 + 0.04 * hack,
                high: 1.0 - 0.05 * hack,
                wag: 0.08,
                ..sit
            }
        }
        Act::Ascend => {
            // The eyes first, then the tongue, and then there is light.
            let k = ease(0.1, 0.6, t);
            let gone = ease(0.3, 0.7, t);
            Pose {
                front: 0.76,
                turn: 0.05,
                chest_y: -30.0,
                head_x: 4.5,
                head_y: sit.head_y - 3.0 * k + 0.7 * (t * 2.6).sin() * k,
                head_a: 0.10 * k + 0.02 * (t * 2.1).sin(),
                nod: -0.16 * k,
                eye: 1.0 - 0.40 * k,
                brow: 0.55 * k,
                pupil: 0.62 - 0.2 * k,
                stray: 0.7 * k,
                haw: k,
                aloft: 0.42 * k,
                mouth: gone,
                howl: 0.6 * gone,
                loll: 0.85 * ease(0.4, 0.9, t) * (0.96 + 0.04 * (t * 6.0).sin()),
                jowl: k,
                ear_l: 0.2 * k,
                ear_r: 0.2 * k,
                halo: ease(0.6, 0.85, t) * (0.92 + 0.08 * (t * 7.0).sin()),
                wag: 0.0,
                ..sit
            }
        }
        Act::Load => {
            // It looks at nothing, down there beside it. Now and then it blinks.
            let k = ease(0.05, 0.5, t);
            let blink = hold(2.6, 2.68, 2.74, 2.9, t % 3.7);
            Pose {
                front: 0.45,
                turn: 0.25 + 0.12 * k,
                chest_y: -28.0,
                head_x: 5.0 + 2.5 * k,
                head_y: sit.head_y + 4.0 * k,
                head_a: 0.08 * k,
                nod: 0.62 * k,
                eye: (1.0 - 0.41 * k) * (1.0 - blink),
                brow: -0.6 * k,
                pupil: 0.62 + 0.52 * k,
                aloft: -1.0 * k,
                lips: -0.7 * k,
                ear_l: 0.62 * k,
                ear_r: 0.62 * k,
                wheel: ease(0.2, 0.5, t),
                wag: 0.0,
                ..sit
            }
        }
        _ => base,
    }
}
