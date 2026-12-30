//! The coins: what the cat finds for you, what lies on the bar until you pick it up, what you have, and what you have bought. You cannot work for them.
//! The cat looks for them while it is well and you are there, and it brings more the fonder it is of you.
use crate::bond::Level;
use crate::clock::*;
use crate::decor::{Decor, Slot, Yours};
use crate::dress::{self, Outfit, MANY, THINGS};
use crate::pantry::Food;

/// What they are called, in both languages.
pub const NAME: &str = "catcoin";
/// Nobody needs more than that.
const MOST: u32 = 999_999;
/// Two piles are never closer than that, as a part of the width of the screen.
const APART: f32 = 0.035;

/// On the bar: where, as a part of the width of the screen, and how many.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pile {
    pub at: f32,
    pub n: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Purse {
    coins: u32,
    piles: Vec<Pile>,
    /// What it has found and not brought yet: a few each, and whole piles.
    few: u32,
    whole: u32,
    /// And what it has for its birthday.
    party: u32,
    /// How many of them there have been. Nothing: nobody has counted yet.
    birthdays: Option<u32>,
    /// Seconds towards the next few, the next one at the stove, and the next whole pile.
    finds: f32,
    bakes: f32,
    together: f32,
    /// Which of `THINGS` are yours.
    things: [bool; MANY],
    /// And what for the room.
    house: Yours,
    /// What of `Food::ALL` you can cook.
    dishes: [bool; 6],
}
impl Default for Purse {
    fn default() -> Purse {
        Purse { coins: GIFT, piles: vec![], few: 0, whole: 0, party: 0, birthdays: None, finds: 0.0, bakes: BAKES, together: 0.0, things: std::array::from_fn(|i| THINGS[i].price == 0), house: Yours::default(), dishes: DISHES.map(|price| price == 0) }
    }
}
/// How eagerly a cat that is well looks for coins.
pub fn zeal(l: Level) -> f32 {
    match l {
        Level::Wary | Level::Used => 0.75,
        Level::Trusts => 1.0,
        _ => 1.25,
    }
}

