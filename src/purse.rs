//! The coins: what the cat finds for you, what lies on the bar until you pick it up, what you have, and what you have bought. You cannot work for them.
//! The cat looks for them while it is well and you are there, and it brings more the fonder it is of you.
use crate::bond::Level;
use crate::clock::*;
use crate::decor::{file, Decor, Slot, Yours};
use crate::dress::{self, Outfit, MANY, THINGS};
use crate::pantry::Food;
use crate::twin::Twin;
use crate::update;

/// What they are called, in both languages.
pub const NAME: &str = "catcoin";
/// Nobody needs more than that.
const MOST: u32 = 999_999;
/// Before there was a list of what was bought, an hour with something in full screen counted as three quarters of one. Nobody knows how many of those
/// there were, so all of them may have been.
const MISSED: f64 = 4.0 / 3.0;
/// The day before there was a cat at all: nobody has played for longer than since then. In seconds, like all times of the calendar.
pub const BORN: u64 = 1_798_156_800;
const YEAR: u64 = 365 * 86_400;
/// So many at most may have come from codes before there was a sum below the file. Nobody can tell whether those codes were real.
const CODES: u32 = 1000;
/// Goes into the sum below the file.
const SALT: &str = "what the cat has found";
/// Two piles are never closer than that, as a part of the width of the screen.
const APART: f32 = 0.035;

