//! Pictures of the cats in a file: to look at while drawing them, and for the README.
use crate::breed::BREEDS;
use crate::cat::{self, Look};
use crate::diorama::Diorama;
use crate::pen::{bx, ink, Align, Pen, Studio};
use crate::pose::{pose, Act};
use crate::toys::{self, Play, Toy};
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
fn moment(a: Act) -> (f32, f32) {
    match a {
        Act::Yawn => (1.1, 0.0),
        Act::Blink | Act::Stretch | Act::Flop => (1.2, 0.0),
        Act::Sneeze => (0.95, 0.0),
        Act::Startle => (0.2, 0.0),
        Act::Pounce => (0.8, 0.0),
        Act::Swipe => (0.08, 0.0),
        Act::Five | Act::Shy => (1.0, 0.0),
        Act::Run | Act::Hop => (0.2, 0.2),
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
                let l = Look { breed: &BREEDS[breed], pose: pose(*act, t, stride), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: *act == Act::Peek, keep: false };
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
                pen.at(x, y, 1.0, |pen| cat::paint(pen, &Look { breed: &BREEDS[breed], pose: pose(*act, t, t), t, face: 1.0, spin: 0.0, shadow: 1.0, behind: *act == Act::Peek, keep: false }));
            }
            pen.text(&format!("{act:?}"), bx(4.0, i as f32 * 130.0 + 2.0, 120.0, 16.0), "Segoe UI", 10.0, 600, Align::Center, ink(0x555555));
        }
    })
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
                    cat::paint(pen, &Look { breed: &BREEDS[breed], pose: pose(g.act(), 1.0, at), t: at, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false })
                });
            }
            pen.text(&format!("{g:?}"), bx(4.0, i as f32 * 160.0 + 4.0, 80.0, 16.0), "Segoe UI", 11.0, 600, Align::Center, ink(0x555555));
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
                cat::paint(pen, &Look { breed: &BREEDS[1], pose: pose(act, 0.5, 0.0), t: 0.5, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false })
            });
        }
    })
}

