//! How you like the playroom: nine places in it, each with a style and a colour of its own, and the colour of the cat's cushion. The pictures lie ready in `res/room`, in two
//! layers: what keeps its colour, and what is painted grey and takes yours when the room is put together here.
use crate::diorama::{seen_at, tone, Frame, Picture, GREY, HIGH, LEFT, TOP, WIDE};
use crate::pen::{bx, Box2};
use crate::solid::{noise, V};
use crate::{config, sheet};
use std::collections::HashMap;
use windows::core::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Slot {
    Wall,
    Floor,
    Curtain,
    Rug,
    Closet,
    Tree,
    Picture,
    Shelf,
    Corner,
    /// The cushion of the cat: not in the room, but in the corner of the bar. See `nest`.
    Bed,
}
use Slot::*;

pub struct Style {
    /// What the settings file and the picture call it.
    pub id: &'static str,
    pub en: &'static str,
    pub vi: &'static str,
    /// In catcoins. What costs nothing has always been yours.
    pub price: u32,
    /// The colour it comes in. The first ones come in the colour of their place.
    own: Option<u32>,
    /// What happens when you click it in the room. See `trick`.
    pub does: (&'static str, &'static str),
}
const fn style(id: &'static str, en: &'static str, vi: &'static str, does: (&'static str, &'static str)) -> Style {
    Style { id, en, vi, price: 0, own: None, does }
}
/// One from the shop.
const fn ware(id: &'static str, en: &'static str, vi: &'static str, price: u32, own: u32, does: (&'static str, &'static str)) -> Style {
    Style { id, en, vi, price, own: Some(own), does }
}
pub const SLOTS: usize = 10;
/// Dots of the pictures for one unit.
pub const FINE: f32 = 2.0;

impl Slot {
    pub const ALL: [Slot; SLOTS] = [Wall, Floor, Curtain, Rug, Closet, Tree, Picture, Shelf, Corner, Bed];
    /// Those that are in the room, and in the shop. They are the first ones of all.
    pub const ROOM: [Slot; SLOTS - 1] = [Wall, Floor, Curtain, Rug, Closet, Tree, Picture, Shelf, Corner];
    /// From the wall to the front: what comes later covers what was there.
    pub const LAYERS: [Slot; 7] = [Picture, Curtain, Shelf, Closet, Corner, Rug, Tree];

