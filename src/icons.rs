//! Where the pictures of the apps are on the bar of Smooth or the taskbar of Windows, and what shape each of them has: the cat hides behind them.
//! The bar describes itself the way it does for screen readers. The shapes are read off the screen.
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;

/// How much of each dot of a button is painted, from 0 to 255.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub w: usize,
    pub h: usize,
    pub dots: Vec<u8>,
}
impl Shape {
    /// A plain tile in the middle, as long as nobody has looked closely.
    fn tile(w: usize, h: usize) -> Shape {
        // The buttons of Windows are taller than wide, with much room around a smaller picture. Those of Smooth hold a mark below it.
        let (part, down) = if h > w { (0.27, 0.5) } else { (0.37, 0.46) };
        let half = w.min(h) as f32 * part;
        let soft = half * 0.4;
        let (cx, cy) = (w as f32 / 2.0, h as f32 * down);
        let dot = |i: usize| {
            let (x, y) = (((i % w) as f32 + 0.5 - cx).abs() - half + soft, ((i / w) as f32 + 0.5 - cy).abs() - half + soft);
            ((soft + 0.5 - x.max(0.0).hypot(y.max(0.0))).clamp(0.0, 1.0) * 255.0) as u8
        };
        Shape { w, h, dots: (0..w * h).map(dot).collect() }
    }
    /// Everything that is not the plain ground which comes in from the sides. `None` if that makes no sense.
    fn trace(seen: &[[u8; 3]], w: usize, h: usize) -> Option<Shape> {
        if w < 8 || h < 8 || seen.len() != w * h {
            return None;
        }
        // The ground may get darker from top to bottom, so every row has its own.
        let far = |x: usize, y: usize| {
            let part = |c: usize| {
                let at = |x: usize| seen[y * w + x][c] as f32;
                let ground = at(0) + (at(w - 1) - at(0)) * x as f32 / (w - 1) as f32;
                (at(x) - ground).abs()
            };
            part(0).max(part(1)).max(part(2))
        };
        let much: Vec<f32> = (0..w * h).map(|i| ((far(i % w, i / w) - 12.0) / 28.0).clamp(0.0, 1.0)).collect();
        // From the rim inwards. What it does not reach is inside a picture, whatever colour it has.
        let mut open = vec![false; w * h];
        let mut todo: Vec<usize> = (0..w * h).filter(|i| i % w == 0 || i % w == w - 1 || i / w == 0 || i / w == h - 1).collect();
        while let Some(i) = todo.pop() {
            if open[i] || much[i] > 0.5 {
                continue;
            }
            open[i] = true;
            let (x, y) = (i % w, i / w);
            todo.extend([(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)].into_iter().flatten().filter(|j| !open[*j]));
        }
        let dots: Vec<u8> = (0..w * h).map(|i| if open[i] { (much[i] * 255.0) as u8 } else { 255 }).collect();
        let full = dots.iter().filter(|d| **d > 127).count() as f32 / (w * h) as f32;
        (0.1..0.85).contains(&full).then_some(Shape { w, h, dots })
    }
    /// The first and last column and row of the picture itself. The mark of a running app below it does not count.
    fn bounds(&self) -> (usize, usize, usize, usize) {
        let row = |y: usize| self.dots[y * self.w..(y + 1) * self.w].iter().filter(|d| **d > 127).count();
        // The tallest stretch of rows that hold something.
        let (mut best, mut from) = ((0, 0), None);
        for y in 0..=self.h {
            if y < self.h && row(y) > 0 {
                from.get_or_insert(y);
            } else if let Some(f) = from.take().filter(|f| y - f > best.1 - best.0) {
                best = (f, y);
            }
        }
        let held = |x: &usize| (best.0..best.1).any(|y| self.dots[y * self.w + x] > 127);
        ((0..self.w).find(held).unwrap_or(0), best.0, (0..self.w).rev().find(held).map_or(self.w, |x| x + 1), best.1)
    }
}

