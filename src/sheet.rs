//! Pictures of the cats in a file: to look at while drawing them, and for the README.
use crate::breed::{find, of, BREEDS};
use crate::cat::{self, Look};
use crate::decor::{self, Slot};
use crate::diary::{tall, youth};
use crate::diorama::{self, Diorama, Layers, Picture};
use crate::props;
use crate::dress::{Outfit, BARE};
use crate::icons::Icon;
use crate::life::{Cat, Habits, Sense};
use crate::pen::{bx, ink, Align, Box2, Pen, Studio};
use crate::pose::{pose, Act, Pose};
use crate::toys::{self, Play, Toy};
use crate::words::Word;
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

/// Draw into a picture in memory: premultiplied blue, green, red, alpha.
pub fn dots(w: u32, h: u32, draw: impl FnOnce(&Pen)) -> Result<Vec<u8>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let studio = Studio::new()?;
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let bmp = wic.CreateBitmap(w, h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
        let rt = studio.factory.CreateWicBitmapRenderTarget(&bmp, &target_props(D2D1_ALPHA_MODE_PREMULTIPLIED))?;
        rt.BeginDraw();
        rt.Clear(Some(&D2D1_COLOR_F::default()));
        draw(&Pen::new(&studio, &rt, 1.0));
        rt.EndDraw(None, None)?;
        let mut dots = vec![0u8; (w * h * 4) as usize];
        bmp.CopyPixels(std::ptr::null(), w * 4, &mut dots)?;
        Ok(dots)
    }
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

/// A PNG as it is, `w` times `h` dots of red, green, blue, alpha that mean what they say: no colour is changed by its alpha.
pub fn plain(png: &[u8], w: u32, h: u32) -> Result<Vec<u8>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(png)?;
        let frame = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let plain = wic.CreateFormatConverter()?;
        plain.Initialize(&frame, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut dots = vec![0u8; (w * h * 4) as usize];
        plain.CopyPixels(std::ptr::null(), w * 4, &mut dots)?;
        Ok(dots)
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

/// Everything that can be over its head, to look at while working on it.
pub fn signs(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    png(&format!("{dir}/signs.png"), 1200, 900, 3.0, Some(0xb9d9d2), |pen| {
        for (i, w) in crate::words::WORDS.iter().enumerate() {
            cat::bubble(pen, (40.0 + (i % 5) as f32 * 80.0, 32.0 + (i / 5) as f32 * 31.0), *w, i % 2 == 0, 1.0, 0.7);
        }
    })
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
                let l = Look { breed: some(breed), pose: some(breed).pose(*act, t, stride), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: *act == Act::Peek, shape: 2.0, mop: 0.0, wear: BARE, keep: false };
                cat::paint(pen, &l);
                match act {
                    Act::Sleep => cat::bit(pen, cat::Bit::Z, (30.0, -48.0), 9.0, 0.3),
                    Act::Meow => cat::bubble(pen, (14.0, -88.0), Word::Noise("Meow!", "Meo!"), false, 1.0, 0.0),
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
                pen.at(x, y, 1.0, |pen| {
                    cat::paint(pen, &Look { breed: some(breed), pose: some(breed).pose(*act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: *act == Act::Peek, shape: 2.0, mop: 0.0, wear: BARE, keep: false })
                });
            }
            pen.text(&format!("{act:?}"), bx(4.0, i as f32 * 130.0 + 2.0, 120.0, 16.0), "Segoe UI", 10.0, 600, Align::Center, ink(0x555555));
        }
    })
}

/// The famous faces, large: two moments of each, without what would cover the next one.
fn memes(path: &str, breed: usize) -> Result<()> {
    let from = Act::ALL.iter().position(|a| *a == Act::Oiia).unwrap_or(0);
    png(path, 1560, 1490, 1.0, Some(0xe9e9e9), |pen| {
        for (i, act) in Act::ALL[from..].iter().enumerate() {
            for k in 0..2 {
                let t = moment(*act).0 + k as f32 * 0.21;
                let (x, y) = (((i % 4) * 2 + k) as f32 * 195.0 + 97.0, (i / 4) as f32 * 370.0 + 320.0);
                pen.at(x, y, 2.6, |pen| {
                    cat::paint(pen, &Look { breed: some(breed), pose: Pose { halo: 0.0, ..some(breed).pose(*act, t, t) }, t, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false })
                });
                let word =
                    [(Act::Huh, "Huh?"), (Act::Happy, "Happy happy happy"), (Act::Oiia, "O I I A I O"), (Act::Cough, "Khặc khặc!"), (Act::Load, "Đang tải...")].iter().find(|w| w.0 == *act && k == 0);
                if let Some((_, word)) = word {
                    pen.at(x, y - 245.0, 1.6, |pen| cat::bubble(pen, (0.0, 0.0), Word::Noise(word, word), false, 1.0, 0.0));
                }
                pen.text(&format!("{act:?} {t:.2}"), bx(x - 90.0, y + 12.0, 180.0, 18.0), "Segoe UI", 12.0, 600, Align::Center, ink(0x555555));
            }
        }
    })
}

