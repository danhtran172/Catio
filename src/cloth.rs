//! What was modelled in Blender for the cat to wear, by `art/wear.py`, `hats.py`, `necks.py`, `coats.py`, `garden.py` and `sky.py`: things that keep their shape as blocks of points that know how far it is
//! to the surface, and cloth that follows the body as tiles of real stitches.
use crate::sheet;
use crate::solid::V;
use std::sync::OnceLock;

/// Further from the surface than this the points only know that it is far.
pub const FAR: f32 = 4.0;

#[derive(Debug)]
pub struct Block {
    pub n: [usize; 3],
    /// Its lowest corner, and how far it is from one point to the next.
    pub lo: V,
    pub step: f32,
    /// How far it is, 32767 for `FAR`. One more at the end, so that two can always be read at once.
    pub far: Vec<i16>,
    /// Which of the two colours, and how much light gets there.
    ink: Vec<[u8; 2]>,
    /// A box around all of it, from its middle, and a ball.
    pub half: V,
    pub middle: V,
    pub round: f32,
    /// Those of its points that are furthest out, each in another direction.
    ends: Vec<V>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Beanie,
    Straw,
    Bow,
    Bell,
    Tie,
    Knot,
    End,
    Clasp,
    // From `art/hats.py`.
    Crown,
    Wizard,
    Santa,
    Party,
    Chef,
    Cowboy,
    Cap,
    Beret,
    Tophat,
    Viking,
    Frog,
    Pirate,
    Flowers,
    Headphones,
    Nonla,
    Peaked,
    Deep,
    Disc,
    Fringe,
    // From `art/necks.py`.
    Links,
    Medal,
    Pearls,
    Pearl,
    Lei,
    Bandana,
    Necktie,
    Ruff,
    Bib,
    Locket,
    Fishtag,
    Spikes,
    Camera,
    Moon,
    Leaves,
    Boa,
    Charm,
    // From `art/coats.py`.
    Hood,
    Cords,
    Placket,
    Collar,
    Obi,
    Tulle,
    Beewing,
    Wing,
    Plate,
    Backpack,
    Lifepack,
    Shell,
    Patch,
    // From `art/garden.py`.
    Tomato,
    Root,
    Bunch,
    Tops,
    Plume,
    Vine,
    // From `art/sky.py`.
    Cloud,
}
const PIECES: usize = 64;

