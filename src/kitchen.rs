//! What you feed it with: a bowl stands on the bar for half a minute, or until the cat has time for it, and what you have just taken sticks to your hand until you put it down somewhere.
//! What there is in the fridge, and what can be cooked, is on the card of the cat (`card`).
use crate::clock::DISH_STAYS;
use crate::goods::{self, Good};
use crate::layer::Layer;
use crate::life::{Dish, Fill};
use crate::pantry::{Craft, Food, Goes, Pantry};
use crate::pen::{Ink, Studio};
use crate::world::World;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::HWND;

/// In your hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Held {
    Bowl(Fill),
    Comb,
}
/// What a click landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Bowl(usize),
    Hand,
}

/// A bowl in the hand is put down by itself after so many seconds, and a comb that nobody uses goes away.
const WAITS: f32 = 12.0;
const IDLE: f32 = 15.0;
/// How large things are beside the cat.
const DISH: f32 = 0.78;
/// Seconds in which a bowl fades away.
const FADES: f32 = 0.7;
/// How far the hand goes over it for one stroke of the comb, in units of the cat.
const STROKE: f32 = 40.0;

struct Hand {
    what: Held,
    age: f32,
    /// Where it was, and how far it went over the cat since the last stroke.
    was: (f32, f32),
    went: f32,
}
pub struct Kitchen {
    pub pantry: Pantry,
    pub goes: Goes,
    pub craft: Craft,
    bowls: [Layer; 2],
    shown: [Option<(i32, i32, Fill, i32, i32)>; 2],
    /// How high above the bar the bowls still are, and how fast they fall.
    drop: [(f32, f32); 2],
    grip: Layer,
    hand: Option<Hand>,
}

impl Kitchen {
    pub fn new(studio: &Rc<Studio>, class: PCWSTR) -> Result<Kitchen> {
        let layer = |name| Layer::new(studio, class, name);
        Ok(Kitchen {
            pantry: Pantry::default(),
            goes: Goes::default(),
            craft: Craft::default(),
            bowls: [layer(w!("Catio bowl"))?, layer(w!("Catio water"))?],
            shown: [None; 2],
            drop: [(0.0, 0.0); 2],
            grip: layer(w!("Catio hand"))?,
            hand: None,
        })
    }
    pub fn hit(&self, h: isize) -> Option<Hit> {
        let is = |l: &Layer| l.hwnd.0 as isize == h;
        match () {
            _ if is(&self.grip) => Some(Hit::Hand),
            _ => (0..2).find(|i| is(&self.bowls[*i])).map(Hit::Bowl),
        }
    }
    #[cfg(test)]
    pub fn window(&self) -> HWND {
        self.grip.hwnd
    }
    pub fn held(&self) -> Option<Held> {
        self.hand.as_ref().map(|h| h.what)
    }
    /// Something moves here, so pictures have to come quickly.
    pub fn busy(&self) -> bool {
        self.hand.is_some() || self.drop.iter().any(|d| d.0 > 0.0)
    }
    /// Take this in the hand. What was there before goes back.
    pub fn grasp(&mut self, what: Held, p: (f32, f32)) {
        self.release();
        self.hand = Some(Hand { what, age: 0.0, was: p, went: 0.0 });
    }
    /// Nothing in the hand any more. A meal goes back into the fridge.
    pub fn release(&mut self) -> Option<Held> {
        let h = self.hand.take()?;
        self.grip.hide();
        if let Held::Bowl(Fill::Food(f)) = h.what {
            self.pantry.put(f, 1);
        }
        Some(h.what)
    }
    /// Put it down: what, and where on the bar.
    pub fn put(&mut self, p: (f32, f32), w: &World, s: f32) -> Option<(Fill, f32)> {
        let Some(Held::Bowl(fill)) = self.held() else {
            self.release();
            return None;
        };
        self.hand = None;
        self.grip.hide();
        let far = 34.0 * s;
        let x = p.0.clamp(w.left + far, (w.right - far).max(w.left + far));
        let i = (fill == Fill::Water) as usize;
        self.drop[i] = ((w.bare(x) - p.1 - 10.0 * s).clamp(0.0, w.bottom - w.top), 0.0);
        Some((fill, x))
    }