    pub fn id(self) -> &'static str {
        ["wall", "floor", "curtain", "rug", "closet", "tree", "picture", "shelf", "corner", "bed"][self as usize]
    }
    pub fn name(self, vi: bool) -> &'static str {
        if vi {
            ["Tường", "Sàn", "Rèm", "Thảm", "Tủ đồ", "Trụ cào", "Tranh", "Đồ trên kệ", "Góc phòng", "Ổ mèo"][self as usize]
        } else {
            ["Wall", "Floor", "Curtains", "Rug", "Wardrobe", "Cat tree", "Picture", "On the shelf", "Corner", "Cat bed"][self as usize]
        }
    }
    pub fn styles(self) -> &'static [Style] {
        #[rustfmt::skip]
        const ALL: [&[Style]; SLOTS] = [
            &[
                style("paws", "Paws", "Chân mèo", ("Somebody walks across the wall", "Có dấu chân chạy ngang tường")),
                style("stripes", "Stripes", "Sọc", ("The stripes hop to a silent song", "Các sọc nhấp nhô như sóng nhạc")),
                style("dots", "Dots", "Chấm bi", ("The dots pop like bubbles", "Chấm bi nổ lụp bụp như bong bóng")),
                style("plain", "Plain", "Trơn", ("It ripples like water", "Gợn sóng như mặt nước")),
                ware("stars", "Starry night", "Trời sao", 10, 0x6f7fb5, ("Shooting stars. Make a wish", "Sao băng bay qua, ước đi")),
                ware("clouds", "Clouds", "Mây trời", 10, 0x8ec3e6, ("Clouds drift by, with a little rain", "Mây trôi ngang, mưa lất phất")),
                ware("checks", "Gingham", "Ca rô vải", 10, 0xf0b3a6, ("The squares turn over in a wave", "Ô vải lật từng lớp như sóng")),
                ware("fish", "Fish", "Cá nhỏ", 15, 0x7fc1c4, ("A whole shoal swims past", "Cả đàn cá bơi ngang")),
            ],
            &[
                style("boards", "Boards", "Ván gỗ", ("The boards jump, one after another", "Từng tấm ván nảy lên")),
                style("tiles", "Tiles", "Gạch ca rô", ("The tiles light up in a ring", "Gạch sáng lên theo vòng tròn")),
                style("carpet", "Carpet", "Thảm trải", ("Your paw prints stay for a while", "In dấu chân rồi mờ dần")),
                ware("herring", "Herringbone", "Xương cá", 10, 0xc08a56, ("Light runs along the planks", "Ánh sáng chạy dọc các thanh gỗ")),
                ware("tatami", "Tatami", "Chiếu tatami", 15, 0xd8c98c, ("Tea leaves whirl up", "Lá trà cuộn bay lên")),
                ware("terrazzo", "Terrazzo", "Đá mài", 10, 0xefe6d8, ("The chips hop like confetti", "Vụn đá nhảy như pháo giấy")),
                ware("grass", "Lawn", "Bãi cỏ", 15, 0x7fb562, ("Flowers grow, and a butterfly comes", "Hoa mọc lên, bướm bay tới")),
            ],
            &[
                style("tied", "Tied back", "Buộc hai bên", ("A breeze blows leaves in", "Gió thổi vào, lá bay theo")),
                style("long", "Straight", "Rủ thẳng", ("You draw them, and open them again", "Kéo rèm lại, bấm nữa thì mở ra")),
                style("frill", "Frill", "Diềm ngắn", ("It swings like a skirt", "Diềm tung lên như váy")),
                ware("lace", "Lace", "Rèm ren", 20, 0xf0a8b4, ("It opens like a stage, with petals", "Tung bay, rải cánh hoa")),
                ware("beads", "Beads", "Rèm hạt", 15, 0x6fb7b0, ("The strings swing one after another", "Từng dây hạt đung đưa")),
                ware("roman", "Roman blind", "Rèm xếp", 10, 0xe8b84a, ("You roll it up, and down again", "Kéo lên, bấm nữa thì thả xuống")),
                ware("lights", "Fairy lights", "Rèm đèn", 25, 0x4f6aa8, ("You turn the lights on and off", "Bật tắt dây đèn")),
            ],
            &[
                style("round", "Round", "Tròn", ("It turns like a record", "Xoay tròn như đĩa nhạc")),
                style("stripes", "Striped", "Sọc", ("It wants to be a flying carpet", "Bập bềnh như thảm bay")),
                style("paw", "Paw", "Chân mèo", ("It gives you five", "Đập tay với bạn")),
                ware("fish", "Fish", "Cá khô", 10, 0xf08a4b, ("It flops about", "Giãy đành đạch")),
                ware("flower", "Flower", "Bông hoa", 10, 0xf28ab0, ("It turns, and petals fly", "Xoay tròn, cánh hoa bay lên")),
                ware("cloud", "Cloud", "Đám mây", 15, 0xa9cfee, ("It floats, and rains a little", "Bồng bềnh và mưa vài giọt")),
                ware("melon", "Watermelon", "Dưa hấu", 10, 0xe8575a, ("It spits seeds", "Phun hạt dưa")),
            ],
            &[
                style("classic", "Classic", "Cổ điển", ("Moths flutter out", "Mở ra là bướm bay ra")),
                style("modern", "Modern", "Tối giản", ("It shines when it opens", "Mở ra là sáng bừng")),
                style("slats", "Louvred", "Nan chớp", ("It rattles before it opens", "Rung lạch cạch rồi mở")),
                ware("cat", "Cat", "Tủ tai mèo", 30, 0xe8a45c, ("It purrs, and hearts rise", "Kêu rừ rừ, tim bay lên")),
                ware("rattan", "Rattan", "Tủ mây", 20, 0xb98a58, ("A bird was asleep in it", "Có chú chim ngủ quên bay ra")),
                ware("locker", "Locker", "Tủ sắt", 20, 0x5f9fb5, ("It opens with a bang", "Mở đánh rầm một cái")),
                ware("royal", "Royal", "Tủ hoàng gia", 30, 0x8c4a4f, ("Gold dust rains down", "Bụi vàng rơi lấp lánh")),
            ],
            &[
                style("tree", "Two levels", "Hai tầng", ("It wobbles, and the ball swings", "Rung rinh, quả bóng đung đưa")),
                style("house", "Cat house", "Nhà mèo", ("Somebody looks out", "Có ai đó ló mắt nhìn ra")),
                style("cactus", "Cactus", "Xương rồng", ("It dances", "Uốn éo nhảy múa")),
                ware("mushroom", "Mushrooms", "Nấm", 25, 0xe0524a, ("The caps bounce, and spores fly", "Mũ nấm nhún, bào tử bay")),
                ware("sakura", "Cherry tree", "Anh đào", 30, 0xf7b3c8, ("It rains petals", "Mưa cánh hoa")),
                ware("castle", "Castle", "Lâu đài", 30, 0xb9b4c4, ("The flag flies, with fireworks", "Cờ tung bay, bắn pháo hoa")),
                ware("cake", "Birthday cake", "Bánh kem", 25, 0xf59bb5, ("You blow the candles out, or light them", "Thổi nến, bấm nữa thì thắp lại")),
            ],
            &[
                style("paw", "Paw", "Chân mèo", ("It swings on its nail", "Đung đưa trên đinh")),
                style("fish", "Fish", "Con cá", ("Bubbles rise out of the frame", "Bong bóng bay ra khỏi khung")),
                style("mirror", "Mirror", "Gương tròn", ("Light runs over it, and the cat likes what it sees", "Lóe sáng, mèo soi rồi làm dáng")),
                ware("moon", "Moon", "Mặt trăng", 10, 0x9a6438, ("The moon waxes and wanes", "Trăng đổi từ khuyết sang tròn")),
                ware("portrait", "Portrait", "Chân dung", 20, 0x8c4a3a, ("Her Highness winks at you", "Công chúa mèo nháy mắt")),
                ware("clock", "Clock", "Đồng hồ mèo", 25, 0x44434c, ("It tells the time of the room and wags its tail", "Chạy theo giờ trong phòng, vẫy đuôi")),
                ware("photos", "Photos", "Dây ảnh", 10, 0xb9773f, ("They swing on their line", "Từng tấm ảnh đung đưa")),
            ],
            &[
                style("books", "Books", "Sách và cây", ("The books hop, one after another", "Từng cuốn sách nhảy lên")),
                style("cactus", "Cactuses", "Xương rồng", ("They sway together", "Ba chậu cùng lắc lư")),
                style("bear", "Bear", "Gấu bông", ("They jump for joy", "Gấu và thỏ nhảy lên vui mừng")),
                ware("bowl", "Fishbowl", "Bể cá", 20, 0xe9785c, ("The fish swims a lap", "Cá bơi một vòng")),
                ware("lucky", "Lucky cat", "Mèo thần tài", 20, 0xd9534a, ("It waves, and coins fall. Not real ones", "Vẫy tay, xu rơi. Không phải xu thật đâu")),
                ware("radio", "Radio", "Radio cổ", 20, 0x5fa8a0, ("It plays a song. Click again to stop", "Mở nhạc, bấm nữa thì tắt")),
                ware("candles", "Candles", "Nến và đèn lồng", 10, 0xe9a08c, ("You blow them out, or light them", "Thổi tắt, bấm nữa thì thắp lại")),
            ],
            &[
                style("plant", "Plant", "Chậu cây", ("It shakes off a leaf or two", "Rung lá, rơi vài chiếc")),
                style("carton", "Box", "Thùng carton", ("If it fits, it sits", "Mèo chui vào ngồi")),
                style("pouf", "Beanbag", "Ghế lười", ("It gives way like a pudding", "Lún xuống rồi phồng lên")),
                ware("lamp", "Floor lamp", "Đèn cây", 20, 0xf2c46a, ("You turn it on and off", "Bật tắt đèn")),
                ware("tent", "Tent", "Lều nhỏ", 30, 0xe9785c, ("The cat crawls in", "Mèo chui vào lều")),
                ware("gramophone", "Gramophone", "Máy hát", 30, 0xc9503f, ("It plays a waltz. Click again to stop", "Mở điệu van, bấm nữa thì tắt")),
                ware("gumball", "Gumball machine", "Máy kẹo", 25, 0xd9433f, ("A ball rolls out. Which colour?", "Rớt ra một viên kẹo, màu gì đây")),
            ],
            &[style("cushion", "Cushion", "Đệm tròn", ("In its corner of the taskbar", "Nằm ở góc taskbar của mèo"))],
        ];
        ALL[self as usize]
    }
    /// The room has always a wall, a floor and a wardrobe. Whether the cushion is there is in the settings.
    pub fn can_go(self) -> bool {
        !matches!(self, Wall | Floor | Closet | Bed)
    }
    /// The colour this one comes in.
    pub fn own(self, style: usize) -> u32 {
        self.styles()[style].own.unwrap_or_else(|| self.dye())
    }
    /// The number of this one, if there is such a one.
    fn known(self, id: &str) -> Option<usize> {
        self.styles().iter().position(|t| t.id == id)
    }
    fn dye(self) -> u32 {
        [0x8fc4b5, 0xdca066, 0xe9785c, 0xe9785c, 0xb9773f, 0xe8b04a, 0x9a6438, 0xe9785c, 0xf0e6d2, 0xffba41][self as usize]
    }
    /// What its pictures cover, with the shadow: left, top, width, height in the picture of the room.
    pub fn frame(self) -> Frame {
        match self {
            Curtain => (-92.0, 178.0, 134.0, 102.0),
            Rug => (-92.0, 26.0, 146.0, 50.0),
            Closet => (-180.0, 142.0, 140.0, 142.0),
            Tree => (84.0, 98.0, 106.0, 122.0),
            Picture => (-162.0, 190.0, 80.0, 62.0),
            Shelf => (30.0, 160.0, 120.0, 64.0),
            Corner => (14.0, 118.0, 122.0, 116.0),
            Wall | Floor => (LEFT, TOP, WIDE, HIGH),
            Bed => (0.0, 0.0, 0.0, 0.0),
        }
    }
    /// Where it would be if it were there, from the left upper corner of the room.
    pub fn bay(self) -> Box2 {
        let (x, y, w, h) = match self {
            Curtain => (-72.0, 172.0, 84.0, 20.0),
            Rug => (-62.0, 10.0, 84.0, 22.0),
            Tree => (110.0, 76.0, 54.0, 76.0),
            Picture => (-154.0, 178.0, 44.0, 30.0),
            Shelf => (44.0, 144.0, 72.0, 24.0),
            Corner => (40.0, 72.0, 48.0, 56.0),
            Wall | Floor | Closet | Bed => (0.0, 0.0, 0.0, 0.0),
        };
        bx(x - LEFT, TOP - y, w, h)
    }
}

/// Which of all this is yours, a bit for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Yours([u16; SLOTS]);
impl Default for Yours {
    fn default() -> Yours {
        Yours(Slot::ALL.map(|s| s.styles().iter().enumerate().filter(|t| t.1.price == 0).map(|t| 1 << t.0).sum()))
    }
}
impl Yours {
    pub fn has(&self, s: Slot, style: usize) -> bool {
        self.0[s as usize] >> style & 1 == 1
    }
    pub fn take(&mut self, s: Slot, style: usize) {
        self.0[s as usize] |= 1 << style;
    }
    pub fn lose(&mut self, s: Slot, style: usize) {
        self.0[s as usize] &= !(1 << style);
    }
    /// The ones that were bought, like `wall-stars`.
    pub fn write(&self) -> String {
        let all = Slot::ALL.into_iter().flat_map(|s| (0..s.styles().len()).map(move |i| (s, i)));
        all.filter(|(s, i)| self.has(*s, *i) && s.styles()[*i].price > 0).map(|(s, i)| file(s, i, false)).collect::<Vec<_>>().join(" ")
    }
    pub fn read(&mut self, text: &str) {
        for (slot, id) in text.split_whitespace().filter_map(|w| w.split_once('-')) {
            if let Some((s, i)) = Slot::ALL.into_iter().find(|s| s.id() == slot).and_then(|s| Some((s, s.known(id)?))) {
                self.take(s, i);
            }
        }
    }
}

