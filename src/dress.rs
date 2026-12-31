//! What a cat can wear: eighteen things for each of three places and two more for the head, each with a colour of its own. They are built round the body it has right now, so they
//! fit every breed, from skinny to round, asleep, on the run or held by its scruff.
use crate::cat::{seen, BACK, FRONT, TRUNK};
use crate::cloth::{woven, Block, Piece, Tile};
use crate::solid::{blend, field, noise, Bone, Rgb, CLOTH, V};
use std::f32::consts::TAU;

pub struct Thing {
    /// What the settings file calls it.
    pub id: &'static str,
    pub en: &'static str,
    pub vi: &'static str,
    dye: u32,
    /// In coins, once and for all your cats. What costs nothing is there from the start.
    pub price: u32,
}
const fn thing(id: &'static str, en: &'static str, vi: &'static str, dye: u32, price: u32) -> Thing {
    Thing { id, en, vi, dye, price }
}
/// How many there are.
pub const MANY: usize = 56;
/// Three for each place, in the order of `SLOTS`, then fifteen more for each of them, and then hoods. New ones come last: where the others are does not
/// change.
#[rustfmt::skip]
pub const THINGS: [Thing; MANY] = [
    thing("beanie", "Beanie", "Nón len", 0xd9534a, 10),
    thing("straw", "Straw hat", "Mũ rơm", 0xe9c46a, 15),
    thing("bow", "Bow", "Nơ", 0xe86a92, 10),
    thing("bell", "Bell collar", "Vòng chuông", 0xd9534a, 0),
    thing("scarf", "Scarf", "Khăn quàng", 0x3a7ca5, 10),
    thing("tie", "Bow tie", "Nơ cổ", 0xe86a92, 10),
    thing("sweater", "Sweater", "Áo len", 0x4f8a5b, 20),
    thing("stripes", "Striped top", "Áo sọc", 0x3a7ca5, 15),
    thing("cape", "Cape", "Áo choàng", 0x7b5ea7, 25),
    // For the head.
    thing("coronet", "Crown", "Vương miện", 0xd9534a, 30),
    thing("wizard", "Wizard hat", "Mũ phù thủy", 0x7b5ea7, 25),
    thing("santa", "Santa hat", "Mũ Noel", 0xd9534a, 15),
    thing("party", "Party hat", "Nón sinh nhật", 0xe86a92, 10),
    thing("chef", "Chef's hat", "Mũ đầu bếp", 0xf2ece0, 15),
    thing("cowboy", "Cowboy hat", "Mũ cao bồi", 0xe8853a, 20),
    thing("cap", "Cap", "Mũ lưỡi trai", 0x3a7ca5, 10),
    thing("beret", "Beret", "Mũ nồi", 0xd9534a, 10),
    thing("tophat", "Top hat", "Mũ ảo thuật", 0x3b3a40, 25),
    thing("viking", "Viking helmet", "Mũ Viking", 0xe8853a, 25),
    thing("frog", "Frog hood", "Mũ ếch", 0x4f8a5b, 20),
    thing("pirate", "Pirate hat", "Mũ cướp biển", 0x3b3a40, 25),
    thing("flowers", "Flower crown", "Vòng hoa", 0xe86a92, 15),
    thing("headphones", "Headphones", "Tai nghe", 0xe86a92, 25),
    thing("nonla", "Leaf hat", "Nón lá", 0xe86a92, 15),
    // For the neck.
    thing("medal", "Medal", "Huy chương", 0x3a7ca5, 20),
    thing("pearls", "Pearls", "Ngọc trai", 0xf2ece0, 30),
    thing("lei", "Garland", "Vòng hoa lei", 0xe86a92, 15),
    thing("bandana", "Bandana", "Khăn tam giác", 0xd9534a, 10),
    thing("necktie", "Necktie", "Cà vạt", 0x3a7ca5, 10),
    thing("ruff", "Ruff", "Cổ bèo", 0xf2ece0, 15),
    thing("bib", "Bib", "Yếm cá", 0x3a7ca5, 10),
    thing("locket", "Heart locket", "Dây chuyền tim", 0xd9534a, 25),
    thing("fishtag", "Fish tag", "Thẻ tên cá", 0x3a7ca5, 10),
    thing("spikes", "Spiked collar", "Vòng gai", 0x3b3a40, 15),
    thing("camera", "Camera", "Máy ảnh", 0xe9c46a, 25),
    thing("moon", "Moon and star", "Trăng sao", 0xe9c46a, 25),
    thing("leaves", "Autumn leaves", "Lá mùa thu", 0xe8853a, 15),
    thing("boa", "Feather boa", "Khăn lông vũ", 0xe86a92, 20),
    thing("charm", "Lucky charm", "Túi bùa", 0xd9534a, 15),
    // For the body.
    thing("hoodie", "Hoodie", "Áo hoodie", 0x4f8a5b, 15),
    thing("raincoat", "Raincoat", "Áo mưa", 0xe9c46a, 15),
    thing("denim", "Denim jacket", "Áo khoác jean", 0x3a7ca5, 20),
    thing("plaid", "Plaid shirt", "Áo ca rô", 0xd9534a, 10),
    thing("hawaii", "Hawaiian shirt", "Áo Hawaii", 0x3a7ca5, 15),
    thing("puffer", "Puffer jacket", "Áo phao", 0xe8853a, 20),
    thing("yukata", "Yukata", "Áo yukata", 0x3a7ca5, 25),
    thing("brocade", "Brocade coat", "Áo gấm Tết", 0xd9534a, 25),
    thing("tutu", "Tutu", "Váy ba lê", 0xe86a92, 20),
    thing("bee", "Bee suit", "Áo ong", 0xe9c46a, 25),
    thing("angel", "Angel wings", "Cánh thiên thần", 0xf2ece0, 30),
    thing("dino", "Dino suit", "Áo khủng long", 0x4f8a5b, 25),
    thing("backpack", "Backpack", "Ba lô mèo", 0xd9534a, 20),
    thing("astronaut", "Spacesuit", "Áo phi hành gia", 0xf2ece0, 30),
    thing("turtle", "Turtle shell", "Mai rùa", 0x4f8a5b, 25),
    // For the head again.
    thing("assassin", "Assassin's hood", "Mũ trùm sát thủ", 0xf2ece0, 25),
    thing("overlord", "Overlord's hood", "Mũ trùm chúa tể", 0x4f8a5b, 25),
];
/// Where these fifteen begin.
const HEADS: usize = 9;
const NECKS: usize = 24;
const COATS: usize = 39;
const HOODS: usize = 54;
/// The place this is for.
pub const fn slot(i: usize) -> usize {
    if i < HEADS {
        i / 3
    } else if i < HOODS {
        (i - HEADS) / 15
    } else {
        0
    }
}
/// What there is to see of some of them is behind the cat. How it has to stand for that: to the side, and turned further.
pub fn turned(i: usize) -> (f32, f32) {
    match THINGS[i].id {
        "bee" | "angel" | "dino" => (1.0, 0.0),
        "backpack" | "turtle" => (1.0, TURN),
        _ => (0.0, 0.0),
    }
}
const TURN: f32 = -0.75;
/// Is it open in front?
pub fn cloak(i: usize) -> bool {
    THINGS[i].id == "cape"
}
/// Is it a top, with a hole for the neck?
pub fn hollow(i: usize) -> bool {
    slot(i) == 2 && !matches!(THINGS[i].id, "angel" | "backpack" | "turtle")
}
/// Does it have a hood over its head?
pub fn hooded(o: &Outfit) -> bool {
    o.worn(0).is_some_and(|i| i >= HOODS)
}
/// All that there is for this place.
pub fn of(place: usize) -> impl Iterator<Item = usize> {
    (0..MANY).filter(move |i| slot(*i) == place)
}
pub const SLOTS: [(&str, &str); 3] = [("Head", "Đầu"), ("Neck", "Cổ"), ("Body", "Thân")];
pub const DYES: [(u32, &str, &str); 9] = [
    (0xd9534a, "Red", "Đỏ"),
    (0xe8853a, "Orange", "Cam"),
    (0xe9c46a, "Yellow", "Vàng"),
    (0x4f8a5b, "Green", "Xanh lá"),
    (0x3a7ca5, "Blue", "Xanh biển"),
    (0x7b5ea7, "Purple", "Tím"),
    (0xe86a92, "Pink", "Hồng"),
    (0xf2ece0, "White", "Trắng"),
    (0x3b3a40, "Black", "Đen"),
];