/// The last four next to each other, larger still, in coats like those of the cats they are of.
fn likeness(path: &str) -> Result<()> {
    const WHO: [(Act, &str, &str, f32); 4] = [(Act::Drool, "moggy", "tabby", 2.6), (Act::Cough, "van", "cream", 0.9), (Act::Ascend, "van", "black", 1.6), (Act::Load, "moggy", "orange", 1.6)];
    png(path, 1960, 560, 1.0, Some(0xe9e9e9), |pen| {
        for (i, (act, breed, coat, t)) in WHO.into_iter().enumerate() {
            let look = Look { breed: of(find(breed, coat)), pose: of(find(breed, coat)).pose(act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false };
            pen.at(i as f32 * 490.0 + 245.0, 510.0, 4.2 - 1.0 * look.pose.halo, |pen| cat::paint(pen, &look));
        }
    })
}

/// The same four as large as they are on the bar, moment by moment, on light and on dark: what they are about has to be seen here.
fn small(path: &str) -> Result<()> {
    const WHO: [(Act, &str, &str, f32); 4] = [(Act::Drool, "moggy", "tabby", 0.42), (Act::Cough, "van", "cream", 0.1), (Act::Ascend, "van", "black", 0.15), (Act::Load, "moggy", "orange", 0.15)];
    png(path, 1200, 400, 1.0, Some(0xe9e9e9), |pen| {
        pen.round_box(bx(600.0, 0.0, 600.0, 400.0), 0.0, ink(0x202024));
        for (i, (act, breed, coat, by)) in WHO.into_iter().enumerate() {
            for k in 0..16 {
                let t = 0.2 + (k % 8) as f32 * by;
                let look = Look { breed: of(find(breed, coat)), pose: of(find(breed, coat)).pose(act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false };
                pen.at(k as f32 * 75.0 + 37.0, i as f32 * 98.0 + 86.0, 0.675, |pen| cat::paint(pen, &look));
            }
        }
    })
}

/// Their heads from close by, from all sides: here one sees whether everything hangs together.
fn joints(path: &str, breed: &'static crate::breed::Fur) -> Result<()> {
    const WHO: [(Act, [f32; 2]); 4] = [(Act::Drool, [3.55, 2.6]), (Act::Cough, [0.45, 0.62]), (Act::Ascend, [0.5, 1.6]), (Act::Load, [0.35, 1.6])];
    png(path, 2000, 1680, 1.0, Some(0xe9e9e9), |pen| {
        for (row, (act, times)) in WHO.into_iter().enumerate() {
            for (k, (t, face)) in [(times[0], 1.0), (times[1], 1.0), (times[1], 0.35), (times[1], -0.35), (times[1], -1.0)].into_iter().enumerate() {
                let look = Look { breed, pose: Pose { halo: 0.0, ..breed.pose(act, t, t) }, t, face, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false };
                pen.at(k as f32 * 400.0 + 200.0, row as f32 * 410.0 + 400.0, 4.2, |pen| cat::paint(pen, &look));
            }
        }
    })
}

pub fn famous(dir: &str) -> Result<()> {
    likeness(&format!("{dir}/memes-likeness.png"))?;
    small(&format!("{dir}/memes-small.png"))?;
    for (breed, coat) in [("moggy", "orange"), ("moggy", "black"), ("van", "black"), ("persian", ""), ("sphynx", "")] {
        joints(&format!("{dir}/memes-joints-{breed}-{coat}.png"), of(find(breed, coat)))?;
    }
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
                pen.at(x, y, 1.7, |pen| cat::paint(pen, &Look { breed: some(breed), pose: shape, t, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false }));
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
                pen.at(x, y, 3.6, |pen| {
                    cat::paint(pen, &Look { breed: some([0, 1, 3, 7, 8, 11][row]), pose: some([0, 1, 3, 7, 8, 11][row]).pose(act, t, t), t, face, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false })
                });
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
                    cat::paint(pen, &Look { breed: some(breed), pose: some(breed).pose(g.act(), 1.0, at), t: at, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false })
                });
            }
            pen.text(&format!("{g:?}"), bx(4.0, i as f32 * 160.0 + 4.0, 80.0, 16.0), "Segoe UI", 11.0, 600, Align::Center, ink(0x555555));
        }
    })
}

