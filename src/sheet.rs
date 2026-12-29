//! Pictures of the cats in a file: to look at while drawing them, and for the README.
use crate::breed::{find, of, BREEDS};
use crate::cat::{self, Look};
use crate::diorama::Diorama;
use crate::icons::Icon;
use crate::life::{Cat, Habits, Mood, Sense};
use crate::pen::{bx, ink, Align, Pen, Studio};
use crate::pose::{pose, Act};
use crate::toys::{self, Play, Toy};
use crate::world::{Island, World};
use windows::core::*;
use windows::Win32::Foundation::GENERIC_WRITE;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;

pub fn target_props(alpha: D2D1_ALPHA_MODE) -> D2D1_RENDER_TARGET_PROPERTIES {
    D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: alpha }, dpiX: 96.0, dpiY: 96.0, ..Default::default() }
}

/// Draw into a PNG of this size.
pub fn png(path: &str, w: u32, h: u32, scale: f32, back: Option<u32>, draw: impl FnOnce(&Pen)) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let studio = Studio::new()?;
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let bmp = wic.CreateBitmap(w, h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
        let rt = studio.factory.CreateWicBitmapRenderTarget(&bmp, &target_props(D2D1_ALPHA_MODE_PREMULTIPLIED))?;
        rt.BeginDraw();
        let c = |c: u32, s: u32| (c >> s & 255) as f32 / 255.0;
        rt.Clear(Some(&back.map_or(D2D1_COLOR_F::default(), |b| D2D1_COLOR_F { r: c(b, 16), g: c(b, 8), b: c(b, 0), a: 1.0 })));
        draw(&Pen::new(&studio, &rt, scale));
        rt.EndDraw(None, None)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromFilename(&HSTRING::from(path), GENERIC_WRITE.0)?;
        let e = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        e.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        e.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or_else(Error::empty)?;
        frame.Initialize(None)?;
        frame.SetSize(w, h)?;
        frame.WriteSource(&bmp, std::ptr::null())?;
        frame.Commit()?;
        e.Commit()
    }
}

/// How large a PNG is.
pub fn size(png: &[u8]) -> Result<(u32, u32)> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(png)?;
        let (mut w, mut h) = (0, 0);
        wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?.GetSize(&mut w, &mut h)?;
        Ok((w, h))
    }
}

/// A PNG in this size, as premultiplied blue, green, red, alpha.
pub fn picture(png: &[u8], w: u32, h: u32) -> Result<Vec<u8>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(png)?;
        let frame = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let plain = wic.CreateFormatConverter()?;
        plain.Initialize(&frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let sized = wic.CreateBitmapScaler()?;
        sized.Initialize(&plain, w, h, WICBitmapInterpolationModeFant)?;
        let mut dots = vec![0u8; (w * h * 4) as usize];
        sized.CopyPixels(std::ptr::null(), w * 4, &mut dots)?;
        Ok(dots)
    }
}

/// The moment that shows best what an act is about: seconds and steps.
pub fn moment(a: Act) -> (f32, f32) {
    match a {
        Act::Yawn => (1.1, 0.0),
        Act::Blink | Act::Stretch | Act::Flop => (1.2, 0.0),
        Act::Sneeze => (0.95, 0.0),
        Act::Startle => (0.2, 0.0),
        Act::Pounce => (0.8, 0.0),
        Act::Swipe => (0.08, 0.0),
        Act::Five | Act::Shy => (1.0, 0.0),
        Act::Run | Act::Hop => (0.2, 0.2),
        Act::Wink | Act::Bow => (1.1, 0.0),
        Act::Flip => (0.47, 0.0),
        Act::Nudge => (1.9, 0.0),
        Act::Circle => (0.6, 0.0),
        Act::Catch => (1.6, 0.0),
        Act::Oiia => (0.45, 0.0),
        Act::Pop => (0.12, 0.0),
        Act::Cry | Act::Polite => (1.2, 0.0),
        Act::Huh => (0.6, 0.0),
        Act::Happy => (0.19, 0.0),
        Act::Vibe => (0.24, 0.0),
        Act::SideEye => (1.4, 0.0),
        Act::Bongo => (0.14, 0.0),
        Act::Drool => (2.4, 0.0),
        Act::Cough => (0.6, 0.0),
        Act::Ascend | Act::Load => (1.4, 0.0),
        _ => (0.4, 0.1),
    }
}

