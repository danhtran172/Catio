//! What there is to eat, and the fridge it is kept in.
use crate::clock::{AGILE, FILLS, FRIDGE, GOES, RESTS, WETS};
use crate::qte::{steps, HARDEST};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Food {
    Kibble,
    Mix,
    Pate,
    Tuna,
    Mackerel,
    Salmon,
    /// For kittens. Like water these two never run out, and nobody has to cook them.
    Milk,
    Porridge,
}
impl Food {
    /// What is cooked and kept in the fridge.
    pub const ALL: [Food; 6] = [Food::Kibble, Food::Mix, Food::Pate, Food::Tuna, Food::Mackerel, Food::Salmon];
    /// What a kitten gets until it is weaned.
    pub const SOFT: [Food; 2] = [Food::Milk, Food::Porridge];
    pub fn endless(self) -> bool {
        Food::SOFT.contains(&self)
    }
    pub fn id(self) -> &'static str {
        ["kibble", "mix", "pate", "tuna", "mackerel", "salmon", "milk", "porridge"][self as usize]
    }
    pub fn name(self, vi: bool) -> &'static str {
        if vi {
            ["Hạt khô", "Hạt trộn cá", "Pate gà", "Pate cá ngừ", "Cá nục", "Cá hồi", "Sữa", "Cháo"][self as usize]
        } else {
            ["Kibble", "Kibble with fish", "Chicken pâté", "Tuna pâté", "Mackerel", "Salmon", "Milk", "Porridge"][self as usize]
        }
    }
    /// How much there is in it to live on. An ordinary meal is 1.
    pub fn rich(self) -> f32 {
        [1.0, 1.1, 1.15, 1.25, 1.35, 1.5, 1.0, 1.0][self as usize]
    }
    /// How good it is, from 0 to 1. For the best of it a full cat finds room.
    pub fn tasty(self) -> f32 {
        [0.0, 0.25, 0.4, 0.6, 0.75, 1.0, 0.1, 0.1][self as usize]
    }
    /// How much more it thinks of you for it.
    pub fn thanks(self) -> f32 {
        1.0 + 0.8 * self.tasty()
    }
    /// What a whole portion of it gives, in points of 100: for the stomach, and against thirst. Dry food makes thirsty.
    pub fn fills(self) -> i32 {
        FILLS[self as usize]
    }
    pub fn wets(self) -> i32 {
        WETS[self as usize]
    }
    /// And how much more agile it gets.
    pub fn agile(self) -> i32 {
        AGILE[self as usize]
    }
}

/// Nothing goes bad in there, but it is not large.
#[derive(Clone, Debug, PartialEq)]
pub struct Pantry([u32; 6]);
impl Default for Pantry {
    fn default() -> Pantry {
        Pantry([3, 0, 0, 0, 0, 0])
    }
}
impl Pantry {
    pub fn has(&self, f: Food) -> u32 {
        // There is always one more of what never runs out.
        self.0.get(f as usize).map_or(1, |n| *n)
    }
    pub fn all(&self) -> u32 {
        self.0.iter().sum()
    }
    pub fn full(&self) -> bool {
        self.all() >= FRIDGE
    }
    /// As many as there is room for. Tells how many that were.
    pub fn put(&mut self, f: Food, n: u32) -> u32 {
        if f.endless() {
            return 0;
        }
        let n = n.min(FRIDGE.saturating_sub(self.all()));
        self.0[f as usize] += n;
        n
    }
    pub fn take(&mut self, f: Food) -> bool {
        if f.endless() {
            return true;
        }
        let n = &mut self.0[f as usize];
        let had = *n > 0;
        *n -= had as u32;
        had
    }
    pub fn write(&self) -> String {
        Food::ALL.iter().map(|f| format!("{} = {}\n", f.id(), self.has(*f))).collect()
    }
    /// A line of a file, if it is about this.
    pub fn read(&mut self, k: &str, v: &str) {
        if let (Some(f), Ok(n)) = (Food::ALL.iter().find(|f| f.id() == k), v.parse::<u32>()) {
            self.0[*f as usize] = 0;
            self.put(*f, n);
        }
    }
}

