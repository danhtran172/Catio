//! What is over the head of the cat. It cannot talk: it makes a noise a cat makes, or a little picture says what it means.
//! Never both in one bubble. Which of the two may change from one bubble to the next.
use crate::toys::Toy;

/// What is on the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// Hungry, whatever for: any fish, for it never says which food it would like.
    Fish,
    /// Thirsty: a drop of water.
    Drop,
    Toy(Toy),
    /// The fish, or the drop, crossed out: it does not take any.
    Full,
    Wet,
    /// And with a tick: it has had enough, and asks for no more.
    Fed,
    Quenched,
    Heart,
    Star,
    Anger,
    /// Something frightened it, and something puzzles it.
    Alarm,
    Puzzle,
    Snow,
    /// Time for a break.
    Cup,
    /// It thinks. It will take a while.
    Wheel,
    Coin,
}
use Sign::*;

/// What is in one bubble: one or the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// In English and in Vietnamese.
    Noise(&'static str, &'static str),
    Picture(Sign),
}
use Word::*;

pub const WORDS: [Word; 46] = [
    Noise("Meow!", "Meo!"),
    Noise("Meow?", "Méo?"),
    Noise("Meow~", "Meo~"),
    Noise("Mrrow!", "Ngoao!"),
    Noise("Hsss!", "Khè!"),
    Noise("Achoo!", "Hắt xì!"),
    Noise("Ek ek ek", "Ek ek ek"),
    Noise("Hic!", "Híc!"),
    Picture(Puzzle),
    Picture(Alarm),
    Noise("Hmph!", "Hứ!"),
    Noise("Meow meow~", "Meo mèo meo~"),
    Picture(Heart),
    Noise("Brrr!", "Brrr!"),
    Picture(Cup),
    Picture(Puzzle),
    Picture(Star),
    Noise("O I I A I O", "O I I A I O"),
    // These two go on for a while. See `Cat::hum`.
    Noise("Purrr~", "Rừ rừ~"),
    Noise("Nom nom", "Nhoàm nhoàm"),
    Noise("Yaaawn~", "Oáp~"),
    Picture(Heart),
    Noise("Hhk! Hhk!", "Khẹc khẹc!"),
    Noise("Aaaah~", "Aaaa~"),
    Picture(Wheel),
    Picture(Fish),
    Picture(Drop),
    Picture(Heart),
    Picture(Full),
    // It would like to play with one of these.
    Picture(Toy(Toy::Yarn)),
    Picture(Toy(Toy::Feather)),
    Picture(Toy(Toy::Laser)),
    Picture(Toy(Toy::Mouse)),
    // Look what it has for you.
    Picture(Coin),
    Picture(Wet),
    Picture(Fed),
    Picture(Quenched),
    Noise("Mew!", "Mew!"),
    Noise("Mew~", "Mew~"),
    Noise("Mrrp!", "Mrrp!"),
    Noise("Grrr...", "Grừ..."),
    Noise("Mrow!", "Ngao!"),
    Noise("Mrr?", "Mrr?"),
    Picture(Anger),
    Picture(Snow),
    // Only a rabbit does this, with its hind feet.
    Noise("Thump thump!", "Thịch thịch!"),
];
/// The same from one that looks like a rabbit: it does not meow. It honks, it squeaks, it sniffs, and when it is happy its teeth click.
pub fn said(word: usize, hare: bool) -> Word {
    if !hare {
        return WORDS[word];
    }
    match word {
        0 => Noise("Honk!", "Ụt!"),
        1 => Noise("Honk?", "Ụt?"),
        2 => Noise("Honk~", "Ụt ụt~"),
        3 => Noise("Oink!", "Ục!"),
        4 => Noise("Pfff!", "Phì!"),
        6 => Noise("Sniff sniff", "Khịt khịt"),
        SING => Noise("Honk honk~", "Ụt ù ụt~"),
        PURR => Noise("Click click~", "Lách tách~"),
        CRUNCH => Noise("Munch munch", "Rộp rộp"),
        MEW => Noise("Squeak!", "Chít!"),
        MEW_SOFT => Noise("Squeak~", "Chít~"),
        MRRP => Noise("Honk honk!", "Ụt ụt!"),
        GRR => Noise("Grunt...", "Gừ..."),
        MROW => Noise("Eeek!", "Éc!"),
        MRR => Noise("Sniff?", "Khịt?"),
        _ => WORDS[word],
    }
}
pub const SING: usize = 11;
pub const PURR: usize = 18;
pub const CRUNCH: usize = 19;
pub const YAWN: usize = 20;
pub const YUMMY: usize = 21;
pub const HACK: usize = 22;
pub const AAAH: usize = 23;
pub const LOADING: usize = 24;
pub const HUNGRY: usize = 25;
pub const THIRSTY: usize = 26;
pub const TASTY: usize = 27;
pub const NO_MORE: usize = 28;
pub const TOYS: usize = 29;
pub const COIN: usize = 33;
pub const NO_WATER: usize = 34;
pub const FED: usize = 35;
pub const QUENCHED: usize = 36;
pub const MEW: usize = 37;
pub const MEW_SOFT: usize = 38;
pub const MRRP: usize = 39;
pub const GRR: usize = 40;
pub const MROW: usize = 41;
pub const MRR: usize = 42;
pub const ANGRY: usize = 43;
pub const COLD: usize = 44;
pub const THUMP: usize = 45;
/// What it calls, and how often which.
pub const CALLS: [(usize, f32); 7] = [(0, 2.0), (1, 1.0), (2, 1.5), (3, 0.6), (MEW, 2.0), (MEW_SOFT, 1.5), (MRRP, 0.8)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_where_they_should_be() {
        assert_eq!([SING, PURR, HACK, YAWN].map(|w| WORDS[w]), [Noise("Meow meow~", "Meo mèo meo~"), Noise("Purrr~", "Rừ rừ~"), Noise("Hhk! Hhk!", "Khẹc khẹc!"), Noise("Yaaawn~", "Oáp~")]);
        assert_eq!([MEW, MEW_SOFT, MRRP, GRR, MROW, MRR].map(|w| if let Noise(en, _) = WORDS[w] { en } else { "" }), ["Mew!", "Mew~", "Mrrp!", "Grrr...", "Mrow!", "Mrr?"]);
        assert_eq!((WORDS[CRUNCH], WORDS[ANGRY], WORDS[COLD]), (Noise("Nom nom", "Nhoàm nhoàm"), Picture(Anger), Picture(Snow)));
        assert!(CALLS.iter().all(|c| matches!(WORDS[c.0], Noise(..))));
        assert_eq!([HUNGRY, THIRSTY, NO_MORE, LOADING, COIN].map(|w| WORDS[w]), [Fish, Drop, Full, Wheel, Coin].map(Picture));
        assert_eq!([NO_WATER, FED, QUENCHED].map(|w| WORDS[w]), [Wet, Fed, Quenched].map(Picture));
        assert!([Toy::Yarn, Toy::Feather, Toy::Laser, Toy::Mouse].iter().all(|t| WORDS[TOYS + *t as usize] == Picture(Sign::Toy(*t))));
        assert!(WORDS.iter().all(|w| !matches!(w, Noise("", _) | Noise(_, ""))));
    }
    /// Whatever a cat has a noise for the rabbit has one for too, and the pictures are the same. But nothing that only a cat says.
    #[test]
    fn a_rabbit_does_not_meow() {
        for (i, w) in WORDS.iter().enumerate() {
            match (said(i, true), w) {
                (Noise(en, vi), Noise(..)) => {
                    let all = format!("{en} {vi}").to_lowercase();
                    assert!(!["me", "mè", "mé", "mrr", "mro", "ngao", "ngoao", "purr", "rừ", "khè", "ek ek"].iter().any(|c| all.contains(c)), "{all}");
                }
                (it, w) => assert_eq!(it, *w),
            }
            assert_eq!(said(i, false), *w);
        }
        assert_eq!(WORDS[THUMP], Noise("Thump thump!", "Thịch thịch!"));
    }
    /// It is a cat. Nothing but what a cat can say.
    #[test]
    fn it_makes_noises_and_no_words() {
        let noises = [
            "meo", "mèo", "méo", "ngoao", "khè", "khẹc", "rừ", "ek", "o", "i", "a", "meow", "mrrow", "hsss", "purrr", "hhk", "mew", "mrrp", "mrr", "mrow", "ngao", "grrr", "grừ", "achoo", "hắt",
            "xì", "hic", "híc", "hmph", "hứ", "brrr", "nom", "nhoàm", "yaaawn", "oáp", "aaaah", "aaaa", "thump", "thịch",
        ];
        let made = WORDS.iter().filter_map(|w| if let Noise(en, vi) = w { Some([*en, *vi]) } else { None });
        for w in made.flatten().flat_map(|w| w.split_whitespace()) {
            let w = w.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
            assert!(noises.contains(&w.as_str()), "{w}");
        }
    }
}