/// The button of an app, in pixels of the desktop.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    pub x: i32,
    pub y: i32,
    pub shape: Arc<Shape>,
    /// The picture in it.
    pub x0: f32,
    pub x1: f32,
    pub top: f32,
    pub bottom: f32,
}
impl Icon {
    pub fn new(x: i32, y: i32, shape: Arc<Shape>) -> Icon {
        let (a, b, c, d) = shape.bounds();
        Icon { x, y, x0: (x + a as i32) as f32, x1: (x + c as i32) as f32, top: (y + b as i32) as f32, bottom: (y + d as i32) as f32, shape }
    }
    /// One that nobody has looked at.
    pub fn plain(x: i32, y: i32, w: usize, h: usize) -> Icon {
        Icon::new(x, y, Arc::new(Shape::tile(w, h)))
    }
    pub fn mid(&self) -> f32 {
        (self.x0 + self.x1) / 2.0
    }
    /// Is the pointer on this button?
    pub fn under(&self, p: (f32, f32)) -> bool {
        let (x, y) = (p.0 - self.x as f32, p.1 - self.y as f32);
        (0.0..self.shape.w as f32).contains(&x) && (-2.0..self.shape.h as f32 + 2.0).contains(&y)
    }
    fn rect(&self) -> RECT {
        RECT { left: self.x, top: self.y, right: self.x + self.shape.w as i32, bottom: self.y + self.shape.h as i32 }
    }
}

/// What hides the cat right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Veil {
    /// It is behind an icon with its upper side about here. Nothing shows below this.
    pub line: Option<f32>,
    /// But for the paws that hold on to it.
    pub paws: bool,
    /// Where it has to get through.
    pub neck: Option<Neck>,
}
/// The way in behind an icon. A cat is wider than that, but cats are liquid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neck {
    pub line: f32,
    pub mid: f32,
    /// Half as wide as the icon.
    pub half: f32,
    /// How much of it is felt already: 0 to 1.
    pub pull: f32,
}
impl Neck {
    /// Draw the picture together towards the line, so that all of it fits behind the icon.
    fn squeeze(&self, x: i32, y: i32, w: usize, h: usize, dots: &mut [u8]) {
        let (mid, end) = (self.mid - x as f32, self.line - y as f32);
        let reach = self.half * 1.7;
        let rows = (end - reach).max(0.0) as usize..(end.ceil().max(0.0) as usize).min(h);
        let wide = |r: usize| {
            let held = |c: &usize| dots[(r * w + c) * 4 + 3] > 40;
            let side = |c: Option<usize>| c.map_or(0.0, |c| (c as f32 + 0.5 - mid).abs());
            side((0..w).find(held)).max(side((0..w).rev().find(held)))
        };
        let most = rows.clone().map(wide).fold(1.0, f32::max);
        let tight = 1.0 - (1.0 - (self.half * 0.88 / most).min(1.0)) * self.pull;
        if tight > 0.995 {
            return;
        }
        for r in rows {
            let far = ((end - r as f32 - 0.5) / reach).clamp(0.0, 1.0);
            let part = tight + (1.0 - tight) * far * far * (3.0 - 2.0 * far);
            let row = dots[r * w * 4..(r + 1) * w * 4].to_vec();
            let at = |c: i32, k: usize| if (0..w as i32).contains(&c) { row[c as usize * 4 + k] as f32 } else { 0.0 };
            for c in 0..w {
                for k in 0..4 {
                    // Four looks at what comes together in this dot.
                    let sum: f32 = (0..4)
                        .map(|i| {
                            let from = mid + (c as f32 + (i as f32 + 0.5) / 4.0 - mid) / part - 0.5;
                            let f = from - from.floor();
                            at(from.floor() as i32, k) * (1.0 - f) + at(from.floor() as i32 + 1, k) * f
                        })
                        .sum();
                    dots[(r * w + c) * 4 + k] = (sum / 4.0).round() as u8;
                }
            }
        }
    }
}
impl Veil {
    /// Take away what is hidden from a picture whose first dot is at `x`, `y` of the desktop.
    pub fn cut(&self, icons: &[Icon], x: i32, y: i32, w: usize, h: usize, dots: &mut [u8]) {
        let fade = |d: &mut [u8], keep: u32| d.iter_mut().for_each(|c| *c = ((*c as u32 * keep + 127) / 255) as u8);
        let end = self.line.map_or(i32::MAX, |l| l.round() as i32);
        if let Some(n) = self.neck.filter(|n| n.pull > 0.0) {
            n.squeeze(x, y, w, h, dots);
        }
        for i in icons {
            let r = i.rect();
            for py in r.top.max(y)..r.bottom.min(y + h as i32).min(end) {
                for px in r.left.max(x)..r.right.min(x + w as i32) {
                    let hides = i.shape.dots[(py - r.top) as usize * i.shape.w + (px - r.left) as usize];
                    if hides > 0 {
                        let at = ((py - y) as usize * w + (px - x) as usize) * 4;
                        fade(&mut dots[at..at + 4], 255 - hides as u32);
                    }
                }
            }
        }
        if !self.paws && end < y + h as i32 {
            let from = (end - y).max(0) as usize * w * 4;
            dots[from..w * h * 4].fill(0);
        }
    }
}

