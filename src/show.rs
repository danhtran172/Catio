//! Pictures of what the little games are played with. They come from Blender, see `art/game.py`, and are only made to fit here.
use crate::pen::{bx, Pen};
use crate::sheet;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use windows_numerics::Matrix3x2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Show {
    /// Dry food in one of three shapes.
    Bit(u8),
    Minnow,
    Cucumber,
    /// Its radius is 10, as that of the next one, which lies there.
    Coin,
    Flat,
    Tin {
        tuna: bool,
    },
    /// So many twelfths of it are open.
    Lid(u8),
    /// It points down.
    Cutter,
    Bubble,
    Net,
    Pond {
        dark: bool,
    },
}
impl Show {
    #[cfg(test)]
    fn all() -> Vec<Show> {
        let mut all: Vec<Show> = (0..3).map(Show::Bit).chain(LIDS.map(Show::Lid)).collect();
        all.extend([Show::Minnow, Show::Cucumber, Show::Coin, Show::Flat, Show::Cutter, Show::Bubble, Show::Net]);
        for a in [false, true] {
            all.extend([Show::Tin { tuna: a }, Show::Pond { dark: a }]);
        }
        all
    }
    fn file(self) -> &'static [u8] {
        macro_rules! file { ($f:literal) => { include_bytes!(concat!("../res/game/", $f, ".png")) as &[u8] }; }
        macro_rules! files { ($($f:literal),+) => { [$(file!($f)),+] }; }
        match self {
            Show::Bit(i) => files!["bit-0", "bit-1", "bit-2"][i as usize % 3],
            Show::Minnow => file!("minnow"),
            Show::Cucumber => file!("cucumber"),
            Show::Coin => file!("coin"),
            Show::Flat => file!("coin-flat"),
            Show::Tin { tuna } => files!["tin-pate", "tin-tuna"][tuna as usize],
            Show::Lid(n) => files!["lid-0", "lid-2", "lid-3", "lid-4", "lid-6", "lid-8", "lid-9", "lid-10", "lid-12"][LIDS.iter().position(|l| *l >= n).unwrap_or(LIDS.len() - 1)],
            Show::Cutter => file!("cutter"),
            Show::Bubble => file!("bubble"),
            Show::Net => file!("net-wide-lit"),
            Show::Pond { dark } => files!["pond", "pond-dark"][dark as usize],
        }
    }
    /// How large the picture is, and how much of it is above the point it stands for, which is always in the middle from left to right.
    fn frame(self) -> (f32, f32, f32) {
        let (w, h) = match self {
            Show::Bit(_) => (16.0, 16.0),
            Show::Minnow => (32.0, 32.0),
            Show::Cucumber => (34.0, 34.0),
            Show::Coin => (23.0, 23.0),
            Show::Flat => return (23.0, 13.0, 8.6),
            Show::Tin { .. } | Show::Lid(_) => (116.0, 116.0),
            Show::Cutter => (20.0, 40.0),
            Show::Bubble => (10.0, 10.0),
            Show::Net => (172.0, 76.0),
            Show::Pond { .. } => (312.0, 176.0),
        };
        (w, h, h / 2.0)
    }
}
/// The lids that there are.
const LIDS: [u8; 9] = [0, 2, 3, 4, 6, 8, 9, 10, 12];

type Dots = Rc<(u32, u32, Vec<u8>)>;
thread_local! {
    static MADE: RefCell<HashMap<(Show, u32), Dots>> = RefCell::default();
}
fn fitted(s: Show, w: u32) -> Option<Dots> {
    MADE.with_borrow_mut(|m| {
        if let Some(d) = m.get(&(s, w)) {
            return Some(d.clone());
        }
        if m.len() > 60 {
            m.clear();
        }
        let (fw, fh, _) = s.frame();
        let h = (w as f32 * fh / fw).round().max(1.0) as u32;
        let d = Rc::new((w, h, sheet::picture(s.file(), w, h).ok()?));
        m.insert((s, w), d.clone());
        Some(d)
    })
}
fn width(pen: &Pen, s: Show, size: f32) -> u32 {
    (s.frame().0 * size * pen.place().0).round().max(1.0) as u32
}
/// What stays where it is: dot for dot, and so as sharp as can be.
pub fn still(pen: &Pen, s: Show, x: f32, y: f32, size: f32) {
    let (k, ox, oy) = pen.place();
    let Some(d) = fitted(s, width(pen, s, size)) else { return };
    let up = s.frame().2;
    pen.dots((ox + x * k - d.0 as f32 / 2.0).round() as i32, (oy + (y - up * size) * k).round() as i32, d.0 as usize, d.1 as usize, &d.2);
}
/// What moves: also between the dots, so that it does not tremble. `grown` is how much of its `size` it has, `turn` in radians.
#[allow(clippy::too_many_arguments)]
pub fn moving(pen: &Pen, s: Show, x: f32, y: f32, size: f32, grown: f32, turn: f32, dense: f32) {
    let Some(d) = fitted(s, width(pen, s, size)) else { return };
    let Some(sheet) = pen.sheet(d.0 as usize, d.1 as usize, &d.2) else { return };
    let (fw, fh, up) = s.frame();
    let (sin, cos) = turn.sin_cos();
    let k = size * grown;
    pen.with(Matrix3x2 { M11: cos * k, M12: sin * k, M21: -sin * k, M22: cos * k, M31: x, M32: y }, |pen| {
        pen.piece(&sheet, bx(0.0, 0.0, d.0 as f32, d.1 as f32), bx(-fw / 2.0, -up, fw, fh), dense);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pictures_have_the_right_shape_and_nothing_is_cut_off() {
        for s in Show::all() {
            let (w, h) = sheet::size(s.file()).unwrap();
            let (fw, fh, _) = s.frame();
            assert!((w as f32 / h as f32 - fw / fh).abs() < 0.02, "{s:?} {w} {h}");
            if matches!(s, Show::Pond { .. }) {
                continue;
            }
            let dots = sheet::picture(s.file(), w, h).unwrap();
            let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
            let most = edge.map(|(x, y)| dots[((y * w + x) * 4 + 3) as usize]).max().unwrap();
            assert!(most < 8, "{s:?} goes on beyond its picture: {most}");
        }
    }
}
