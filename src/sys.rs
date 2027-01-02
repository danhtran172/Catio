//! What is asked of Windows: where the screens, the taskbar and the islands of Smooth are.
use crate::world::{self, Rect, World};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Is Alt held down?
pub fn alt() -> bool {
    unsafe { GetAsyncKeyState(VK_MENU.0 as i32) < 0 }
}
/// The text in the clipboard, if there is any.
pub fn copied() -> String {
    // By hand: for these few calls it is not worth it to build more of `windows`.
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(h: isize) -> i32;
        fn GetClipboardData(what: u32) -> *mut core::ffi::c_void;
        fn CloseClipboard() -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(m: *mut core::ffi::c_void) -> *const u16;
        fn GlobalSize(m: *mut core::ffi::c_void) -> usize;
        fn GlobalUnlock(m: *mut core::ffi::c_void) -> i32;
    }
    const UNICODE: u32 = 13;
    let mut text = String::new();
    unsafe {
        if OpenClipboard(0) == 0 {
            return text;
        }
        let m = GetClipboardData(UNICODE);
        let p = if m.is_null() { std::ptr::null() } else { GlobalLock(m) };
        if !p.is_null() {
            // Nobody has to end it with a zero.
            let all = std::slice::from_raw_parts(p, GlobalSize(m) / 2);
            text = String::from_utf16_lossy(all.split(|c| *c == 0).next().unwrap_or_default());
            GlobalUnlock(m);
        }
        CloseClipboard();
    }
    text
}
#[cfg(test)]
thread_local! {
    /// A hand that is not yours, for a trial on the real bar.
    pub static HAND: std::cell::Cell<Option<(i32, i32)>> = const { std::cell::Cell::new(None) };
}
pub fn pointer() -> (i32, i32) {
    #[cfg(test)]
    if let Some(p) = HAND.get() {
        return p;
    }
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}
/// Whether a button of the mouse is down, or was since the last call. Anywhere: the bar of Smooth never comes to the front.
pub fn clicked() -> bool {
    #[cfg(test)]
    if HAND.get().is_some() {
        return false;
    }
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].into_iter().fold(false, |any, b| any | (unsafe { GetAsyncKeyState(b.0 as i32) } != 0))
}
/// Whether this key, or this button of the mouse, is down right now.
pub fn down(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}
/// The window the pointer is on.
pub fn under_pointer() -> isize {
    let p = pointer();
    unsafe { WindowFromPoint(POINT { x: p.0, y: p.1 }).0 as isize }
}
/// Where it is on the desktop.
pub fn area(h: isize) -> (f32, f32, f32, f32) {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(HWND(h as _), &mut r);
    }
    (r.left as f32, r.top as f32, r.right as f32, r.bottom as f32)
}
pub fn shift() -> bool {
    unsafe { GetKeyState(VK_SHIFT.0 as i32) < 0 }
}
/// The colour that most of a short row of the screen has.
pub fn seen(x: i32, y: i32, wide: i32) -> Option<u32> {
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, wide, 1);
        let was = SelectObject(dc, bitmap.into());
        let done = BitBlt(dc, 0, 0, wide, 1, Some(screen), x, y, SRCCOPY).is_ok();
        // Red comes first in there. The middle one of each.
        let all: Vec<u32> = (0..wide).map(|i| GetPixel(dc, i, 0).0).collect();
        SelectObject(dc, was);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        let mid = |by: u32| {
            let mut v: Vec<u32> = all.iter().map(|c| c >> by & 255).collect();
            v.sort_unstable();
            v[v.len() / 2]
        };
        (done && !all.contains(&u32::MAX)).then(|| mid(0) << 16 | mid(8) << 8 | mid(16))
    }
}
/// The window that has the keyboard.
pub fn front() -> isize {
    #[cfg(test)]
    if HAND.get().is_some() {
        return 1;
    }
    unsafe { GetForegroundWindow().0 as isize }
}
pub fn to_front(h: isize) {
    #[cfg(test)]
    if HAND.get().is_some() {
        return;
    }
    unsafe {
        let _ = SetForegroundWindow(HWND(h as _));
    }
}
/// Seconds since anything was touched.
pub fn idle() -> f32 {
    #[cfg(test)]
    if HAND.get().is_some() {
        return 1.0;
    }
    let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        let _ = GetLastInputInfo(&mut l);
        GetTickCount().wrapping_sub(l.dwTime) as f32 / 1000.0
    }
}
pub fn class(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) } as usize;
    String::from_utf16_lossy(&b[..n])
}
fn rect(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r).ok().map(|_| r) }
}
fn all(name: PCWSTR) -> Vec<HWND> {
    let (mut out, mut after) = (vec![], None);
    while let Ok(h) = unsafe { FindWindowExW(None, after, name, None) } {
        out.push(h);
        after = Some(h);
    }
    out
}