/// A colour of one's own: once round all of them, and from nearly white over the full colour to nearly black. Both from 0 to 1.
pub fn mix(hue: f32, deep: f32) -> u32 {
    let light = 0.94 - 0.84 * deep.clamp(0.0, 1.0);
    let much = 0.70 * (1.0 - (2.0 * light - 1.0).abs());
    let part = |shift: f32| {
        let h = (hue + shift).rem_euclid(1.0) * 6.0;
        let v = light + much * (((h - 3.0).abs() - 1.0).clamp(0.0, 1.0) - 0.5);
        (v * 255.0).round() as u32
    };
    part(0.0) << 16 | part(2.0 / 3.0) << 8 | part(1.0 / 3.0)
}
/// Where about a colour is on these two.
pub fn unmix(c: u32) -> (f32, f32) {
    let [r, g, b] = rgb(c);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = (hi - lo).max(1e-4);
    let h = if hi == r {
        (g - b) / d
    } else if hi == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    ((h / 6.0).rem_euclid(1.0), ((0.94 - (hi + lo) / 2.0) / 0.84).clamp(0.0, 1.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outfit {
    /// Which of `THINGS`, for each place.
    on: [Option<u8>; 3],
    /// Everything keeps its colour, also in the wardrobe.
    dyes: [u32; MANY],
}
/// Nothing but its fur.
pub const BARE: Outfit = {
    let (mut dyes, mut i) = ([0; MANY], 0);
    while i < MANY {
        dyes[i] = THINGS[i].dye;
        i += 1;
    }
    Outfit { on: [None; 3], dyes }
};
impl Default for Outfit {
    fn default() -> Outfit {
        BARE
    }
}
pub fn known(id: &str) -> Option<usize> {
    THINGS.iter().position(|t| t.id == id)
}
fn colour_of(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)
}
impl Outfit {
    pub fn worn(&self, slot: usize) -> Option<usize> {
        self.on[slot].map(usize::from)
    }
    pub fn has(&self, i: usize) -> bool {
        self.worn(slot(i)) == Some(i)
    }
    pub fn any(&self) -> bool {
        self.first().is_some()
    }
    pub fn first(&self) -> Option<usize> {
        self.on.iter().flatten().next().map(|i| *i as usize)
    }
    /// One thing in this place, or nothing.
    pub fn wear(&mut self, place: usize, what: Option<usize>) {
        self.on[place] = what.filter(|i| slot(*i) == place).map(|i| i as u8);
    }
    pub fn dye(&self, i: usize) -> u32 {
        self.dyes[i]
    }
    pub fn paint(&mut self, i: usize, c: u32) {
        self.dyes[i] = c & 0xffffff;
    }
    /// The same cat with only this on: how it would look.
    pub fn only(&self, i: Option<usize>) -> Outfit {
        let mut o = Outfit { on: [None; 3], ..*self };
        if let Some(i) = i {
            o.wear(slot(i), Some(i));
        }
        o
    }
    /// What a picture of it depends on.
    pub fn key(&self) -> [u32; 3] {
        self.on.map(|i| i.map_or(0, |i| (i as u32 + 1) << 24 | self.dyes[i as usize]))
    }
    /// What it wears, each with its colour.
    pub fn write(&self) -> String {
        self.on.iter().flatten().map(|i| format!("{}:{:06x}", THINGS[*i as usize].id, self.dyes[*i as usize])).collect::<Vec<_>>().join(" ")
    }
    /// The colours of everything there is.
    pub fn write_dyes(&self) -> String {
        THINGS.iter().zip(self.dyes).map(|(t, c)| format!("{}:{c:06x}", t.id)).collect::<Vec<_>>().join(" ")
    }
    /// One of these words. Those that make no sense are passed over.
    pub fn read(&mut self, word: &str, puts_on: bool) {
        let (id, c) = word.split_once(':').unwrap_or((word, ""));
        let Some(i) = known(id) else { return };
        if let Some(c) = colour_of(c) {
            self.dyes[i] = c;
        }
        if puts_on {
            self.wear(slot(i), Some(i));
        }
    }
}

/// The cat that puts it on.
pub struct Fit<'a> {
    pub body: &'a [Bone],
    pub head: V,
    /// Forward, up, and to its right; and half the size of the head in these directions.
    pub skull: [V; 3],
    pub size: [f32; 3],
    /// Along its back, away from it, and to the side.
    pub spine: [V; 3],
    /// There is ground below it, at 0.
    pub floor: bool,
}

// Which thing a bone belongs to, and whether it is what goes with it: a rim, a bell, a ribbon.
pub const FIRST: u8 = 16;
fn part(i: usize, extra: bool) -> u8 {
    FIRST + i as u8 * 2 + extra as u8
}
/// Is it something to wear?
pub fn is(part: u8) -> bool {
    part >= FIRST
}
fn cross(a: V, b: V) -> V {
    V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}
/// How far along the back a top begins.
const HEM: f32 = 0.26;
const ROUND: usize = 14;
/// A bone from here on is a sleeve: twenty times more of this if all of it can be seen, and once if nothing.
const SLEEVE: f32 = 100.0;

impl Fit<'_> {
    fn on_head(&self, x: f32, y: f32, z: f32) -> V {
        self.head + self.skull[0] * x + self.skull[1] * y + self.skull[2] * z
    }
    /// Where the neck comes out below the head: a point, the way up to the head, and forward.
    fn throat(&self) -> (V, V, V, f32) {
        let neck = &self.body[1];
        let way = self.head - neck.a;
        let n = way.unit();
        let at = self.head - n * 14.5f32.min(way.len() * 0.62);
        let ahead = self.skull[0] - n * self.skull[0].dot(n);
        // Looking straight up or down there is no such way.
        let ahead = if ahead.len() < 0.2 { self.skull[1] * -1.0 } else { ahead };
        let ahead = (ahead - n * ahead.dot(n)).unit();
        (at, n, ahead, neck.ra + (neck.rb - neck.ra) * neck.part_way(at))
    }
    /// What is `r` thick stays above the ground: what would go through it lies on it, towards you.
    fn lies(&self, p: V, r: f32) -> V {
        let deep = r - p.dot(seen(V(0.0, 1.0, 0.0)));
        if self.floor && deep > 0.0 {
            p + seen(V(0.0, 1.0, 0.7)) * deep
        } else {
            p
        }
    }
    /// A ring of points `out` above its skin.
    fn ring(&self, out: f32) -> [V; ROUND] {
        let (at, n, ahead, r) = self.throat();
        self.around(at, n, ahead, r, out)
    }
    /// The same round anything: `at` in it, `n` through the ring and `ahead` to its first point.
    fn around(&self, at: V, n: V, ahead: V, r: f32, out: f32) -> [V; ROUND] {
        let side = cross(n, ahead);
        // Legs and tail go where they like.
        let trunk = &self.body[..self.body.partition_point(|b| b.limb() == 0)];
        let ways: [V; ROUND] = std::array::from_fn(|i| (i as f32 / ROUND as f32 * TAU).sin_cos()).map(|(s, c)| ahead * c + side * s);
        let far = ways.map(|way| {
            let mut d = r * 0.5;
            for _ in 0..14 {
                let deep = -field(trunk, at + way * d);
                if deep < 0.05 || d > r * 1.4 {
                    break;
                }
                d += (deep * 0.9).max(0.15);
            }
            d.min(r * 1.4)
        });
        // Cloth does not follow every bump.
        std::array::from_fn(|i| {
            let d = (far[(i + ROUND - 1) % ROUND] + far[i] * 2.0 + far[(i + 1) % ROUND]) / 4.0;
            at + ways[i] * (d.max(far[i] - 0.6) + out)
        })
    }
    fn hoop(&self, to: &mut Vec<Bone>, limb: u8, part: u8, out: f32, thick: f32, shift: V) -> [V; ROUND] {
        let all = self.ring(out).map(|p| p + shift);
        Fit::string(to, limb, part, &all, thick);
        all
    }
    fn string(to: &mut Vec<Bone>, limb: u8, part: u8, all: &[V; ROUND], thick: f32) {
        to.extend((0..ROUND).map(|i| Bone::new(limb, part, all[i], thick, all[(i + 1) % ROUND], thick, 0.6).span(i as f32, i as f32 + 1.0)));
    }
    /// The same with no corners: it goes round in a curve, with one more point between two.
    fn bend(to: &mut Vec<Bone>, limb: u8, part: u8, all: &[V; ROUND], thick: f32) {
        for i in 0..ROUND {
            let [a, b, c, d] = [ROUND - 1, 0, 1, 2].map(|k| all[(i + k) % ROUND]);
            let mid = (b + c) * 0.5625 - (a + d) * 0.0625;
            let at = i as f32;
            to.push(Bone::new(limb, part, b, thick, mid, thick, 0.3).span(at, at + 0.5));
            to.push(Bone::new(limb, part, mid, thick, c, thick, 0.3).span(at + 0.5, at + 1.0));
        }
    }
    fn band(&self, to: &mut Vec<Bone>, limb: u8, part: u8, out: f32, thick: f32, shift: V) -> [V; ROUND] {
        let all = self.ring(out).map(|p| p + shift);
        Fit::bend(to, limb, part, &all, thick);
        all
    }
    /// Something from Blender. It has three axes: out of the cat, up, and to the right.
    #[allow(clippy::too_many_arguments)]
    fn load(&self, to: &mut Vec<Bone>, limb: u8, part: u8, what: Piece, at: V, axes: [V; 3], by: [f32; 3]) {
        // What it has on its back is pressed into the fur when it lies on that.
        self.put(to, limb, part, what, at + self.clear(what, at, axes, by, 1.5), axes, by);
    }
    /// How far this has to go up to be no more than `deep` in the ground.
    fn clear(&self, what: Piece, at: V, axes: [V; 3], by: [f32; 3], deep: f32) -> V {
        let above = seen(V(0.0, 1.0, 0.0));
        let low = Block::of(what).filter(|_| self.floor).map_or(0.0, |b| b.lowest([0, 1, 2].map(|i| axes[i].dot(above) * by[i])) + at.dot(above));
        above * (-deep - low).max(0.0)
    }
    #[allow(clippy::too_many_arguments)]
    fn put(&self, to: &mut Vec<Bone>, limb: u8, part: u8, what: Piece, at: V, axes: [V; 3], by: [f32; 3]) {
        to.extend(Block::of(what).map(|b| Bone::block(limb, part, b, at, axes, by)));
    }
    /// How far this has to go along `way` until all of these points are so far out of the body.
    fn out(&self, way: V, points: &[(V, f32)], most: f32) -> V {
        let far = (0..4).fold(0.0f32, |far, _| far + points.iter().map(|(p, r)| r - field(self.body, *p + way * far)).fold(0.0, f32::max));
        // What is buried deeper than that, as in a cat that has curled up, stays there: it would hang in the air.
        way * (far * (1.0 - step(most, most * 1.6, far)))
    }
    /// Everything it wears, in the order of the limbs.
    pub fn sew(&self, o: &Outfit) -> Vec<Bone> {
        let mut to = vec![];
        for (place, i) in [2, 1, 0].into_iter().filter_map(|s| o.worn(s).map(|i| (s, i))) {
            let limb = CLOTH + (2 - place as u8) * 3;
            match i {
                0 => self.beanie(&mut to, limb),
                1 => self.straw(&mut to, limb),
                2 => {
                    // It leans back on the forehead, on one side, before the ear, and hangs down a little there.
                    let up = (self.skull[1] - self.skull[0] * 0.50).unit();
                    let (s, c) = 0.42f32.sin_cos();
                    let (up, side) = (up * c + self.skull[2] * s, self.skull[2] * c - up * s);
                    let axes = [cross(up, side), up, side];
                    self.put(&mut to, limb, part(2, false), Piece::Bow, self.on_head(self.size[0] * 0.62, self.size[1] * 0.84, self.size[2] * 0.46) + axes[0] * 0.7, axes, [1.0; 3]);
                }
                3 => {
                    let ring = self.hoop(&mut to, limb, part(3, false), 0.3, 1.5, V::default());
                    let (_, n, ahead, _) = self.throat();
                    let at = ring[0] + ahead * 1.6 - n * 4.2;
                    let at = at + self.out(ahead, &[(at, 2.4)], 4.0);
                    self.put(&mut to, limb + 1, part(3, true), Piece::Bell, at, [ahead, n, cross(ahead, n)], [1.0; 3]);
                }
                4 => self.scarf(&mut to, limb),
                5 => {
                    let ring = self.hoop(&mut to, limb, part(5, true), 0.0, 1.0, V::default());
                    let (_, n, ahead, _) = self.throat();
                    let (at, side) = (ring[0] + ahead * 1.4 - n * 0.6, cross(ahead, n));
                    let at = at + self.out(ahead, &[(at, 1.4), (at + side * 5.5, 1.3), (at - side * 5.5, 1.3)], 4.0);
                    self.put(&mut to, limb + 1, part(5, false), Piece::Tie, at, [ahead, n, side], [1.0; 3]);
                }
                8 => self.cape(&mut to, limb),
                6 | 7 => self.top(&mut to, limb, i),
                HEADS..NECKS => self.hats(&mut to, limb, i),
                NECKS..COATS => self.necks(&mut to, limb, i),
                COATS..HOODS => self.coats(&mut to, limb, i),
                _ => self.hoods(&mut to, limb, i, o.worn(1).is_none() && !o.worn(2).is_some_and(hollow)),
            }
        }
        to.into_iter().map(Bone::sleek).collect()
    }
    /// Its head beside the one that hats are made for.
    fn hat(&self) -> [f32; 3] {
        [self.size[0] / 14.2, self.size[1] / 14.4, self.size[2] / 16.4]
    }
    fn beanie(&self, to: &mut Vec<Bone>, limb: u8) {
        self.put(to, limb, part(0, false), Piece::Beanie, self.head, self.skull, self.hat());
    }
    fn straw(&self, to: &mut Vec<Bone>, limb: u8) {
        // Pushed back a little, so that it can look out below it.
        let (s, c) = 0.16f32.sin_cos();
        let (ahead, up) = (self.skull[0] * c + self.skull[1] * s, self.skull[1] * c - self.skull[0] * s);
        self.put(to, limb, part(1, false), Piece::Straw, self.on_head(-1.5, self.size[1] * 0.76, 0.0), [ahead, up, self.skull[2]], self.hat());
    }
    fn scarf(&self, to: &mut Vec<Bone>, limb: u8) {
        let (_, n, ahead, _) = self.throat();
        self.hoop(to, limb, part(4, false), 0.9, 2.5, n * 0.9);
        let low = self.hoop(to, limb, part(4, false), 1.2, 2.5, n * -2.3);
        let side = cross(ahead, n);
        // Two ends hang down from the knot, on the chest and not in it.
        let knot = low[ROUND - 1] + ahead * 1.0;
        self.put(to, limb + 1, part(4, true), Piece::Knot, knot, [ahead, n, side], [1.0; 3]);
        let clear = |p: V| (0..3).fold(p, |p, _| p + V(0.0, 0.0, (2.0 - field(self.body, p)).max(0.0)));
        // Down is down, whichever way the cat lies.
        let down = seen(V(0.0, -1.0, 0.0));
        for (i, (lean, long)) in [(0.22, 15.0), (-0.32, 11.5)].into_iter().enumerate() {
            let end = clear(self.lies(knot + (down + side * lean).unit() * long, 2.4));
            let way = (end - knot).unit();
            // It lies flat on what is below it.
            let mid = knot + way * (long * 0.6);
            let e = 1.0;
            let off = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)].iter().fold(V::default(), |s, k| s + *k * field(self.body, mid + *k * e));
            let off = off.unit() + ahead * 0.5;
            let off = off - way * off.dot(way);
            let off = if off.len() < 0.2 { cross(way, side) } else { off }.unit();
            let along = [0.35, 0.65, 0.95].map(|s| (knot + way * (long * s), 1.5));
            // The second one hangs behind the first.
            let at = knot + self.out(off, &along, 6.0) + off * (0.8 * (1 - i) as f32);
            self.put(to, limb + 1 + i as u8, part(4, true), Piece::End, at, [off, way * -1.0, cross(off, way * -1.0)], [1.0, long / 15.0, 1.0]);
        }
    }
    /// What lies over the trunk: each of its bones from there on, a little thicker.
    fn over(&self, from: f32, neck: f32, by: f32, shift: V, limb: u8, part: u8) -> Vec<Bone> {
        let (body, limb0) = (self.body, self.body.partition_point(|b| b.limb() == 0));
        let mut to = vec![body[0].cloth(limb, part, from, 1.0, by, shift), body[1].cloth(limb, part, 0.0, neck, by, shift), body[2].cloth(limb, part, 0.0, 1.0, by, shift)];
        let more: Vec<&Bone> = body[3..limb0].iter().filter(|b| b.part == TRUNK).collect();
        // A hump is made of three, and the first of them is behind the hem.
        let behind = if more.iter().filter(|b| !b.is_egg()).count() == 3 { more.len() - 3 } else { more.len() };
        to.extend(more.iter().enumerate().filter(|(i, _)| *i != behind || from == 0.0).map(|(_, b)| b.cloth(limb, part, 0.0, 1.0, by, shift)));
        to
    }
    fn top(&self, to: &mut Vec<Bone>, limb: u8, i: usize) {
        let knit = i == 6;
        let (by, neck) = if knit { (1.7, 0.42) } else { (1.2, 0.30) };
        self.shirt(to, limb, i, by, neck, 0.92);
        if knit {
            self.collar(to, limb, part(i, true), 2.4, 2.1);
        }
    }
    /// It covers the trunk from the hem to the neck, `by` thick, and the legs in front as far down as `long`, if they are to have sleeves.
    fn shirt(&self, to: &mut Vec<Bone>, limb: u8, i: usize, by: f32, neck: f32, long: f32) {
        let over = self.over(HEM, neck, by, V::default(), limb, part(i, false));
        let mut sleeves = vec![];
        for b in self.body.iter().filter(|b| long > 0.0 && b.part == FRONT && b.span.0 == 0.0) {
            let sleeve = b.cloth(limb, part(i, false), 0.0, long, by * 0.8, V::default()).soft(4.0);
            // Where a leg is drawn up into the top there is no end of a sleeve to be seen, only the top.
            let clear = step(0.0, 3.0, field(&over, sleeve.a + sleeve.along));
            let mark = SLEEVE * (1.0 + (clear * 20.0).round());
            sleeves.push(sleeve.span(mark, mark + 1.0));
        }
        to.extend(over);
        to.extend(sleeves);
    }
    fn cape(&self, to: &mut Vec<Bone>, limb: u8) {
        let up = self.spine[1];
        to.extend(self.over(0.0, 0.40, 0.9, up * 3.4, limb, part(8, false)));
        // It falls over the hips, and over the top of the thighs.
        let hip = &self.body[0];
        let from = hip.a + up * 3.0;
        let end = from - self.spine[0] * 7.0 + up * 0.5 + seen(V(0.0, -3.5, 0.0));
        to.push(Bone::new(limb, part(8, false), from, hip.ra + 0.8, self.lies(end, hip.ra * 0.86), hip.ra * 0.86, 5.0));
        to.extend(self.body.iter().filter(|b| b.part == BACK && b.span.0 == 0.0).map(|b| b.cloth(limb, part(8, false), 0.0, 0.3, 1.5, up * 1.6).soft(7.0)));
        let ring = self.hoop(to, limb + 1, part(8, false), 0.4, 1.9, self.throat().1 * -1.6);
        let (_, n, ahead, _) = self.throat();
        let at = ring[0] + ahead * 1.7 - n * 0.4;
        let side = cross(ahead, n);
        let at = at + self.out(ahead, &[(at, 1.2), (at - n * 2.4, 0.8)], 4.0);
        self.put(to, limb + 2, part(8, true), Piece::Clasp, at, [ahead, n, side], [1.0; 3]);
    }
    fn hats(&self, to: &mut Vec<Bone>, limb: u8, i: usize) {
        use Piece::*;
        let what = [Crown, Wizard, Santa, Party, Chef, Cowboy, Cap, Beret, Tophat, Viking, Frog, Pirate, Flowers, Headphones, Nonla][i - HEADS];
        if matches!(what, Frog | Headphones) {
            // Made round the middle of the head.
            return self.put(to, limb, part(i, false), what, self.head, self.skull, self.hat());
        }
        // The others lie on top of it, pushed back a little.
        let (s, c) = if matches!(what, Nonla | Cap) { 0.10f32 } else { 0.16 }.sin_cos();
        let (ahead, up) = (self.skull[0] * c + self.skull[1] * s, self.skull[1] * c - self.skull[0] * s);
        // The tip of this one comes down before the ear, not through it.
        let (s, c) = if what == Santa { 0.62f32 } else { 0.0 }.sin_cos();
        let (ahead, side) = (ahead * c - self.skull[2] * s, self.skull[2] * c + ahead * s);
        self.put(to, limb, part(i, false), what, self.on_head(-1.5, self.size[1] * 0.76, 0.0), [ahead, up, side], self.hat());
    }
    /// What of a hood falls over the shoulders: lower in front, and frayed all along its edge.
    fn mantle(&self, to: &mut Vec<Bone>, limb: u8, i: usize) {
        let (at, n, ahead, r) = self.throat();
        let row = |down: f32, out: f32, deep: f32, thick: f32| {
            let mut all = self.around(at - n * down, n, ahead, r, out);
            for (k, p) in all.iter_mut().enumerate() {
                let front = 0.5 + 0.5 * (k as f32 / ROUND as f32 * TAU).cos();
                *p = self.lies(*p - n * (deep * front * front), thick);
            }
            all
        };
        let mut low = [V::default(); ROUND];
        for (down, out, deep, thick) in [(0.4, 0.3, 0.3, 1.5), (2.4, 0.3, 0.8, 1.2)] {
            low = row(down, out, deep, thick);
            to.extend((0..ROUND).map(|k| Bone::new(limb, part(i, false), low[k], thick, low[(k + 1) % ROUND], thick, 2.4).span(k as f32, k as f32 + 1.0)));
        }
        for k in 0..ROUND {
            let (a, b) = (low[k], low[(k + 1) % ROUND]);
            let t = (a - b).unit();
            let out = cross(n, t).unit();
            // It hangs over the fur below it, not in it.
            let at = self.lies((a + b) * 0.5 - n * 0.8 + out * 0.7, 1.2);
            let lift = (0.6 - field(self.body, at - n * 2.4)).clamp(0.0, 2.4);
            let up = (n * 2.4 - out * lift).unit();
            self.put(to, limb, part(i, false), Piece::Fringe, at, [cross(up, t).unit(), up, t], [0.9, 0.9, (a - b).len() / 5.6 * 1.04]);
        }
        if i > HOODS {
            for k in [2, ROUND - 2] {
                let out = (low[k] - (at - n * 2.4)).unit();
                let side = cross(out, n).unit();
                self.put(to, limb + 2, part(i, false), Piece::Disc, low[k] + n * 0.8 + out * 2.0, [out, cross(side, out), side], [0.74; 3]);
            }
        }
    }
    /// If its neck is `bare` that lies round it, and else there would be too much there.
    fn hoods(&self, to: &mut Vec<Bone>, limb: u8, i: usize, bare: bool) {
        if bare {
            self.mantle(to, limb, i);
        }
        // It is wide, and some have cheeks that need more room still.
        let trunk = &self.body[..self.body.partition_point(|b| b.limb() == 0)];
        let far = (0..6).fold(self.size[2], |far, _| far - field(trunk, self.on_head(2.0, -5.5, far)));
        let [x, y, z] = self.hat();
        let (what, by) = ([Piece::Peaked, Piece::Deep][i - HOODS], [x * 1.05, y * 1.07, (z * 1.10).max((far + 2.2) / 17.4)]);
        // It gives way to the ground when the head lies on it.
        let at = self.head + self.clear(what, self.head, self.skull, by, 3.0);
        self.put(to, limb + 1, part(i, false), what, at, self.skull, by);
    }
    /// One of these from each point of a ring to the next, `size` times as large, and every other one a little different if there are `two`.
    #[allow(clippy::too_many_arguments)]
    fn garland(&self, to: &mut Vec<Bone>, limb: u8, i: usize, what: Piece, all: &[V; ROUND], n: V, size: f32, two: bool) {
        for k in 0..ROUND {
            let (a, b) = (all[k], all[(k + 1) % ROUND]);
            let t = (a - b).unit();
            let out = cross(n, t).unit();
            self.load(to, limb, part(i, two && k % 2 == 1), what, (a + b) * 0.5, [out, cross(t, out), t], [size, size, (a - b).len() / 5.6]);
        }
    }
    /// Under a cat that lies on its chest there is no room for what hangs there, with its middle at `mid`: it is gone in the fur.
    fn under(&self, at: V, mid: V) -> V {
        let gone = if self.floor { 1.0 - step(1.0, 4.5, mid.dot(seen(V(0.0, 1.0, 0.0)))) } else { 0.0 };
        let (from, n, ..) = self.throat();
        at + (from - n * 4.0 - at) * gone
    }
    /// It lies on the chest and hangs down from `knot`, `long` and `wide` to each side, and keeps `off` its skin.
    #[allow(clippy::too_many_arguments)]
    fn hang(&self, to: &mut Vec<Bone>, limb: u8, part: u8, what: Piece, knot: V, long: f32, wide: f32, off: f32) {
        self.drape(to, limb, part, what, knot, long, wide, off, 0.5);
    }
    /// It is gone in the fur when the point of it that is so far down gets to the ground.
    #[allow(clippy::too_many_arguments)]
    fn drape(&self, to: &mut Vec<Bone>, limb: u8, part: u8, what: Piece, knot: V, long: f32, wide: f32, off: f32, low: f32) {
        let (_, n, ahead, _) = self.throat();
        let side = cross(ahead, n);
        let clear = |p: V| (0..3).fold(p, |p, _| p + V(0.0, 0.0, (off - field(self.body, p)).max(0.0)));
        // Down is down, whichever way the cat lies, but not far from where the chest is.
        let down = (seen(V(0.0, -1.0, 0.0)) - n * 0.5).unit();
        let end = clear(self.lies(knot + down * long, off));
        let way = (end - knot).unit();
        let mid = knot + way * (long * 0.55);
        let out = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)].iter().fold(V::default(), |s, k| s + *k * field(self.body, mid + *k));
        let out = out.unit() * 0.6 + ahead;
        let out = out - way * out.dot(way);
        let out = if out.len() < 0.2 { cross(way, side) } else { out }.unit();
        let across = cross(out, way * -1.0);
        let points = [(0.15, 0.0), (0.5, 0.0), (0.95, 0.0), (0.3, 0.8), (0.3, -0.8)].map(|(s, w)| (knot + way * (long * s) + across * (wide * w) - out * (0.045 * (wide * w).powi(2)), off));
        let at = knot + self.out(out, &points, 9.0);
        let at = self.under(at, at + way * (long * low));
        self.put(to, limb, part, what, at, [out, way * -1.0, across], [1.0; 3]);
    }
    fn necks(&self, to: &mut Vec<Bone>, limb: u8, i: usize) {
        let (_, n, ahead, _) = self.throat();
        let side = cross(ahead, n);
        // What is loose hangs lower in front.
        let loose = |out: f32, deep: f32| {
            let mut all = self.ring(out);
            for (k, p) in all.iter_mut().enumerate() {
                let front = 0.5 + 0.5 * (k as f32 / ROUND as f32 * TAU).cos();
                *p = *p + n * (-0.8 - deep * front * front) + ahead * (0.25 * deep * front * front);
            }
            all
        };
        // A pendant: from there it is as far out as it has to be, for its middle and its lower end.
        let pendant = |to: &mut Vec<Bone>, what: Piece, at: V, long: f32, r: f32| {
            // It stays where it is fastened, and leans on the chest.
            let end = at - n * long;
            let lean = self.out(ahead, &[(end, r)], 6.0);
            let up = (at - end - lean).unit();
            let out = cross(up, side);
            let at = at + self.out(out, &[(at - up * (long * 0.5), r), (at - up * long, r)], 6.0);
            let at = self.under(at, at - up * (long * 0.5));
            self.put(to, limb + 1, part(i, true), what, at, [out, up, side], [1.0; 3]);
        };
        match i - NECKS {
            0 => {
                let ring = self.band(to, limb, part(i, false), 0.0, 1.0, n * -0.4);
                self.hang(to, limb + 1, part(i, true), Piece::Medal, ring[0] + ahead * 0.8 - n * 0.6, 14.0, 3.0, 1.0);
            }
            1 => {
                let all = loose(0.9, 2.2);
                self.garland(to, limb, i, Piece::Pearls, &all, n, 1.0, false);
                pendant(to, Piece::Pearl, all[0] + ahead * 0.4 - n * 0.9, 4.0, 1.8);
            }
            2 => self.garland(to, limb, i, Piece::Lei, &loose(1.4, 2.0), n, 1.0, true),
            3 => {
                let ring = self.band(to, limb, part(i, false), 0.5, 1.7, n * -0.8);
                self.hang(to, limb + 1, part(i, true), Piece::Bandana, ring[0] + ahead * 0.6 - n * 1.6, 9.0, 6.5, 0.9);
            }
            4 => {
                let ring = self.band(to, limb, part(i, false), 0.2, 1.3, n * -0.4);
                self.hang(to, limb + 1, part(i, true), Piece::Necktie, ring[0] + ahead * 1.3 - n * 0.9, 13.0, 2.4, 1.3);
            }
            5 => self.garland(to, limb, i, Piece::Ruff, &self.ring(0.4).map(|p| p - n * 1.4), n, 1.0, false),
            6 => {
                let ring = self.band(to, limb, part(i, false), 0.1, 1.0, n * -0.4);
                self.hang(to, limb + 1, part(i, true), Piece::Bib, ring[0] + ahead * 0.5 - n * 0.4, 9.5, 5.5, 0.9);
            }
            7 | 11 => {
                let all = loose(0.75, 2.6);
                self.garland(to, limb, i, Piece::Links, &all, n, 0.85, false);
                let (what, long, r) = if i - NECKS == 7 { (Piece::Locket, 6.5, 1.6) } else { (Piece::Moon, 7.5, 1.4) };
                pendant(to, what, all[0] + ahead * 0.7 - n * 0.4, long, r);
            }
            8 => {
                let ring = self.band(to, limb, part(i, false), 0.3, 1.5, V::default());
                pendant(to, Piece::Fishtag, ring[0] + ahead * 1.4 - n * 1.4, 5.5, 1.2);
            }
            9 => self.garland(to, limb, i, Piece::Spikes, &self.ring(0.5).map(|p| p - n * 0.3), n, 1.0, false),
            10 => {
                let ring = self.band(to, limb, part(i, false), 0.0, 0.9, n * -0.6);
                pendant(to, Piece::Camera, ring[0] + ahead * 0.6 - n * 1.3, 7.4, 2.0);
            }
            12 => self.garland(to, limb, i, Piece::Leaves, &loose(0.9, 1.6), n, 1.0, true),
            13 => self.garland(to, limb, i, Piece::Boa, &loose(0.8, 1.6), n, 1.0, false),
            _ => {
                let ring = self.band(to, limb, part(i, false), 0.0, 0.8, n * -0.4);
                pendant(to, Piece::Charm, ring[0] + ahead * 0.8 - n * 0.2, 9.0, 1.4);
            }
        }
    }
    /// A place on its back, so far from the hips to the shoulders, and `deep` in the cloth.
    fn back(&self, along: f32, deep: f32) -> V {
        let b = &self.body[0];
        let from = b.a + b.along * along;
        from + self.out(self.spine[1], &[(from, 0.0)], 90.0) - self.spine[1] * deep
    }
    /// Straps: one round the neck, and one round the chest.
    fn straps(&self, to: &mut Vec<Bone>, limb: u8, i: usize, thick: f32) {
        let b = &self.body[0];
        let (at, n, ahead, r) = self.throat();
        for (at, n, ahead, r) in [(at - n * 2.4, n, ahead, r), (b.a + b.along * 0.60, self.spine[0], self.spine[1], b.ra + (b.rb - b.ra) * 0.60)] {
            let all = self.around(at, n, ahead, r, 0.2);
            // Over the shoulders as well, which are no part of the trunk.
            let all = all.map(|p| {
                let way = (p - at).unit();
                let far = (0..3).fold(0.0f32, |far, _| far + (thick * 0.35 - field(self.body, p + way * far)).max(0.0));
                self.lies(p + way * far.min(1.6), thick)
            });
            Fit::bend(to, limb, part(i, false), &all, thick);
        }
    }
    /// A band round the neck of the top it has on, `down` from the throat: as high on the cloth everywhere.
    fn collar(&self, to: &mut Vec<Bone>, limb: u8, part: u8, down: f32, thick: f32) -> [V; ROUND] {
        let (at, n, ahead, r) = self.throat();
        let at = at - n * down;
        let first = to.partition_point(|b| b.limb() < limb);
        let ring = self.around(at, n, ahead, r, 0.0);
        let all = ring.map(|p| {
            let way = (p - at).unit();
            let far = (0..5).fold(0.0f32, |far, _| far + thick * 0.30 - field(&to[first..], p + way * far));
            self.lies(p + way * far.clamp(-1.0, 6.0), thick)
        });
        Fit::bend(to, limb + 1, part, &all, thick);
        all
    }
    /// Something sewn on to a top. What the cat puts over its chest is over that too.
    #[allow(clippy::too_many_arguments)]
    fn pin(&self, to: &mut Vec<Bone>, limb: u8, part: u8, what: Piece, knot: V, long: f32, wide: f32, off: f32) {
        let trunk = &self.body[..self.body.partition_point(|b| b.limb() == 0)];
        Fit { body: trunk, ..*self }.drape(to, limb, part, what, knot, long, wide, off, 0.8);
    }
    /// A hood that lies round the neck.
    fn hood(&self, to: &mut Vec<Bone>, limb: u8, i: usize, by: f32) {
        let (at, n, ahead, r) = self.throat();
        let at = at - n * 6.0;
        let all = self.around(at, n, ahead, r, by);
        let mid = all.iter().fold(V::default(), |m, p| m + *p) * (1.0 / ROUND as f32);
        let wide = all.iter().map(|p| (*p - mid).len()).sum::<f32>() / ROUND as f32 / 8.7;
        self.load(to, limb, part(i, false), Piece::Hood, mid - n * 0.8, [ahead, n, cross(ahead, n)], [wide, wide.max(1.0), wide]);
    }
    /// A pair of them, each turned to its own side so that it can be seen from the front.
    #[allow(clippy::too_many_arguments)]
    fn wings(&self, to: &mut Vec<Bone>, limb: u8, part: u8, what: Piece, at: V, turned: f32, size: f32) {
        let [along, up, side] = self.spine;
        let (s, c) = turned.sin_cos();
        for k in [1.0, -1.0] {
            let side = side * k;
            self.load(to, limb, part, what, at + side * 1.0, [along * c - side * s, up, side * c + along * s], [size; 3]);
        }
    }
    fn coats(&self, to: &mut Vec<Bone>, limb: u8, i: usize) {
        let (_, n, ahead, _) = self.throat();
        let (own, extra) = (part(i, false), part(i, true));
        let [along, up, side] = self.spine;
        let trunk = &self.body[0];
        // How large it is beside the one that these are made for.
        let big = ((trunk.ra + trunk.rb) / 29.0).clamp(0.8, 1.25);
        let front = |by: f32| self.ring(0.0)[0] + ahead * by;
        match i - COATS {
            0 => {
                self.shirt(to, limb, i, 1.9, 0.34, 0.92);
                self.hood(to, limb + 1, i, 1.6);
                self.pin(to, limb + 2, extra, Piece::Cords, front(1.6) - n * 2.8, 8.0, 2.5, 2.3);
            }
            1 => {
                self.shirt(to, limb, i, 2.1, 0.34, 0.92);
                self.hood(to, limb + 1, i, 1.6);
                self.pin(to, limb + 2, extra, Piece::Placket, front(1.8) - n * 3.2, 12.0, 1.4, 2.3);
            }
            2 => {
                self.shirt(to, limb, i, 1.7, 0.34, 0.92);
                self.collar(to, limb, extra, 2.4, 2.2);
                self.pin(to, limb + 2, extra, Piece::Placket, front(2.0) - n * 4.4, 12.0, 1.4, 1.9);
            }
            3 | 4 => {
                self.shirt(to, limb, i, 1.3, 0.34, if i - COATS == 3 { 0.92 } else { 0.55 });
                let ring = self.collar(to, limb, extra, 1.4, 1.3);
                self.pin(to, limb + 1, extra, Piece::Placket, ring[0] - n * 1.6, 12.0, 1.4, 1.5);
                self.pin(to, limb + 2, own, Piece::Collar, ring[0] + ahead * 1.1 + n * 0.4, 5.0, 5.0, 1.9);
            }
            5 => {
                self.shirt(to, limb, i, 3.1, 0.40, 0.92);
                self.collar(to, limb, extra, 2.2, 2.7);
            }
            6 => {
                self.shirt(to, limb, i, 1.6, 0.32, 0.88);
                self.collar(to, limb, extra, 1.8, 1.4);
                self.load(to, limb + 2, extra, Piece::Obi, self.back(0.30, -1.0), [along, up, side], [big; 3]);
            }
            7 => {
                self.shirt(to, limb, i, 1.6, 0.36, 0.92);
                self.collar(to, limb, extra, 1.4, 1.6);
                self.pin(to, limb + 2, extra, Piece::Placket, front(1.4) - n * 2.6, 12.0, 1.4, 1.8);
            }
            8 => {
                self.shirt(to, limb, i, 1.1, 0.28, 0.42);
                let s = 0.44;
                let all = self.around(trunk.a + trunk.along * s, along, up, trunk.ra + (trunk.rb - trunk.ra) * s, 0.8);
                let mid = all.iter().fold(V::default(), |m, p| m + *p) * (1.0 / ROUND as f32);
                let above = seen(V(0.0, 1.0, 0.0));
                for k in 0..ROUND {
                    let (a, b) = (all[k], all[(k + 1) % ROUND]);
                    let (at, t) = (self.lies((a + b) * 0.5, 1.6), (a - b).unit());
                    let out = cross(along, t).unit();
                    let out = if out.dot(at - mid) < 0.0 { out * -1.0 } else { out };
                    // On the ground it is pressed flat.
                    let falls = -out.dot(above);
                    let far = if self.floor && falls > 0.05 { ((at.dot(above) - 0.5) / falls / 8.4).clamp(0.22, 1.0) } else { 1.0 };
                    self.load(to, limb + 1, part(i, false), Piece::Tulle, at, [out, cross(t, out), t], [far, 1.0, (a - b).len() / 5.6]);
                }
            }
            9 => {
                self.shirt(to, limb, i, 1.8, 0.36, 0.70);
                self.collar(to, limb, extra, 1.2, 2.2);
                self.wings(to, limb + 2, extra, Piece::Beewing, self.back(0.42, -0.6), 0.35, 1.6 * big);
            }
            10 => {
                self.straps(to, limb, i, 1.0);
                self.wings(to, limb + 2, extra, Piece::Wing, self.back(0.44, 0.8), 0.95, 1.4 * big);
            }
            11 => {
                self.shirt(to, limb, i, 1.8, 0.44, 0.92);
                for (k, (s, size)) in [(-0.10, 0.75), (0.14, 1.0), (0.38, 1.2), (0.64, 1.15), (0.90, 0.9)].into_iter().enumerate() {
                    self.load(to, limb + 1 + (k % 2) as u8, extra, Piece::Plate, self.back(s, -1.4), [along, up, side], [size * big; 3]);
                }
            }
            12 => {
                self.straps(to, limb, i, 1.3);
                self.load(to, limb + 2, extra, Piece::Backpack, self.back(0.24, 0.8), [along, up, side], [big * 1.15; 3]);
            }
            13 => {
                self.shirt(to, limb, i, 2.6, 0.34, 0.92);
                self.collar(to, limb, extra, 2.0, 1.9);
                self.pin(to, limb + 1, own, Piece::Patch, front(2.6) - n * 3.6, 7.6, 2.8, 2.9);
                self.load(to, limb + 2, extra, Piece::Lifepack, self.back(0.28, -0.9), [along, up, side], [big; 3]);
            }
            _ => {
                self.straps(to, limb, i, 1.1);
                self.load(to, limb + 2, extra, Piece::Shell, self.back(0.24, 1.9), [along, up, side], [big * 1.08; 3]);
            }
        }
    }
}