/// On the bar: where, as a part of the width of the screen, and how many.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pile {
    pub at: f32,
    pub n: u32,
}
/// What was taken away because nobody can have found it, until you have read that: see `honest`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Notice {
    pub coins: u32,
    pub fine: u32,
    /// What you have after that.
    pub left: u32,
    /// Things went with them.
    pub things: bool,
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
    /// How many came as presents, whatever the time: for a birthday, from a code, and until 0.2.7 for every level of its affection.
    gifts: u32,
    /// What you have bought and for how many, the latest last.
    bought: Vec<(Item, u32)>,
    /// See `honest`.
    caught: bool,
    /// The codes whose coins are in here, by their numbers. It is in the same file, so that none can come twice and none gets lost.
    codes: Vec<u64>,
    notice: Option<Notice>,
    /// What was taken away from you. Bought again it is yours like everything else.
    seized: Vec<Item>,
    /// Which of `THINGS` are yours.
    things: [bool; MANY],
    /// And what for the room.
    house: Yours,
    /// What of `Food::ALL` you can cook.
    dishes: [bool; 6],
    /// The same numbers once more, so that it is noticed if another program writes over them. Nothing: nobody looks, as in most trials.
    twin: Option<Twin>,
}
impl Default for Purse {
    fn default() -> Purse {
        Purse { coins: GIFT, piles: vec![], few: 0, whole: 0, slept: 0, party: 0, birthdays: None, finds: 0.0, bakes: BAKES, together: 0.0, played: None, gifts: 0, bought: vec![], caught: false, codes: vec![], notice: None, seized: vec![], things: std::array::from_fn(|i| THINGS[i].price == 0), house: Yours::default(), dishes: DISHES.map(|price| price == 0), twin: None }
    }
}
/// Everything that can be bought.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Dish(usize),
    Thing(usize),
    House(Slot, usize),
}
impl Item {
    fn all() -> impl Iterator<Item = Item> {
        let house = Slot::ALL.into_iter().flat_map(|s| (0..s.styles().len()).map(move |i| Item::House(s, i)));
        (0..DISHES.len()).map(Item::Dish).chain((0..MANY).map(Item::Thing)).chain(house).filter(|i| i.price() > 0)
    }
    fn price(self) -> u32 {
        match self {
            Item::Dish(i) => DISHES[i],
            Item::Thing(i) => THINGS[i].price,
            Item::House(s, i) => s.styles()[i].price,
        }
    }
    /// Like `dish-tuna`, `bow` and `wall-stars`.
    fn id(self) -> String {
        match self {
            Item::Dish(i) => format!("dish-{}", Food::ALL[i].id()),
            Item::Thing(i) => THINGS[i].id.into(),
            Item::House(s, i) => file(s, i, false),
        }
    }
}
/// What is left of so many after the fine.
fn fined(n: u32) -> u32 {
    n.min(MOST) * (100 - FINE) / 100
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
    /// What it has found and you have not picked up.
    fn found(&self) -> u64 {
        let piles: u64 = self.piles.iter().map(|p| p.n as u64).sum();
        piles + self.slept as u64 + self.few as u64 * FEW as u64 + self.whole as u64 * PILE as u64 + self.party as u64 * PARTY as u64
    }
    /// What all of yours has cost.
    fn worth(&self) -> u64 {
        self.bought.iter().map(|b| b.1 as u64).sum()
    }
    fn has(&self, i: Item) -> bool {
        match i {
            Item::Dish(i) => self.dishes[i],
            Item::Thing(i) => self.things[i],
            Item::House(s, i) => self.house.has(s, i),
        }
    }
    fn gets(&mut self, i: Item, yours: bool) {
        match i {
            Item::Dish(i) => self.dishes[i] = yours,
            Item::Thing(i) => self.things[i] = yours,
            Item::House(s, i) if yours => self.house.take(s, i),
            Item::House(s, i) => self.house.lose(s, i),
        }
    }
    /// What is yours and was never bought here goes to the end of the list, as the last of all.
    fn lists(&mut self) {
        if Item::all().filter(|i| self.has(*i)).count() != self.bought.len() {
            let mut all = std::mem::take(&mut self.bought);
            all.retain(|b| self.has(b.0));
            for i in Item::all().filter(|i| self.has(*i)) {
                if all.iter().all(|b| b.0 != i) {
                    all.push((i, i.price()));
                }
            }
            self.bought = all;
        }
    }
    /// If there is more than can have come by now, with what it has cost and what lies about, somebody has written it there. Then the latest things
    /// are locked again until the others can have been paid for, of the coins there is no more than goes with those, and `FINE` in a hundred of them are gone too.
    /// The hour that has just begun does not count for that, or the next honest coins would already be too many. True if it was so.
    fn honest(&mut self) -> bool {
        let Some(most) = self.most() else { return false };
        self.lists();
        if self.coins as u64 + self.found() + self.worth() <= most {
            return false;
        }
        let most = most - HOURLY as u64;
        let (had, things) = (self.coins as u64 + self.found(), self.seized.len());
        while self.worth() > most {
            let Some((i, _)) = self.bought.pop() else { break };
            self.gets(i, false);
            self.seized.push(i);
        }
        let room = most.saturating_sub(self.worth());
        if self.found() > room {
            self.piles.clear();
            (self.few, self.whole, self.slept, self.party) = (0, 0, 0, 0);
        }
        let left = (room - self.found()).min(self.coins.min(MOST) as u64) as u32;
        self.coins = fined(left);
        self.caught = true;
        let was = self.notice.unwrap_or_default();
        let took = (had - self.found() - left as u64).min(u32::MAX as u64) as u32;
        self.notice = Some(Notice { coins: was.coins.saturating_add(took), fine: was.fine.saturating_add(left - self.coins), left: self.coins, things: was.things || self.seized.len() > things });
        true
    }
    /// Another number for everything else that can be yours, and for what it has cost.
    fn owns(&self) -> u64 {
        Item::all().fold(self.worth(), |n, i| n.wrapping_mul(31).wrapping_add(self.has(i) as u64 + 1))
    }
    fn numbers(&self) -> [u64; 5] {
        [self.coins as u64, self.played.unwrap_or(0.0).to_bits(), self.gifts as u64, self.found(), self.owns()]
    }
    fn hours(&self) -> u32 {
        (self.played.unwrap_or(0.0) / HOUR as f64).ceil() as u32
    }
    /// Until now every hour could bring more, and nobody loses what came then.
    fn honours(&mut self) {
        self.gifts = self.gifts.saturating_add(self.hours().saturating_mul(ONCE - HOURLY)).min(MOST);
    }
    /// From now on nobody else may change the numbers.
    pub fn watch(&mut self) {
        self.lists();
        self.twin = Some(Twin::new(self.numbers()));
    }
    /// Somebody has written other numbers over these since the last time: then they are what they were, and it costs as much as too many coins do.
    /// It does not cost more as long as you have not read that.
    fn guard(&mut self) {
        let Some(was) = self.twin.as_ref().map(Twin::read).filter(|w| *w != self.numbers()) else { return };
        let had = self.coins as u64 + self.found();
        (self.coins, self.played, self.gifts) = (was[0] as u32, Some(f64::from_bits(was[1])), was[2] as u32);
        if self.found() != was[3] {
            self.piles.clear();
            (self.few, self.whole, self.slept, self.party) = (0, 0, 0, 0);
        }
        let mut things = false;
        if self.owns() != was[4] {
            // What is in no list, nobody has paid for.
            for i in Item::all().filter(|i| self.has(*i) && self.bought.iter().all(|b| b.0 != *i)).collect::<Vec<_>>() {
                self.gets(i, false);
                self.seized.retain(|s| *s != i);
                self.seized.push(i);
                things = true;
            }
            self.bought.iter_mut().for_each(|b| b.1 = b.0.price());
        }
        let took = had.saturating_sub(self.coins as u64 + self.found()).min(u32::MAX as u64) as u32;
        let told = self.notice.unwrap_or_default();
        let fine = if self.notice.is_none() { self.coins - fined(self.coins) } else { 0 };
        self.coins -= fine;
        self.notice = Some(Notice { coins: told.coins.max(took), fine: told.fine + fine, left: self.coins, things: told.things || things });
        self.caught = true;
    }
    /// Everything that changes the numbers goes through here.
    fn safely<T>(&mut self, change: impl FnOnce(&mut Purse) -> T) -> T {
        self.guard();
        let done = change(self);
        if self.twin.is_some() {
            self.watch();
        }
        done
    }
    /// Is all of it still as it was, and no more than it can be?
    pub fn looks(&mut self) {
        self.safely(|p| p.honest());
    }
    /// What there is to tell about that.
    pub fn notice(&self) -> Option<Notice> {
        self.notice
    }
    /// You have read it.
    pub fn read(&mut self) {
        self.notice = None;
    }
    /// What was taken away and is not yours again: of `THINGS`, and for the room.
    pub fn seized(&self) -> ([bool; MANY], Yours) {
        let (mut things, mut house) = ([false; MANY], Yours::default());
        for i in &self.seized {
            match *i {
                Item::Thing(i) => things[i] = true,
                Item::House(s, i) => house.take(s, i),
                Item::Dish(_) => {}
            }
        }
        (things, house)
    }
    /// It was so since the last time somebody asked. Then `off` is due.
    pub fn caught(&mut self) -> bool {
        std::mem::take(&mut self.caught)
    }
    /// Off the cat and out of the room with what is not yours.
    pub fn off(&self, on: &mut Outfit, d: &mut Decor) {
        for i in (0..MANY).filter(|i| !self.things[*i]) {
            if on.has(i) {
                on.wear(dress::slot(i), None);
            }
        }
        for s in Slot::ALL {
            if d.style(s).is_some_and(|i| !self.house.has(s, i)) {
                d.put(s, Some(0));
            }
        }
    }
    /// From now on the hours count. A purse from before that has been here as long as the cat, which may have become as fond of you as can be.
    /// True if there was too much in it.
    pub fn counts(&mut self, with_you: f64) -> bool {
        self.safely(|p| {
            if p.played.is_none() {
                p.played = Some(with_you * MISSED);
                p.gifts = Level::Family as u32 * PILE + p.birthdays.unwrap_or(0).min(9) * PARTY;
                p.honours();
            }
            p.honest()
        })
    }
    /// Time goes by. `zeal` is 0 for a cat that has other worries, and `deep` is one that is fast asleep: it goes nowhere,
    /// and what there would have been meanwhile waits for the next time it goes, together with what it had not brought yet.
    pub fn live(&mut self, dt: f32, zeal: f32, deep: bool) {
        self.safely(|p| p.goes_on(dt, zeal, deep));
    }
    fn goes_on(&mut self, dt: f32, zeal: f32, deep: bool) {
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
    /// One whole pile, without the wait.
    #[cfg(test)]
    pub fn heap(&mut self) {
        self.safely(|p| p.whole += 1);
    }
    /// It has had so many birthdays. One more than the last time is a party, also if the day itself has gone by; true if this was one.
    pub fn turns(&mut self, birthdays: u32) -> bool {
        let most = self.played.map_or(u32::MAX, |s| (s / YEARLY as f64) as u32);
        let last = self.birthdays.get_or_insert(birthdays);
        let birthdays = birthdays.min(most);
        let more = birthdays > *last;
        *last = birthdays.max(*last);
        self.safely(|p| {
            p.party += more as u32;
            p.gifts = (p.gifts + more as u32 * PARTY).min(MOST);
        });
        more
    }
    /// The code with this number brings so many, as a present. False if it has done that before.
    pub fn redeem(&mut self, code: u64, n: u32) -> bool {
        let new = !self.codes.contains(&code);
        if new {
            self.codes.push(code);
            self.safely(|p| {
                p.put(n);
                p.gifts = (p.gifts + n).min(MOST);
            });
        }
        new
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
        self.safely(|p| p.lays(at, n, taken));
    }
    fn lays(&mut self, at: f32, n: u32, taken: &[(f32, f32)]) {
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
        self.safely(|me| {
            let p = (i < me.piles.len()).then(|| me.piles.remove(i))?;
            me.put(p.n);
            Some(p)
        })
    }
    /// There is one at the stove, for the next game.
    pub fn baked(&self) -> bool {
        self.bakes >= BAKES
    }
    /// There is one right now. Before its time it is a present.
    pub fn bake(&mut self) {
        if !self.baked() {
            self.safely(|p| p.gifts = (p.gifts + TREAT).min(MOST));
        }
        self.bakes = BAKES;
    }
    /// You have won it.
    pub fn won(&mut self) {
        if std::mem::take(&mut self.bakes) >= BAKES {
            self.safely(|p| p.put(TREAT));
        }
    }
    pub fn things(&self) -> [bool; MANY] {
        self.things
    }
    /// This thing is yours from now on, if you do not have it and can pay for it. Otherwise nothing changes.
    pub fn buy(&mut self, i: usize) -> bool {
        self.pay(Item::Thing(i))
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
        self.pay(Item::Dish(f as usize))
    }
    pub fn house(&self) -> Yours {
        self.house
    }
    /// The same with something for the room.
    pub fn furnish(&mut self, s: Slot, style: usize) -> bool {
        self.pay(Item::House(s, style))
    }
    /// What stands in the room is yours. True if that is news.
    pub fn stands(&mut self, d: &Decor) -> bool {
        let was = self.house;
        Slot::ALL.into_iter().filter_map(|s| Some((s, d.style(s)?))).for_each(|(s, i)| self.house.take(s, i));
        self.house != was
    }
    /// Only with what is honestly there. False if that is not enough, and then nothing is gone.
    fn pay(&mut self, i: Item) -> bool {
        self.safely(|p| p.pays(i))
    }
    fn pays(&mut self, i: Item) -> bool {
        self.honest();
        let Some(left) = self.coins.checked_sub(i.price()).filter(|_| !self.has(i)) else { return false };
        self.coins = left;
        self.gets(i, true);
        self.seized.retain(|s| *s != i);
        self.bought.push((i, i.price()));
        true
    }
    fn put(&mut self, n: u32) {
        self.honest();
        self.coins = self.coins.saturating_add(n).min(MOST);
    }

    /// The same with the time, and with a sum below it that no longer fits once somebody has written something else there, or has brought the file from
    /// another computer than this one, which is `here`.
    pub fn sealed(&self, now: u64, here: &str) -> String {
        let text = format!("{}at = {now}\n", self.write());
        format!("{text}seal = {}\n", sum(&text, here))
    }
    /// What is in the file. `kept` is the last one that was written here, for when somebody has changed it or an older Catio has written it, which knows
    /// no sum. Then it may have gone on since that time, but it was not there for longer than that, and where none was kept, not for longer than the cat,
    /// which has been `with_you` for so many seconds. True if it has to be written again, and true if nobody has ever closed one here: then what it wears and what
    /// stands in the room is yours as well, as it was in those days.
    pub fn open(text: &str, kept: &str, now: u64, with_you: f64, here: &str) -> (Purse, bool, bool) {
        let whole = fits(kept, here);
        if fits(text, here) {
            return (Purse::parse(text), false, false);
        }
        if text.trim().is_empty() {
            // Somebody new, or one who begins again.
            let new = whole || with_you == 0.0;
            return (Purse { played: new.then_some(0.0), ..Purse::default() }, whole, !whole);
        }
        let was = if whole { Purse::parse(kept) } else { Purse { gifts: Level::Family as u32 * PILE, ..Purse::default() } };
        let at = kept.lines().filter_map(|l| l.strip_prefix("at = ")).find_map(|s| s.parse().ok()).filter(|_| whole).unwrap_or(BORN);
        let since = now.saturating_sub(at) as f64;
        let longest = if whole { was.played.unwrap_or(0.0) + since } else { since.min(with_you * MISSED + HOUR as f64) };
        let mut p = Purse::parse(text);
        p.played = p.played.or(was.played).map(|s| s.min(longest));
        if whole {
            // Presents have come since then only if they can come again: nobody knows about them here.
            (p.gifts, p.codes, p.birthdays) = (p.gifts.min(was.gifts), was.codes, was.birthdays);
            // What was not there, somebody has written there, and not bought.
            p.bought.retain(|b| b.1 >= b.0.price() || was.bought.contains(b));
        } else {
            p.birthdays = p.birthdays.map(|n| n.min((since as u64 / YEAR) as u32));
            let codes = if p.codes.is_empty() { 0 } else { CODES };
            p.gifts = p.gifts.min(was.gifts + codes + p.birthdays.unwrap_or(0).min(9) * PARTY);
            p.bought.iter_mut().for_each(|b| b.1 = b.1.max(b.0.price()));
            if p.played.is_some() {
                p.honours();
            }
        }
        (p, true, !whole)
    }
    /// Lines for the file.
    pub fn write(&self) -> String {
        // Not what somebody has written over it in this very moment.
        if self.twin.as_ref().is_some_and(|t| t.read() != self.numbers()) {
            let mut p = self.clone();
            p.guard();
            p.twin = None;
            return p.write();
        }
        let piles: String = self.piles.iter().map(|p| format!("pile = {:.4} {}\n", p.at, p.n)).collect();
        let things = THINGS.iter().zip(self.things).filter(|t| t.1).map(|t| t.0.id).collect::<Vec<_>>().join(" ");
        let dishes = Food::ALL.iter().filter(|f| self.dishes[**f as usize]).map(|f| f.id()).collect::<Vec<_>>().join(" ");
        let birthdays = self.birthdays.map_or(String::new(), |n| format!("birthdays = {n}\n"));
        let bought = self.bought.iter().map(|b| format!("{}:{}", b.0.id(), b.1)).collect::<Vec<_>>().join(" ");
        let seized = self.seized.iter().map(|i| i.id()).collect::<Vec<_>>().join(" ");
        let notice = self.notice.map_or(String::new(), |n| format!("notice = {} {} {} {}\n", n.coins, n.fine, n.left, n.things as u8));
        let codes: String = self.codes.iter().map(|c| format!("code = {c}\n")).collect();
        let played = self.played.map_or(String::new(), |s| format!("played = {s:.0}\n"));
        format!("coins = {}\nthings = {things}\ndishes = {dishes}\nhouse = {}\nfound = {}\nwhole = {}\nslept = {}\nparty = {}\nfinds = {:.0}\nbakes = {:.0}\ntogether = {:.0}\ngifts = {}\nbought = {bought}\nseized = {seized}\n{notice}{played}{birthdays}{codes}{piles}", self.coins, self.house.write(), self.few, self.whole, self.slept, self.party, self.finds, self.bakes, self.together, self.gifts)
    }
    /// What cannot be read stays as it is for somebody new.
    pub fn parse(text: &str) -> Purse {
        let mut p = Purse::default();
        let mut old = true;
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
                ("code", ..) => p.codes.extend(v.parse::<u64>().ok()),
                ("bought", ..) => {
                    old = false;
                    for (id, n) in v.split_whitespace().filter_map(|w| w.split_once(':')) {
                        let i = Item::all().find(|i| i.id() == id).filter(|i| p.bought.iter().all(|b| b.0 != *i));
                        p.bought.extend(i.zip(n.parse().ok()));
                    }
                }
                ("seized", ..) => p.seized = Item::all().filter(|i| v.split_whitespace().any(|id| id == i.id())).collect(),
                ("notice", ..) => {
                    if let [coins, fine, left, things] = v.split_whitespace().filter_map(|n| n.parse().ok()).collect::<Vec<u32>>()[..] {
                        p.notice = Some(Notice { coins, fine, left, things: things > 0 });
                    }
                }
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
        if old {
            p.played = p.played.map(|s| s * MISSED);
        }
        p
    }
}

fn sum(text: &str, here: &str) -> String {
    update::sha256(format!("{text}{SALT}{here}").as_bytes())
}
fn fits(text: &str, here: &str) -> bool {
    text.rsplit_once("seal = ").is_some_and(|(text, seal)| seal.trim().len() == 64 && seal.trim() == sum(text, here))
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
        let all = 2 * FEW + PILE + 4 * PILE + 16 * FEW;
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
    /// It is told until you have read it, also after a new start, and what was taken says so until you have it again.
    #[test]
    fn what_was_taken_away_is_told() {
        let all: Vec<Item> = Item::all().collect();
        let mut p = Purse { coins: 5000, ..four() };
        assert!(p.counts(0.0));
        let kept = GIFT + 4 * HOURLY;
        let all_of_it = Notice { coins: 5000 - kept, fine: kept - fined(kept), left: fined(kept), things: false };
        assert_eq!((p.notice(), Purse::parse(&p.write()).notice()), (Some(all_of_it), Some(all_of_it)));
        p.read();
        assert_eq!((p.notice(), Purse::parse(&p.write()).notice()), (None, None));
        // With things, and what lies about counts as coins. Caught again before you have read it, it is one notice.
        let mut p = Purse { bought: all.iter().map(|i| (*i, i.price())).collect(), few: 2, ..four() };
        all.iter().for_each(|i| p.gets(*i, true));
        assert!(p.counts(0.0));
        let first = p.notice().unwrap();
        assert!(first.things && first.left == p.coins);
        p.coins = 9000;
        assert!(p.counts(0.0));
        let both = p.notice().unwrap();
        assert!(both.things && both.coins > first.coins + 8000 && both.left == p.coins);
        let p = Purse::parse(&p.write());
        let gone = |p: &Purse, i: Item| match i {
            Item::Thing(i) => p.seized().0[i],
            Item::House(s, i) => p.seized().1.has(s, i),
            Item::Dish(_) => false,
        };
        let of: Vec<Item> = all.iter().copied().filter(|i| !matches!(i, Item::Dish(_))).collect();
        assert!(of.iter().all(|i| gone(&p, *i) != p.has(*i)) && of.iter().any(|i| gone(&p, *i)));
        // Bought again.
        let i = *of.iter().find(|i| gone(&p, **i)).unwrap();
        let mut p = Purse { coins: i.price(), played: Some(1e6), ..p };
        assert!(p.pay(i) && !gone(&p, i) && !gone(&Purse::parse(&p.write()), i));
    }
    /// What a code brings is a present, and the same code brings it once, also after a new start.
    #[test]
    fn a_code_brings_its_coins_once() {
        let mut p = four();
        p.coins = GIFT + 5 * HOURLY;
        assert!(p.redeem(7, 5000) && !p.redeem(7, 5000));
        assert_eq!((p.counts(0.0), p.coins), (false, GIFT + 5 * HOURLY + 5000));
        let mut p = Purse::parse(&p.write());
        assert!(!p.redeem(7, 5000) && p.redeem(8, 1) && !p.counts(0.0));
        assert_eq!(p.coins, GIFT + 5 * HOURLY + 5001);
        assert!(!Purse::default().write().contains("code"));
    }
    /// Two hours, 30 to begin with and a code for 100: up to 200 are honest. What the code brought stays allowed for whoever is caught, too.
    #[test]
    fn what_a_code_brings_may_be_there_on_top() {
        let with = |more: u32| {
            let mut p = Purse { coins: GIFT + 2 * HOURLY, played: Some(2.0 * HOUR as f64), ..Purse::default() };
            assert!(p.redeem(7, 100) && p.coins == 200);
            p.coins += more;
            let mut p = Purse::parse(&p.write());
            (p.counts(0.0), p.coins)
        };
        assert_eq!((with(0), with(1)), ((false, 200), (true, fined(GIFT + 100 + HOURLY))));
    }
    /// Another program writes over what is in the memory: the coins, the hours so that the coins may be there, the presents, and what lies about.
    #[test]
    fn nobody_else_writes_in_it() {
        let some = || {
            let mut p = Purse { coins: 100, few: 1, ..four() };
            p.watch();
            p
        };
        let all: [(&dyn Fn(&mut Purse), u32); 5] = [
            (&|p| p.coins = 100_000, 99_900),
            (&|p| (p.played, p.coins) = (Some(1e9), 100_000), 99_900),
            (&|p| (p.gifts, p.coins) = (900_000, 100_000), 99_900),
            (&|p| p.played = Some(1e9), 0),
            // Not even a few, which could have come by now.
            (&|p| p.coins = 110, 10),
        ];
        for (i, (hack, took)) in all.iter().enumerate() {
            let mut p = some();
            (0..100).for_each(|_| p.live(0.1, 1.0, false));
            assert!(!p.caught());
            let hours = p.played;
            hack(&mut p);
            // What is saved in this moment is not that.
            assert!(p.write().contains("coins = 64\n"), "{i}");
            p.looks();
            assert!(p.caught() && p.coins == 64 && p.played == hours && p.gifts == 0, "{i}");
            assert_eq!(p.notice(), Some(Notice { coins: *took, fine: 36, left: 64, things: false }), "{i}");
            // Held there, it costs nothing more, but it never stays either.
            for _ in 0..9 {
                hack(&mut p);
                assert!(!p.buy(THINGS.iter().position(|t| t.price == 30).unwrap()) || p.coins <= 34);
                hack(&mut p);
                p.looks();
            }
            assert!(p.coins <= 64 && p.notice().unwrap().fine == 36, "{i}");
        }
        let mut p = some();
        p.slept = 5000;
        p.looks();
        assert!(p.caught() && p.found() == 0);
        // Things that nobody has paid for, in the cupboard and in the room, also where there would have been coins for them.
        let crown = (0..MANY).find(|i| THINGS[*i].price == 30).unwrap();
        let mut p = Purse { coins: 100, played: Some(1e6), ..Purse::default() };
        p.watch();
        assert!(p.buy(0));
        p.things[crown] = true;
        p.house.take(Slot::Tree, 5);
        p.looks();
        assert!(p.caught() && p.things[0] && !p.things[crown] && !p.house.has(Slot::Tree, 5) && p.notice().unwrap().things && p.seized().0[crown]);
        assert!(!p.caught() && p.coins == fined(90));
    }
    /// All it does by itself is no reason to suspect anybody.
    #[test]
    fn it_trusts_itself() {
        let mut p = Purse { played: Some(24.0 * HOUR as f64), ..Purse::default() };
        p.watch();
        p.turns(0);
        for i in 0..40_000u32 {
            p.live(1.0, 1.25, i % 9000 > 7000);
            if let Some(n) = p.due() {
                p.lay(0.5, n, &[]);
                p.pick(0);
            }
            match i {
                500 => assert!(p.redeem(3, 400)),
                900 => assert!(p.turns(1) && p.buy(1)),
                1000 => p.bake(),
                1100 => p.won(),
                _ => {}
            }
            p.looks();
            assert!(!p.caught() && p.twin.as_ref().unwrap().read() == p.numbers(), "{i}");
        }
        assert!(p.coins > 600);
    }
    /// Nor can one write into the file. An older Catio may have written it, which did not close it like that.
    #[test]
    fn what_is_in_the_file_has_to_fit() {
        let now = BORN + 30 * 86_400;
        let p = Purse { coins: 150, gifts: 60, ..four() };
        let text = p.sealed(now, "here");
        let read = |t: &str, kept: &str, now: u64| {
            let (mut p, news, _) = Purse::open(t, kept, now, 4.0 * HOUR as f64, "here");
            p.counts(0.0);
            (p.coins, p.played.unwrap(), news)
        };
        let hours = 4.5 * HOUR as f64;
        assert_eq!(read(&text, &text, now), (150, hours, false));
        assert_eq!(read(&text, "", now), (150, hours, false));
        // Gone, one begins again, as with a new cat.
        assert_eq!((read("", &text, now), read("", "", now).0), ((GIFT, 0.0, true), GIFT));
        let (new, _, old) = Purse::open("", "", now, 0.0, "here");
        assert!(new.most() == Some((GIFT + HOURLY) as u64) && old);
        // More coins, more hours for them, more presents, and without the sum below it.
        let hacked = text.replace("coins = 150", "coins = 90000");
        let (coins, _, news) = read(&hacked, &text, now);
        assert!(news && coins == fined(GIFT + 60 + 4 * HOURLY));
        let code = hacked.replace("gifts = 60", "gifts = 99999\ncode = 1\ncode = 2\ncode = 3").replace("birthdays", "was") + "birthdays = 9\n";
        for more in [code, hacked.replace("played = 16200", "played = 99999999"), hacked.replace("gifts = 60", "gifts = 99999"), hacked.replace("played = 16200\n", "")] {
            assert_eq!(read(&more, &text, now).0, coins);
            assert_eq!(read(more.split("seal").next().unwrap(), &text, now).0, coins);
        }
        // Somebody else's, with everything in it, whether the last one is still there or not. Where it comes from it is as good as ever.
        let rich = Purse { coins: 80_000, played: Some(9e6), ..Purse::default() };
        let (theirs, mine) = (rich.sealed(now, "there"), rich.sealed(now, "here"));
        assert!(read(&theirs, &text, now).0 <= coins && read(&theirs, &theirs, now).0 < 500 && read(&mine, "", now).0 == 80_000);
        // The one from before has gone on for two hours.
        let older = Purse { coins: 230, played: Some(hours + 2.0 * HOUR as f64), gifts: 60, ..Purse::default() }.write();
        assert_eq!(read(&older, &text, now + 3 * HOUR as u64), (230, hours + 2.0 * HOUR as f64, true));
        // And where nobody has ever closed one there were no more hours than since the first cat.
        let (coins, played, _) = read("coins = 999999\nplayed = 99999999999\nbought =", "", BORN + 2 * 3600);
        assert!(played == 7200.0 && coins < 500);
        // A code from that time counts, as far as one may believe it, and the hours count for what they did.
        let before = |codes: &str| read(&format!("coins = 90000\nplayed = 7200\ngifts = 99999\nbirthdays = 9\nbought =\n{codes}"), "", BORN + 86_400).0;
        assert_eq!((before(""), before("code = 5\ncode = 6")), (fined(GIFT + 100 + 10 + HOURLY), fined(GIFT + 1100 + 10 + HOURLY)));
        assert_eq!(read(&format!("coins = {}\nplayed = 14400\ngifts = 0\nbought =", GIFT + 160), "", BORN + 86_400).0, GIFT + 160);
        // Nothing is cheaper because somebody writes that.
        let (p, ..) = Purse::open("coins = 5\nplayed = 7200\nthings = bow\nbought = bow:0", "", now, 1e5, "here");
        assert!(p.worth() == 10);
    }
    /// Four hours and a bit, and everything there is up to now.
    fn four() -> Purse {
        Purse { played: Some(4.5 * HOUR as f64), ..Purse::default() }
    }
    /// Four hours are 140, and the fifth has begun. Up to there nothing happens. With one more only the four count, and the fine is gone too.
    #[test]
    fn more_than_the_hours_can_bring_goes_away() {
        let (most, kept) = (GIFT + 5 * HOURLY, fined(GIFT + 4 * HOURLY));
        for (coins, left) in [(0, 0), (most, most), (most + 1, kept), (MOST, kept), (u32::MAX, kept)] {
            let mut p = Purse { coins, ..four() };
            let bad = coins > most;
            assert_eq!((p.counts(0.0), p.caught(), p.coins), (bad, bad, left));
            // Once.
            assert!(!p.counts(0.0) && !p.caught() && p.coins == left);
        }
        // Before one can buy anything with it.
        let mut p = Purse { coins: MOST, ..four() };
        assert!((0..MANY).filter(|i| p.buy(*i)).count() < 16 && p.coins as u64 + p.worth() == kept as u64);
        // Also what lies on the bar, and what it has not brought yet.
        for p in [Purse { slept: 5000, ..four() }, Purse { whole: 90, ..four() }, Purse { piles: vec![Pile { at: 0.5, n: 5000 }], ..four() }] {
            let mut p = p;
            assert!(p.counts(0.0) && p.found() == 0 && p.coins == fined(GIFT));
        }
        // And in the file.
        let mut p = Purse::parse(&four().write().replace("coins = 30", "coins = 5000"));
        assert!(p.counts(0.0) && p.coins == kept);
        // Presents come on top.
        let most = GIFT + 12 * HOURLY;
        let mut p = Purse { coins: most, birthdays: Some(0), played: Some(11.5 * HOUR as f64), ..Purse::default() };
        // Not two of them within a few hours, whatever the calendar says.
        assert!(p.turns(5) && !p.turns(5));
        while let Some(n) = p.due() {
            p.lay(0.5, n, &[]);
            p.pick(0);
        }
        assert!(!p.counts(0.0) && p.coins == most + PARTY);
    }
    /// Somebody can have 1000 and has bought for more: the latest things are locked, and as few of them as will do.
    #[test]
    fn what_cannot_have_been_paid_for_is_locked_from_the_latest_on() {
        // In some order, and no price in it is higher than another by chance only.
        let mut all: Vec<Item> = Item::all().collect();
        (0..all.len()).for_each(|i| all.swap(i, i * 37 % 97 % (i + 1)));
        for coins in [0, 3, 400, MOST] {
            let mut p = Purse { gifts: 1000 - GIFT - 24 * HOURLY, ..Purse::default() };
            for i in &all {
                p.coins = i.price();
                assert!(p.pay(*i));
            }
            (p.coins, p.played) = (coins, Some(24.5 * HOUR as f64));
            assert!(p.worth() > 1600);
            p = Purse::parse(&p.write());
            assert!(p.counts(0.0) && p.caught());
            let n = p.bought.len();
            assert!(p.bought.iter().map(|b| b.0).eq(all[..n].iter().copied()));
            assert!(all.iter().enumerate().all(|(at, i)| p.has(*i) == (at < n)));
            assert!(p.worth() <= 1000 && p.worth() + all[n].price() as u64 > 1000);
            let room = (1000 - p.worth()) as u32;
            assert_eq!(p.coins, fined(coins.min(room)));
            // What is locked can be bought again, and then it is the latest.
            (p.coins, p.played) = (30, Some(40.0 * HOUR as f64));
            assert!(p.pay(all[n + 3]) && p.bought.last().unwrap().0 == all[n + 3] && !p.caught());
        }
        // Who has little in the cupboard loses only coins.
        let mut p = Purse { coins: 60, ..four() };
        assert!(p.buy(0) && p.learn(Food::Salmon));
        p.coins = 9999;
        p.live(0.1, 1.0, false);
        assert!(p.caught() && p.things[0] && p.dishes[5] && p.coins == fined(GIFT + 4 * HOURLY - 16));
    }
    /// Somebody writes a crown there that was never bought. As long as it can have been paid for nobody can tell, and otherwise it is the first to go.
    #[test]
    fn what_was_never_bought_is_the_latest() {
        let crown = (0..MANY).find(|i| THINGS[*i].price == 30).unwrap();
        let mut p = Purse { coins: GIFT + 5 * HOURLY - 30, ..four() };
        assert!(p.furnish(Slot::Tree, 5) && p.buy(0));
        p.things[crown] = true;
        assert!(!p.counts(0.0) && p.bought.len() == 3);
        let mut p = Purse { coins: GIFT + 5 * HOURLY, ..four() };
        assert!(p.furnish(Slot::Tree, 5) && p.buy(0));
        let was = p.bought.clone();
        (0..MANY).for_each(|i| p.things[i] = true);
        assert!(p.counts(0.0) && p.bought[..2] == was && p.worth() <= (GIFT + 4 * HOURLY) as u64);
        // Off with it.
        let (mut on, mut d) = (dress::BARE, Decor::default());
        (0..MANY).filter(|i| !p.things[*i]).take(1).for_each(|i| on.wear(dress::slot(i), Some(i)));
        d.put(Slot::Tree, Some(5));
        d.put(Slot::Wall, Some(5));
        p.off(&mut on, &mut d);
        assert_eq!((on.any(), d.style(Slot::Tree), d.style(Slot::Wall)), (false, Some(5), Some(0)));
        assert!(!p.keeps(&on) && !p.stands(&d) && !p.counts(0.0));
        on.wear(dress::slot(0), Some(0));
        p.off(&mut on, &mut d);
        assert!(on.has(0));
    }
    /// The best there can be: as fond as can be, as agile as can be, all picked up, and always at the stove. So many it gets in this second.
    fn best(p: &mut Purse, asleep: bool) -> u32 {
        p.live(1.0, zeal(Level::Family) * FASTER, asleep);
        let mut got = 0;
        if p.baked() {
            p.won();
            got += TREAT;
        }
        while let Some(n) = p.due().filter(|_| !asleep) {
            p.lay(0.5, n, &[]);
            got += p.pick(0).unwrap().n;
        }
        got
    }
    /// Nobody can do better than this, and nobody loses one of them, whether they buy something or not.
    #[test]
    fn nobody_loses_what_the_cat_has_brought() {
        for (deep, buys) in [(false, false), (false, true), (true, false)] {
            let mut p = Purse { birthdays: Some(0), played: Some(0.0), ..Purse::default() };
            let mut all = GIFT as u64;
            for s in 0..100 * 3600 {
                if s % 90_000 == 50 {
                    p.turns(s / 90_000 + 1);
                }
                all += best(&mut p, deep && s / 3600 % 10 < 8) as u64;
                if buys && s % 60 == 0 {
                    _ = Item::all().any(|i| p.pay(i));
                }
                if s % 5000 == 0 {
                    p = Purse::parse(&p.write());
                }
                assert!(p.coins as u64 + p.worth() == all && !p.caught, "{s}");
            }
            let an_hour = (all - (GIFT + p.gifts) as u64) as f32 / 100.0;
            assert!((26.0..28.0).contains(&an_hour), "{an_hour}");
        }
    }
    /// Once is once: whoever has been caught, whenever that was, and goes on as everybody should is not caught again for what comes then.
    #[test]
    fn nobody_is_caught_twice_for_the_same() {
        for from in (0..3 * 3600).step_by(431) {
            for deep in [false, true] {
                let mut p = Purse { birthdays: Some(0), played: Some(0.0), ..Purse::default() };
                (0..from).for_each(|_| _ = best(&mut p, deep));
                (0..MANY).for_each(|i| p.things[i] = true);
                p.coins = MOST;
                assert!(p.counts(0.0) && p.caught());
                let mut all = p.coins as u64 + p.worth() + if deep { p.found() } else { 0 };
                p.turns(1);
                for s in 0..3 * 3600 {
                    let asleep = deep && s < 2 * 3600;
                    all += best(&mut p, asleep) as u64;
                    assert!(!p.caught, "{from} {s}");
                }
                assert!(deep || p.coins as u64 + p.worth() == all);
            }
        }
    }
    /// It knows nothing of the hours, so they are those of the cat, and it may have got every present there is.
    #[test]
    fn a_purse_from_before_keeps_what_it_can_have_found() {
        let of = |text: &str, hours: f64| {
            let mut p = Purse::parse(text);
            p.counts(hours * HOUR as f64);
            (p.caught(), p.coins, p.bought.len())
        };
        assert_eq!(of("coins = 399\nthings = bow bell scarf santa bee\ndishes = kibble mix pate tuna mackerel salmon\nhouse = wall-clouds tree-castle", 19.3), (false, 399, 11));
        // All of it in full screen, where only three quarters of it were counted.
        assert_eq!(of(&format!("coins = {}", 37 * 50), 37.5), (false, 37 * 50, 0));
        assert_eq!(of("coins = 999999\nbirthdays = 1", 7.5), (true, fined(GIFT + 5 * PILE + PARTY + 10 * (ONCE - HOURLY) + 9 * HOURLY), 0));
        // The same from 0.2.7, which had counted already.
        assert_eq!(of("coins = 999999\ngifts = 0\nspent = 0\nplayed = 27000", 1e6), (true, fined(GIFT + 9 * HOURLY), 0));
        // Only once: afterwards it counts by itself, whatever the cat says.
        let mut p = Purse::parse("coins = 5\nplayed = 3000");
        p = Purse::parse(&p.write());
        p.counts(1e9);
        assert_eq!(p.played, Some(4000.0));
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
        some(&mut p, TOGETHER - 5.0, 0.0, false);
        assert_eq!(p.due(), None);
        some(&mut p, 10.0, 0.0, false);
        assert_eq!((p.due(), p.whole), (Some(PILE), 1));
        some(&mut p, TOGETHER, 0.0, false);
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
        let p = Purse { twin: None, codes: vec![3, 12], coins: 123, piles: vec![Pile { at: 0.25, n: 3 }, Pile { at: 0.75, n: 20 }], few: 1, whole: 2, slept: 47, party: 1, birthdays: Some(2), finds: 812.0, bakes: 77.0, together: 3000.0, played: Some(7210.0), gifts: 240, bought: vec![(Item::House(Slot::Tree, 5), 30), (Item::Dish(2), 4), (Item::Thing(6), 12)], caught: false, notice: None, seized: vec![], things: std::array::from_fn(|i| i % 3 == 0), house, dishes: [true, false, true, false, false, true] };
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