/// Everything one breed can do.
pub fn poses(path: &str, breed: usize) -> Result<()> {
    let (w, h) = (10.0 * 130.0, Act::ALL.len().div_ceil(10) as f32 * 140.0);
    png(path, (w * 1.5) as u32, (h * 1.5) as u32, 1.5, Some(0xe9e9e9), |pen| {
        for (i, act) in Act::ALL.iter().enumerate() {
            let (t, stride) = moment(*act);
            let (x, y) = ((i % 10) as f32 * 130.0 + 65.0, (i / 10) as f32 * 140.0 + 118.0);
            pen.at(x, y, 1.0, |pen| {
                let l = Look { breed: some(breed), pose: pose(*act, t, stride), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: *act == Act::Peek, keep: false };
                cat::paint(pen, &l);
                match act {
                    Act::Sleep => cat::bit(pen, cat::Bit::Z, (30.0, -48.0), 9.0, 0.3),
                    Act::Meow => cat::bubble(pen, (14.0, -88.0), "MEOW!", 1.0),
                    Act::Purr => cat::bit(pen, cat::Bit::Heart, (32.0, -86.0), 12.0, 0.3),
                    _ => {}
                }
            });
            pen.text(&format!("{act:?}"), bx(x - 60.0, y + 3.0, 120.0, 16.0), "Segoe UI", 9.0, 400, Align::Center, ink(0x555555));
        }
    })
}

