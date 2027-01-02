//! What there is to tell about it: how old it is, how long it has been with you, what today was like, and a picture for every year.
//! Like everything about the cat it only goes on while the program runs. Only its birthday goes by the calendar.
use crate::clock::{ADULT, BORN, GROWN, HALF, HOUR, MONTH, RIPE, SLOWLY};
use crate::dress::{Outfit, BARE};
use crate::figure::Figure;
use crate::pose::Act;

/// How it was when it was that many months old. A picture is painted again from this whenever you look at it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Photo {
    pub month: u32,
    pub shape: f32,
    pub mop: f32,
    pub act: Act,
    pub wear: Outfit,
    pub figure: Figure,
}
/// A figure that you have chosen stands behind the clothes. Who does not know that word yet passes it over.
const FIGURE: &str = "figure:";
/// Whatever else it was up to, it sat down for the picture.
const POSES: [Act; 14] =
    [Act::Sit, Act::Loaf, Act::Sleep, Act::Groom, Act::Stretch, Act::Yawn, Act::Sphinx, Act::Side, Act::Belly, Act::Sprawl, Act::Beg, Act::Wave, Act::Proud, Act::Upside];

/// The same day a year later, in the numbers of `sys::today`: twelve months of thirty-one.
pub const YEAR: u32 = 12 * 31;

#[derive(Clone, Debug, PartialEq)]
pub struct Diary {
    /// Seconds with you, and its age in months.
    pub with_you: f64,
    pub months: f64,
    /// The day it came to you, as `sys::today` has it. 0: nobody has written it down yet.
    pub came: u32,
    /// Which day that is, what it had to eat on it, in portions, and for how many seconds it ran.
    day: u32,
    pub ate: f32,
    pub ran: f32,
    /// How fat it was a while ago.
    was: Option<f32>,
    pub photos: Vec<Photo>,
    /// What it has on right now, for the next picture. Nobody writes that down here.
    pub wear: Outfit,
    pub figure: Figure,
}
impl Default for Diary {
    /// One that nobody has written an age down for was here before there were kittens.
    fn default() -> Diary {
        Diary { with_you: 0.0, months: ADULT, came: 0, day: 0, ate: 0.0, ran: 0.0, was: None, photos: vec![], wear: BARE, figure: Figure::Free }
    }
}
impl Diary {
    /// A kitten that has just come to you.
    pub fn newborn() -> Diary {
        Diary { months: BORN, ..Diary::default() }
    }
    /// What is written there about it.
    pub fn of(text: &str) -> Diary {
        let mut d = Diary::default();
        text.lines().filter_map(|l| l.split_once('=')).for_each(|(k, v)| d.read(k.trim(), v.trim()));
        d
    }
    /// How far it is from grown up. See `youth`.
    pub fn young(&self) -> f32 {
        youth(self.months)
    }
    /// It jumps less high, and there are things that it does not do yet: see `LEAPS` and `skits::as_a_kitten`.
    pub fn kitten(&self) -> bool {
        self.months < HALF
    }
    /// Whether it is still a kitten, and so many seconds more until it is half grown, or a cat. Nothing if it is one.
    pub fn grows(&self) -> Option<(bool, f64)> {
        let next = [HALF, GROWN].into_iter().find(|m| self.months < *m)?;
        Some((next == HALF, (next - self.months) * MONTH))
    }
    /// `still`: it sleeps so deeply that nothing changes for it.
    pub fn live(&mut self, dt: f32, still: bool, shape: f32, mop: f32, act: Act) {
        self.with_you += dt as f64;
        if still {
            return;
        }
        self.months += dt as f64 / MONTH;
        let was = self.was.get_or_insert(shape);
        *was += (shape - *was) * (1.0 - (-dt / SLOWLY).exp());
        // One when it comes, and one with every year of its age.
        let month = self.months as u32;
        if self.photos.last().is_none_or(|p| p.month / 12 < month / 12) {
            self.photos.push(Photo { month, shape: self.figure.fat().unwrap_or(shape), mop, act: if POSES.contains(&act) { act } else { Act::Sit }, wear: self.wear, figure: self.figure });
        }
    }
    /// It is this day now. What was yesterday does not count.
    pub fn dawn(&mut self, today: u32) {
        if today != self.day {
            (self.day, self.ate, self.ran) = (today, 0.0, 0.0);
        }
    }
    /// 1 if it is getting fatter, -1 if it is getting thinner.
    pub fn trend(&self, shape: f32) -> i32 {
        match shape - self.was.unwrap_or(shape) {
            d if d > 0.04 => 1,
            d if d < -0.04 => -1,
            _ => 0,
        }
    }
    /// One from before anybody wrote down when it came has been here on so many days at least, today with them.
    pub fn since(&mut self, days: u32) {
        if self.came == 0 {
            self.came = self.day.saturating_sub(days.saturating_sub(1));
        }
    }
    /// How many years ago it came, by the calendar. One that came on the 29th of February has to wait for March.
    pub fn birthdays(&self) -> u32 {
        if self.came == 0 { 0 } else { self.day.saturating_sub(self.came) / YEAR }
    }
    pub fn hours(&self) -> f64 {
        self.with_you / HOUR as f64
    }