/// Where a point is, for the pattern: along the back from the hips, up from it and to the side, and the same on the head.
pub struct Spot {
    pub p: V,
    pub spine: V,
    pub skull: V,
    /// The way there from the middle of its bone, in the axes of the head.
    pub off: V,
    /// How long the back is.
    pub long: f32,
    /// Units in one dot: fine patterns are not for small pictures.
    pub dot: f32,
}
const CREAM: Rgb = [0.97, 0.93, 0.84];
const GOLD: Rgb = [0.95, 0.72, 0.22];
fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}
fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// 1 on every other stripe.
fn stripe(u: f32, soft: f32) -> f32 {
    let d = (u - u.floor() - 0.5).abs();
    1.0 - step(0.25 - soft, 0.25 + soft, d)
}
/// The colour of what `bone` is a part of.
pub fn colour(o: &Outfit, bone: &Bone, at: &Spot) -> Rgb {
    let (i, extra) = (((bone.part - FIRST) / 2) as usize, (bone.part - FIRST) % 2 == 1);
    let own = rgb(o.dye(i));
    let light = own[0] * 0.3 + own[1] * 0.6 + own[2] * 0.1;
    // Something that can be seen beside its own colour.
    let other = if light > 0.82 { blend(own, [0.45, 0.42, 0.42], 0.55) } else { CREAM };
    let darker = |c: Rgb, by: f32| c.map(|v| v * (1.0 - by));
    if i >= HEADS {
        return more(i, extra, bone, at, own, other);
    }
    if let Some((tint, lit)) = bone.ink(at.p) {
        // Deep between two threads there is still some light. Small pictures have no room for threads.
        let calm = step(0.6, 1.8, at.dot);
        let lit = 0.40 + 0.60 * (lit + (0.85 - lit) * calm).powf(0.8);
        let (a, b) = match i {
            1 => (own, rgb(0xb5453c)),
            2 => (own, darker(own, 0.22)),
            3 => (GOLD, [0.22, 0.13, 0.03]),
            8 => (GOLD, [0.50, 0.29, 0.06]),
            _ => (own, other),
        };
        let c = darker(blend(a, b, tint), 1.0 - lit);
        if !matches!(i, 3 | 8) {
            return c;
        }
        // Metal: the lamp and the window behind you are in it.
        let n = (at.p - bone.a).unit();
        let gleam = if i == 3 { step(0.90, 0.985, n.dot(V(-0.264, 0.413, 0.872))) * 0.75 + step(0.5, 0.95, n.dot(V(0.55, -0.62, 0.56))) * 0.16 } else { 0.0 };
        return blend(c, [1.0, 0.97, 0.86], gleam * (1.0 - tint) * lit);
    }
    // Knitted: how much light the threads leave.
    let knit = |c: Rgb, t: Tile, u: f32, v: f32, size: f32| darker(c, 0.62 * (1.0 - woven(t, u, v, at.dot / size)));
    let h = bone.span.0 + (bone.span.1 - bone.span.0) * bone.part_way(at.p);
    // Once round the trunk, a leg, or the thick of a scarf.
    let trunk = at.spine.1.atan2(at.spine.2) / TAU;
    let leg = at.off.0.atan2(at.off.2) / TAU;
    let thick = {
        let away = at.skull.0.hypot(at.skull.2).max(0.1);
        at.off.1.atan2((at.off.0 * at.skull.0 + at.off.2 * at.skull.2) / away) / TAU
    };
    match (i, extra) {
        // Leather, with a seam along both of its edges.
        (3, false) => {
            let seam = (1.0 - step(0.035, 0.06, (thick.abs() - 0.13).abs())) * stripe(h * 1.5, 0.1) * (1.0 - step(0.5, 1.2, at.dot));
            blend(darker(own, 0.10 * noise(at.p * 1.7)), other, seam * 0.8)
        }
        (5, true) => darker(own, 0.24),
        (4, _) => knit(own, Tile::Knit, thick * 1.0, h * 0.5, 8.0),
        (6, true) => knit(other, Tile::Rib, h, thick * 2.0, 5.0),
        (6 | 7, false) => {
            // How much of a sleeve this is, and how far down on it.
            let (sleeve, h) = if bone.span.0 >= SLEEVE { (((bone.span.0 / SLEEVE).round() - 1.0) / 20.0, h - bone.span.0) } else { (0.0, 0.0) };
            let edge = 1.0 - step(HEM * at.long - 3.2, HEM * at.long - 2.6, at.spine.0);
            // Below its first third, and there without an edge.
            let sleeve = sleeve * step(0.25, 0.45, h);
            let top = |c: Rgb| if i == 6 { knit(c, Tile::Cable, trunk * 6.0, at.spine.0 / 17.0, 17.0) } else { knit(c, Tile::Jersey, trunk * 10.0, at.spine.0 / 10.5, 10.5) };
            let (body, arm) = if i == 6 {
                let ribs = |u: f32, v: f32| knit(other, Tile::Rib, u, v, 9.0);
                (blend(top(own), ribs(trunk * 12.0, at.spine.0 / 9.0), edge), blend(knit(own, Tile::Knit, leg * 3.0, h * 1.8, 11.0), ribs(leg * 4.0, h * 1.8), step(0.70, 0.74, h)))
            } else {
                let striped = |v: f32| blend(own, other, stripe(v, 0.05));
                (top(striped(at.spine.0 * 0.15 + 0.2)), knit(striped(h * 3.0), Tile::Jersey, leg * 3.0, h * 2.0, 9.0))
            };
            blend(body, arm, sleeve)
        }
        // Folds that run along it, and little paws embroidered all over it.
        (8, false) => {
            let (u, v) = (trunk * 5.0, at.spine.0 / 21.0);
            let collar = bone.span.1 - bone.span.0 == 1.0 && bone.ra < 3.0;
            if collar {
                return darker(own, 0.10);
            }
            let paw = woven(Tile::Paws, u, v, at.dot / 21.0);
            let cloth = darker(own, 0.42 * (1.0 - woven(Tile::Cape, u, v * 0.5, at.dot / 21.0)));
            blend(cloth, blend(GOLD, other, 0.35), paw * 0.8)
        }
        _ => own,
    }
}