const SMOOTH: PCWSTR = w!("SmoothShell");
const SMOOTH_HOST: PCWSTR = w!("SmoothShellHost");

pub fn smooth() -> Option<HWND> {
    all(SMOOTH_HOST).into_iter().next()
}
/// Tells Smooth that an island was touched there, so that it can give way. Older versions do not listen.
pub fn touch(x: f32, y: f32, hard: f32) {
    let at = (x as i32 as u16 as usize) | (y as i32 as u16 as usize) << 16;
    unsafe {
        let m = RegisterWindowMessageW(w!("SmoothShellTouch"));
        for h in all(SMOOTH_HOST) {
            let _ = PostMessageW(Some(h), m, WPARAM((hard * 100.0) as usize), LPARAM(at as isize));
        }
    }
}

/// The boxes in which a window takes clicks, on the desktop.
fn boxes(h: HWND) -> Vec<Rect> {
    let Some(w) = rect(h) else { return vec![] };
    unsafe {
        let rgn = CreateRectRgn(0, 0, 0, 0);
        let mut out = vec![];
        if GetWindowRgn(h, rgn) != RGN_ERROR {
            let n = GetRegionData(rgn, 0, None);
            // As numbers of four bytes, which is how all of it is made.
            let mut data = vec![0i32; n as usize / 4 + 1];
            if n > 32 && GetRegionData(rgn, n, Some(data.as_mut_ptr() as _)) != 0 {
                let count = data[2] as usize;
                out = data[8..].as_chunks::<4>().0.iter().take(count).map(|r| (r[0] + w.left, r[1] + w.top, r[2] + w.left, r[3] + w.top)).collect();
            }
        }
        let _ = DeleteObject(rgn.into());
        out
    }
}

/// The screen at this point, and what there is to stand on.
/// The main screen and its bar. With more screens the others are left alone.
pub fn look() -> World {
    unsafe {
        let mon = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut info);
        let m = info.rcMonitor;
        crate::layer::stay_in(m);
        let (mut dpi, mut dy) = (96, 96);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy);
        let k = dpi as f32 / 96.0;
        let mut w = World {
            left: m.left as f32,
            right: m.right as f32,
            top: m.top as f32,
            floor: m.bottom as f32,
            base: m.bottom as f32,
            bottom: m.bottom as f32,
            islands: vec![],
            k,
            covered: covered(&m) || locked(),
            den: None,
            nest: None,
            icons: vec![],
        };
        let here = |h: &HWND| IsWindowVisible(*h).as_bool() && MonitorFromWindow(*h, MONITOR_DEFAULTTONULL) == mon;

        // The taskbar of Windows, if it is there and not away by itself.
        for h in taskbars().into_iter().filter(here) {
            if let Some(r) = rect(h).filter(|r| r.right - r.left > r.bottom - r.top && r.bottom >= m.bottom && m.bottom - r.top > (12.0 * k) as i32) {
                w.floor = r.top as f32;
            }
        }
        for h in all(SMOOTH).into_iter().filter(here) {
            let v = boxes(h);
            let least = (14.0 * k) as i32;
            let found = world::islands(&v, m.bottom - (10.0 * k) as i32, least);
            if !found.is_empty() {
                w.islands = found;
                w.floor = m.bottom as f32;
            } else if let Some(low) = v.iter().filter(|b| b.1 <= m.top + (10.0 * k) as i32 && b.3 > m.top + least).map(|b| b.3).max() {
                // The bar is at the top. There is no room above it, so the cat walks along its lower side.
                let low = v.iter().filter(|b| b.1 <= low && b.3 - m.top < (90.0 * k) as i32).map(|b| b.3).max().unwrap_or(low);
                (w.floor, w.base) = (low as f32, low as f32);
            }
        }
        w
    }
}