    pub fn write(&self) -> String {
        let mut to = format!("with you = {:.0}\nmonths = {:.4}\ncame = {}\ntoday = {}\nate = {:.3}\nran = {:.0}\n", self.with_you, self.months, self.came, self.day, self.ate, self.ran);
        if let Some(w) = self.was {
            to += &format!("shape was = {w:.3}\n");
        }
        for p in &self.photos {
            to += format!("photo {} = {:.2} {:.2} {:?} {}", p.month, p.shape, p.mop, p.act, p.wear.write()).trim_end();
            if p.figure != Figure::Free {
                to += &format!(" {FIGURE}{}", p.figure.id());
            }
            to += "\n";
        }
        to
    }
    /// A line of a file, if it is about this.
    pub fn read(&mut self, k: &str, v: &str) {
        if let Some(month) = k.strip_prefix("photo ").and_then(|m| m.parse().ok()) {
            let mut of = v.split_whitespace();
            let mut part = |most: f32| of.next().and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).map(|v| v.clamp(0.0, most));
            if let (Some(shape), Some(mop)) = (part(4.0), part(1.0)) {
                let act = of.next().and_then(|a| POSES.into_iter().find(|p| format!("{p:?}") == a)).unwrap_or(Act::Sit);
                let mut wear = BARE;
                let mut figure = Figure::Free;
                of.for_each(|w| match w.strip_prefix(FIGURE) {
                    Some(f) => figure = Figure::of(f).unwrap_or_default(),
                    None => wear.read(w, true),
                });
                self.photos.push(Photo { month, shape, mop, act, wear, figure });
            }
            return;
        }
        let Some(n) = v.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0) else { return };
        match k {
            "with you" => self.with_you = n,
            "months" => self.months = n,
            "came" => self.came = n as u32,
            "today" => self.day = n as u32,
            "ate" => self.ate = n as f32,
            "ran" => self.ran = n as f32,
            "shape was" => self.was = Some(n.min(4.0) as f32),
            _ => {}
        }
    }
}

/// How far a cat of so many months is from grown up: 1 is a kitten that has just come, 0 a cat. At first it grows much faster, and after nine months one hardly sees it.
/// It goes in small steps, or every picture of it would be another one.
pub fn youth(months: f64) -> f32 {
    let left = ((GROWN - months) / (GROWN - BORN)).clamp(0.0, 1.0);
    (left.powf(2.9) * 64.0).ceil() as f32 / 64.0
}
/// How large it is beside the cat that it will be. That is without its short legs: see `Pose::fitted`.
pub fn tall(young: f32) -> f32 {
    1.0 - 0.32 * young
}

