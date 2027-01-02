//! What the user chose, one `name = value` a line. A line that makes no sense is passed over.
use crate::breed;
use crate::decor::Decor;
use crate::dress::{Outfit, BARE};
use crate::figure::Figure;
use crate::mind::Mind;
use crate::purse::{self, Purse};
use crate::sys;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Vi,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// What you call it. Nothing: it has no name yet.
    pub name: String,
    pub breed: usize,
    /// Which of its coats.
    pub coat: usize,
    pub right: bool,
    /// What it is built like.
    pub figure: Figure,
    /// A cushion in its corner while it is near.
    pub nest: bool,
    /// You look after it. If not, it only lives here: nothing changes for it, and there is no food, no clothes and no coins.
    pub care: bool,
    /// Vietnamese until you choose another, whatever Windows speaks.
    pub lang: Lang,
    /// The window with the breeds has been shown once.
    pub met: bool,
    /// You have entered the code for the breed that is hidden.
    pub bunny: bool,
    /// What it has on, and the colours of all its clothes.
    pub wear: Outfit,
}
/// Height of a grown cat in units of the interface. There is only this one.
pub const SIZE: f32 = 72.0;

impl Default for Config {
    fn default() -> Config {
        Config {
            name: String::new(),
            breed: 0,
            coat: 0,
            right: true,
            figure: Figure::Free,
            nest: true,
            care: true,
            lang: Lang::Vi,
            met: false,
            bunny: false,
            wear: BARE,
        }
    }
}

static TEST: AtomicBool = AtomicBool::new(false);
/// Started to try things out: nothing at the stove runs out, and it keeps away from the cat that is yours.
pub fn testing() -> bool {
    TEST.load(Relaxed)
}
/// From now on it is a test. The first time it takes over your settings, but lives in the other corner.
pub fn test() {
    let yours = Config::load();
    TEST.store(true, Relaxed);
    if !dir().join("settings.txt").exists() {
        Config { name: "Test".into(), right: !yours.right, met: true, ..yours }.save();
    }
}

pub fn dir() -> PathBuf {
    let home = match std::env::var_os("CATIO_HOME") {
        Some(p) => p.into(),
        None => std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("Catio"),
    };
    if testing() { home.join("test") } else { home }
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        let mut who = ("", "");
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            match k {
                "name" => c.name = v.into(),
                "breed" => who.0 = v,
                "coat" => who.1 = v,
                "corner" => c.right = v != "left",
                "figure" => c.figure = Figure::of(v).unwrap_or_default(),
                "cushion" => c.nest = v != "no",
                "care" => c.care = v != "no",
                "language" => c.lang = if v == "en" { Lang::En } else { Lang::Vi },
                "met" => c.met = v == "yes",
                "opened" => c.bunny = v == "rabbit",
                "colours" => v.split_whitespace().for_each(|w| c.wear.read(w, false)),
                "wears" => v.split_whitespace().for_each(|w| c.wear.read(w, true)),
                _ => {}
            }
        }
        (c.breed, c.coat) = breed::find(who.0, who.1);
        // Whoever had it before it was hidden keeps it.
        c.bunny |= breed::BREEDS[c.breed].secret();
        c
    }
    pub fn who(&self) -> breed::Who {
        (self.breed, self.coat)
    }
    /// What it has on right now. The clothes of a cat that you do not look after stay in the wardrobe.
    pub fn on(&self) -> Outfit {
        if self.care { self.wear } else { BARE }
    }
    pub fn write(&self) -> String {
        let yes = |b| if b { "yes" } else { "no" };
        format!(
            "name = {}\nbreed = {}\ncoat = {}\ncorner = {}\nfigure = {}\ncushion = {}\ncare = {}\nlanguage = {}\nmet = {}\ncolours = {}\nwears = {}\n{}",
            self.name,
            breed::BREEDS[self.breed].id,
            breed::of(self.who()).id,
            if self.right { "right" } else { "left" },
            self.figure.id(),
            yes(self.nest),
            yes(self.care),
            if self.lang == Lang::Vi { "vi" } else { "en" },
            yes(self.met),
            self.wear.write_dyes(),
            self.wear.write(),
            // Who has not opened anything is not told that there is something.
            if self.bunny { "opened = rabbit\n" } else { "" }
        )
    }
    pub fn load() -> Config {
        std::fs::read_to_string(dir().join("settings.txt")).map_or_else(|_| Config::default(), |t| Config::parse(&t))
    }
    pub fn save(&self) {
        put("settings", &self.write());
    }
}
/// Written next to the old file first, so that there is always a whole one.
fn put(name: &str, text: &str) {
    let _ = std::fs::create_dir_all(dir());
    let (file, new) = (dir().join(format!("{name}.txt")), dir().join(format!("{name}.new")));
    if std::fs::write(&new, text).is_ok() {
        let _ = std::fs::rename(new, file);
    }
}
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
/// What it remembers. It is a file of its own: the settings are yours, this is the cat's.
pub fn mind() -> Option<Mind> {
    std::fs::read_to_string(dir().join("mind.txt")).ok().and_then(|t| Mind::parse(&t))
}
pub fn keep_mind(m: &Mind) {
    put("mind", &m.write(now()));
}

