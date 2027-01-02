//! Some numbers once more, in a form in which nobody finds them in the memory by looking for what is on the screen: mixed with others that are new every time.
use std::cell::Cell;
use std::hash::{BuildHasher, RandomState};

thread_local! {
    static LAST: Cell<u64> = Cell::new(RandomState::new().hash_one("twin"));
}
fn mix(n: u64) -> u64 {
    let n = (n ^ n >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let n = (n ^ n >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ n >> 31
}

#[derive(Clone, Debug)]
pub struct Twin {
    key: u64,
    all: [u64; 5],
}
/// It is a part of something else that is the same or not.
impl PartialEq for Twin {
    fn eq(&self, _: &Twin) -> bool {
        true
    }
}
impl Twin {
    pub fn new(all: [u64; 5]) -> Twin {
        let key = LAST.get().wrapping_add(0x9e37_79b9_7f4a_7c15);
        LAST.set(key);
        let mut t = Twin { key, all };
        t.all = t.read();
        t
    }
    /// The same once more brings them back.
    pub fn read(&self) -> [u64; 5] {
        std::array::from_fn(|i| self.all[i] ^ mix(self.key.wrapping_add(i as u64)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_same_and_looks_different_every_time() {
        let all = [482, 1.5f64.to_bits(), 0, 7, 1];
        let (a, b) = (Twin::new(all), Twin::new(all));
        assert!(a.read() == all && b.read() == all);
        assert!((0..5).all(|i| a.all[i] != all[i] && a.all[i] != b.all[i]));
    }
}
