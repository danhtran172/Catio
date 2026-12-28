//! What is asked of Windows: where the screens, the taskbar and the islands of Smooth are.
use crate::world::{self, Rect, World};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Is Alt held down?
pub fn alt() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_MENU};
    unsafe { GetAsyncKeyState(VK_MENU.0 as i32) < 0 }
}
pub fn pointer() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}
/// Seconds since anything was touched.
pub fn idle() -> f32 {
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
            covered: covered(&m),
            den: None,
        };
        let here = |h: &HWND| IsWindowVisible(*h).as_bool() && MonitorFromWindow(*h, MONITOR_DEFAULTTONULL) == mon;

        // The taskbar of Windows, if it is there and not away by itself.
        for h in all(w!("Shell_TrayWnd")).into_iter().chain(all(w!("Shell_SecondaryTrayWnd"))).filter(here) {
            let mut pid = [0; 2];
            GetWindowThreadProcessId(h, Some(&mut pid[0]));
            GetWindowThreadProcessId(GetShellWindow(), Some(&mut pid[1]));
            // Others use the same name for windows of their own.
            if pid[0] != pid[1] {
                continue;
            }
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
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    !(6..18).contains(&t.wHour)
}
/// The lowest window of the bar: what is to be behind it goes below this.
pub fn bar_window() -> Option<HWND> {
    let seen = |h: &HWND| unsafe { IsWindowVisible(*h).as_bool() };
    all(SMOOTH).into_iter().filter(seen).last()
}
pub fn vietnamese() -> bool {
    unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff == 0x2a }
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, w!("Purrch"), RRF_RT_REG_SZ, None, None, None).is_ok() }
}
pub fn set_autostart(on: bool) {
    unsafe {
        if on {
            let Ok(exe) = std::env::current_exe() else { return };
            let s: Vec<u16> = format!("\"{}\" --quiet\0", exe.display()).encode_utf16().collect();
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Purrch"), REG_SZ.0, Some(s.as_ptr() as _), s.len() as u32 * 2);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Purrch"));
        }
    }
}