/// So many months, as one says it. After ten years it is simply grown up.
pub fn age(months: u32, vi: bool) -> String {
    if months >= RIPE {
        return if vi { "Trưởng thành" } else { "Grown up" }.into();
    }
    exactly(months, vi)
}
/// The same without an end: below a picture it has to be another one each time.
pub fn exactly(months: u32, vi: bool) -> String {
    let of = |n: u32, one: &str, more: &str| if vi { format!("{n} {one}") } else { format!("{n} {}", if n == 1 { one } else { more }) };
    let (y, m) = (months / 12, months % 12);
    let years = of(y, if vi { "tuổi" } else { "year" }, "years");
    let rest = of(m, if vi { "tháng" } else { "month" }, "months");
    match (y, m) {
        (0, _) => rest,
        (_, 0) => years,
        _ => format!("{years} {rest}"),
    }
}
/// What a cat of this breed and shape weighs, and a kitten of so many months.
pub fn kilos(breed: &str, shape: f32, months: f64) -> f32 {
    let of = [2.9, 3.6, 4.3, 5.4, 7.0];
    let at = shape.clamp(0.0, 4.0);
    let i = (at as usize).min(3);
    let much = match breed {
        "mainecoon" => 1.7,
        "ragdoll" => 1.4,
        "van" => 1.2,
        "british" | "bengal" => 1.15,
        "siamese" | "sphynx" | "abyssinian" | "curl" => 0.9,
        "bobtail" => 0.85,
        "munchkin" | "devon" | "rabbit" => 0.78,
        _ => 1.0,
    };
    // A pound at first, about half of it at four months, and all of it when it is as large as it gets.
    let part = 0.11 + 0.89 * ((months - BORN) / (GROWN - BORN)).clamp(0.0, 1.0).powf(0.75) as f32;
    (of[i] + (of[i + 1] - of[i]) * (at - i as f32)) * much * part
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(d: &mut Diary, hours: f64, shape: f32) {
        (0..(hours * 360.0).round() as u32).for_each(|_| d.live(10.0, false, shape, 0.0, Act::Run));
    }
    #[test]
    fn it_grows_older_and_every_year_has_a_picture() {
        let mut d = Diary::default();
        // An hour is a month.
        pass(&mut d, 3.05, 2.0);
        assert_eq!((d.months as u32, d.photos.len()), (15, 1));
        pass(&mut d, 21.05, 2.0);
        assert_eq!(d.months as u32, 36);
        assert_eq!(d.photos.iter().map(|p| (p.month, p.act)).collect::<Vec<_>>(), [(12, Act::Sit), (24, Act::Sit), (36, Act::Sit)]);
        assert!((d.hours() - 24.1).abs() < 0.01);
        // One that has a picture for every month, from before, waits until it is a year older.
        let was = |month| Photo { month, shape: 2.0, mop: 0.0, act: Act::Sit, wear: BARE, figure: Figure::Free };
        let mut old = Diary { months: 14.5, photos: vec![was(12), was(13), was(14)], ..Diary::default() };
        pass(&mut old, 9.4, 2.0);
        assert_eq!(old.photos.len(), 3);
        pass(&mut old, 0.2, 2.0);
        assert_eq!(old.photos.last().map(|p| p.month), Some(24));
        // Deep asleep it is with you, and no older.
        let (m, h) = (d.months, d.with_you);
        d.live(HOUR, true, 2.0, 0.0, Act::Sleep);
        assert!(d.months == m && d.with_you > h);
        // Small steps count as well, even after years.
        d.with_you = 3.0e7;
        (0..6000).for_each(|_| d.live(1.0 / 60.0, true, 2.0, 0.0, Act::Sit));
        assert!((d.with_you - 3.0e7 - 100.0).abs() < 0.1);
    }
    /// Its birthday is the day it came, every year, however long the program runs.
    #[test]
    fn its_birthday_goes_by_the_calendar() {
        let day = |y: u32, m: u32, d: u32| (y * 12 + m) * 31 + d;
        let on = |came: u32, today: u32| {
            let mut d = Diary { came, ..Diary::newborn() };
            d.dawn(today);
            d.birthdays()
        };
        let came = day(2026, 12, 30);
        let days = [came, day(2027, 1, 1), day(2027, 12, 29), day(2027, 12, 30), day(2028, 12, 29), day(2029, 3, 1), day(2036, 12, 30)];
        assert_eq!(days.map(|d| on(came, d)), [0, 0, 0, 1, 1, 2, 10]);
        assert_eq!([day(2029, 2, 28), day(2029, 3, 1), day(2032, 2, 29)].map(|d| on(day(2028, 2, 29), d)), [0, 1, 4]);
        // Neither a clock that goes wrong nor a long afternoon makes one.
        assert_eq!((on(came, day(2020, 1, 1)), on(0, came)), (0, 0));
        let mut d = Diary { came, day: came, ..Diary::newborn() };
        pass(&mut d, 30.01, 2.0);
        assert_eq!((d.months as u32, d.birthdays()), (31, 0));
        // Who has just come has come today, and one from before was here on that many days.
        for (days, back) in [(0, 0), (1, 0), (5, 4)] {
            let mut d = Diary { day: came, ..Diary::default() };
            d.since(days);
            assert_eq!(d.came, came - back);
            d.since(20);
            assert_eq!(d.came, came - back);
        }
    }
    /// After three hours it is half grown, and after eleven it is as large as a cat.
    #[test]
    fn a_kitten_grows_up_as_in_life() {
        let mut d = Diary::newborn();
        assert_eq!((d.young(), age(d.months as u32, true).as_str()), (1.0, "1 tháng"));
        assert!(d.grows().is_some_and(|(kitten, s)| kitten && (s - 3.0 * 3600.0).abs() < 1.0));
        let mut last = (d.young(), kilos("moggy", 2.0, d.months));
        for i in 1..=10 {
            pass(&mut d, 1.003, 2.0);
            let now = (d.young(), kilos("moggy", 2.0, d.months));
            assert!(now.0 <= last.0 && now.1 > last.1 && now.0 > 0.0, "{now:?}");
            last = now;
            // At four months it has about half its weight, and stands between the two. At ten there is little left to grow.
            match i {
                3 => assert!((0.3..0.5).contains(&now.0) && (1.7..2.3).contains(&now.1), "{now:?}"),
                9 => assert!(now.0 < 0.05 && now.1 > 3.4, "{now:?}"),
                _ => {}
            }
            assert_eq!(d.grows().map(|g| g.0), Some(i < 3), "{i}");
        }
        // One picture as a kitten, and the next one when it is a year old.
        assert_eq!(d.photos.iter().map(|p| p.month).collect::<Vec<_>>(), [1]);
        pass(&mut d, 1.01, 2.0);
        assert_eq!((d.young(), d.grows()), (0.0, None));
        assert_eq!(d.photos.iter().map(|p| p.month).collect::<Vec<_>>(), [1, 12]);
        // Small, but never without a size.
        assert_eq!([0.0, 1.0, 12.0, 90.0].map(youth), [1.0, 1.0, 0.0, 0.0]);
        assert!((0.4..0.6).contains(&kilos("moggy", 2.0, 1.0)) && tall(1.0) < 0.7 && tall(0.0) == 1.0);
    }
    #[test]
    fn it_knows_which_way_the_weight_goes() {
        let mut d = Diary::default();
        pass(&mut d, 1.0, 2.0);
        assert_eq!([2.0, 2.2, 1.8].map(|s| d.trend(s)), [0, 1, -1]);
        pass(&mut d, 5.0, 2.2);
        assert_eq!(d.trend(2.2), 0);
    }
    #[test]
    fn a_new_day_begins_with_nothing() {
        let mut d = Diary { day: 5, ate: 2.0, ran: 60.0, ..Diary::default() };
        d.dawn(5);
        assert_eq!((d.ate, d.ran), (2.0, 60.0));
        d.dawn(6);
        assert_eq!((d.ate, d.ran), (0.0, 0.0));
    }
    #[test]
    fn what_is_written_is_read() {
        let mut wear = BARE;
        wear.wear(1, Some(3));
        wear.paint(3, 0x102030);
        let photos = vec![Photo { month: 12, shape: 2.0, mop: 0.0, act: Act::Sit, wear: BARE, figure: Figure::Free }, Photo { month: 13, shape: 3.25, mop: 0.5, act: Act::Belly, wear, figure: Figure::Long }];
        let d = Diary { with_you: 7300.0, months: 13.5, came: 7, day: 9, ate: 1.5, ran: 90.0, was: Some(2.5), photos, wear: BARE, figure: Figure::Free };
        let mut e = Diary::default();
        let text = d.write() + "photo x = 1\nphoto 14 = no\nmonths = NaN\nate = -3\n";
        text.lines().filter_map(|l| l.split_once(" = ")).for_each(|(k, v)| e.read(k, v));
        assert_eq!(e, d);
    }
    #[test]
    fn age_and_weight_in_words() {
        assert_eq!([2, 12, 14, 25].map(|m| age(m, true)), ["2 tháng", "1 tuổi", "1 tuổi 2 tháng", "2 tuổi 1 tháng"]);
        assert_eq!([1, 13, 24].map(|m| age(m, false)), ["1 month", "1 year 1 month", "2 years"]);
        assert_eq!([119, 120, 300].map(|m| age(m, true)), ["9 tuổi 11 tháng", "Trưởng thành", "Trưởng thành"]);
        assert_eq!(age(120, false), "Grown up");
        assert_eq!((exactly(1, true), exactly(120, true), exactly(132, false)), ("1 tháng".into(), "10 tuổi".into(), "11 years".into()));
        assert!((kilos("moggy", 2.0, 12.0) - 4.3).abs() < 0.01 && (kilos("moggy", 3.5, 40.0) - 6.2).abs() < 0.01 && kilos("mainecoon", 2.0, 12.0) > 7.0);
        // Every breed that has a weight of its own is one.
        let known = |id: &str| crate::breed::BREEDS.iter().any(|b| b.id == id);
        assert!(["mainecoon", "ragdoll", "van", "british", "bengal", "siamese", "sphynx", "abyssinian", "curl", "bobtail", "munchkin", "devon"].iter().all(|b| known(b)));
    }
}