/// The room as you have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decor {
    on: [Option<u8>; SLOTS],
    /// Put away, everything keeps its colour, and what it was.
    was: [u8; SLOTS],
    dyes: [u32; SLOTS],
}
impl Default for Decor {
    fn default() -> Decor {
        Decor { on: [Some(0); SLOTS], was: [0; SLOTS], dyes: Slot::ALL.map(Slot::dye) }
    }
}
impl Decor {
    pub fn style(&self, s: Slot) -> Option<usize> {
        self.on[s as usize].map(usize::from)
    }
    pub fn dye(&self, s: Slot) -> u32 {
        self.dyes[s as usize]
    }
    /// The colour this style would have there: yours, or its own as long as you have not chosen one.
    pub fn dye_of(&self, s: Slot, style: usize) -> u32 {
        let n = s as usize;
        if self.dyes[n] == s.own(self.was[n] as usize) { s.own(style) } else { self.dyes[n] }
    }
    pub fn put(&mut self, s: Slot, style: Option<usize>) {
        if let Some(i) = style.filter(|i| *i < s.styles().len()) {
            self.dyes[s as usize] = self.dye_of(s, i);
        }
        match style.filter(|i| *i < s.styles().len()) {
            Some(i) => (self.on[s as usize], self.was[s as usize]) = (Some(i as u8), i as u8),
            None if s.can_go() && style.is_none() => self.on[s as usize] = None,
            None => {}
        }
    }
    pub fn paint(&mut self, s: Slot, c: u32) {
        self.dyes[s as usize] = c & 0xffffff;
    }
    /// `rug = paw 3a7ca5`, a line for each place. A word before the style says that it is put away.
    pub fn write(&self) -> String {
        let line = |s: Slot| {
            let i = s as usize;
            let away = if self.on[i].is_none() { "no " } else { "" };
            format!("{} = {away}{} {:06x}\n", s.id(), s.styles()[self.was[i] as usize].id, self.dyes[i])
        };
        Slot::ALL.map(line).concat()
    }
    /// What makes no sense stays as it always was.
    pub fn parse(text: &str) -> Decor {
        let mut d = Decor::default();
        for (name, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let Some(s) = Slot::ALL.into_iter().find(|s| s.id() == name.trim()) else { continue };
            let mut gone = false;
            for word in value.split_whitespace() {
                if word == "no" {
                    gone = true;
                } else if let Some(i) = s.known(word) {
                    d.put(s, Some(i));
                } else if let Some(c) = u32::from_str_radix(word, 16).ok().filter(|_| word.len() == 6) {
                    d.paint(s, c);
                }
            }
            if gone {
                d.put(s, None);
            }
        }
        d
    }
    pub fn load() -> Decor {
        std::fs::read_to_string(config::dir().join("room.txt")).map_or_else(|_| Decor::default(), |t| Decor::parse(&t))
    }
    /// Written next to the old file first, so that there is always a whole one.
    pub fn save(&self) {
        let dir = config::dir();
        let _ = std::fs::create_dir_all(&dir);
        if std::fs::write(dir.join("room.new"), self.write()).is_ok() {
            let _ = std::fs::rename(dir.join("room.new"), dir.join("room.txt"));
        }
    }
}

// Colours.

fn linear(v: f32) -> f32 {
    v.clamp(0.0, 1.0).powf(2.2)
}
fn parts(c: u32) -> [f32; 3] {
    // In the order of the dots: blue, green, red.
    [0, 8, 16].map(|s| linear((c >> s & 255) as f32 / 255.0))
}
/// How much light it took to become this bright: `tone`, backwards.
fn light(v: f32) -> f32 {
    let (mut lo, mut hi) = (0.0f32, 3.0f32);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if tone(mid) < v {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}
/// The light in every brightness there can be.
fn lights() -> &'static [f32; 256] {
    static ALL: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    ALL.get_or_init(|| std::array::from_fn(|i| light(i as f32 / 255.0)))
}
/// What becomes of every grey in this colour, for blue, green and red.
type Dyed = [[u8; 256]; 3];
fn dyed(c: u32) -> Dyed {
    parts(c).map(|k| lights().map(|v| (tone(v * k / GREY) * 255.0 + 0.5) as u8))
}

// Pictures.

macro_rules! baked {
    ($($name:literal),*) => { &[$(($name, include_bytes!(concat!("../res/room/", $name, ".png")) as &[u8])),*] };
}
#[rustfmt::skip]
const BAKED: &[(&str, &[u8])] = baked!(
    "shell", "curtain-tied", "curtain-long", "curtain-frill", "curtain-lace", "curtain-beads", "curtain-roman", "curtain-lights", "rug-round",
    "rug-stripes", "rug-paw", "rug-fish", "rug-flower", "rug-cloud", "rug-melon", "closet-classic", "closet-classic-open", "closet-modern",
    "closet-modern-open", "closet-slats", "closet-slats-open", "closet-cat", "closet-cat-open", "closet-rattan", "closet-rattan-open",
    "closet-locker", "closet-locker-open", "closet-royal", "closet-royal-open", "tree-tree", "tree-house", "tree-cactus", "tree-mushroom",
    "tree-sakura", "tree-castle", "tree-cake", "picture-paw", "picture-fish", "picture-mirror", "picture-moon", "picture-portrait", "picture-clock",
    "picture-photos", "shelf-books", "shelf-cactus", "shelf-bear", "shelf-bowl", "shelf-lucky", "shelf-radio", "shelf-candles", "corner-plant",
    "corner-carton", "corner-pouf", "corner-lamp", "corner-tent", "corner-gramophone", "corner-gumball", "tree-castle-body", "tree-castle-flag",
    "tree-cake-body", "tree-cake-flame", "picture-clock-body", "picture-clock-tail", "shelf-bowl-body", "shelf-bowl-fish", "shelf-lucky-body",
    "shelf-lucky-arm", "shelf-candles-body", "shelf-candles-flame", "corner-lamp-body", "corner-lamp-chain", "corner-gumball-body",
    "corner-gumball-knob"
);
/// The cushion, in the same two layers. It lies in another light, always the same one, and has no shadow: `art/bed.py`.
pub const CUSHION: &[u8] = include_bytes!("../res/bed.png");
fn cushion(w: usize, h: usize) -> Result<Vec<Picture>> {
    let all = (w * 2, h, sheet::picture(CUSHION, w as u32 * 2, h as u32)?);
    Ok((0..2).map(|i| cut(&all, i * w, 0, w, h)).collect())
}
/// The cushion in this size and colour.
pub fn bed(w: u32, h: u32, dye: u32) -> Result<Vec<u8>> {
    let all = cushion(w as usize, h as usize)?;
    Ok(together(&all[0], &all[1], &dyed(dye)).2)
}
/// The part that moves by itself, of those that have one. All the rest of them is in `-body`.
pub fn part(s: Slot, style: usize) -> Option<&'static str> {
    [(Tree, "castle", "flag"), (Tree, "cake", "flame"), (Picture, "clock", "tail"), (Shelf, "bowl", "fish"), (Shelf, "lucky", "arm"), (Shelf, "candles", "flame"), (Corner, "lamp", "chain"), (Corner, "gumball", "knob")].into_iter().find(|p| p.0 == s && p.1 == s.styles()[style].id).map(|p| p.2)
}
pub fn file(s: Slot, style: usize, open: bool) -> String {
    format!("{}-{}{}", s.id(), s.styles()[style].id, if open { "-open" } else { "" })
}
/// One of the pictures on such a sheet.
fn cut(all: &Picture, x: usize, y: usize, w: usize, h: usize) -> Picture {
    let row = |r: usize| all.2[((y + r) * all.0 + x) * 4..((y + r) * all.0 + x + w) * 4].iter().copied();
    (w, h, (0..h).flat_map(row).collect())
}
/// `across` pictures side by side, by day in the upper row and by night in the lower one.
fn open(name: &str, night: bool, across: usize) -> Result<Vec<Picture>> {
    let png = BAKED.iter().find(|b| b.0 == name).map_or(&[][..], |b| b.1);
    let (w, h) = sheet::size(png)?;
    let all = (w as usize, h as usize, sheet::picture(png, w, h)?);
    let (w, h) = (all.0 / across, all.1 / 2);
    Ok((0..across).map(|i| cut(&all, i * w, night as usize * h, w, h)).collect())
}

