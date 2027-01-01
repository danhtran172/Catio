//! The breeds, and the coats that each of them comes in. All of them share one skeleton, so each can do everything the others can.
use crate::pose::{Act, Pose};
use crate::skits::Gait;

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
    /// Every hair is dark at its tip: darkest along the back, pale below.
    Ticked,
    /// Points, but with white mitts, a white bib and a white blaze.
    Mitted,
    /// White, with a cap and a tail of another colour.
    Van,
    /// Two colours all mixed up.
    Tortie,
    /// Dark patches on white.
    Cow,
    /// Short waves.
    Curly,
    /// White in front, with a blaze and white feet; cheeks, ears and all behind the shoulders in another colour.
    Dutch,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ears {
    Up,
    Folded,
    Large,
    /// With a brush at the tip.
    Tufted,
    /// Their tips bend back.
    Curled,
    /// Those of a rabbit.
    Long,
}

/// A cat as it is painted: the shape of its breed in one of the coats of that breed.
#[derive(Clone, Copy, Debug)]
pub struct Fur {
    /// What the settings file calls this coat.
    pub id: &'static str,
    pub en: &'static str,
    pub vi: &'static str,
    pub base: u32,
    /// Stripes, spots, points or the second patch.
    pub mark: u32,
    /// Muzzle, bib and paws.
    pub light: u32,
    pub eye: u32,
    /// The other eye, if it is not like the first.
    pub odd: Option<u32>,
    pub ear: u32,
    pub coat: Coat,
    pub ears: Ears,
    /// Length of the legs, thickness of tail, cheeks and body; 1 is the house cat.
    pub legs: f32,
    pub tail: f32,
    pub cheeks: f32,
    pub body: f32,
    /// How ragged the outline is.
    pub fluff: f32,
    /// How much of the tail there is.
    pub dock: f32,
}
impl Fur {
    /// It is built like a rabbit, and moves like one: see `hare`.
    pub fn hare(&self) -> bool {
        self.ears == Ears::Long
    }
    /// What its body does `t` seconds into something: see `pose::pose`.
    pub fn pose(&self, act: Act, t: f32, stride: f32) -> Pose {
        if self.hare() { crate::hare::pose(act, t, stride) } else { crate::pose::pose(act, t, stride) }
    }
    /// How fast it goes, and how long its strides are: see `Gait::speed`.
    pub fn speed(&self, g: Gait) -> (f32, f32) {
        if self.hare() { crate::hare::speed(g) } else { g.speed() }
    }
    /// Darker than anything drawn on it.
    pub fn dark(&self) -> bool {
        self.base >> 16 < 0x34
    }
    /// Its colours: most of it, the other one, and a third.
    #[cfg(test)]
    pub fn shades(&self) -> [u32; 3] {
        match self.coat {
            Coat::Plain | Coat::Bare => [self.base; 3],
            Coat::Calico => [self.base, self.mark, self.light],
            Coat::Tuxedo => [self.base, self.light, self.base],
            _ => [self.base, self.mark, self.base],
        }
    }
}

pub struct Breed {
    /// What the settings file calls it.
    pub id: &'static str,
    pub en: &'static str,
    pub vi: &'static str,
    /// Its shape, in the same grey for every breed: to choose a breed before a coat.
    pub plain: Fur,
    /// The usual coats. The first one is what it is known for.
    pub coats: &'static [Fur],
}

const CAT: Fur =
    Fur { id: "", en: "", vi: "", base: 0, mark: 0, light: 0, eye: 0, odd: None, ear: 0, coat: Coat::Plain, ears: Ears::Up, legs: 1.0, tail: 1.0, cheeks: 1.0, body: 1.0, fluff: 0.35, dock: 1.0 };
/// `colours`: base, mark, light, eye and ear.
const fn fur(shape: Fur, id: &'static str, en: &'static str, vi: &'static str, coat: Coat, colours: [u32; 5]) -> Fur {
    let [base, mark, light, eye, ear] = colours;
    Fur { id, en, vi, coat, base, mark, light, eye, ear, ..shape }
}

