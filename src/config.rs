//! What the user chose, one `name = value` a line. A line that makes no sense is passed over.
use crate::breed;
use crate::life::Mood;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Vi,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub breed: usize,
    /// Height of the cat in units of the interface.
    pub size: u32,
    pub right: bool,
    pub mood: Mood,
    pub hunts: bool,
    /// Now and then somebody drops by.
    pub guests: bool,
    /// `None` is the language of Windows.
    pub lang: Option<Lang>,
    /// The window with the breeds has been shown once.
    pub met: bool,
}
pub const SIZES: [u32; 3] = [32, 40, 54];

impl Default for Config {
    fn default() -> Config {
        Config { breed: 0, size: SIZES[1], right: true, mood: Mood::Normal, hunts: true, guests: true, lang: None, met: false }
    }
}

pub fn dir() -> PathBuf {
    match std::env::var_os("PURRCH_HOME") {
        Some(p) => p.into(),
        None => std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("Purrch"),
    }
}

const MOODS: [(&str, Mood); 3] = [("calm", Mood::Calm), ("normal", Mood::Normal), ("lively", Mood::Lively)];

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())) {
            match k {
                "breed" => c.breed = breed::find(v),
                "size" => c.size = v.parse().map_or(c.size, |n: u32| n.clamp(24, 160)),
                "corner" => c.right = v != "left",
                "mood" => c.mood = MOODS.iter().find(|m| m.0 == v).map_or(c.mood, |m| m.1),
                "hunts" => c.hunts = v != "no",
                "visitors" => c.guests = v != "no",
                "language" => c.lang = [("en", Lang::En), ("vi", Lang::Vi)].iter().find(|l| l.0 == v).map(|l| l.1),
                "met" => c.met = v == "yes",
                _ => {}
            }
        }
        c
    }
    pub fn write(&self) -> String {
        let yes = |b| if b { "yes" } else { "no" };
        format!(
            "breed = {}\nsize = {}\ncorner = {}\nmood = {}\nhunts = {}\nvisitors = {}\nlanguage = {}\nmet = {}\n",
            breed::BREEDS[self.breed].id,
            self.size,
            if self.right { "right" } else { "left" },
            MOODS.iter().find(|m| m.1 == self.mood).map_or("normal", |m| m.0),
            yes(self.hunts),
            yes(self.guests),
            self.lang.map_or("auto", |l| if l == Lang::Vi { "vi" } else { "en" }),
            yes(self.met)
        )
    }
    pub fn load() -> Config {
        std::fs::read_to_string(dir().join("settings.txt")).map_or_else(|_| Config::default(), |t| Config::parse(&t))
    }
    pub fn save(&self) {
        let _ = std::fs::create_dir_all(dir());
        let (file, new) = (dir().join("settings.txt"), dir().join("settings.new"));
        if std::fs::write(&new, self.write()).is_ok() {
            let _ = std::fs::rename(new, file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read() {
        let c = Config { breed: 4, size: 54, right: false, mood: Mood::Lively, hunts: false, guests: false, lang: Some(Lang::Vi), met: true };
        assert_eq!(Config::parse(&c.write()), c);
        assert_eq!(Config::parse(&Config::default().write()), Config::default());
    }
    #[test]
    fn nonsense_is_passed_over() {
        assert_eq!(Config::parse("size = huge\nbreed = dragon\n???\nmood=angry"), Config::default());
        assert_eq!(Config::parse("size = 9999").size, 160);
    }
}