/// One of the four colours of a thing from Blender: yours, darker or lighter, some of another one in it, or always the same.
#[derive(Clone, Copy)]
enum Ink {
    Own,
    Deep(f32),
    Pale(f32),
    With(u32, f32),
    Is(u32),
}
use Ink::*;
/// Which they are, and how much each of them shines.
type Inks = [(Ink, f32); 4];
const GOLDEN: (Ink, f32) = (Is(0xf2b838), 0.8);
const STEEL: (Ink, f32) = (Is(0xc3c9d3), 0.8);
const IVORY: (Ink, f32) = (Is(0xf7edd6), 0.0);
const SNOW: (Ink, f32) = (Is(0xfaf6ee), 0.0);
const COAL: (Ink, f32) = (Is(0x26242a), 0.25);
const NONE: (Ink, f32) = (Own, 0.0);
const OWN: (Ink, f32) = (Own, 0.0);
#[rustfmt::skip]
const HAT_INKS: [Inks; 15] = [
    [OWN, GOLDEN, (Is(0x3f6fc4), 0.8), SNOW],
    [OWN, (Deep(0.36), 0.0), GOLDEN, NONE],
    [OWN, SNOW, NONE, NONE],
    [OWN, (Is(0xf6d95c), 0.0), SNOW, NONE],
    [OWN, (Deep(0.16), 0.0), (Is(0xd9534a), 0.0), NONE],
    [(With(0x8a5a34, 0.45), 0.0), (Is(0x51301d), 0.1), GOLDEN, NONE],
    [OWN, IVORY, NONE, NONE],
    [OWN, (Is(0x452825), 0.1), GOLDEN, NONE],
    [(Own, 0.12), (Is(0xc23b3b), 0.15), SNOW, NONE],
    [(With(0x7a4a28, 0.55), 0.0), STEEL, (Is(0xf3e6c8), 0.2), GOLDEN],
    [OWN, (Is(0xfdfcf8), 0.5), (Is(0x1d1b20), 0.5), (Is(0xf29aa6), 0.0)],
    [OWN, (Is(0xf2b838), 0.3), SNOW, (Is(0x1d1b20), 0.0)],
    [OWN, SNOW, (Is(0xf2c84b), 0.0), (Is(0x5c9950), 0.0)],
    [(Own, 0.45), COAL, (Pale(0.6), 0.45), STEEL],
    [OWN, (Is(0xecd9a6), 0.0), (Is(0xb48a4c), 0.1), (Is(0xf2c84b), 0.0)],
];
/// The cloth, its seam, its inside, and gold.
const HOOD_INKS: [Inks; 2] = [[OWN, (Deep(0.20), 0.0), (Deep(0.45), 0.0), GOLDEN]; 2];
/// What goes round the neck, and what hangs from it. Only one of the two may be of Blender.
#[rustfmt::skip]
const NECK_INKS: [[Inks; 2]; 15] = [
    [[OWN; 4], [OWN, IVORY, GOLDEN, (Is(0xc98a1c), 0.6)]],
    [[(With(0xfbf4ea, 0.25), 0.7), GOLDEN, NONE, NONE]; 2],
    [[OWN, NONE, (Is(0xf2c84b), 0.0), (Is(0x5c9950), 0.0)], [SNOW, NONE, (Is(0xf2c84b), 0.0), (Is(0x5c9950), 0.0)]],
    [[OWN, IVORY, NONE, NONE]; 2],
    [[OWN, IVORY, GOLDEN, (Deep(0.30), 0.0)]; 2],
    [[OWN, (Is(0xe86a92), 0.0), (Is(0xe86a92), 0.0), NONE]; 2],
    [[(Pale(0.45), 0.0), SNOW, (Is(0xf08c3a), 0.0), (Is(0x26242a), 0.0)]; 2],
    [[OWN, GOLDEN, NONE, NONE], [(Own, 0.85), GOLDEN, NONE, NONE]],
    [[OWN; 4], [OWN, GOLDEN, (Is(0x6e450d), 0.0), STEEL]],
    [[(Own, 0.1), STEEL, (Pale(0.35), 0.0), NONE]; 2],
    [[COAL; 4], [(Own, 0.25), COAL, (Is(0x5a9ad0), 1.0), STEEL]],
    [[OWN, STEEL, NONE, NONE], [(Own, 0.6), (Is(0xd6dbe6), 0.6), (Is(0x9aa3ba), 0.2), NONE]],
    [[OWN, (Is(0xc9473a), 0.0), (Is(0xeeb93f), 0.0), (Is(0x86332a), 0.3)], [(Is(0xc9473a), 0.0), (Is(0xeeb93f), 0.0), OWN, (Is(0x86332a), 0.3)]],
    [[OWN, (Pale(0.45), 0.0), NONE, NONE]; 2],
    [[SNOW; 4], [OWN, (Is(0xf2c84b), 0.3), SNOW, SNOW]],
];
#[rustfmt::skip]
const COAT_INKS: [[Inks; 2]; 15] = [
    [[OWN, (Deep(0.28), 0.0), NONE, NONE], [IVORY, STEEL, NONE, NONE]],
    [[(Own, 0.35), (Deep(0.22), 0.0), NONE, NONE], [(Own, 0.35), (Deep(0.25), 0.0), COAL, (Is(0xc3c9d3), 0.0)]],
    [[OWN; 4], [(Deep(0.12), 0.0), (Is(0xe8a04a), 0.0), GOLDEN, (Is(0x6e450d), 0.0)]],
    [[(Own, 0.0), IVORY, NONE, NONE], [(Deep(0.10), 0.0), IVORY, IVORY, (Is(0x6b5a48), 0.0)]],
    [[OWN, SNOW, NONE, NONE], [(Deep(0.08), 0.0), (Pale(0.4), 0.0), (Is(0xb98a52), 0.2), (Is(0x5e3f1c), 0.0)]],
    [[OWN; 4]; 2],
    [[OWN; 4], [(Is(0xd8493f), 0.0), (Is(0xf2c84b), 0.2), NONE, NONE]],
    [[OWN; 4], [(Deep(0.10), 0.1), (Is(0xf2c84b), 0.3), GOLDEN, (Is(0x8a5510), 0.0)]],
    [[OWN, (Pale(0.55), 0.0), SNOW, GOLDEN]; 2],
    [[OWN; 4], [OWN, (Is(0xdcecf6), 0.5), (Is(0x3b2d22), 0.1), NONE]],
    [[OWN; 4], [OWN, (Deep(0.14), 0.0), (Pale(0.55), 0.0), NONE]],
    [[OWN; 4], [(Is(0xeeb93f), 0.0), (Deep(0.30), 0.0), NONE, NONE]],
    [[OWN; 4], [OWN, (Is(0x51301d), 0.1), (Is(0xf5dba4), 0.0), GOLDEN]],
    [[SNOW, (Is(0x24406c), 0.0), (Is(0xe8853a), 0.0), NONE], [OWN, (Is(0x465062), 0.1), (Is(0xe8853a), 0.3), STEEL]],
    [[OWN; 4], [(Own, 0.35), (Deep(0.52), 0.1), (Pale(0.28), 0.35), (Is(0xc9a45a), 0.2)]],
];
fn inked(k: Ink, own: Rgb) -> Rgb {
    match k {
        Own => own,
        Deep(by) => own.map(|v| v * (1.0 - by)),
        Pale(by) => blend(own, [1.0, 0.98, 0.94], by),
        With(c, by) => blend(own, rgb(c), by),
        Is(c) => rgb(c),
    }
}
/// The coarse cloth of a hood that has been out in all weathers: bleached here and there, and with the dust of the road along its edges.
fn faded(c: Rgb, at: &Spot) -> Rgb {
    let q = at.skull;
    let threads = 1.0 - woven(Tile::Twill, q.1.atan2(q.2) / TAU * 20.0, q.0 / 5.0, at.dot / 5.0);
    let c = c.map(|v| v * (1.0 - 0.30 * threads));
    let spots = step(0.42, 0.78, noise(q * 0.16) * 0.7 + noise(q * 0.55 + V(7.0, 3.0, 5.0)) * 0.3);
    let edge = step(1.0, 9.0, q.0) * 0.5 + step(-8.0, -24.0, q.1) * 0.5;
    let dust = (edge * (0.35 + 0.65 * noise(q * 0.45 + V(2.0, 9.0, 4.0)))).min(1.0);
    blend(blend(c, [0.80, 0.77, 0.70], 0.16 * spots), [0.47, 0.38, 0.28], 0.42 * dust)
}
/// How bright the lamp, and the window behind you, are in something smooth.
fn gleam(n: V) -> f32 {
    step(0.90, 0.985, n.dot(V(-0.264, 0.413, 0.872))) * 0.75 + step(0.5, 0.95, n.dot(V(0.55, -0.62, 0.56))) * 0.16
}
/// The same for those that came later.
fn more(i: usize, extra: bool, bone: &Bone, at: &Spot, own: Rgb, other: Rgb) -> Rgb {
    let darker = |c: Rgb, by: f32| c.map(|v| v * (1.0 - by));
    if let Some((much, lit)) = bone.inks(at.p) {
        let calm = step(0.6, 1.8, at.dot);
        let lit = 0.40 + 0.60 * (lit + (0.85 - lit) * calm).powf(0.8);
        let inks = match i {
            HEADS..NECKS => &HAT_INKS[i - HEADS],
            NECKS..COATS => &NECK_INKS[i - NECKS][extra as usize],
            COATS..HOODS => &COAT_INKS[i - COATS][extra as usize],
            _ => &HOOD_INKS[i - HOODS],
        };
        let all = much.iter().sum::<f32>().max(1e-3);
        let (mut c, mut shine) = ([0.0; 3], 0.0);
        for (w, (k, s)) in much.iter().zip(inks).filter(|w| *w.0 > 0.0) {
            let of = inked(*k, own);
            (0..3).for_each(|j| c[j] += of[j] * w / all);
            shine += s * w / all;
        }
        let c = darker(c, 1.0 - lit);
        if shine < 0.02 {
            return if i < HOODS { c } else { faded(c, at) };
        }
        let e = 0.25;
        let n = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)].iter().fold(V::default(), |s, k| s + *k * bone.far(at.p + *k * e));
        return blend(c, [1.0, 0.98, 0.92], gleam(n.unit()) * shine * lit);
    }
    let h = bone.span.0 + (bone.span.1 - bone.span.0) * bone.part_way(at.p);
    let thick = {
        let away = at.skull.0.hypot(at.skull.2).max(0.1);
        at.off.1.atan2((at.off.0 * at.skull.0 + at.off.2 * at.skull.2) / away) / TAU
    };
    let lit = |c: Rgb, t: Tile, u: f32, v: f32, size: f32, deep: f32| darker(c, deep * (1.0 - woven(t, u, v, at.dot / size)));
    if i < COATS {
        return match i - NECKS {
            // Leather with a seam, like that of the bell.
            8 => {
                let seam = (1.0 - step(0.035, 0.06, (thick.abs() - 0.13).abs())) * stripe(h * 1.5, 0.1) * (1.0 - step(0.5, 1.2, at.dot));
                blend(darker(own, 0.10 * noise(at.p * 1.7)), other, seam * 0.8)
            }
            6 => rgb(0xfaf6ee),
            10 => rgb(0x2c2a30),
            14 => lit(rgb(0xf7f2e8), Tile::Rib, h, thick * 2.0, 5.0, 0.4),
            0 => blend(own, rgb(0xf7edd6), 1.0 - step(0.05, 0.08, thick.abs())),
            _ => darker(own, 0.10 + 0.10 * noise(at.p * 1.1)),
        };
    }
    if i >= HOODS {
        // It lies in folds.
        return faded(darker(own, 0.27 * (0.80 - woven(Tile::Cape, h / ROUND as f32 * 3.0, at.skull.1 / 42.0, at.dot / 21.0)).max(0.0)), at);
    }
    let k = i - COATS;
    // The bands round the neck, and straps.
    if extra || matches!(k, 10 | 12 | 14) {
        return match k {
            2 => lit(rgb(0xf5ead2), Tile::Fleece, h * 0.75, thick * 1.6, 7.0, 0.6),
            9 => lit(rgb(0xf5ead2), Tile::Fleece, h * 0.75, thick * 1.6, 7.0, 0.6),
            3 | 4 => own,
            5 => lit(own, Tile::Quilt, h * 0.35, thick + 0.25, 12.0, 0.5),
            6 => rgb(0xf7f2e8),
            7 => blend(darker(own, 0.12), rgb(0xf2c84b), 1.0 - step(0.045, 0.07, (thick.abs() - 0.10).abs())),
            10 => blend(own, rgb(0xd9c58a), 0.5),
            12 => {
                let seam = (1.0 - step(0.035, 0.06, (thick.abs() - 0.13).abs())) * stripe(h * 1.5, 0.1) * (1.0 - step(0.5, 1.2, at.dot));
                blend(rgb(0x5f3a22), rgb(0xe8c48a), seam * 0.8)
            }
            13 => {
                let n = (at.p - bone.axis(at.p)).unit();
                blend(blend(rgb(0xc3c9d3), rgb(0xe8853a), 1.0 - step(0.05, 0.07, thick.abs())), [1.0; 3], gleam(n) * 0.8)
            }
            14 => darker(rgb(0x8a6a3a), 0.15 * noise(at.p * 1.7)),
            _ => own,
        };
    }
    // The cloth: where on it, in units round the trunk or the leg, and along it.
    let trunk = at.spine.1.atan2(at.spine.2) / TAU;
    let leg = at.off.0.atan2(at.off.2) / TAU;
    let (sleeve, h) = if bone.span.0 >= SLEEVE { (((bone.span.0 / SLEEVE).round() - 1.0) / 20.0, h - bone.span.0) } else { (0.0, 0.0) };
    let sleeve = sleeve * step(0.25, 0.45, h);
    let hem = 1.0 - step(HEM * at.long - 3.2, HEM * at.long - 2.7, at.spine.0);
    let cuff = step(0.80, 0.83, h);
    let smooth = || (at.p - bone.axis(at.p)).unit();
    let dark = rgb(0x2a2422);
    // `turn` round it, which is `round` units, `v` along it, and how much this is the edge.
    let cloth = |turn: f32, round: f32, v: f32, edge: f32| -> Rgb {
        let tile = |t: Tile, size: f32| (t, turn * (round / size).round().max(1.0), v / size, size);
        let relief = |c: Rgb, t: Tile, size: f32, deep: f32| {
            let (t, u, v, size) = tile(t, size);
            lit(c, t, u, v, size, deep)
        };
        let mask = |t: Tile, size: f32| {
            let (t, u, v, size) = tile(t, size);
            woven(t, u, v, at.dot / size)
        };
        match k {
            0 => blend(relief(own, Tile::Jersey, 10.5, 0.55), relief(darker(own, 0.24), Tile::Rib, 7.0, 0.55), edge),
            1 => {
                let band = stripe((v - 0.6 * at.long) / 60.0 + 0.5, 0.004) * (1.0 - step(1.3, 1.6, (v - 0.62 * at.long).abs()));
                blend(blend(blend(own, darker(own, 0.18), edge), rgb(0xe9edf2), band), [1.0; 3], gleam(smooth()) * 0.45)
            }
            2 => {
                let c = relief(blend(own, rgb(0x3b5876), 0.18), Tile::Twill, 5.0, 0.42);
                let line = if round > 60.0 { (v - HEM * at.long + 2.2).abs().min((v - HEM * at.long + 1.2).abs()) } else { (h - 0.82).abs().min((h - 0.87).abs()) * 18.0 };
                blend(c, rgb(0xe8a04a), (1.0 - step(0.16, 0.34, line)) * stripe(turn * (round / 1.6).round(), 0.12) * (1.0 - step(0.5, 1.4, at.dot) * 0.6))
            }
            3 => {
                let n = (round / 10.5).round();
                let bars = |u: f32| (stripe(u, 0.03), 1.0 - step(0.03, 0.05, (u - u.floor() - 0.02).abs()));
                let ((a, x), (b, y)) = (bars(turn * n), bars(v / 10.5));
                let c = blend(own, dark, (a + b) * 0.36);
                relief(blend(c, other, (x + y).min(1.0) * 0.6), Tile::Flannel, 6.0, 0.8)
            }
            4 => {
                let c = blend(own, rgb(0x2f6b4a), step(0.35, 0.65, mask(Tile::Fronds, 27.0)) * 0.75);
                blend(c, rgb(0xfbeee0), step(0.35, 0.65, mask(Tile::Hibiscus, 27.0)))
            }
            5 => {
                let c = relief(own, Tile::Quilt, 15.0, 0.62);
                blend(blend(c, darker(own, 0.25), edge * 0.6), [1.0; 3], gleam(smooth()) * 0.18)
            }
            6 => {
                let lines = 1.0 - step(0.35, 0.65, mask(Tile::Waves, 15.0));
                let c = blend(own, other, lines * 0.9);
                let c = blend(c, darker(own, 0.3), edge);
                // The sash.
                let sash = if round > 60.0 { 1.0 - step(4.2, 4.5, (v - 0.48 * at.long).abs()) } else { 0.0 };
                let gold = 1.0 - step(0.35, 0.6, (v - 0.48 * at.long).abs());
                blend(c, blend(rgb(0xd8493f), rgb(0xf2c84b), gold), sash)
            }
            7 => {
                let gold = step(0.35, 0.65, mask(Tile::Brocade, 21.0)).max(edge * stripe(turn * (round / 3.0).round(), 0.08));
                blend(blend(own, darker(own, 0.2), edge), rgb(0xf2c84b), gold * 0.9)
            }
            8 => blend(darker(own, 0.05), [1.0; 3], gleam(smooth()) * 0.12),
            9 => relief(blend(own, dark, stripe(v / 11.0 + 0.15, 0.03)), Tile::Fleece, 9.0, 0.5),
            11 => {
                let belly = if round > 60.0 { 1.0 - step(0.070, 0.085, (turn + 0.25).abs()) } else { 0.0 };
                blend(relief(own, Tile::Scales, 11.0, 0.8), darker(rgb(0xf4dc9a), 0.22 * stripe(v / 3.4, 0.08)), belly)
            }
            _ => {
                let c = relief(own, Tile::Quilt, 17.0, 0.40);
                let band = if round > 60.0 { edge } else { 1.0 - step(0.055, 0.065, (h - 0.62).abs()) };
                blend(c, rgb(0xe8853a), band)
            }
        }
    };
    if sleeve <= 0.0 {
        return cloth(trunk, 82.0, at.spine.0, hem);
    }
    let arm = cloth(leg, 38.0, h * 19.0, cuff);
    if sleeve >= 1.0 {
        return arm;
    }
    blend(cloth(trunk, 82.0, at.spine.0, hem), arm, sleeve)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_thing_in_each_place_and_every_colour_is_kept() {
        let mut o = BARE;
        assert!(!o.any() && o.write().is_empty());
        o.wear(0, Some(0));
        o.wear(0, Some(2));
        o.wear(2, Some(7));
        // That does not belong there.
        o.wear(1, Some(8));
        assert!(!o.has(0) && o.has(2) && o.has(7) && o.worn(1).is_none());
        o.paint(2, 0x123456);
        o.wear(0, None);
        o.wear(0, Some(2));
        assert_eq!(o.dye(2), 0x123456);
        let mut new = BARE;
        o.write_dyes().split_whitespace().for_each(|w| new.read(w, false));
        assert!(!new.any());
        o.write().split_whitespace().for_each(|w| new.read(w, true));
        assert_eq!(new, o);
        ["crown:ffffff", "bow:red", "bow:12", ":", ""].iter().for_each(|w| new.read(w, false));
        assert_eq!(new, o);
        assert!(new.key() != BARE.key());
        assert!(BARE.only(Some(4)).has(4) && !o.only(None).any());
    }
    #[test]
    fn any_colour_can_be_mixed_and_found_again() {
        for (i, j) in (0..24).flat_map(|i| (1..10).map(move |j| (i as f32 / 24.0, j as f32 / 10.0))) {
            let (h, d) = unmix(mix(i, j));
            assert!((h - i).abs().min(1.0 - (h - i).abs()) < 0.02 && (d - j).abs() < 0.01, "{i} {j}: {h} {d}");
        }
        let [red, green, blue] = [0.0, 1.0 / 3.0, 2.0 / 3.0].map(|h| mix(h, 0.5));
        assert!(red >> 16 > 200 && green >> 8 & 255 > 200 && blue & 255 > 200, "{red:06x} {green:06x} {blue:06x}");
        assert!(DYES.iter().all(|d| [unmix(d.0).0, unmix(d.0).1].iter().all(|v| (0.0..=1.0).contains(v))));
    }
    #[test]
    fn its_places_are_in_order() {
        assert!((0..MANY).all(|i| known(THINGS[i].id) == Some(i) && DYES.iter().any(|d| d.0 == THINGS[i].dye)));
        for place in 0..3 {
            assert!(of(place).count() == [20, 18, 18][place] && of(place).all(|i| slot(i) == place));
        }
        // The bell is a present. In every place there is something for what you have at first, and nothing is dear.
        assert!(THINGS.iter().all(|t| (10..=30).contains(&t.price) || t.id == "bell" && t.price == 0));
        for place in 0..3 {
            let all = || of(place).map(|i| THINGS[i].price).filter(|p| *p > 0);
            assert!(all().min() <= Some(crate::clock::GIFT) && all().max() == Some(30), "{place}");
        }
    }
}