/// The one that looks like a rabbit: its coats, all around it, every gait and leap moment by moment, and whatever else it does.
pub fn hare(dir: &str) -> Result<()> {
    use crate::skits::Gait;
    let _ = std::fs::create_dir_all(dir);
    let look = |coat: usize, act: Act, t: f32, stride: f32, spin: f32, face: f32| {
        let breed = of((find("rabbit", "").0, coat));
        Look { breed, pose: breed.pose(act, t, stride), t, face, spin, shadow: 1.0, behind: act == Act::Peek, shape: 2.0, mop: 0.0, wear: BARE, keep: false }
    };
    png(&format!("{dir}/hare-coats.png"), 1600, 1560, 1.0, Some(0xb9d9d2), |pen| {
        for i in 0..8 {
            let x = 100.0 + (i % 4) as f32 * 400.0;
            for (j, act) in [Act::Sit, Act::Stand].into_iter().enumerate() {
                pen.at(x + j as f32 * 200.0, 290.0 + (i / 4) as f32 * 300.0, 2.5, |pen| cat::paint(pen, &look(i, act, 0.4, 0.0, 0.0, if j == 0 { 0.0 } else { 1.0 })));
            }
            pen.at(100.0 + i as f32 * 200.0, 850.0, 2.0, |pen| cat::paint(pen, &look(3, Act::Stand, 0.4, 0.0, i as f32 * std::f32::consts::TAU / 8.0, 1.0)));
            for (row, act) in [Act::Sit, Act::Stand, Act::Tail].into_iter().enumerate() {
                let l = look(i, act, 0.6, 0.0, 0.0, 1.0);
                let young = [1.0, 0.75, 0.5, 0.25, 0.0, 0.0, 0.0, 0.0][i];
                let shape = [2.0, 2.0, 2.0, 2.0, 0.0, 1.0, 3.0, 4.0][i];
                pen.at(100.0 + i as f32 * 200.0, 1070.0 + row as f32 * 220.0, 1.9 * tall(young), |pen| cat::paint(pen, &Look { pose: l.pose.aged(young), shape, ..l }));
            }
        }
    })?;
    png(&format!("{dir}/hare-gaits.png"), 1920, 1330, 1.0, Some(0xe9e9e9), |pen| {
        for (i, g) in Gait::ALL.into_iter().enumerate() {
            let (_, stride) = crate::hare::speed(g);
            for k in 0..12 {
                let (at, y) = (k as f32 / 12.0, i as f32 * 190.0 + 160.0);
                pen.at(k as f32 * 160.0 + 80.0, y, 1.35, |pen| {
                    for m in (-6..14).map(|m| m as f32 * 20.0 - at * stride).filter(|m| m.abs() < 54.0) {
                        pen.line(&[(m, 6.0), (m, 9.0)], 1.0, ink(0x777777));
                    }
                    cat::paint(pen, &look(1, g.act(), 1.0, at, 0.0, 1.0));
                });
            }
        }
        for (i, (act, secs)) in [(Act::Flip, 1.8), (Act::Tap, 0.6)].into_iter().enumerate() {
            for k in 0..12 {
                pen.at(k as f32 * 160.0 + 80.0, 1110.0 + i as f32 * 190.0, 1.35, |pen| cat::paint(pen, &look(3, act, k as f32 / 11.0 * secs, 0.0, 0.0, 1.0)));
            }
        }
    })?;
    for (n, acts) in Act::ALL.chunks(60).enumerate() {
        png(&format!("{dir}/hare-acts-{n}.png"), 1800, 1200, 1.0, Some(0xe9e9e9), |pen| {
            for (i, act) in acts.iter().enumerate() {
                let (t, stride) = moment(*act);
                let (x, y) = ((i % 10) as f32 * 180.0 + 90.0, (i / 10) as f32 * 200.0 + 175.0);
                pen.at(x, y, 1.45, |pen| cat::paint(pen, &look([3, 1][i % 2], *act, t, stride, 0.0, 1.0)));
                pen.text(&format!("{act:?}"), bx(x - 60.0, y + 5.0, 120.0, 16.0), "Segoe UI", 11.0, 400, Align::Center, ink(0x555555));
            }
        })?;
    }
    // Something on its head, round its neck and on its back.
    png(&format!("{dir}/hare-worn.png"), 1800, 1000, 1.0, Some(0xe9e9e9), |pen| {
        for i in 0..crate::dress::MANY {
            pen.at((i % 12) as f32 * 150.0 + 75.0, (i / 12) as f32 * 195.0 + 180.0, 1.35, |pen| cat::paint(pen, &Look { wear: BARE.only(Some(i)), ..look(4, Act::Sit, 0.4, 0.0, 0.0, 1.0) }));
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
                cat::paint(pen, &Look { breed: some(1), pose: some(1).pose(act, 0.5, 0.0), t: 0.5, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false })
            });
        }
    })
}

/// A few cats that differ as much as can be. See `breed::find`.
const SOME: [&str; 12] = ["black", "orange", "tuxedo", "calico", "siamese", "british", "fold", "munchkin", "persian", "mainecoon", "bengal", "sphynx"];
fn some(i: usize) -> &'static crate::breed::Fur {
    of(find(SOME[i], ""))
}

