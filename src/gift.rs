//! Codes that bring something: the breed that is hidden until then, see `Breed::secret`, or coins. Which codes there are, and what each of them
//! brings, a server of Supabase knows, see `supabase/gift.sql`: a new one works at once, without a new version of Catio. It hears the code and a
//! number that this computer has made up, and nothing else.
use crate::park::json::{quote, Json};
use crate::park::wire;
use crate::{config, sys};
use std::sync::Mutex;

/// The address of the project, and the key that is meant to be read by everybody (`sb_publishable_…`): all one can do with it is to hand in a code.
const SERVER: &str = "https://kexvjuspccuszciacwod.supabase.co";
const KEY: &str = "sb_publishable_6erp9Z_0iWVu7zrR24IYLg_oQ4V8Lvo";
/// What opens it in the tests, where nobody asks a server unless `CATIO_GIFTS` names one on this computer.
#[cfg(test)]
pub const TRIAL: &str = "OPEN2027";
/// How many letters a code has at most, and how many coins it brings at most. The server has the same numbers.
const LONG: usize = 16;
const MUCH: u32 = 10_000;

/// What came of a code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Came {
    /// Nobody knows yet.
    Asking,
    Bunny,
    /// The number of the code, and how many.
    Coins(u64, u32),
    Wrong,
    /// This purse has had its coins.
    Twice,
    /// Others were quicker.
    Gone,
    /// Its time is over.
    Late,
    /// This version does not know what it brings.
    Newer,
    /// Too many wrong ones within the hour.
    Slow,
    /// Nobody answers.
    Silent,
    /// Somebody does, but makes no sense.
    Broken,
}
impl Came {
    pub fn good(self) -> bool {
        matches!(self, Came::Bunny | Came::Coins(..))
    }
    /// The same code may still be right later.
    fn again(self) -> bool {
        matches!(self, Came::Slow | Came::Silent | Came::Broken)
    }
}

/// What has been answered, and nobody has looked at yet: the code, and what it brings.
static DESK: Mutex<Vec<(String, Came)>> = Mutex::new(vec![]);
/// Hand it in. The answer comes to `answers`.
pub fn ask(code: String) {
    std::thread::spawn(move || {
        let came = tell(&code);
        DESK.lock().unwrap_or_else(|e| e.into_inner()).push((code, came));
    });
}
pub fn answers() -> Vec<(String, Came)> {
    std::mem::take(&mut *DESK.lock().unwrap_or_else(|e| e.into_inner()))
}
fn tell(code: &str) -> Came {
    #[cfg(test)]
    let (server, key) = (std::env::var("CATIO_GIFTS").unwrap_or_default(), "trial");
    #[cfg(not(test))]
    let (server, key) = (SERVER.to_string(), KEY);
    #[cfg(test)]
    if server.is_empty() {
        return if code == TRIAL { Came::Bunny } else { Came::Wrong };
    }
    let body = format!("{{\"p_code\":{},\"p_machine\":{},\"p_knows\":[\"bunny\",\"coins\"]}}", quote(code), quote(&config::machine()));
    match wire::ask("POST", &format!("{server}/rest/v1/rpc/redeem"), &format!("apikey: {key}\r\nContent-Type: application/json"), &body) {
        Ok(a) if a.status == 200 => read(&a.text),
        Ok(_) => Came::Broken,
        Err(_) => Came::Silent,
    }
}
/// What `redeem` on the server says.
fn read(json: &str) -> Came {
    let Some(j) = Json::parse(json) else { return Came::Broken };
    match (j.text("is"), j.text("kind")) {
        (Some("yes"), Some("bunny")) => Came::Bunny,
        (Some("yes"), Some("coins")) => match (j.num("id"), j.num("coins")) {
            (Some(id), Some(n)) if id >= 1.0 && n >= 1.0 => Came::Coins(id as u64, (n as u32).min(MUCH)),
            _ => Came::Broken,
        },
        (Some("yes" | "newer"), _) => Came::Newer,
        (Some("wrong"), _) => Came::Wrong,
        (Some("gone"), _) => Came::Gone,
        (Some("late"), _) => Came::Late,
        (Some("slow"), _) => Came::Slow,
        _ => Came::Broken,
    }
}

