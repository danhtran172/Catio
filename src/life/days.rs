//! Whole days with a cat, on the numbers of `clock`: what it eats, how fat it gets, and how many coins there are, for somebody clumsy, somebody ordinary and
//! somebody who never misses anything. Turn a number there, and look here at what comes of it.
use super::*;
use crate::clock::*;
use crate::life::care::Fill;
use crate::pantry::{Food, Goes, Pantry};
use crate::purse::Purse;
use crate::world::sample;

struct Who {
    name: &'static str,
    /// Minutes between two looks at the kitchen, and how many games there are each time at most.
    looks: u32,
    games: u32,
    /// Minutes between two throws of a toy.
    plays: u32,
    /// How likely each part of what there is to win is won, once the games are as hard as they get for somebody like that: measured by `how_hard_it_is` in `qte`.
    skill: [f32; 6],
    /// Only this, if there is any.
    only: Option<Food>,
    /// Minutes between two bowls that nobody has asked for.
    spoils: Option<u32>,
}
const CLUMSY: Who = Who { name: "clumsy", looks: 120, games: 3, plays: 60, skill: [0.50, 0.51, 0.50, 0.50, 0.45, 0.39], only: None, spoils: None };
const FAIR: Who = Who { name: "fair", looks: 60, games: 4, plays: 30, skill: [0.62, 0.53, 0.54, 0.52, 0.50, 0.51], only: None, spoils: None };
const KEEN: Who = Who { name: "keen", looks: 15, games: 9, plays: 15, skill: [0.99, 1.0, 0.99, 0.96, 0.95, 0.93], only: None, spoils: None };