/// Everything there is to wear, on all of them, whatever they do.
pub fn worn(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let cat = |pen: &Pen, breed, act: Act, face, shape, wear| {
        let (t, stride) = moment(act);
        cat::paint(pen, &Look { breed, pose: breed.pose(act, t, stride), t, face, spin: 0.0, shadow: 1.0, behind: act == Act::Peek, shape, mop: 0.0, wear, keep: false })
    };
    // Three of them at once, so that three pictures show the first nine.
    let set = |k: usize| (0..3).fold(BARE, |mut o: Outfit, s| {
        o.wear(s, Some(s * 3 + (k + s) % 3));
        o
    });
    png(&format!("{dir}/worn-things.png"), 1350, 780, 1.0, Some(0xe9e9e9), |pen| {
        for i in 0..27 {
            let (col, row) = ((i % 9) as f32, i / 9);
            pen.at(150.0 * col + 70.0, 260.0 * row as f32 + 235.0, 1.9, |pen| cat(pen, some([1, 0, 5][row]), Act::Sit, [1.0, 0.0, -0.8][row], 2.0, BARE.only(Some(i % 9))));
        }
    })?;
    // So near that every stitch can be seen.
    png(&format!("{dir}/worn-close.png"), 1800, 1500, 1.0, Some(0xe9e9e9), |pen| {
        for i in 0..9 {
            let (col, row) = ((i % 5) as f32, (i / 5) as f32);
            pen.at(355.0 * col + 160.0, 740.0 * row + 650.0, 5.2, |pen| cat(pen, some([1, 5, 1, 0, 5, 1, 0, 1, 5][i]), Act::Sit, [1.0, 0.0][i % 2], 2.0, BARE.only(Some(i))));
        }
    })?;
    // Those that came later for each place, from three sides.
    for place in 0..3 {
        let all: Vec<usize> = crate::dress::of(place).skip(3).collect();
        png(&format!("{dir}/worn-more-{place}.png"), 1800, all.len().div_ceil(5) as u32 * 420, 1.0, Some(0xe9e9e9), |pen| {
            for (n, i) in all.iter().enumerate() {
                let (col, row) = ((n % 5) as f32, (n / 5) as f32);
                pen.at(360.0 * col + 105.0, 420.0 * row + 385.0, 3.0, |pen| cat(pen, some([1, 0, 5][n % 3]), Act::Sit, 0.0, 2.0, BARE.only(Some(*i))));
                pen.at(360.0 * col + 270.0, 420.0 * row + 200.0, 1.45, |pen| cat(pen, some([5, 1, 3][n % 3]), Act::Walk, 1.0, 2.0, BARE.only(Some(*i))));
                pen.at(360.0 * col + 270.0, 420.0 * row + 385.0, 1.45, |pen| cat(pen, some([8, 9, 1][n % 3]), Act::Sit, -1.0, 2.0, BARE.only(Some(*i))));
            }
        })?;
    }
    for k in 0..3 {
        let (w, h) = (130.0, 140.0);
        png(&format!("{dir}/worn-acts-{k}.png"), 1430, Act::ALL.len().div_ceil(11) as u32 * 140, 1.0, Some(0xe9e9e9), |pen| {
            for (i, act) in Act::ALL.iter().enumerate() {
                pen.at(w * ((i % 11) as f32 + 0.5), h * ((i / 11) as f32 + 0.88), 1.0, |pen| cat(pen, some([1, 8, 10][k]), *act, 1.0, 2.0, set(k)));
            }
        })?;
        png(&format!("{dir}/worn-breeds-{k}.png"), 1450, 1080, 1.0, Some(0xe9e9e9), |pen| {
            for i in 0..80 {
                let (col, row) = (i % 10, i / 10);
                let act = if row < 4 { Act::Stand } else { Act::Sit };
                pen.at(145.0 * (col as f32 + 0.45), 135.0 * (row as f32 + 0.88), 1.0, |pen| cat(pen, &BREEDS[(i / 5) % BREEDS.len()].coats[0], act, 1.0, (i % 5) as f32, set(k)));
            }
        })?;
    }
    // As small as on the bar, and what the colours do.
    png(&format!("{dir}/worn-small.png"), 1200, 300, 1.0, Some(0x20242c), |pen| {
        for i in 0..45 {
            let (col, row) = ((i % 15) as f32, (i / 15) as f32);
            let mut o = set(i % 3);
            (0..9).for_each(|t| o.paint(t, crate::dress::DYES[(i / 3 + t) % 9].0));
            pen.at(80.0 * col + 38.0, 98.0 * row + 88.0, 0.5 + 0.17 * row, |pen| cat(pen, some(i % 12), [Act::Sit, Act::Walk, Act::Loaf, Act::Sleep][i / 3 % 4], 1.0, 2.0, o));
        }
    })
}