/// What somebody writes into the settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slip {
    pub text: String,
    /// It is being written.
    pub typing: bool,
    /// What came of the last one, until the next letter.
    pub came: Option<Came>,
}
impl Slip {
    pub fn begin(&mut self) {
        if self.came != Some(Came::Asking) {
            (self.typing, self.came) = (true, None);
        }
    }
    /// A letter from the keyboard, as Windows sends it: one back and Ctrl+V come that way, too.
    pub fn letter(&mut self, c: u16) {
        self.came = None;
        match c {
            0x08 => _ = self.text.pop(),
            0x16 => self.put(&sys::copied()),
            _ => self.put(&String::from_utf16_lossy(&[c])),
        }
    }
    /// Small or capital is the same, and what cannot be in a code is left out.
    fn put(&mut self, s: &str) {
        let left = LONG.saturating_sub(self.text.chars().count());
        self.text.extend(s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_uppercase).take(left));
    }
    /// Is there something to hand in? From then on it waits for the answer.
    pub fn hand_in(&mut self) -> bool {
        if self.text.is_empty() {
            self.begin();
        }
        if self.text.is_empty() || self.came == Some(Came::Asking) {
            return false;
        }
        (self.typing, self.came) = (false, Some(Came::Asking));
        true
    }
    /// The answer to this code, if it is still the one here. After a wrong one one can write the next at once.
    pub fn hear(&mut self, code: &str, came: Came) {
        if self.came == Some(Came::Asking) && self.text == code {
            let text = if came.again() { std::mem::take(&mut self.text) } else { String::new() };
            *self = Slip { text, typing: came == Came::Wrong, came: Some(came) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_there_is_handed_in_and_only_once() {
        let mut s = Slip::default();
        let write = |s: &mut Slip, t: &str| t.encode_utf16().for_each(|c| s.letter(c));
        // Nothing is not wrong, it is only not there yet.
        assert!(!s.hand_in() && s.typing && s.came.is_none());
        write(&mut s, "nope");
        assert!(s.hand_in() && !s.typing && s.came == Some(Came::Asking));
        // While somebody thinks about it nothing changes.
        s.begin();
        assert!(!s.hand_in() && !s.typing && s.text == "NOPE");
        s.hear("ANOTHER", Came::Bunny);
        assert_eq!(s.came, Some(Came::Asking));
        s.hear("NOPE", Came::Wrong);
        assert_eq!((s.came, s.typing, s.text.as_str()), (Some(Came::Wrong), true, ""));
        // The next letter is the end of what it said.
        write(&mut s, "ox\u{8}pen-20 27");
        assert_eq!((s.came, s.text.as_str()), (None, TRIAL));
        // Without an answer the code stays, for another try.
        assert!(s.hand_in());
        s.hear(TRIAL, Came::Silent);
        assert_eq!((s.came, s.typing, s.text.as_str()), (Some(Came::Silent), false, TRIAL));
        assert!(s.hand_in());
        s.hear(TRIAL, Came::Bunny);
        assert_eq!(s, Slip { came: Some(Came::Bunny), ..Slip::default() });
        s.begin();
        write(&mut s, &"m".repeat(50));
        assert_eq!(s.text.len(), LONG);
    }
    #[test]
    fn it_understands_the_server() {
        for (says, came) in [
            (r#"{"is":"yes","id":7,"kind":"bunny","coins":0}"#, Came::Bunny),
            (r#"{"is": "yes", "id": 8, "kind": "coins", "coins": 50}"#, Came::Coins(8, 50)),
            (r#"{"is":"yes","id":8,"kind":"coins","coins":4e9}"#, Came::Coins(8, MUCH)),
            (r#"{"is":"yes","id":8,"kind":"coins","coins":-5}"#, Came::Broken),
            (r#"{"is":"yes","kind":"coins","coins":5}"#, Came::Broken),
            (r#"{"is":"yes","id":9,"kind":"hat"}"#, Came::Newer),
            (r#"{"is":"newer"}"#, Came::Newer),
            (r#"{"is":"wrong"}"#, Came::Wrong),
            (r#"{"is":"gone"}"#, Came::Gone),
            (r#"{"is":"late"}"#, Came::Late),
            (r#"{"is":"slow"}"#, Came::Slow),
            ("<html>", Came::Broken),
            ("null", Came::Broken),
        ] {
            assert_eq!(read(says), came, "{says}");
        }
        // Never the secret key.
        assert!(SERVER.starts_with("https://") && !SERVER.ends_with('/') && KEY.starts_with("sb_publishable_"));
    }
    /// With the real thing behind it: `node tools/gifts.mjs` says how to start it.
    #[test]
    #[ignore = "it needs a server on this computer"]
    fn the_server_gives_what_it_should() {
        assert!(std::env::var("CATIO_GIFTS").is_ok_and(|s| s.starts_with("http://127.0.0.1")) && std::env::var_os("CATIO_HOME").is_some());
        let m = config::machine();
        assert!(m.len() == 36 && m == config::machine());
        assert!(matches!(tell("FIFTY"), Came::Coins(_, 50)));
        assert_eq!(tell("FIFTY"), tell("FIFTY"));
        assert_eq!([TRIAL, "NOBODY", "TAKEN", "LASTYEAR", "HATS"].map(tell), [Came::Bunny, Came::Wrong, Came::Gone, Came::Late, Came::Newer]);
    }
}
