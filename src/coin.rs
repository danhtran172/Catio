//! What the cat has brought you: little piles of coins on the bar, until you pick them up. Then they fly to the paw.
use crate::clock::{PILE, PILES};
use crate::layer::Layer;
use crate::pen::{bx, ink, Align, Ink, Pen, Studio};
use crate::purse::Purse;
use crate::room::FONT;
use crate::sheet;
use crate::show::{self, Show};
use crate::sys;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;

/// The picture of a pile, with its feet in the middle and this far above the lower edge.
const WIDE: f32 = 60.0;
const HIGH: f32 = 44.0;
const FEET: f32 = 5.0;
/// So much around it still counts as a click on it.
const NEAR: f32 = 6.0;
/// One coin on the bar.
const BIG: f32 = 7.5;
/// Seconds to fall out of its mouth, to fly to the paw, and to see how many they were.
const FALLS: f32 = 0.42;
const FLIES: f32 = 0.62;
const TELLS: f32 = 1.3;

/// One of them, seen from the front, with the print of a paw.
pub fn one(pen: &Pen, x: f32, y: f32, r: f32) {
    show::still(pen, Show::Coin, x, y, r / 10.0);
}
/// The same on its way. `grown` is how much there is of it already.
pub fn fly(pen: &Pen, x: f32, y: f32, r: f32, grown: f32) {
    show::moving(pen, Show::Coin, x, y, r / 10.0, grown, 0.0, 1.0);
}
/// One that lies there, seen from the side and a little from above.
fn flat(pen: &Pen, x: f32, y: f32, r: f32) {
    show::moving(pen, Show::Flat, x, y - r * 0.36, r / 10.0, 1.0, 0.0, 1.0);
}
/// A pile of them, its feet at `x`, `y`: a few, or many.
fn pile(pen: &Pen, x: f32, y: f32, n: u32) {
    let up = BIG * 0.42;
    pen.haze(x, y - 1.0, if n >= PILE { 24.0 } else { 17.0 }, 4.0, Ink(0x000000, 0.28));
    let stack = |x: f32, y: f32, n: usize| (0..n).for_each(|i| flat(pen, x + [0.0, 0.7, -0.5, 0.4][i % 4], y - up * i as f32, BIG));
    if n >= PILE {
        stack(x - 1.0, y - 3.0, 5);
        stack(x - 13.0, y - 0.6, 3);
        stack(x + 12.5, y - 0.6, 4);
        fly(pen, x + 1.0, y - BIG + 0.6, BIG, 1.0);
    } else {
        stack(x - 4.5, y - 0.4, 2);
        fly(pen, x + 6.5, y - BIG + 0.4, BIG, 1.0);
    }
}
/// How high such a pile is.
fn tall(n: u32) -> f32 {
    if n >= PILE {
        27.0
    } else {
        16.0
    }
}
fn body(n: u32) -> crate::pen::Box2 {
    let half = if n >= PILE { 22.0 } else { 15.0 };
    bx(WIDE / 2.0 - half - NEAR, HIGH - FEET - tall(n) - NEAR, 2.0 * (half + NEAR), tall(n) + NEAR + FEET)
}
/// `y` of what falls down: once, and a little hop after it.
fn hop(part: f32) -> f32 {
    let p = part.clamp(0.0, 1.0);
    if p < 0.6 {
        1.0 - (p / 0.6).powi(2)
    } else {
        let q = (p - 0.6) / 0.4;
        0.22 * 4.0 * q * (1.0 - q)
    }
}
fn paint(pen: &Pen, n: u32, over: bool, up: f32) {
    let b = body(n);
    // It takes the click, also right beside the coins.
    pen.round_box(b, 9.0, if over { Ink(0xffffff, 0.22) } else { Ink(0x000000, 0.006) });
    pile(pen, WIDE / 2.0, HIGH - FEET - up, n);
}
/// What flies: some of them, one after the other. `t` from 0 to 1.
fn swarm(pen: &Pen, x: f32, y: f32, n: u32, t: f32) {
    let many = n.clamp(2, 6);
    for i in 0..many {
        let a = i as f32 * 2.4 + t * 5.0;
        let far = 9.0 * (1.0 - t) * (i > 0) as u8 as f32;
        fly(pen, x + a.cos() * far, y + a.sin() * far, 6.4, 1.0 - 0.25 * t);
    }
}
fn tells(pen: &Pen, x: f32, y: f32, n: u32) {
    let text = format!("+{n}");
    let r = bx(x - 30.0, y - 12.0, 60.0, 24.0);
    // Readable on whatever is behind it.
    for i in 0..16 {
        let (dy, dx) = (i as f32 * std::f32::consts::TAU / 16.0).sin_cos();
        pen.text(&text, bx(r.x + dx * 1.3, r.y + dy * 1.3, r.w, r.h), FONT, 16.0, 750, Align::Center, ink(0x5a3706));
    }
    pen.text(&text, r, FONT, 16.0, 750, Align::Center, ink(0xffd76a));
}