/// Every figure one can choose, doing this and that.
pub fn figures(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let acts = [Act::Stand, Act::Walk, Act::Run, Act::Sit, Act::Loaf, Act::Sleep, Act::Side, Act::Belly, Act::Eat, Act::Stretch, Act::Groom, Act::Arch, Act::Dangle, Act::Jump, Act::Sphinx, Act::Meerkat];
    let (w, h) = (170.0, 165.0);
    for (name, who, young, wear) in [("orange", (0, 1), 0.0, BARE), ("munchkin", (4, 0), 0.0, BARE), ("maine", (6, 0), 0.0, BARE), ("rabbit", (16, 0), 0.0, BARE), ("kitten", (0, 2), 1.0, BARE), ("worn", (0, 0), 0.0, {
        let mut o = BARE;
        [0, 4, 7].iter().for_each(|i| o.wear(crate::dress::slot(*i), Some(*i)));
        o
    })] {
        png(&format!("{dir}/figures-{name}.png"), (w * acts.len() as f32) as u32, (h * 8.0) as u32, 1.0, Some(0xe9e9e9), |pen| {
            for (row, f) in crate::figure::Figure::ALL.into_iter().enumerate() {
                for (col, act) in acts.into_iter().enumerate() {
                    let (t, stride) = moment(act);
                    let look = Look { breed: of(who), pose: of(who).pose(act, t, stride).aged(young).built(f), t, face: if col == 3 { 0.0 } else { 1.0 }, spin: 0.0, shadow: 1.0, behind: false, shape: f.fat().unwrap_or(2.0), mop: 0.0, wear, keep: false };
                    pen.at(w * (col as f32 + 0.5), h * (row as f32 + 0.85), 1.05 * tall(young), |pen| cat::paint(pen, &look));
                }
            }
        })?;
    }
    // And your own cat in all of them, to be shown around.
    let who = of(crate::config::Config::load().who());
    let (w, h) = (460.0, 500.0);
    png(&format!("{dir}/figures-yours.png"), (w * 4.0) as u32, (h * 2.0) as u32, 1.0, Some(0xfdf4e3), |pen| {
        for (i, f) in crate::figure::Figure::ALL.into_iter().enumerate() {
            let (x, y) = (w * ((i % 4) as f32 + 0.5), h * (i / 4) as f32);
            let cat = |act: Act, x: f32, y: f32, k: f32| {
                let (t, stride) = moment(act);
                let look = Look { breed: who, pose: who.pose(act, t, stride).built(f), t, face: 1.0, spin: 0.0, shadow: 0.8, behind: false, shape: f.fat().unwrap_or(2.0), mop: 0.0, wear: BARE, keep: false };
                pen.at(x, y, k, |pen| cat::paint(pen, &look));
            };
            pen.text(f.name(true), bx(x - w / 2.0, y + 18.0, w, 44.0), crate::room::FONT, 30.0, 650, Align::Center, ink(0x2b211a));
            cat(Act::Stand, x, y + 330.0, 2.2);
            for (j, act) in [Act::Sit, Act::Run, Act::Loaf].into_iter().enumerate() {
                cat(act, x + (j as f32 - 1.0) * 140.0, y + 470.0, 0.95);
            }
        }
    })
}

/// Every breed from skinny to round, standing, sitting and held, and turning towards you.
pub fn fed(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let cat = |pen: &Pen, breed, act, face, shape, mop| {
        cat::paint(pen, &Look { breed, pose: breed.pose(act, 0.3, 0.1), t: 0.3, face, spin: 0.0, shadow: if act == Act::Dangle { 0.0 } else { 1.0 }, behind: false, shape, mop, wear: BARE, keep: false })
    };
    let (w, h) = (145.0, 135.0);
    for (name, act) in [("stands", Act::Stand), ("sits", Act::Sit), ("held", Act::Dangle), ("lies", Act::Loaf)] {
        for half in 0..2 {
            png(&format!("{dir}/fed-{name}-{half}.png"), (w * 5.0) as u32, (h * 8.0) as u32, 1.0, Some(0xe9e9e9), |pen| {
                for i in 0..40 {
                    let (col, row) = (i % 5, i / 5);
                    pen.at(w * (col as f32 + 0.45), h * (row as f32 + 0.88), 1.0, |pen| cat(pen, &BREEDS[row + half * 8].coats[0], act, 1.0, col as f32, 0.0));
                }
            })?;
        }
    }
    let acts = [Act::Stand, Act::Sit, Act::Eat, Act::Drink, Act::Walk, Act::Run, Act::Side, Act::Belly, Act::Sleep, Act::Dream, Act::Upside, Act::Wash];
    png(&format!("{dir}/fed-round.png"), (w * 6.0) as u32, (h * 6.0) as u32, 1.0, Some(0xe9e9e9), |pen| {
        for (i, act) in acts.iter().cycle().take(36).enumerate() {
            let shape = [4.0, 3.0, 0.0][i / 12];
            pen.at(w * ((i % 6) as f32 + 0.45), h * ((i / 6) as f32 + 0.88), 1.0, |pen| cat(pen, some(1), *act, 1.0, shape, 0.0));
        }
    })?;
    png(&format!("{dir}/fed-faces.png"), (w * 6.0) as u32, (h * 5.0) as u32, 1.0, Some(0xe9e9e9), |pen| {
        for i in 0..30 {
            let (col, row) = (i % 6, i / 6);
            let (face, shape, mop) = ([1.0, 0.6, 0.3, 0.0, -0.3, -1.0][col], [2.0, 4.0, 2.0, 2.0, 2.0][row], if row == 3 { 1.0 } else { 0.0 });
            pen.at(w * (col as f32 + 0.5), h * (row as f32 + 0.88), 1.0, |pen| cat(pen, some([1, 1, 5, 1, 7][row]), if row == 4 { Act::Plead } else { Act::Sit }, face, shape, mop));
        }
    })
}