/// How often somebody has to look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Nothing,
    /// The cat may think of it.
    Seldom,
    /// It is there, or on its way.
    Often,
}
struct Desk {
    want: Want,
    /// What is in front of the icons: their shape cannot be read there.
    busy: Vec<RECT>,
    icons: Vec<Icon>,
    /// Where the bar of Windows has buttons of any kind. `None` until somebody has looked.
    taken: Option<Vec<RECT>>,
    ends: bool,
}
/// Asks the bar, on a thread of its own: the answer may take a while.
pub struct Reader(Arc<(Mutex<Desk>, Condvar)>);
impl Reader {
    pub fn new() -> Reader {
        let desk = Arc::new((Mutex::new(Desk { want: Want::Nothing, busy: vec![], icons: vec![], taken: None, ends: false }), Condvar::new()));
        let mine = desk.clone();
        // Without it there are no icons to hide behind. The cat lives on.
        let _ = std::thread::Builder::new().name("icons".into()).spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() {
                let _ = watch(&mine);
                CoUninitialize();
            }
        });
        Reader(desk)
    }
    /// Says what is needed, and what is in the way; tells what is known.
    pub fn ask(&self, want: Want, busy: Vec<RECT>) -> Vec<Icon> {
        let Ok(mut d) = self.0 .0.lock() else { return vec![] };
        d.busy = busy;
        if std::mem::replace(&mut d.want, want) != want {
            self.0 .1.notify_one();
        }
        if want == Want::Nothing {
            vec![]
        } else {
            d.icons.clone()
        }
    }
}
impl Reader {
    /// From where to where the bar of Windows is taken.
    pub fn taken(&self) -> Option<Vec<RECT>> {
        self.0 .0.lock().ok()?.taken.clone()
    }
}
impl Drop for Reader {
    fn drop(&mut self) {
        if let Ok(mut d) = self.0 .0.lock() {
            d.ends = true;
            self.0 .1.notify_one();
        }
    }
}

fn watch(desk: &(Mutex<Desk>, Condvar)) -> Option<()> {
    let asks = Asks::new().ok()?;
    let mut missed = 0;
    let mut last: Option<Instant> = None;
    loop {
        let busy = {
            let mut d = desk.0.lock().ok()?;
            loop {
                if d.ends {
                    return None;
                }
                let every = match d.want {
                    Want::Nothing => None,
                    Want::Seldom => Some(Duration::from_secs(8)),
                    Want::Often => Some(Duration::from_millis(350)),
                };
                let left = every.map(|e| last.map_or(Duration::ZERO, |l| e.saturating_sub(l.elapsed())));
                d = match left {
                    Some(l) if l.is_zero() => break d.busy.clone(),
                    Some(l) => desk.1.wait_timeout(d, l).ok()?.0,
                    None => desk.1.wait(d).ok()?,
                };
            }
        };
        last = Some(Instant::now());
        // While Smooth is there, the taskbar of Windows is not.
        let bars = crate::sys::bars().into_iter().map(|h| (h, false)).chain(crate::sys::button_rows().into_iter().map(|h| (h, true)));
        let (mut found, mut taken) = (vec![], vec![]);
        for (h, windows) in bars {
            if let Ok((apps, all)) = asks.apps(h, windows) {
                found.extend(apps);
                taken.extend(all);
            }
        }
        let found = (!found.is_empty()).then_some(found);
        let old = desk.0.lock().ok()?.icons.clone();
        let new = match found {
            Some(r) => {
                missed = 0;
                shapes(&r, &old, &busy)
            }
            // It may just be busy. Not for long, though.
            None => {
                missed += 1;
                if missed < 4 {
                    old
                } else {
                    vec![]
                }
            }
        };
        let mut d = desk.0.lock().ok()?;
        (d.icons, d.taken) = (new, Some(taken));
    }
}