/// Nobody can see the cat: the screen is locked, or Windows asks for something on a screen of its own. Then nothing has to be painted.
fn locked() -> bool {
    use windows::Win32::System::StationsAndDesktops::*;
    unsafe { OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS).map(|d| CloseDesktop(d)).is_err() }
}
/// Is the window in front full screen on this one?
fn covered(m: &RECT) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || h == GetShellWindow() || h == GetDesktopWindow() || matches!(class(h).as_str(), "WorkerW" | "Progman" | "SmoothShell" | "SmoothShellHost" | "XamlExplorerHostIslandWindow")
        {
            return false;
        }
        // A maximised window has a caption, even if it draws it itself.
        let style = WINDOW_STYLE(GetWindowLongW(h, GWL_STYLE) as u32);
        let bare = !style.contains(WS_CAPTION);
        bare && rect(h).is_some_and(|r| r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom)
    }
}

/// Does a bar lie above this window?
pub fn below_bar(me: HWND) -> bool {
    unsafe {
        let mut h = me;
        for _ in 0..200 {
            match GetWindow(h, GW_HWNDPREV) {
                Ok(up) => h = up,
                Err(_) => return false,
            }
            if matches!(class(h).as_str(), "SmoothShell" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") && IsWindowVisible(h).as_bool() {
                return true;
            }
        }
        false
    }
}