const SIAMESE: Fur = Fur { ears: Ears::Large, tail: 0.8, cheeks: 0.9, body: 0.9, legs: 1.08, fluff: 0.2, ..CAT };
const BRITISH: Fur = Fur { cheeks: 1.16, body: 1.14, tail: 1.25, legs: 0.92, fluff: 0.5, ..CAT };
const FOLD: Fur = Fur { ears: Ears::Folded, cheeks: 1.13, body: 1.08, tail: 1.15, fluff: 0.45, ..CAT };
const MUNCHKIN: Fur = Fur { legs: 0.12, cheeks: 1.06, body: 1.03, ..CAT };
const PERSIAN: Fur = Fur { cheeks: 1.16, body: 1.13, tail: 2.1, legs: 0.86, fluff: 1.5, ..CAT };
const MAINECOON: Fur = Fur { ears: Ears::Tufted, cheeks: 1.04, body: 1.12, tail: 2.2, legs: 1.05, fluff: 1.35, ..CAT };
const BENGAL: Fur = Fur { body: 0.96, cheeks: 0.96, legs: 1.06, fluff: 0.2, ..CAT };
const SPHYNX: Fur = Fur { ears: Ears::Large, tail: 0.55, cheeks: 0.92, body: 0.93, legs: 1.04, fluff: 0.0, ..CAT };
const RUSSIAN: Fur = Fur { ears: Ears::Large, cheeks: 0.92, body: 0.9, legs: 1.08, tail: 0.9, fluff: 0.25, ..CAT };
const RAGDOLL: Fur = Fur { cheeks: 1.1, body: 1.12, legs: 0.98, tail: 2.1, fluff: 1.35, ..CAT };
const VAN: Fur = Fur { body: 1.06, tail: 1.9, fluff: 1.15, odd: Some(0x4aa3e0), ..CAT };
const ABYSSINIAN: Fur = Fur { ears: Ears::Large, cheeks: 0.9, body: 0.9, legs: 1.1, tail: 0.85, fluff: 0.2, ..CAT };
const DEVON: Fur = Fur { ears: Ears::Large, cheeks: 1.04, body: 0.92, legs: 1.06, tail: 0.7, fluff: 0.25, ..CAT };
const BOBTAIL: Fur = Fur { body: 0.98, legs: 1.04, dock: 0.3, ..CAT };
const CURL: Fur = Fur { ears: Ears::Curled, tail: 1.9, fluff: 1.15, ..CAT };
const RABBIT: Fur = Fur { ears: Ears::Long, cheeks: 0.94, body: 1.04, legs: 0.62, fluff: 0.55, dock: 0.16, ..CAT };

/// A pattern stays, if every cat of this breed has it.
const fn grey(shape: Fur, coat: Coat) -> Fur {
    let shape = Fur { odd: None, ..shape };
    fur(shape, "", "", "", coat, [0xa4a8af, 0x676c75, 0xc6cad0, 0xdcb34a, 0xc4a9ac])
}