impl Purse {
    pub fn coins(&self) -> u32 {
        self.coins
    }
    pub fn piles(&self) -> &[Pile] {
        &self.piles
    }
    /// Time goes by. `zeal` is 0 for a cat that has other worries, and `deep` is one that is fast asleep.
    pub fn live(&mut self, dt: f32, zeal: f32, deep: bool) {
        self.bakes = (self.bakes + dt).min(BAKES);
        if deep {
            return;
        }
        self.together += dt;
        if self.together >= TOGETHER {
            self.together -= TOGETHER;
            self.whole += 1;
        }
        if self.piles.len() + self.few as usize >= PILES {
            return;
        }
        self.finds += dt * zeal;
        if self.finds >= FINDS {
            self.finds -= FINDS;
            self.few += 1;
        }
    }
    /// It is fonder of you than ever, by so many levels.
    pub fn cheer(&mut self, levels: u32) {
        self.whole += levels;
    }
    /// It has had so many birthdays. One more than the last time is a party, also if the day itself has gone by; true if this was one.
    pub fn turns(&mut self, birthdays: u32) -> bool {
        let last = self.birthdays.get_or_insert(birthdays);
        let more = birthdays > *last;
        *last = birthdays.max(*last);
        self.party += more as u32;
        more
    }
    /// What it would bring next, if there is room for it.
    pub fn due(&self) -> Option<u32> {
        match () {
            _ if self.piles.len() >= PILES => None,
            _ if self.party > 0 => Some(PARTY),
            _ if self.whole > 0 => Some(PILE),
            _ => (self.few > 0).then_some(FEW),
        }
    }
    /// It has put so many down there, or right beside that if something is in the way. `taken`: from where to where, like the place itself.
    pub fn lay(&mut self, at: f32, n: u32, taken: &[(f32, f32)]) {
        let from = match n {
            PARTY => &mut self.party,
            PILE => &mut self.whole,
            _ => &mut self.few,
        };
        // Only what it has found.
        let Some(left) = from.checked_sub(1) else { return };
        *from = left;
        let free = |x: f32| self.piles.iter().all(|p| (p.at - x).abs() >= APART) && taken.iter().all(|t| x < t.0 || x > t.1);
        let at = at.clamp(0.02, 0.98);
        let near = (0..200).map(|i| at + (i / 2) as f32 * 0.01 * if i % 2 == 0 { 1.0 } else { -1.0 }).filter(|x| (0.02..=0.98).contains(x));
        let at = near.into_iter().find(|x| free(*x)).unwrap_or(at);
        self.piles.push(Pile { at, n });
    }
    /// You pick this one up. Tells what it was.
    pub fn pick(&mut self, i: usize) -> Option<Pile> {
        let p = (i < self.piles.len()).then(|| self.piles.remove(i))?;
        self.put(p.n);
        Some(p)
    }
    /// There is one at the stove, for the next game.
    pub fn baked(&self) -> bool {
        self.bakes >= BAKES
    }
    /// There is one right now.
    pub fn bake(&mut self) {
        self.bakes = BAKES;
    }
    /// You have won it.
    pub fn won(&mut self) {
        if std::mem::take(&mut self.bakes) >= BAKES {
            self.put(TREAT);
        }
    }
    pub fn things(&self) -> [bool; MANY] {
        self.things
    }
    /// This thing is yours from now on, if you do not have it and can pay for it. Otherwise nothing changes.
    pub fn buy(&mut self, i: usize) -> bool {
        let Some(left) = self.coins.checked_sub(THINGS[i].price).filter(|_| !self.things[i]) else { return false };
        (self.coins, self.things[i]) = (left, true);
        true
    }
    /// What it wears is yours, however it came by it: there was a time when all of this was free. True if that is news.
    pub fn keeps(&mut self, on: &Outfit) -> bool {
        let was = self.things;
        (0..MANY).filter(|i| on.has(*i)).for_each(|i| self.things[i] = true);
        self.things != was
    }
    pub fn dishes(&self) -> [bool; 6] {
        self.dishes
    }
    /// The same with something new to cook.
    pub fn learn(&mut self, f: Food) -> bool {
        let i = f as usize;
        let Some(left) = self.coins.checked_sub(DISHES[i]).filter(|_| !self.dishes[i]) else { return false };
        (self.coins, self.dishes[i]) = (left, true);
        true
    }
    pub fn house(&self) -> Yours {
        self.house
    }
    /// The same with something for the room.
    pub fn furnish(&mut self, s: Slot, style: usize) -> bool {
        let price = s.styles()[style].price;
        let Some(left) = self.coins.checked_sub(price).filter(|_| !self.house.has(s, style)) else { return false };
        self.coins = left;
        self.house.take(s, style);
        true
    }
    /// What stands in the room is yours. True if that is news.
    pub fn stands(&mut self, d: &Decor) -> bool {
        let was = self.house;
        Slot::ALL.into_iter().filter_map(|s| Some((s, d.style(s)?))).for_each(|(s, i)| self.house.take(s, i));
        self.house != was
    }
    fn put(&mut self, n: u32) {
        self.coins = (self.coins + n).min(MOST);
    }