/// Two colours side by side, one a little lighter: how much of the second, and how bright it is there.
fn pattern(s: Slot, style: usize, x: f32, y: f32) -> (f32, f32) {
    let soft = |d: f32| (0.5 - d).clamp(0.0, 1.0);
    match (s, style) {
        (Wall, 0) => {
            let row = (y / 21.0).floor();
            let (gx, gy) = (((x + row.rem_euclid(2.0) * 14.0) / 28.0).rem_euclid(1.0) * 28.0 - 14.0, (y / 21.0).rem_euclid(1.0) * 21.0 - 10.5);
            // Every other one points to the other side.
            let (sin, cos) = (0.3 * if row.rem_euclid(2.0) < 1.0 { 1.0f32 } else { -1.0 }).sin_cos();
            (crate::diorama::print((gx * cos + gy * sin) / 4.4, (gy * cos - gx * sin) / 4.4, 0.12) * 0.8, 1.0)
        }
        (Wall, 1) => (soft(((x / 26.0).rem_euclid(1.0) - 0.5).abs() * 26.0 - 6.5) * 0.65, 1.0),
        (Wall, 2) => {
            let row = (y / 10.0).floor();
            let gx = ((x + row.rem_euclid(2.0) * 8.0) / 16.0).rem_euclid(1.0) * 16.0 - 8.0;
            (soft(gx.hypot((y / 10.0).rem_euclid(1.0) * 10.0 - 5.0) - 2.0) * 0.9, 1.0)
        }
        (Wall, 4) => {
            let row = (y / 23.0).floor();
            let col = ((x + row.rem_euclid(2.0) * 14.0) / 28.0).floor();
            let (gx, gy) = (x + row.rem_euclid(2.0) * 14.0 - (col + 0.5) * 28.0, y - (row + 0.5) * 23.0);
            let lean = noise(V(col * 7.1, row * 3.3, 4.0)) * 6.0;
            // Large ones, and small ones between them.
            let small = soft((gx.abs() - 14.0).hypot(gy - 6.0) - 0.9).max(soft((gx - 5.0).hypot(gy + 9.0) - 0.7));
            (soft(star(gx, gy, 3.7, lean)).max(small * 0.8), 1.0)
        }
        (Wall, 5) => {
            let row = (y / 30.0).floor();
            let gx = ((x + row.rem_euclid(2.0) * 31.0) / 62.0).rem_euclid(1.0) * 62.0 - 31.0;
            let gy = (y / 30.0).rem_euclid(1.0) * 30.0 - 12.0;
            (soft(cloud(gx, gy)) * 0.95, 1.0)
        }
        (Wall, 6) => {
            let band = |v: f32| (0.5 - ((v / 18.0).rem_euclid(1.0) - 0.5).abs() * 18.0 + 4.5).clamp(0.0, 1.0);
            let (a, b) = (band(x), band(y));
            ((a + b) * 0.5, 1.0 - 0.02 * ((x * 2.6).sin() * (y * 2.6).sin()))
        }
        (Wall, 7) => {
            let row = (y / 19.0).floor();
            let odd = row.rem_euclid(2.0);
            let gx = (((x + odd * 16.0) / 32.0).rem_euclid(1.0) * 32.0 - 16.0) * if odd < 1.0 { 1.0 } else { -1.0 };
            let gy = (y / 19.0).rem_euclid(1.0) * 19.0 - 9.5;
            let bubble = |bx: f32, by: f32, r: f32| soft(((gx - bx).hypot(gy - by) - r).abs() - 0.25) * 0.7;
            (soft(fish(gx, gy)).max(bubble(11.0, 3.6, 1.5)).max(bubble(13.6, 7.0, 0.9)) * 0.9, 1.0)
        }
        (Floor, 0) => {
            // y goes into the room here.
            let row = (y / 15.0).floor();
            let long = (x + row * 71.0) / 118.0;
            let one = noise(V(long.floor() * 3.7, row * 5.3, 1.0));
            let gap = (((y / 15.0).rem_euclid(1.0) - 0.5).abs() * 15.0 - 7.0).max((((long).rem_euclid(1.0) - 0.5).abs() - 0.4945) * 118.0);
            let veins = noise(V(x * 0.05, y * 0.75, row)) - 0.5 + (noise(V(x * 0.11, y * 2.2, row + 9.0)) - 0.5) * 0.5;
            (one * 0.3, (1.0 + veins * 0.34) * (1.0 - (gap * 2.0).clamp(0.0, 1.0) * 0.55))
        }
        (Floor, 1) => {
            let (gx, gy) = (x / 24.0, y / 24.0);
            let edge = ((gx.rem_euclid(1.0) - 0.5).abs()).max((gy.rem_euclid(1.0) - 0.5).abs()) * 24.0 - 11.5;
            let light = (gx.floor() + gy.floor()).rem_euclid(2.0);
            (light, 0.94 - soft(-edge) * 0.24 + noise(V(x * 0.1, y * 0.1, light)) * 0.1)
        }
        (Floor, 3) => {
            // Narrow boards that meet at an angle.
            let col = (x / 24.0).floor();
            let up = if col.rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 };
            let gx = (x / 24.0).rem_euclid(1.0) - 0.5;
            let along = y + up * gx * 24.0;
            let row = (along / 13.0).floor();
            let one = noise(V(col * 4.7, row * 6.1, 3.0));
            let gap = (((along / 13.0).rem_euclid(1.0) - 0.5).abs() * 13.0 - 5.9).max((gx.abs() - 0.485) * 24.0);
            let veins = noise(V(gx * 1.4 + row, along * 0.9, col)) - 0.5;
            (one * 0.62, (1.0 + veins * 0.2) * (1.0 - (gap * 1.6).clamp(0.0, 1.0) * 0.42))
        }
        (Floor, 4) => {
            // Two mats side by side, each with a hem on its long sides, and the next two the other half further.
            let row = (y / 36.0).floor();
            let (gx, gy) = (((x + row.rem_euclid(2.0) * 48.0) / 96.0).rem_euclid(1.0) * 96.0, (y / 36.0).rem_euclid(1.0) * 36.0);
            let hem = soft(gy.min(36.0 - gy) - 2.2);
            let end = soft(gx.min(96.0 - gx) - 0.2);
            let weave = 0.055 * (gy * 4.4).sin() + 0.04 * (gx * 1.3).sin() * (gy * 4.4).cos() + (noise(V(x * 0.4, y * 1.6, 5.0)) - 0.5) * 0.16;
            (0.12 * (1.0 - hem), (1.0 + weave) * (1.0 - hem * 0.55) * (1.0 - end * 0.4))
        }
        (Floor, 5) => {
            // Chips of stone, each somewhere in its own square.
            let (mut much, mut bright) = (0.0, 1.0);
            for (size, seed) in [(9.0, 1.0), (5.0, 2.0)] {
                let (cx, cy) = ((x / size).floor(), (y / size).floor());
                let of = |k: f32| (noise(V(cx * 5.3 + 0.37, cy * 7.9 + 0.71, seed * 11.0 + k * 3.1)) * 1.9 - 0.45).clamp(0.0, 1.0);
                let (dx, dy) = (x - (cx + 0.3 + of(1.0) * 0.4) * size, y - (cy + 0.3 + of(2.0) * 0.4) * size);
                let (sin, cos) = (of(3.0) * 3.1).sin_cos();
                let (u, w) = ((dx * cos + dy * sin).abs(), (dy * cos - dx * sin).abs());
                let chip = soft((u * 0.8 + w * 1.25).max(u) - size * (0.14 + 0.16 * of(4.0)));
                if chip > 0.0 {
                    let kind = of(5.0);
                    much = if kind < 0.4 { chip } else { 0.0 };
                    bright = 1.0 - chip * if kind < 0.4 { 0.0 } else if kind < 0.7 { 0.34 } else { 0.6 };
                }
            }
            (much, bright + (noise(V(x * 2.0, y * 2.0, 1.0)) - 0.5) * 0.05)
        }
        (Floor, 6) => {
            // Blades, lighter and darker tufts, and a daisy here and there.
            let blades = noise(V(x * 1.7, y * 0.55, 3.0)) - 0.5 + (noise(V(x * 0.8 + y * 0.3, y * 0.4, 8.0)) - 0.5) * 0.8;
            let tufts = noise(V(x * 0.07, y * 0.09, 6.0)) - 0.5;
            let (cx, cy) = ((x / 27.0).floor(), (y / 24.0).floor());
            let of = |k: f32| (noise(V(cx * 5.3 + 0.37, cy * 7.9 + 0.71, 20.0 + k * 3.1)) * 1.9 - 0.45).clamp(0.0, 1.0);
            let (dx, dy) = (x - (cx + 0.2 + of(1.0) * 0.6) * 27.0, (y - (cy + 0.2 + of(2.0) * 0.6) * 24.0) * 0.7);
            let petals = soft(dx.hypot(dy) - 1.9 * (1.0 + 0.32 * (dy.atan2(dx) * 5.0).cos())) * if of(3.0) > 0.35 { 1.0 } else { 0.0 };
            (petals, (0.96 + blades * 0.6 + tufts * 0.34) * (1.0 - petals) + petals)
        }
        (Floor, _) => (0.0, 0.84 + noise(V(x * 1.3, y * 1.3, 2.0)) * 0.24 + noise(V(x * 0.06, y * 0.06, 7.0)) * 0.1),
        _ => (0.0, 1.0),
    }
}
/// How far outside a star with five points one is, `r` large.
fn star(x: f32, y: f32, r: f32, turn: f32) -> f32 {
    // Its edge goes straight from a point to the corner between two of them.
    let fifth = std::f32::consts::TAU / 5.0;
    let a = ((x.atan2(y) + turn).rem_euclid(fifth) - fifth / 2.0).abs();
    let (inner, d) = (r * 0.46, x.hypot(y));
    let (px, py) = (d * a.cos(), d * a.sin());
    let (qx, qy) = (r * (fifth / 2.0).cos() - inner, r * (fifth / 2.0).sin());
    ((px - inner) * qy - py * qx) / qx.hypot(qy)
}
/// And outside a cloud that is about 30 wide.
fn cloud(x: f32, y: f32) -> f32 {
    let puffs = [(-10.0, 1.6, 4.6), (-3.6, 4.6, 6.6), (4.6, 3.2, 5.8), (10.8, 0.9, 4.0)];
    let d = puffs.iter().map(|p| (x - p.0).hypot(y - p.1) - p.2).fold(f32::MAX, f32::min);
    d.min((x.abs() - 10.6).max((y + 0.6).abs() - 2.4)).max(-3.0 - y)
}
/// And outside a fish that swims to the right.
fn fish(x: f32, y: f32) -> f32 {
    let body = ((x / 6.4).hypot(y / 3.5) - 1.0) * 3.5;
    let tail = (x + 9.8).abs().max(y.abs()) - 3.4;
    let tail = tail.max(y.abs() - (-x - 4.4).max(0.0) * 0.95).max(-(x + 11.2) - y.abs() * 0.4 - 0.4);
    let eye = 0.85 - (x - 3.4).hypot(y - 0.9);
    body.min(tail).max(eye)
}
/// The lighter one of the two.
fn second(s: Slot, style: usize, c: [f32; 3]) -> [f32; 3] {
    let much = match (s, style) {
        // Light on dark.
        (Wall, 4 | 5) => 0.62,
        (Wall, 6) => 0.7,
        (Wall, 7) => 0.42,
        (Wall, _) => 0.30,
        (Floor, 1) => 0.72,
        (Floor, 3) => 0.26,
        (Floor, 5) => 0.8,
        (Floor, 6) => 0.95,
        _ => 0.35,
    };
    c.map(|v| v + (0.92 - v) * much)
}