#[derive(Default, Debug)]
struct Sum {
    meals: [f32; 6],
    games: [u32; 6],
    spilt: u32,
    /// Looks at a full fridge while there was the best of all to cook.
    shut: u32,
    stock: f32,
    agile: f32,
    coins: f32,
    shape: f32,
    starved: f32,
    hungry: f32,
    asleep: f32,
    ran: f32,
    walked: f32,
    fit: f32,
    /// Its shape every twelve hours.
    goes: Vec<f32>,
}
/// So many hours with the program on. Everything is for one of them, but the shape, the stock and how agile it is, which are on average.
fn days(who: &Who, seed: u64, hours: u32, months: f64) -> Sum {
    const STEP: f32 = 1.0 / 20.0;
    let w = sample();
    let h = Habits { s: 0.5, home_right: true, mood: Mood::Normal, hunts: true, kind: 1, guests: true, hides: false };
    let mut c = Cat::new(&w, &h, seed * 0x9e37_79b9_7f4a);
    let mut dice = Dice::new(seed * 0x77aa_1234_9911);
    (0..9).for_each(|_| _ = dice.roll());
    c.mind.bond = crate::bond::Bond::of(50.0);
    (c.needs, c.diary.months) = (Needs::default(), months);
    let (mut p, mut g, mut purse) = (Pantry::default(), Goes::default(), Purse::default());
    let had = purse.coins();
    let mut s = Sum::default();
    let all = hours * 3600 * 20;
    for i in 0..all {
        c.mind.hour = 9 + (i / 72000 % 8) as usize;
        c.diary.months = months;
        let minute = i / 1200;
        if i % (who.looks * 1200) == 100 {
            let mut left = who.games;
            // The best first, and what there is least of.
            let mut order = Food::ALL;
            order.reverse();
            if p.all() < 3 {
                // First of all something to eat, whatever that is.
                let much = |f: &Food| who.skill[*f as usize] * crate::qte::steps(*f).len() as f32;
                order.sort_by(|a, b| much(b).total_cmp(&much(a)));
            }
            s.shut += (p.full() && g.left(Food::Salmon) > 0) as u32;
            for f in order.into_iter().filter(|f| who.only.is_none_or(|o| o == *f)) {
                while left > 0 && (!p.full() || purse.baked()) && g.take(f) {
                    let most = crate::qte::steps(f).len() as u32;
                    let won = (0..most).filter(|_| dice.roll() < who.skill[f as usize]).count() as u32;
                    s.spilt += won - p.put(f, won);
                    if won == most {
                        purse.won();
                    }
                    s.games[f as usize] += 1;
                    left -= 1;
                }
            }
        }
        if i % (who.plays * 1200) == 700 {
            c.toss([Toy::Yarn, Toy::Mouse][(minute / who.plays % 2) as usize], &w, &h);
        }
        let spoils = who.spoils.is_some_and(|m| i % (m * 1200) == 0);
        if (c.needs.hunger() > HUNGRY || spoils) && c.dishes[0].is_none() && c.awake() && i % 200 == 0 {
            // The best there is that it is not tired of.
            let best = Food::ALL.into_iter().rev().filter(|f| p.has(*f) > 0).max_by(|a, b| (a.tasty() - c.mind.whims.dull(*a)).total_cmp(&(b.tasty() - c.mind.whims.dull(*b))));
            if let Some(f) = best.filter(|f| p.take(*f)) {
                c.serve(Fill::Food(f), c.x);
                s.meals[f as usize] += 1.0;
            }
        }
        if c.needs.thirst() > THIRSTY && c.dishes[1].is_none() && c.awake() {
            c.serve(Fill::Water, c.x);
        }
        c.step(STEP, &w, &h, &Sense { pointer: (400.0, 300.0), idle: 2.0, night: false });
        g.live(STEP);
        purse.live(STEP, c.zeal(), c.deep());
        c.care.due = purse.due();
        if let Some((x, n)) = c.care.laid.take() {
            purse.lay(x / w.right, n, &[]);
            purse.pick(0);
        }
        s.agile += c.needs.agile;
        s.stock += p.all() as f32;
        s.shape += if i > all / 2 { 2.0 * c.needs.shape } else { 0.0 };
        s.fit += c.needs.fit;
        s.walked += (c.awake() && matches!(c.act, Act::Walk | Act::Trot | Act::Sneak | Act::Climb)) as u32 as f32;
        if (i + 1) % (12 * 72000) == 0 {
            s.goes.push(c.needs.shape);
        }
        s.starved += c.needs.starving() as u32 as f32;
        s.hungry += (c.needs.hunger() > HUNGRY) as u32 as f32;
        s.asleep += !c.awake() as u32 as f32;
    }
    s.ran = c.diary.ran / 60.0 / hours as f32;
    s.coins = (purse.coins() - had) as f32 / hours as f32;
    s.meals.iter_mut().for_each(|m| *m /= hours as f32);
    [&mut s.agile, &mut s.stock, &mut s.shape, &mut s.starved, &mut s.hungry, &mut s.asleep, &mut s.fit, &mut s.walked].into_iter().for_each(|v| *v /= all as f32);
    s
}
/// `cargo test days_with -- --ignored --nocapture`
#[test]
#[ignore = "to look at"]
fn days_with_everybody() {
    let only = |f: Food| Who { name: f.id(), only: Some(f), spoils: None, looks: 15, games: 9, plays: 30, skill: [1.0; 6] };
    let spoilt = Who { name: "spoils", spoils: Some(20), looks: 15, ..KEEN };
    let glut = Who { name: "glut", spoils: Some(10), plays: 240, looks: 15, ..KEEN };
    let all: Vec<Who> = [CLUMSY, FAIR, KEEN, spoilt, glut].into_iter().chain(Food::ALL.map(only)).collect();
    let jobs: Vec<_> = all.into_iter().map(|w| std::thread::spawn(move || (1..=2).map(|s| (w.name, days(&w, s, 24, 30.0))).collect::<Vec<_>>())).collect();
    for (name, s) in jobs.into_iter().flat_map(|j| j.join().unwrap()) {
        println!("{name:9} meals/h {:.2} {:.2?} games {:?} spilt {} shut {} stock {:.1} agile {:.2} coins/h {:.1} shape {:.2} starved {:.2} hungry {:.2} asleep {:.2} ran {:.1}", s.meals.iter().sum::<f32>(), s.meals, s.games, s.spilt, s.shut, s.stock, s.agile, s.coins, s.shape, s.starved, s.hungry, s.asleep, s.ran);
    }
}
/// `cargo test weeks_with -- --ignored --nocapture`: what a way of life makes of it in the long run.
#[test]
#[ignore = "to look at"]
fn weeks_with_a_sluggish_one_and_a_fit_one() {
    let on = |name, only: Option<Food>, plays| Who { name, only, plays, looks: 30, ..FAIR };
    let never = 100_000;
    let all = [
        (on("fish, play", None, 30), 30.0),
        (on("fish, none", None, never), 30.0),
        (on("kibble, much", Some(Food::Kibble), 8), 30.0),
        (on("kibble, play", Some(Food::Kibble), 30), 30.0),
        (on("kibble, some", Some(Food::Kibble), 90), 30.0),
        (on("kibble, none", Some(Food::Kibble), never), 30.0),
        (on("old, play", None, 30), 120.0),
        (on("old, none", None, never), 120.0),
        (on("kitten", Some(Food::Kibble), 30), 3.5),
        (on("kitten, none", Some(Food::Kibble), never), 3.5),
    ];
    let jobs: Vec<_> = all.into_iter().map(|(w, m)| std::thread::spawn(move || (w.name, days(&w, 1, 72, m)))).collect();
    for (name, s) in jobs.into_iter().map(|j| j.join().unwrap()) {
        println!("{name:13} agile {:.2} ran {:.1} walked {:.3} fit {:.2} hungry {:.2} shape {:.2} {:.2?}", s.agile, s.ran, s.walked, s.fit, s.hungry, s.shape, s.goes);
    }
}
/// From one time that this happens to the next, in minutes.
fn between(at: &[f32]) -> f32 {
    at.windows(2).map(|a| a[1] - a[0]).sum::<f32>() / (at.len().max(2) - 1) as f32
}
#[derive(Debug)]
struct Day {
    /// Parts of all the time.
    asleep: f32,
    drowsy: f32,
    /// How long it sleeps, and how long it is awake in between, on average, and the shortest and the longest of each. In minutes.
    naps: (usize, f32, f32, f32),
    wakes: (usize, f32, f32, f32),
    /// From one meal to the next, and from one drink to the next.
    eats: f32,
    drinks: f32,
}
/// Two whole days and nights with somebody who is always there and gives it what it asks for.
fn day(nature: crate::mind::Nature, months: f64, seed: u64) -> Day {
    let w = sample();
    let h = Habits { s: 0.5, home_right: true, mood: Mood::Normal, hunts: true, kind: 1, guests: true, hides: false };
    let mut c = Cat::new(&w, &h, seed * 0x9e37_79b9_7f4a);
    c.mind.nature = nature;
    let (mut asleep, mut drowsy, mut eats, mut drinks) = (0, 0, vec![], vec![]);
    // Up for less than a minute and a half is only turning over.
    let (mut naps, mut wakes, mut since, mut sleeps, mut other) = (vec![], vec![], 0.0, false, 0.0);
    const ALL: u32 = 48 * 3600 * 20;
    for i in 0..ALL {
        let t = i as f32 / 1200.0;
        c.mind.hour = (8 + i / 72000) as usize % 24;
        c.diary.months = months;
        for (k, w, fill) in [(0, Wish::Eat, Fill::Food([Food::Kibble, Food::Mix, Food::Pate][eats.len() % 3])), (1, Wish::Drink, Fill::Water)] {
            if c.care.asking.is_some_and(|a| a.0 == w) && c.dishes[k].is_none() {
                c.serve(fill, 900.0 + 100.0 * k as f32);
                [&mut eats, &mut drinks][k].push(t);
            }
        }
        c.step(1.0 / 20.0, &w, &h, &Sense { pointer: (400.0, 300.0), idle: 2.0, night: !(6..22).contains(&c.mind.hour) });
        asleep += !c.awake() as u32;
        drowsy += c.drowsy() as u32;
        other = if c.awake() == sleeps { other + 1.0 / 1200.0 } else { 0.0 };
        if other > 1.5 {
            if since > 0.0 {
                [&mut wakes, &mut naps][sleeps as usize].push(t - other - since);
            }
            (since, sleeps, other) = (t - other, !sleeps, 0.0);
        }
    }
    let of = |v: &[f32]| (v.len(), v.iter().sum::<f32>() / v.len() as f32, v.iter().copied().fold(1e9, f32::min), v.iter().copied().fold(0.0, f32::max));
    Day { asleep: asleep as f32 / ALL as f32, drowsy: drowsy as f32 / ALL as f32, naps: of(&naps), wakes: of(&wakes), eats: between(&eats), drinks: between(&drinks) }
}
/// How long it takes, in minutes, until nothing is left in its stomach, and until it is as thirsty as can be, if it was full and nobody gives it anything.
fn lasts(months: f64, seed: u64) -> (f32, f32) {
    let w = sample();
    let h = Habits { s: 0.5, home_right: true, mood: Mood::Normal, hunts: true, kind: 1, guests: true, hides: false };
    let mut c = Cat::new(&w, &h, seed * 0x9e37_79b9_7f4a);
    (c.needs.full, c.needs.wet) = (1.0, 1.0);
    let (mut food, mut water) = (0.0, 0.0);
    for i in 0..5 * 72000 {
        c.diary.months = months;
        c.step(1.0 / 20.0, &w, &h, &Sense { pointer: (400.0, 300.0), idle: 2.0, night: false });
        let t = i as f32 / 1200.0;
        food = if c.needs.full > 0.0 { t } else { food };
        water = if c.needs.wet > 0.0 { t } else { water };
    }
    (food, water)
}
/// About two hours, asleep and awake as it likes. A kitten is a bit sooner, and an old one eats less.
#[test]
fn after_two_hours_there_is_nothing_left() {
    let of = |months: f64| {
        let all: Vec<_> = (1..=4).map(|s| lasts(months, s)).collect();
        (all.iter().map(|a| a.0).sum::<f32>() / 4.0, all.iter().map(|a| a.1).sum::<f32>() / 4.0)
    };
    let (kitten, cat, old) = (of(2.0), of(30.0), of(110.0));
    println!("lasts {kitten:.0?} {cat:.0?} {old:.0?}");
    assert!((110.0..130.0).contains(&cat.0) && (105.0..130.0).contains(&cat.1), "{cat:?}");
    assert!((85.0..cat.0).contains(&kitten.0) && (85.0..cat.1).contains(&kitten.1) && old.0 > cat.0, "{kitten:?} {old:?}");
}
/// It sleeps less than a real one: about 14 minutes at a time, and a bit more than a third of the time in all. But it asks for something to eat, and to
/// drink, much more often. What it gets here is one portion each time, and never more.
#[test]
fn it_lives_like_a_cat_but_sleeps_less() {
    use crate::mind::Nature;
    let cats = [
        ("plain", Nature::default(), 30.0),
        ("lazy", Nature { lazy: 0.8, playful: -0.5, ..Nature::default() }, 30.0),
        ("wild", Nature { lazy: -0.6, playful: 0.8, fond: 0.4, nosy: 0.6 }, 30.0),
        ("kitten", Nature::default(), 1.5),
    ];
    let jobs = cats.map(|(name, n, months)| std::thread::spawn(move || (name, day(n, months, 3))));
    let all = jobs.map(|j| j.join().unwrap());
    all.iter().for_each(|(n, d)| println!("{n:7} {d:.2?}"));
    for (n, d) in &all {
        // In life these would be three times as long.
        let (nap, up) = (d.naps.1 * 3.0 / 60.0, d.wakes.1 * 3.0 / 60.0);
        assert!((0.25..0.48).contains(&d.asleep) && (0.005..0.18).contains(&d.drowsy), "{n}: {d:?}");
        assert!((0.55..0.9).contains(&nap) && (0.8..1.9).contains(&up), "{n}: {nap} {up} {d:?}");
        assert!((20.0..40.0).contains(&d.eats) && (55.0..95.0).contains(&d.drinks), "{n}: {d:?}");
    }
    let asleep = |i: usize| all[i].1.asleep;
    assert!(asleep(1) > asleep(2) && asleep(3) > asleep(0), "{all:?}");
}
/// A working day with each of them. Nobody lets a cat go hungry who only looks after it now and then, and whoever does more has more of it.
#[test]
fn everybody_gets_along() {
    let glut = Who { spoils: Some(10), plays: 240, ..KEEN };
    // Only kibble, whenever it is hungry, and nobody ever plays with it.
    let couch = Who { only: Some(Food::Kibble), plays: 100_000, ..FAIR };
    let jobs = [CLUMSY, FAIR, KEEN, glut, couch].map(|w| std::thread::spawn(move || days(&w, 1, 30, 30.0)));
    let [clumsy, fair, keen, glut, couch] = jobs.map(|j| j.join().unwrap());
    for s in [&clumsy, &fair, &keen] {
        let all = s.meals.iter().sum::<f32>();
        // It never starves, and stays just right.
        assert!(s.starved == 0.0 && s.hungry < 0.05 && (1.5..2.5).contains(&s.shape), "{s:?}");
        // It gets good fish now and then, but neither salmon only nor fish only: there is more than one thing on the menu.
        assert!((1.2..2.4).contains(&all) && s.meals[4] + s.meals[5] < 0.75 * all && s.meals[5] < 0.5 * all && s.meals.iter().filter(|m| **m > 0.0).count() >= 3, "{s:?}");
        // Something simple every hour, half of it for the time together. A birthday is only once a year.
        assert!((16.0..27.0).contains(&s.coins), "{s:?}");
    }
    assert!(keen.coins > clumsy.coins && fair.coins > clumsy.coins && fair.agile > clumsy.agile, "{clumsy:?} {fair:?} {keen:?}");
    // Whoever puts a bowl before it all the time has a fat cat.
    assert!(glut.shape > 2.3 && glut.shape > keen.shape + 0.4, "{glut:?}");
    // And so has whoever lets it lie about, though it never gets too much. But it takes a while, and it is no ball.
    assert!(couch.agile < 0.15 && couch.shape > fair.shape + 0.25 && couch.shape < glut.shape && couch.goes[0] < couch.goes[1], "{couch:?}");
}
