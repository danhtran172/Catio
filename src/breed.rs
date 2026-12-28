//! The breeds. All of them share one skeleton, so each can do everything the others can.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Coat {
    Plain,
    Tabby,
    Spots,
    /// Patches of two colours on white.
    Calico,
    /// White bib, socks and muzzle.
    Tuxedo,
    /// Dark face, ears, legs and tail.
    Points,
    /// No fur, but folds.
    Bare,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ears {
    Up,
    Folded,
    Large,
    /// With a brush at the tip.
    Tufted,
}

#[derive(Clone, Copy, Debug)]
pub struct Breed {
    /// What the settings file calls it.
    pub id: &'static str,
    pub en: &'static str,
    pub vi: &'static str,
    pub base: u32,
    /// Stripes, spots, points or the second patch.
    pub mark: u32,
    /// Muzzle, bib and paws.
    pub light: u32,
    pub eye: u32,
    pub ear: u32,
    pub coat: Coat,
    pub ears: Ears,
    /// Length of the legs, thickness of tail, cheeks and body; 1 is the black cat.
    pub legs: f32,
    pub tail: f32,
    pub cheeks: f32,
    pub body: f32,
    /// How ragged the outline is.
    pub fluff: f32,
}

const CAT: Breed = Breed {
    id: "",
    en: "",
    vi: "",
    base: 0x17161a,
    mark: 0x17161a,
    light: 0x17161a,
    eye: 0xe9b53a,
    ear: 0x2c2a30,
    coat: Coat::Plain,
    ears: Ears::Up,
    legs: 1.0,
    tail: 1.0,
    cheeks: 1.0,
    body: 1.0,
    fluff: 0.35,
};

pub const BREEDS: [Breed; 12] = [
    Breed { id: "black", en: "Black cat", vi: "Mèo mun", ..CAT },
    Breed { id: "orange", en: "Orange tabby", vi: "Mèo cam", base: 0xf2913a, mark: 0xd2691e, light: 0xffd9a8, eye: 0xfff0d8, ear: 0xf7b9a0, coat: Coat::Tabby, body: 1.07, cheeks: 1.05, ..CAT },
    Breed { id: "tuxedo", en: "Tuxedo", vi: "Mèo bò sữa", base: 0x1d1c21, light: 0xfbfaf7, eye: 0x9bbf4a, ear: 0x6b5058, coat: Coat::Tuxedo, ..CAT },
    Breed { id: "calico", en: "Calico", vi: "Mèo tam thể", base: 0xf8f3ea, mark: 0xec9140, light: 0x2a262b, eye: 0xd99a2b, ear: 0xf6bfb4, coat: Coat::Calico, ..CAT },
    Breed {
        id: "siamese",
        en: "Siamese",
        vi: "Mèo Xiêm",
        base: 0xf1e3cd,
        mark: 0x4b382f,
        light: 0xf1e3cd,
        eye: 0x4f9fdc,
        ear: 0x6d5145,
        coat: Coat::Points,
        ears: Ears::Large,
        tail: 0.8,
        cheeks: 0.9,
        body: 0.9,
        legs: 1.08,
        fluff: 0.2,
    },
    Breed {
        id: "british",
        en: "British Shorthair",
        vi: "Mèo Anh lông ngắn",
        base: 0x8693a3,
        mark: 0x8693a3,
        light: 0x98a4b3,
        eye: 0xe59a2f,
        ear: 0xb9a4ab,
        cheeks: 1.16,
        body: 1.14,
        tail: 1.25,
        legs: 0.92,
        fluff: 0.5,
        ..CAT
    },
    Breed {
        id: "fold",
        en: "Scottish Fold",
        vi: "Mèo tai cụp",
        base: 0xd9c4a5,
        mark: 0xb99b75,
        light: 0xf7ecd9,
        eye: 0xc98a2c,
        ear: 0xc9a98a,
        coat: Coat::Tabby,
        ears: Ears::Folded,
        cheeks: 1.13,
        body: 1.08,
        tail: 1.15,
        fluff: 0.45,
        ..CAT
    },
    Breed {
        id: "munchkin",
        en: "Munchkin",
        vi: "Mèo chân ngắn",
        base: 0xb58a62,
        mark: 0x7c573a,
        light: 0xfdf6ea,
        eye: 0x86aa45,
        ear: 0xe9b9a4,
        coat: Coat::Tabby,
        legs: 0.12,
        cheeks: 1.06,
        body: 1.03,
        ..CAT
    },
    Breed {
        id: "persian",
        en: "Persian",
        vi: "Mèo Ba Tư",
        base: 0xf3ebdf,
        mark: 0xf3ebdf,
        light: 0xfdfaf5,
        eye: 0x58a6d8,
        ear: 0xf4c9c0,
        cheeks: 1.16,
        body: 1.13,
        tail: 2.1,
        legs: 0.86,
        fluff: 1.5,
        ..CAT
    },
    Breed {
        id: "mainecoon",
        en: "Maine Coon",
        vi: "Mèo Maine Coon",
        base: 0x8a6a4d,
        mark: 0x4c382a,
        light: 0xe6d3b6,
        eye: 0xd6a83a,
        ear: 0xc9a089,
        coat: Coat::Tabby,
        ears: Ears::Tufted,
        cheeks: 1.04,
        body: 1.12,
        tail: 2.2,
        legs: 1.05,
        fluff: 1.35,
    },
    Breed {
        id: "bengal",
        en: "Bengal",
        vi: "Mèo báo Bengal",
        base: 0xe2ab62,
        mark: 0x5a371f,
        light: 0xfbe7c6,
        eye: 0x6fb06a,
        ear: 0xe9b796,
        coat: Coat::Spots,
        body: 0.96,
        cheeks: 0.96,
        legs: 1.06,
        fluff: 0.2,
        ..CAT
    },
    Breed {
        id: "sphynx",
        en: "Sphynx",
        vi: "Mèo không lông",
        base: 0xf0c4b1,
        mark: 0xdca08c,
        light: 0xf8d8ca,
        eye: 0x64b3c4,
        ear: 0xe59d8d,
        coat: Coat::Bare,
        ears: Ears::Large,
        tail: 0.55,
        cheeks: 0.92,
        body: 0.93,
        legs: 1.04,
        fluff: 0.0,
    },
];

/// Where a breed is in the list; the first one for a name nobody knows.
pub fn find(id: &str) -> usize {
    BREEDS.iter().position(|b| b.id == id).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_breed_has_names_of_its_own() {
        for (i, b) in BREEDS.iter().enumerate() {
            assert!(!b.en.is_empty() && !b.vi.is_empty());
            assert_eq!(find(b.id), i);
        }
        assert_eq!(find("dragon"), 0);
    }
}
