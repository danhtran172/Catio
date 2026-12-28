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
        fn_x: 19.0,
        ff_x: 13.0,
        bn_x: -19.0,
        bf_x: -25.0,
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
            let s = (t * 7.0).sin();
            Pose { front: 0.35, head_x: -3.0, head_y: -45.0 + s * 2.2, turn: -0.95, nod: 0.85, head_a: 0.15, eye: 0.0, glad: 0.15, mouth: 0.25 + s * 0.2, ..sit }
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
                fn_x: 19.0 + k * 3.0,
                ff_x: 13.0 - k * 3.0,
                bn_x: -19.0 - k * 3.0,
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
            Pose {
                roll: -k,
                hip_x: -13.0,
                hip_y: -15.0,
                hip_r: 14.0,
                chest_x: 6.0,
                chest_y: -15.0,
                chest_r: 12.5,
                head_x: 22.0,
                head_y: -17.0,
                turn: 0.35,
                nod: 0.1,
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
            let s = (t * 27.0).sin() * 0.4;
            Pose {
                front: 0.25,
                arch: 13.0,
                hip_x: -9.0 + s,
                hip_y: -31.0,
                hip_r: 13.0,
                chest_x: 7.0 + s,
                chest_y: -31.0,
                chest_r: 12.0,
                head_x: 20.0,
                head_y: -41.0,
                turn: 0.4,
                nod: 0.1,
                fn_x: 7.0,
                ff_x: 3.0,
                bn_x: -8.0,
                bf_x: -4.0,
                tail_a: -1.75,
                bend: 0.3,
                curl: -0.6,
                tail_l: 52.0,
                ear_l: 0.7,
                ear_r: 0.7,
                pupil: 0.45,
                mouth: 0.55,
                ..base
            }
        }
        Act::Hiss => {
            let s = (t * 30.0).sin() * 0.4;
            Pose {
                hip_x: -17.0,
                hip_y: -22.0,
                chest_x: 4.0,
                chest_y: -20.0,
                head_x: 9.0 + s,
                head_y: -41.0,
                turn: 0.4,
                nod: -0.1,
                fn_x: 15.0,
                ff_x: 9.0,
                tail_a: -2.8,
                bend: 0.6,
                curl: 0.8,
                wag: 0.6,
                ear_l: 0.95,
                ear_r: 0.95,
                eye: 0.62,
                pupil: 0.4,
                mouth: 1.0,
                ..base
            }
        }
        Act::Startle => {
            let a = (t / 0.42).min(1.0);
            let h = 4.0 * a * (1.0 - a) * 19.0;
            let low = ease(0.36, 0.5, t) * 5.0;
            Pose {
                arch: 6.0 - low,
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
                tail_a: -1.6,
                tail_l: 50.0,
                curl: 0.0,
                ear_l: 0.55,
                ear_r: 0.55,
                pupil: 0.4,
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
            // After its own tail.
            let a = t * 15.0;
            Pose {
                spin: -t * 6.6,
                hip_y: -24.0,
                chest_y: -23.0,
                head_x: 15.0,
                head_y: -42.0,
                turn: -0.55,
                nod: 0.35,
                fn_x: 13.0 + a.cos() * 7.0,
                fn_y: -a.sin().max(0.0) * 6.0,
                ff_x: 9.0 - a.cos() * 7.0,
                ff_y: -(-a.sin()).max(0.0) * 6.0,
                bn_x: -17.0 - a.cos() * 6.0,
                bn_y: -(-a.sin()).max(0.0) * 6.0,
                bf_x: -13.0 + a.cos() * 6.0,
                bf_y: -a.sin().max(0.0) * 6.0,
                tail_a: 3.0,
                bend: 0.3,
                curl: 0.4,
                wag: 0.6,
                pupil: 0.84,
                mouth: 0.3,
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
                ff_x: 20.0,
                ff_y: -5.0,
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
        _ => base,
    }
}
