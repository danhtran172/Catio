//! The small pictures on the cards, each about 18 units large.
use crate::faces;
use crate::paw;
use crate::pen::{bx, hull, ink, Align, Pen};
use crate::room::{FONT, ICONS};
use crate::toybox;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Fridge,
    Stove,
    /// A fish.
    Food,
    Water,
    /// Where it has run.
    Track,
    Comb,
    Toys,
    Guest,
    Home,
    Nap,
    Deep,
    Wake,
    Info,
    Photos,
    Faces,
    Settings,
    Quit,
    Dress,
    Room,
    Park,
}

/// Around `x`, `y`, in the colour `c`. `back` is what lies behind it.
pub fn paint(pen: &Pen, glyph: Glyph, x: f32, y: f32, c: u32, back: u32) {
    let arc = |ox: f32, oy: f32, r: f32, from: f32, to: f32| -> Vec<(f32, f32)> {
        (0..=14).map(|i| (from + (to - from) * i as f32 / 14.0).to_radians()).map(|a| (x + ox + a.cos() * r, y + oy + a.sin() * r)).collect()
    };
    match glyph {
        Glyph::Fridge => {
            pen.round_box(bx(x - 6.5, y - 9.0, 13.0, 18.0), 3.0, ink(c));
            pen.line(&[(x - 7.0, y - 2.6), (x + 7.0, y - 2.6)], 1.3, ink(back));
            for (a, b) in [(-6.4, -4.8), (0.4, 3.8)] {
                pen.line(&[(x - 3.4, y + a), (x - 3.4, y + b)], 1.5, ink(back));
            }
        }
        Glyph::Stove => {
            // A pot on it, and the door of the oven.
            pen.round_box(bx(x - 4.6, y - 9.4, 9.2, 5.4), 1.4, ink(c));
            pen.line(&[(x - 6.4, y - 7.8), (x + 6.4, y - 7.8)], 1.5, ink(c));
            pen.round_box(bx(x - 8.4, y - 2.8, 16.8, 12.0), 2.6, ink(c));
            pen.round_box(bx(x - 5.0, y + 1.6, 10.0, 4.8), 1.4, ink(back));
            for dx in [-4.0, 0.0, 4.0] {
                pen.oval(x + dx, y - 0.5, 0.95, 0.95, ink(back));
            }
        }
        Glyph::Food => {
            pen.fill(&hull(&[(x - 7.4, y, 0.8), (x - 2.0, y, 4.8), (x + 4.4, y, 0.8)], 48), ink(c));
            pen.fill(&hull(&[(x + 3.2, y, 0.7), (x + 8.2, y - 4.2, 0.9), (x + 8.2, y + 4.2, 0.9)], 24), ink(c));
            pen.oval(x - 4.2, y - 1.2, 1.1, 1.1, ink(back));
        }
        Glyph::Water => {
            pen.fill(&hull(&[(x, y - 8.6, 0.5), (x, y + 2.4, 5.9)], 48), ink(c));
            pen.line(&arc(0.0, 2.4, 3.4, 100.0, 172.0), 1.4, ink(back));
        }
        Glyph::Track => paw::mark(pen, x, y, 17.0, ink(c)),
        Glyph::Comb => {
            pen.round_box(bx(x - 9.0, y - 6.0, 18.0, 5.4), 2.4, ink(c));
            for i in 0..6 {
                let at = x - 7.4 + i as f32 * 2.96;
                pen.line(&[(at, y - 2.0), (at, y + 6.4)], 1.5, ink(c));
            }
        }
        Glyph::Toys => toybox::icon(pen, x, y - 1.0, c, back),
        Glyph::Guest => {
            // A butterfly.
            for s in [-1.0, 1.0] {
                let wing = |dx: f32, dy: f32, r: f32, tip: (f32, f32), q: f32| hull(&[(x + s * dx, y + dy, r), (x + s * tip.0, y + tip.1, q)], 24);
                pen.fill(&wing(6.0, -4.0, 3.6, (1.6, 0.0), 0.6), ink(c));
                pen.fill(&wing(4.6, 4.6, 2.8, (1.6, 1.0), 0.6), ink(c));
                pen.line(&[(x, y - 4.0), (x + s * 1.2, y - 7.4), (x + s * 2.8, y - 9.0)], 1.1, ink(c));
            }
            pen.oval(x, y + 0.6, 1.1, 5.4, ink(c));
        }
        Glyph::Home => {
            // Its cushion.
            pen.fill(&hull(&[(x - 6.6, y + 3.6, 3.2), (x + 6.6, y + 3.6, 3.2)], 40), ink(c));
            pen.oval(x, y + 0.6, 8.4, 3.6, ink(c));
            pen.oval(x, y + 0.2, 5.6, 1.7, ink(back));
            pen.line(&[(x, y - 9.0), (x, y - 5.0)], 1.7, ink(c));
            pen.line(&[(x - 2.8, y - 6.6), (x, y - 3.8), (x + 2.8, y - 6.6)], 1.7, ink(c));
        }
        Glyph::Nap => {
            pen.oval(x - 0.5, y + 0.3, 8.0, 8.0, ink(c));
            pen.oval(x + 3.4, y - 2.9, 6.8, 6.8, ink(back));
        }
        Glyph::Deep => {
            for (dx, dy, s) in [(-4.6, 4.2, 2.7), (3.4, -2.6, 4.7)] {
                pen.line(&[(x + dx - s, y + dy - s), (x + dx + s, y + dy - s), (x + dx - s, y + dy + s), (x + dx + s, y + dy + s)], 2.1, ink(c));
            }
        }
        Glyph::Wake => {
            pen.oval(x, y, 4.6, 4.6, ink(c));
            for i in 0..8 {
                let (s, k) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                pen.line(&[(x + k * 6.9, y + s * 6.9), (x + k * 8.6, y + s * 8.6)], 1.9, ink(c));
            }
        }
        Glyph::Info => {
            pen.oval(x, y, 8.4, 8.4, ink(c));
            pen.text("i", bx(x - 8.0, y - 9.4, 16.0, 18.0), FONT, 13.0, 750, Align::Center, ink(back));
        }
        Glyph::Photos => {
            // A cat in a photograph, and another one behind it.
            pen.round_box(bx(x - 4.6, y - 9.0, 13.6, 14.0), 2.4, ink(c));
            pen.round_box(bx(x - 10.0, y - 6.6, 15.6, 16.4), 3.0, ink(back));
            pen.round_box(bx(x - 9.0, y - 5.6, 13.6, 14.4), 2.2, ink(c));
            pen.round_box(bx(x - 7.0, y - 3.6, 9.6, 8.2), 1.0, ink(back));
            for side in [-1.0, 1.0] {
                pen.fill(&hull(&[(x - 2.2 + side * 2.3, y - 1.4, 0.5), (x - 2.2 + side * 0.6, y + 0.6, 0.5), (x - 2.2 + side * 2.4, y + 1.8, 0.5)], 24), ink(c));
            }
            pen.oval(x - 2.2, y + 2.0, 2.9, 2.3, ink(c));
        }
        Glyph::Faces => faces::icon(pen, x, y, c, back),
        Glyph::Settings => pen.text("\u{E713}", bx(x - 10.0, y - 10.0, 20.0, 20.0), ICONS, 16.0, 400, Align::Center, ink(c)),
        Glyph::Dress => {
            // A small jumper.
            pen.fill(&[(x - 3.4, y - 7.6), (x + 3.4, y - 7.6), (x + 9.4, y - 3.2), (x + 6.8, y + 0.8), (x + 5.2, y - 0.2), (x + 5.2, y + 8.0), (x - 5.2, y + 8.0), (x - 5.2, y - 0.2), (x - 6.8, y + 0.8), (x - 9.4, y - 3.2)], ink(c));
            pen.oval(x, y - 7.8, 2.9, 2.5, ink(back));
            for dy in [1.6, 4.8] {
                pen.line(&[(x - 5.2, y + dy), (x + 5.2, y + dy)], 1.3, ink(back));
            }
        }
        Glyph::Room => {
            // A little house with its door.
            pen.fill(&hull(&[(x, y - 7.6, 1.0), (x - 8.2, y - 0.4, 1.0), (x + 8.2, y - 0.4, 1.0)], 30), ink(c));
            pen.round_box(bx(x - 6.4, y - 2.0, 12.8, 10.6), 1.6, ink(c));
            pen.fill(&hull(&[(x, y + 3.6, 2.2), (x, y + 8.0, 2.2)], 24), ink(back));
            pen.round_box(bx(x - 3.0, y + 8.6, 6.0, 2.4), 0.0, ink(back));
        }
        Glyph::Park => {
            // A tree, and the grass it stands on.
            pen.fill(&hull(&[(x, y - 5.4, 3.8), (x - 3.4, y - 1.4, 3.6), (x + 3.4, y - 1.4, 3.6)], 40), ink(c));
            pen.line(&[(x, y - 2.0), (x, y + 7.6)], 2.2, ink(c));
            pen.line(&[(x, y + 2.4), (x + 2.6, y - 0.6)], 1.2, ink(back));
            pen.line(&[(x - 8.0, y + 8.2), (x + 8.0, y + 8.2)], 1.9, ink(c));
        }
        Glyph::Quit => {
            pen.line(&arc(0.0, 0.8, 7.0, -52.0, 232.0), 2.0, ink(c));
            pen.line(&[(x, y - 8.0), (x, y - 0.6)], 2.0, ink(c));
        }
    }
}