/// How often you can still cook each of them. A go is gone once it has begun, whatever comes of it, and they come back one by one.
#[derive(Clone, Debug, PartialEq)]
pub struct Goes {
    left: [u32; 6],
    /// Seconds until there is one more.
    wait: [f32; 6],
}
impl Default for Goes {
    fn default() -> Goes {
        Goes { left: GOES, wait: RESTS }
    }
}
impl Goes {
    pub fn left(&self, f: Food) -> u32 {
        self.left[f as usize]
    }
    /// Until there is one more. `None` if there are as many as there can be.
    pub fn wait(&self, f: Food) -> Option<f32> {
        (self.left(f) < GOES[f as usize]).then_some(self.wait[f as usize])
    }
    pub fn take(&mut self, f: Food) -> bool {
        let n = &mut self.left[f as usize];
        let had = *n > 0;
        *n -= had as u32;
        had
    }
    pub fn live(&mut self, dt: f32) {
        for i in 0..6 {
            let (left, wait) = (&mut self.left[i], &mut self.wait[i]);
            if *left < GOES[i] {
                *wait -= dt;
                while *wait <= 0.0 && *left < GOES[i] {
                    *wait += RESTS[i];
                    *left += 1;
                }
            }
            if *left >= GOES[i] {
                *wait = RESTS[i];
            }
        }
    }
    pub fn write(&self) -> String {
        Food::ALL.iter().map(|f| format!("{0} goes = {1}\n{0} next = {2:.0}\n", f.id(), self.left(*f), self.wait[*f as usize])).collect()
    }
    pub fn read(&mut self, k: &str, v: &str) {
        let Some((id, what)) = k.split_once(' ') else { return };
        let Some(i) = Food::ALL.iter().position(|f| f.id() == id) else { return };
        match what {
            "goes" => self.left[i] = v.parse().map_or(self.left[i], |n: u32| n.min(GOES[i])),
            "next" => self.wait[i] = v.parse().ok().filter(|v: &f32| v.is_finite()).map_or(self.wait[i], |v| v.clamp(1.0, RESTS[i])),
            _ => {}
        }
    }
}

