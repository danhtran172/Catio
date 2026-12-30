//! Pictures of the things you care for it with: they come from Blender, see `art/game.py`, or from `diorama::goods`, and are only made to fit here.
use crate::life::Fill;
use crate::pantry::Food;
use crate::pen::{bx, Pen};
use crate::sheet;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use windows_numerics::Matrix3x2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Good {
    Bowl,
    Dry,
    Paste,
    Fish,
    Water,
    Kibble,
    Mix,
    Pate,
    Tuna,
    Mackerel,
    Salmon,
    Jug,
    Comb,
    /// The bowl for water, with nothing in it.
    Blue,
    /// One and two thirds of what is in a bowl.
    Dry1,
    Dry2,
    Paste1,
    Paste2,
    Fish1,
    Fish2,
    Water1,
    Water2,
    /// What a kitten gets, and its own bowl, with nothing in it and with either of them.
    Milk,
    Porridge,
    Pink,
    Lap1,
    Lap2,
    Lap,
    Soft1,
    Soft2,
    Soft,
}
impl Good {
    #[cfg(test)]
    pub const ALL: [Good; 31] = [
        Good::Bowl,
        Good::Dry,
        Good::Paste,
        Good::Fish,
        Good::Water,
        Good::Kibble,
        Good::Mix,
        Good::Pate,
        Good::Tuna,
        Good::Mackerel,
        Good::Salmon,
        Good::Jug,
        Good::Comb,
        Good::Blue,
        Good::Dry1,
        Good::Dry2,
        Good::Paste1,
        Good::Paste2,
        Good::Fish1,
        Good::Fish2,
        Good::Water1,
        Good::Water2,
        Good::Milk,
        Good::Porridge,
        Good::Pink,
        Good::Lap1,
        Good::Lap2,
        Good::Lap,
        Good::Soft1,
        Good::Soft2,
        Good::Soft,
    ];
    fn file(self) -> &'static [u8] {
        macro_rules! files { ($($f:literal),+) => { [$(include_bytes!(concat!("../res/kitchen/", $f, ".png")) as &[u8]),+] }; }
        files![
            "bowl-empty", "bowl-food", "bowl-pate", "bowl-fish", "bowl-water", "kibble", "mix", "pate", "tuna", "mackerel", "salmon", "water", "brush", "bowl-blue", "bowl-food-1", "bowl-food-2",
            "bowl-pate-1", "bowl-pate-2", "bowl-fish-1", "bowl-fish-2", "bowl-water-1", "bowl-water-2", "milk", "porridge", "bowl-pink", "bowl-milk-1", "bowl-milk-2", "bowl-milk",
            "bowl-porridge-1", "bowl-porridge-2", "bowl-porridge"
        ][self as usize]
    }
    /// How large the picture is, in the units of the cat, and how much of it is above the ground.
    pub fn frame(self) -> (f32, f32, f32) {
        (44.0, 44.0, 36.0)
    }
    pub fn of(f: Food) -> Good {
        [Good::Kibble, Good::Mix, Good::Pate, Good::Tuna, Good::Mackerel, Good::Salmon, Good::Milk, Good::Porridge][f as usize]
    }
    /// A bowl with that in it, from nothing to all of it, in thirds.
    fn served(f: Fill, thirds: usize) -> Good {
        let all = match f {
            Fill::Water => [Good::Blue, Good::Water1, Good::Water2, Good::Water],
            Fill::Food(Food::Kibble | Food::Mix) => [Good::Bowl, Good::Dry1, Good::Dry2, Good::Dry],
            Fill::Food(Food::Pate | Food::Tuna) => [Good::Bowl, Good::Paste1, Good::Paste2, Good::Paste],
            Fill::Food(Food::Milk) => [Good::Pink, Good::Lap1, Good::Lap2, Good::Lap],
            Fill::Food(Food::Porridge) => [Good::Pink, Good::Soft1, Good::Soft2, Good::Soft],
            Fill::Food(_) => [Good::Bowl, Good::Fish1, Good::Fish2, Good::Fish],
        };
        all[thirds.min(3)]
    }
}

type Dots = Rc<(u32, u32, Vec<u8>)>;
thread_local! {
    static MADE: RefCell<HashMap<(Good, u32), Dots>> = RefCell::default();
}
fn fitted(g: Good, w: u32) -> Option<Dots> {
    MADE.with_borrow_mut(|m| {
        if let Some(d) = m.get(&(g, w)) {
            return Some(d.clone());
        }
        if m.len() > 60 {
            m.clear();
        }
        let (fw, fh, _) = g.frame();
        let h = (w as f32 * fh / fw).round().max(1.0) as u32;
        let d = Rc::new((w, h, sheet::picture(g.file(), w, h).ok()?));
        m.insert((g, w), d.clone());
        Some(d)
    })
}
/// Stands on the ground at `x`, `y`, `size` times as large as beside the cat. `dense` is how much of it can be seen, from 0 to 1.
pub fn paint(pen: &Pen, g: Good, x: f32, y: f32, size: f32, dense: f32) {
    let (k, ox, oy) = pen.place();
    let (fw, _, up) = g.frame();
    let w = (fw * size * k).round().max(1.0) as u32;
    let Some(d) = fitted(g, w) else { return };
    let at = |v: f32| v.round() as i32;
    let (px, py) = (at(ox + x * k - w as f32 / 2.0), at(oy + (y - up * size) * k));
    if dense >= 0.995 {
        return pen.dots(px, py, d.0 as usize, d.1 as usize, &d.2);
    }
    let faint: Vec<u8> = d.2.iter().map(|v| (*v as f32 * dense.max(0.0)) as u8).collect();
    pen.dots(px, py, d.0 as usize, d.1 as usize, &faint);
}
/// Something that flies: its middle is at `x`, `y`, and it is turned by so much, in radians.
pub fn turned(pen: &Pen, g: Good, x: f32, y: f32, size: f32, turn: f32) {
    let (fw, fh, up) = g.frame();
    let Some(d) = fitted(g, (fw * size * pen.place().0).round().max(1.0) as u32) else { return };
    let Some(sheet) = pen.sheet(d.0 as usize, d.1 as usize, &d.2) else { return };
    let (s, k) = (turn.sin() * size, turn.cos() * size);
    pen.with(Matrix3x2 { M11: k, M12: s, M21: -s, M22: k, M31: x, M32: y }, |pen| {
        // The food lies on the ground of its picture, and is about so high.
        pen.piece(&sheet, bx(0.0, 0.0, d.0 as f32, d.1 as f32), bx(-fw / 2.0, 12.0 - up, fw, fh), 1.0);
    });
}
/// A bowl, and as much in it as there is left. Every picture has all of the bowl, so nothing shines through, but for a moment between two of them.
pub fn bowl(pen: &Pen, f: Fill, left: f32, x: f32, y: f32, size: f32) {
    let v = (left - 0.02).clamp(0.0, 1.0) * 3.0;
    let (less, next) = (v.floor() as usize, ((v - v.floor()) / 0.12).min(1.0));
    if next < 1.0 {
        paint(pen, Good::served(f, less), x, y, size, 1.0);
    }
    if next > 0.0 {
        paint(pen, Good::served(f, less + 1), x, y, size, next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pictures_are_there_and_have_the_right_shape() {
        for g in Good::ALL {
            let (w, h) = sheet::size(g.file()).unwrap();
            let (fw, fh, _) = g.frame();
            assert!((w as f32 / h as f32 - fw / fh).abs() < 0.01, "{g:?} {w} {h}");
        }
    }
}
