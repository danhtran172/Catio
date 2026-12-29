//! The program: one thread that lets the cat live, paints it, and listens to the mouse.
use crate::breed::{self, BREEDS};
use crate::cat::{self, Look};
use crate::config::{self, Config};
use crate::faces::{self, Faces};
use crate::follow::{Say, Watch};
use crate::guests::{self, Kind};
use crate::icons::{Reader, Want};
use crate::layer::Layer;
use crate::life::{Cat, Event, Habits, Sense};
use crate::menu::{Menu, Now, Pick};
use crate::mind::Mind;
use crate::nest::Bed;
use crate::pen::Studio;
use crate::room::{self, Do, Room, Tab};
use crate::sys;
use crate::toybox::{self, Toybox};
use crate::toys::{self, Play, Toy};
use crate::ware;
use crate::words::WORDS;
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
    /// The wheel, in notches.
    Wheel(isize, f32),
    /// The menu, asked for with the right button on this window, or 0 for the icon.
    Menu(isize),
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
pub const FACES: usize = 7;
pub const TOYS: usize = 8;
pub const HIDE: usize = 9;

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
            WM_MOUSEWHEEL if !room => push(Ev::Wheel(h.0 as isize, (w.0 >> 16) as u16 as i16 as f32 / 120.0)),
            WM_RBUTTONUP if !room => push(Ev::Menu(h.0 as isize)),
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
            // Windows runs a loop of its own while a window is dragged. The cat goes on meanwhile.
            WM_ENTERSIZEMOVE => {
                SetTimer(Some(h), 1, 16, None);
            }
            WM_EXITSIZEMOVE => {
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
                WM_RBUTTONUP => push(Ev::Menu(0)),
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
    menu: Menu,
    faces: Faces,
    toybox: Toybox,
    bed: Bed,
    icons: Reader,
    /// Smooth started it, and it ends with Smooth.
    plugin: bool,
    tray: bool,
    grab: Grab,
    last: Instant,
    looked: Instant,
    /// When its memory was written down last.
    kept: Instant,
    /// Since when Smooth has been gone.
    alone: Option<Instant>,
    /// Which way the thread of the yarn lies.
    pull: f32,
    /// The cat says goodbye. Then the program ends, or waits for the next Smooth.
    leaving: Option<Instant>,
    watch: Watch,
    /// No cat, only somebody who looks for Smooth.
    away: bool,
    ends: bool,
    quit: bool,
}

