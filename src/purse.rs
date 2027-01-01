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
    /// What has come together while it was fast asleep. It brings all of that at once.
    slept: u32,
    /// And what it has for its birthday.
    party: u32,
    /// How many of them there have been. Nothing: nobody has counted yet.
    birthdays: Option<u32>,
    /// Seconds towards the next few, the next one at the stove, and the next whole pile.
    finds: f32,
    bakes: f32,
    together: f32,
    /// For so many seconds it could find some. Nothing: nobody has counted yet.
    played: Option<f64>,
    /// How many came as presents, whatever the time: for a level, for a birthday. And how many you have spent.
    gifts: u32,
    spent: u32,
    /// Which of `THINGS` are yours.
    things: [bool; MANY],
    /// And what for the room.
    house: Yours,
    /// What of `Food::ALL` you can cook.
    dishes: [bool; 6],
}
impl Default for Purse {
    fn default() -> Purse {
        Purse { coins: GIFT, piles: vec![], few: 0, whole: 0, slept: 0, party: 0, birthdays: None, finds: 0.0, bakes: BAKES, together: 0.0, played: None, gifts: 0, spent: 0, things: std::array::from_fn(|i| THINGS[i].price == 0), house: Yours::default(), dishes: DISHES.map(|price| price == 0) }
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
    /// As many as can have come by now: what there is to begin with, the presents, and `HOURLY` for every hour, with the one that has just begun.
    fn most(&self) -> Option<u64> {
        let hours = (self.played? / HOUR as f64).ceil().max(1.0) as u64;
        Some(GIFT as u64 + self.gifts as u64 + hours.saturating_mul(HOURLY as u64))
    }
    /// Whatever is more than that, with what has been spent, somebody has written there. It goes away again. What was bought stays,
    /// and as long as that was too much nothing new is kept either. True if there was any.
    fn honest(&mut self) -> bool {
        let Some(most) = self.most() else { return false };
        let left = most.saturating_sub(self.spent as u64).min(MOST as u64) as u32;
        let less = self.coins > left;
        self.coins = self.coins.min(left);
        less
    }
    /// From now on the hours count. A purse from before that has been here as long as the cat, which may have become as fond of you as can be;
    /// what was spent meanwhile nobody knows, and it is not held against you. True if there were too many in it.
    pub fn counts(&mut self, with_you: f64) -> bool {
        if self.played.is_none() {
            self.played = Some(with_you);
            self.gifts = Level::Family as u32 * PILE + self.birthdays.unwrap_or(0).min(9) * PARTY;
        }
        self.honest()
    }
    /// Time goes by. `zeal` is 0 for a cat that has other worries, and `deep` is one that is fast asleep: it goes nowhere,
    /// and what there would have been meanwhile waits for the next time it goes, together with what it had not brought yet.
    pub fn live(&mut self, dt: f32, zeal: f32, deep: bool) {
        self.bakes = (self.bakes + dt).min(BAKES);
        self.played = self.played.map(|s| s + dt as f64);
        self.honest();
        self.together += dt;
        if self.together >= TOGETHER {
            self.together -= TOGETHER;
            self.whole += 1;
        }
        if self.piles.len() + (self.few as usize) < PILES {
            self.finds += dt * zeal;
            if self.finds >= FINDS {
                self.finds -= FINDS;
                self.few += 1;
            }
        }
        if deep {
            self.slept = (self.slept + self.whole * PILE + self.few * FEW).min(MOST);
            (self.whole, self.few) = (0, 0);
        }
    }
    /// It is fonder of you than ever, by so many levels.
    pub fn cheer(&mut self, levels: u32) {
        self.whole += levels;
        self.gifts = (self.gifts + levels * PILE).min(MOST);
    }
    /// It has had so many birthdays. One more than the last time is a party, also if the day itself has gone by; true if this was one.
    pub fn turns(&mut self, birthdays: u32) -> bool {
        let last = self.birthdays.get_or_insert(birthdays);
        let more = birthdays > *last;
        *last = birthdays.max(*last);
        self.party += more as u32;
        self.gifts = (self.gifts + more as u32 * PARTY).min(MOST);
        more
    }
    /// What it would bring next, if there is room for it.
    pub fn due(&self) -> Option<u32> {
        match () {
            _ if self.piles.len() >= PILES => None,
            _ if self.party > 0 => Some(PARTY),
            _ if self.slept > 0 => Some(self.slept),
            _ if self.whole > 0 => Some(PILE),
            _ => (self.few > 0).then_some(FEW),
        }
    }
    /// It has put so many down there, or right beside that if something is in the way. `taken`: from where to where, like the place itself.
    pub fn lay(&mut self, at: f32, n: u32, taken: &[(f32, f32)]) {
        // Only what it has found.
        let (from, much) = match n {
            0 => return,
            _ if n == self.slept => (&mut self.slept, n),
            PARTY => (&mut self.party, 1),
            PILE => (&mut self.whole, 1),
            FEW => (&mut self.few, 1),
            _ => return,
        };
        let Some(left) = from.checked_sub(much) else { return };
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
    /// There is one right now. Before its time it is a present.
    pub fn bake(&mut self) {
        if !self.baked() {
            self.gifts = (self.gifts + TREAT).min(MOST);
        }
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
        let paid = !self.things[i] && self.pay(THINGS[i].price);
        self.things[i] |= paid;
        paid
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
        let paid = !self.dishes[i] && self.pay(DISHES[i]);
        self.dishes[i] |= paid;
        paid
    }
    pub fn house(&self) -> Yours {
        self.house
    }
    /// The same with something for the room.
    pub fn furnish(&mut self, s: Slot, style: usize) -> bool {
        let paid = !self.house.has(s, style) && self.pay(s.styles()[style].price);
        if paid {
            self.house.take(s, style);
        }
        paid
    }
    /// What stands in the room is yours. True if that is news.
    pub fn stands(&mut self, d: &Decor) -> bool {
        let was = self.house;
        Slot::ALL.into_iter().filter_map(|s| Some((s, d.style(s)?))).for_each(|(s, i)| self.house.take(s, i));
        self.house != was
    }
    /// Only with what is honestly there. False if that is not enough, and then nothing is gone.
    fn pay(&mut self, price: u32) -> bool {
        self.honest();
        let Some(left) = self.coins.checked_sub(price) else { return false };
        (self.coins, self.spent) = (left, self.spent.saturating_add(price));
        true
    }
    fn put(&mut self, n: u32) {
        self.honest();
        self.coins = self.coins.saturating_add(n).min(MOST);
    }

    /// Lines for the file.
    pub fn write(&self) -> String {
        let piles: String = self.piles.iter().map(|p| format!("pile = {:.4} {}\n", p.at, p.n)).collect();
        let things = THINGS.iter().zip(self.things).filter(|t| t.1).map(|t| t.0.id).collect::<Vec<_>>().join(" ");
        let dishes = Food::ALL.iter().filter(|f| self.dishes[**f as usize]).map(|f| f.id()).collect::<Vec<_>>().join(" ");
        let birthdays = self.birthdays.map_or(String::new(), |n| format!("birthdays = {n}\n"));
        let played = self.played.map_or(String::new(), |s| format!("played = {s:.0}\n"));
        format!("coins = {}\nthings = {things}\ndishes = {dishes}\nhouse = {}\nfound = {}\nwhole = {}\nslept = {}\nparty = {}\nfinds = {:.0}\nbakes = {:.0}\ntogether = {:.0}\ngifts = {}\nspent = {}\n{played}{birthdays}{piles}", self.coins, self.house.write(), self.few, self.whole, self.slept, self.party, self.finds, self.bakes, self.together, self.gifts, self.spent)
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
                ("slept", Some(n), _) => p.slept = n.min(MOST),
                ("party", Some(n), _) => p.party = n.min(9),
                // Not `years`: those were of its age, before birthdays went by the calendar.
                ("birthdays", Some(n), _) => p.birthdays = Some(n),
                ("finds", _, Some(s)) => p.finds = s.clamp(0.0, FINDS),
                ("bakes", _, Some(s)) => p.bakes = s.clamp(0.0, BAKES),
                ("together", _, Some(s)) => p.together = s.clamp(0.0, TOGETHER),
                ("played", ..) => p.played = v.parse::<f64>().ok().filter(|s| s.is_finite()).map(|s| s.max(0.0)),
                ("gifts", Some(n), _) => p.gifts = n.min(MOST),
                ("spent", Some(n), _) => p.spent = n,
                ("things", ..) => v.split_whitespace().filter_map(dress::known).for_each(|i| p.things[i] = true),
                ("dishes", ..) => Food::ALL.iter().filter(|f| v.split_whitespace().any(|id| id == f.id())).for_each(|f| p.dishes[*f as usize] = true),
                ("house", ..) => p.house.read(v),
                ("pile", ..) if p.piles.len() < PILES => {
                    let of = v.split_once(' ').and_then(|(at, n)| Some((at.parse::<f32>().ok().filter(|a| a.is_finite())?, n.trim().parse::<u32>().ok()?)));
                    p.piles.extend(of.filter(|o| o.1 > 0).map(|(at, n)| Pile { at: at.clamp(0.02, 0.98), n: n.min(MOST) }));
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
        // Nor in its sleep, but the time together counts there as well.
        some(&mut p, 0.2 * TOGETHER, 0.0, true);
        assert_eq!((p.due(), p.finds), (Some(PILE), 0.0));
    }
    /// It is not sent for them one by one afterwards: all of it is one pile, and as much as it would have been without the sleep.
    #[test]
    fn what_comes_while_it_is_fast_asleep_waits_for_the_next_time() {
        // Something it had not brought yet goes with it.
        let mut p = Purse { few: 2, whole: 1, ..Purse::default() };
        some(&mut p, 8.0 * HOUR + 60.0, 1.0, true);
        let all = 2 * FEW + PILE + 8 * PILE + 16 * FEW;
        assert_eq!((p.due(), p.few, p.whole, p.coins), (Some(all), 0, 0, GIFT));
        // Awake it goes on finding some, and that comes after it. Turned off in between nothing is lost.
        some(&mut p, FINDS, 1.0, false);
        p = Purse::parse(&p.write());
        assert_eq!(p.due(), Some(all));
        p.lay(0.5, all, &[]);
        p = Purse::parse(&p.write());
        assert_eq!((p.piles.len(), p.piles[0].n, p.due()), (1, all, Some(FEW)));
        // Once, and never more than there is.
        p.lay(0.7, all, &[]);
        p.lay(0.7, 0, &[]);
        assert_eq!(p.piles.len(), 1);
        p.pick(0);
        assert_eq!(p.coins, GIFT + all);
        // As many as one of the other piles, it is still all there.
        let mut p = Purse { slept: PARTY, party: 1, whole: 1, ..Purse::default() };
        while let Some(n) = p.due() {
            p.lay(0.5, n, &[]);
            p.pick(0);
        }
        assert_eq!(p.coins, GIFT + 2 * PARTY + PILE);
        // Three piles on the bar: it looks for no more, as ever.
        let mut p = Purse { few: 3, ..Purse::default() };
        (0..3).for_each(|_| p.lay(0.5, FEW, &[]));
        some(&mut p, 0.9 * TOGETHER, 1.0, true);
        assert_eq!((p.slept, p.finds), (0, 0.0));
    }
    /// Four hours are 160, and what is more than that goes: also what you had to begin with and the presents are yours, and no more.
    #[test]
    fn more_than_the_hours_can_bring_goes_away() {
        let most = |p: &Purse| GIFT + 4 * HOURLY + p.gifts;
        let new = || Purse { played: Some(4.0 * HOUR as f64), ..Purse::default() };
        for (coins, left) in [(0, 0), (160, 160), (GIFT + 160, GIFT + 160), (GIFT + 161, GIFT + 160), (MOST, GIFT + 160), (u32::MAX, GIFT + 160)] {
            let mut p = Purse { coins, ..new() };
            assert_eq!((p.counts(0.0), p.coins), (coins > left, left));
            assert!(!p.counts(0.0));
        }
        // At once, and before one can buy anything with it.
        let mut p = Purse { coins: MOST, ..new() };
        let dear = (0..MANY).filter(|i| THINGS[*i].price > 0);
        let n = dear.filter(|i| p.buy(*i)).count();
        assert!(n > 0 && n < MANY - 1 && p.spent + p.coins == most(&p), "{n} {} {}", p.spent, p.coins);
        // Written there again, what has been spent counts too.
        p.coins = MOST;
        p.pick(0);
        p.live(0.0, 0.0, false);
        assert_eq!(p.spent + p.coins, most(&p));
        // And in the file.
        let mut p = Purse::parse(&new().write().replace("coins = 30", "coins = 5000"));
        assert!(p.counts(0.0) && p.coins == GIFT + 160);
        // Presents come on top.
        let mut p = Purse { coins: GIFT + 160, birthdays: Some(0), ..new() };
        p.cheer(2);
        assert!(p.turns(1));
        while let Some(n) = p.due() {
            p.lay(0.5, n, &[]);
            p.pick(0);
        }
        assert!(!p.counts(0.0) && p.coins == GIFT + 160 + 2 * PILE + PARTY);
    }
    /// Nobody can do better than this, and nobody loses one of them: as fond as can be, as agile as can be, all picked up, and always at the stove.
    #[test]
    fn nobody_loses_what_the_cat_has_brought() {
        for (deep, buys) in [(false, false), (false, true), (true, false)] {
            let mut p = Purse { birthdays: Some(0), ..Purse::default() };
            p.counts(0.0);
            (p.gifts, p.coins) = (0, GIFT);
            let mut all = GIFT;
            for s in 0..100 * 3600 {
                let asleep = deep && s / 3600 % 10 < 8;
                p.live(1.0, zeal(Level::Family) * FASTER, asleep);
                if s % 90_000 == 50 {
                    p.cheer(1);
                    p.turns(s / 90_000 + 1);
                }
                if p.baked() {
                    p.won();
                    all += TREAT;
                }
                while let Some(n) = p.due().filter(|_| !asleep) {
                    p.lay(0.5, n, &[]);
                    all += p.pick(0).unwrap().n;
                }
                if buys {
                    _ = (0..MANY).any(|i| p.buy(i));
                }
                if s % 5000 == 0 {
                    p = Purse::parse(&p.write());
                }
                assert_eq!(p.coins + p.spent, all, "{s}");
            }
            let an_hour = (all - GIFT - p.gifts) as f32 / 100.0;
            assert!((36.0..HOURLY as f32).contains(&an_hour), "{an_hour}");
        }
    }
    /// It knows nothing of the hours, so they are those of the cat, and it may have got every present there is.
    #[test]
    fn a_purse_from_before_keeps_what_it_can_have_found() {
        let of = |coins: u32, hours: f64| {
            let mut p = Purse::parse(&format!("coins = {coins}\nbirthdays = 1"));
            p.counts(hours * HOUR as f64);
            p.coins
        };
        assert_eq!((of(399, 19.3), of(37 * 50, 50.0)), (399, 37 * 50));
        assert_eq!(of(MOST, 10.0), GIFT + 5 * PILE + PARTY + 10 * HOURLY);
        // Only once: afterwards it counts by itself, whatever the cat says.
        let mut p = Purse::parse("coins = 5");
        p.counts(0.0);
        p = Purse::parse(&p.write());
        p.coins = 900;
        assert!(p.counts(1e9) && p.coins == GIFT + 5 * PILE + HOURLY);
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
        let p = Purse { coins: 123, piles: vec![Pile { at: 0.25, n: 3 }, Pile { at: 0.75, n: 20 }], few: 1, whole: 2, slept: 47, party: 1, birthdays: Some(2), finds: 812.0, bakes: 77.0, together: 3000.0, played: Some(7210.0), gifts: 240, spent: 66, things: std::array::from_fn(|i| i % 3 == 0), house, dishes: [true, false, true, false, false, true] };
        assert_eq!(Purse::parse(&p.write()), p);
        assert_eq!(Purse::parse(&Purse::default().write()), Purse::default());
    }
    #[test]
    fn nonsense_is_passed_over() {
        assert_eq!(Purse::parse(""), Purse::default());
        assert_eq!(Purse::parse("coins = -5\nthings = crown bell,\nfinds = NaN\npile = here 3\npile = 0.5\npile = 0.5 0\n???"), Purse::default());
        let p = Purse::parse("coins = 7\nwhole = x\npile = 9 9999999\npile = 0.1 3\npile = 0.2 3\npile = 0.3 3");
        assert_eq!((p.coins, p.whole, p.piles.len(), p.piles[0]), (7, 0, 3, Pile { at: 0.98, n: MOST }));
        assert_eq!(Purse::parse("coins = 4000000000").coins, MOST);
    }
}
