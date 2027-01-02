//! What it is built like. You choose that once and for all in the settings, or leave it to the food: see `body`.

/// A figure of your choice stays as it is, whatever the cat eats and does. It is only to be looked at: nothing gets easier or harder for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Figure {
    /// As its food and its games make it.
    #[default]
    Free,
    Thin,
    Fit,
    Plump,
    Round,
    Long,
    Short,
    Tall,
}
use Figure::*;

impl Figure {
    pub const ALL: [Figure; 8] = [Free, Thin, Fit, Plump, Round, Long, Short, Tall];

    /// What the settings file calls it.
    pub fn id(self) -> &'static str {
        ["free", "thin", "fit", "plump", "round", "long", "short", "tall"][self as usize]
    }
    pub fn of(id: &str) -> Option<Figure> {
        Figure::ALL.into_iter().find(|f| f.id() == id)
    }
    pub fn name(self, vi: bool) -> &'static str {
        let (en, viet) = [
            ("Natural", "Tự nhiên"),
            ("Thin", "Ốm"),
            ("Fit", "Vừa"),
            ("Chubby", "Mập"),
            ("Round", "Tròn vo"),
            ("Long", "Dài"),
            ("Short", "Lùn"),
            ("Tall", "Cao"),
        ][self as usize];
        if vi { viet } else { en }
    }
    /// How fat that is, as `cat::Look` has it. Nothing if that is a matter of its food.
    pub fn fat(self) -> Option<f32> {
        [None, Some(0.5), Some(2.0), Some(3.1), Some(4.0), Some(2.0), Some(2.3), Some(1.8)][self as usize]
    }
    /// How much longer than usual its back is.
    pub fn long(self) -> f32 {
        if self == Long { 1.0 } else { 0.0 }
    }
    /// Its legs: -1 are those of a munchkin, 0 are its own, and above that they are longer by so much.
    pub fn legs(self) -> f32 {
        match self {
            Short => -1.0,
            Tall => 1.7,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_has_a_name_and_a_shape_of_its_own() {
        for (i, f) in Figure::ALL.into_iter().enumerate() {
            assert!(f as usize == i && Figure::of(f.id()) == Some(f));
            let of = |f: Figure| (f.fat().map(f32::to_bits), f.long().to_bits(), f.legs().to_bits());
            assert!(Figure::ALL[i + 1..].iter().all(|o| o.id() != f.id() && of(*o) != of(f) && [true, false].iter().all(|vi| o.name(*vi) != f.name(*vi))));
            assert_eq!(f.fat().is_none(), f == Free);
        }
        assert_eq!(Figure::of("angry"), None);
    }
}