/// What Windows calls this computer. It stays here: only the sum below the purse knows it, see `Purse::sealed`.
pub fn machine() -> &'static str {
    static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    NAME.get_or_init(|| {
        let mut s = [0u16; 64];
        let mut n = size_of_val(&s) as u32;
        let there = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!("SOFTWARE\\Microsoft\\Cryptography"), w!("MachineGuid"), RRF_RT_REG_SZ, None, Some(s.as_mut_ptr() as _), Some(&mut n)).is_ok() };
        if there { String::from_utf16_lossy(&s[..(n as usize / 2).min(s.len())]).trim_end_matches('\0').into() } else { String::new() }
    })
}
const KEPT: PCWSTR = w!("Software\\Catio");
/// The last purse that was written. Empty if there is none.
pub fn kept(name: PCWSTR) -> String {
    let mut n = 0u32;
    unsafe {
        if RegGetValueW(HKEY_CURRENT_USER, KEPT, name, RRF_RT_REG_SZ, None, None, Some(&mut n)).is_err() {
            return String::new();
        }
        let mut s = vec![0u16; n as usize / 2 + 1];
        n = s.len() as u32 * 2;
        if RegGetValueW(HKEY_CURRENT_USER, KEPT, name, RRF_RT_REG_SZ, None, Some(s.as_mut_ptr() as _), Some(&mut n)).is_err() {
            return String::new();
        }
        String::from_utf16_lossy(&s).trim_end_matches('\0').into()
    }
}
pub fn keep(name: PCWSTR, purse: &str) {
    let s: Vec<u16> = purse.encode_utf16().chain([0]).collect();
    unsafe { _ = RegSetKeyValueW(HKEY_CURRENT_USER, KEPT, name, REG_SZ.0, Some(s.as_ptr() as _), s.len() as u32 * 2) };
}
pub fn dark() -> bool {
    let (mut v, mut n) = (1u32, 4u32);
    unsafe {
        let _ = RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut _ as _),
            Some(&mut n),
        );
    }
    v == 0
}
/// Lamps are lit from evening to morning.
pub fn night() -> bool {
    !(6..18).contains(&hour())
}
/// By the clock on your wall.
pub fn hour() -> usize {
    unsafe { windows::Win32::System::SystemInformation::GetLocalTime() }.wHour as usize
}
/// The room has a day of its own: a whole one goes by while the clock on your wall goes on by one hour. Minutes since midnight in there.
pub fn indoors() -> f32 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    room_time(t.wMinute, t.wSecond)
}
/// In steps of five minutes, twelve seconds and a half each, so that the hands do not have to be drawn all the time.
fn room_time(minute: u16, second: u16) -> f32 {
    ((minute * 60 + second) as f32 / 12.5).floor() * 5.0
}
/// Whether it is dark in the room at that time: from six in the evening to six in the morning, as outside.
pub fn dark_indoors(time: f32) -> bool {
    !(360.0..1080.0).contains(&time)
}
/// A number for this day that is larger for every later one.
pub fn today() -> u32 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (t.wYear as u32 * 12 + t.wMonth as u32) * 31 + t.wDay as u32
}
/// The lowest window of the bar: what is to be behind it goes below this.
/// All windows of the bar of Smooth that can be seen.
pub fn bars() -> Vec<HWND> {
    all(SMOOTH).into_iter().filter(|h| unsafe { IsWindowVisible(*h).as_bool() }).collect()
}
/// Those of Windows, but not what others call the same.
fn taskbars() -> Vec<HWND> {
    let of = |h: HWND| {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        pid
    };
    let explorer = of(unsafe { GetShellWindow() });
    let seen = |h: &HWND| unsafe { IsWindowVisible(*h).as_bool() } && of(*h) == explorer;
    all(w!("Shell_TrayWnd")).into_iter().chain(all(w!("Shell_SecondaryTrayWnd"))).filter(seen).collect()
}
/// The parts of them that know their buttons.
pub fn button_rows() -> Vec<HWND> {
    let inner = |h: HWND| unsafe { FindWindowExW(Some(h), None, w!("Windows.UI.Composition.DesktopWindowContentBridge"), None) };
    taskbars().into_iter().filter_map(|h| inner(h).ok()).collect()
}
pub fn bar_window() -> Option<HWND> {
    let seen = |h: &HWND| unsafe { IsWindowVisible(*h).as_bool() };
    all(SMOOTH).into_iter().filter(seen).last()
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, w!("Catio"), RRF_RT_REG_SZ, None, None, None).is_ok() }
}
/// The program in a line that starts one.
fn program(line: &str) -> &str {
    line.strip_prefix('"').map_or(line, |l| l.split('"').next().unwrap_or(l))
}
/// Start with Windows from now on if this is the `first` time, and find the way again after the program has been moved.
pub fn settle(first: bool) {
    let mut s = [0u16; 1024];
    let mut n = size_of_val(&s) as u32;
    let there = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, w!("Catio"), RRF_RT_REG_SZ, None, Some(s.as_mut_ptr() as _), Some(&mut n)).is_ok() };
    let line = String::from_utf16_lossy(&s[..(n as usize / 2).min(s.len())]);
    if first && !there || there && !std::path::Path::new(program(line.trim_end_matches('\0'))).exists() {
        set_autostart(true);
    }
}
pub fn set_autostart(on: bool) {
    unsafe {
        if on {
            let Ok(exe) = std::env::current_exe() else { return };
            let s: Vec<u16> = format!("\"{}\" --quiet\0", exe.display()).encode_utf16().collect();
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Catio"), REG_SZ.0, Some(s.as_ptr() as _), s.len() as u32 * 2);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Catio"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{dark_indoors, room_time};

    #[test]
    fn a_purse_is_kept_as_it_was() {
        use super::*;
        let (name, text) = (w!("trial"), format!("coins = 5\n{}", "bought = bow:10\n".repeat(400)));
        for t in [&text[..], "", "coins = 6\n"] {
            keep(name, t);
            assert_eq!(kept(name), t);
        }
        assert!(unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEPT, name) }.is_ok() && kept(name).is_empty());
        assert!(machine().len() > 30);
    }
    /// An hour outside is a whole day in the room, half of it dark.
    #[test]
    fn a_day_in_the_room_takes_an_hour() {
        assert_eq!([(0, 0), (5, 0), (15, 0), (30, 0), (45, 0), (59, 59)].map(|(m, s)| room_time(m, s)), [0.0, 120.0, 360.0, 720.0, 1080.0, 1435.0]);
        let all: Vec<f32> = (0..3600).map(|s| room_time(s / 60, s % 60)).collect();
        assert!(all.windows(2).all(|w| w[1] == w[0] || w[1] == w[0] + 5.0));
        assert_eq!(all.iter().filter(|t| dark_indoors(**t)).count(), 1800);
        assert!([14, 45].iter().all(|m| dark_indoors(room_time(*m, 59))) && [15, 44].iter().all(|m| !dark_indoors(room_time(*m, 59))));
    }
    #[test]
    fn it_reads_which_program_starts() {
        assert_eq!(super::program("\"D:\\Apps\\[Some Apps]\\catio.exe\" --quiet"), "D:\\Apps\\[Some Apps]\\catio.exe");
        assert_eq!(super::program("C:\\catio.exe"), "C:\\catio.exe");
    }
}