/// What of a place is not laid with the rest, because it moves right now: nothing, the part that moves by itself, or all of it. Its shadow stays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Off {
    #[default]
    None,
    Part,
    All,
}
pub type Offs = [Off; SLOTS];

/// The room put together, two dots to a unit.
pub struct Art {
    of: Option<(Decor, bool, bool, Offs)>,
    /// Wall and floor in their colours, and what of the settings they were made from.
    base: Vec<u8>,
    based: Option<(bool, [Option<u8>; 2], [u32; 2])>,
    known: HashMap<(String, bool), Vec<Picture>>,
    pub dots: Vec<u8>,
    /// Which place every dot belongs to. The window, the shelf and the chest belong to none.
    who: Vec<u8>,
}
pub const W: usize = (WIDE * FINE) as usize;
pub const H: usize = (HIGH * FINE) as usize;
const NOBODY: u8 = 255;

impl Art {
    pub fn new() -> Art {
        Art { of: None, base: vec![], based: None, known: HashMap::new(), dots: vec![], who: vec![] }
    }
    fn known(&mut self, name: String, night: bool, across: usize) -> Result<&Vec<Picture>> {
        use std::collections::hash_map::Entry::*;
        Ok(match self.known.entry((name, night)) {
            Occupied(e) => e.into_mut(),
            Vacant(e) => {
                let all = open(&e.key().0, night, across)?;
                e.insert(all)
            }
        })
    }
    /// Put it together. True if anything is different now. `open`: the wardrobe.
    pub fn make(&mut self, d: &Decor, night: bool, open: bool, off: &Offs) -> Result<bool> {
        if self.of == Some((*d, night, open, *off)) {
            return Ok(false);
        }
        if self.of.is_some_and(|o| o.1 != night) {
            self.known.clear();
        }
        self.walls(d, night)?;
        (self.dots, self.who) = (self.base.clone(), self.whose());
        for s in Slot::LAYERS {
            let Some(style) = d.style(s) else { continue };
            let table = dyed(d.dye(s));
            let off = off[s as usize];
            let name = file(s, style, open && s == Closet);
            let name = if off == Off::Part && part(s, style).is_some() { name + "-body" } else { name };
            let all = self.known(name, night, 3)?.clone();
            let (x, y, ..) = s.frame();
            self.lay(s, &all, &table, ((x - LEFT) * FINE) as usize, ((TOP - y) * FINE) as usize, off != Off::All);
        }
        self.of = Some((*d, night, open, *off));
        Ok(true)
    }
    /// One thing by itself in its colour, or only the part of it that moves, as large as its frame.
    pub fn alone(&mut self, s: Slot, d: &Decor, night: bool, open: bool, off: Off) -> Option<Picture> {
        let style = d.style(s).filter(|_| !matches!(s, Wall | Floor))?;
        let name = file(s, style, open && s == Closet);
        let name = if off == Off::Part { format!("{name}-{}", part(s, style)?) } else { name };
        let all = self.known(name, night, 3).ok()?;
        let mut own = together(&all[0], &all[1], &dyed(d.dye(s)));
        // What stands nearer throws its shadow on it, also while it moves.
        let (x, y, ..) = s.frame();
        for near in Slot::LAYERS.into_iter().skip_while(|n| *n != s).skip(1) {
            let Some(style) = d.style(near) else { continue };
            let Ok(all) = self.known(file(near, style, open && near == Closet), night, 3) else { continue };
            let (nx, ny, ..) = near.frame();
            let (dx, dy) = (((x - nx) * FINE) as i32, ((ny - y) * FINE) as i32);
            let (w, h) = (all[2].0 as i32, all[2].1 as i32);
            for i in 0..own.0 * own.1 {
                let (x, y) = ((i % own.0) as i32 + dx, (i / own.0) as i32 + dy);
                if x < 0 || y < 0 || x >= w || y >= h || own.2[i * 4 + 3] == 0 {
                    continue;
                }
                let j = (y * w + x) as usize * 4 + 3;
                let dark = 255 - all[2].2[j] as u32;
                if dark < 255 && all[0].2[j] as u32 + (all[1].2[j] as u32) < 128 {
                    (0..3).for_each(|c| own.2[i * 4 + c] = (own.2[i * 4 + c] as u32 * dark / 255) as u8);
                }
            }
        }
        Some(own)
    }
    /// All that stands before the wall, or before the floor, and nothing of that itself.
    pub fn before(&self, s: Slot) -> Vec<u8> {
        self.dots.chunks(4).zip(&self.who).flat_map(|(d, w)| if *w == s as u8 { [0; 4] } else { [d[0], d[1], d[2], d[3]] }).collect()
    }
    fn walls(&mut self, d: &Decor, night: bool) -> Result<()> {
        let two = [Wall, Floor];
        let key = (night, two.map(|s| d.on[s as usize]), two.map(|s| d.dye(s)));
        if self.based == Some(key) {
            return Ok(());
        }
        let colours = two.map(|s| {
            let a = parts(d.dye(s));
            (a, second(s, d.style(s).unwrap_or(0), a))
        });
        let shell = self.known("shell".into(), night, 2)?;
        let mut out = shell[0].2.clone();
        for (i, (o, g)) in out.chunks_mut(4).zip(shell[1].2.chunks(4)).enumerate().filter(|x| x.1 .1[3] > 0) {
            let (s, x, y) = whither((i % W) as f32, (i / W) as f32);
            let (a, b) = colours[s as usize];
            let (much, bright) = y.map_or((0.0, 1.0), |y| pattern(s, d.style(s).unwrap_or(0), x, y));
            let all = g[3] as f32 / 255.0;
            for c in 0..3 {
                let v = lights()[(g[c] as f32 / all).min(255.0) as usize];
                o[c] = o[c].saturating_add((tone(v * bright * (a[c] + (b[c] - a[c]) * much) / GREY) * g[3] as f32 + 0.5) as u8);
            }
            o[3] = o[3].saturating_add(g[3]);
        }
        (self.base, self.based) = (out, Some(key));
        Ok(())
    }
    fn whose(&mut self) -> Vec<u8> {
        let Some(shell) = self.known.iter().find(|k| k.0 .0 == "shell").map(|k| k.1) else { return vec![NOBODY; W * H] };
        shell[1].2.chunks(4).enumerate().map(|(i, g)| if g[3] > 127 { whither((i % W) as f32, (i / W) as f32).0 as u8 } else { NOBODY }).collect()
    }
    /// First its shadow, then the thing, if that is there. Its place is known either way.
    fn lay(&mut self, s: Slot, all: &[Picture], table: &Dyed, left: usize, top: usize, there: bool) {
        let (w, h, plain) = &all[0];
        for y in 0..(*h).min(H - top) {
            for x in 0..(*w).min(W - left) {
                let (i, j) = ((y * w + x) * 4, (y + top) * W + x + left);
                let to = &mut self.dots[j * 4..j * 4 + 4];
                let dark = 255 - all[2].2[i + 3] as u32;
                let g = &all[1].2[i..i + 4];
                let cover = (plain[i + 3] as u32 + g[3] as u32).min(255);
                if dark == 255 && cover == 0 {
                    continue;
                }
                if !there {
                    // Under a rug that lies there no light comes at all, under one that flies it does.
                    let dark = if s == Rug { dark.max(150) } else { dark };
                    (0..3).for_each(|c| to[c] = (to[c] as u32 * dark / 255) as u8);
                    if cover > 127 {
                        self.who[j] = s as u8;
                    }
                    continue;
                }
                for c in 0..3 {
                    let own = if g[3] > 0 { table[c][(g[c] as u32 * 255 / g[3] as u32).min(255) as usize] as u32 * g[3] as u32 / 255 } else { 0 };
                    to[c] = (to[c] as u32 * dark * (255 - cover) / 65025 + plain[i + c] as u32 + own).min(255) as u8;
                }
                to[3] = to[3].max(cover as u8);
                if cover > 127 {
                    self.who[j] = s as u8;
                }
            }
        }
    }
    /// The room as a picture of `to` dots, with this at the corners `from` (left, top, width, height, in dots of the room). Outside of the room there is nothing.
    pub fn view(&self, from: (i32, i32, usize, usize), to: (usize, usize), clock: bool) -> Picture {
        let (left, top, w, h) = from;
        let mut out = vec![0u8; w * h * 4];
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let (a, b) = (x + left, y + top);
                if a >= 0 && b >= 0 && a < W as i32 && b < H as i32 {
                    let (i, j) = ((y as usize * w + x as usize) * 4, (b as usize * W + a as usize) * 4);
                    out[i..i + 4].copy_from_slice(&self.dots[j..j + 4]);
                }
            }
        }
        let mut all = (w, h, out);
        if clock {
            ten_past_ten(&mut all, (LEFT + left as f32 / FINE, TOP - top as f32 / FINE));
        }
        (to.0, to.1, fit(&all.2, (w, h), to))
    }
    /// What is there, from the left upper corner of the room in units.
    pub fn at(&self, x: f32, y: f32) -> Option<Slot> {
        let (x, y) = ((x * FINE) as i32, (y * FINE) as i32);
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return None;
        }
        self.who.get(y as usize * W + x as usize).and_then(|i| Slot::ALL.get(*i as usize)).copied()
    }
    /// A line around it, `wide` dots, and nothing else. Around the whole wall and the whole floor, and not around all that stands before them.
    pub fn outline(&self, s: Slot, colour: u32, wide: i32) -> Vec<u8> {
        let mut out = vec![0u8; W * H * 4];
        let mut mask: Vec<bool> = self.who.iter().map(|w| *w == s as u8).collect();
        if matches!(s, Wall | Floor) {
            for row in mask.chunks_mut(W) {
                if let (Some(a), Some(b)) = (row.iter().position(|m| *m), row.iter().rposition(|m| *m)) {
                    row[a..=b].fill(true);
                }
            }
        }
        let mine = |x: i32, y: i32| x >= 0 && y >= 0 && x < W as i32 && y < H as i32 && mask[y as usize * W + x as usize];
        let near: Vec<(i32, i32)> = (-wide..=wide).flat_map(|y| (-wide..=wide).map(move |x| (x, y))).filter(|(x, y)| x * x + y * y <= wide * wide + 1).collect();
        for y in 0..H as i32 {
            for x in 0..W as i32 {
                if !mine(x, y) || (1..4).all(|d| mine(x - d, y) && mine(x + d, y) && mine(x, y - d) && mine(x, y + d)) {
                    continue;
                }
                for (dx, dy) in &near {
                    let (x, y) = (x + dx, y + dy);
                    if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
                        let i = (y as usize * W + x as usize) * 4;
                        out[i..i + 4].copy_from_slice(&[colour as u8, (colour >> 8) as u8, (colour >> 16) as u8, 255]);
                    }
                }
            }
        }
        out
    }
}
/// Where on the wall or on the floor a dot of the picture is. Below the rail, and on the front edge, there is no pattern.
fn whither(px: f32, py: f32) -> (Slot, f32, Option<f32>) {
    let (x, v) = (LEFT + (px + 0.5) / FINE, TOP - (py + 0.5) / FINE);
    let (foot, sin) = (seen_at(V(0.0, 0.0, -80.0)).1, seen_at(V(0.0, 0.0, -1.0)).1);
    let up = seen_at(V(0.0, 1.0, 0.0)).1;
    if v > foot {
        let y = (v - foot) / up;
        (Wall, x, (y > 44.0).then_some(y))
    } else {
        let z = v / sin;
        (Floor, x, (z > -65.0).then_some(z))
    }
}