    /// The pointer goes over the cat with the comb. Tells how many strokes that were. `over`: it is on the cat.
    fn strokes(&mut self, p: (f32, f32), over: bool, s: f32) -> f32 {
        let Some(h) = self.hand.as_mut().filter(|h| h.what == Held::Comb) else { return 0.0 };
        let went = (p.0 - h.was.0).hypot(p.1 - h.was.1) / s;
        h.was = p;
        if !over {
            return 0.0;
        }
        h.age = 0.0;
        // One jump is not a stroke.
        h.went += went.min(STROKE);
        let n = (h.went / STROKE * 4.0).floor() / 4.0;
        h.went -= n * STROKE;
        n
    }
    pub fn hide(&mut self) {
        self.bowls.iter_mut().for_each(Layer::hide);
        self.shown = [None; 2];
        self.grip.hide();
    }
    /// The bowls are behind the cat, which puts its head over them.
    pub fn raise_bowls(&self) {
        (0..2).filter(|i| self.shown[*i].is_some()).for_each(|i| self.bowls[i].raise());
    }
    /// The hand is in front of everything.
    pub fn raise(&self) {
        if self.hand.is_some() {
            self.grip.raise();
        }
    }
    /// Let time go by, and paint. `over`: the pointer is on the cat, whose window is `cat`. Tells how much it was combed, and whether the bowl in the hand
    /// wants to be put down by itself.
    pub fn frame(&mut self, dt: f32, w: &World, s: f32, p: (f32, f32), over: bool, cat: HWND, dishes: &[Option<Dish>; 2]) -> (f32, bool) {
        for i in 0..2 {
            let (high, speed) = &mut self.drop[i];
            if *high > 0.0 {
                *speed += 2600.0 * w.k * dt;
                *high = (*high - *speed * dt).max(0.0);
            }
            let Some(d) = dishes[i] else {
                self.bowls[i].hide();
                self.shown[i] = None;
                self.drop[i] = (0.0, 0.0);
                continue;
            };
            let y = w.bare(d.x) - self.drop[i].0;
            let solid = ((DISH_STAYS - d.age) / FADES).clamp(0.0, 1.0);
            let now = (d.x as i32, y as i32, d.fill, (d.left * 40.0).ceil() as i32, (solid * 255.0) as i32);
            if self.shown[i] != Some(now) {
                self.bowls[i].solid = solid;
                let size = s * DISH;
                let (left, top) = ((d.x - 24.0 * size).floor(), (y - 38.0 * size).floor());
                let done = self.bowls[i].show(left as i32, top as i32, (48.0 * size).ceil() as i32, (47.0 * size).ceil() as i32, |pen| goods::bowl(pen, d.fill, d.left, d.x - left, y - top, size));
                if self.shown[i].is_none() {
                    self.bowls[i].behind(cat);
                }
                self.shown[i] = done.is_ok().then_some(now);
            }
        }
        let n = self.strokes(p, over, s);
        let Some(h) = &mut self.hand else { return (n, false) };
        h.age += dt;
        let (what, age) = (h.what, h.age);
        if what == Held::Comb && age > IDLE {
            self.release();
            return (n, false);
        }
        let size = (s * 0.95).max(0.9 * w.k);
        let half = 34.0 * size;
        let _ = self.grip.show((p.0 - half) as i32, (p.1 - half) as i32, (half * 2.0) as i32, (half * 2.0) as i32, |pen| {
            // It takes the click, even where there is nothing of the picture.
            pen.oval(half, half, half - 1.0, half - 1.0, Ink(0x000000, 0.006));
            match what {
                Held::Bowl(f) => goods::bowl(pen, f, 1.0, half, half + 9.0 * size, size * 0.85),
                Held::Comb => goods::paint(pen, Good::Comb, half + 5.0 * size, half + 17.0 * size, size, 1.0),
            }
        });
        if age <= dt {
            self.grip.raise();
        }
        (n, what != Held::Comb && age > WAITS)
    }