/// Every breed in all its coats: a row for each, from the `first` on.
pub fn breeds(path: &str, act: Act, first: usize) -> Result<()> {
    let some = &BREEDS[first..BREEDS.len().min(first + 4)];
    let (w, h) = (8.0 * 130.0, some.len() as f32 * 150.0);
    png(path, (w * 1.4) as u32, (h * 1.4) as u32, 1.4, Some(0xe9e9e9), |pen| {
        for (row, b) in some.iter().enumerate() {
            for (i, c) in b.coats.iter().enumerate() {
                let (x, y) = (i as f32 * 130.0 + 65.0, row as f32 * 150.0 + 118.0);
                pen.at(x, y, 1.0, |pen| cat::paint(pen, &Look { breed: c, pose: c.pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false }));
                pen.text(c.vi, bx(x - 65.0, y + 6.0, 130.0, 16.0), "Segoe UI", 10.0, 400, Align::Center, ink(0x444444));
            }
            pen.text(b.vi, bx(8.0, row as f32 * 150.0 + 2.0, 200.0, 16.0), "Segoe UI", 11.0, 700, Align::Left, ink(0x222222));
        }
    })
}

/// An opening with a round top: `r` wide and high, its lower corners rounded by `q`.
fn arch(r: Box2, q: f32) -> Vec<(f32, f32)> {
    let (half, mid) = (r.w / 2.0, r.x + r.w / 2.0);
    let turn = |x: f32, y: f32, r: f32, from: f32| (0..=24).map(move |i| (from + i as f32 / 24.0 * std::f32::consts::FRAC_PI_2).sin_cos()).map(move |(s, c)| (x + c * r, y + s * r));
    let quarter = std::f32::consts::FRAC_PI_2;
    turn(mid, r.y + half, half, -2.0 * quarter)
        .chain(turn(mid, r.y + half, half, -quarter))
        .chain(turn(r.right() - q, r.bottom() - q, q, 0.0))
        .chain(turn(r.x + q, r.bottom() - q, q, quarter))
        .collect()
}

/// A catio, on a field of 64 by 64: a wooden frame with a round top, the garden behind it, and the black cat looking out over its sill. `n` is how many dots wide it will be: what would only be a smudge is left out.
fn catio(pen: &Pen, n: u32) {
    let (fine, tiny) = (n >= 48, n <= 32);
    let rim = if tiny { 5.0 } else { 5.5 };
    let sill = 50.0;
    let outer = bx(4.0, 1.5, 56.0, 58.0);
    let hole = bx(outer.x + rim, outer.y + rim, outer.w - 2.0 * rim, sill - outer.y - rim + 2.0);
    pen.fill(&arch(outer, 6.0), ink(if tiny { 0xeba035 } else { 0xd98a2b }));
    if fine {
        // The light comes from above.
        pen.fill(&arch(bx(outer.x + 0.9, outer.y + 0.9, outer.w - 1.8, outer.h - 1.8), 5.4), ink(0xf0ac45));
        pen.fill(&arch(bx(hole.x - 0.9, hole.y - 0.9, hole.w + 1.8, hole.h), 1.0), ink(0xb86f1e));
    }
    pen.fill(&arch(hole, 1.0), ink(0xcdeee6));
    pen.within(bx(hole.x, 30.0, hole.w, sill - 28.0), |pen| {
        for (x, y, r, c) in [(12.0, 42.0, 7.5, 0x8fcf9b), (52.0, 41.0, 8.0, 0x8fcf9b), (14.5, 49.0, 8.5, 0x55ab72), (50.0, 49.0, 9.0, 0x55ab72)] {
            // What sticks out at the sides is under the frame.
            pen.within(bx(hole.x, 0.0, hole.w, 64.0), |pen| pen.oval(x, y, r, r, ink(c)));
        }
    });
    if fine {
        // The wires that keep it in.
        let (mid, half) = (hole.x + hole.w / 2.0, hole.w / 2.0);
        for x in [-14.7f32, 0.0, 14.7] {
            let top = hole.y + half - (half * half - x * x).sqrt();
            pen.line(&[(mid + x, top), (mid + x, sill)], 0.9, ink(0xffffff).a(0.75));
        }
        pen.line(&[(hole.x, 29.0), (hole.right(), 29.0)], 0.9, ink(0xffffff).a(0.75));
    }
    // The sill sticks out on both sides.
    let plank = bx(1.0, sill, 62.0, 12.5);
    pen.round_box(plank, 4.0, ink(if fine { 0xb86f1e } else { 0xd98a2b }));
    pen.round_box(bx(plank.x, plank.y, plank.w, if fine { 10.5 } else { 11.0 }), 4.0, ink(0xf6bb58));
    let p = pose(Act::Peek, 0.0, 0.0);
    let k = if tiny { 1.08 } else { 1.0 };
    pen.at(32.0, sill + 1.5, k, |pen| cat::paint(pen, &Look { breed: some(0), pose: p, t: 0.0, face: 1.0, spin: 0.0, shadow: 0.0, behind: true, shape: 2.0, mop: 0.0, wear: BARE, keep: false }));
    if tiny {
        // Its thin golden rings would drown in the fur.
        for x in [22.6, 43.4] {
            pen.oval(x, 39.5, 4.6, 4.9, ink(0xffc93a));
            if n >= 24 {
                pen.oval(x + (32.0 - x) * 0.05, 39.5, 2.2, 2.7, ink(0x14120f));
            }
        }
    }
}