pub static BREEDS: [Breed; 17] = [
    Breed {
        id: "moggy",
        en: "House cat",
        vi: "Mèo ta",
        plain: grey(CAT, Coat::Plain),
        coats: &[
            fur(CAT, "black", "Black", "Đen tuyền", Coat::Plain, [0x17161a, 0x17161a, 0x17161a, 0xe9b53a, 0x2c2a30]),
            fur(Fur { body: 1.07, cheeks: 1.05, ..CAT }, "orange", "Orange", "Cam vằn", Coat::Tabby, [0xf2913a, 0xd2691e, 0xffd9a8, 0xfff0d8, 0xf7b9a0]),
            fur(CAT, "tabby", "Tabby", "Mướp xám", Coat::Tabby, [0x968d7c, 0x38342e, 0xf1ebdf, 0xb9c24a, 0xd9aca0]),
            fur(CAT, "tuxedo", "Tuxedo", "Bò sữa", Coat::Tuxedo, [0x1d1c21, 0x17161a, 0xfbfaf7, 0x9bbf4a, 0x6b5058]),
            fur(CAT, "calico", "Calico", "Tam thể", Coat::Calico, [0xf8f3ea, 0xec9140, 0x2a262b, 0xd99a2b, 0xf6bfb4]),
            fur(CAT, "tortie", "Tortoiseshell", "Đồi mồi", Coat::Tortie, [0x26201f, 0xcf7431, 0xf0bb78, 0xd8a52f, 0x7a5a50]),
            fur(CAT, "white", "White", "Trắng", Coat::Plain, [0xf8f5ef, 0xf8f5ef, 0xffffff, 0x7fb65a, 0xf6c3b8]),
            fur(CAT, "grey", "Grey", "Xám tro", Coat::Plain, [0x7d828b, 0x7d828b, 0x7d828b, 0xd9b13f, 0xb39da3]),
        ],
    },
    Breed {
        id: "siamese",
        en: "Siamese",
        vi: "Mèo Xiêm",
        plain: grey(SIAMESE, Coat::Points),
        coats: &[
            fur(SIAMESE, "seal", "Seal point", "Nâu đen", Coat::Points, [0xf1e3cd, 0x4b382f, 0xf1e3cd, 0x4f9fdc, 0x6d5145]),
            fur(SIAMESE, "blue", "Blue point", "Xám xanh", Coat::Points, [0xecebe8, 0x74808f, 0xecebe8, 0x4f9fdc, 0x96909a]),
            fur(SIAMESE, "chocolate", "Chocolate point", "Sô-cô-la", Coat::Points, [0xf6ecdc, 0x8a5a3c, 0xf6ecdc, 0x57a6e0, 0xb08470]),
            fur(SIAMESE, "lilac", "Lilac point", "Tím khói", Coat::Points, [0xf5f0ec, 0xb3a0a4, 0xf5f0ec, 0x66b0e4, 0xd2b3b4]),
            fur(SIAMESE, "red", "Flame point", "Cam lửa", Coat::Points, [0xfbf0df, 0xe08a45, 0xfbf0df, 0x57a6e0, 0xf0ab8a]),
        ],
    },
    Breed {
        id: "british",
        en: "British Shorthair",
        vi: "Mèo Anh lông ngắn",
        plain: grey(BRITISH, Coat::Plain),
        coats: &[
            fur(BRITISH, "blue", "Blue", "Xám xanh", Coat::Plain, [0x8693a3, 0x8693a3, 0x98a4b3, 0xe59a2f, 0xb9a4ab]),
            fur(Fur { legs: 0.9, fluff: 0.6, ..BRITISH }, "golden", "Golden", "Vàng golden", Coat::Ticked, [0xe3b064, 0x7c5526, 0xf9e3b8, 0x52b878, 0xeab69a]),
            fur(BRITISH, "silver", "Silver", "Bạc", Coat::Ticked, [0xd3d8dd, 0x4d545e, 0xffffff, 0x52b878, 0xf0bdb8]),
            fur(BRITISH, "cream", "Cream", "Kem", Coat::Plain, [0xf0d3a8, 0xf0d3a8, 0xfbe8cc, 0xe0952c, 0xf3bda8]),
            fur(BRITISH, "lilac", "Lilac", "Tím khói", Coat::Plain, [0xc6b3b2, 0xc6b3b2, 0xd8c9c8, 0xe59a2f, 0xdcb0ae]),
            fur(BRITISH, "white", "White", "Trắng", Coat::Plain, [0xf8f5ef, 0xf8f5ef, 0xffffff, 0x4f9fdc, 0xf6c3b8]),
            fur(BRITISH, "black", "Black", "Đen", Coat::Plain, [0x17161a, 0x17161a, 0x17161a, 0xe59a2f, 0x2c2a30]),
        ],
    },
    Breed {
        id: "fold",
        en: "Scottish Fold",
        vi: "Mèo tai cụp",
        plain: grey(FOLD, Coat::Plain),
        coats: &[
            fur(FOLD, "cream", "Cream tabby", "Kem vằn", Coat::Tabby, [0xd9c4a5, 0xb99b75, 0xf7ecd9, 0xc98a2c, 0xc9a98a]),
            fur(FOLD, "blue", "Blue", "Xám xanh", Coat::Plain, [0x8693a3, 0x8693a3, 0x98a4b3, 0xe59a2f, 0xb9a4ab]),
            fur(FOLD, "silver", "Silver tabby", "Bạc vằn", Coat::Tabby, [0xcfd4da, 0x59616c, 0xffffff, 0x6cb36a, 0xf0bdb8]),
            fur(FOLD, "golden", "Golden", "Vàng golden", Coat::Ticked, [0xe3b064, 0x7c5526, 0xf9e3b8, 0x52b878, 0xeab69a]),
            fur(FOLD, "white", "White", "Trắng", Coat::Plain, [0xf8f5ef, 0xf8f5ef, 0xffffff, 0x4f9fdc, 0xf6c3b8]),
        ],
    },
    Breed {
        id: "munchkin",
        en: "Munchkin",
        vi: "Mèo chân ngắn",
        plain: grey(MUNCHKIN, Coat::Plain),
        coats: &[
            fur(MUNCHKIN, "brown", "Brown tabby", "Nâu vằn", Coat::Tabby, [0xb58a62, 0x7c573a, 0xfdf6ea, 0x86aa45, 0xe9b9a4]),
            fur(MUNCHKIN, "orange", "Orange tabby", "Cam vằn", Coat::Tabby, [0xf2a04e, 0xd2742a, 0xffe6c4, 0xd9982c, 0xf7b9a0]),
            fur(MUNCHKIN, "silver", "Silver tabby", "Bạc vằn", Coat::Tabby, [0xcfd4da, 0x59616c, 0xffffff, 0x6cb36a, 0xf0bdb8]),
            fur(MUNCHKIN, "calico", "Calico", "Tam thể", Coat::Calico, [0xf8f3ea, 0xec9140, 0x2a262b, 0xd99a2b, 0xf6bfb4]),
            fur(MUNCHKIN, "tuxedo", "Tuxedo", "Bò sữa", Coat::Tuxedo, [0x1d1c21, 0x17161a, 0xfbfaf7, 0xd6b13a, 0x6b5058]),
            fur(MUNCHKIN, "cream", "Cream", "Kem", Coat::Plain, [0xf0d3a8, 0xf0d3a8, 0xfbe8cc, 0xe0952c, 0xf3bda8]),
        ],
    },
    Breed {
        id: "persian",
        en: "Persian",
        vi: "Mèo Ba Tư",
        plain: grey(PERSIAN, Coat::Plain),
        coats: &[
            fur(PERSIAN, "white", "White", "Trắng", Coat::Plain, [0xf3ebdf, 0xf3ebdf, 0xfdfaf5, 0x58a6d8, 0xf4c9c0]),
            fur(PERSIAN, "cream", "Cream", "Kem", Coat::Plain, [0xf0cf9f, 0xf0cf9f, 0xfbe8cc, 0xd98a2c, 0xf3bda8]),
            fur(PERSIAN, "red", "Red", "Cam đỏ", Coat::Plain, [0xdd8440, 0xdd8440, 0xf0ab70, 0xd98a2c, 0xf0a888]),
            fur(PERSIAN, "blue", "Blue", "Xám xanh", Coat::Plain, [0x8a95a4, 0x8a95a4, 0x9aa5b4, 0xe59a2f, 0xb9a4ab]),
            fur(PERSIAN, "silver", "Silver chinchilla", "Bạc chinchilla", Coat::Ticked, [0xe3e6ea, 0x7a828d, 0xffffff, 0x52b878, 0xf4c9c0]),
            fur(PERSIAN, "golden", "Golden chinchilla", "Vàng chinchilla", Coat::Ticked, [0xe6bb7a, 0x7c5526, 0xfbe8c8, 0x52b878, 0xeab69a]),
            fur(PERSIAN, "black", "Black", "Đen", Coat::Plain, [0x17161a, 0x17161a, 0x17161a, 0xe59a2f, 0x2c2a30]),
        ],
    },
    Breed {
        id: "mainecoon",
        en: "Maine Coon",
        vi: "Mèo Maine Coon",
        plain: grey(MAINECOON, Coat::Plain),
        coats: &[
            fur(MAINECOON, "brown", "Brown tabby", "Nâu vằn", Coat::Tabby, [0x8a6a4d, 0x4c382a, 0xe6d3b6, 0xd6a83a, 0xc9a089]),
            fur(MAINECOON, "silver", "Silver tabby", "Bạc vằn", Coat::Tabby, [0xc4c9cf, 0x4b525c, 0xffffff, 0x8fb84c, 0xe8bab4]),
            fur(MAINECOON, "red", "Red tabby", "Cam vằn", Coat::Tabby, [0xe28f45, 0xb8591f, 0xffdcb0, 0xd9a52f, 0xf3b196]),
            fur(MAINECOON, "black", "Black", "Đen", Coat::Plain, [0x1a181b, 0x1a181b, 0x1a181b, 0xd6b13a, 0x2f2b30]),
            fur(MAINECOON, "blue", "Blue", "Xám khói", Coat::Plain, [0x7b8694, 0x7b8694, 0x7b8694, 0xd6a83a, 0xae9ea6]),
            fur(MAINECOON, "white", "White", "Trắng", Coat::Plain, [0xf8f5ef, 0xf8f5ef, 0xffffff, 0x58a6d8, 0xf6c3b8]),
        ],
    },
    Breed {
        id: "bengal",
        en: "Bengal",
        vi: "Mèo báo Bengal",
        plain: grey(BENGAL, Coat::Spots),
        coats: &[
            fur(BENGAL, "brown", "Brown", "Nâu vàng", Coat::Spots, [0xe2ab62, 0x5a371f, 0xfbe7c6, 0x6fb06a, 0xe9b796]),
            fur(BENGAL, "silver", "Silver", "Bạc", Coat::Spots, [0xcdd1d6, 0x33363d, 0xffffff, 0x6fb06a, 0xeabab4]),
            fur(BENGAL, "snow", "Snow", "Tuyết", Coat::Spots, [0xf4e9d8, 0xa98463, 0xfffaf0, 0x58a6e0, 0xf0c4b4]),
            fur(BENGAL, "charcoal", "Charcoal", "Than khói", Coat::Spots, [0x8d8378, 0x2b2624, 0xe2d9cd, 0x8fb84c, 0xb99c92]),
        ],
    },
    Breed {
        id: "sphynx",
        en: "Sphynx",
        vi: "Mèo không lông",
        plain: grey(SPHYNX, Coat::Bare),
        coats: &[
            fur(SPHYNX, "pink", "Pink", "Hồng da", Coat::Bare, [0xf0c4b1, 0xdca08c, 0xf8d8ca, 0x64b3c4, 0xe59d8d]),
            fur(SPHYNX, "blue", "Blue", "Xám xanh", Coat::Bare, [0x98a0ac, 0x7a828f, 0xb4bac3, 0xd9b13f, 0xb9a0a6]),
            fur(SPHYNX, "black", "Black", "Đen", Coat::Bare, [0x33302f, 0x201e1f, 0x4a4544, 0xe0b03a, 0x5c4a4c]),
            fur(SPHYNX, "cream", "Cream", "Kem", Coat::Bare, [0xf3dcb8, 0xdcb88a, 0xfbeed8, 0x7fb65a, 0xeeb49c]),
        ],
    },
    Breed {
        id: "russian",
        en: "Russian Blue",
        vi: "Mèo Nga",
        plain: grey(RUSSIAN, Coat::Plain),
        coats: &[fur(RUSSIAN, "blue", "Blue", "Xám xanh", Coat::Plain, [0x6f7d90, 0x6f7d90, 0x7f8da0, 0x5fbf6a, 0xa79aa6])],
    },
    Breed {
        id: "ragdoll",
        en: "Ragdoll",
        vi: "Mèo Ragdoll",
        plain: grey(RAGDOLL, Coat::Mitted),
        coats: &[
            fur(RAGDOLL, "seal", "Seal", "Nâu đen", Coat::Mitted, [0xf4ebdd, 0x6b554a, 0xffffff, 0x3f8fe0, 0xb8968b]),
            fur(RAGDOLL, "blue", "Blue", "Xám xanh", Coat::Mitted, [0xf1efec, 0x7f8b99, 0xffffff, 0x3f8fe0, 0xb9a9ae]),
            fur(RAGDOLL, "chocolate", "Chocolate", "Sô-cô-la", Coat::Mitted, [0xf8eee0, 0x9a6a4c, 0xffffff, 0x4a98e4, 0xcba08c]),
            fur(RAGDOLL, "lilac", "Lilac", "Tím khói", Coat::Mitted, [0xf7f1ed, 0xb8a5a8, 0xffffff, 0x4a98e4, 0xd9b9b8]),
            fur(RAGDOLL, "red", "Flame", "Cam lửa", Coat::Mitted, [0xfdf2e2, 0xe2924f, 0xffffff, 0x4a98e4, 0xf0b294]),
        ],
    },
    Breed {
        id: "van",
        en: "Turkish Van",
        vi: "Mèo Thổ Nhĩ Kỳ",
        plain: grey(VAN, Coat::Van),
        coats: &[
            fur(VAN, "red", "Red and white", "Trắng cam", Coat::Van, [0xfbf8f2, 0xc9703a, 0xfbf8f2, 0xe3a52e, 0xf6c3b8]),
            fur(VAN, "cream", "Cream and white", "Trắng kem", Coat::Van, [0xfbf8f2, 0xe6bd88, 0xfbf8f2, 0xe3a52e, 0xf6c3b8]),
            fur(VAN, "black", "Black and white", "Trắng đen", Coat::Van, [0xfbf8f2, 0x2a272c, 0xfbf8f2, 0xe3a52e, 0xe6b3ac]),
            fur(VAN, "blue", "Blue and white", "Trắng xám", Coat::Van, [0xfbf8f2, 0x808b99, 0xfbf8f2, 0xe3a52e, 0xf0bdb6]),
        ],
    },
    Breed {
        id: "abyssinian",
        en: "Abyssinian",
        vi: "Mèo Abyssinia",
        plain: grey(ABYSSINIAN, Coat::Ticked),
        coats: &[
            fur(ABYSSINIAN, "ruddy", "Ruddy", "Nâu đỏ", Coat::Ticked, [0xc47a43, 0x5c3218, 0xefc293, 0x9cc04c, 0xdca07e]),
            fur(ABYSSINIAN, "cinnamon", "Cinnamon", "Quế", Coat::Ticked, [0xd98f5c, 0x9c4f28, 0xf8d5b0, 0xd9a838, 0xe9ac8e]),
            fur(ABYSSINIAN, "blue", "Blue", "Xám xanh", Coat::Ticked, [0x98989f, 0x515a69, 0xe4d6cb, 0x9cc04c, 0xc9a6a2]),
            fur(ABYSSINIAN, "fawn", "Fawn", "Nâu nhạt", Coat::Ticked, [0xdcbd9c, 0xa07a5c, 0xf8e8d4, 0xd9a838, 0xecbca6]),
        ],
    },
    Breed {
        id: "devon",
        en: "Devon Rex",
        vi: "Mèo lông xoăn",
        plain: grey(DEVON, Coat::Curly),
        coats: &[
            fur(DEVON, "brown", "Brown", "Nâu xám", Coat::Curly, [0xb9a596, 0x8b7567, 0xe2d3c6, 0xe2bd3c, 0xe0aa9c]),
            fur(DEVON, "white", "White", "Trắng", Coat::Curly, [0xf6f2ea, 0xd2c8ba, 0xffffff, 0x58a6d8, 0xf6c3b8]),
            fur(DEVON, "red", "Red", "Cam", Coat::Curly, [0xe79a55, 0xb9612a, 0xffdcb4, 0xe2bd3c, 0xf3b196]),
            fur(DEVON, "blue", "Blue", "Xám xanh", Coat::Curly, [0x929dab, 0x687382, 0xb7c0cb, 0xe2bd3c, 0xc2a6ab]),
            fur(DEVON, "black", "Black", "Đen", Coat::Curly, [0x2b282b, 0x5a5458, 0x3a3639, 0xe2bd3c, 0x5c4a50]),
        ],
    },
    Breed {
        id: "bobtail",
        en: "Japanese Bobtail",
        vi: "Mèo cộc đuôi",
        plain: grey(BOBTAIL, Coat::Plain),
        coats: &[
            fur(BOBTAIL, "cow", "Black and white", "Trắng đen", Coat::Cow, [0xfaf7f1, 0x24222a, 0xfaf7f1, 0xdca83a, 0xf4bdb3]),
            fur(BOBTAIL, "calico", "Calico", "Tam thể", Coat::Calico, [0xf8f3ea, 0xec9140, 0x2a262b, 0xd99a2b, 0xf6bfb4]),
            fur(BOBTAIL, "red", "Red and white", "Trắng cam", Coat::Cow, [0xfaf7f1, 0xe28a40, 0xfaf7f1, 0xdca83a, 0xf4bdb3]),
            fur(BOBTAIL, "white", "White", "Trắng", Coat::Plain, [0xf8f5ef, 0xf8f5ef, 0xffffff, 0x4f9fdc, 0xf6c3b8]),
            fur(BOBTAIL, "black", "Black", "Đen", Coat::Plain, [0x17161a, 0x17161a, 0x17161a, 0xe0b03a, 0x2c2a30]),
        ],
    },
    Breed {
        id: "curl",
        en: "American Curl",
        vi: "Mèo tai xoắn",
        plain: grey(CURL, Coat::Plain),
        coats: &[
            fur(CURL, "silver", "Silver tabby", "Bạc vằn", Coat::Tabby, [0xd8dde3, 0x6b7480, 0xffffff, 0x58b6a0, 0xf0bdb8]),
            fur(CURL, "brown", "Brown tabby", "Nâu vằn", Coat::Tabby, [0xa8845f, 0x5c412d, 0xf3e4cc, 0x9bbf4a, 0xe0b09c]),
            fur(CURL, "red", "Red tabby", "Cam vằn", Coat::Tabby, [0xeea056, 0xc26a2c, 0xffe2bc, 0xd9a52f, 0xf5b9a0]),
            fur(CURL, "white", "White", "Trắng", Coat::Plain, [0xf8f5ef, 0xf8f5ef, 0xffffff, 0x4f9fdc, 0xf6c3b8]),
            fur(CURL, "black", "Black", "Đen", Coat::Plain, [0x17161a, 0x17161a, 0x17161a, 0xe0b03a, 0x2c2a30]),
        ],
    },
    // It lives like a cat, and it likes fish. But it hops, and it makes the noises of a rabbit: see `hare` and `words::said`.
    Breed {
        id: "rabbit",
        en: "Bunny Cat",
        vi: "Mèo thỏ",
        plain: grey(RABBIT, Coat::Plain),
        coats: &[
            fur(RABBIT, "white", "White", "Trắng", Coat::Plain, [0xf8f5ef, 0xf8f5ef, 0xffffff, 0x6f9fd0, 0xf6bdb6]),
            fur(RABBIT, "brown", "Wild brown", "Nâu rừng", Coat::Ticked, [0xb08a62, 0x54392a, 0xf6ead6, 0x6b452c, 0xe6b09c]),
            fur(RABBIT, "dutch", "Black and white", "Khoang đen", Coat::Dutch, [0xfaf7f1, 0x3a363c, 0xffffff, 0x8a5a38, 0x9a767c]),
            fur(RABBIT, "caramel", "Caramel and white", "Khoang nâu", Coat::Dutch, [0xfaf7f1, 0xb9794a, 0xffffff, 0x6b452c, 0xe9b09a]),
            fur(RABBIT, "cream", "Cream", "Kem", Coat::Ticked, [0xf0cd9a, 0xc08a50, 0xfff4e0, 0x7a4a2c, 0xf5bda6]),
            fur(RABBIT, "grey", "Grey", "Xám tro", Coat::Plain, [0x8b9099, 0x8b9099, 0xa2a7af, 0x5a4538, 0xc9a9ae]),
            fur(RABBIT, "himalayan", "Himalayan", "Himalaya", Coat::Points, [0xf7f2ea, 0x4e3c36, 0xf7f2ea, 0x8e4a4e, 0x8a665c]),
            fur(RABBIT, "black", "Black", "Đen", Coat::Plain, [0x1c1a1e, 0x1c1a1e, 0x1c1a1e, 0x9a6a3c, 0x4a3a40]),
        ],
    },
];