impl App {
    fn new(plugin: bool) -> Result<App> {
        let studio = Studio::new()?;
        let cfg = Config::load();
        let mut world = sys::look();
        let mut bed = Bed::new(&studio, CAT)?;
        bed.expect();
        let h = habits(&cfg, &world);
        bed.look(&mut world, &h, cfg.nest);
        let mut cat = Cat::new(&world, &habits(&cfg, &world), seed());
        cat.mind = config::mind().unwrap_or_else(|| Mind::born(seed()));
        let host = unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, HOST, w!("Purrch"), WS_POPUP, 0, 0, 0, 0, None, None, None, None)? };
        let yarn = Layer::new(&studio, CAT, w!("Yarn"))?;
        let mut visitor = Layer::new(&studio, CAT, w!("Visitor"))?;
        visitor.let_through(true);
        let now = Instant::now();
        let mut a = App {
            layer: Layer::new(&studio, CAT, w!("Purrch"))?,
            menu: Menu::new(&studio, ROOM)?,
            faces: Faces::new(&studio, ROOM)?,
            toybox: Toybox::new(&studio, ROOM)?,
            bed,
            icons: Reader::new(),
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
            kept: now,
            alone: None,
            pull: 1.0,
            leaving: None,
            watch: Watch::default(),
            away: false,
            ends: false,
            quit: false,
        };
        a.icon(!plugin);
        if !plugin && std::env::var_os("PURRCH_HOME").is_none() {
            // From the first day on it comes with Windows, until you say no. Then it stays that way.
            sys::settle(!a.cfg.met);
        }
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
    /// Out it comes again.
    fn appear(&mut self) {
        self.away = false;
        self.bed.expect();
        self.look();
        let h = self.habits();
        // It has been away, and it is the same cat.
        let mut mind = std::mem::take(&mut self.cat.mind);
        mind.away(self.kept.elapsed().as_secs_f32());
        self.cat = Cat::new(&self.world, &h, seed());
        self.cat.mind = mind;
        self.kept = Instant::now();
        self.cat.enter(&self.world, &h);
    }
    fn open(&mut self) {
        self.watch.asked = true;
        if self.leaving.take().is_some() {
            self.cat.stay();
        }
        if self.away {
            self.appear();
        }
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
    fn remember(&mut self) {
        self.kept = Instant::now();
        config::keep_mind(&self.cat.mind);
    }
    /// The cat goes, and the program too if it `ends`.
    fn farewell(&mut self, ends: bool) {
        self.ends = ends;
        if self.away {
            self.quit |= ends;
            return;
        }
        if self.leaving.is_some() {
            return;
        }
        self.faces.close();
        self.toybox.close();
        self.close();
        let h = self.habits();
        self.cat.leave(&self.world, &h);
        self.remember();
        self.leaving = Some(Instant::now());
    }
    /// The room, as long as it stays, and the cat with what floats above it: the card with all it can do keeps clear of them.
    fn around(&self) -> faces::Around {
        let (c, s) = (&self.cat, self.habits().s);
        (self.room.as_ref().filter(|r| !r.closing()).map(|r| r.area()), (c.x - 60.0 * s, c.y - 135.0 * s, c.x + 60.0 * s, c.y))
    }
    /// All it can do, to choose from. Asked for again it goes.
    fn choose(&mut self) {
        if self.faces.is_open() {
            return self.faces.close();
        }
        if self.away {
            self.watch.asked = true;
            self.appear();
        }
        self.toybox.close();
        self.faces.open(&self.world, self.around());
    }
    /// The toy box. Asked for again it closes.
    fn toys(&mut self) {
        if self.toybox.is_open() {
            return self.toybox.close();
        }
        if self.away {
            self.watch.asked = true;
            self.appear();
        }
        self.faces.close();
        self.toybox.open(&self.world, self.around());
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

    fn event(&mut self, e: Ev) {
        let room = |a: &App, h: isize| a.room.as_ref().is_some_and(|r| r.mine(h));
        match e {
            Ev::Down(h) if self.menu.mine(h) => {
                if let Some(p) = self.menu.press() {
                    self.command(p);
                }
            }
            Ev::Down(h) if self.faces.mine(h) => {
                if let Some(p) = self.faces.press() {
                    self.show(p);
                }
            }
            Ev::Down(h) if self.toybox.mine(h) => {
                if let Some(p) = self.toybox.press() {
                    self.unpack(p);
                }
            }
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
                    Grab::None => return,
                }
                unsafe {
                    let _ = ReleaseCapture();
                }
            }
            Ev::Wheel(h, much) => {
                if h == self.layer.hwnd.0 as isize && !self.away {
                    let h = self.habits();
                    self.cat.brush(much, &h);
                }
            }
            Ev::Menu(h) => {
                if self.away {
                    self.world = sys::look();
                }
                let p = sys::pointer();
                let (x, y, gap) = (p.0 as f32, p.1 as f32, 12.0 * self.world.k);
                let s = self.habits().s;
                // Over the head of the cat, or where you clicked.
                let (x, above, below) = if h == self.layer.hwnd.0 as isize { (self.cat.x, self.cat.y - 88.0 * s, self.cat.y + gap) } else { (x, y - gap, y + gap) };
                let now = Now {
                    toy: self.cat.ball.is_some(),
                    out: !self.away && self.cat.out(&self.world, &self.habits()),
                    asleep: !self.away && !self.cat.awake(),
                    room: self.room.as_ref().is_some_and(|r| !r.closing()),
                    vi: room::vi(&self.cfg),
                };
                self.menu.open(now, self.cfg.who(), &self.world, x, above, below);
            }
            Ev::Move(h, x, y) if self.menu.mine(h) => {
                let hand = self.menu.mouse(x, y);
                unsafe {
                    SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                }
            }
            Ev::Move(h, x, y) if self.faces.mine(h) => {
                let hand = self.faces.mouse(x, y);
                unsafe {
                    SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                }
            }
            Ev::Move(h, x, y) if self.toybox.mine(h) => {
                let hand = self.toybox.mouse(x, y);
                unsafe {
                    SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                }
            }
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
                self.menu.leave();
                self.faces.leave();
                self.toybox.leave();
                if let Some(r) = &mut self.room {
                    r.leave();
                }
            }
            Ev::Key(k) if self.menu.is_open() => {
                if let Some(p) = self.menu.key(VIRTUAL_KEY(k)) {
                    self.command(p);
                }
            }
            Ev::Key(k) if self.faces.listens() => {
                if let Some(p) = self.faces.key(VIRTUAL_KEY(k)) {
                    self.show(p);
                }
            }
            Ev::Key(k) if self.toybox.listens() => {
                if let Some(p) = self.toybox.key(VIRTUAL_KEY(k)) {
                    self.unpack(p);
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
            Ev::Call(SLEEP | VISIT | STROLL | HIDE) if self.away => {}
            Ev::Call(SLEEP) => self.cat.lull(),
            Ev::Call(VISIT) => self.cat.invite(&self.world, &self.habits(), sys::night()),
            Ev::Call(STROLL) => self.cat.stroll_below(&self.world),
            Ev::Call(HIDE) => {
                self.look();
                self.cat.hide(&self.world, true);
            }
            Ev::Call(FACES) => self.choose(),
            Ev::Call(TOYS) => self.toys(),
            Ev::Call(QUIT) => self.quit = true,
            Ev::Call(_) => {}
        }
    }
    fn show(&mut self, p: faces::Pick) {
        match p {
            faces::Pick::Show(a) => self.cat.perform(a, &self.world),
            faces::Pick::Close => self.faces.close(),
            faces::Pick::Tab(_) => {}
        }
    }
    fn unpack(&mut self, p: toybox::Pick) {
        if let toybox::Pick::Take(t) = p {
            self.take(t);
            if self.cat.ball.is_none() {
                // Put back. Maybe you want another one.
                return;
            }
        }
        // The game needs the place.
        self.toybox.close();
    }
    fn change(&mut self, d: Do) {
        let c = &mut self.cfg;
        match d {
            Do::Breed(b) if b == c.breed => return,
            // In the coat it is known for.
            Do::Breed(b) => (c.breed, c.coat) = (b, 0),
            Do::Coat(n) if n == c.coat => return,
            Do::Coat(n) => c.coat = n,
            Do::Size(s) => c.size = s,
            Do::Right(r) => c.right = r,
            Do::Mood(m) => c.mood = m,
            Do::Hunts(h) => c.hunts = h,
            Do::Guests(g) => {
                c.guests = g;
                if let Some(v) = self.cat.guest.as_mut().filter(|_| !g) {
                    v.flee(self.cat.x);
                }
                if let Some(i) = self.cat.ware.as_mut().filter(|_| !g) {
                    i.off = true;
                }
            }
            Do::Nest(n) => c.nest = n,
            Do::Hides(n) => c.hides = n,
            Do::Follow(f) => {
                c.follow = f;
                // You are playing with it right now.
                self.watch.asked = true;
            }
            Do::Lang(l) => c.lang = Some(l),
            Do::Close => return self.close(),
            Do::Faces => return self.choose(),
            Do::Toys => return self.toys(),
            Do::Come(x, y) => {
                let h = self.habits();
                return self.cat.come(x, y, &self.world, &h);
            }
            Do::Take(t) => return self.take(t),
            _ => return,
        }
        self.cfg.save();
        let h = self.habits();
        match d {
            // A new cat introduces itself.
            Do::Breed(_) | Do::Coat(_) => self.cat.dress(),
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
        let (k, h) = (self.world.k, self.habits());
        let p = sys::pointer();
        match (t, self.room.as_ref().filter(|r| r.stands())) {
            _ if t.led() => self.cat.give(t, (p.0 as f32, p.1 as f32), (0.0, 0.0)),
            // Nobody throws that. It is just there, all of a sudden.
            (Toy::Cucumber, _) => self.cat.surprise(&self.world, &h),
            (_, Some(r)) => self.cat.give(t, r.chest(), (-230.0 * k, -330.0 * k)),
            _ => self.cat.toss(t, &self.world, &h),
        }
    }
    fn command(&mut self, p: Pick) {
        if self.away && p != Pick::Quit {
            // It is wanted, Smooth or not.
            self.watch.asked = true;
            self.appear();
        }
        let h = self.habits();
        match p {
            Pick::Turn(n) => self.change(Do::Breed((self.cfg.breed + n) % BREEDS.len())),
            Pick::Coat(n) => self.change(Do::Coat(n)),
            Pick::Breeds | Pick::Settings => {
                self.open();
                if let Some(r) = &mut self.room {
                    r.tab = Some(if p == Pick::Settings { Tab::Settings } else { Tab::Breeds });
                    r.touched();
                }
            }
            Pick::Faces => self.choose(),
            Pick::Toys => self.toys(),
            Pick::PutAway => self.cat.ball = None,
            Pick::Yarn if self.room.is_some() => self.take(Toy::Yarn),
            Pick::Yarn => self.cat.toss(Toy::Yarn, &self.world, &h),
            Pick::Guest => self.cat.invite(&self.world, &h, sys::night()),
            Pick::Out => self.cat.go_out(),
            Pick::Home => self.cat.come_home(&self.world, &h),
            Pick::Nap => self.cat.nap(&self.world, &h),
            Pick::Wake => self.cat.poke(),
            Pick::Room => self.open(),
            Pick::Shut => self.close(),
            Pick::Quit => self.farewell(true),
        }
    }

    /// Let time go by up to now, and paint.
    fn frame(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.25);
        let since = (now - self.last).as_secs_f32();
        self.last = now;
        if self.world.covered && !self.away {
            self.menu.close();
            self.faces.close();
            self.toybox.close();
        }
        self.menu.frame(since, self.cfg.who());
        if self.away {
            // Only a bar that can be seen is worth coming for.
            if self.watch.step(sys::smooth().is_some() && sys::bar_window().is_some(), false, since) == Say::Come {
                self.appear();
            }
            return;
        }
        let p = sys::pointer();
        if let Grab::Cat(x, y, _) = self.grab {
            if (p.0 - x).abs() + (p.1 - y).abs() > (6.0 * self.world.k) as i32 {
                self.grab = Grab::Carry;
                self.cat.grab();
            }
        }
        let every = if self.cat.pace() > 30.0 { 100 } else { 400 };
        if now - self.looked > Duration::from_millis(every) {
            let since = (now - self.looked).as_secs_f32();
            self.looked = now;
            self.look();
            self.cat.mind.hour = sys::hour();
            if self.kept.elapsed() > Duration::from_secs(120) {
                self.remember();
            }
            if self.cfg.follow && !self.plugin && self.watch.step(sys::smooth().is_some(), true, since) == Say::Go {
                self.farewell(false);
            }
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
            self.bed.hide();
            if let Some(r) = &mut self.room {
                r.hide();
            }
        } else {
            self.live_in(dt);
            self.bed.frame(dt, self.cat.x, &mut self.world);
            let s = Sense { pointer: (p.0 as f32, p.1 as f32), idle: sys::idle(), night: sys::night() };
            // It does not walk away from under its menu.
            self.cat.still = self.menu.is_open();
            // Small steps, however long it has been.
            let n = (dt * 60.0).ceil().max(1.0);
            for _ in 0..n as u32 {
                self.cat.step(dt / n, &self.world, &h, &s);
            }
            self.faces.frame(since, &self.world, self.around(), self.cfg.who(), self.cat.act, room::vi(&self.cfg));
            self.toybox.frame(since, &self.world, self.around(), self.cat.ball.map(|b| b.kind), room::vi(&self.cfg));
            for e in self.cat.events.drain(..) {
                match e {
                    Event::Touch(x, y, hard) => {
                        if !self.bed.touch(&self.world, x, hard) {
                            sys::touch(x, y, hard);
                        }
                    }
                    Event::Paw(x, y, way, force) => {
                        if let Some(r) = &mut self.room {
                            r.paw(x, y, way, force, 12.0 * h.s + 4.0 * self.world.k);
                        }
                    }
                    Event::Thud(x, y, force) => {
                        if let Some(r) = &mut self.room {
                            r.thud(x, y, force);
                        }
                    }
                }
            }
            // In front of the bar it is never in the way: clicks go through, and it fades where your hand is.
            let low = self.cat.low() && !self.cat.held();
            self.layer.let_through(low);
            let near = (p.0 as f32 - self.cat.x).abs() < 70.0 * h.s && (p.1 as f32) > self.cat.y - 110.0 * h.s;
            // Behind an icon it is not in front of anything.
            let to = if low && near && self.cat.veil().is_none_or(|v| v.line.is_none()) { 0.28 } else { 1.0 };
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
            self.leaving = None;
            if self.ends {
                self.quit = true;
            } else {
                self.away = true;
                self.room = None;
                self.under();
                self.layer.hide();
                self.yarn.hide();
                self.visitor.hide();
                self.bed.away();
            }
        }
    }
    /// The room, and what changes for the cat with it.
    fn live_in(&mut self, dt: f32) {
        let Some(r) = &mut self.room else { return };
        let stood = r.stands();
        if let Some(b) = self.cat.ball.filter(|b| !b.kind.led() && b.vx.hypot(b.vy) > 150.0 * self.world.k) {
            // A toy that flies through the room hits what stands in its way.
            r.paw(b.x, b.y, b.vx.signum(), (b.vx.hypot(b.vy) / self.world.k / 700.0).min(1.0), b.radius() * self.cfg.size as f32 / 100.0 * self.world.k);
        }
        r.frame(dt, &self.cfg, self.cat.ball.map(|b| b.kind), (self.faces.is_open(), self.toybox.is_open()));
        let s = habits(&self.cfg, &self.world);
        for (x, y, crash) in r.news() {
            self.cat.hear(x, y, crash, &s);
        }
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
        // The playroom has a cushion of its own.
        let wanted = self.cfg.nest && self.room.as_ref().is_none_or(|r| !r.stands());
        let h = self.habits();
        self.bed.look(&mut self.world, &h, wanted);
        if let Some(r) = &mut self.room {
            if !r.fits(&self.world) {
                r.settle(&self.world, &self.cfg);
            }
            r.furnish(&mut self.world);
        }
        self.see_icons();
        self.under();
        if sys::below_bar(self.layer.hwnd) {
            self.bed.raise();
            self.yarn.raise();
            self.visitor.raise();
            self.layer.raise();
            if let Some(r) = &self.room {
                r.raise();
            }
            self.faces.raise();
            self.toybox.raise();
            self.menu.raise();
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
    /// Where the cat can hide. Nobody asks for it in vain.
    fn see_icons(&mut self) {
        let want = if !self.cfg.hides || self.away || self.world.covered || self.world.room().is_some() || (self.world.islands.is_empty() && self.world.base - self.world.floor < 1.0) {
            Want::Nothing
        } else if self.cat.lurks() {
            Want::Often
        } else {
            Want::Seldom
        };
        let s = self.habits().s;
        let round = |x: f32, y: f32| RECT { left: (x - 80.0 * s) as i32, top: (y - 130.0 * s) as i32, right: (x + 80.0 * s) as i32, bottom: (y + 20.0 * s) as i32 };
        let mut busy = vec![round(self.cat.x, self.cat.y)];
        busy.extend(self.cat.ball.map(|b| round(b.x, b.y + 40.0 * s)));
        busy.extend(self.cat.guest.as_ref().map(|g| round(g.x, g.y + 40.0 * s)));
        self.world.icons = self.icons.ask(want, busy);
        // Only those at the lower end of this screen, with an island or the taskbar behind them.
        let w = &self.world;
        let within = |i: &crate::icons::Icon, x0: f32, x1: f32, top: f32| i.x0 >= x0 && i.x1 <= x1 && i.top >= top && i.bottom <= w.bottom;
        let on = |i: &crate::icons::Icon| w.islands.iter().any(|l| within(i, l.x0, l.x1, l.top)) || within(i, w.left, w.right, w.floor);
        let all: Vec<_> = w.icons.iter().filter(|i| on(i)).cloned().collect();
        self.world.icons = all;
    }
    fn paint(&mut self, h: &Habits) {
        let vi = room::vi(&self.cfg);
        let c = &self.cat;
        let s = h.s;
        let look = Look { breed: breed::of(self.cfg.who()), pose: c.picture(), t: c.clock, face: c.face, spin: 0.0, shadow: c.shadow(&self.world, h), behind: c.behind(), keep: false };
        // The paws are at this point of the window.
        // What floats around it stays readable when the cat is small.
        let more = (0.92 * self.world.k / s).max(1.0);
        let (ax, ay) = (60.0 * s + 52.0 * s * more, 100.0 * s + 48.0 * s * more);
        let (x, y) = ((c.x - ax).floor(), (c.y - ay).floor());
        let (fx, fy) = (c.x - ax - x, c.y - ay - y);
        let _ = self.layer.show(x as i32, y as i32, (ax * 2.0) as i32 + 1, (ay + 20.0 * s) as i32 + 1, |pen| {
            pen.at(ax + fx, ay + fy, s, |pen| {
                match c.veil().filter(|_| h.hides) {
                    Some(_) if c.gone() => {}
                    Some(v) => cat::paint_cut(pen, &look, Some(&|k| v.cut(&self.world.icons, x as i32 + k.x, y as i32 + k.y, k.w, k.h, &mut k.dots))),
                    None => cat::paint(pen, &look),
                }
                for m in &c.motes {
                    cat::bit(pen, m.kind, ((m.x - c.x) / s, (m.y - c.y) / s), m.size * more.sqrt(), m.part());
                }
                if let Some((w, age)) = c.says.filter(|s| s.1 > 0.0) {
                    let (x, y) = cat::crown(&look);
                    // Behind an icon only the word comes out.
                    let y = c.veil().and_then(|v| v.line).map_or(y, |l| y.min((l - c.y) / s));
                    let grown = (age * 9.0).min(1.0).min((1.5 - age) * 9.0);
                    pen.at(x + 4.0, y - 2.0, more, |pen| cat::bubble(pen, (0.0, 0.0), if vi { WORDS[w].1 } else { WORDS[w].0 }, grown));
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
            None => match &c.ware {
                Some(i) => {
                    let (w, up) = (90f32.max(38.0 * more), 70.0 + 34.0 * more);
                    let (x, y) = ((i.x - w * s).floor(), (i.y - up * s).floor());
                    self.visitor.solid = i.there.clamp(0.0, 1.0);
                    let _ = self.visitor.show(x as i32, y as i32, (w * 2.0 * s) as i32 + 1, ((up + 30.0) * s) as i32 + 1, |pen| {
                        pen.at(i.x - x, i.y - y, s, |pen| {
                            ware::paint(pen, i);
                            if i.stage == ware::Stage::Broken && i.age < 1.3 {
                                let grown = (i.age * 9.0).min(1.0).min((1.3 - i.age) * 9.0);
                                pen.at(0.0, -34.0, more, |pen| cat::bubble(pen, (0.0, 0.0), if vi { "XOẢNG!" } else { "CRASH!" }, grown));
                            }
                        })
                    });
                }
                None => self.visitor.hide(),
            },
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
        let t = if b.kind == Toy::Mouse { b.works.key } else { c.clock };
        let how = Play { t, roll: b.roll, turn: b.works.turn, face: self.pull, shadow: (1.0 - high / (4.0 * r)).clamp(0.0, 1.0) };
        let hand = sys::pointer();
        let hand = ((hand.0 as f32 - b.x) / s, (hand.1 as f32 - b.y) / s);
        // Everything around it that has to be painted, in units of the cat.
        let (mut x0, mut y0, mut x1, mut y1) = (-46.0f32, -34.0f32, 46.0f32, 30.0f32);
        if b.kind == Toy::Feather {
            (x0, y0, x1, y1) = (x0.min(hand.0 - 12.0), y0.min(hand.1 - 12.0), x1.max(hand.0 + 58.0), y1.max(hand.1 + 42.0));
        }
        let (x, y) = ((b.x + x0 * s).floor(), (b.y + y0 * s).floor());
        self.yarn.solid = b.there();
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
        let pace = if self.menu.is_open() {
            if self.menu.moving() {
                60.0
            } else {
                30f32.max(self.cat.pace())
            }
        } else if self.faces.is_open() || self.toybox.is_open() {
            if self.faces.is_open() && self.faces.moving() || self.toybox.is_open() && self.toybox.moving() {
                60.0
            } else {
                30f32.max(self.cat.pace())
            }
        } else if self.away {
            1.0
        } else if self.grab != Grab::None {
            60.0
        } else if self.world.covered {
            3.0
        } else {
            self.cat.pace()
        };
        let pace = if self.bed.moving() && !self.away && !self.world.covered { 60.0 } else { pace };
        let pace = match &self.room {
            Some(r) if !self.world.covered => pace.max(if r.busy() { 60.0 } else { 20.0 }),
            _ => pace,
        };
        Duration::from_secs_f32(1.0 / pace).saturating_sub(self.last.elapsed())
    }
}
fn seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64)
}
fn habits(c: &Config, w: &World) -> Habits {
    Habits { s: c.size as f32 * w.k / 100.0, home_right: c.right, mood: c.mood, hunts: c.hunts, kind: crate::skits::habits(c.who()), guests: c.guests, hides: c.hides }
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
        } else if app.cfg.follow && !plugin && app.room.is_none() && sys::smooth().is_none() {
            app.away = true;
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
                APP.with_borrow_mut(|a| {
                    if let Some(a) = a {
                        a.event(e);
                    }
                });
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
            // While it was away nothing new happened to it.
            if !a.away {
                a.remember();
            }
            a.icon(false);
        }
        Ok(())
    }
}