/// The icon, as a file with pictures of several sizes.
pub fn icon(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let mut pictures = vec![];
    for n in sizes {
        let file = format!("{dir}/icon-{n}.png");
        png(&file, n, n, n as f32 / 64.0, None, |pen| catio(pen, n))?;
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
    std::fs::write(format!("{dir}/catio.ico"), out).map_err(|_| Error::empty())
}

/// One cat turning round, and what it looks like at the size it has on the taskbar.
fn turning(path: &str, breed: usize) -> Result<()> {
    png(path, 1100, 260, 1.0, Some(0xe9e9e9), |pen| {
        let at = |x: f32, y: f32, k: f32, act: Act, face: f32, spin: f32| {
            pen.at(x, y, k, |pen| cat::paint(pen, &Look { breed: some(breed), pose: some(breed).pose(act, 0.3, 0.1), t: 0.3, face, spin, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false }))
        };
        for i in 0..8 {
            at(75.0 + i as f32 * 135.0, 150.0, 1.25, Act::Stand, 1.0, i as f32 * std::f32::consts::TAU / 8.0);
        }
        for (i, act) in [Act::Stand, Act::Walk, Act::Run, Act::Sit, Act::Loaf, Act::Sleep, Act::Jump, Act::Cheer].into_iter().enumerate() {
            at(75.0 + i as f32 * 135.0, 235.0, 0.5, act, if i % 2 == 0 { 1.0 } else { -1.0 }, 0.0);
        }
    })
}

/// The room, as the program carries it with it: into `res/room`. Only `fine` is good enough for that. `only`: what the names have to begin with.
pub fn rooms(dir: &str, fine: bool, only: &[&str]) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let wanted = |name: &str| only.is_empty() || only.iter().any(|o| name.starts_with(o));
    let save = |name: &str, (w, h, dots): Picture| png(&format!("{dir}/{name}.png"), w as u32, h as u32, 1.0, None, |pen| pen.dots(0, 0, w, h, &dots));
    let looks = if fine { 3 } else { 1 };
    // Side by side, by day above and by night below.
    let table = |all: Vec<Vec<Picture>>| {
        let (w, h) = (all[0][0].0, all[0][0].1);
        let cells = all.iter().map(|row| row.len()).max().unwrap_or(0);
        let at = |y: usize, x: usize| ((x * w) as f32, (y * h) as f32);
        let every: Vec<_> = all.into_iter().enumerate().flat_map(|(y, row)| row.into_iter().enumerate().map(move |(x, p)| (at(y, x), p)).collect::<Vec<_>>()).collect();
        diorama::sheet((w * cells) as f32, (h * 2) as f32, 1.0, every.into_iter())
    };
    let times = [false, true];
    if wanted("shell") {
        let one = |night| {
            let Layers { plain, dyed } = Diorama::room(night, decor::FINE, looks);
            vec![plain, dyed]
        };
        save("shell", table(times.map(one).to_vec()))?;
    }
    for night in times {
        let name = if night { "night" } else { "day" };
        if wanted("loose") {
            save(&format!("loose-{name}"), Diorama::loose(night, props::FINE, looks))?;
            save(&format!("shades-{name}"), Diorama::shades(night, 1.0, looks.min(2)))?;
        }
    }
    for s in Slot::ROOM.into_iter().filter(|s| !matches!(s, Slot::Wall | Slot::Floor)) {
        for (i, open) in (0..s.styles().len()).flat_map(|i| [(i, false), (i, true)]).filter(|o| !o.1 || s == Slot::Closet) {
            let name = decor::file(s, i, open);
            if wanted(&name) {
                let one = |night| {
                    let (Layers { plain, dyed }, shade) = Diorama::thing(s, i, open, night, decor::FINE, looks);
                    vec![plain, dyed, shade]
                };
                save(&name, table(times.map(one).to_vec()))?;
            }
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
                cat::paint(pen, &Look { breed: some(b), pose: some(b).pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false })
            });
        }
    })
}

