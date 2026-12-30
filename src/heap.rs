//! What the cat is doing outside: while it is gone for that, a small bubble comes out of the corner it went to, above the bar.
//! It goes when the cat comes back. Nothing is left behind, and there is nothing to click on.
use crate::layer::Layer;
use crate::pen::{bx, hull, ink, Pen, Studio};
use crate::sheet;
use crate::world::World;
use std::rc::Rc;
use windows::core::*;

/// The picture, from the left side of the screen and down to the ground.
const WIDE: f32 = 50.0;
const HIGH: f32 = 37.0;
const LINE: u32 = 0x1c1b20;
/// Seconds to pop up.
const GROWS: f32 = 0.22;

#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    x: i32,
    y: i32,
    k: f32,
    /// How far it has popped up, in hundredths.
    grown: i32,
}
pub struct Heap {
    layer: Layer,
    age: f32,
    /// How far above the ground it is, in pixels.
    up: Option<f32>,
    shown: Option<View>,
}
impl Heap {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Heap> {
        let mut layer = Layer::new(studio, class, w!("Catio heap"))?;
        layer.let_through(true);
        Ok(Heap { layer, age: 0.0, up: None, shown: None })
    }
    pub fn raise(&self) {
        if self.shown.is_some() {
            self.layer.raise();
        }
    }
    pub fn hide(&mut self) {
        (self.age, self.up) = (0.0, None);
        if self.shown.take().is_some() {
            self.layer.hide();
        }
    }
    pub fn moving(&self) -> bool {
        self.shown.is_some() && self.age < GROWS
    }
    /// How much of the left end of the screen it takes, in pixels.
    pub fn wide(w: &World) -> f32 {
        WIDE * w.k
    }
    /// `busy`: the cat is outside for that. `tall`: so high is what stands in that corner.
    pub fn frame(&mut self, dt: f32, w: &World, busy: bool, tall: f32) {
        if !busy {
            return self.hide();
        }
        self.age += dt;
        // It makes room, and does not jump.
        let up = self.up.map_or(tall, |u| u + (tall - u) * (1.0 - (-dt * 10.0).exp()));
        self.up = Some(up);
        let k = w.k;
        let part = (self.age / GROWS).min(1.0);
        // A little too far, and back.
        let grown = 1.0 + 2.7 * (part - 1.0).powi(3) + 1.7 * (part - 1.0).powi(2);
        let view = View { x: w.left.round() as i32, y: (w.bare(w.left + 30.0 * k) - HIGH * k - up).round() as i32, k, grown: (grown * 100.0) as i32 };
        if self.shown == Some(view) {
            return;
        }
        let first = self.shown.is_none();
        let done = self.layer.show(view.x, view.y, (WIDE * k).ceil() as i32, (HIGH * k).ceil() as i32, |pen| pen.at(0.0, 0.0, k, |pen| paint(pen, &view)));
        self.shown = done.is_ok().then_some(view);
        if first {
            self.layer.raise();
        }
    }
    /// As pictures, to look at while working on it.
    pub fn draw(dir: &str) -> Result<()> {
        for (name, back) in [("dark", 0x24313a), ("light", 0xdfe6ea)] {
            sheet::png(&format!("{dir}/heap-{name}.png"), 450, 180, 3.0, Some(back), |pen| {
                for (i, grown) in [50, 100].into_iter().enumerate() {
                    pen.at(75.0 * i as f32, 4.0, 1.0, |pen| paint(pen, &View { x: 0, y: 0, k: 1.0, grown }));
                }
            })?;
        }
        Ok(())
    }
}
/// Round, with a little air around what is in it.
fn body() -> crate::pen::Box2 {
    bx(13.0, 4.0, 32.0, 28.0)
}
/// In the manner of what the cat itself says.
fn paint(pen: &Pen, v: &View) {
    let b = body();
    let g = (v.grown as f32 / 100.0).max(0.01);
    // It grows out of its side, where the cat went, and is short.
    let tip = (4.5, b.y + b.h * 0.72);
    pen.at(tip.0 * (1.0 - g), tip.1 * (1.0 - g), g, |pen| {
        let (r, y) = (b.h / 2.0, b.y + b.h / 2.0);
        let round = hull(&[(b.x + r, y, r), (b.right() - r, y, r)], 72);
        let tail = [(b.x + 4.0, b.y + b.h * 0.36), tip, (b.x + 5.0, b.y + b.h * 0.82)];
        for (w, c) in [(4.6, 0xffffff), (1.6, LINE)] {
            pen.edge(&round, w, ink(c));
            pen.edge(&tail, w, ink(c));
        }
        pen.fill(&round, ink(0xffffff));
        pen.fill(&tail, ink(0xffffff));
        pile(pen, b.x + b.w / 2.0, b.bottom() - 5.6, 9.0);
    });
}
/// It stands on `x`, `y`, and is about twice as high as `size`.
fn pile(pen: &Pen, x: f32, y: f32, size: f32) {
    let rolls = [(0.0, 0.32, 0.95, 0.36), (0.04, 0.78, 0.68, 0.32), (-0.03, 1.2, 0.4, 0.28)];
    for (more, c) in [(0.13, 0x4f2f1b), (0.0, 0x8a5a36)] {
        for (dx, up, rx, ry) in rolls {
            pen.oval(x + dx * size, y - up * size, (rx + more) * size, (ry + more) * size, ink(c));
        }
        let tip = [(-0.24 - more, 1.3), (0.16, 1.95 + more * 1.5), (0.27 + more, 1.3)].map(|p| (x + p.0 * size, y - p.1 * size));
        pen.fill(&tip, ink(c));
    }
    pen.line(&[(x - 0.55 * size, y - 0.42 * size), (x - 0.2 * size, y - 0.5 * size)], 0.14 * size, ink(0xc08a5c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fits_into_its_picture() {
        let b = body();
        assert!(b.x > 3.0 && b.y > 3.0 && b.right() < WIDE - 3.0 && b.bottom() < HIGH - 3.0);
    }
}