    /// Lines for the file. What is still in the hand goes back into the fridge, and so does `out`, which stands there and nobody has touched.
    pub fn write(&self, out: Option<Food>) -> String {
        let mut p = self.pantry.clone();
        if let Some(f) = out {
            p.put(f, 1);
        }
        if let Some(Held::Bowl(Fill::Food(f))) = self.held() {
            p.put(f, 1);
        }
        p.write() + &self.goes.write() + &self.craft.write()
    }
    pub fn read(&mut self, text: &str) {
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            self.pantry.read(k, v);
            self.goes.read(k, v);
            self.craft.read(k, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kitchen() -> Kitchen {
        // Any class of Windows will do: nothing is shown here.
        Kitchen::new(&Studio::new().unwrap(), w!("Static")).unwrap()
    }
    #[test]
    fn it_remembers_what_there_is() {
        let mut a = kitchen();
        a.pantry.put(Food::Tuna, 2);
        a.goes.take(Food::Salmon);
        a.craft.made(Food::Kibble, 3);
        let mut b = kitchen();
        // An older one has also written where the fridge and the stove stood.
        b.read(&(a.write(None) + "fridge at = 0.5\nstove at = 0.25\n"));
        assert_eq!((&a.pantry, &a.goes, &a.craft), (&b.pantry, &b.goes, &b.craft));
        assert_eq!((b.goes.left(Food::Salmon), b.craft.hard(Food::Kibble)), (0, 1));
    }
    #[test]
    fn only_what_was_put_down_is_gone() {
        let mut k = kitchen();
        assert!(k.pantry.take(Food::Kibble));
        k.grasp(Held::Bowl(Fill::Food(Food::Kibble)), (0.0, 0.0));
        // The program ends with a bowl in the hand.
        let mut next = kitchen();
        next.read(&k.write(None));
        assert_eq!(next.pantry.has(Food::Kibble), 3);
        // Something else in the hand instead.
        assert!(k.pantry.take(Food::Kibble));
        k.grasp(Held::Bowl(Fill::Food(Food::Kibble)), (0.0, 0.0));
        k.grasp(Held::Comb, (0.0, 0.0));
        assert_eq!(k.pantry.has(Food::Kibble), 3);
        // Down on the bar it is used up, unless nobody has touched it.
        assert!(k.pantry.take(Food::Kibble));
        k.grasp(Held::Bowl(Fill::Food(Food::Kibble)), (0.0, 0.0));
        let w = World { left: 0.0, right: 1920.0, top: 0.0, floor: 1020.0, base: 1080.0, bottom: 1080.0, islands: vec![], k: 1.0, covered: true, den: None, nest: None, icons: vec![] };
        assert_eq!(k.put((500.0, 900.0), &w, 1.0), Some((Fill::Food(Food::Kibble), 500.0)));
        next.read(&k.write(None));
        assert_eq!((k.pantry.has(Food::Kibble), next.pantry.has(Food::Kibble)), (2, 2));
        next.read(&k.write(Some(Food::Kibble)));
        assert_eq!((k.pantry.has(Food::Kibble), next.pantry.has(Food::Kibble)), (2, 3));
    }
    /// There is always enough of it, so none of it is kept for later.
    #[test]
    fn milk_does_not_go_back_into_the_fridge() {
        let mut k = kitchen();
        let had = k.pantry.clone();
        for f in Food::SOFT {
            assert!(k.pantry.take(f));
            k.grasp(Held::Bowl(Fill::Food(f)), (0.0, 0.0));
            let mut next = kitchen();
            next.read(&k.write(Some(f)));
            k.release();
            assert_eq!((&k.pantry, &next.pantry), (&had, &had));
        }
    }
    #[test]
    fn the_comb_counts_only_on_the_cat() {
        let mut k = kitchen();
        k.grasp(Held::Comb, (0.0, 0.0));
        let mut rub = |over| (1..=100).map(|i| k.strokes((if i % 2 == 0 { 20.0 } else { 0.0 }, 0.0), over, 1.0)).sum::<f32>();
        assert_eq!(rub(false), 0.0);
        assert!((rub(true) - 50.0).abs() < 1.5);
    }
}
