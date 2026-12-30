//! The line to the park: who is there, and that your cat is, too. The server is that of CandyPot; it only keeps a list of at most ten cats,
//! see `park` in its `database.rules.json`. What the cats do everybody works out alone, see `play`. There are two threads: one asks, and one
//! listens for as long as somebody looks.
use super::json::{quote, Json};
use super::play::{mix, Visitor};
use super::wire;
use crate::breed::{self, Who, BREEDS};
use crate::config;
use crate::dress::{Outfit, BARE};
use crate::mind::Nature;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Both are written in the pages of CandyPot, for everybody to read. What one may do with them the rules of the server say.
const SERVER: &str = "https://candypot-5888e-default-rtdb.asia-southeast1.firebasedatabase.app";
const KEY: &str = "AIzaSyAfLU-hBT_UEW-bPesSwLP6ZmJ8y65YftY";
/// The places in the park. More cats than that do not get in.
pub const PLACES: [&str; 10] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
/// So often a cat says that it is still there, and after so long without that it is not. The rules know the second one, too.
const BEAT: Duration = Duration::from_secs(30);
const SILENT: f64 = 90.0;

/// Where your cat is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mine {
    #[default]
    Home,
    /// It asks at the gate.
    Asks,
    Inside,
}
/// Why it is not in the park.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Full,
    /// Nobody answers.
    Silence,
    /// The server does not want to.
    Refused,
}
/// What the others see of your cat.
#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub name: String,
    pub who: Who,
    pub shape: f32,
    pub mop: f32,
    pub wear: Outfit,
    pub nature: Nature,
    pub young: f32,
}
impl Pass {
    fn write(&self, me: &str) -> String {
        const NOW: &str = "{\".sv\":\"timestamp\"}";
        let n = &self.nature;
        let nine = |v: f32| (v * 9.0).round() as i32;
        format!(
            "{{\"uid\":{},\"since\":{NOW},\"seen\":{NOW},\"name\":{},\"who\":{},\"look\":{},\"nature\":{}}}",
            quote(me),
            quote(&tidy(&self.name)),
            quote(&format!("{} {}", BREEDS[self.who.0].id, breed::of(self.who).id)),
            quote(&self.look()),
            quote(&format!("{} {} {} {}", nine(n.lazy), nine(n.playful), nine(n.fond), nine(n.nosy)))
        )
    }
    /// A kitten says so after its clothes. Who does not know that word yet passes it over.
    fn look(&self) -> String {
        let mut to = format!("{:.1} {:.1} {}", self.shape, self.mop, self.wear.write()).trim_end().to_string();
        if self.young > 0.0 {
            to += &format!(" {YOUNG}{:.2}", self.young);
        }
        to
    }
}
const YOUNG: &str = "young:";
/// A name as it can be shown: whoever wrote it may have meant no good.
fn tidy(s: &str) -> String {
    let fine = |c: &char| !c.is_control() && !matches!(*c as u32, 0x200b..=0x200f | 0x2028..=0x202e | 0x2060..=0x206f | 0x300..=0x36f | 0xfeff);
    // The server counts as Windows does.
    let mut left = 24;
    let fits = |c: &char| {
        left -= c.len_utf16() as i32;
        left >= 0
    };
    s.chars().filter(fine).take(16).take_while(fits).collect::<String>().trim().into()
}
/// Nothing in it is believed: numbers have their limits, and words nobody knows are passed over.
fn visitor(j: &Json) -> Option<Visitor> {
    let numbers = |s: &str| s.split(' ').map(|w| w.parse::<f32>().ok().filter(|n| n.is_finite())).collect::<Vec<_>>();
    let look = j.text("look")?;
    let first = numbers(look);
    let of = |i: usize, or: f32| first.get(i).copied().flatten().unwrap_or(or);
    let mut wear = BARE;
    look.split(' ').skip(2).take(3).for_each(|w| wear.read(w, true));
    let young = look.split(' ').skip(2).take(4).find_map(|w| w.strip_prefix(YOUNG)?.parse::<f32>().ok()).filter(|y| y.is_finite()).map_or(0.0, |y| y.clamp(0.0, 1.0));
    let (breed, coat) = j.text("who")?.split_once(' ')?;
    let n = numbers(j.text("nature")?);
    let nine = |i: usize| n.get(i).copied().flatten().unwrap_or(0.0).clamp(-9.0, 9.0) / 9.0;
    let id = j.text("uid")?.bytes().fold(7, |h, b| mix(h, b as u64));
    Some(Visitor {
        id,
        since: j.num("since")? / 1000.0,
        seen: j.num("seen")? / 1000.0,
        name: tidy(j.text("name")?),
        who: breed::find(breed, coat),
        shape: of(0, 2.0).clamp(0.0, 4.0),
        mop: of(1, 0.0).clamp(0.0, 1.0),
        wear,
        nature: Nature { lazy: nine(0), playful: nine(1), fond: nine(2), nosy: nine(3) },
        young,
    })
}