struct Asks {
    it: IUIAutomation,
    buttons: IUIAutomationCondition,
    /// Everything is fetched at once.
    with: IUIAutomationCacheRequest,
}
impl Asks {
    fn new() -> Result<Asks> {
        unsafe {
            let it: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let buttons = it.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0))?;
            let with = it.CreateCacheRequest()?;
            with.AddProperty(UIA_AutomationIdPropertyId)?;
            with.AddProperty(UIA_ClassNamePropertyId)?;
            with.AddProperty(UIA_BoundingRectanglePropertyId)?;
            Ok(Asks { it, buttons, with })
        }
    }
    /// Where the buttons of the apps are on this bar, and where all buttons of Windows are.
    fn apps(&self, bar: HWND, windows: bool) -> Result<(Vec<RECT>, Vec<RECT>)> {
        unsafe {
            let all = self.it.ElementFromHandle(bar)?.FindAllBuildCache(TreeScope_Descendants, &self.buttons, &self.with)?;
            let (mut out, mut taken) = (vec![], vec![]);
            for i in 0..all.Length()? {
                let e = all.GetElement(i)?;
                let r = e.CachedBoundingRectangle()?;
                if windows && (4..1200).contains(&(r.right - r.left)) {
                    taken.push(r);
                }
                if if windows { task(&e.CachedClassName()?.to_string()) } else { app(&e.CachedAutomationId()?.to_string()) } {
                    if (12..200).contains(&(r.right - r.left)) && (12..200).contains(&(r.bottom - r.top)) {
                        out.push(r);
                    }
                }
            }
            Ok((out, taken))
        }
    }
}
/// Smooth numbers what it shows: first the surface, and the island with the apps is the sixth. The last ones are for a whole group.
fn app(id: &str) -> bool {
    usize::from_str_radix(id, 16).is_ok_and(|n| n >> 20 == 6 && n & 0x7ffff != 0x7ffff)
}

/// Windows has a kind of its own for them; the start button, the search and the clock are others.
fn task(class: &str) -> bool {
    class.ends_with("TaskListButtonAutomationPeer")
}

