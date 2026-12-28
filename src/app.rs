//! The program: one thread that lets the cat live, paints it, and listens to the mouse.
use crate::breed::BREEDS;
use crate::cat::{self, Look};
use crate::config::Config;
use crate::guests::{self, Kind};
use crate::layer::Layer;
use crate::life::{Cat, Event, Habits, Sense};
use crate::pen::Studio;
use crate::room::{self, Do, Room};
use crate::sys;
use crate::toys::{self, Play, Toy};
use crate::world::World;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ev {
    Down(isize),
    Up,
    /// The menu of the cat, asked for with the right button.
    Menu,
    Move(isize, i32, i32),
    Leave,
    Key(u16),
    Screen,
    Theme,
    Taskbar,
    Call(usize),
}
/// What another copy asks of the running one.
pub const SETTINGS: usize = 1;
pub const QUIT: usize = 2;
pub const PLUGIN: usize = 3;
pub const SLEEP: usize = 4;
pub const VISIT: usize = 5;
pub const STROLL: usize = 6;

const TRAY: u32 = WM_APP + 1;
const HOST: PCWSTR = w!("PurrchHost");
const CAT: PCWSTR = w!("PurrchCat");
const ROOM: PCWSTR = w!("PurrchRoom");

thread_local! {
    static QUEUE: RefCell<VecDeque<Ev>> = const { RefCell::new(VecDeque::new()) };
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// The window of the room, and what it stays directly below.
    static ROOM_IS: Cell<(isize, isize)> = const { Cell::new((0, 0)) };
    /// The window of a toy on the end of your hand: clicks go through it.
    static GHOST: Cell<isize> = const { Cell::new(0) };
}
fn push(e: Ev) {
    QUEUE.with_borrow_mut(|q| q.push_back(e));
}
fn call_message() -> u32 {
    unsafe { RegisterWindowMessageW(w!("PurrchCall")) }
}
pub fn running() -> bool {
    unsafe { FindWindowW(HOST, None).is_ok() }
}
/// Ask the running copy for something. `false` if there is none.
pub fn call(what: usize) -> bool {
    unsafe {
        let Ok(h) = FindWindowW(HOST, None) else { return false };
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let _ = AllowSetForegroundWindow(pid);
        let sent = PostMessageW(Some(h), call_message(), WPARAM(what), LPARAM(0)).is_ok();
        if what == QUIT {
            // Return when it is gone, so that whatever follows can start a new one.
            if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                WaitForSingleObject(p, 5000);
                let _ = CloseHandle(p);
            }
        }
        sent
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let (x, y) = ((l.0 & 0xffff) as i16 as i32, (l.0 >> 16 & 0xffff) as i16 as i32);
        let room = GetClassLongPtrW(h, GCW_ATOM) == ROOM_ATOM.get();
        match m {
            WM_LBUTTONDOWN => push(Ev::Down(h.0 as isize)),
            WM_LBUTTONUP | WM_CAPTURECHANGED => push(Ev::Up),
            WM_RBUTTONUP if !room => push(Ev::Menu),
            WM_MOUSEMOVE => {
                if room {
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    let _ = TrackMouseEvent(&mut t);
                }
                push(Ev::Move(h.0 as isize, x, y));
            }
            // WM_MOUSELEAVE
            0x02A3 => push(Ev::Leave),
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_KEYDOWN if room => push(Ev::Key(w.0 as u16)),
            WM_CLOSE if room => push(Ev::Key(VK_ESCAPE.0)),
            WM_NCHITTEST if GHOST.get() == h.0 as isize => return LRESULT(HTTRANSPARENT as isize),
            WM_WINDOWPOSCHANGING if ROOM_IS.get().0 == h.0 as isize && ROOM_IS.get().1 != 0 => {
                // The bar and the cat stay in front of the room, whatever is clicked.
                let to = &mut *(l.0 as *mut WINDOWPOS);
                to.hwndInsertAfter = HWND(ROOM_IS.get().1 as _);
                to.flags &= !SWP_NOZORDER;
                return DefWindowProcW(h, m, w, l);
            }
            WM_DISPLAYCHANGE => push(Ev::Screen),
            WM_SETTINGCHANGE => {
                push(Ev::Theme);
                return DefWindowProcW(h, m, w, l);
            }
            // Windows runs a loop of its own while a menu is open or a window is dragged. The cat goes on meanwhile.
            WM_ENTERSIZEMOVE | WM_ENTERMENULOOP => {
                SetTimer(Some(h), 1, 16, None);
            }
            WM_EXITSIZEMOVE | WM_EXITMENULOOP => {
                let _ = KillTimer(Some(h), 1);
            }
            WM_TIMER => APP.with(|a| {
                if let Ok(mut a) = a.try_borrow_mut() {
                    if let Some(a) = a.as_mut() {
                        a.frame();
                    }
                }
            }),
            TRAY => match l.0 as u32 & 0xffff {
                WM_RBUTTONUP => push(Ev::Menu),
                WM_LBUTTONUP => push(Ev::Call(SETTINGS)),
                _ => {}
            },
            _ if m == call_message() => push(Ev::Call(w.0)),
            _ if m == RegisterWindowMessageW(w!("TaskbarCreated")) => push(Ev::Taskbar),
            _ => return DefWindowProcW(h, m, w, l),
        }
        LRESULT(0)
    }
}
thread_local! {
    static ROOM_ATOM: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    None,
    /// Pressed there, not yet moved. With Alt it is a lullaby.
    Cat(i32, i32, bool),
    Carry,
    Ball,
}

