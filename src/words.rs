//! What is written over the head of the cat.

/// In English and in Vietnamese. It says the one of the language you chose.
pub const WORDS: [(&str, &str); 25] = [
    ("MEOW!", "MEO!"),
    ("Meow?", "Méo?"),
    ("Meow~", "Meo~"),
    ("Mrrow!", "Ngoao!"),
    ("HSSS!", "KHÈ!"),
    ("Achoo!", "Hắt xì!"),
    ("Ek ek ek", "Ek ek ek"),
    ("Hic!", "Hức!"),
    ("?", "?"),
    ("?!", "?!"),
    ("Hmph!", "Hứ!"),
    ("Meow meow~", "Meo mèo meo~"),
    ("Pleease?", "Nhaaa?"),
    ("Brrr!", "Brrr!"),
    ("Take a break!", "Nghỉ tí đi!"),
    ("Huh?", "Hở?"),
    ("Happy happy happy", "Vui vui vui"),
    ("O I I A I O", "O I I A I O"),
    // These two go on for a while. See `Cat::hum`.
    ("Purrr~", "Rừ rừ~"),
    ("Crunch crunch", "Nhoàm nhoàm"),
    ("Yaaawn~", "Oáp~"),
    ("Yummy~", "Thèm~"),
    ("Hack! Hack!", "Khặc khặc!"),
    ("Aaaah~", "Aaaa~"),
    ("Loading...", "Đang tải..."),
];
pub const SING: usize = 11;
pub const PURR: usize = 18;
pub const CRUNCH: usize = 19;
pub const YAWN: usize = 20;
pub const YUMMY: usize = 21;
pub const HACK: usize = 22;
pub const AAAH: usize = 23;
pub const LOADING: usize = 24;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_where_they_should_be() {
        assert_eq!([SING, PURR, CRUNCH, YAWN].map(|w| WORDS[w].0), ["Meow meow~", "Purrr~", "Crunch crunch", "Yaaawn~"]);
        assert_eq!([YUMMY, HACK, AAAH, LOADING].map(|w| WORDS[w].0), ["Yummy~", "Hack! Hack!", "Aaaah~", "Loading..."]);
        assert!(WORDS.iter().all(|w| !w.0.is_empty() && !w.1.is_empty()));
    }
}