fn meet(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}
/// The buttons with their shapes: read anew where nothing is in front, or else as they were.
fn shapes(found: &[RECT], old: &[Icon], busy: &[RECT]) -> Vec<Icon> {
    let all = found.iter().skip(1).fold(found[0], |a, b| RECT { left: a.left.min(b.left), top: a.top.min(b.top), right: a.right.max(b.right), bottom: a.bottom.max(b.bottom) });
    let (wide, high) = (all.right - all.left, all.bottom - all.top);
    let seen = if (1..8000).contains(&wide) && (1..400).contains(&high) { photo(&all) } else { None };
    let p = crate::sys::pointer();
    let hand = RECT { left: p.0 - 4, top: p.1 - 4, right: p.0 + 4, bottom: p.1 + 4 };
    let of = |r: &RECT| {
        let (w, h) = ((r.right - r.left) as usize, (r.bottom - r.top) as usize);
        let free = !meet(r, &hand) && !busy.iter().any(|b| meet(r, b));
        let new = seen.as_ref().filter(|_| free).and_then(|s| {
            let dots: Vec<[u8; 3]> = (0..w * h).map(|i| s[(i / w + (r.top - all.top) as usize) * wide as usize + i % w + (r.left - all.left) as usize]).collect();
            Shape::trace(&dots, w, h)
        });
        let shape = match new {
            Some(n) => Arc::new(n),
            None => old.iter().find(|i| i.rect() == *r).map_or_else(|| Arc::new(Shape::tile(w, h)), |i| i.shape.clone()),
        };
        Icon::new(r.left, r.top, shape)
    };
    found.iter().map(of).collect()
}
fn photo(r: &RECT) -> Option<Vec<[u8; 3]>> {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let was = SelectObject(dc, bitmap.into());
        let done = BitBlt(dc, 0, 0, w, h, Some(screen), r.left, r.top, SRCCOPY).is_ok();
        SelectObject(dc, was);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut dots = vec![[0u8; 4]; (w * h) as usize];
        let rows = if done { GetDIBits(dc, bitmap, 0, h as u32, Some(dots.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS) } else { 0 };
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        (rows == h).then(|| dots.iter().map(|d| [d[0], d[1], d[2]]).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A round picture with a hole of the colour of the ground, and a mark below it.
    fn button() -> (Vec<[u8; 3]>, usize, usize) {
        let (w, h) = (46usize, 43usize);
        let dots = (0..w * h).map(|i| {
            let (x, y) = ((i % w) as f32 - 22.5, (i / w) as f32 - 19.0);
            let ground = 20 + (i / w / 8) as u8;
            match x.hypot(y) {
                r if r < 4.0 => [ground; 3],
                r if r < 15.0 => [60, 200, 90],
                _ if x.abs() < 4.0 && (18.0..21.0).contains(&y) => [150; 3],
                _ => [ground; 3],
            }
        });
        (dots.collect(), w, h)
    }
    #[test]
    fn a_picture_is_told_from_its_ground() {
        let (dots, w, h) = button();
        let s = Shape::trace(&dots, w, h).unwrap();
        let at = |x: usize, y: usize| s.dots[y * w + x];
        assert_eq!((at(0, 0), at(22, 5), at(22, 19), at(22, 38)), (0, 255, 255, 255));
        // The mark is not part of the picture.
        let i = Icon::new(400, 1020, Arc::new(s));
        assert_eq!((i.x0, i.x1, i.top, i.bottom), (408.0, 438.0, 1025.0, 1054.0));
        assert!(i.under((410.0, 1040.0)) && !i.under((399.0, 1040.0)) && !i.under((410.0, 1010.0)));
    }
    #[test]
    fn nonsense_is_no_picture() {
        assert_eq!(Shape::trace(&[[9; 3]; 46 * 43], 46, 43), None);
        assert_eq!(Shape::trace(&[[9; 3]; 5], 46, 43), None);
        // Then it is a tile.
        let i = Icon::plain(0, 0, 47, 43);
        assert!((i.x1 - i.x0 - 32.0).abs() < 2.0 && (i.mid() - 23.5).abs() < 1.0, "{i:?}");
        let i = Icon::plain(0, 0, 55, 60);
        assert!((i.x1 - i.x0 - 30.0).abs() < 2.0 && (i.top - 15.0).abs() < 1.5, "{i:?}");
    }
    #[test]
    fn only_apps_count() {
        assert!(app("600000") && app("600008") && !app("67ffff") && !app("f00001") && !app("57ffff") && !app("Start"));
        assert!(task("Taskbar.TaskListButtonAutomationPeer") && !task("ToggleButton") && !task("SystemTray.NormalButton"));
    }
    #[test]
    fn it_is_hidden_behind_the_icon() {
        let i = Icon::plain(100, 1020, 47, 43);
        let (x, y, w, h) = (90, 1000, 80usize, 80usize);
        let of = |v: Veil| {
            let mut d = vec![200u8; w * h * 4];
            v.cut(std::slice::from_ref(&i), x, y, w, h, &mut d);
            move |px: i32, py: i32| d[((py - y) as usize * w + (px - x) as usize) * 4 + 3]
        };
        // Walking by.
        let d = of(Veil { line: None, paws: false, neck: None });
        assert_eq!((d(123, 1040), d(95, 1040), d(123, 1010), d(123, 1070)), (0, 200, 200, 200));
        // Behind it, looking over its edge.
        let line = i.top + 3.0;
        let d = of(Veil { line: Some(line), paws: false, neck: None });
        assert_eq!((d(123, 1040), d(95, 1040), d(123, 1010), d(123, 1070)), (0, 0, 200, 0));
        let d = of(Veil { line: Some(line), paws: true, neck: None });
        assert_eq!((d(123, line as i32 + 1), d(123, line as i32 - 1), d(123, 1010)), (200, 0, 200));
        // Too wide for it: narrow where it goes in, and as it was further up.
        let line = i.top;
        let d = of(Veil { line: Some(line), paws: false, neck: Some(Neck { line, mid: i.mid(), half: 8.0, pull: 1.0 }) });
        let wide = |py: i32| (90..170).filter(|px| d(*px, py) > 100).count();
        assert!((12..=16).contains(&wide(line as i32 - 1)) && wide(line as i32 - 6) > 18 && wide(1002) == 80, "{} {}", wide(line as i32 - 1), wide(line as i32 - 6));
    }
}