/// All breeds, sitting or standing.
pub fn breeds(path: &str, act: Act) -> Result<()> {
    let (w, h) = (6.0 * 130.0, 2.0 * 140.0);
    png(path, (w * 1.6) as u32, (h * 1.6) as u32, 1.6, Some(0xe9e9e9), |pen| {
        for (i, b) in BREEDS.iter().enumerate() {
            let (x, y) = ((i % 6) as f32 * 130.0 + 65.0, (i / 6) as f32 * 140.0 + 114.0);
            pen.at(x, y, 1.0, |pen| cat::paint(pen, &Look { breed: b, pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false }));
            pen.text(b.en, bx(x - 65.0, y + 6.0, 130.0, 16.0), "Segoe UI", 10.0, 400, Align::Center, ink(0x444444));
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
            pen.at(32.0, 54.5, 0.96, |pen| cat::paint(pen, &Look { breed: &BREEDS[0], pose: p, t: 0.0, face: 1.0, spin: 0.0, shadow: 0.0, behind: true, keep: false }));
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
            pen.at(x, y, k, |pen| cat::paint(pen, &Look { breed: &BREEDS[breed], pose: pose(act, 0.3, 0.1), t: 0.3, face, spin, shadow: 1.0, behind: false, keep: false }))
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
    let (scale, looks) = if fine { (2.0, 3) } else { (1.25, 1) };
    for (name, night) in [("day", false), ("night", true)].into_iter().filter(|n| only.is_none_or(|o| o == n.0)) {
        let (w, h, dots) = Diorama::new(night).picture(scale, looks);
        png(&format!("{dir}/room-{name}.png"), w as u32, h as u32, 1.0, None, |pen| pen.dots(0, 0, w, h, &dots))?;
    }
    Ok(())
}

/// The toys, and a cat as close as it gets.
fn close(path: &str) -> Result<()> {
    png(path, 1200, 560, 1.0, Some(0x93c2b4), |pen| {
        for (i, toy) in Toy::ALL.into_iter().enumerate() {
            pen.at(90.0 + i as f32 * 130.0, 70.0, 2.2, |pen| toys::paint(pen, toy, &Play { t: 0.4, roll: 0.0, face: 1.0, shadow: 1.0 }));
        }
        for (i, (b, act)) in [(0, Act::Sit), (1, Act::Wave), (3, Act::Stand), (8, Act::Sit), (10, Act::Flat)].into_iter().enumerate() {
            pen.at(130.0 + i as f32 * 235.0, 520.0, 3.0, |pen| {
                cat::paint(pen, &Look { breed: &BREEDS[b], pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false })
            });
        }
    })
}

/// All around it, and close to its face.
fn model(path: &str, breeds: [usize; 3]) -> Result<()> {
    png(path, 1500, 1080, 1.0, Some(0x93c2b4), |pen| {
        for (row, b) in breeds.into_iter().enumerate() {
            let base = 345.0 + row as f32 * 360.0;
            let cat = |x: f32, y: f32, k: f32, act: Act, spin: f32| {
                pen.at(x, y, k, |pen| cat::paint(pen, &Look { breed: &BREEDS[b], pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin, shadow: 1.0, behind: false, keep: false }));
            };
            for (i, (act, spin)) in [(Act::Stand, 0.0), (Act::Stand, 0.95), (Act::Stand, -0.56), (Act::Stand, -2.3), (Act::Sit, 0.0), (Act::Sit, -1.0)].into_iter().enumerate() {
                cat(100.0 + (i % 3) as f32 * 195.0, base - 185.0 + (i / 3) as f32 * 175.0, 1.7, act, spin);
            }
            cat(800.0, base - 5.0, 3.7, Act::Sit, 0.0);
            cat(1190.0, base - 5.0, 3.7, Act::Stand, 0.0);
        }
    })
}

/// The cat as it is on the bar, and below it as it is in the room: the same one, whatever its size.
fn sizes(path: &str) -> Result<()> {
    png(path, 640, 170, 1.0, Some(0x93c2b4), |pen| {
        for (i, (b, act)) in [(0, Act::Sit), (0, Act::Walk), (1, Act::Sit), (3, Act::Stand), (5, Act::Wave), (8, Act::Sit), (10, Act::Stand), (7, Act::Loaf)].into_iter().enumerate() {
            for (y, k) in [(62.0, 0.5), (155.0, 0.75)] {
                pen.at(40.0 + i as f32 * 80.0, y, k, |pen| {
                    cat::paint(pen, &Look { breed: &BREEDS[b], pose: pose(act, 0.3, 0.1), t: 0.3, face: 1.0, spin: 0.0, shadow: 1.0, behind: false, keep: false })
                });
            }
        }
    })
}

pub fn all(dir: &str) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    sizes(&format!("{dir}/sizes.png"))?;
    crate::room::Room::draw(dir)?;
    close(&format!("{dir}/close.png"))?;
    for (i, b) in [[0, 1, 2], [3, 4, 5], [6, 7, 8], [9, 10, 11]].into_iter().enumerate() {
        model(&format!("{dir}/model-{i}.png"), b)?;
    }
    poses(&format!("{dir}/poses.png"), 0)?;
    poses(&format!("{dir}/poses-orange.png"), 1)?;
    gaits(&format!("{dir}/gaits.png"), 1)?;
    guests(&format!("{dir}/guests.png"))?;
    props(&format!("{dir}/props.png"), 1.0)?;
    breeds(&format!("{dir}/breeds.png"), Act::Stand)?;
    for i in 0..Act::ALL.len().div_ceil(12) {
        film(&format!("{dir}/film-{i}.png"), 1, i * 12)?;
    }
    turning(&format!("{dir}/turning.png"), 0)?;
    icon(dir)
}