/// What keeps its colour, and what has taken yours, in one picture.
fn together(plain: &Picture, grey: &Picture, table: &Dyed) -> Picture {
    let one = |(p, g): (&[u8], &[u8])| {
        let own = |c: usize| if g[3] > 0 { (table[c][(g[c] as u32 * 255 / g[3] as u32).min(255) as usize] as u32 * g[3] as u32 / 255) as u8 } else { 0 };
        [p[0].saturating_add(own(0)), p[1].saturating_add(own(1)), p[2].saturating_add(own(2)), p[3].saturating_add(g[3])]
    };
    (plain.0, plain.1, plain.2.chunks(4).zip(grey.2.chunks(4)).flat_map(one).collect())
}
/// The face of the clock: its middle, and how long its two hands are. In a picture that is as large as the frame it is ten past ten.
pub const DIAL: (f32, f32) = (-132.0, 149.0 * 0.946 + 78.0 * 0.324);
pub const HANDS: [(f32, f32); 2] = [(5.6, 1.5), (8.6, 1.0)];
/// `left` and `top` are where the picture begins.
fn ten_past_ten(p: &mut Picture, (left, top): (f32, f32)) {
    for ((long, wide), turn) in HANDS.into_iter().zip([10.17 / 12.0, 1.0 / 6.0]) {
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        for (i, d) in p.2.chunks_mut(4).enumerate() {
            let (x, v) = (left + ((i % p.0) as f32 + 0.5) / FINE - DIAL.0, top - ((i / p.0) as f32 + 0.5) / FINE - DIAL.1);
            let t = (x * sin + v * cos).clamp(-1.0, long);
            let much = ((wide / 2.0 - (x - sin * t).hypot(v - cos * t)) * FINE + 0.5).clamp(0.0, 1.0);
            [0x2a, 0x2a, 0x33].into_iter().enumerate().for_each(|(c, to)| d[c] = (d[c] as f32 + (to as f32 - d[c] as f32) * much) as u8);
        }
    }
}