/// How it is, what lies about, and what is in the kitchen: `name = value` lines, each for whoever knows it.
pub fn care() -> String {
    std::fs::read_to_string(dir().join("care.txt")).unwrap_or_default()
}
const KEPT: windows::core::PCWSTR = windows::core::w!("purse");
/// The folder everybody has, and no trial.
fn at_home() -> bool {
    let usual = std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Catio"));
    !cfg!(test) && !testing() && usual.is_some_and(|p| p == dir())
}
/// This computer and this folder: a purse from anywhere else is somebody else's.
fn here() -> String {
    format!("{} {}", sys::machine(), dir().display()).to_lowercase()
}

/// The coins and what you bought are yours, whichever cat you have. `on` is what this one wears, `d` what stands in the room, and so many seconds it has been with you.
/// However that came there, nobody takes it away again, as long as all of it together can be: see `Purse::caught`.
pub fn purse(on: &Outfit, d: &Decor, with_you: f64) -> Purse {
    let file = |name: &str| std::fs::read_to_string(dir().join(name)).unwrap_or_default();
    let kept = if at_home() { sys::kept(KEPT) } else { file("purse-kept.txt") };
    let (mut p, news, old) = Purse::open(&file("purse.txt"), &kept, now(), with_you, &here());
    if (old && p.keeps(on) | p.stands(d)) | p.counts(with_you.min(now().saturating_sub(purse::BORN) as f64)) | news {
        keep_purse(&p);
    }
    p.watch();
    p
}
pub fn keep_purse(p: &Purse) {
    let text = p.sealed(now(), &here());
    put("purse", &text);
    // Once more where nobody comes across it.
    if at_home() { sys::keep(KEPT, &text) } else { put("purse-kept", &text) }
}
pub fn keep_care(text: &str) {
    put("care", text);
}
/// What the park knows you by again. See `park::line`.
pub fn ticket() -> Option<String> {
    let t = std::fs::read_to_string(dir().join("park.txt")).ok()?;
    let t = t.trim();
    (!t.is_empty() && t.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_.~".contains(&c))).then(|| t.into())
}
pub fn keep_ticket(t: &str) {
    put("park", t);
}
/// What the server of the codes knows this computer by: a number out of nowhere, made when there is something to ask. See `gift`.
pub fn machine() -> String {
    let fine = |t: &str| t.len() == 36 && t.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-');
    if let Some(t) = std::fs::read_to_string(dir().join("gift.txt")).ok().map(|t| t.trim().to_string()).filter(|t| fine(t)) {
        return t;
    }
    let new = unsafe { windows::Win32::System::Com::CoCreateGuid() }.map_or(String::new(), |g| format!("{g:?}").to_lowercase());
    put("gift", &new);
    new
}
/// What you have been shown. See `guide`.
pub fn lessons() -> String {
    std::fs::read_to_string(dir().join("guide.txt")).unwrap_or_default()
}
pub fn keep_lessons(text: &str) {
    put("guide", text);
}
/// The newest version you have been told about. See `update`.
pub fn told() -> String {
    std::fs::read_to_string(dir().join("update.txt")).unwrap_or_default()
}
pub fn keep_told(v: &str) {
    put("update", v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read() {
        let mut wear = BARE;
        wear.wear(1, Some(4));
        wear.paint(4, 0x123456);
        wear.paint(8, 0x654321);
        let c = Config {
            name: "Mướp = Vàng".into(),
            breed: 4,
            coat: 2,
            right: false,
            figure: Figure::Long,
            nest: false,
            care: false,
            lang: Lang::En,
            met: true,
            bunny: true,
            wear,
        };
        assert_eq!(Config::parse(&c.write()), c);
        assert!(!Config::default().write().contains("rabbit"));
        // From before it was hidden.
        assert!(Config::parse("breed = rabbit\ncoat = dutch").bunny && !Config::parse("breed = moggy").bunny);
        assert_eq!(Config::parse(&Config::default().write()), Config::default());
    }
    #[test]
    fn nonsense_is_passed_over() {
        assert_eq!(Config::parse("breed = dragon\n???\nfigure=angry"), Config::default());
        // From before it had a figure instead of a temper.
        assert_eq!(Config::parse("mood = lively"), Config::default());
        // From before Vietnamese was the default, when it could follow Windows.
        assert_eq!(Config::parse("language = auto").lang, Lang::Vi);
        // From before there was only one size.
        assert_eq!(Config::parse("size = 32"), Config::default());
        // From before it always hunted, hid and had visitors, when it could follow Smooth.
        assert_eq!(Config::parse("hunts = no\nvisitors = no\nhides = no\nfollow = yes"), Config::default());
        // From before there were coats.
        assert_eq!(Config::parse("breed = calico").who(), breed::find("moggy", "calico"));
    }
}