pub fn clock() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}
/// How far the clock of the server is ahead of this one: somewhere between these two.
#[derive(Clone, Copy, Debug)]
struct Ahead(f64, f64);
impl Ahead {
    /// It read `date`, in whole seconds, somewhen between `from` and `to` on this clock.
    fn learn(&mut self, date: f64, from: f64, to: f64) {
        let new = (date - to, date + 1.0 - from);
        *self = Ahead(self.0.max(new.0), self.1.min(new.1));
        if self.0 > self.1 {
            // One of the clocks has been set.
            *self = Ahead(new.0, new.1);
        }
    }
    fn by(&self) -> f64 {
        if self.0.is_finite() && self.1.is_finite() { (self.0 + self.1) / 2.0 } else { 0.0 }
    }
}

struct Shared {
    park: Json,
    /// The list is there, and somebody would say if it changed.
    live: bool,
    ahead: Ahead,
    mine: Mine,
    me: u64,
    trouble: Option<Trouble>,
}
struct Key {
    word: String,
    me: String,
    until: Instant,
}
enum Ask {
    Enter(Box<Pass>),
    Leave(Sender<()>),
}
/// What both threads share.
struct Post {
    all: Mutex<Shared>,
    key: Mutex<Option<Key>>,
    looks: AtomicBool,
    listens: AtomicBool,
    /// Another server to try things with.
    other: Option<String>,
}
fn hold<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Post {
    fn at(&self, path: &str, word: &str) -> String {
        format!("{}/park/cats{path}.json?auth={word}", self.other.as_deref().unwrap_or(SERVER))
    }
    fn ask(&self, method: &str, url: &str, headers: &str, body: &str) -> Option<(u32, Json)> {
        let from = clock();
        let a = wire::ask(method, url, headers, body).ok()?;
        if let Some(d) = a.date {
            hold(&self.all).ahead.learn(d, from, clock());
        }
        Some((a.status, Json::parse(&a.text).unwrap_or(Json::Null)))
    }
    /// The word that opens the door, and who you are to the server: a number, and nothing else about you. Each word is good for an hour.
    fn word(&self) -> Result<(String, String), Trouble> {
        let mut key = hold(&self.key);
        if let Some(k) = key.as_ref().filter(|k| k.until > Instant::now()) {
            return Ok((k.word.clone(), k.me.clone()));
        }
        let (new, again) = match &self.other {
            Some(o) => (format!("{o}/v1/accounts:signUp"), format!("{o}/v1/token")),
            None => (format!("https://identitytoolkit.googleapis.com/v1/accounts:signUp?key={KEY}"), format!("https://securetoken.googleapis.com/v1/token?key={KEY}")),
        };
        let mut got = None;
        if let Some(old) = config::ticket() {
            let (status, j) = self.ask("POST", &again, "Content-Type: application/x-www-form-urlencoded", &format!("grant_type=refresh_token&refresh_token={old}")).ok_or(Trouble::Silence)?;
            if status == 200 {
                got = (|| Some((j.text("id_token")?.to_string(), j.text("refresh_token")?.to_string(), j.text("user_id")?.to_string())))();
            } else if status >= 500 {
                return Err(Trouble::Silence);
            }
        }
        if got.is_none() {
            // Never here before, or so long ago that nobody remembers.
            let (status, j) = self.ask("POST", &new, "Content-Type: application/json", "{\"returnSecureToken\":true}").ok_or(Trouble::Silence)?;
            if status != 200 {
                return Err(Trouble::Refused);
            }
            got = (|| Some((j.text("idToken")?.to_string(), j.text("refreshToken")?.to_string(), j.text("localId")?.to_string())))();
        }
        let (word, ticket, me) = got.ok_or(Trouble::Refused)?;
        config::keep_ticket(&ticket);
        hold(&self.all).me = me.bytes().fold(7, |h, b| mix(h, b as u64));
        *key = Some(Key { word: word.clone(), me: me.clone(), until: Instant::now() + Duration::from_secs(50 * 60) });
        Ok((word, me))
    }
    /// The next one has to be new.
    fn forget(&self) {
        *hold(&self.key) = None;
    }
    fn now(&self) -> f64 {
        clock() + hold(&self.all).ahead.by()
    }
    /// Which place it has got.
    fn enter(&self, pass: &Pass) -> Result<&'static str, Trouble> {
        let (word, me) = self.word()?;
        let (status, all) = self.ask("GET", &self.at("", &word), "", "").ok_or(Trouble::Silence)?;
        if status != 200 {
            self.forget();
            return Err(Trouble::Refused);
        }
        let now = self.now();
        let there = |p: &str| all.get(p).filter(|v| **v != Json::Null);
        let own = |p: &&&str| there(p).is_some_and(|v| v.text("uid") == Some(&me));
        let free = |p: &&&str| there(p).is_none_or(|v| v.num("seen").is_none_or(|s| s / 1000.0 < now - SILENT - 1.0));
        // Its own place, if it still has one, or else each that is free: somebody may be quicker.
        let mut places: Vec<&'static str> = PLACES.iter().filter(own).copied().collect();
        if places.is_empty() {
            places.extend(PLACES.iter().filter(free).copied());
        }
        let body = pass.write(&me);
        let mut refused = false;
        for p in &places {
            match self.ask("PUT", &self.at(&format!("/{p}"), &word), "Content-Type: application/json", &body) {
                Some((200, _)) => return Ok(p),
                Some((401 | 403, _)) => refused = true,
                Some(_) => return Err(Trouble::Refused),
                None => return Err(Trouble::Silence),
            }
        }
        // Refused at every free place: that was not somebody else each time.
        if refused && places.len() > 2 {
            return Err(Trouble::Refused);
        }
        Err(Trouble::Full)
    }
    /// It is still there. `Some(false)`: no, somebody else has its place. `None`: nobody answered.
    fn stay(&self, place: &str) -> Option<bool> {
        for again in [false, true] {
            let (word, _) = self.word().ok()?;
            match self.ask("PATCH", &self.at(&format!("/{place}"), &word), "Content-Type: application/json", "{\"seen\":{\".sv\":\"timestamp\"}}")?.0 {
                200 => return Some(true),
                401 | 403 if again => return Some(false),
                401 | 403 => self.forget(),
                _ => return None,
            }
        }
        None
    }
    fn go(&self, place: &str) {
        if let Ok((word, _)) = self.word() {
            self.ask("DELETE", &self.at(&format!("/{place}"), &word), "", "");
        }
    }
    fn listen(&self) {
        let mut wait = 2;
        while self.looks.load(SeqCst) {
            match self.word() {
                Err(t) => hold(&self.all).trouble = Some(t),
                Ok((word, _)) => {
                    let from = clock();
                    let mut fine = false;
                    let begins = |date: Option<f64>| {
                        if let Some(d) = date {
                            hold(&self.all).ahead.learn(d, from, clock());
                        }
                    };
                    let status = wire::listen(&self.at("", &word), begins, |event, data| {
                        match event {
                            "put" | "patch" => {
                                if self.hear(event, data) {
                                    fine = true;
                                }
                            }
                            // The word is too old, or the rules have changed.
                            "auth_revoked" | "cancel" => {
                                self.forget();
                                return false;
                            }
                            _ => {}
                        }
                        self.looks.load(SeqCst)
                    });
                    let mut all = hold(&self.all);
                    all.live = false;
                    if fine {
                        wait = 2;
                    } else {
                        all.trouble = Some(if matches!(status, 401 | 403) { Trouble::Refused } else { Trouble::Silence });
                        drop(all);
                        self.forget();
                    }
                }
            }
            // Not again at once: something is wrong, and it may be the server that has too much to do.
            for _ in 0..wait * 5 {
                if self.looks.load(SeqCst) {
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
            wait = (wait * 2).min(60);
        }
    }
    fn hear(&self, event: &str, data: &str) -> bool {
        let Some(j) = Json::parse(data) else { return false };
        let (Some(path), Some(new)) = (j.text("path"), j.get("data")) else { return false };
        let path: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let mut all = hold(&self.all);
        match new {
            Json::Map(m) if event == "patch" => {
                for (k, v) in m {
                    let mut to = path.clone();
                    to.push(k);
                    all.park.put(&to, v.clone());
                }
            }
            _ => all.park.put(&path, new.clone()),
        }
        all.live = true;
        if matches!(all.trouble, Some(Trouble::Silence | Trouble::Refused)) {
            all.trouble = None;
        }
        true
    }
}

/// What there is to know right now.
#[derive(Clone, Debug, Default)]
pub struct News {
    pub cats: Vec<Visitor>,
    pub live: bool,
    /// The time in the park, in seconds since 1970.
    pub now: f64,
    pub mine: Mine,
    /// Which of the cats is yours.
    pub me: u64,
    pub trouble: Option<Trouble>,
}
pub struct Line {
    post: Arc<Post>,
    asks: Option<Sender<Ask>>,
}
impl Line {
    pub fn new() -> Line {
        let all = Shared { park: Json::Null, live: false, ahead: Ahead(f64::NEG_INFINITY, f64::INFINITY), mine: Mine::Home, me: 0, trouble: None };
        let other = std::env::var("CATIO_PARK").ok().filter(|o| !o.is_empty());
        Line { post: Arc::new(Post { all: Mutex::new(all), key: Mutex::new(None), looks: AtomicBool::new(false), listens: AtomicBool::new(false), other }), asks: None }
    }
    pub fn news(&self) -> News {
        let all = hold(&self.post.all);
        let now = clock() + all.ahead.by();
        let mut cats: BTreeMap<u64, Visitor> = BTreeMap::new();
        for v in PLACES.iter().filter_map(|p| visitor(all.park.get(p)?)).filter(|v| v.seen > now - SILENT && v.since < now + 5.0) {
            // One is one, whatever the list says.
            cats.entry(v.id).or_insert(v);
        }
        News { cats: cats.into_values().collect(), live: all.live, now, mine: all.mine, me: all.me, trouble: all.trouble }
    }
    pub fn mine(&self) -> Mine {
        hold(&self.post.all).mine
    }
    /// Somebody looks, or not any more. Then the line goes down with the next word that comes, half a minute later at most.
    pub fn look(&self, on: bool) {
        self.post.looks.store(on, SeqCst);
        if on && !self.post.listens.swap(true, SeqCst) {
            let post = self.post.clone();
            std::thread::spawn(move || {
                // Asked again in the last moment, it goes on.
                while post.looks.load(SeqCst) {
                    post.listen();
                    post.listens.store(false, SeqCst);
                    if !post.looks.load(SeqCst) || post.listens.swap(true, SeqCst) {
                        break;
                    }
                }
                post.listens.store(false, SeqCst);
            });
        }
    }
    fn send(&mut self, a: Ask) {
        let asks = self.asks.get_or_insert_with(|| {
            let (tx, rx) = channel();
            let post = self.post.clone();
            std::thread::spawn(move || work(&post, &rx));
            tx
        });
        let _ = asks.send(a);
    }
    pub fn enter(&mut self, p: Pass) {
        {
            let mut all = hold(&self.post.all);
            if all.mine != Mine::Home {
                return;
            }
            (all.mine, all.trouble) = (Mine::Asks, None);
        }
        self.send(Ask::Enter(Box::new(p)));
    }
    /// It comes home. `waits`: until the server knows, but not for long.
    pub fn leave(&mut self, waits: bool) {
        let home = std::mem::take(&mut hold(&self.post.all).mine) == Mine::Home;
        // It may be on its way home, and the server does not know yet.
        if home && !(waits && self.asks.is_some()) {
            return;
        }
        let (tx, rx) = channel();
        self.send(Ask::Leave(tx));
        if waits {
            let _ = rx.recv_timeout(Duration::from_secs(3));
        }
    }
}
fn work(post: &Post, asks: &std::sync::mpsc::Receiver<Ask>) {
    // Its place, and when the server has heard of it last.
    let mut place: Option<(&'static str, Instant)> = None;
    loop {
        // Without an answer it asks again sooner.
        let wait = match place {
            Some((_, heard)) if heard.elapsed() > BEAT => Duration::from_secs(8),
            Some(_) => BEAT,
            None => Duration::from_secs(3600),
        };
        match asks.recv_timeout(wait) {
            Ok(Ask::Enter(p)) => {
                let got = post.enter(&p);
                let mut all = hold(&post.all);
                match got {
                    Ok(at) => {
                        place = Some((at, Instant::now()));
                        // Called back in the meantime? Then that is the next thing to do.
                        if all.mine == Mine::Asks {
                            all.mine = Mine::Inside;
                        }
                    }
                    Err(t) => (all.mine, all.trouble) = (Mine::Home, Some(t)),
                }
            }
            Ok(Ask::Leave(done)) => {
                if let Some((at, _)) = place.take() {
                    post.go(at);
                }
                let _ = done.send(());
            }
            Err(RecvTimeoutError::Timeout) => {
                let Some((at, heard)) = place else { continue };
                let lost = match post.stay(at) {
                    Some(true) => {
                        place = Some((at, Instant::now()));
                        None
                    }
                    Some(false) => Some(Trouble::Refused),
                    None if heard.elapsed().as_secs_f64() > SILENT => Some(Trouble::Silence),
                    None => None,
                };
                if lost.is_some() {
                    place = None;
                    let mut all = hold(&post.all);
                    (all.mine, all.trouble) = (Mine::Home, lost);
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pass_is_read_as_it_was_written() {
        let mut wear = BARE;
        wear.wear(1, Some(4));
        wear.paint(4, 0x123456);
        let p = Pass { name: "Mướp \"béo\"".into(), who: breed::find("persian", "white"), shape: 3.4, mop: 0.2, wear, nature: Nature { lazy: 1.0, playful: -1.0, fond: 0.0, nosy: 3.0 / 9.0 }, young: 0.75 };
        let j = Json::parse(&p.write("me").replace("{\".sv\":\"timestamp\"}", "5000")).unwrap();
        let v = visitor(&j).unwrap();
        assert_eq!((v.name, v.who, v.shape, v.mop, v.wear, v.nature, v.young, v.since), (p.name, p.who, p.shape, p.mop, p.wear, p.nature, p.young, 5.0));
        // As much as the rules of the server allow, at most.
        let mut all = BARE;
        (0..3).for_each(|s| all.wear(s, crate::dress::of(s).max_by_key(|i| crate::dress::THINGS[*i].id.len())));
        for who in breed::everyone() {
            let j = Json::parse(&Pass { name: "m".repeat(99), who, wear: all, ..Pass { name: String::new(), who, shape: 4.0, mop: 1.0, wear: all, nature: Nature::default(), young: 1.0 } }.write("me").replace("{\".sv\":\"timestamp\"}", "1")).unwrap();
            let long = |k: &str| j.text(k).unwrap().len();
            assert!(long("name") <= 24 && long("who") <= 40 && long("look") <= 120 && long("nature") <= 24, "{who:?}");
        }
    }
    #[test]
    fn nobody_is_believed() {
        let of = |s: &str| visitor(&Json::parse(s).unwrap());
        assert!(of("{}").is_none() && of("null").is_none() && of("{\"uid\":1}").is_none());
        let v = of(r#"{"uid":"x","since":1,"seen":2,"name":"a\u202eb\nc\u0301                          long","who":"dragon red","look":"NaN 1e30 crown:zz","nature":"99 x"}"#).unwrap();
        assert_eq!((v.name.as_str(), v.who, v.shape, v.mop, v.wear, v.nature.lazy), ("abc", (0, 0), 2.0, 1.0, BARE, 1.0));
    }
    #[test]
    fn the_time_gets_better_with_every_answer() {
        let mut a = Ahead(f64::NEG_INFINITY, f64::INFINITY);
        assert_eq!(a.by(), 0.0);
        // The server is 7.3 seconds ahead.
        for t in [100.1, 101.35, 102.6, 103.85, 105.05] {
            a.learn((t + 7.3f64).floor(), t - 0.05, t + 0.05);
        }
        assert!((a.by() - 7.3).abs() < 0.35, "{a:?}");
        a.learn(1000.0, 50.0, 50.1);
        assert!((a.by() - 950.45).abs() < 0.6);
    }
}