pub struct App {
    studio: Rc<Studio>,
    cfg: Config,
    world: World,
    cat: Cat,
    layer: Layer,
    yarn: Layer,
    /// Whoever drops by. Clicks go through them.
    visitor: Layer,
    /// When the cat was painted last.
    drawn: Instant,
    host: HWND,
    room: Option<Room>,
    /// Smooth started it, and it ends with Smooth.
    plugin: bool,
    tray: bool,
    grab: Grab,
    last: Instant,
    looked: Instant,
    /// Since when Smooth has been gone.
    alone: Option<Instant>,
    /// Which way the thread of the yarn lies.
    pull: f32,
    /// The cat says goodbye, and then the program ends.
    leaving: Option<Instant>,
    quit: bool,
}

const COMMAND_YARN: usize = 1;
const COMMAND_OUT: usize = 2;
const COMMAND_HOME: usize = 3;
const COMMAND_NAP: usize = 4;
const COMMAND_SETTINGS: usize = 5;
const COMMAND_QUIT: usize = 6;
const COMMAND_GUEST: usize = 7;
const COMMAND_BREED: usize = 100;

impl App {
    fn new(plugin: bool) -> Result<App> {
        let studio = Studio::new()?;
        let cfg = Config::load();
        let world = sys::look();
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        let cat = Cat::new(&world, &habits(&cfg, &world), seed);
        let host = unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, HOST, w!("Purrch"), WS_POPUP, 0, 0, 0, 0, None, None, None, None)? };
        let yarn = Layer::new(&studio, CAT, w!("Yarn"))?;
        let mut visitor = Layer::new(&studio, CAT, w!("Visitor"))?;
        visitor.let_through(true);
        let now = Instant::now();
        let mut a = App {
            layer: Layer::new(&studio, CAT, w!("Purrch"))?,
            yarn,
            visitor,
            drawn: Instant::now(),
            studio,
            cfg,
            world,
            cat,
            host,
            room: None,
            plugin,
            tray: false,
            grab: Grab::None,
            last: now,
            looked: now,
            alone: None,
            pull: 1.0,
            leaving: None,
            quit: false,
        };
        a.icon(!plugin);
        if !a.cfg.met && !plugin {
            a.cfg.met = true;
            a.cfg.save();
            a.open();
        }
        Ok(a)
    }
    fn habits(&self) -> Habits {
        habits(&self.cfg, &self.world)
    }

    /// The icon in the notification area. Under Smooth there is none: the settings of Smooth lead here.
    fn icon(&mut self, on: bool) {
        unsafe {
            let mut n =
                NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.host, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: TRAY, ..Default::default() };
            if !on {
                if self.tray {
                    let _ = Shell_NotifyIconW(NIM_DELETE, &n);
                }
                self.tray = false;
                return;
            }
            if let Ok(module) = GetModuleHandleW(None) {
                n.hIcon =
                    LoadImageW(Some(module.into()), PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR).map(|h| HICON(h.0)).unwrap_or_default();
            }
            for (to, c) in n.szTip.iter_mut().zip("Purrch".encode_utf16()) {
                *to = c;
            }
            self.tray = Shell_NotifyIconW(NIM_ADD, &n).as_bool();
        }
    }
    fn open(&mut self) {
        self.leaving = None;
        match &mut self.room {
            Some(r) => {
                r.front();
                // Changed your mind? Up again; the cat follows when it stands.
                r.stay();
            }
            None => {
                self.room = Room::new(&self.studio, ROOM, &self.world, &self.cfg).ok();
                self.under();
                if let Some(r) = &self.room {
                    r.front();
                }
            }
        }
    }
    /// The room goes back into the bar at once, and the cat leaps out of it.
    fn close(&mut self) {
        if let Some(r) = self.room.as_mut().filter(|r| !r.closing()) {
            r.close();
            self.look();
            let h = self.habits();
            self.cat.move_out(&self.world, &h);
        }
    }
    fn farewell(&mut self) {
        self.close();
        let h = self.habits();
        self.cat.leave(&self.world, &h);
        self.leaving = Some(Instant::now());
    }
    /// The room keeps right below the bar of Smooth, or else below the cat.
    fn under(&self) {
        let Some(r) = &self.room else { return ROOM_IS.set((0, 0)) };
        let above = sys::bar_window().unwrap_or(self.yarn.hwnd);
        let new = (r.window().0 as isize, above.0 as isize);
        if ROOM_IS.replace(new) != new {
            unsafe {
                let _ = SetWindowPos(r.window(), Some(above), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    /// Handles an event. Whatever opens a menu has to wait until the program is not busy with itself.
    fn event(&mut self, e: Ev) -> bool {
        let room = |a: &App, h: isize| a.room.as_ref().is_some_and(|r| r.mine(h));
        match e {
            Ev::Down(h) if room(self, h) => {
                let d = self.room.as_mut().and_then(|r| {
                    r.front();
                    r.press(h)
                });
                if let Some(d) = d {
                    self.change(d);
                }
            }
            Ev::Down(h) => {
                let p = sys::pointer();
                unsafe { SetCapture(HWND(h as _)) };
                self.grab = if h == self.yarn.hwnd.0 as isize { Grab::Ball } else { Grab::Cat(p.0, p.1, sys::alt()) };
            }
            Ev::Up => {
                let h = self.habits();
                match std::mem::replace(&mut self.grab, Grab::None) {
                    Grab::Cat(.., true) => self.cat.lull(),
                    Grab::Cat(..) => self.cat.poke(),
                    Grab::Carry => self.cat.let_go(&self.world, &h),
                    Grab::Ball => self.cat.throw_ball(&h),
                    Grab::None => return false,
                }
                unsafe {
                    let _ = ReleaseCapture();
                }
            }
            Ev::Menu => return true,
            Ev::Move(h, x, y) if room(self, h) => {
                if let Some(r) = &mut self.room {
                    let hand = r.mouse(h, x, y);
                    unsafe {
                        SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                    }
                }
            }
            Ev::Move(..) => {}
            Ev::Leave => {
                if let Some(r) = &mut self.room {
                    r.leave();
                }
            }
            Ev::Key(k) if VIRTUAL_KEY(k) == VK_ESCAPE => match self.room.as_mut().map(|r| r.back()) {
                Some(Some(d)) => d.into_iter().for_each(|d| self.change(d)),
                _ => self.close(),
            },
            Ev::Key(k) => {
                if let Some(d) = self.room.as_mut().and_then(|r| r.key(VIRTUAL_KEY(k), &self.cfg)) {
                    self.change(d);
                }
            }
            Ev::Screen => self.looked = Instant::now() - Duration::from_secs(1),
            Ev::Theme => {
                if let Some(r) = &mut self.room {
                    r.touched();
                }
            }
            Ev::Taskbar => {
                if self.tray {
                    self.icon(true);
                }
            }
            Ev::Call(SETTINGS) => self.open(),
            Ev::Call(PLUGIN) => {
                self.plugin = true;
                self.icon(false);
            }
            Ev::Call(SLEEP) => self.cat.lull(),
            Ev::Call(VISIT) => self.cat.invite(&self.world, &self.habits(), sys::night()),
            Ev::Call(STROLL) => self.cat.stroll_below(&self.world),
            Ev::Call(QUIT) => self.quit = true,
            Ev::Call(_) => {}
        }
        false
    }
    fn change(&mut self, d: Do) {
        let c = &mut self.cfg;
        match d {
            Do::Breed(b) => c.breed = b,
            Do::Size(s) => c.size = s,
            Do::Right(r) => c.right = r,
            Do::Mood(m) => c.mood = m,
            Do::Hunts(h) => c.hunts = h,
            Do::Guests(g) => {
                c.guests = g;
                if let Some(v) = self.cat.guest.as_mut().filter(|_| !g) {
                    v.flee(self.cat.x);
                }
            }
            Do::Lang(l) => c.lang = Some(l),
            Do::Close => return self.close(),
            Do::Come(x) => return self.cat.come(x),
            Do::Take(t) => return self.take(t),
            _ => return,
        }
        self.cfg.save();
        let h = self.habits();
        match d {
            // A new cat introduces itself.
            Do::Breed(_) => self.cat.poke(),
            Do::Right(_) if self.room.is_none() => self.cat.come_home(&self.world, &h),
            Do::Mood(_) => self.cat.go_out(),
            _ => {}
        }
    }
    /// Take a toy out of the box, or put it back.
    fn take(&mut self, t: Toy) {
        let had = self.cat.ball.take().map(|b| b.kind);
        if had == Some(t) {
            return;
        }
        let k = self.world.k;
        let at = self.room.as_ref().map_or((self.cat.x, self.cat.y - 60.0 * k), |r| r.chest());
        let p = sys::pointer();
        match t.led() {
            true => self.cat.give(t, (p.0 as f32, p.1 as f32), (0.0, 0.0)),
            false => self.cat.give(t, at, (-230.0 * k, -330.0 * k)),
        }
    }
    fn command(&mut self, c: usize) {
        let h = self.habits();
        match c {
            COMMAND_YARN if self.cat.ball.is_some() => self.cat.ball = None,
            COMMAND_YARN if self.room.is_some() => self.take(Toy::Yarn),
            COMMAND_YARN => self.cat.toss(&self.world, &h),
            COMMAND_GUEST => self.cat.invite(&self.world, &h, sys::night()),
            COMMAND_OUT => self.cat.go_out(),
            COMMAND_HOME => self.cat.come_home(&self.world, &h),
            COMMAND_NAP => self.cat.nap(&self.world, &h),
            COMMAND_SETTINGS => self.open(),
            COMMAND_QUIT => self.farewell(),
            b if b >= COMMAND_BREED && b < COMMAND_BREED + BREEDS.len() => self.change(Do::Breed(b - COMMAND_BREED)),
            _ => {}
        }
    }

    /// Let time go by up to now, and paint.
    fn frame(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.25);
        self.last = now;
        let p = sys::pointer();
        if let Grab::Cat(x, y, _) = self.grab {
            if (p.0 - x).abs() + (p.1 - y).abs() > (6.0 * self.world.k) as i32 {
                self.grab = Grab::Carry;
                self.cat.grab();
            }
        }
        let every = if self.cat.pace() > 30.0 { 100 } else { 400 };
        if now - self.looked > Duration::from_millis(every) {
            self.looked = now;
            self.look();
        }
        let h = self.habits();
        match self.grab {
            Grab::Carry => self.cat.carry(p.0 as f32, p.1 as f32, dt, &self.world, &h),
            Grab::Ball => self.cat.hold_ball(p.0 as f32, p.1 as f32, dt, &self.world),
            _ => {}
        }
        if self.world.covered && !self.cat.held() {
            self.layer.hide();
            self.yarn.hide();
            self.visitor.hide();
            if let Some(r) = &mut self.room {
                r.hide();
            }
        } else {
            self.live_in(dt);
            let s = Sense { pointer: (p.0 as f32, p.1 as f32), idle: sys::idle(), night: sys::night() };
            // Small steps, however long it has been.
            let n = (dt * 60.0).ceil().max(1.0);
            for _ in 0..n as u32 {
                self.cat.step(dt / n, &self.world, &h, &s);
            }
            for e in self.cat.events.drain(..) {
                let Event::Touch(x, y, hard) = e;
                sys::touch(x, y, hard);
            }
            // In front of the bar it is never in the way: clicks go through, and it fades where your hand is.
            let low = self.cat.low() && !self.cat.held();
            self.layer.let_through(low);
            let near = (p.0 as f32 - self.cat.x).abs() < 70.0 * h.s && (p.1 as f32) > self.cat.y - 110.0 * h.s;
            let to = if low && near { 0.28 } else { 1.0 };
            self.layer.solid += (to - self.layer.solid) * (1.0 - (-dt * 12.0).exp());
            // The room may want more pictures than a cat at rest does.
            if self.grab != Grab::None || (now - self.drawn).as_secs_f32() > 0.9 / self.cat.pace() {
                self.drawn = now;
                self.paint(&h);
            }
        }
        if self.leaving.is_some_and(|t| {
            let past = 60.0 * self.world.k;
            let away = self.cat.x > self.world.right + past || self.cat.x < self.world.left - past;
            (away && self.room.is_none()) || t.elapsed() > Duration::from_secs(9)
        }) {
            self.quit = true;
        }
    }
    /// The room, and what changes for the cat with it.
    fn live_in(&mut self, dt: f32) {
        let Some(r) = &mut self.room else { return };
        let stood = r.stands();
        r.frame(dt, &self.cfg, self.cat.ball.map(|b| b.kind));
        if r.gone() {
            self.room = None;
            self.under();
            self.look();
        } else if r.stands() != stood {
            let enter = !stood;
            self.look();
            if enter {
                self.cat.move_in(&self.world);
            }
        }
    }
    fn look(&mut self) {
        self.world = sys::look();
        if let Some(r) = &mut self.room {
            if !r.fits(&self.world) {
                r.settle(&self.world, &self.cfg);
            }
            r.furnish(&mut self.world);
        }
        self.under();
        if sys::below_bar(self.layer.hwnd) {
            self.yarn.raise();
            self.visitor.raise();
            self.layer.raise();
            if let Some(r) = &self.room {
                r.raise();
            }
        }
        if self.plugin {
            match (sys::smooth(), self.alone) {
                (Some(_), _) => self.alone = None,
                (None, None) => self.alone = Some(Instant::now()),
                (None, Some(t)) if t.elapsed() > Duration::from_secs(8) => self.quit = true,
                _ => {}
            }
        }
    }
    fn paint(&mut self, h: &Habits) {
        let c = &self.cat;
        let s = h.s;
        let words = if room::vi(&self.cfg) {
            ["MEO!", "Méo?", "Meo~", "Ngoao!", "KHÈ!", "Hắt xì!", "Ek ek ek", "Hức!", "?", "?!", "Hứ!"]
        } else {
            ["MEOW!", "Mrrp?", "Nya~", "Prrr!", "HSSS!", "Achoo!", "Ek ek ek", "Hic!", "?", "?!", "Hmph!"]
        };
        let look = Look { breed: &BREEDS[self.cfg.breed], pose: c.picture(), t: c.clock, face: c.face, spin: 0.0, shadow: c.shadow(&self.world, h), behind: c.behind(), keep: false };
        // The paws are at this point of the window.
        // What floats around it stays readable when the cat is small.
        let more = (0.92 * self.world.k / s).max(1.0);
        let (ax, ay) = (60.0 * s + 52.0 * s * more, 100.0 * s + 48.0 * s * more);
        let (x, y) = ((c.x - ax).floor(), (c.y - ay).floor());
        let (fx, fy) = (c.x - ax - x, c.y - ay - y);
        let _ = self.layer.show(x as i32, y as i32, (ax * 2.0) as i32 + 1, (ay + 20.0 * s) as i32 + 1, |pen| {
            pen.at(ax + fx, ay + fy, s, |pen| {
                cat::paint(pen, &look);
                for m in &c.motes {
                    cat::bit(pen, m.kind, ((m.x - c.x) / s, (m.y - c.y) / s), m.size * more.sqrt(), m.part());
                }
                if let Some((w, age)) = c.says.filter(|s| s.1 > 0.0) {
                    let (x, y) = cat::crown(&look);
                    let grown = (age * 9.0).min(1.0).min((1.5 - age) * 9.0);
                    pen.at(x + 4.0, y - 2.0, more, |pen| cat::bubble(pen, (0.0, 0.0), words[w.min(10)], grown));
                }
            })
        });
        match &c.guest {
            Some(v) => {
                let (w, up, down) = if v.kind == Kind::Bubbles { (190.0, 130.0, 130.0) } else { (40.0, 40.0, 30.0) };
                let (x, y) = ((v.x - w * s).floor(), (v.y - up * s).floor());
                self.visitor.solid = v.there.clamp(0.0, 1.0);
                let _ = self.visitor.show(x as i32, y as i32, (w * 2.0 * s) as i32 + 1, ((up + down) * s) as i32 + 1, |pen| pen.at(v.x - x, v.y - y, s, |pen| guests::paint(pen, v, s, c.clock)));
            }
            None => self.visitor.hide(),
        }
        let Some(b) = &c.ball else {
            GHOST.set(0);
            return self.yarn.hide();
        };
        GHOST.set(if b.kind.led() { self.yarn.hwnd.0 as isize } else { 0 });
        if b.vx.abs() > 5.0 {
            self.pull = b.vx.signum();
        }
        let r = b.radius() * s;
        let g = self.world.grounds();
        let high = g[crate::world::under(&g, b.x)].y - r - b.y;
        let face = if b.kind == Toy::Mouse { b.way } else { self.pull };
        let how = Play { t: c.clock, roll: b.roll, face, shadow: (1.0 - high / (4.0 * r)).clamp(0.0, 1.0) };
        let hand = sys::pointer();
        let hand = ((hand.0 as f32 - b.x) / s, (hand.1 as f32 - b.y) / s);
        // Everything around it that has to be painted, in units of the cat.
        let (mut x0, mut y0, mut x1, mut y1) = (-46.0f32, -34.0f32, 46.0f32, 30.0f32);
        if b.kind == Toy::Feather {
            (x0, y0, x1, y1) = (x0.min(hand.0 - 12.0), y0.min(hand.1 - 12.0), x1.max(hand.0 + 58.0), y1.max(hand.1 + 42.0));
        }
        let (x, y) = ((b.x + x0 * s).floor(), (b.y + y0 * s).floor());
        let _ = self.yarn.show(x as i32, y as i32, ((x1 - x0) * s) as i32 + 1, ((y1 - y0) * s) as i32 + 1, |pen| {
            pen.at(b.x - x, b.y - y, s, |pen| {
                if b.kind == Toy::Feather {
                    toys::wand(pen, hand);
                }
                toys::paint(pen, b.kind, &how);
            })
        });
    }
    /// How long to wait before the next picture.
    fn pause(&self) -> Duration {
        let pace = if self.grab != Grab::None {
            60.0
        } else if self.world.covered {
            3.0
        } else {
            self.cat.pace()
        };
        let pace = match &self.room {
            Some(r) if !self.world.covered => pace.max(if r.moving() { 60.0 } else { 20.0 }),
            _ => pace,
        };
        Duration::from_secs_f32(1.0 / pace).saturating_sub(self.last.elapsed())
    }
}
fn habits(c: &Config, w: &World) -> Habits {
    Habits { s: c.size as f32 * w.k / 100.0, home_right: c.right, mood: c.mood, hunts: c.hunts, kind: c.breed, guests: c.guests }
}

/// The menu under the right button. What was chosen, or 0.
fn menu(host: HWND, cfg: &Config, ball: bool) -> usize {
    let vi = room::vi(cfg);
    let t = |en: &str, viet: &str| HSTRING::from(if vi { viet } else { en });
    unsafe {
        let (Ok(m), Ok(breeds)) = (CreatePopupMenu(), CreatePopupMenu()) else { return 0 };
        for (i, b) in BREEDS.iter().enumerate() {
            let on = if i == cfg.breed { MF_CHECKED } else { MF_UNCHECKED };
            let _ = AppendMenuW(breeds, MF_STRING | on, COMMAND_BREED + i, &t(b.en, b.vi));
        }
        let _ = AppendMenuW(m, MF_POPUP, breeds.0 as usize, &t("Breed", "Giống mèo"));
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(m, MF_STRING, COMMAND_YARN, &if ball { t("Put the toy away", "Cất đồ chơi") } else { t("Toss some yarn", "Ném cuộn len") });
        let _ = AppendMenuW(m, MF_STRING, COMMAND_GUEST, &t("Invite a visitor", "Gọi khách tới chơi"));
        let _ = AppendMenuW(m, MF_STRING, COMMAND_OUT, &t("Go and play", "Đi chơi đi"));
        let _ = AppendMenuW(m, MF_STRING, COMMAND_HOME, &t("Come back to your corner", "Về góc nào"));
        let _ = AppendMenuW(m, MF_STRING, COMMAND_NAP, &t("Take a nap", "Ngủ đi"));
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(m, MF_STRING, COMMAND_SETTINGS, &t("Playroom…", "Mở phòng chơi…"));
        let _ = AppendMenuW(m, MF_STRING, COMMAND_QUIT, &t("Quit", "Thoát"));
        let (x, y) = sys::pointer();
        // Without this the menu stays open when the user clicks elsewhere.
        let _ = SetForegroundWindow(host);
        let c = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, None, host, None);
        let _ = PostMessageW(Some(host), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        c.0 as usize
    }
}

pub fn run(plugin: bool, settings: bool) -> Result<()> {
    unsafe {
        let hi = GetModuleHandleW(None)?;
        for (name, cursor) in [(HOST, IDC_ARROW), (CAT, IDC_HAND), (ROOM, IDC_ARROW)] {
            let icon = LoadIconW(Some(hi.into()), PCWSTR(1 as _)).unwrap_or_default();
            let c = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: hi.into(),
                lpszClassName: name,
                hCursor: if name == ROOM { HCURSOR::default() } else { LoadCursorW(None, cursor)? },
                hIcon: icon,
                ..Default::default()
            };
            let atom = RegisterClassW(&c);
            if atom == 0 {
                return Err(Error::from_thread());
            }
            if name == ROOM {
                ROOM_ATOM.set(atom as usize);
            }
        }
        let mut app = App::new(plugin)?;
        if settings {
            app.open();
        }
        APP.set(Some(app));
        // Ordinary timers are far too coarse for sixty pictures a second.
        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)?;
        loop {
            let pause = APP.with_borrow(|a| a.as_ref().map_or(Duration::ZERO, |a| a.pause()));
            if !pause.is_zero() {
                SetWaitableTimer(timer, &-(pause.as_nanos() as i64 / 100), 0, None, None, false)?;
                MsgWaitForMultipleObjectsEx(Some(&[timer]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT {
                    push(Ev::Call(QUIT));
                }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            while let Some(e) = QUEUE.with_borrow_mut(|q| q.pop_front()) {
                let ask = APP.with_borrow_mut(|a| a.as_mut().is_some_and(|a| a.event(e)));
                if ask {
                    let (host, cfg, ball) = APP.with_borrow(|a| a.as_ref().map(|a| (a.host, a.cfg.clone(), a.cat.ball.is_some()))).unwrap();
                    let c = menu(host, &cfg, ball);
                    APP.with_borrow_mut(|a| a.as_mut().unwrap().command(c));
                }
            }
            let done = APP.with_borrow_mut(|a| {
                let a = a.as_mut().unwrap();
                if a.pause().is_zero() {
                    a.frame();
                }
                a.quit
            });
            if done {
                break;
            }
        }
        // Taken out first: closing windows calls back into this file.
        let app = APP.take();
        if let Some(mut a) = app {
            a.icon(false);
        }
        Ok(())
    }
}
