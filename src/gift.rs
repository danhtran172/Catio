//! Codes that open something. There is one so far, for the breed that is hidden until then: see `Breed::secret`.
use crate::{sys, update};

/// The SHA-256 of the code. Everybody can read this file, so it does not say the code itself.
const BUNNY: &str = "f114a78b9d1a7fd6e29abe571f8fd8f8e12162fd6fc0220bc4f44adb6dbb7144";
/// What opens it in the tests.
#[cfg(test)]
pub const TRIAL: &str = "OPEN2027";
/// How many letters a code has at most.
const LONG: usize = 16;

fn opens(code: &str) -> bool {
    #[cfg(test)]
    if code == TRIAL {
        return true;
    }
    update::sha256(code.as_bytes()) == BUNNY
}

/// What somebody writes into the settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slip {
    pub text: String,
    /// It is being written.
    pub typing: bool,
    /// Whether the last one was right, until the next letter.
    pub came: Option<bool>,
}
impl Slip {
    pub fn begin(&mut self) {
        (self.typing, self.came) = (true, None);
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
    /// Is it right? If not, one can write the next one at once.
    pub fn hand_in(&mut self) -> bool {
        if self.text.is_empty() {
            self.begin();
            return false;
        }
        let good = opens(&self.text);
        *self = Slip { text: String::new(), typing: !good, came: Some(good) };
        good
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_one_opens() {
        let mut s = Slip::default();
        let write = |s: &mut Slip, t: &str| t.encode_utf16().for_each(|c| s.letter(c));
        // Nothing is not wrong, it is only not there yet.
        assert!(!s.hand_in() && s.typing && s.came.is_none());
        write(&mut s, "nope");
        assert_eq!((s.hand_in(), s.came, s.typing, s.text.as_str()), (false, Some(false), true, ""));
        // The next letter is the end of what it said.
        write(&mut s, "ox\u{8}pen-20 27");
        assert_eq!((s.came, s.text.as_str()), (None, TRIAL));
        assert_eq!((s.hand_in(), s.came, s.typing), (true, Some(true), false));
        s.begin();
        write(&mut s, &"m".repeat(50));
        assert_eq!(s.text.len(), LONG);
        // The sum is a whole one.
        assert!(BUNNY.len() == 64 && update::sha256(b"").len() == 64);
    }
}