impl Breed {
    /// Nobody is told about it before they have entered its code: see `gift`. It is the last one, so all the others keep their places without it.
    pub fn secret(&self) -> bool {
        self.id == "rabbit"
    }
}

/// A breed, and one of its coats.
pub type Who = (usize, usize);

pub fn of(who: Who) -> &'static Fur {
    let b = &BREEDS[who.0 % BREEDS.len()];
    &b.coats[who.1 % b.coats.len()]
}
/// Who the settings file means; the first breed, or its first coat, for a name nobody knows.
pub fn find(breed: &str, coat: &str) -> Who {
    // A time ago every coat of the house cat was a breed of its own.
    let (breed, coat) = match breed {
        "black" | "orange" | "tuxedo" | "calico" | "tortie" => ("moggy", breed),
        "muop" => ("moggy", "tabby"),
        "golden" => ("british", "golden"),
        _ => (breed, coat),
    };
    let b = BREEDS.iter().position(|b| b.id == breed).unwrap_or(0);
    (b, BREEDS[b].coats.iter().position(|c| c.id == coat).unwrap_or(0))
}
/// Every breed in every coat.
#[cfg(test)]
pub fn everyone() -> impl Iterator<Item = Who> {
    BREEDS.iter().enumerate().flat_map(|(b, breed)| (0..breed.coats.len()).map(move |c| (b, c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cat_has_a_name_of_its_own() {
        for (i, b) in BREEDS.iter().enumerate() {
            assert!(!b.en.is_empty() && !b.vi.is_empty() && BREEDS[i + 1..].iter().all(|o| o.id != b.id));
            // As many as there is room for in the menus.
            assert!((1..=8).contains(&b.coats.len()), "{}", b.id);
            // In the grey there is what all of them have, and nothing else.
            let same = b.coats.iter().all(|c| c.coat == b.coats[0].coat);
            assert_eq!(b.plain.coat, if same { b.coats[0].coat } else { Coat::Plain });
            assert_eq!((b.plain.ears, b.plain.tail, b.plain.dock), (b.coats[0].ears, b.coats[0].tail, b.coats[0].dock));
            assert_eq!(b.plain.shades(), if b.plain.shades()[1] == b.plain.base { [BREEDS[0].plain.base; 3] } else { [b.plain.base, 0x676c75, b.plain.base] });
            for (j, c) in b.coats.iter().enumerate() {
                assert!(b.coats[j + 1..].iter().all(|o| o.id != c.id && o.en != c.en && o.vi != c.vi), "{} {}", b.id, c.id);
                assert_eq!(find(b.id, c.id), (i, j));
            }
        }
        assert_eq!(find("dragon", "green"), (0, 0));
        // Only the last one is hidden.
        assert!(BREEDS.iter().enumerate().all(|(i, b)| b.secret() == (i + 1 == BREEDS.len())));
    }
    #[test]
    fn cats_from_before_are_still_the_same() {
        let id = |old| (BREEDS[find(old, "").0].id, of(find(old, "")).id);
        assert_eq!([id("black"), id("calico"), id("muop"), id("golden")], [("moggy", "black"), ("moggy", "calico"), ("moggy", "tabby"), ("british", "golden")]);
        assert_eq!([id("mainecoon"), id("siamese"), id("curl")], [("mainecoon", "brown"), ("siamese", "seal"), ("curl", "silver")]);
    }
}