/// How a style looks by itself, for the card: cut out, and small.
pub struct Sample {
    slot: Slot,
    style: usize,
    plain: Picture,
    grey: Picture,
}
impl Sample {
    /// Not larger than `most`.
    pub fn new(slot: Slot, style: usize, most: (usize, usize)) -> Result<Sample> {
        if matches!(slot, Wall | Floor) {
            return Ok(Sample { slot, style, plain: (most.0, most.1, vec![]), grey: (0, 0, vec![]) });
        }
        let mut all = if slot == Bed { cushion(600, 252)? } else { open(&file(slot, style, false), false, 3)? };
        if file(slot, style, false) == "picture-clock" {
            let (left, top, ..) = Picture.frame();
            ten_past_ten(&mut all[0], (left, top));
        }
        let (w, h) = (all[0].0, all[0].1);
        // Without the empty edge.
        let inked = |x: usize, y: usize| all[0].2[(y * w + x) * 4 + 3].max(all[1].2[(y * w + x) * 4 + 3]) > 8;
        let ends = |mut all: Vec<usize>| (all.first().copied().unwrap_or(0), all.pop().unwrap_or(0) + 1);
        let (x0, x1) = ends((0..w).filter(|x| (0..h).any(|y| inked(*x, y))).collect());
        let (y0, y1) = ends((0..h).filter(|y| (0..w).any(|x| inked(x, *y))).collect());
        let (w, h) = (x1 - x0, y1 - y0);
        let k = (most.0 as f32 / w as f32).min(most.1 as f32 / h as f32).min(1.0);
        let to = (((w as f32 * k) as usize).max(1), ((h as f32 * k) as usize).max(1));
        let small = |p: &Picture| (to.0, to.1, fit(&cut(p, x0, y0, w, h).2, (w, h), to));
        Ok(Sample { slot, style, plain: small(&all[0]), grey: small(&all[1]) })
    }
    pub fn dyed(&self, dye: u32) -> Picture {
        let (w, h, plain) = &self.plain;
        if plain.is_empty() {
            let a = parts(dye);
            let b = second(self.slot, self.style, a);
            let mut out = vec![255u8; w * h * 4];
            for (i, o) in out.chunks_mut(4).enumerate() {
                let (x, y) = ((i % w) as f32 / 1.9, (h - i / w) as f32 / 1.9);
                let (much, bright) = pattern(self.slot, self.style, x + 3.0, y * if self.slot == Floor { 1.4 } else { 1.0 } + 3.0);
                (0..3).for_each(|c| o[c] = (tone(0.94 * bright * (a[c] + (b[c] - a[c]) * much)) * 255.0) as u8);
            }
            return (*w, *h, out);
        }
        together(&self.plain, &self.grey, &dyed(dye))
    }
}