/// How it grows up: every other month of it side by side, as large as it is, and what a kitten does.
pub fn young(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let fed = |pen: &Pen, x: f32, y: f32, k: f32, breed, act: Act, months: f64, wear: Outfit, shape: f32| {
        let (y0, face) = (youth(months), 1.0);
        let look = Look { breed, pose: breed.pose(act, 0.6, 0.1).aged(y0), t: 0.6, face, spin: 0.0, shadow: 1.0, behind: act == Act::Peek, shape, mop: 0.0, wear, keep: false };
        pen.at(x, y, k * tall(y0), |pen| cat::paint(pen, &look));
    };
    let cat = |pen: &Pen, x: f32, y: f32, k: f32, breed, act: Act, months: f64, wear: Outfit| fed(pen, x, y, k, breed, act, months, wear, 2.0);
    // From skin and bones to round.
    png(&format!("{dir}/young-fed.png"), 1500, 900, 1.0, Some(0x93c2b4), |pen| {
        for (row, act) in [Act::Stand, Act::Sit, Act::Loaf, Act::Belly].into_iter().enumerate() {
            for i in 0..5 {
                fed(pen, 150.0 + i as f32 * 290.0, 205.0 + row as f32 * 220.0, 2.6, of(find("moggy", "orange")), act, 1.0, BARE, i as f32);
            }
        }
    })?;
    png(&format!("{dir}/growing.png"), 1500, 900, 1.0, Some(0x93c2b4), |pen| {
        for (row, b) in [("moggy", "orange"), ("persian", ""), ("sphynx", ""), ("munchkin", "")].into_iter().enumerate() {
            for (i, m) in [1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 12.0].into_iter().enumerate() {
                let act = [Act::Sit, Act::Stand][row % 2];
                cat(pen, 100.0 + i as f32 * 185.0, 205.0 + row as f32 * 220.0, 1.7, of(find(b.0, b.1)), act, m, BARE);
            }
        }
    })?;
    png(&format!("{dir}/young-near.png"), 1500, 640, 1.0, Some(0x93c2b4), |pen| {
        for (i, (b, act)) in [(("moggy", "orange"), Act::Sit), (("moggy", "black"), Act::Stand), (("siamese", ""), Act::Sit), (("fold", ""), Act::Loaf), (("mainecoon", ""), Act::Sit), (("moggy", "tabby"), Act::Belly), (("curl", ""), Act::Walk), (("moggy", "calico"), Act::Side), (("moggy", "tuxedo"), Act::Eat), (("bengal", ""), Act::Upside)].into_iter().enumerate() {
            cat(pen, 150.0 + (i % 5) as f32 * 290.0, 290.0 + (i / 5) as f32 * 310.0, 5.0, of(find(b.0, b.1)), act, 1.0, BARE);
        }
    })?;
    for (n, acts) in Act::ALL.chunks(40).enumerate() {
        png(&format!("{dir}/young-{n}.png"), 1500, 900, 1.0, Some(0x93c2b4), |pen| {
            for (i, act) in acts.iter().enumerate() {
                let (x, y) = (95.0 + (i % 8) as f32 * 187.0, 150.0 + (i / 8) as f32 * 178.0);
                cat(pen, x, y, 2.0, of(find("moggy", "tabby")), *act, 1.0, BARE);
                pen.text(&format!("{act:?}"), bx(x - 60.0, y + 3.0, 120.0, 18.0), "Segoe UI", 12.0, 400, Align::Center, ink(0x203030));
            }
        })?;
    }
    png(&format!("{dir}/young-worn.png"), 1500, 1250, 1.0, Some(0x93c2b4), |pen| {
        for i in 0..crate::dress::MANY {
            let mut wear = BARE;
            wear.wear(crate::dress::slot(i), Some(i));
            cat(pen, 80.0 + (i % 9) as f32 * 165.0, 160.0 + (i / 9) as f32 * 178.0, 2.0, of(find("moggy", "white")), Act::Sit, 1.0, wear);
        }
    })
}

/// All around it, and close to its face.
fn model(path: &str, first: usize) -> Result<()> {
    png(path, 1500, 1080, 1.0, Some(0x93c2b4), |pen| {
        for (row, b) in (first..BREEDS.len().min(first + 3)).enumerate() {
            let base = 345.0 + row as f32 * 360.0;
            let cat = |x: f32, y: f32, k: f32, act: Act, spin: f32| {
                pen.at(x, y, k, |pen| cat::paint(pen, &Look { breed: of((b, 0)), pose: of((b, 0)).pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false }));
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
        let h = Habits { s: 1.2, home_right: false, hunts: false, kind: 0, guests: false, hides: true };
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
                let look = Look { breed: of((3, 0)), pose: c.picture(), t: c.clock, face: c.face, spin: 0.0, shadow: c.shadow(&w, &h), behind: c.behind(), shape: 2.0, mop: 0.0, wear: BARE, keep: false };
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
                pen.at(40.0 + i as f32 * 80.0, y, k, |pen| {
                    cat::paint(pen, &Look { breed: some(b), pose: some(b).pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, shape: 2.0, mop: 0.0, wear: BARE, keep: false })
                });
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