/// Twelve moments of each act from the `from`th on, one row each.
fn film(path: &str, breed: usize, from: usize) -> Result<()> {
    let acts = &Act::ALL[from..(from + 12).min(Act::ALL.len())];
    png(path, 1560, acts.len() as u32 * 130, 1.0, Some(0xe9e9e9), |pen| {
        for (i, act) in acts.iter().enumerate() {
            for k in 0..12 {
                let t = k as f32 * 0.16;
                let (x, y) = (k as f32 * 130.0 + 65.0, i as f32 * 130.0 + 108.0);
                pen.at(x, y, 1.0, |pen| cat::paint(pen, &Look { breed: some(breed), pose: pose(*act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: *act == Act::Peek, keep: false }));
            }
            pen.text(&format!("{act:?}"), bx(4.0, i as f32 * 130.0 + 2.0, 120.0, 16.0), "Segoe UI", 10.0, 600, Align::Center, ink(0x555555));
        }
    })
}

/// The famous faces, large: two moments of each.
fn memes(path: &str, breed: usize) -> Result<()> {
    let from = Act::ALL.iter().position(|a| *a == Act::Oiia).unwrap_or(0);
    png(path, 1560, 1490, 1.0, Some(0xe9e9e9), |pen| {
        for (i, act) in Act::ALL[from..].iter().enumerate() {
            for k in 0..2 {
                let t = moment(*act).0 + k as f32 * 0.21;
                let (x, y) = (((i % 4) * 2 + k) as f32 * 195.0 + 97.0, (i / 4) as f32 * 370.0 + 320.0);
                pen.at(x, y, 2.6, |pen| cat::paint(pen, &Look { breed: some(breed), pose: pose(*act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false }));
                let word =
                    [(Act::Huh, "Huh?"), (Act::Happy, "Happy happy happy"), (Act::Oiia, "O I I A I O"), (Act::Cough, "Khặc khặc!"), (Act::Load, "Đang tải...")].iter().find(|w| w.0 == *act && k == 0);
                if let Some((_, word)) = word {
                    pen.at(x, y - 245.0, 1.6, |pen| cat::bubble(pen, (0.0, 0.0), word, 1.0));
                }
                pen.text(&format!("{act:?} {t:.2}"), bx(x - 90.0, y + 12.0, 180.0, 18.0), "Segoe UI", 12.0, 600, Align::Center, ink(0x555555));
            }
        }
    })
}

pub fn famous(dir: &str) -> Result<()> {
    [0, 1, 3, 4].into_iter().try_for_each(|b| memes(&format!("{dir}/memes-{}.png", SOME[b]), b))
}

/// How it lies down, moment by moment, the way it is seen on the screen: nothing may jump into the picture.
fn lying(path: &str, breed: usize) -> Result<()> {
    const WAYS: [(Act, Act); 7] =
        [(Act::Sit, Act::Side), (Act::Loaf, Act::Side), (Act::Sit, Act::Flop), (Act::Side, Act::Dream), (Act::Sleep, Act::Upside), (Act::Sit, Act::Sphinx), (Act::Loaf, Act::Sprawl)];
    png(path, 2200, WAYS.len() as u32 * 190, 1.0, Some(0xe9e9e9), |pen| {
        for (i, (from, to)) in WAYS.into_iter().enumerate() {
            let mut shape = pose(from, 3.0, 3.0);
            for k in 0..11 {
                let (x, y) = (k as f32 * 200.0 + 100.0, i as f32 * 190.0 + 160.0);
                let t = k as f32 * 0.1;
                pen.at(x, y, 1.7, |pen| cat::paint(pen, &Look { breed: some(breed), pose: shape, t, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false }));
                for j in 0..6 {
                    let t = t + j as f32 / 60.0;
                    shape = shape.toward(&pose(to, t, t), 1.0 - (-to.haste() / 60.0).exp());
                }
            }
            pen.text(&format!("{from:?} > {to:?}"), bx(4.0, i as f32 * 190.0 + 2.0, 160.0, 16.0), "Segoe UI", 11.0, 600, Align::Left, ink(0x555555));
        }
    })
}

/// Soles and toes of some that lie about, large, to both sides.
fn soles(path: &str) -> Result<()> {
    const HOW: [(Act, f32); 5] = [(Act::Side, 1.0), (Act::Flop, 1.6), (Act::Dream, 1.2), (Act::Upside, 1.0), (Act::Kick, 0.7)];
    png(path, 2000, 1500, 1.0, Some(0xe9e9e9), |pen| {
        for row in 0..6 {
            for (k, (act, t)) in HOW.into_iter().enumerate() {
                let face = if row % 2 == 0 { 1.0 } else { -1.0 };
                let (x, y) = (k as f32 * 400.0 + 200.0, row as f32 * 250.0 + 225.0);
                pen.at(x, y, 3.6, |pen| cat::paint(pen, &Look { breed: some([0, 1, 3, 7, 8, 11][row]), pose: pose(act, t, t), t, face, spin: 0.0, shadow: 1.0, behind: false, keep: false }));
            }
        }
    })
}

pub fn lies(dir: &str) -> Result<()> {
    soles(&format!("{dir}/soles.png"))?;
    [0, 1, 3, 4].into_iter().try_for_each(|b| lying(&format!("{dir}/lying-{}.png", SOME[b]), b))
}

/// One stride of every gait. The marks on the ground stand still while the cat goes on: a paw that stands has to stay on its mark.
fn gaits(path: &str, breed: usize) -> Result<()> {
    use crate::skits::Gait;
    png(path, 1800, 800, 1.0, Some(0xe9e9e9), |pen| {
        for (i, g) in Gait::ALL.into_iter().enumerate() {
            let (_, stride) = g.speed();
            for k in 0..10 {
                let (at, y) = (k as f32 / 10.0, i as f32 * 160.0 + 140.0);
                let x = k as f32 * 180.0 + 90.0;
                let z = 1.35;
                pen.at(x, y, z, |pen| {
                    for m in -3..8 {
                        let m = m as f32 * 20.0 - at * stride;
                        if m.abs() < 60.0 {
                            pen.line(&[(m, 6.0), (m, 9.0)], 1.0, ink(0x777777));
                        }
                    }
                    cat::paint(pen, &Look { breed: some(breed), pose: pose(g.act(), 1.0, at), t: at, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false })
                });
            }
            pen.text(&format!("{g:?}"), bx(4.0, i as f32 * 160.0 + 4.0, 80.0, 16.0), "Segoe UI", 11.0, 600, Align::Center, ink(0x555555));
        }
    })
}

/// What the cat knocks over, from the first push to the pieces.
fn wares(path: &str) -> Result<()> {
    use crate::ware::{paint, Item, Ware};
    let mut dice = crate::life::Dice::new(5);
    png(path, 1500, 640, 1.0, Some(0xe9e9e9), |pen| {
        for (row, (kind, floor)) in [(Ware::Glass, 0.0), (Ware::Plant, 0.0), (Ware::Glass, 60.0), (Ware::Plant, 60.0)].into_iter().enumerate() {
            let mut i = Item::new(kind, 0.0, 0.0, 1.0);
            (0..40).for_each(|_| _ = i.step(1.0 / 60.0, 1.0, &mut dice));
            for k in 0..10 {
                if k == 1 {
                    i.topple(floor, 1.0, 1.0);
                }
                let (x, y) = (k as f32 * 150.0 + 60.0, row as f32 * 160.0 + 100.0 - floor * 0.4);
                pen.at(x + i.x * 1.5, y + i.y * 1.5, 1.5, |pen| paint(pen, &i));
                (0..if k > 6 { 24 } else { 5 }).for_each(|_| _ = i.step(1.0 / 60.0, 1.0, &mut dice));
            }
        }
    })
}

/// Everybody who may drop by, at a few moments.
fn guests(path: &str) -> Result<()> {
    use crate::guests::{paint, Guest, Kind};
    let w = crate::world::sample();
    let mut dice = crate::life::Dice::new(3);
    png(path, 1200, 960, 1.0, Some(0xe9e9e9), |pen| {
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            let mut g = Guest::new(kind, 900.0, &w, 1.0, &mut dice);
            for k in 0..6 {
                for _ in 0..42 {
                    g.step(1.0 / 60.0, &w.grounds(), (900.0, 1080.0), false, 1.0, &mut dice);
                }
                let zoom = if kind == Kind::Bubbles { 0.75 } else { 2.4 };
                let down = if kind.flies() { 80.0 } else { 120.0 };
                pen.at(k as f32 * 200.0 + 100.0, i as f32 * 160.0 + down, zoom, |pen| paint(pen, &g, 1.0, g.age));
            }
        }
    })
}

/// Cats without anything behind them, to be laid over a picture of the room.
fn props(path: &str, zoom: f32) -> Result<()> {
    let acts = [Act::Claw, Act::Eat, Act::Box, Act::Dig, Act::LookUp, Act::Drink, Act::Shy];
    png(path, acts.len() as u32 * 200, 200, 1.0, None, |pen| {
        for (i, act) in acts.into_iter().enumerate() {
            pen.at(i as f32 * 200.0 + 100.0, 170.0, zoom, |pen| {
                cat::paint(pen, &Look { breed: some(1), pose: pose(act, 0.5, 0.0), t: 0.5, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false })
            });
        }
    })
}

/// A few cats that differ as much as can be. See `breed::find`.
const SOME: [&str; 12] = ["black", "orange", "tuxedo", "calico", "siamese", "british", "fold", "munchkin", "persian", "mainecoon", "bengal", "sphynx"];
fn some(i: usize) -> &'static crate::breed::Fur {
    of(find(SOME[i], ""))
}