/// Where a point lies between others: the first of them, and how far it is on the way to the next one, along each side; and how far outside of the block.
struct Cell {
    at: usize,
    t: [f32; 3],
    out: f32,
}
impl Block {
    fn open(png: &[u8], shape: &[u8]) -> Option<Block> {
        let word = |i: usize| shape.get(i * 4..i * 4 + 4).map(|b| [b[0], b[1], b[2], b[3]]);
        let n = [word(0)?, word(1)?, word(2)?].map(|b| u32::from_le_bytes(b) as usize);
        let [x, y, z, step] = [word(3)?, word(4)?, word(5)?, word(6)?].map(f32::from_le_bytes);
        let dots = sheet::plain(png, n[0] as u32, (n[1] * n[2]) as u32).ok()?;
        let mut far: Vec<i16> = dots.chunks_exact(4).map(|d| (u16::from_be_bytes([d[0], d[1]]) as i32 - 32768) as i16).collect();
        let ink = dots.chunks_exact(4).map(|d| [d[2], d[3]]).collect();
        let lo = V(x, y, z);
        let at = |i: usize| lo + V((i % n[0]) as f32, (i / n[0] % n[1]) as f32, (i / n[0] / n[1]) as f32) * step;
        let inside = || (0..far.len()).filter(|i| far[*i] < 0).map(at);
        let (a, b) = inside().fold((V(1e3, 1e3, 1e3), V(-1e3, -1e3, -1e3)), |(a, b), p| (V(a.0.min(p.0), a.1.min(p.1), a.2.min(p.2)), V(b.0.max(p.0), b.1.max(p.1), b.2.max(p.2))));
        let middle = (a + b) * 0.5;
        let round = inside().map(|p| (p - middle).len()).fold(0.0, f32::max) + step;
        let half = (b - a) * 0.5 + V(step, step, step);
        // To the sides, the edges and the corners of a cube.
        let ways: Vec<V> = (0..27).filter(|i| *i != 13).map(|i| V((i % 3) as f32 - 1.0, (i / 3 % 3) as f32 - 1.0, (i / 9) as f32 - 1.0)).collect();
        let mut ends = vec![(f32::MIN, middle); ways.len()];
        for p in inside() {
            ends.iter_mut().zip(&ways).for_each(|(e, way)| {
                let d = p.dot(*way);
                if d > e.0 {
                    *e = (d, p);
                }
            });
        }
        let ends = ends.into_iter().map(|e| e.1).collect();
        far.push(0);
        Some(Block { n, lo, step, far, ink, half, middle, round, ends })
    }
    /// It is read once, by whoever wears it first.
    pub fn of(p: Piece) -> Option<&'static Block> {
        static ALL: [OnceLock<Option<Block>>; PIECES] = [const { OnceLock::new() }; PIECES];
        macro_rules! files { ($($f:literal),+) => { [$((include_bytes!(concat!("../res/wear/", $f, ".png")) as &[u8], include_bytes!(concat!("../res/wear/", $f, ".box")) as &[u8])),+] }; }
        let files: [(&[u8], &[u8]); PIECES] = files![
            "beanie", "straw", "bow", "bell", "tie", "knot", "end", "clasp",
            "crown", "wizard", "santa", "party", "chef", "cowboy", "cap", "beret", "tophat", "viking",
            "frog", "pirate", "flowers", "headphones", "nonla", "peaked", "deep", "disc", "fringe", "links", "medal", "pearls", "pearl", "lei",
            "bandana", "necktie", "ruff", "bib", "locket", "fishtag", "spikes", "camera", "moon", "leaves",
            "boa", "charm", "hood", "cords", "placket", "collar", "obi", "tulle", "beewing", "wing",
            "plate", "backpack", "lifepack", "shell", "patch", "tomato", "root", "bunch", "tops", "plume", "vine", "cloud"
        ];
        let (png, shape) = files[p as usize];
        ALL[p as usize].get_or_init(|| Block::open(png, shape)).as_ref()
    }
    fn cell(&self, p: V) -> Cell {
        let q = (p - self.lo) * (1.0 / self.step);
        let (mut at, mut t, mut out, mut row) = (0, [0.0; 3], 0.0, 1);
        for (i, q) in [q.0, q.1, q.2].into_iter().enumerate() {
            let c = q.clamp(0.0, (self.n[i] - 1) as f32);
            let first = (c as usize).min(self.n[i] - 2);
            out += (q - c) * (q - c);
            t[i] = c - first as f32;
            at += first * row;
            row *= self.n[i];
        }
        Cell { at, t, out: out.sqrt() * self.step }
    }
    /// How much there is of each of its four colours, and how much light gets there. No colour comes out between two others that is not theirs.
    pub fn inks(&self, p: V) -> ([f32; 4], f32) {
        let c = self.cell(p);
        // The one there is most of, the one after it, and how much of that: 15 is half.
        let of = |k: u8| {
            self.mix(&c, |i| {
                let ink = self.ink[i][0];
                let other = (ink & 15) as f32 / 30.0;
                (if ink >> 6 == k { 1.0 - other } else { 0.0 }) + if ink >> 4 & 3 == k { other } else { 0.0 }
            })
        };
        (std::array::from_fn(|k| of(k as u8)), self.mix(&c, |i| self.ink[i][1] as f32) / 255.0)
    }
    fn mix(&self, c: &Cell, of: impl Fn(usize) -> f32) -> f32 {
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let row = |i: usize| l(of(i), of(i + 1), c.t[0]);
        let side = |i: usize| l(row(i), row(i + self.n[0]), c.t[1]);
        l(side(c.at), side(c.at + self.n[0] * self.n[1]), c.t[2])
    }
    /// How far down it goes from its origin, when this is how much each of its axes goes up.
    pub fn lowest(&self, up: [f32; 3]) -> f32 {
        self.ends.iter().map(|p| p.0 * up[0] + p.1 * up[1] + p.2 * up[2]).fold(0.0, f32::min)
    }
    /// All points that are inside of it.
    #[cfg(test)]
    pub fn solid(&self) -> impl Iterator<Item = V> + '_ {
        let [a, b, _] = self.n;
        (0..self.far.len() - 1).filter(|i| self.far[*i] < 0).map(move |i| self.lo + V((i % a) as f32, (i / a % b) as f32, (i / a / b) as f32) * self.step)
    }
    /// How far it is from there. Outside of the block never more than it really is.
    pub fn far(&self, p: V) -> f32 {
        let c = self.cell(p);
        let d = self.mix(&c, |i| self.far[i] as f32) * (FAR / 32767.0);
        d.max(c.out).min(d + c.out).max(d - c.out)
    }
    /// How much of the other colour there is, and how much light gets there, both from 0 to 1.
    pub fn ink(&self, p: V) -> (f32, f32) {
        let c = self.cell(p);
        let of = |k: usize| self.mix(&c, |i| self.ink[i][k] as f32) / 255.0;
        (of(0), of(1))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Knit,
    Rib,
    Cable,
    Jersey,
    Cape,
    Paws,
    Twill,
    Flannel,
    Quilt,
    Fleece,
    Scales,
    Hibiscus,
    Fronds,
    Waves,
    Brocade,
    Carrot,
    Rind,
    Seeds,
}
const TILES: usize = 18;
const DOTS: usize = 128;
/// The same tile smaller and smaller, so that nothing flickers or gets jagged when it is far away.
fn tile(t: Tile) -> Option<&'static Vec<Vec<f32>>> {
    static ALL: [OnceLock<Option<Vec<Vec<f32>>>>; TILES] = [const { OnceLock::new() }; TILES];
    macro_rules! files { ($($f:literal),+) => { [$(include_bytes!(concat!("../res/wear/tile-", $f, ".png")) as &[u8]),+] }; }
    let files: [&[u8]; TILES] =
        files!["knit", "rib", "cable", "jersey", "cape", "paws", "twill", "flannel", "quilt", "fleece", "scales", "hibiscus", "fronds", "waves", "brocade", "carrot", "rind", "seeds"];
    ALL[t as usize]
        .get_or_init(|| {
            let dots = sheet::plain(files[t as usize], DOTS as u32, DOTS as u32).ok()?;
            let mut all = vec![dots.chunks_exact(4).map(|d| d[0] as f32 / 255.0).collect::<Vec<_>>()];
            let mut n = DOTS;
            while n > 1 {
                let (last, half) = (&all[all.len() - 1], n / 2);
                let next = (0..half * half).map(|i| (i % half * 2, i / half * 2)).map(|(x, y)| (last[y * n + x] + last[y * n + x + 1] + last[(y + 1) * n + x] + last[(y + 1) * n + x + 1]) / 4.0).collect();
                all.push(next);
                n = half;
            }
            Some(all)
        })
        .as_ref()
}
/// How bright a tile is at `u` and `v`, in tiles. One dot of the screen covers `dot` of a tile.
pub fn woven(t: Tile, u: f32, v: f32, dot: f32) -> f32 {
    let Some(all) = tile(t) else { return 1.0 };
    let level = (dot * DOTS as f32).max(1.0).log2().min((all.len() - 1) as f32);
    let look = |level: usize| {
        let n = DOTS >> level;
        let (x, y) = ((u - u.floor()) * n as f32 - 0.5, (v - v.floor()) * n as f32 - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let at = |dx: i32, dy: i32| all[level][(j as i32 + dy).rem_euclid(n as i32) as usize * n + (i as i32 + dx).rem_euclid(n as i32) as usize];
        let (s, t) = (x - i, y - j);
        (at(0, 0) * (1.0 - s) + at(1, 0) * s) * (1.0 - t) + (at(0, 1) * (1.0 - s) + at(1, 1) * s) * t
    };
    let first = level as usize;
    let part = level - first as f32;
    if part < 0.01 {
        look(first)
    } else {
        look(first) * (1.0 - part) + look(first + 1) * part
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rustfmt::skip]
    const ALL: [Piece; PIECES] = [
        Piece::Beanie, Piece::Straw, Piece::Bow, Piece::Bell, Piece::Tie, Piece::Knot, Piece::End, Piece::Clasp,
        Piece::Crown, Piece::Wizard, Piece::Santa, Piece::Party, Piece::Chef, Piece::Cowboy, Piece::Cap, Piece::Beret, Piece::Tophat,
        Piece::Viking, Piece::Frog, Piece::Pirate, Piece::Flowers, Piece::Headphones, Piece::Nonla, Piece::Peaked, Piece::Deep, Piece::Disc, Piece::Fringe, Piece::Links, Piece::Medal, Piece::Pearls,
        Piece::Pearl, Piece::Lei, Piece::Bandana, Piece::Necktie, Piece::Ruff, Piece::Bib, Piece::Locket, Piece::Fishtag, Piece::Spikes,
        Piece::Camera, Piece::Moon, Piece::Leaves, Piece::Boa, Piece::Charm, Piece::Hood, Piece::Cords, Piece::Placket, Piece::Collar,
        Piece::Obi, Piece::Tulle, Piece::Beewing, Piece::Wing, Piece::Plate, Piece::Backpack, Piece::Lifepack, Piece::Shell, Piece::Patch,
        Piece::Tomato, Piece::Root, Piece::Bunch, Piece::Tops, Piece::Plume, Piece::Vine, Piece::Cloud,
    ];
    #[test]
    fn every_block_is_whole_and_closed() {
        for p in ALL {
            let b = Block::of(p).unwrap_or_else(|| panic!("{p:?}"));
            assert!(b.far.len() == b.n[0] * b.n[1] * b.n[2] + 1 && b.ink.len() + 1 == b.far.len());
            // Nothing is cut off at the sides.
            for i in 0..b.ink.len() {
                let at = [i % b.n[0], i / b.n[0] % b.n[1], i / b.n[0] / b.n[1]];
                if (0..3).any(|k| at[k] == 0 || at[k] == b.n[k] - 1) {
                    assert!(b.far[i] > 0, "{p:?} {at:?}");
                }
            }
            // From outside it never says more than it is to the ball around it and through it.
            for way in [V(1.0, 0.0, 0.0), V(0.0, -1.0, 0.0), V(0.6, 0.0, 0.8), V(-0.57, 0.57, -0.57)] {
                let far = b.far(b.middle + way * (b.round + 20.0));
                assert!((8.0..=20.0 + b.round).contains(&far), "{p:?} {far}");
            }
        }
    }
    #[test]
    fn a_tile_goes_on_without_a_seam_and_fades_when_it_is_small() {
        for t in [Tile::Knit, Tile::Rib, Tile::Cable, Tile::Jersey, Tile::Cape, Tile::Twill, Tile::Flannel, Tile::Quilt, Tile::Fleece, Tile::Scales, Tile::Carrot] {
            for i in 0..40 {
                let v = i as f32 / 40.0;
                assert!((woven(t, 0.9999, v, 0.0) - woven(t, 1.0001, v, 0.0)).abs() < 0.05, "{t:?} {v}");
                assert!((woven(t, v, -0.0001, 0.0) - woven(t, v, 0.0001, 0.0)).abs() < 0.05, "{t:?} {v}");
            }
            let much = |dot: f32| (0..200).map(|i| woven(t, i as f32 * 0.137, i as f32 * 0.311, dot)).fold((1.0f32, 0.0f32), |m, v| (m.0.min(v), m.1.max(v)));
            let (far, near) = (much(1.0), much(0.0));
            assert!(far.1 - far.0 < 0.01 && near.1 - near.0 > 0.3, "{t:?} {far:?} {near:?}");
        }
    }
}