/// How hard the game of each food has become for you, from 0 to `HARDEST`. Easy at first, and harder every time you get all of it. Whoever gets nothing at
/// all has it a little easier the next time, so that nobody is stuck with an empty fridge.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Craft([u32; 6]);
impl Craft {
    pub fn hard(&self, f: Food) -> u32 {
        self.0.get(f as usize).map_or(0, |n| *n)
    }
    /// So many portions came of it.
    pub fn made(&mut self, f: Food, won: u32) {
        let Some(n) = self.0.get_mut(f as usize) else { return };
        if won >= steps(f).len() as u32 {
            *n = (*n + 1).min(HARDEST);
        } else if won == 0 {
            *n = n.saturating_sub(1);
        }
    }
    pub fn write(&self) -> String {
        Food::ALL.iter().map(|f| format!("{} hard = {}\n", f.id(), self.hard(*f))).collect()
    }
    pub fn read(&mut self, k: &str, v: &str) {
        let Some(f) = k.strip_suffix(" hard").and_then(|id| Food::ALL.iter().find(|f| f.id() == id)) else { return };
        if let Ok(n) = v.parse::<u32>() {
            self.0[*f as usize] = n.min(HARDEST);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_food_has_goes_of_its_own_and_gets_them_back_one_by_one() {
        for f in Food::ALL {
            let (most, rest) = (GOES[f as usize], RESTS[f as usize]);
            let mut g = Goes::default();
            // However long it was left alone, there are never more.
            g.live(100.0 * rest);
            assert!(g == Goes::default() && g.wait(f).is_none());
            assert!((0..most).all(|_| g.take(f)) && !g.take(f) && g.left(f) == 0);
            // The others have all of theirs.
            assert!(Food::ALL.iter().all(|o| *o == f || g.left(*o) == GOES[*o as usize]));
            g.live(rest - 1.0);
            assert!(!g.take(f) && g.wait(f).unwrap() <= 1.01);
            // One that is on its way is not started again by using another.
            g.live(rest * 0.5);
            assert!(g.left(f) == 1);
            let wait = g.wait(f);
            assert!(g.take(f) && (wait.is_none() || g.wait(f) == wait));
            let mut back = Goes::default();
            for (k, v) in g.write().lines().filter_map(|l| l.split_once(" = ")) {
                back.read(k, v);
            }
            assert!(back.left(f) == g.left(f) && (back.wait(f).unwrap() - g.wait(f).unwrap()).abs() < 1.0);
            back.read(&format!("{} goes", f.id()), "4000");
            back.read(&format!("{} next", f.id()), "NaN");
            assert_eq!(back.left(f), most);
            g.live(100.0 * rest);
            assert_eq!(g, Goes::default());
        }
    }
    #[test]
    fn what_is_better_can_be_cooked_less_often() {
        assert_eq!(GOES.iter().sum::<u32>(), 12);
        assert!(GOES.windows(2).all(|g| g[1] <= g[0]) && GOES[5] > 0 && RESTS.windows(2).all(|r| r[1] > r[0]));
    }

    #[test]
    fn whoever_gets_all_of_it_finds_it_harder_the_next_time() {
        for f in Food::ALL {
            let all = steps(f).len() as u32;
            let mut c = Craft::default();
            assert_eq!(c.hard(f), 0);
            for n in 1..=HARDEST + 2 {
                c.made(f, all);
                assert_eq!(c.hard(f), n.min(HARDEST));
            }
            // The others are as easy as ever.
            assert!(Food::ALL.iter().all(|o| *o == f || c.hard(*o) == 0));
            let mut back = Craft::default();
            c.write().lines().filter_map(|l| l.split_once(" = ")).for_each(|(k, v)| back.read(k, v));
            assert_eq!(back, c);
            // Some of it changes nothing, and nothing at all makes it easier, but never easier than at first.
            (1..all).for_each(|n| c.made(f, n));
            assert_eq!(c.hard(f), HARDEST);
            c.made(f, 0);
            assert_eq!(c.hard(f), HARDEST - 1);
            (0..9).for_each(|_| c.made(f, 0));
            assert_eq!(c, Craft::default());
            back.read(&format!("{} hard", f.id()), "900");
            back.read(&format!("{} hard", f.id()), "-3");
            assert_eq!(back.hard(f), HARDEST);
        }
    }

    #[test]
    fn it_holds_so_much_and_no_more() {
        let mut p = Pantry::default();
        assert_eq!((p.all(), p.has(Food::Kibble), p.full()), (3, 3, false));
        assert_eq!((p.put(Food::Tuna, 2), p.put(Food::Salmon, 9), p.put(Food::Mix, 1)), (2, 5, 0));
        assert!(p.full() && p.all() == FRIDGE);
        assert!(p.take(Food::Tuna) && p.take(Food::Tuna) && !p.take(Food::Tuna) && !p.full());
    }
    /// They take no room, and there is always some more.
    #[test]
    fn milk_and_porridge_never_run_out() {
        let mut p = Pantry::default();
        for f in Food::SOFT {
            assert!((0..50).all(|_| p.take(f)) && p.put(f, 1) == 0 && !Food::ALL.contains(&f));
        }
        assert_eq!(p, Pantry::default());
        assert!(Food::ALL.iter().all(|f| !f.endless()));
    }
    #[test]
    fn what_is_written_is_read() {
        let mut p = Pantry::default();
        p.put(Food::Mackerel, 2);
        p.take(Food::Kibble);
        let mut back = Pantry::default();
        let read = |to: &mut Pantry, t: &str| t.lines().filter_map(|l| l.split_once(" = ")).for_each(|(k, v)| to.read(k, v));
        read(&mut back, &p.write());
        assert_eq!(back, p);
        read(&mut back, "kibble = 900\ndragon = 3\nmix = many");
        assert!(back.all() == FRIDGE);
    }
    #[test]
    fn better_is_better() {
        for f in Food::ALL.windows(2) {
            assert!(f[1].rich() > f[0].rich() && f[1].tasty() > f[0].tasty() && f[1].thanks() > f[0].thanks());
        }
    }
}