    /// Lines for the file.
    pub fn write(&self) -> String {
        let piles: String = self.piles.iter().map(|p| format!("pile = {:.4} {}\n", p.at, p.n)).collect();
        let things = THINGS.iter().zip(self.things).filter(|t| t.1).map(|t| t.0.id).collect::<Vec<_>>().join(" ");
        let dishes = Food::ALL.iter().filter(|f| self.dishes[**f as usize]).map(|f| f.id()).collect::<Vec<_>>().join(" ");
        let birthdays = self.birthdays.map_or(String::new(), |n| format!("birthdays = {n}\n"));
        format!("coins = {}\nthings = {things}\ndishes = {dishes}\nhouse = {}\nfound = {}\nwhole = {}\nparty = {}\nfinds = {:.0}\nbakes = {:.0}\ntogether = {:.0}\n{birthdays}{piles}", self.coins, self.house.write(), self.few, self.whole, self.party, self.finds, self.bakes, self.together)
    }
    /// What cannot be read stays as it is for somebody new.
    pub fn parse(text: &str) -> Purse {
        let mut p = Purse::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            let n = v.parse::<u32>().ok();
            let secs = v.parse::<f32>().ok().filter(|s| s.is_finite());
            match (k, n, secs) {
                ("coins", Some(n), _) => p.coins = n.min(MOST),
                ("found", Some(n), _) => p.few = n.min(PILES as u32),
                ("whole", Some(n), _) => p.whole = n.min(9),
                ("party", Some(n), _) => p.party = n.min(9),
                // Not `years`: those were of its age, before birthdays went by the calendar.
                ("birthdays", Some(n), _) => p.birthdays = Some(n),
                ("finds", _, Some(s)) => p.finds = s.clamp(0.0, FINDS),
                ("bakes", _, Some(s)) => p.bakes = s.clamp(0.0, BAKES),
                ("together", _, Some(s)) => p.together = s.clamp(0.0, TOGETHER),
                ("things", ..) => v.split_whitespace().filter_map(dress::known).for_each(|i| p.things[i] = true),
                ("dishes", ..) => Food::ALL.iter().filter(|f| v.split_whitespace().any(|id| id == f.id())).for_each(|f| p.dishes[*f as usize] = true),
                ("house", ..) => p.house.read(v),
                ("pile", ..) if p.piles.len() < PILES => {
                    let of = v.split_once(' ').and_then(|(at, n)| Some((at.parse::<f32>().ok().filter(|a| a.is_finite())?, n.trim().parse::<u32>().ok()?)));
                    p.piles.extend(of.filter(|o| o.1 > 0).map(|(at, n)| Pile { at: at.clamp(0.02, 0.98), n: n.min(PARTY) }));
                }
                _ => {}
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(p: &mut Purse, secs: f32, zeal: f32, deep: bool) {
        (0..secs as u32).for_each(|_| p.live(1.0, zeal, deep));
    }
    #[test]
    fn a_few_every_half_hour_and_faster_if_it_likes_you() {
        for (level, much) in [(Level::Wary, 4.5), (Level::Used, 4.5), (Level::Trusts, 6.0), (Level::Clings, 7.5), (Level::Family, 7.5)] {
            let mut p = Purse::default();
            let mut few = 0;
            for _ in 0..7 * 3600 {
                p.live(1.0, zeal(level), false);
                if let Some(n) = p.due() {
                    p.lay(0.5, n, &[]);
                    assert_eq!(p.pick(0).map(|p| p.n), Some(n));
                    // What there is for the time together comes on top, and is the same for all.
                    few += if n == FEW { n } else { 0 };
                }
            }
            let an_hour = few as f32 / 7.0;
            assert!((an_hour / much - 1.0).abs() < 0.15, "{level:?} {an_hour}");
        }
    }
    #[test]
    fn nothing_comes_from_a_cat_that_has_other_worries() {
        let mut p = Purse::default();
        some(&mut p, 0.9 * TOGETHER, 0.0, false);
        assert_eq!((p.due(), p.finds), (None, 0.0));
        // Fast asleep not even the time together counts.
        let was = p.together;
        some(&mut p, 5.0 * HOUR, 1.0, true);
        assert_eq!((p.due(), p.finds, p.together), (None, 0.0, was));
    }
    #[test]
    fn no_more_than_three_piles_wait_for_you() {
        let mut p = Purse::default();
        for _ in 0..(7 * 3600) {
            p.live(1.0, 1.0, false);
            if let Some(n) = p.due() {
                p.lay(0.5, n, &[]);
            }
        }
        assert_eq!((p.piles.len(), p.few, p.coins), (PILES, 0, GIFT));
        // Nor does it hoard them behind your back.
        let mut p = Purse::default();
        some(&mut p, 7.0 * HOUR, 1.0, false);
        assert_eq!(p.few, PILES as u32);
        // They lie apart, and not where something else stands.
        for at in [0.5, 0.0, 1.0] {
            let mut p = Purse { few: 3, ..Purse::default() };
            (0..3).for_each(|_| p.lay(at, FEW, &[(0.45, 0.53)]));
            let x: Vec<f32> = p.piles.iter().map(|p| p.at).collect();
            assert!(x.iter().all(|x| (0.02..=0.98).contains(x) && !(0.45..=0.53).contains(x)), "{x:?}");
            assert!((0..3).all(|i| (0..i).all(|j| (x[i] - x[j]).abs() >= APART)), "{x:?}");
        }
    }
    #[test]
    fn a_whole_pile_for_a_long_time_together() {
        let mut p = Purse::default();
        some(&mut p, TOGETHER + 5.0, 0.0, false);
        assert_eq!(p.due(), Some(PILE));
        p.cheer(1);
        for i in 1..3 {
            p.lay(0.3 * i as f32, PILE, &[]);
        }
        assert_eq!((p.due(), p.piles.len()), (None, 2));
        // One that it has not found cannot be put down.
        p.lay(0.9, PILE, &[]);
        assert_eq!(p.piles.len(), 2);
        while p.pick(0).is_some() {}
        assert_eq!(p.coins, GIFT + 2 * PILE);
    }
    #[test]
    fn a_big_one_for_its_birthday() {
        let mut p = Purse { few: 1, whole: 1, ..Purse::default() };
        assert!(!p.turns(1) && p.turns(2) && !p.turns(2));
        // Before everything else, and once.
        for n in [PARTY, PILE, FEW] {
            assert_eq!(p.due(), Some(n));
            p.lay(0.5, n, &[]);
            p = Purse::parse(&p.write());
        }
        assert_eq!(p.due(), None);
        assert_eq!(p.pick(0).map(|p| p.n), Some(PARTY));
        assert_eq!((p.coins, p.due()), (GIFT + PARTY, None));
        // With no room for it, it waits, also when the program is turned off.
        p = Purse { few: 3, ..Purse::default() };
        (0..3).for_each(|_| p.lay(0.5, FEW, &[]));
        assert!(!p.turns(0) && p.turns(1));
        p = Purse::parse(&p.write());
        assert_eq!(p.due(), None);
        p.pick(0);
        assert_eq!(p.due(), Some(PARTY));
    }
    /// Neither when the clock goes back, nor from before anybody counted.
    #[test]
    fn no_birthday_twice() {
        let mut p = Purse::default();
        assert!(!p.turns(0) && p.turns(1) && p.turns(2));
        p = Purse::parse(&p.write());
        assert!((0..=2).all(|y| !p.turns(y)) && p.turns(3));
        assert!(!p.turns(0) && !p.turns(3) && !Purse::parse("coins = 5").turns(1));
        // Years of its age, from when those were birthdays, take none away.
        let mut p = Purse::parse("years = 2");
        assert!(!p.turns(0) && p.turns(1));
    }
    #[test]
    fn the_one_at_the_stove_needs_its_time() {
        let mut p = Purse::default();
        assert!(p.baked());
        p.won();
        p.won();
        assert_eq!((p.coins, p.baked()), (GIFT + TREAT, false));
        some(&mut p, BAKES - 5.0, 1.0, false);
        assert!(!p.baked());
        some(&mut p, 6.0, 0.0, true);
        assert!(p.baked());
    }
    #[test]
    fn the_house_is_bought_once_too() {
        let mut p = Purse::default();
        // What everybody has cannot be bought, and of the others as many as there are coins for.
        assert!(!p.furnish(Slot::Rug, 0));
        assert!(p.furnish(Slot::Wall, 6) && p.coins == GIFT - 10);
        p.coins = 9;
        assert!(!p.furnish(Slot::Rug, 3) && !p.furnish(Slot::Wall, 6));
        p.coins = 1000;
        assert!(!p.furnish(Slot::Wall, 6) && p.furnish(Slot::Rug, 3));
        assert_eq!(p.coins, 1000 - Slot::Rug.styles()[3].price);
        let back = Purse::parse(&p.write());
        assert_eq!(back, p);
        // Whatever stands there, however it came there.
        let mut d = Decor::default();
        assert!(!p.stands(&d));
        d.put(Slot::Tree, Some(5));
        assert!(p.stands(&d) && !p.stands(&d) && p.house().has(Slot::Tree, 5));
    }
    #[test]
    fn everything_is_bought_once() {
        // The bell is a present.
        let mut p = Purse::default();
        assert_eq!(p.things().iter().filter(|t| **t).count(), 1);
        assert!(p.things()[dress::known("bell").unwrap()] && !p.buy(3));
        // Too dear, by one coin, and then not.
        let all: u32 = THINGS.iter().map(|t| t.price).sum();
        for i in (0..MANY).filter(|i| THINGS[*i].price > 0) {
            p = Purse { coins: THINGS[i].price - 1, ..Purse::default() };
            let was = p.clone();
            assert!(!p.buy(i) && p == was, "{i}");
            p.coins += 1;
            assert!(p.buy(i) && p.coins == 0 && p.things()[i], "{i}");
            // Not a second time, however much you have.
            p.coins = 5000;
            let was = p.clone();
            assert!(!p.buy(i) && p == was, "{i}");
            assert_eq!(Purse::parse(&p.write()), p);
        }
        let mut p = Purse { coins: all, ..Purse::default() };
        assert!((0..MANY).filter(|i| p.buy(*i)).count() == MANY - 1 && p.coins == 0 && p.things() == [true; MANY]);
        // With the first ones you can have something right away.
        assert!(THINGS.iter().any(|t| t.price > 0 && t.price <= GIFT));
    }
    /// Kibble is there from the beginning, and each of the others costs from three to six coins, once.
    #[test]
    fn every_dish_but_the_first_is_bought_once() {
        assert_eq!(Purse::default().dishes(), [true, false, false, false, false, false]);
        // Whoever has a purse from before there was anything to learn begins with kibble, too.
        assert_eq!(Purse::parse("coins = 5").dishes(), Purse::default().dishes());
        for f in Food::ALL.into_iter().skip(1) {
            let price = DISHES[f as usize];
            assert!((3..=6).contains(&price));
            let mut p = Purse { coins: price - 1, ..Purse::default() };
            assert!(!p.learn(f) && p.coins == price - 1 && !p.dishes()[f as usize]);
            p.coins = price + 9;
            assert!(p.learn(f) && !p.learn(f) && p.coins == 9 && p.dishes()[f as usize]);
            assert_eq!(Purse::parse(&p.write()), p);
        }
        assert!(!Purse::default().learn(Food::Kibble));
        // The better it is, the more it costs, and with the first coins one can have all of them.
        assert!(DISHES.windows(2).all(|d| d[0] <= d[1]) && DISHES.iter().sum::<u32>() <= GIFT);
    }
    #[test]
    fn what_it_wears_already_stays_yours() {
        let mut on = dress::BARE;
        on.wear(2, Some(8));
        let mut p = Purse::default();
        assert!(p.keeps(&on) && !p.keeps(&on));
        assert!(p.things()[8] && p.things()[3] && p.things().iter().filter(|t| **t).count() == 2 && p.coins == GIFT);
    }
    #[test]
    fn what_is_written_is_read() {
        let mut house = Yours::default();
        house.read("tree-castle corner-tent rug-nothing");
        assert!(house.has(Slot::Tree, 5) && house.has(Slot::Corner, 4));
        let p = Purse { coins: 123, piles: vec![Pile { at: 0.25, n: 3 }, Pile { at: 0.75, n: 20 }], few: 1, whole: 2, party: 1, birthdays: Some(2), finds: 812.0, bakes: 77.0, together: 3000.0, things: std::array::from_fn(|i| i % 3 == 0), house, dishes: [true, false, true, false, false, true] };
        assert_eq!(Purse::parse(&p.write()), p);
        assert_eq!(Purse::parse(&Purse::default().write()), Purse::default());
    }
    #[test]
    fn nonsense_is_passed_over() {
        assert_eq!(Purse::parse(""), Purse::default());
        assert_eq!(Purse::parse("coins = -5\nthings = crown bell,\nfinds = NaN\npile = here 3\npile = 0.5\npile = 0.5 0\n???"), Purse::default());
        let p = Purse::parse("coins = 7\nwhole = x\npile = 9 9999\npile = 0.1 3\npile = 0.2 3\npile = 0.3 3");
        assert_eq!((p.coins, p.whole, p.piles.len(), p.piles[0]), (7, 0, 3, Pile { at: 0.98, n: PARTY }));
        assert_eq!(Purse::parse("coins = 4000000000").coins, MOST);
    }
}