/// Every breed in all its coats: a row for each, from the `first` on.
pub fn breeds(path: &str, act: Act, first: usize) -> Result<()> {
    let some = &BREEDS[first..BREEDS.len().min(first + 4)];
    let (w, h) = (8.0 * 130.0, some.len() as f32 * 150.0);
    png(path, (w * 1.4) as u32, (h * 1.4) as u32, 1.4, Some(0xe9e9e9), |pen| {
        for (row, b) in some.iter().enumerate() {
            for (i, c) in b.coats.iter().enumerate() {
                let (x, y) = (i as f32 * 130.0 + 65.0, row as f32 * 150.0 + 118.0);
                pen.at(x, y, 1.0, |pen| cat::paint(pen, &Look { breed: c, pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false }));
                pen.text(c.vi, bx(x - 65.0, y + 6.0, 130.0, 16.0), "Segoe UI", 10.0, 400, Align::Center, ink(0x444444));
            }
            pen.text(b.vi, bx(8.0, row as f32 * 150.0 + 2.0, 200.0, 16.0), "Segoe UI", 11.0, 700, Align::Left, ink(0x222222));
        }
    })
}

/// The icon: the face of the black cat, as a file with pictures of several sizes.
fn icon(dir: &str) -> Result<()> {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let mut pictures = vec![];
    for n in sizes {
        let file = format!("{dir}/icon-{n}.png");
        png(&file, n, n, n as f32 / 64.0, None, |pen| {
            // On a tile: a black cat alone would be lost on a dark taskbar.
            pen.round_box(bx(2.0, 2.0, 60.0, 60.0), 15.0, ink(0xf3bb3c));
            let p = pose(Act::Peek, 0.0, 0.0);
            pen.at(32.0, 54.5, 0.96, |pen| cat::paint(pen, &Look { breed: some(0), pose: p, t: 0.0, face: 1.0, spin: 0.0, shadow: 0.0, behind: true, keep: false }));
        })?;
        pictures.push(std::fs::read(&file).map_err(|_| Error::empty())?);
        if n != 256 {
            let _ = std::fs::remove_file(&file);
        }
    }
    let mut out = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len() as u32;
    for (n, p) in sizes.iter().zip(&pictures) {
        let side = if *n == 256 { 0 } else { *n as u8 };
        out.extend([side, side, 0, 0, 1, 0, 32, 0]);
        out.extend((p.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        at += p.len() as u32;
    }
    pictures.iter().for_each(|p| out.extend(p));
    std::fs::write(format!("{dir}/purrch.ico"), out).map_err(|_| Error::empty())
}

/// One cat turning round, and what it looks like at the size it has on the taskbar.
fn turning(path: &str, breed: usize) -> Result<()> {
    png(path, 1100, 260, 1.0, Some(0xe9e9e9), |pen| {
        let at = |x: f32, y: f32, k: f32, act: Act, face: f32, spin: f32| {
            pen.at(x, y, k, |pen| cat::paint(pen, &Look { breed: some(breed), pose: pose(act, 0.3, 0.1), t: 0.3, face, spin, shadow: 1.0, behind: false, keep: false }))
        };
        for i in 0..8 {
            at(75.0 + i as f32 * 135.0, 150.0, 1.25, Act::Stand, 1.0, i as f32 * std::f32::consts::TAU / 8.0);
        }
        for (i, act) in [Act::Stand, Act::Walk, Act::Run, Act::Sit, Act::Loaf, Act::Sleep, Act::Jump, Act::Cheer].into_iter().enumerate() {
            at(75.0 + i as f32 * 135.0, 235.0, 0.5, act, if i % 2 == 0 { 1.0 } else { -1.0 }, 0.0);
        }
    })
}

/// The room, as the program carries it with it. Only `fine` is good enough for that.
pub fn rooms(dir: &str, fine: bool, only: Option<&str>) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    // The cushion alone, cut out of the picture.
    let (w, _, dots) = Diorama::bed().picture(4.0, 3);
    let inked: Vec<(usize, usize)> = dots.chunks(4).enumerate().filter(|d| d.1[3] > 0).map(|d| (d.0 % w, d.0 / w)).collect();
    let ends = |of: fn(&(usize, usize)) -> usize| (inked.iter().map(of).min().unwrap_or(0), inked.iter().map(of).max().unwrap_or(0) + 1);
    let ((x0, x1), (y0, y1)) = (ends(|p| p.0), ends(|p| p.1));
    let cut: Vec<u8> = (y0..y1).flat_map(|y| dots[(y * w + x0) * 4..(y * w + x1) * 4].iter().copied()).collect();
    png(&format!("{dir}/bed.png"), (x1 - x0) as u32, (y1 - y0) as u32, 1.0, None, |pen| pen.dots(0, 0, x1 - x0, y1 - y0, &cut))?;
    let (scale, looks) = if fine { (2.0, 3) } else { (1.25, 1) };
    let save = |name: String, (w, h, dots): crate::diorama::Picture| png(&format!("{dir}/{name}.png"), w as u32, h as u32, 1.0, None, |pen| pen.dots(0, 0, w, h, &dots));
    for (name, night) in [("day", false), ("night", true)].into_iter().filter(|n| only.is_none_or(|o| o == n.0)) {
        let d = Diorama::new(night, true);
        save(format!("loose-{name}"), d.loose(scale, looks))?;
        save(format!("bits-{name}"), d.bits(scale, looks))?;
        save(format!("shades-{name}"), d.shades(if fine { 1.0 } else { 0.5 }, if fine { 2 } else { 1 }))?;
        save(format!("room-{name}"), d.room(scale, looks))?;
        if night {
            // The lamp has fallen off the shelf.
            save("room-dark".into(), Diorama::new(true, false).room(scale, looks))?;
        }
    }
    Ok(())
}

/// The toys, and a cat as close as it gets.
fn close(path: &str) -> Result<()> {
    png(path, 1200, 560, 1.0, Some(0x93c2b4), |pen| {
        for (i, toy) in Toy::ALL.into_iter().enumerate() {
            pen.at(90.0 + i as f32 * 130.0, 70.0, 2.2, |pen| toys::paint(pen, toy, &Play { t: 0.4, roll: 0.0, turn: 0.0, face: 1.0, shadow: 1.0 }));
        }
        for (i, (b, act)) in [(0, Act::Sit), (1, Act::Wave), (3, Act::Stand), (8, Act::Sit), (10, Act::Flat)].into_iter().enumerate() {
            pen.at(130.0 + i as f32 * 235.0, 520.0, 3.0, |pen| {
                cat::paint(pen, &Look { breed: some(b), pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false })
            });
        }
    })
}

/// All around it, and close to its face.
fn model(path: &str, first: usize) -> Result<()> {
    png(path, 1500, 1080, 1.0, Some(0x93c2b4), |pen| {
        for (row, b) in (first..BREEDS.len().min(first + 3)).enumerate() {
            let base = 345.0 + row as f32 * 360.0;
            let cat = |x: f32, y: f32, k: f32, act: Act, spin: f32| {
                pen.at(x, y, k, |pen| cat::paint(pen, &Look { breed: of((b, 0)), pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin, shadow: 1.0, behind: false, keep: false }));
            };
            for (i, (act, spin)) in [(Act::Stand, 0.0), (Act::Stand, 0.95), (Act::Stand, -0.56), (Act::Stand, -2.3), (Act::Sit, 0.0), (Act::Sit, -1.0)].into_iter().enumerate() {
                cat(100.0 + (i % 3) as f32 * 195.0, base - 185.0 + (i / 3) as f32 * 175.0, 1.7, act, spin);
            }
            cat(800.0, base - 5.0, 3.7, Act::Sit, 0.0);
            cat(1190.0, base - 5.0, 3.7, Act::Stand, 0.0);
        }
    })
}

/// How it goes behind the icon of an app, looks over it, and comes out again: twenty pictures a second.
pub fn hiding(dir: &str) -> Result<()> {
    for (name, wholly, find) in [("in", true, false), ("look", false, false), ("out", true, true)] {
        let icons = (0..5).map(|i| Icon::plain(500 + i * 104, 1032, 94, 86)).collect();
        let bar = Island::new(480.0, 1040.0, 1022.0);
        let w = World { left: 0.0, right: 1500.0, top: 0.0, floor: 1022.0, base: 1140.0, bottom: 1140.0, islands: vec![bar], k: 2.0, covered: false, den: None, nest: None, icons };
        let h = Habits { s: 1.2, home_right: false, mood: Mood::Normal, hunts: false, kind: 0, guests: false, hides: true };
        let mut s = Sense { pointer: (-900.0, 300.0), idle: 0.0, night: false };
        let mut c = Cat::new(&w, &h, 11);
        c.hide(&w, wholly);
        let step = |c: &mut Cat, s: &Sense| c.step(1.0 / 60.0, &w, &h, s);
        let behind = |c: &Cat| c.veil().is_some_and(|v| v.line.is_some());
        (0..3000).find(|_| {
            step(&mut c, &s);
            if name == "in" {
                behind(&c)
            } else {
                c.gone()
            }
        });
        if name == "look" {
            (0..3000).find(|_| {
                step(&mut c, &s);
                !c.gone()
            });
        }
        if find {
            s.pointer = (c.x, 1080.0);
        }
        png(&format!("{dir}/hide-{name}.png"), 1800, 1000, 1.0, Some(0x9fb8c4), |pen| {
            for i in 0..32 {
                // This dot of the world is in the upper left corner.
                let (x, y) = ((i % 8) * 225, (i / 8) * 250);
                let (x0, y0) = (w.icons.iter().map(|i| i.mid()).min_by(|a, b| (a - c.x).abs().total_cmp(&(b - c.x).abs())).unwrap_or(c.x) as i32 - 112, 890);
                pen.round_box(bx(x as f32, (y + 1022 - y0) as f32, 224.0, 118.0), 1.0, ink(0x2b2d33));
                for i in w.icons.iter().filter(|i| i.x0 > x0 as f32 && i.x1 < (x0 + 224) as f32) {
                    pen.round_box(bx(i.x0 - x0 as f32 + x as f32, i.top - y0 as f32 + y as f32, i.x1 - i.x0, i.bottom - i.top), 13.0, ink(0x4a8df0));
                }
                let look = Look { breed: of((3, 0)), pose: c.picture(), t: c.clock, face: c.face, spin: 0.0, shadow: c.shadow(&w, &h), behind: c.behind(), keep: false };
                if !c.gone() && (c.x - x0 as f32 - 112.0).abs() < 60.0 {
                    pen.at(c.x - x0 as f32 + x as f32, c.y - y0 as f32 + y as f32, h.s, |pen| {
                        match c.veil() {
                            Some(v) => cat::paint_cut(pen, &look, Some(&|k| v.cut(&w.icons, k.x - x + x0, k.y - y + y0, k.w, k.h, &mut k.dots))),
                            None => cat::paint(pen, &look),
                        }
                        c.motes.iter().for_each(|m| cat::bit(pen, m.kind, ((m.x - c.x) / h.s, (m.y - c.y) / h.s), m.size, m.part()));
                    });
                }
                (0..3).for_each(|_| step(&mut c, &s));
            }
        })?;
    }
    Ok(())
}

/// The cat as it is on the bar, and below it as it is in the room: the same one, whatever its size.
fn sizes(path: &str) -> Result<()> {
    png(path, 640, 170, 1.0, Some(0x93c2b4), |pen| {
        for (i, (b, act)) in [(0, Act::Sit), (0, Act::Walk), (1, Act::Sit), (3, Act::Stand), (5, Act::Wave), (8, Act::Sit), (10, Act::Stand), (7, Act::Loaf)].into_iter().enumerate() {
            for (y, k) in [(62.0, 0.5), (155.0, 0.75)] {
                pen.at(40.0 + i as f32 * 80.0, y, k, |pen| cat::paint(pen, &Look { breed: some(b), pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false }));
            }
        }
    })
}

/// Every breed from all sides, and all of them together.
pub fn models(dir: &str) -> Result<()> {
    (0..BREEDS.len().div_ceil(4)).try_for_each(|i| breeds(&format!("{dir}/breeds-{i}.png"), if i % 2 == 0 { Act::Stand } else { Act::Sit }, i * 4))?;
    (0..BREEDS.len().div_ceil(3)).try_for_each(|i| model(&format!("{dir}/model-{i}.png"), i * 3))
}

pub fn all(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    sizes(&format!("{dir}/sizes.png"))?;
    crate::room::Room::draw(dir)?;
    crate::menu::Menu::draw(dir)?;
    crate::faces::Faces::draw(dir)?;
    close(&format!("{dir}/close.png"))?;
    models(dir)?;
    poses(&format!("{dir}/poses.png"), 0)?;
    poses(&format!("{dir}/poses-orange.png"), 1)?;
    gaits(&format!("{dir}/gaits.png"), 1)?;
    famous(dir)?;
    guests(&format!("{dir}/guests.png"))?;
    wares(&format!("{dir}/wares.png"))?;
    props(&format!("{dir}/props.png"), 1.0)?;
    for i in 0..Act::ALL.len().div_ceil(12) {
        film(&format!("{dir}/film-{i}.png"), 1, i * 12)?;
    }
    turning(&format!("{dir}/turning.png"), 0)?;
    icon(dir)
}