/// The same picture in another size: every dot is the middle of what it covers.
pub fn fit(dots: &[u8], (w, h): (usize, usize), (tw, th): (usize, usize)) -> Vec<u8> {
    // Which dots, and how much of each, for one line in one direction.
    let plan = |from: usize, to: usize| -> Vec<Vec<(usize, f32)>> {
        let k = from as f32 / to as f32;
        let r = k.max(1.0);
        (0..to)
            .map(|i| {
                let mid = (i as f32 + 0.5) * k - 0.5;
                let all: Vec<(usize, f32)> = ((mid - r).ceil() as i32..=(mid + r).floor() as i32)
                    .map(|j| (j.clamp(0, from as i32 - 1) as usize, 1.0 - (j as f32 - mid).abs() / r))
                    .filter(|p| p.1 > 0.0)
                    .collect();
                let sum: f32 = all.iter().map(|p| p.1).sum();
                all.into_iter().map(|(j, v)| (j, v / sum)).collect()
            })
            .collect()
    };
    if (w, h) == (tw, th) {
        return dots.to_vec();
    }
    let (cols, rows) = (plan(w, tw), plan(h, th));
    let mut flat = vec![0.0f32; tw * h * 4];
    for y in 0..h {
        for (x, of) in cols.iter().enumerate() {
            for (j, v) in of {
                (0..4).for_each(|c| flat[(y * tw + x) * 4 + c] += dots[(y * w + j) * 4 + c] as f32 * v);
            }
        }
    }
    let mut out = vec![0u8; tw * th * 4];
    let mut line = vec![0.0f32; tw * 4];
    for (y, of) in rows.iter().enumerate() {
        line.fill(0.0);
        for (j, v) in of {
            line.iter_mut().zip(&flat[j * tw * 4..]).for_each(|(l, f)| *l += f * v);
        }
        out[y * tw * 4..][..tw * 4].iter_mut().zip(&line).for_each(|(o, l)| *o = (l + 0.5) as u8);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_THERE: Offs = [Off::None; SLOTS];

    #[test]
    fn every_place_has_four_more_in_the_shop() {
        for s in Slot::ROOM {
            let all = s.styles();
            assert_eq!(all.iter().filter(|t| t.price > 0).count(), 4, "{s:?}");
            // The first one is what everybody has. They are what they were in old files, too.
            assert!(all[0].price == 0 && all.iter().all(|t| t.price == 0 || (10..=30).contains(&t.price)));
            for (i, t) in all.iter().enumerate() {
                assert_eq!(s.known(t.id), Some(i), "{} twice", t.id);
                assert!(!t.does.0.is_empty() && !t.does.1.is_empty() && !t.en.is_empty() && !t.vi.is_empty());
            }
            let mut said: Vec<&str> = all.iter().map(|t| t.does.0).collect();
            said.sort();
            said.dedup();
            assert_eq!(said.len(), all.len(), "each does something of its own");
        }
    }
    #[test]
    fn what_you_bought_is_yours() {
        let mut y = Yours::default();
        assert_eq!(y.write(), "");
        assert!(Slot::ALL.iter().all(|s| (0..s.styles().len()).all(|i| y.has(*s, i) == (s.styles()[i].price == 0))));
        y.take(Rug, 5);
        y.take(Corner, 3);
        assert_eq!(y.write(), "rug-cloud corner-lamp");
        let mut back = Yours::default();
        back.read(&y.write());
        assert_eq!(back, y);
        back.read("rug- -cloud moon-cloud rug-velvet - rug cloud-rug");
        assert_eq!(back, y);
    }
    #[test]
    fn it_comes_in_its_own_colour_until_you_choose_one() {
        let mut d = Decor::default();
        d.put(Floor, Some(6));
        assert_eq!(d.dye(Floor), 0x7fb562);
        d.put(Floor, Some(1));
        assert_eq!(d.dye(Floor), Decor::default().dye(Floor));
        d.paint(Floor, 0x112233);
        d.put(Floor, Some(6));
        assert_eq!((d.dye(Floor), d.dye_of(Floor, 0)), (0x112233, 0x112233));
    }
    /// What moves is taken out, its shadow and its place stay, and put on again it is what it was.
    #[test]
    fn a_thing_can_be_taken_out_and_put_back() {
        let mut a = Art::new();
        let over = |to: &[u8], p: &Picture, s: Slot| {
            let (mut to, f) = (to.to_vec(), s.frame());
            let (l, t) = (((f.0 - LEFT) * FINE) as usize, ((TOP - f.1) * FINE) as usize);
            for y in 0..p.1.min(H - t) {
                for x in 0..p.0.min(W - l) {
                    let (i, j) = ((y * p.0 + x) * 4, ((y + t) * W + x + l) * 4);
                    let left = 255 - p.2[i + 3] as u32;
                    (0..4).for_each(|c| to[j + c] = (to[j + c] as u32 * left / 255 + p.2[i + c] as u32).min(255) as u8);
                }
            }
            to
        };
        for n in 0..8 {
            let mut d = Decor::default();
            Slot::ALL.into_iter().for_each(|s| d.put(s, Some(n % s.styles().len())));
            for s in Slot::LAYERS {
                a.make(&d, false, false, &ALL_THERE).unwrap();
                let (whole, who) = (a.dots.clone(), a.who.clone());
                for off in [Off::All, Off::Part] {
                    if off == Off::Part && part(s, d.style(s).unwrap()).is_none() {
                        assert!(a.alone(s, &d, false, false, off).is_none());
                        continue;
                    }
                    let mut offs = ALL_THERE;
                    offs[s as usize] = off;
                    a.make(&d, false, false, &offs).unwrap();
                    // Whoever moves can be clicked where it always is.
                    assert!(off != Off::All || a.who == who, "{s:?}");
                    let alone = a.alone(s, &d, false, false, off).unwrap();
                    let back = over(&a.dots, &alone, s);
                    // Only where something else stands before it there is a difference.
                    let bad = back.chunks(4).zip(whole.chunks(4)).filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 26)).count();
                    assert!(bad < 700, "{} {off:?}: {bad}", file(s, d.style(s).unwrap(), false));
                    assert!(a.dots != whole);
                }
            }
        }
    }
    #[test]
    fn what_is_written_is_read() {
        let mut d = Decor::default();
        assert_eq!(Decor::parse(&d.write()), d);
        d.put(Rug, Some(2));
        d.paint(Rug, 0x3a7ca5);
        d.put(Picture, Some(1));
        d.put(Picture, None);
        assert!(d.write().contains("rug = paw 3a7ca5\n"));
        let back = Decor::parse(&d.write());
        assert_eq!(back, d);
        assert_eq!((back.style(Picture), back.style(Rug)), (None, Some(2)));
        // A wall there must be.
        d.put(Wall, None);
        d.put(Closet, Some(77));
        assert_eq!((d.style(Wall), d.style(Closet)), (Some(0), Some(0)));
    }
    #[test]
    fn a_broken_file_changes_nothing() {
        for t in ["", "=", "rug", "rug = ", "rug = velvet zzz", "moon = paw 112233", "wall = no", "rug = 12345", "\u{0}\u{1}= = ="] {
            assert_eq!(Decor::parse(t), Decor::default(), "{t:?}");
        }
        assert_eq!(Decor::parse("tree = 102030 junk").dye(Tree), 0x102030);
    }
    #[test]
    fn every_style_has_its_picture() {
        let mut n = 1;
        for s in Slot::LAYERS {
            let (_, _, w, h) = s.frame();
            for i in 0..s.styles().len() {
                for o in [false, true].into_iter().filter(|o| !o || s == Closet) {
                    let png = BAKED.iter().find(|b| b.0 == file(s, i, o)).unwrap_or_else(|| panic!("{}", file(s, i, o)));
                    assert_eq!(sheet::size(png.1).unwrap(), ((w * FINE) as u32 * 3, (h * FINE) as u32 * 2), "{}", png.0);
                    n += 1;
                }
                let (w, h, dots) = Sample::new(s, i, (150, 108)).unwrap().dyed(0x3a7ca5);
                assert!((20..=150).contains(&w) && (20..=108).contains(&h) && dots.chunks(4).any(|d| d[3] == 255), "{}", file(s, i, false));
            }
        }
        // And those that have a part that moves come in two pieces more.
        let two = Slot::LAYERS.iter().flat_map(|s| (0..s.styles().len()).map(move |i| (*s, i))).filter_map(|(s, i)| Some((s, i, part(s, i)?)));
        for (s, i, name) in two {
            for end in ["body", name] {
                let png = BAKED.iter().find(|b| b.0 == format!("{}-{end}", file(s, i, false))).unwrap();
                let (_, _, w, h) = s.frame();
                assert_eq!(sheet::size(png.1).unwrap(), ((w * FINE) as u32 * 3, (h * FINE) as u32 * 2), "{}", png.0);
                n += 1;
            }
        }
        assert_eq!(n, BAKED.len());
    }
    /// It has always been yellow, and whoever has an old file keeps that. Only its cloth takes the colour.
    #[test]
    fn the_cushion_can_be_dyed() {
        let mut d = Decor::parse("rug = paw 3a7ca5\n");
        assert_eq!(d.dye(Bed), Bed.dye());
        d.paint(Bed, 0x3a7ca5);
        d.put(Bed, None);
        assert_eq!((d.style(Bed), Decor::parse(&d.write()).dye(Bed)), (Some(0), 0x3a7ca5));
        let of = |c: u32| bed(300, 126, c).unwrap();
        let (yellow, blue) = (of(Bed.dye()), of(0x3a7ca5));
        let dot = |p: &[u8], x: usize, y: usize| <[u8; 4]>::try_from(&p[(y * 300 + x) * 4..][..4]).unwrap();
        // The back of the rim, and the wool in the middle.
        let (rim, wool) = ((172, 42), (150, 70));
        let (a, b) = (dot(&yellow, rim.0, rim.1), dot(&blue, rim.0, rim.1));
        assert!(a[2] > 200 && a[0] < 110 && b[0] > 140 && b[2] < 90, "{a:?} {b:?}");
        assert_eq!(dot(&yellow, wool.0, wool.1), dot(&blue, wool.0, wool.1));
        assert!(dot(&blue, wool.0, wool.1).iter().all(|v| *v > 170));
        // Whatever the colour, it covers the same.
        assert!(yellow.chunks(4).zip(blue.chunks(4)).all(|(a, b)| a[3] == b[3] && (0..3).all(|c| b[c] <= b[3].saturating_add(2))));
        let (w, h, dots) = Sample::new(Bed, 0, (300, 126)).unwrap().dyed(0x3a7ca5);
        assert!((250..=300).contains(&w) && (80..=126).contains(&h) && dots.chunks(4).any(|d| d[3] == 255), "{w} {h}");
    }
    #[test]
    fn grey_becomes_what_it_would_have_been() {
        // Any colour in any light, painted grey first and dyed afterwards.
        for c in [0x3a7ca5, 0xf2ece0, 0x3b3a40, 0xd9534a] {
            let table = dyed(c);
            for l in 1..19 {
                let l = l as f32 * 0.1;
                let grey = (tone(GREY * l) * 255.0 + 0.5) as usize;
                for (i, k) in parts(c).into_iter().enumerate() {
                    let straight = tone(k * l) * 255.0;
                    assert!((table[i][grey] as f32 - straight).abs() < 3.5, "{c:06x} {l}: {} {straight}", table[i][grey]);
                }
            }
        }
    }
    #[test]
    fn only_what_you_change_changes() {
        let mut a = Art::new();
        let mut d = Decor::default();
        assert!(a.make(&d, false, false, &ALL_THERE).unwrap() && !a.make(&d, false, false, &ALL_THERE).unwrap());
        assert!(a.dots.chunks(4).filter(|c| c[3] > 250).count() > W * H * 9 / 10);
        for s in Slot::ROOM {
            let who = a.who.iter().filter(|w| **w == s as u8).count();
            assert!(who > 400, "{s:?} {who}");
            let was = a.dots.clone();
            d.paint(s, 0x7b5ea7);
            a.make(&d, false, false, &ALL_THERE).unwrap();
            let other = a.dots.chunks(4).zip(was.chunks(4)).zip(&a.who).filter(|((n, w), who)| n != w && **who == s as u8).count();
            assert!(other * 5 > who, "{s:?}: {other} of {who}");
            // What stands on the wardrobe's other side stays as it was.
            if !matches!(s, Wall | Floor) {
                let (x, y, w, h) = s.frame();
                let far = |i: usize| {
                    let (u, v) = (LEFT + (i % W) as f32 / FINE, TOP - (i / W) as f32 / FINE);
                    u < x - 1.0 || u > x + w + 1.0 || v > y + 1.0 || v < y - h - 1.0
                };
                assert!(a.dots.chunks(4).zip(was.chunks(4)).enumerate().all(|(i, (n, w))| n == w || !far(i)), "{s:?}");
            }
            if s.can_go() {
                d.put(s, None);
                a.make(&d, false, false, &ALL_THERE).unwrap();
                assert!(a.who.iter().all(|w| *w != s as u8), "{s:?}");
                d.put(s, Some(0));
                a.make(&d, false, false, &ALL_THERE).unwrap();
            }
        }
    }
    #[test]
    fn a_picture_keeps_its_light_in_every_size() {
        let dots: Vec<u8> = (0..40 * 30).flat_map(|i| if (i / 40 + i % 40) % 2 == 0 { [200, 100, 0, 255] } else { [0, 100, 200, 255] }).collect();
        for to in [(20, 15), (25, 19), (40, 30), (90, 61)] {
            let out = fit(&dots, (40, 30), to);
            assert_eq!(out.len(), to.0 * to.1 * 4);
            assert!(out.chunks(4).all(|d| d[3] == 255 && (99..=101).contains(&d[1])), "{to:?}");
        }
    }
}