/// Some that you have just picked up.
struct Flight {
    wing: Layer,
    word: Layer,
    n: u32,
    from: (f32, f32),
    age: f32,
}
/// What is shown at one of the places: where, how many, and whether the pointer is on it.
type View = (i32, i32, i32, u32, bool);
pub struct Coins {
    studio: Rc<Studio>,
    class: PCWSTR,
    piles: Vec<(Layer, Option<View>)>,
    /// How long the newest one has been there.
    age: f32,
    many: usize,
    flights: Vec<Flight>,
}
impl Coins {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR, purse: &Purse) -> Result<Coins> {
        let piles = (0..PILES).map(|_| Ok((Layer::new(studio, class, w!("Catio coins"))?, None))).collect::<Result<Vec<_>>>()?;
        Ok(Coins { studio: studio.clone(), class, piles, age: FALLS, many: purse.piles().len(), flights: vec![] })
    }
    /// Which of the piles this window is.
    pub fn hit(&self, h: isize) -> Option<usize> {
        self.piles.iter().position(|p| p.1.is_some() && p.0.hwnd.0 as isize == h)
    }
    #[cfg(test)]
    pub fn window(&self, i: usize) -> windows::Win32::Foundation::HWND {
        self.piles[i].0.hwnd
    }
    pub fn raise(&self) {
        self.piles.iter().filter(|p| p.1.is_some()).for_each(|p| p.0.raise());
    }
    pub fn hide(&mut self) {
        for (l, v) in &mut self.piles {
            l.hide();
            *v = None;
        }
        self.flights.clear();
    }
    pub fn moving(&self) -> bool {
        self.age < FALLS || !self.flights.is_empty()
    }
    /// So many of them fly from there, on the screen, to the paw.
    pub fn fly(&mut self, from: (f32, f32), n: u32) {
        let layer = || {
            let mut l = Layer::new(&self.studio, self.class, w!("Catio coins"))?;
            l.let_through(true);
            Ok::<_, Error>(l)
        };
        // Without a picture they are yours all the same.
        if let (Ok(wing), Ok(word)) = (layer(), layer()) {
            self.flights.push(Flight { wing, word, n, from, age: 0.0 });
        }
    }
    /// The middle of this pile on the screen.
    pub fn middle(&self, i: usize, w: &World, purse: &Purse) -> (f32, f32) {
        let x = w.left + purse.piles()[i].at * (w.right - w.left);
        (x, w.bare(x) - 9.0 * w.k)
    }
    /// `to` is the middle of the paw.
    pub fn frame(&mut self, dt: f32, w: &World, purse: &Purse, to: (f32, f32)) {
        let (k, p) = (w.k, sys::pointer());
        let now = purse.piles();
        self.age += dt;
        if now.len() > self.many {
            self.age = 0.0;
        }
        self.many = now.len();
        for (i, (layer, shown)) in self.piles.iter_mut().enumerate() {
            let Some(pile) = now.get(i) else {
                if shown.take().is_some() {
                    layer.hide();
                }
                continue;
            };
            let x = w.left + pile.at * (w.right - w.left);
            let up = if i + 1 == now.len() { hop(self.age / FALLS) * 14.0 } else { 0.0 };
            let (left, top) = ((x - WIDE / 2.0 * k).round(), (w.bare(x) - (HIGH - FEET) * k).round());
            let over = body(pile.n).has((p.0 as f32 - left) / k, (p.1 as f32 - top) / k);
            let view = (left as i32, top as i32, (up * 4.0) as i32, pile.n, over);
            if *shown == Some(view) {
                continue;
            }
            let first = shown.is_none();
            let done = layer.show(view.0, view.1, (WIDE * k).ceil() as i32, (HIGH * k).ceil() as i32, |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, pile.n, over, up)));
            *shown = done.is_ok().then_some(view);
            if first {
                layer.raise();
            }
        }
        for f in &mut self.flights {
            f.age += dt;
            let first = f.age <= dt;
            let part = f.age / FLIES;
            if part < 1.0 {
                // Slowly at first, over the bar in a bow.
                let t = part * part * (3.0 - 2.0 * part);
                let high = (24.0 + 0.10 * (to.0 - f.from.0).abs() / k).min(90.0) * k;
                let (x, y) = (f.from.0 + (to.0 - f.from.0) * t, f.from.1 + (to.1 - f.from.1) * t - high * 4.0 * t * (1.0 - t));
                let half = 20.0 * k;
                let _ = f.wing.show((x - half) as i32, (y - half) as i32, (half * 2.0) as i32, (half * 2.0) as i32, |pen| pen.at(half, half, k, |pen| swarm(pen, 0.0, 0.0, f.n, t)));
            } else {
                f.wing.hide();
            }
            let told = (f.age / TELLS).min(1.0);
            f.word.solid = ((1.0 - told) * 4.0).min(1.0);
            let y = f.from.1 - (14.0 + 26.0 * (1.0 - (1.0 - told).powi(3))) * k;
            let _ = f.word.show((f.from.0 - 32.0 * k) as i32, (y - 14.0 * k) as i32, (64.0 * k) as i32, (28.0 * k) as i32, |pen| pen.at(32.0 * k, 14.0 * k, k, |pen| tells(pen, 0.0, 0.0, f.n)));
            if first {
                f.wing.raise();
                f.word.raise();
            }
        }
        self.flights.retain(|f| f.age < TELLS);
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        for (name, back) in [("dark", 0x24313a), ("light", 0xdfe6ea)] {
            sheet::png(&format!("{dir}/coins-{name}.png"), 1360, 200, 4.0, Some(back), |pen| {
                for (i, (n, over, up)) in [(3, false, 0.0), (3, true, 0.0), (PILE, false, 0.0), (3, false, 8.0)].into_iter().enumerate() {
                    pen.at(4.0 + 62.0 * i as f32, 3.0, 1.0, |pen| paint(pen, n, over, up));
                }
                swarm(pen, 268.0, 25.0, 3, 0.1);
                tells(pen, 310.0, 25.0, 3);
            })?;
        }
        sheet::png(&format!("{dir}/coins-carried.png"), 1560, 840, 1.0, Some(0xb9d9d2), |pen| {
            use crate::cat::{self, Look};
            use crate::pose::Act;
            for (row, breed) in [0, 2, 9].into_iter().enumerate() {
                for (i, (act, t, step)) in [(Act::Trot, 0.2, 0.2), (Act::Run, 0.2, 0.2), (Act::Run, 0.2, 0.7), (Act::Stand, 0.4, 0.0), (Act::Walk, 0.3, 0.4), (Act::Trot, 0.2, 0.6)].into_iter().enumerate() {
                    let face = if i < 3 { 1.0 } else { -1.0 };
                    let l = Look { breed: crate::breed::of((breed, 0)), pose: crate::breed::of((breed, 0)).pose(act, t, step), t, face, spin: 0.0, shadow: 0.7, behind: false, shape: [2.0, 0.0, 4.0][row], mop: 0.0, wear: crate::dress::BARE, keep: false };
                    pen.at(130.0 + 260.0 * i as f32, 240.0 + 270.0 * row as f32, 2.0, |pen| {
                        cat::paint(pen, &l);
                        let (x, y) = cat::muzzle(&l);
                        fly(pen, x, y, 6.8, 1.0);
                    });
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fits_into_its_picture() {
        for n in [3, PILE, crate::clock::PARTY] {
            let b = body(n);
            assert!(b.x >= 0.0 && b.y >= 0.0 && b.right() <= WIDE && b.bottom() <= HIGH + 0.01, "{n} {b:?}");
        }
    }
    #[test]
    fn it_falls_and_then_it_lies() {
        assert!(hop(0.0) == 1.0 && hop(0.3) < 1.0 && hop(0.6) < 0.01 && hop(0.8) > 0.2 && hop(1.0) < 0.001 && hop(9.0) < 0.001);
    }
}
