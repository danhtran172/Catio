//! The program: one thread that lets the cat live, paints it, and listens to the mouse.
use crate::decor::Decor;
use crate::body::Body;
use crate::breed;
use crate::card::{self, Card};
use crate::cat::{self, Look};
use crate::clock::{ADULT, WEANED};
use crate::coin::{self, Coins};
use crate::config::{self, Config};
use crate::diary::{tall, Diary};
use crate::faces::{self, Faces};
use crate::gift::{self, Came};
use crate::guests::{self, Kind};
use crate::guide::{Guide, Lessons, Show, Sight, Step, STOPS};
use crate::heap::Heap;
use crate::icons::{Reader, Want};
use crate::kitchen::{Held, Hit, Kitchen};
use crate::layer::Layer;
use crate::life::{Cat, Event, Fill, Habits, Sense};
use crate::mind::Mind;
use crate::nest::Bed;
use crate::notice;
use crate::park::{self, Park};
use crate::paw::Paw;
use crate::pen::Studio;
use crate::prefs::Prefs;
use crate::purse::{self, Purse};
use crate::room::{self, Do, Room};
use crate::sys;
use crate::tip::{Hint, Tip};
use crate::shop::{self, Shop, Ware};
use crate::toybox::{self, Toybox};
use crate::toys::{self, Play, Toy};
use crate::update::{self, Rounds, State};
use crate::ware;
use crate::will::Wish;
use crate::words::said;
use crate::world::World;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime};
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
    Letter(u16),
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
pub const CARE: usize = 10;
pub const PARK: usize = 11;

const TRAY: u32 = WM_APP + 1;
/// A cat to try things out with does not get in the way of yours, nor yours in its way.
fn host() -> PCWSTR {
    if config::testing() { w!("CatioTest") } else { w!("CatioHost") }
}
const CAT: PCWSTR = w!("CatioCat");
const ROOM: PCWSTR = w!("CatioRoom");

thread_local! {
    static QUEUE: RefCell<VecDeque<Ev>> = const { RefCell::new(VecDeque::new()) };
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// The window of the room, and what it stays directly below.
    static ROOM_IS: Cell<(isize, isize)> = const { Cell::new((0, 0)) };
}
fn push(e: Ev) {
    QUEUE.with_borrow_mut(|q| q.push_back(e));
}
fn call_message() -> u32 {
    unsafe { RegisterWindowMessageW(w!("CatioCall")) }
}
pub fn running() -> bool {
    unsafe { FindWindowW(host(), None).is_ok() }
}
/// Ask the running copy for something. `false` if there is none.
pub fn call(what: usize) -> bool {
    ask(host(), call_message(), what)
}
fn ask(host: PCWSTR, message: u32, what: usize) -> bool {
    unsafe {
        let Ok(h) = FindWindowW(host, None) else { return false };
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let _ = AllowSetForegroundWindow(pid);
        let sent = PostMessageW(Some(h), message, WPARAM(what), LPARAM(0)).is_ok();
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
            WM_MOUSEWHEEL => push(Ev::Wheel(h.0 as isize, (w.0 >> 16) as u16 as i16 as f32 / 120.0)),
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
            // Held down, these two count once.
            WM_KEYDOWN if room && l.0 >> 30 & 1 == 1 && [VK_SPACE.0, VK_RETURN.0].contains(&(w.0 as u16)) => {}
            WM_KEYDOWN if room => push(Ev::Key(w.0 as u16)),
            WM_CHAR if room => push(Ev::Letter(w.0 as u16)),
            WM_CLOSE if room => push(Ev::Key(VK_ESCAPE.0)),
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
                // The word about a new version. It is on the card of the settings.
                NIN_BALLOONUSERCLICK => push(Ev::Call(SETTINGS)),
                WM_RBUTTONUP => push(Ev::Menu(0)),
                WM_LBUTTONUP => push(Ev::Menu(0)),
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
    /// Where and when it was taken, and whether it went anywhere since. If not, that was a click.
    Ball { from: (i32, i32), at: Instant, moved: bool },
    Paw,
    /// The bar at the side of the expressions.
    Bar,
}

/// Held for longer than that, a toy was not clicked.
const CLICK: Duration = Duration::from_millis(400);
/// How far around the pointer a toy on the end of your hand takes the click, in units of the cat.
const GRIP: f32 = 24.0;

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
    faces: Faces,
    toybox: Toybox,
    shop: Shop,
    /// The room as it is, or as it was when it was last there.
    decor: Decor,
    bed: Bed,
    icons: Reader,
    paw: Paw,
    coins: Coins,
    heap: Heap,
    purse: Purse,
    card: Card,
    park: Park,
    /// The cat is in the park, and only the paw is here.
    out: bool,
    tip: Tip,
    guide: Guide,
    notice: notice::Card,
    kitchen: Kitchen,
    /// This side of the card is to come up as soon as the paw has its place.
    greets: Option<card::Kind>,
    /// You have put the cats to choose from aside. The paw brings them back.
    folded: bool,
    began: Instant,
    /// Smooth started it, and it ends with Smooth.
    plugin: bool,
    tray: bool,
    grab: Grab,
    /// The card of the cat was open when the button went down.
    was: bool,
    last: Instant,
    /// The same by the clock on the wall, which goes no faster for somebody who makes time fly in here.
    wall: SystemTime,
    looked: Instant,
    /// When its memory was written down last.
    kept: Instant,
    /// Since when Smooth has been gone.
    alone: Option<Instant>,
    /// Which way the thread of the yarn lies.
    pull: f32,
    /// The cat says goodbye. Then the program ends, or waits until it is back from the park.
    leaving: Option<Instant>,
    rounds: Rounds,
    /// It is old enough for what one can cook, as far as anybody has noticed.
    cooks: bool,
    /// No cat here: it is in the park.
    away: bool,
    ends: bool,
    quit: bool,
}

impl App {
    fn new(plugin: bool) -> Result<App> {
        let studio = Studio::new()?;
        let mut cfg = Config::load();
        let mut world = sys::look();
        let mut bed = Bed::new(&studio, CAT)?;
        bed.expect();
        let (known, care, shown) = (config::mind(), config::care(), config::lessons());
        // Whoever comes to you now is a kitten. One that was here before is as old as it is.
        let comes = known.is_none() && care.is_empty();
        let diary = if comes { Diary::newborn() } else { Diary::of(&care) };
        let h = habits(&cfg, &world, diary.young());
        bed.look(&mut world, &h, cfg.nest);
        let mut cat = Cat::new(&world, &habits(&cfg, &world, diary.young()), seed());
        if comes {
            (cat.needs, cat.diary) = (Body::new_here(), diary);
        }
        cat.mind = known.unwrap_or_else(|| Mind::born(seed()));
        cat.read_care(&care);
        if cfg.care {
            cat.mind.dawn(sys::today());
        }
        cat.spare(!cfg.care);
        cat.diary.dawn(sys::today());
        cat.diary.since(cat.mind.days);
        let mut kitchen = Kitchen::new(&studio, CAT)?;
        kitchen.read(&care);
        let mut decor = Decor::load();
        let mut purse = config::purse(&cfg.wear, &decor, cat.diary.with_you);
        // What it wears and is not yours, somebody has only written there.
        let had = (cfg.wear, decor);
        purse.off(&mut cfg.wear, &mut decor);
        if purse.caught() || had != (cfg.wear, decor) {
            cfg.save();
            decor.save();
        }
        // The trials of everything else have nobody to show around.
        let mut lessons = Lessons::parse(if cfg!(test) { "fed = yes\ncooked = yes\ntoured = yes" } else { &shown });
        // As long as nobody has moved in there is nothing to show either.
        if (cfg.met || plugin) && lessons.begin(cfg.care, cat.diary.months >= WEANED) {
            config::keep_lessons(&lessons.write());
        }
        let host = unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, host(), w!("Catio"), WS_POPUP, 0, 0, 0, 0, None, None, None, None)? };
        let yarn = Layer::new(&studio, CAT, w!("Yarn"))?;
        let mut visitor = Layer::new(&studio, CAT, w!("Visitor"))?;
        visitor.let_through(true);
        let now = Instant::now();
        let mut a = App {
            layer: Layer::new(&studio, CAT, w!("Catio"))?,
            faces: Faces::new(&studio, ROOM)?,
            toybox: Toybox::new(&studio, ROOM)?,
            shop: Shop::new(&studio, ROOM)?,
            decor,
            bed,
            icons: Reader::new(),
            paw: Paw::new(&studio, CAT)?,
            coins: Coins::new(&studio, CAT, &purse)?,
            heap: Heap::new(&studio, CAT)?,
            purse,
            card: Card::new(&studio, ROOM, seed())?,
            park: Park::new(&studio, ROOM)?,
            out: false,
            tip: Tip::new(&studio, CAT)?,
            guide: Guide::new(&studio, CAT, ROOM, lessons)?,
            notice: notice::Card::new(&studio, ROOM)?,
            kitchen,
            greets: None,
            folded: false,
            began: now,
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
            was: false,
            last: now,
            wall: SystemTime::now(),
            looked: now,
            kept: now,
            alone: None,
            pull: 1.0,
            leaving: None,
            rounds: Rounds::new(),
            cooks: false,
            away: false,
            ends: false,
            quit: false,
        };
        a.cooks = a.weaned();
        a.icon(!plugin);
        if !plugin && !config::testing() && std::env::var_os("CATIO_HOME").is_none() {
            // From the first day on it comes with Windows, until you say no. Then it stays that way.
            sys::settle(!a.cfg.met);
        }
        if a.chooses() {
            // In the middle of the screen you choose the cat that moves in. Before that there is none. The room stays shut until you ask for it.
            a.greets = Some(card::Kind::Breeds);
        }
        Ok(a)
    }
    /// Nobody has chosen the cat yet. Until then the cats to choose from stay where they are, and every start asks again.
    fn chooses(&self) -> bool {
        !self.cfg.met && !self.plugin
    }
    /// Another card or the park is what you are looking at.
    fn elsewhere(&self) -> bool {
        self.faces.is_open() || self.toybox.is_open() || self.shop.is_open() || self.park.is_open() || self.room.as_ref().is_some_and(|r| r.tab.is_some())
    }
    fn habits(&self) -> Habits {
        habits(&self.cfg, &self.world, self.cat.diary.young())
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
            for (to, c) in n.szTip.iter_mut().zip("Catio".encode_utf16()) {
                *to = c;
            }
            self.tray = Shell_NotifyIconW(NIM_ADD, &n).as_bool();
        }
    }
    /// Is there a new version? The icon says so once, the settings and the paw as long as it is not here.
    fn news(&mut self) {
        self.rounds.go();
        if update::state() == State::Ready {
            // The next one is already waiting for this one to end.
            self.quit = true;
        }
        if !self.tray {
            return;
        }
        let Some(v) = self.rounds.tell() else { return };
        let (title, text) = if room::vi(&self.cfg) { (format!("Có Catio {v}"), "Bấm để mở Cài đặt và cập nhật") } else { (format!("Catio {v} is here"), "Click to open the settings and update") };
        let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.host, uID: 1, uFlags: NIF_INFO, dwInfoFlags: NIIF_RESPECT_QUIET_TIME, ..Default::default() };
        n.szInfoTitle.iter_mut().zip(title.encode_utf16()).for_each(|(to, c)| *to = c);
        n.szInfo.iter_mut().zip(text.encode_utf16()).for_each(|(to, c)| *to = c);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &n);
        }
    }
    /// Out it comes again.
    fn appear(&mut self) {
        self.call_home();
        self.away = false;
        self.bed.expect();
        self.look();
        let h = self.habits();
        // It has been away, and it is the same cat.
        let was = std::mem::replace(&mut self.cat, Cat::new(&self.world, &h, seed()));
        self.cat.carry_on(was);
        self.kept = Instant::now();
        self.cat.enter(&self.world, &h);
    }
    /// It is wanted here.
    fn fetch(&mut self) {
        self.call_home();
        if self.leaving.take().is_some() {
            self.cat.stay();
        }
        if self.away {
            self.appear();
        }
    }
    /// The others in the park see it go.
    fn call_home(&mut self) {
        if std::mem::take(&mut self.out) {
            self.park.call_home(false);
        }
    }
    /// The park, to look on. Asked for again it closes.
    fn visit(&mut self, by: faces::Area) {
        if !park::OPEN {
            return;
        }
        if self.park.is_open() {
            return self.park.close();
        }
        self.faces.close();
        self.toybox.close();
        self.card.close();
        self.kitchen.release();
        self.park.open(&self.world, by);
    }
    /// Beside the paw, or where it would be.
    fn by_paw(&self) -> faces::Area {
        let w = &self.world;
        self.paw.area().unwrap_or((w.left, w.floor, w.left + 52.0 * w.k, w.bottom))
    }
    fn stroll(&mut self, p: park::Pick) {
        match p {
            park::Pick::Enter => {
                let c = &self.cat;
                self.park.enter(park::Pass { name: self.cfg.name.clone(), who: self.cfg.who(), shape: c.looks(), mop: mop(c), wear: self.cfg.on(), nature: c.mind.nature, young: c.diary.young() });
            }
            // Asked for in the last moment it has not even left.
            park::Pick::Home if self.out => self.fetch(),
            park::Pick::Home => self.park.call_home(false),
            park::Pick::Close => self.park.close(),
        }
    }
    /// Once there is a place for it in the park it goes, and without one it is here.
    fn goes_out(&mut self) {
        match (self.park.at(), self.out) {
            (park::Mine::Inside, false) if self.leaving.is_some() && self.ends => self.park.call_home(false),
            (park::Mine::Inside, false) => {
                self.out = true;
                self.farewell(false);
            }
            (park::Mine::Home, true) => self.fetch(),
            _ => {}
        }
    }
    /// This side of the card, above the paw. Who has no cat yet chooses one first.
    fn greet(&mut self, kind: card::Kind) {
        if self.out {
            // The settings need no cat, and all the rest has time until it is back.
            let by = self.by_paw();
            if kind == card::Kind::Settings {
                self.park.close();
                self.card.open(kind, &self.world, by);
            } else if !self.park.is_open() {
                self.visit(by);
            }
            return;
        }
        self.fetch();
        if self.chooses() && kind == card::Kind::Care {
            // There is no cat yet that could have a card.
            self.ask();
        } else if self.room.is_none() {
            self.greets = Some(kind);
        }
    }
    /// The cats to choose from, where you left off.
    fn ask(&mut self) {
        self.folded = false;
        if self.card.is_open() {
            self.card.raise();
        } else {
            self.greets = Some(self.card.choosing());
        }
    }
    /// Nobody lives here yet: there is the paw, and the cats to choose from.
    fn wait_for_one(&mut self, since: f32) {
        if self.looked.elapsed() > Duration::from_millis(400) {
            self.looked = Instant::now();
            self.world = sys::look();
            self.see_icons(&self.world.clone());
            if sys::below_bar(self.layer.hwnd) {
                self.raise();
            }
            self.with_smooth();
        }
        self.guide.hide();
        if self.world.covered {
            self.paw.hide();
            self.tip.hide();
            return;
        }
        self.card.stays = true;
        if !self.card.is_open() && !self.folded && self.greets.is_none() {
            // Something was in the way, and now it is not.
            self.greets = Some(self.card.choosing());
        }
        if let Some(kind) = self.greets.take() {
            self.card.open(kind, &self.world, self.by_paw());
        }
        self.card.frame(since.min(0.1), &self.world, &known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse));
        self.paw.frame(since.min(0.25), self.card.is_open(), false);
        self.tell(since);
    }
    /// The playroom, where one chooses a cat.
    fn open(&mut self) {
        self.fetch();
        self.park.close();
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
        self.put_back();
        config::keep_mind(self.cat.lasting());
        let out = self.cat.dishes[0].and_then(|d| d.untouched());
        config::keep_care(&(self.cat.write_care() + &self.kitchen.write(out)));
        config::keep_purse(&self.purse);
    }
    /// These are yours now.
    fn pick_up(&mut self, i: usize) {
        let from = self.coins.middle(i, &self.world, &self.purse);
        if let Some(p) = self.purse.pick(i) {
            self.coins.fly(from, p.n);
            self.cat.thanked();
            config::keep_purse(&self.purse);
        }
    }
    /// What the cat has found meanwhile, and what it has just put down.
    fn find(&mut self, since: f32) {
        if !self.cfg.care {
            self.cat.care.due = None;
            return;
        }
        self.purse.live(since.min(1.0), self.cat.zeal(), self.cat.deep());
        // A year ago it came. It says nothing, and brings you something.
        if self.purse.turns(self.cat.diary.birthdays()) {
            self.remember();
        }
        if let Some((x, n)) = self.cat.care.laid.take() {
            // Not under a bowl, nor where the cushion stands.
            let (w, s) = (&self.world, self.habits().s);
            let wide = w.right - w.left;
            let round = |x: f32, half: f32| ((x - half - w.left) / wide, (x + half - w.left) / wide);
            let mut taken: Vec<_> = self.cat.dishes.iter().flatten().map(|d| round(d.x, 42.0 * s)).collect();
            taken.extend(w.nest.filter(|n| n.up).map(|n| round(n.x, n.ends + 18.0 * w.k)));
            self.purse.lay((x - w.left) / wide, n, &taken);
            config::keep_purse(&self.purse);
        }
        self.cat.care.due = self.purse.due();
    }
    /// There was more than can have been found. What is not yours any more, it takes off, and it stands in the room no longer.
    fn loses(&mut self) {
        self.purse.off(&mut self.cfg.wear, &mut self.decor);
        self.cfg.save();
        self.decor.save();
        if let Some(r) = &mut self.room {
            r.decor = self.decor;
            r.touched();
            self.looked = Instant::now() - Duration::from_secs(1);
        }
        config::keep_purse(&self.purse);
    }
    /// What the codes bring that were handed in, also if nobody looks at the settings any more.
    fn unwrap_gifts(&mut self) {
        for (code, mut came) in gift::answers() {
            match came {
                Came::Bunny => {
                    self.cfg.bunny = true;
                    self.cfg.save();
                }
                Came::Coins(id, n) if self.purse.redeem(id, n) => config::keep_purse(&self.purse),
                Came::Coins(..) => came = Came::Twice,
                _ => {}
            }
            self.card.hear(&code, came);
        }
    }
    /// The cat goes, and the program too if it `ends`.
    fn farewell(&mut self, ends: bool) {
        self.ends = ends;
        if self.away || self.chooses() {
            self.quit |= ends;
            return;
        }
        if self.leaving.is_some() {
            return;
        }
        self.faces.close();
        self.toybox.close();
        if !self.out {
            self.park.close();
        }
        self.pack_up();
        self.close();
        let h = self.habits();
        self.cat.leave(&self.world, &h);
        self.remember();
        self.leaving = Some(Instant::now());
    }
    /// The room, as long as it stays, and the cat with what floats above it: the card with all it can do keeps clear of them.
    fn around(&self) -> faces::Around {
        let (c, s) = (&self.cat, self.habits().s);
        (self.room.as_ref().filter(|r| !r.closing()).map(|r| r.whole()), (c.x - 60.0 * s, c.y - 135.0 * s, c.x + 60.0 * s, c.y))
    }
    /// All it can do, to choose from. Asked for again it goes.
    fn choose(&mut self) {
        if self.faces.is_open() {
            return self.faces.close();
        }
        if self.away || self.out {
            self.fetch();
        }
        self.park.close();
        self.toybox.close();
        self.faces.open(&self.world, self.around());
    }
    /// The toy box. Asked for again it closes.
    fn toys(&mut self) {
        if self.toybox.is_open() {
            return self.toybox.close();
        }
        if self.away || self.out {
            self.fetch();
        }
        self.park.close();
        self.faces.close();
        self.toybox.open(&self.world, self.around());
    }
    /// The middle of the paw, or the corner as long as it has no place.
    fn paw_x(&self) -> f32 {
        self.paw.area().map_or(self.world.left + 26.0 * self.world.k, |a| (a.0 + a.2) / 2.0)
    }
    /// Everything for the care of it goes away.
    fn pack_up(&mut self) {
        self.card.close();
        self.kitchen.release();
    }
    /// The card of the cat. Asked for again it closes. `by` is what it stands beside. A cat in the park cannot be looked after, only looked at.
    fn care(&mut self, by: faces::Area) {
        if self.out {
            return self.visit(by);
        }
        if self.chooses() {
            // First of all somebody has to move in.
            return self.ask();
        }
        if self.card.is_cat() || self.card.just_was(card::Kind::Care) {
            return self.card.close();
        }
        self.faces.close();
        self.toybox.close();
        self.park.close();
        self.kitchen.release();
        self.card.open(card::Kind::Care, &self.world, by);
    }
    /// All about the cat, on a card beside it. Asked for again it closes.
    fn about(&mut self, by: faces::Area) {
        if self.card.is(card::Kind::Info) || self.card.just_was(card::Kind::Info) {
            return self.card.close();
        }
        self.faces.close();
        self.toybox.close();
        self.park.close();
        self.kitchen.release();
        self.card.open(card::Kind::Info, &self.world, by);
    }
    /// A click on the paw. If its card was open, that is the end of it.
    fn press_paw(&mut self) {
        if self.was {
            self.card.close();
        } else if let Some(a) = self.paw.area().filter(|_| self.paw.over()) {
            self.care(a);
        }
    }
    /// What is in the fridge, or what the stove can do: a card in place of the one it was asked for on.
    fn look_into(&mut self, kind: card::Kind) {
        self.kitchen.release();
        self.card.open(kind, &self.world, self.card.by());
        self.raise();
    }
    /// The shop, at this thing if you have asked for one.
    fn trade(&mut self, by: faces::Area, at: Option<Ware>) {
        self.faces.close();
        self.toybox.close();
        self.park.close();
        self.card.close();
        self.kitchen.release();
        self.shop.open(&self.world, by, at);
    }
    /// What the shop has to know.
    fn wares(&self) -> shop::Now {
        shop::Now {
            vi: room::vi(&self.cfg),
            who: self.cfg.who(),
            shape: self.cat.looks(),
            figure: self.cfg.figure,
            mop: mop(&self.cat),
            young: self.cat.diary.young(),
            wear: self.cfg.on(),
            coins: self.purse.coins(),
            things: self.purse.things(),
            yours: self.purse.house(),
            seized: self.purse.seized(),
            decor: self.decor,
            room: self.room.as_ref().is_some_and(|r| !r.closing()),
        }
    }
    fn deal(&mut self, p: shop::Pick) {
        use shop::Pick::*;
        match p {
            Buy(w) => {
                let paid = match w {
                    Ware::Wear(i) => self.purse.buy(i),
                    Ware::House(s, i) => self.purse.furnish(s, i),
                };
                if paid {
                    config::keep_purse(&self.purse);
                    self.shop.bought();
                    self.put_to_use(w);
                }
            }
            Use(w) => self.put_to_use(w),
            Visit => {
                self.shop.close();
                self.open();
            }
            _ => self.shop.close(),
        }
    }
    /// On the cat with it, or into the room.
    fn put_to_use(&mut self, w: Ware) {
        match w {
            Ware::Wear(i) => {
                self.cfg.wear.wear(crate::dress::slot(i), Some(i));
                self.cfg.save();
            }
            Ware::House(s, i) => {
                self.decor.put(s, Some(i));
                self.decor.save();
                if let Some(r) = &mut self.room {
                    r.decor = self.decor;
                    r.touched();
                    // The cat has to know where it can go now.
                    self.looked = Instant::now() - Duration::from_secs(1);
                }
            }
        }
    }
    fn tend(&mut self, p: card::Pick) {
        use card::Pick::*;
        if self.guide.tried(p) {
            self.learned();
        }
        let at = sys::pointer();
        let at = (at.0 as f32, at.1 as f32);
        if self.away && !matches!(p, Close | Quit | Park) && !(self.out && matches!(p, Set(_) | Figure(_))) {
            self.appear();
        }
        if self.chooses() && matches!(p, Fold | Close) {
            // Nobody has been chosen by that. The next start asks again, and until then the paw does.
            self.folded = true;
            self.quit |= p == Close;
            return self.card.close();
        }
        match p {
            // First it has to be yours, and that is a click of its own.
            Cook(f) if !self.purse.dishes()[f as usize] => {
                if self.purse.learn(f) {
                    config::keep_purse(&self.purse);
                }
                return;
            }
            Cook(f) => {
                if self.kitchen.goes.take(f) {
                    self.card.cook(f, self.kitchen.craft.hard(f), self.purse.baked(), self.guide.lessons.teaches(), &self.world);
                }
                return;
            }
            Set(i) => return self.change(Prefs::of(&self.cfg).to(i)),
            Figure(f) => return self.change(Do::Figure(f)),
            Adopt => return self.adopt(),
            // One sees at once what it looks like, on the card and on the bar.
            Wear(slot, what) => {
                self.cfg.wear.wear(slot, what);
                return self.cfg.save();
            }
            // What you paid for, it puts on.
            Buy => {
                if let Some(i) = self.card.buys().filter(|i| self.purse.buy(*i)) {
                    config::keep_purse(&self.purse);
                    self.card.bought(i);
                    self.cfg.wear.wear(crate::dress::slot(i), Some(i));
                    self.cfg.save();
                }
                return;
            }
            Dye(i) => return self.card.dye(i, &known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse)),
            _ => self.card.close(),
        }
        match p {
            Fridge => self.look_into(card::fridge(self.cat.diary.months)),
            Stove => self.look_into(card::stove(self.cat.diary.months)),
            Water => self.kitchen.grasp(Held::Bowl(Fill::Water), at),
            Comb => self.kitchen.grasp(Held::Comb, at),
            Toys => self.toys(),
            Faces => self.choose(),
            Park => self.visit(self.card.by()),
            Guest => self.cat.invite(&self.world, &self.habits(), sys::night()),
            Home => self.cat.come_home(&self.world, &self.habits()),
            Nap if !self.cat.awake() && !self.cat.deep() => self.cat.poke(),
            Nap => self.cat.nap(&self.world, &self.habits()),
            Deep if self.cat.lulled => self.cat.poke(),
            Deep => self.cat.lull(),
            Settings => self.card.open(card::Kind::Settings, &self.world, self.card.by()),
            Dress => self.card.open(card::Kind::Dress, &self.world, self.card.by()),
            Purse => self.trade(self.card.by(), None),
            // Asked for again it goes.
            Room if self.room.as_ref().is_some_and(|r| !r.closing()) => self.close(),
            Room => self.open(),
            Quit => self.farewell(true),
            Serve(f) => {
                if self.kitchen.pantry.take(f) {
                    self.kitchen.grasp(Held::Bowl(Fill::Food(f)), at);
                    self.cat.smell(f);
                }
            }
            _ => {}
        }
    }
    /// The bowl in your hand goes down where the pointer is.
    fn put_down(&mut self) {
        let p = sys::pointer();
        let s = self.habits().s;
        if let Some((fill, x)) = self.kitchen.put((p.0 as f32, p.1 as f32), &self.world, s) {
            self.cat.clear((fill == Fill::Water) as usize);
            self.cat.serve(fill, x);
            if fill != Fill::Water && self.guide.lessons.served() {
                self.learned();
            }
        }
    }
    /// What the cat did not want is in the fridge again.
    fn put_back(&mut self) {
        for f in self.cat.care.back.drain(..) {
            self.kitchen.pantry.put(f, 1);
        }
    }
    /// Whoever has seen it need not see it again.
    fn learned(&self) {
        config::keep_lessons(&self.guide.lessons.write());
    }
    fn weaned(&self) -> bool {
        self.cat.diary.months >= WEANED
    }
    /// What the guide points at now, if you are not busy with anything else.
    fn lesson(&mut self) -> Option<Show> {
        // The card turns over by itself, and a right click on the cat gets there as well.
        if self.card.is(card::Kind::Info) && self.guide.tried(card::Pick::Info) {
            self.learned();
        }
        if self.elsewhere() || self.chooses() || self.out || self.leaving.is_some() || self.greets.is_some() || !matches!(self.grab, Grab::None | Grab::Paw) {
            return None;
        }
        let grown = self.weaned();
        let now = known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse);
        let (side, first) = (self.card.side(), self.card.first(&now));
        let hand = self.kitchen.held().is_some();
        // A kitten never has to go without.
        let food = !grown || self.kitchen.pantry.all() > 0;
        let sight = Sight { care: self.cfg.care, grown, food, dish: first.is_some(), side, hand };
        let card = Some(self.card.whole());
        let step = self.guide.lessons.step(&sight)?;
        let (at, card, of) = match step {
            Step::Paw(_) => (self.paw.area()?, None, None),
            Step::Fridge => (self.card.place(&[card::Pick::Fridge])?, card, None),
            Step::Stove => (self.card.place(&[card::Pick::Stove])?, card, None),
            Step::Food | Step::Dish => (first?, card, None),
            Step::Game => (self.card.place(&[card::Pick::Push])?, card, None),
            Step::Stop(_) => {
                // Who does not look after the cat has fewer of them.
                let all = STOPS.map(|p| self.card.place(p.0));
                all[0].or(all[1])?;
                let Step::Stop(from) = step else { return None };
                let Some(i) = (from..STOPS.len()).find(|i| all[*i].is_some()) else {
                    self.guide.lessons.next(STOPS.len());
                    self.learned();
                    return None;
                };
                let count = |n: usize| all[..n].iter().flatten().count();
                return Some(Show { step: Step::Stop(i), at: all[i]?, card, of: Some((count(i + 1), count(STOPS.len()))) });
            }
        };
        Some(Show { step, at, card, of })
    }
    /// Is the pointer on the cat?
    fn on_cat(&self, p: (i32, i32)) -> bool {
        let (c, s) = (&self.cat, self.habits().s);
        !c.outside() && (p.0 as f32 - c.x).abs() < 48.0 * s && (-96.0 * s..8.0 * s).contains(&(p.1 as f32 - c.y))
    }
    /// A toy is on the end of your hand, and a click on this window puts it away: it, or the cat in front of it.
    fn leads(&self, h: isize) -> bool {
        self.cat.ball.is_some_and(|b| b.kind.led()) && (h == self.yarn.hwnd.0 as isize || h == self.layer.hwnd.0 as isize)
    }
    /// Has the mouse gone so far that this is no click?
    fn pulled(&self, from: (i32, i32)) -> bool {
        let p = sys::pointer();
        (p.0 - from.0).abs() + (p.1 - from.1).abs() > (6.0 * self.world.k) as i32
    }
    /// All windows in front of the bar, from the back to the front.
    fn raise(&self) {
        self.bed.raise();
        self.paw.raise();
        self.coins.raise();
        self.heap.raise();
        self.yarn.raise();
        self.visitor.raise();
        self.kitchen.raise_bowls();
        self.layer.raise();
        self.kitchen.raise();
        if let Some(r) = &self.room {
            r.raise();
        }
        self.faces.raise();
        self.toybox.raise();
        self.shop.raise();
        self.card.raise();
        self.park.raise();
        self.guide.raise();
        self.notice.raise();
        self.tip.raise();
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
        if matches!(e, Ev::Down(_) | Ev::Menu(_)) {
            self.tip.click();
        }
        let room = |a: &App, h: isize| a.room.as_ref().is_some_and(|r| r.mine(h));
        match e {
            Ev::Down(h) if self.guide.mine(h) => {
                if self.guide.press(self.weaned()) {
                    self.learned();
                }
            }
            Ev::Down(h) if self.notice.mine(h) => {
                if self.notice.press() {
                    self.purse.read();
                    config::keep_purse(&self.purse);
                }
            }
            Ev::Down(h) if self.card.mine(h) => {
                if let Some(p) = self.card.press(&known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse)) {
                    self.tend(p);
                }
            }
            Ev::Down(h) if self.park.mine(h) => {
                if let Some(p) = self.park.press() {
                    self.stroll(p);
                }
            }
            // Like the comb: one click, or the other button, and it is out of your hand.
            Ev::Down(h) | Ev::Menu(h) if self.leads(h) => self.cat.put_away(),
            // With the button up again it opens, like everything else on the bar.
            Ev::Down(h) if self.paw.mine(h) => {
                unsafe { SetCapture(HWND(h as _)) };
                self.grab = Grab::Paw;
                self.was = self.card.is_cat() || self.card.just_was(card::Kind::Care);
            }
            Ev::Down(h) if self.coins.hit(h).is_some() => self.pick_up(self.coins.hit(h).unwrap_or(0)),
            Ev::Down(h) if self.kitchen.hit(h).is_some() => match self.kitchen.hit(h) {
                Some(Hit::Hand) => match self.kitchen.held() {
                    // The comb stays in the hand while it is on the cat.
                    Some(Held::Comb) if self.on_cat(sys::pointer()) => {}
                    _ => self.put_down(),
                },
                Some(Hit::Bowl(i)) => self.cat.clear(i),
                None => {}
            },
            Ev::Down(h) if self.faces.mine(h) => {
                if let Some(p) = self.faces.press() {
                    self.show(p);
                } else if self.faces.held() {
                    // Its bar comes along, also when the pointer leaves the card.
                    unsafe { SetCapture(HWND(h as _)) };
                    self.grab = Grab::Bar;
                }
            }
            Ev::Down(h) if self.toybox.mine(h) => {
                if let Some(p) = self.toybox.press() {
                    self.unpack(p);
                }
            }
            Ev::Down(h) if self.shop.mine(h) => {
                if let Some(p) = self.shop.press(&self.wares()) {
                    self.deal(p);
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
                if self.room.as_ref().is_some_and(|r| r.tab.is_some()) {
                    // One card at a time.
                    self.faces.close();
                    self.toybox.close();
                    self.card.close();
                }
            }
            Ev::Down(h) => {
                let p = sys::pointer();
                unsafe { SetCapture(HWND(h as _)) };
                self.grab = if h == self.yarn.hwnd.0 as isize { Grab::Ball { from: p, at: Instant::now(), moved: false } } else { Grab::Cat(p.0, p.1, sys::alt()) };
                self.was = self.card.is_cat() || self.card.just_was(card::Kind::Care);
            }
            Ev::Up => {
                let h = self.habits();
                match std::mem::replace(&mut self.grab, Grab::None) {
                    Grab::Cat(.., true) => self.cat.lull(),
                    // The cat likes to sit there. Whoever clicks on the paw means the paw, and only a pull lifts the cat.
                    Grab::Cat(..) if self.paw.over() => self.press_paw(),
                    Grab::Paw => self.press_paw(),
                    Grab::Cat(..) => self.cat.poke(),
                    Grab::Carry => self.cat.let_go(&self.world, &h),
                    // Only a click, and nobody throws it: it goes back into the box.
                    Grab::Ball { from, at, moved } if !moved && at.elapsed() < CLICK && !self.pulled(from) => self.cat.put_away(),
                    Grab::Ball { .. } => self.cat.throw_ball(&h),
                    Grab::Bar => self.faces.let_go(),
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
                } else if self.shop.is_open() && self.shop.mine(h) {
                    self.shop.wheel(much);
                } else if self.card.is_open() && self.card.mine(h) {
                    self.card.wheel(much);
                } else if self.faces.is_open() && self.faces.mine(h) {
                    self.faces.wheel(much);
                }
            }
            // The other button lets go of what you have in the hand.
            Ev::Menu(h) if self.kitchen.hit(h) == Some(Hit::Hand) => {
                self.kitchen.release();
            }
            Ev::Menu(h) if h == self.layer.hwnd.0 as isize => {
                let a = self.around().1;
                self.about(a);
            }
            Ev::Menu(h) if self.park.mine(h) => {}
            // The icon beside the clock.
            Ev::Menu(0) => {
                if self.away {
                    self.world = sys::look();
                }
                let (p, gap) = (sys::pointer(), 4.0 * self.world.k);
                let (x, y) = (p.0 as f32, p.1 as f32);
                self.care((x - gap, y - gap, x + gap, y + gap));
            }
            Ev::Menu(_) => {
                if let Some(a) = self.paw.area() {
                    self.care(a);
                }
            }
            Ev::Move(h, x, y) if self.guide.mine(h) => {
                let hand = self.guide.mouse(x, y, self.world.k);
                unsafe {
                    SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                }
            }
            Ev::Move(h, x, y) if self.notice.mine(h) => {
                let hand = self.notice.mouse(x, y);
                unsafe {
                    SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                }
            }
            Ev::Move(h, x, y) if self.card.mine(h) => {
                let hand = self.card.mouse(x, y, &known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse));
                unsafe {
                    SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                }
            }
            Ev::Move(h, x, y) if self.park.mine(h) => {
                let hand = self.park.mouse(x, y);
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
            Ev::Move(h, x, y) if self.shop.mine(h) => {
                let hand = self.shop.mouse(x, y, &self.wares());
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
            // The paw lights up at once, however slowly the cat breathes.
            Ev::Move(h, ..) if self.paw.mine(h) => self.last -= Duration::from_millis(1),
            Ev::Move(..) => {}
            Ev::Leave => {
                self.guide.leave();
                self.notice.leave();
                self.card.leave();
                self.park.leave();
                self.faces.leave();
                self.toybox.leave();
                self.shop.leave();
                if let Some(r) = &mut self.room {
                    r.leave();
                }
            }
            Ev::Key(k) if self.card.listens() => {
                if let Some(p) = self.card.key(VIRTUAL_KEY(k), &known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse)) {
                    self.tend(p);
                }
            }
            Ev::Letter(c) => {
                if self.card.listens() {
                    self.card.letter(c);
                }
            }
            Ev::Key(k) if self.park.listens() => {
                if let Some(p) = self.park.key(VIRTUAL_KEY(k)) {
                    self.stroll(p);
                }
            }
            Ev::Key(k) if self.faces.listens() => {
                if let Some(p) = self.faces.key(VIRTUAL_KEY(k)) {
                    self.show(p);
                }
            }
            Ev::Key(k) if self.shop.listens() => {
                if let Some(p) = self.shop.key(VIRTUAL_KEY(k), &self.wares()) {
                    self.deal(p);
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
                if let Some(d) = self.room.as_mut().and_then(|r| r.key(VIRTUAL_KEY(k))) {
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
            Ev::Call(SETTINGS) => self.greet(card::Kind::Settings),
            Ev::Call(CARE) => self.greet(card::Kind::Care),
            Ev::Call(PLUGIN) => {
                self.plugin = true;
                self.icon(false);
            }
            Ev::Call(PARK) => self.visit(self.by_paw()),
            Ev::Call(SLEEP | VISIT | STROLL | HIDE) if self.away || self.out => {}
            Ev::Call(SLEEP | VISIT | STROLL | HIDE | FACES | TOYS) if self.chooses() => self.ask(),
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
    /// You have said yes to the cat on the card. The one you have only looks different from now on: its age, its photos and all the rest stay.
    fn adopt(&mut self) {
        let (who, kid) = self.card.choice();
        let first = self.chooses();
        self.card.close();
        self.cfg.met = true;
        if kid == Some(false) {
            // Your first one, and you want it grown up.
            self.cat.diary.months = ADULT;
            self.remember();
        }
        self.change(Do::Cat(who));
        if first {
            // Only now it comes, and there is somebody to show around.
            if self.guide.lessons.begin(self.cfg.care, self.weaned()) {
                config::keep_lessons(&self.guide.lessons.write());
            }
            self.appear();
        }
    }
    fn change(&mut self, d: Do) {
        let c = &mut self.cfg;
        match d {
            Do::Cat(who) => (c.breed, c.coat) = who,
            Do::Right(r) => c.right = r,
            Do::Figure(f) => c.figure = f,
            Do::Nest(n) => c.nest = n,
            Do::Care(on) => {
                c.care = on;
                if !on {
                    // What is in the hand goes back into the fridge.
                    self.kitchen.release();
                    for i in 0..2 {
                        self.cat.clear(i);
                    }
                }
                self.cat.spare(!on);
            }
            Do::Autostart(on) => return sys::set_autostart(on),
            Do::Update => return update::press(self.plugin),
            Do::Lang(l) => c.lang = l,
            Do::Redeem => return gift::ask(self.card.code()),
            Do::Close => return self.close(),
            Do::Guide => {
                self.guide.lessons = Lessons::default();
                self.learned();
                return self.card.close();
            }
            Do::Toys => return self.toys(),
            Do::Settings => {
                if !self.chooses() && (self.card.is_prefs() || self.card.just_was(card::Kind::Settings)) {
                    return self.card.close();
                }
                let by = self.room.as_ref().map_or(self.card.by(), |r| r.whole());
                return self.card.open(card::Kind::Settings, &self.world, by);
            }
            Do::Shop | Do::Offer(..) => {
                let at = if let Do::Offer(s, i) = d { Some(Ware::House(s, i)) } else { None };
                if at.is_none() && (self.shop.is_open() || self.shop.just_was()) {
                    // Clicked again it shuts.
                    return self.shop.close();
                }
                let by = self.room.as_ref().map_or(self.card.by(), |r| r.whole());
                return self.trade(by, at);
            }
            Do::Wardrobe => {
                if self.card.is_dress() || self.card.just_was(card::Kind::Dress) {
                    // Clicked again it shuts.
                    return self.card.close();
                }
                // Beside the room, so that one sees the cat in it.
                let by = self.room.as_ref().map_or(self.card.by(), |r| r.whole());
                return self.card.open(card::Kind::Dress, &self.world, by);
            }
            Do::Come(x, y) => {
                let h = self.habits();
                return self.cat.come(x, y, &self.world, &h);
            }
            Do::Marvel(x, y, what) => {
                let h = self.habits();
                return self.cat.marvel(x, y, what, &self.world, &h);
            }
            Do::Take(t) => return self.take(t),
            _ => return,
        }
        self.cfg.save();
        if let Some(r) = &mut self.room {
            // It may have another language now, or no shop.
            r.touched();
        }
        let h = self.habits();
        match d {
            // A new cat introduces itself.
            Do::Cat(_) => self.cat.dress(),
            // And so does one that looks different all of a sudden.
            Do::Figure(f) => {
                self.cat.figure = f;
                self.cat.dress();
            }
            Do::Right(_) if self.room.is_none() => self.cat.come_home(&self.world, &h),
            Do::Care(_) => self.remember(),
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
    /// Let time go by up to now, and paint.
    fn frame(&mut self) {
        let now = Instant::now();
        let wall = SystemTime::now();
        let real = wall.duration_since(std::mem::replace(&mut self.wall, wall)).unwrap_or_default();
        let since = (now - self.last).min(real).as_secs_f32();
        let dt = since.min(0.25);
        self.last = now;
        self.news();
        self.unwrap_gifts();
        self.put_back();
        if self.world.covered && !self.away {
            self.faces.close();
            self.toybox.close();
            self.shop.close();
            self.card.close();
            self.kitchen.release();
        }
        if !self.away && !self.chooses() {
            if self.cfg.care {
                self.kitchen.goes.live(dt);
            }
            if config::testing() {
                // As often as you like, and always with a coin.
                self.kitchen.goes = Default::default();
                self.purse.bake();
            }
            self.find(since);
        }
        self.purse.looks();
        if self.purse.caught() {
            self.loses();
        }
        if let Some(n) = self.card.named().filter(|n| *n != self.cfg.name) {
            self.cfg.name = n;
            self.cfg.save();
        }
        if let Some((i, c, done)) = self.card.dyed() {
            self.cfg.wear.paint(i, c);
            if done {
                self.cfg.save();
            }
        }
        self.goes_out();
        self.park.frame(dt, &self.world, room::vi(&self.cfg));
        if self.away && (self.out || self.park.is_open()) {
            // Nobody is here, but the paw is.
            if now - self.looked > Duration::from_millis(400) {
                self.looked = now;
                self.world = sys::look();
                self.see_icons(&self.world.clone());
                if sys::below_bar(self.layer.hwnd) {
                    self.raise();
                }
                self.with_smooth();
            }
            if self.world.covered || !self.out {
                self.paw.hide();
            } else {
                self.paw.frame(dt, self.park.is_open(), false);
            }
        }
        if self.away {
            self.guide.hide();
            self.notice.hide();
            self.cat.ages(since);
            self.card.frame(since.min(0.1), &self.world, &known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse));
            self.tell(since);
            return;
        }
        if self.chooses() {
            return self.wait_for_one(since);
        }
        self.card.stays = false;
        let p = sys::pointer();
        match self.grab {
            Grab::Cat(x, y, _) if self.pulled((x, y)) => {
                self.grab = Grab::Carry;
                self.cat.grab();
            }
            Grab::Ball { from, at, moved: false } if self.pulled(from) => self.grab = Grab::Ball { from, at, moved: true },
            _ => {}
        }
        let every = if self.cat.pace() > 30.0 { 100 } else { 400 };
        if now - self.looked > Duration::from_millis(every) {
            self.looked = now;
            self.look();
            self.cat.mind.hour = sys::hour();
            if self.cfg.care {
                self.cat.mind.dawn(sys::today());
            }
            self.cat.diary.dawn(sys::today());
            if self.kept.elapsed() > Duration::from_secs(120) {
                self.remember();
            }
        }
        let h = self.habits();
        match self.grab {
            Grab::Carry => self.cat.carry(p.0 as f32, p.1 as f32, dt, &self.world, &h),
            Grab::Ball { .. } => self.cat.hold_ball(p.0 as f32, p.1 as f32, dt, &self.world),
            _ => {}
        }
        if self.world.covered && !self.cat.held() {
            self.layer.hide();
            self.yarn.hide();
            self.visitor.hide();
            self.bed.hide();
            self.paw.hide();
            self.coins.hide();
            self.heap.hide();
            self.kitchen.hide();
            // Out of sight a bowl does not stay any longer either.
            self.cat.ages(since);
            self.tip.hide();
            self.guide.hide();
            self.notice.hide();
            if let Some(r) = &mut self.room {
                r.hide();
            }
        } else {
            self.live_in(dt);
            self.bed.frame(dt, self.cat.x, &mut self.world);
            let s = Sense { pointer: (p.0 as f32, p.1 as f32), idle: sys::idle(), night: sys::night() };
            // It does not walk away from under its menu.
            self.cat.still = self.card.is_cat() && !self.cat.outside();
            self.cat.care.hair = if breed::of(self.cfg.who()).fluff > 1.0 { crate::clock::LONG_HAIR } else { 1.0 };
            self.cat.hare = breed::of(self.cfg.who()).hare();
            self.cat.figure = self.cfg.figure;
            self.cat.care.born = crate::body::born(breed::BREEDS[self.cfg.who().0].id);
            // Small steps, however long it has been.
            let n = (dt * 60.0).ceil().max(1.0);
            for _ in 0..n as u32 {
                self.cat.step(dt / n, &self.world, &h, &s);
            }
            self.faces.frame(since, &self.world, self.around(), (self.cfg.who(), self.cat.diary.young(), self.cat.diary.kitten()), self.cat.act, room::vi(&self.cfg));
            self.toybox.frame(since, &self.world, self.around(), self.cat.ball.map(|b| b.kind), room::vi(&self.cfg));
            let wares = self.wares();
            self.shop.frame(since.min(0.1), &wares);
            let (deep, shape, mop, act) = (self.cat.deep(), self.cat.needs.shape, mop(&self.cat), self.cat.act);
            (self.cat.diary.wear, self.cat.diary.figure) = (self.cfg.wear, self.cfg.figure);
            if self.cfg.care {
                self.cat.diary.live(dt, deep, shape, mop, act);
            }
            let grown = self.weaned();
            if !std::mem::replace(&mut self.cooks, grown) && grown {
                // The stove is unlocked, and right away it is shown how it goes.
                self.guide.lessons.unlocks();
                self.learned();
            }
            self.keep_house(dt, since, p, &h);
            self.notice.frame(since.min(0.1), self.purse.notice(), &self.world, self.around().1, room::vi(&self.cfg));
            // One thing after the other.
            let show = if self.purse.notice().is_some() { None } else { self.lesson() };
            self.guide.frame(since.min(0.1), show, &self.world, room::vi(&self.cfg));
            self.card.spares = self.guide.covers();
            self.tell(since);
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
            // Nor is what a meme puts around the cat: only the cat itself can be touched.
            let beside = (p.0 as f32 - self.cat.x).abs() > 36.0 * h.s || !(-112.0 * h.s..12.0 * h.s).contains(&(p.1 as f32 - self.cat.y));
            self.layer.let_through(low || (self.cat.surrounded() && !self.cat.held() && beside));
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
                self.paw.hide();
                self.coins.hide();
                self.heap.hide();
                self.kitchen.hide();
                self.tip.hide();
            }
        }
    }
    /// A word about what the pointer is on, if there is one.
    fn hint(&self) -> Option<Hint> {
        let now = known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse);
        let t = |en: &'static str, vi: &'static str| if now.vi { vi } else { en };
        // One word at a time.
        if self.grab != Grab::None || self.kitchen.held().is_some() || self.guide.shows().is_some() {
            return None;
        }
        let h = sys::under_pointer();
        if let Some(hint) = self.room.as_ref().and_then(|r| r.hint(h, now.vi)) {
            return Some(hint);
        }
        if self.card.is_open() {
            return self.card.hint(&now);
        }
        if self.paw.mine(h) && self.chooses() {
            return Some(Hint::new(self.paw.area()?, t("Choose a cat", "Chọn mèo"), t("Click to choose the one that moves in", "Bấm để chọn bé mèo của bạn")));
        }
        if self.paw.mine(h) {
            let name = if now.name.is_empty() { t("Your cat", "Mèo của bạn") } else { now.name };
            if self.out {
                return Some(Hint::new(self.paw.area()?, name, t("It is in the park", "Đang chơi ở công viên")));
            }
            let line = match now.wants {
                [true, _] => t("Would like something to eat", "Đang đợi đồ ăn"),
                [_, true] => t("Would like some water", "Đang đợi nước"),
                _ if update::state().news().is_some() => t("There is a new Catio, in the settings", "Có bản Catio mới, xem trong Cài đặt"),
                _ => "",
            };
            return Some(Hint::new(self.paw.area()?, name, line));
        }
        if self.coins.hit(h).is_some() {
            return Some(Hint::new(sys::area(h), purse::NAME, ""));
        }
        match self.kitchen.hit(h)? {
            Hit::Bowl(i) => Some(Hint::new(sys::area(h), [t("Food bowl", "Tô đồ ăn"), t("Water bowl", "Bát nước")][i], "")),
            Hit::Hand => None,
        }
    }
    fn tell(&mut self, since: f32) {
        let h = self.hint();
        self.tip.frame(since.min(0.1), h, &self.world);
    }
    /// The paw, the card, and what stands on the bar for the cat.
    fn keep_house(&mut self, dt: f32, since: f32, p: (i32, i32), h: &Habits) {
        let on = self.on_cat(p);
        let (n, tired) = self.kitchen.frame(dt, &self.world, h.s, (p.0 as f32, p.1 as f32), on, self.layer.hwnd, &self.cat.dishes);
        if n > 0.0 {
            self.cat.comb(n, h);
        }
        if tired {
            self.put_down();
        }
        // Beside the room if it is there, and else beside the paw.
        let by = match &self.room {
            Some(r) => Some(r.whole()).filter(|_| r.stands()),
            None => self.paw.area(),
        };
        if let Some(kind) = self.greets.filter(|_| by.is_some()) {
            self.greets = None;
            if let Some(a) = by {
                self.card.open(kind, &self.world, a);
            }
        }
        let now = known(&self.cfg, &self.cat, &self.kitchen, &self.room, &self.purse);
        let wants = now.wants;
        if !self.guide.lessons.teaches() {
            self.card.hurry();
        }
        let made = self.card.frame(since.min(0.1), &self.world, &now);
        if let Some((f, n)) = made {
            self.kitchen.craft.made(f, n);
            if config::testing() && self.kitchen.pantry.all() + n >= crate::clock::FRIDGE {
                self.kitchen.pantry = Default::default();
            }
            let n = self.kitchen.pantry.put(f, n);
            self.card.kept(n);
        }
        if self.card.begun() && self.guide.lessons.cooks() {
            self.learned();
        }
        if self.card.paid() {
            self.purse.won();
            config::keep_purse(&self.purse);
        }
        if self.guide.at_paw() {
            self.paw.keeps();
        }
        self.paw.frame(dt, self.card.is_cat() || self.guide.at_paw(), wants[0] || wants[1]);
        let x = self.paw_x();
        // The bubble in the corner stays clear of what stands there.
        let end = self.world.left + Heap::wide(&self.world);
        let coins = self.cfg.care && (0..self.purse.piles().len()).any(|i| self.coins.middle(i, &self.world, &self.purse).0 - 30.0 * self.world.k < end);
        let bed = self.world.nest.is_some_and(|n| n.up && n.x - n.ends < end);
        let tall = match () {
            _ if bed => 96.0 * self.habits().s,
            _ if coins => 40.0 * self.world.k,
            _ => 0.0,
        };
        self.heap.frame(dt, &self.world, self.cat.relieves(), tall);
        let to = self.paw.area().map_or((x, self.world.bottom), |a| ((a.0 + a.2) / 2.0, (a.1 + a.3) / 2.0));
        // What lies there waits for you, too, but out of sight.
        let none = Purse::default();
        self.coins.frame(since.min(0.1), &self.world, if self.cfg.care { &self.purse } else { &none }, to);
    }
    /// The room, and what changes for the cat with it.
    fn live_in(&mut self, dt: f32) {
        let s = self.habits().s;
        let Some(r) = &mut self.room else { return };
        let stood = r.stands();
        if let Some(b) = self.cat.ball.filter(|b| !b.kind.led() && b.vx.hypot(b.vy) > 150.0 * self.world.k) {
            // A toy that flies through the room hits what stands in its way.
            r.paw(b.x, b.y, b.vx.signum(), (b.vx.hypot(b.vy) / self.world.k / 700.0).min(1.0), b.radius() * s);
        }
        let cards = room::Cards { any: self.faces.is_open() || self.toybox.is_open(), wardrobe: self.card.is_dress(), prefs: self.card.is_prefs(), shop: self.shop.is_open() };
        (r.yours, r.tries) = (self.purse.house(), self.shop.tries().filter(|_| !r.closing()));
        r.frame(dt, &self.cfg, self.cat.ball.map(|b| b.kind), cards);
        self.decor = r.decor;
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
        self.bed.dyed(self.decor.dye(crate::decor::Slot::Bed));
        self.bed.look(&mut self.world, &h, wanted);
        // The room is no part of the bar, though the cat walks on both.
        let bar = self.world.clone();
        if let Some(r) = &mut self.room {
            if !r.fits(&self.world) {
                r.settle(&self.world, &self.cfg);
            }
            r.furnish(&mut self.world);
        }
        self.see_icons(&bar);
        self.under();
        if sys::below_bar(self.layer.hwnd) {
            self.raise();
        }
        self.with_smooth();
    }
    /// What Smooth has started ends with it.
    fn with_smooth(&mut self) {
        if self.plugin {
            match (sys::smooth(), self.alone) {
                (Some(_), _) => self.alone = None,
                (None, None) => self.alone = Some(Instant::now()),
                (None, Some(t)) if t.elapsed() > Duration::from_secs(8) => self.quit = true,
                _ => {}
            }
        }
    }
    /// Where the cat can hide. Nobody asks for it in vain. `bare`: the screen without the room, for the paw.
    fn see_icons(&mut self, bare: &World) {
        let bar = !self.world.islands.is_empty() || self.world.base - self.world.floor >= 1.0;
        let hides = self.world.room().is_none() && bar;
        let want = if self.away && !self.out || self.world.covered {
            Want::Nothing
        } else if !hides || self.out {
            // Only the paw has to know where there is room for it.
            Want::Seldom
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
        if !hides {
            self.world.icons.clear();
        }
        // Nobody knows yet: soon.
        let taken = self.icons.taken();
        if taken.is_some() || self.began.elapsed() > Duration::from_secs(4) {
            let w = &self.world;
            let here = |r: &&RECT| r.top as f32 >= w.floor - 4.0 && r.bottom as f32 <= w.bottom + 4.0;
            let taken: Vec<(f32, f32)> = taken.iter().flatten().filter(here).map(|r| (r.left as f32, r.right as f32)).collect();
            self.paw.look(bare, &taken);
        }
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
        let look = Look {
            breed: breed::of(self.cfg.who()),
            pose: c.picture(),
            t: c.clock,
            face: c.face,
            spin: 0.0,
            shadow: c.shadow(&self.world, h),
            behind: c.behind(),
            shape: c.looks(),
            mop: mop(c),
            wear: self.cfg.on(),
            keep: false,
        };
        // The paws are at this point of the window.
        // What floats around it stays readable when the cat is small.
        let more = (0.92 * self.world.k / s).max(1.0);
        let (ax, ay) = (60.0 * s + 52.0 * s * more, 100.0 * s + 48.0 * s * more + if c.hare { cat::EARS * s } else { 0.0 } + crate::dress::aloft(&look.wear) * s);
        let (x, y) = ((c.x - ax).floor(), (c.y - ay).floor());
        let (fx, fy) = (c.x - ax - x, c.y - ay - y);
        let _ = self.layer.show(x as i32, y as i32, (ax * 2.0) as i32 + 1, (ay + 20.0 * s) as i32 + 1, |pen| {
            pen.at(ax + fx, ay + fy, s, |pen| {
                if c.outside() {
                    return;
                }
                match c.veil().filter(|_| h.hides) {
                    Some(_) if c.gone() => {}
                    Some(v) => cat::paint_cut(pen, &look, Some(&|k| v.cut(&self.world.icons, x as i32 + k.x, y as i32 + k.y, k.w, k.h, &mut k.dots))),
                    None => cat::paint(pen, &look),
                }
                if c.care.load.is_some() && !c.gone() && !c.held() {
                    let (x, y) = cat::muzzle(&look);
                    coin::fly(pen, x, y, 6.8, 1.0);
                }
                for m in &c.motes {
                    cat::bit(pen, m.kind, ((m.x - c.x) / s, (m.y - c.y) / s), m.size * more.sqrt(), m.part());
                }
                if let Some((w, age)) = c.says.filter(|s| s.1 > 0.0) {
                    let (x, y) = cat::above(&look);
                    // Behind an icon only the word comes out.
                    let y = c.veil().and_then(|v| v.line).map_or(y, |l| y.min((l - c.y) / s));
                    let grown = (age * 9.0).min(1.0).min((1.5 - age) * 9.0);
                    pen.at(x + 4.0, y - 2.0, more, |pen| cat::bubble(pen, (0.0, 0.0), said(w, c.hare), vi, grown, c.clock));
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
                    let (w, up) = (90.0f32, 104.0f32);
                    let (x, y) = ((i.x - w * s).floor(), (i.y - up * s).floor());
                    self.visitor.solid = i.there.clamp(0.0, 1.0);
                    let _ = self.visitor.show(x as i32, y as i32, (w * 2.0 * s) as i32 + 1, ((up + 30.0) * s) as i32 + 1, |pen| {
                        pen.at(i.x - x, i.y - y, s, |pen| {
                            ware::paint(pen, i);
                        })
                    });
                }
                None => self.visitor.hide(),
            },
        }
        let Some(b) = &c.ball else {
            return self.yarn.hide();
        };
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
        if b.kind.led() {
            (x0, y0, x1, y1) = (x0.min(hand.0 - GRIP), y0.min(hand.1 - GRIP), x1.max(hand.0 + GRIP), y1.max(hand.1 + GRIP));
        }
        let (x, y) = ((b.x + x0 * s).floor(), (b.y + y0 * s).floor());
        self.yarn.solid = b.there();
        let _ = self.yarn.show(x as i32, y as i32, ((x1 - x0) * s) as i32 + 1, ((y1 - y0) * s) as i32 + 1, |pen| {
            pen.at(b.x - x, b.y - y, s, |pen| {
                if b.kind.led() {
                    // Your hand takes the click, even where there is nothing of the picture.
                    pen.oval(hand.0, hand.1, GRIP - 1.0, GRIP - 1.0, crate::pen::Ink(0x000000, 0.006));
                }
                if b.kind == Toy::Feather {
                    toys::wand(pen, hand);
                }
                toys::paint(pen, b.kind, &how);
            })
        });
    }
    /// How long to wait before the next picture.
    fn pause(&self) -> Duration {
        let pace = if self.faces.is_open() || self.toybox.is_open() {
            if self.faces.is_open() && self.faces.moving() || self.toybox.is_open() && self.toybox.moving() {
                60.0
            } else {
                30f32.max(self.cat.pace())
            }
        } else if self.away {
            match () {
                _ if self.card.is_open() => 30.0,
                _ if self.out && self.tip.busy() => 60.0,
                _ if self.out => 12.0,
                _ => 1.0,
            }
        } else if self.chooses() {
            match () {
                _ if self.world.covered => 3.0,
                _ if self.card.moving() || self.tip.busy() => 60.0,
                _ if self.card.is_open() => 30.0,
                _ => 12.0,
            }
        } else if self.kitchen.busy() || self.shop.moving() || self.card.moving() || self.coins.moving() || self.heap.moving() || self.tip.busy() {
            60.0
        } else if (self.card.is_open() || self.shop.is_open()) && !self.world.covered {
            30f32.max(self.cat.pace())
        } else if self.grab != Grab::None {
            60.0
        } else if self.world.covered {
            3.0
        } else {
            self.cat.pace()
        };
        let pace = if self.park.is_open() && !self.world.covered { pace.max(park::PACE) } else { pace };
        let pace = if self.guide.moving() && !self.away && !self.world.covered { pace.max(40.0) } else { pace };
        let pace = if self.notice.is_open() && !self.away && !self.world.covered { pace.max(if self.notice.moving() { 60.0 } else { 20.0 }) } else { pace };
        // Rain falls on a cat that sleeps, too.
        let pace = if crate::dress::stirs(&self.cfg.on()) && !self.away && !self.world.covered && !self.cat.outside() { pace.max(16.0) } else { pace };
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
/// What the card has to know.
fn known<'a>(c: &'a Config, cat: &'a Cat, k: &'a Kitchen, room: &Option<Room>, purse: &Purse) -> card::Now<'a> {
    let n = &cat.needs;
    card::Now {
        vi: room::vi(c),
        name: &c.name,
        who: c.who(),
        shape: cat.looks(),
        weighs: cat.needs.looks(),
        mop: mop(cat),
        needs: [n.full, n.wet, n.agile],
        fat: cat.fat(),
        points: cat.mind.bond.points(),
        level: cat.mind.bond.level(),
        days: cat.mind.days,
        diary: &cat.diary,
        wants: [Wish::Eat, Wish::Drink].map(|w| cat.waits_for(w)),
        cfg: c,
        asleep: !cat.awake(),
        drowsy: cat.drowsy(),
        sleepy: cat.mind.sleepy,
        deep: cat.lulled,
        room: room.as_ref().is_some_and(|r| !r.closing()),
        pantry: &k.pantry,
        goes: &k.goes,
        coins: purse.coins(),
        baked: purse.baked(),
        dishes: purse.dishes(),
        things: purse.things(),
        tries: [None; 3],
    }
}
/// How shaggy it looks.
fn mop(c: &Cat) -> f32 {
    ((0.55 - c.needs.fur) / 0.55).max(0.0)
}
fn habits(c: &Config, w: &World, young: f32) -> Habits {
    Habits { s: config::SIZE * tall(young) * w.k / 100.0, home_right: c.right, hunts: true, kind: crate::skits::habits(c.who()), guests: true, hides: true }
}

fn register() -> Result<()> {
    unsafe {
        let hi = GetModuleHandleW(None)?;
        for (name, cursor) in [(host(), IDC_ARROW), (CAT, IDC_HAND), (ROOM, IDC_ARROW)] {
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
    }
    Ok(())
}

/// `what` it was asked for: `CARE`, `SETTINGS`, or nothing in particular.
pub fn run(plugin: bool, what: Option<usize>) -> Result<()> {
    register()?;
    unsafe {
        let mut app = App::new(plugin)?;
        if let Some(what) = what {
            app.greet(if what == SETTINGS { card::Kind::Settings } else { card::Kind::Care });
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
            // While it was away nothing new happened to it, and one that nobody has chosen has not lived yet.
            if !a.away && !a.chooses() {
                a.remember();
            }
            a.icon(false);
            // Nobody waits in the park for a cat that is not there any more.
            a.park.call_home(true);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pantry::Food;
    use windows::Win32::Graphics::Gdi::*;

    /// The lower end of the screen, as a picture.
    fn photo(name: &str, a: &App) {
        let w = &a.world;
        let (x, y, wide, high) = (w.left as i32, w.bottom as i32 - 700, (w.right - w.left) as i32, 700);
        let of = |h: HWND, by: f32| {
            let (l, t, r, b) = sys::area(h.0 as isize);
            ((l + by * w.k) as i32 - x, (t + by * w.k) as i32 - y, (r - by * w.k) as i32 - x, (b - by * w.k) as i32 - y)
        };
        let mut ours = vec![];
        if a.card.is_open() {
            ours.push(of(a.card.window(), 12.0));
        }
        if a.shop.is_open() {
            ours.push(of(a.shop.window(), 12.0));
        }
        if let Some(r) = &a.room {
            ours.push(of(r.window(), 0.0));
            ours.extend([Do::Close, Do::Part(crate::decor::Slot::Wall), Do::Next(true)].into_iter().filter_map(|d| r.find(d)).map(|f| of(f.0, 2.0)));
        }
        if a.tip.says().is_some() {
            ours.push(of(a.tip.window(), 15.0));
        }
        if a.park.is_open() {
            ours.push(of(a.park.window(), 12.0));
        }
        if a.notice.is_open() {
            ours.push(of(a.notice.window(), 12.0));
        }
        if a.guide.shows().is_some() {
            ours.extend(a.guide.windows().map(|h| of(h, 0.0)));
        }
        unsafe {
            let screen = GetDC(None);
            let dc = CreateCompatibleDC(Some(screen));
            let bitmap = CreateCompatibleBitmap(screen, wide, high);
            let was = SelectObject(dc, bitmap.into());
            let _ = BitBlt(dc, 0, 0, wide, high, Some(screen), x, y, SRCCOPY | CAPTUREBLT);
            SelectObject(dc, was);
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: wide, biHeight: -high, biPlanes: 1, biBitCount: 32, ..Default::default() },
                ..Default::default()
            };
            let mut dots = vec![0u8; (wide * high * 4) as usize];
            GetDIBits(dc, bitmap, 0, high as u32, Some(dots.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
            // Only the bar, what stands on it, and the cards. The rest of your screen is nobody's business.
            dots.chunks_mut(4).enumerate().for_each(|(i, d)| {
                let (row, col) = (i as i32 / wide, i as i32 % wide);
                d[3] = 255;
                if row < high - 105 && !ours.iter().any(|r| col >= r.0 && row >= r.1 && col < r.2 && row < r.3) {
                    d[..3].fill(60);
                }
            });
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
            ReleaseDC(None, screen);
            let dir = std::env::var("CATIO_TRIAL").unwrap();
            crate::sheet::png(&format!("{dir}/{name}.png"), wide as u32, high as u32, 1.0, None, |pen| pen.dots(0, 0, wide as usize, high as usize, &dots)).unwrap();
        }
    }
    fn go(a: &mut App, secs: f32) {
        let t = Instant::now();
        while t.elapsed().as_secs_f32() < secs {
            let mut m = MSG::default();
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe { DispatchMessageW(&m) };
            }
            // What your own mouse does to these windows does not count here.
            QUEUE.with_borrow_mut(|q| q.clear());
            a.frame();
            std::thread::sleep(Duration::from_millis(12));
        }
    }
    fn hand(x: f32, y: f32) {
        sys::HAND.set(Some((x as i32, y as i32)));
    }
    fn tap(a: &mut App, h: HWND) {
        a.event(Ev::Down(h.0 as isize));
        a.event(Ev::Up);
    }
    /// Written into the settings, a code opens the hidden breed for good. `CATIO_CODE` is the real one, if somebody wants to try that.
    #[test]
    #[ignore = "it shows a second cat on your screen for some seconds"]
    fn a_code_brings_the_hidden_breed() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        (a.greets, a.cfg.met, a.cfg.bunny, a.cfg.breed, a.cfg.coat) = (None, true, false, 0, 0);
        a.cfg.save();
        a.card.open(card::Kind::Settings, &a.world, (600.0, 400.0, 640.0, 440.0));
        go(&mut a, 0.4);
        let press = |a: &mut App, p: card::Pick| {
            let ((x, y), h) = (a.card.middle(p), a.card.window());
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(a, h);
            // The server takes its time.
            go(a, if matches!(p, card::Pick::Set(crate::prefs::Item::Redeem)) { 2.0 } else { 0.4 });
        };
        let (code, redeem) = (card::Pick::Set(crate::prefs::Item::Code), card::Pick::Set(crate::prefs::Item::Redeem));
        // Only a server knows one for coins: `tools/gifts.mjs`. The second time it brings nothing.
        for had in [0, 50].into_iter().filter(|_| std::env::var_os("CATIO_GIFTS").is_some()) {
            assert_eq!(a.purse.coins(), crate::clock::GIFT + had);
            press(&mut a, code);
            "fifty".encode_utf16().for_each(|c| a.card.letter(c));
            press(&mut a, redeem);
            assert_eq!((a.purse.coins(), config::purse(&crate::dress::BARE, &Decor::default(), 0.0).coins()), (crate::clock::GIFT + 50, crate::clock::GIFT + 50));
            photo(if had == 0 { "k2-coins" } else { "k3-twice" }, &a);
        }
        let last = card::Pick::Breed(breed::BREEDS.len() - 1);
        for (text, good) in [("nope".to_string(), false), (std::env::var("CATIO_CODE").unwrap_or(crate::gift::TRIAL.into()), true)] {
            press(&mut a, code);
            text.encode_utf16().for_each(|c| a.card.letter(c));
            press(&mut a, redeem);
            assert_eq!((a.cfg.bunny, Config::load().bunny), (good, good));
            assert!(a.card.is(card::Kind::Settings));
            photo(if good { "k1-right" } else { "k0-wrong" }, &a);
            press(&mut a, card::Pick::Breeds);
            assert_eq!(a.card.place(&[last]).is_some(), good);
            press(&mut a, if good { last } else { card::Pick::Back });
        }
        press(&mut a, card::Pick::Coat(0));
        press(&mut a, card::Pick::Adopt);
        let c = Config::load();
        assert!(breed::BREEDS[c.breed].secret() && c.bunny && a.cfg == c);
    }
    /// The left button is enough, on the paw and on the cat that lies on it, and the menu leads to the wardrobe and the room.
    #[test]
    #[ignore = "it shows a second cat on your screen for some seconds"]
    fn a_click_on_the_paw_is_enough() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        let t = Instant::now();
        while a.paw.area().is_none() && t.elapsed().as_secs() < 10 {
            go(&mut a, 0.1);
        }
        go(&mut a, 1.0);
        photo("p1-rests", &a);
        let area = a.paw.area().expect("the paw has a place");
        let mid = ((area.0 + area.2) / 2.0, (area.1 + area.3) / 2.0);
        let (paw, cat) = (a.paw.window(), a.layer.hwnd);
        for (name, over) in [("the paw", paw), ("the cat", cat)] {
            hand(mid.0, mid.1);
            tap(&mut a, over);
            go(&mut a, 0.6);
            assert!(a.card.is(card::Kind::Care), "{name}");
            // Once more, and it is gone.
            tap(&mut a, over);
            go(&mut a, 0.5);
            assert!(!a.card.is_open(), "{name}");
        }
        // Away from the paw a click on the cat is for the cat.
        hand(mid.0 + 400.0, mid.1);
        tap(&mut a, cat);
        assert!(!a.card.is_open());
        // The other button tells all about it, also when the menu is open, and once more puts that away.
        a.event(Ev::Menu(cat.0 as isize));
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Info));
        photo("p1-about", &a);
        a.event(Ev::Menu(cat.0 as isize));
        go(&mut a, 0.5);
        assert!(!a.card.is_open());
        a.tend(card::Pick::Close);
        hand(mid.0, mid.1);
        tap(&mut a, paw);
        go(&mut a, 0.5);
        a.card.close();
        a.event(Ev::Menu(cat.0 as isize));
        go(&mut a, 0.5);
        assert!(a.card.is(card::Kind::Info));
        a.card.close();
        go(&mut a, 0.5);
        // Pressed on the paw, but let go elsewhere.
        hand(mid.0, mid.1);
        a.event(Ev::Down(paw.0 as isize));
        hand(mid.0 + 400.0, mid.1);
        a.event(Ev::Up);
        assert!(!a.card.is_open());
        // The wardrobe: on it goes, and what is mixed is what it wears.
        hand(mid.0, mid.1);
        tap(&mut a, paw);
        go(&mut a, 0.4);
        a.tend(card::Pick::Dress);
        go(&mut a, 0.4);
        assert!(a.card.is(card::Kind::Dress));
        let press = |a: &mut App, p| {
            let ((x, y), h) = (a.card.middle(p), a.card.window());
            let at = sys::area(h.0 as isize);
            hand(at.0 + x as f32, at.1 + y as f32);
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(a, h);
            go(a, 0.3);
        };
        // It is all to be bought. Until then it is only on the card.
        (a.purse, a.cfg.wear) = Default::default();
        // One coin short of what it tries on first.
        a.purse = Purse::parse(&format!("coins = {}", crate::dress::THINGS[1].price - 1));
        a.cfg.save();
        config::keep_purse(&a.purse);
        photo("p1-parts", &a);
        press(&mut a, card::Pick::Part(0));
        press(&mut a, card::Pick::Wear(0, Some(1)));
        photo("p1-short", &a);
        press(&mut a, card::Pick::Buy);
        assert_eq!((a.cfg.wear.any(), a.purse.coins(), a.card.buys()), (false, crate::dress::THINGS[1].price - 1, Some(1)));
        // And now with enough for all of it.
        a.purse = Purse::parse(&format!("coins = {}", 5 + [1, 4, 6].iter().map(|i| crate::dress::THINGS[*i].price).sum::<u32>()));
        for (slot, i) in [(0, 1), (1, 4), (2, 6)] {
            press(&mut a, card::Pick::Parts);
            press(&mut a, card::Pick::Part(slot));
            press(&mut a, card::Pick::Wear(slot, Some(i)));
            assert_eq!(a.cfg.wear.worn(slot), None);
            if slot == 2 {
                photo("p1-tries", &a);
            }
            press(&mut a, card::Pick::Buy);
            assert_eq!((a.cfg.wear.worn(slot), Config::load().wear.worn(slot)), (Some(i), Some(i)));
        }
        // Not its clocks: they have gone on since.
        let kept = config::purse(&crate::dress::BARE, &Decor::default(), 0.0);
        assert_eq!((a.purse.coins(), kept.coins(), kept.things()), (5, 5, a.purse.things()));
        // What is yours costs nothing any more, off and on again.
        press(&mut a, card::Pick::Parts);
        press(&mut a, card::Pick::Part(1));
        press(&mut a, card::Pick::Wear(1, None));
        press(&mut a, card::Pick::Wear(1, Some(4)));
        assert_eq!((a.cfg.wear.worn(1), a.purse.coins()), (Some(4), 5));
        press(&mut a, card::Pick::Parts);
        press(&mut a, card::Pick::Part(2));
        press(&mut a, card::Pick::Wear(2, Some(6)));
        press(&mut a, card::Pick::Dye(5));
        assert_eq!(a.cfg.wear.dye(6), crate::dress::DYES[5].0);
        press(&mut a, card::Pick::Shade);
        press(&mut a, card::Pick::Hue);
        // To the dot of the screen.
        let (hue, deep) = crate::dress::unmix(a.cfg.wear.dye(6));
        assert!((hue - 0.5).abs() < 0.02 && (deep - 0.5).abs() < 0.02, "{hue} {deep}");
        assert!(a.card.is(card::Kind::Rack(2, 0.0)));
        photo("p2-dress", &a);
        // How long one picture of it takes while a strip is pulled.
        let t = Instant::now();
        for i in 0..20 {
            a.cfg.wear.paint(6, crate::dress::mix(i as f32 / 20.0, 0.4));
            a.frame();
        }
        println!("a new colour: {:.1} ms", t.elapsed().as_secs_f32() * 50.0);
        // Read again it wears the same.
        a.cfg.save();
        assert_eq!(Config::load().wear, a.cfg.wear);
        // The room, there and away again.
        a.tend(card::Pick::Close);
        a.tend(card::Pick::Room);
        go(&mut a, 1.5);
        assert!(a.room.is_some());
        hand(mid.0, mid.1);
        tap(&mut a, paw);
        go(&mut a, 0.6);
        photo("p3-room", &a);
        a.tend(card::Pick::Room);
        assert!(a.room.as_ref().is_none_or(|r| r.closing()));
        go(&mut a, 1.5);
        photo("p4-after", &a);
        sys::HAND.set(None);
    }
    /// The arrow: at the paw, in the fridge, on the bar, at the stove, once round the card, and then never again.
    #[test]
    #[ignore = "it shows a second cat on your screen for half a minute"]
    fn it_shows_you_around() {
        use crate::guide::{Button, Lesson};
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 900.0, a.world.top + 200.0);
        let t = Instant::now();
        while a.paw.area().is_none() && t.elapsed().as_secs() < 10 {
            go(&mut a, 0.1);
        }
        (a.greets, a.cfg.met, a.cfg.care, a.cat.diary.months) = (None, true, true, 1.0);
        a.card.close();
        a.close();
        go(&mut a, 1.0);
        assert_eq!(a.guide.shows(), None);
        // From the settings, as anybody would who wants it again.
        a.change(Do::Guide);
        go(&mut a, 1.0);
        assert_eq!(a.guide.shows(), Some(Step::Paw(Lesson::Feed)));
        // It looks at the bar beside it every four seconds, and the ring is not the bar.
        let dark = a.paw.dark();
        go(&mut a, 5.0);
        assert_eq!(a.paw.dark(), dark);
        photo("g1-paw", &a);
        // The mouse is there first, and only then presses.
        let press = |a: &mut App, h: HWND, x: i32, y: i32| {
            let at = sys::area(h.0 as isize);
            hand(at.0 + x as f32, at.1 + y as f32);
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(a, h);
            go(a, 0.9);
        };
        let pick = |a: &mut App, p| {
            let ((x, y), h) = (a.card.middle(p), a.card.window());
            press(a, h, x, y);
        };
        let paw = |a: &mut App| {
            let area = a.paw.area().unwrap();
            hand((area.0 + area.2) / 2.0, (area.1 + area.3) / 2.0);
            let h = a.paw.window();
            tap(a, h);
            go(a, 0.9);
        };
        let next = |a: &mut App, b| {
            let ((x, y), h) = (a.guide.middle(b, a.world.k).unwrap(), a.guide.windows()[1]);
            press(a, h, x, y);
        };
        paw(&mut a);
        assert_eq!(a.guide.shows(), Some(Step::Fridge));
        photo("g2-fridge", &a);
        // Something else in between: it waits, and is there again.
        pick(&mut a, card::Pick::Settings);
        assert_eq!(a.guide.shows(), None);
        photo("g2-settings", &a);
        a.card.close();
        go(&mut a, 0.6);
        paw(&mut a);
        pick(&mut a, card::Pick::Fridge);
        assert_eq!(a.guide.shows(), Some(Step::Food));
        photo("g3-food", &a);
        pick(&mut a, card::Pick::Serve(Food::Milk));
        // The bowl is in the hand, and that needs no words.
        assert_eq!(a.guide.shows(), None);
        a.put_down();
        go(&mut a, 1.0);
        assert!(config::lessons().contains("fed = yes"));
        // A kitten: nothing about the stove yet.
        assert_eq!(a.guide.shows(), Some(Step::Paw(Lesson::Tour)));
        a.cat.diary.months = 9.0;
        go(&mut a, 0.8);
        assert_eq!(a.guide.shows(), Some(Step::Paw(Lesson::Cook)));
        photo("g6-cook", &a);
        paw(&mut a);
        assert_eq!(a.guide.shows(), Some(Step::Stove));
        photo("g7-stove", &a);
        pick(&mut a, card::Pick::Stove);
        assert_eq!(a.guide.shows(), Some(Step::Dish));
        photo("g8-dish", &a);
        pick(&mut a, card::Pick::Cook(Food::Kibble));
        // The game waits until you have read that.
        assert_eq!(a.guide.shows(), Some(Step::Game));
        photo("g8-game", &a);
        pick(&mut a, card::Pick::Push);
        assert_eq!(a.guide.shows(), None);
        assert!(config::lessons().contains("cooked = yes"));
        a.card.close();
        go(&mut a, 0.6);
        paw(&mut a);
        for i in 0..STOPS.len() {
            assert_eq!(a.guide.shows(), Some(Step::Stop(i)));
            assert!(a.card.is(card::Kind::Care));
            photo(&format!("g9-stop{}", i + 1), &a);
            // The last one is what there is to know about it: whoever looks at that has seen it.
            if i + 1 < STOPS.len() {
                next(&mut a, Button::Next);
            } else {
                pick(&mut a, card::Pick::Info);
            }
        }
        assert_eq!(a.guide.shows(), None);
        assert!(a.card.is(card::Kind::Info) && config::lessons().contains("toured = yes"));
        a.card.close();
        go(&mut a, 1.0);
        assert_eq!(a.guide.shows(), None);
        // And all of it can be skipped.
        a.change(Do::Guide);
        go(&mut a, 1.0);
        next(&mut a, Button::Skip);
        assert_eq!((a.guide.shows(), a.guide.lessons.clone()), (None, Lessons::over()));
        sys::HAND.set(None);
    }
    /// At the very first start: from the breed to the cat itself, and nobody moves in before you say yes. The folder has to be empty.
    #[test]
    #[ignore = "it shows a second cat on your screen for some seconds"]
    fn one_chooses_who_moves_in() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        let t = Instant::now();
        // Somebody who has never been shown around.
        a.guide.lessons = Lessons::default();
        // Started by hand it asks for its card, and that has to wait.
        a.greet(card::Kind::Care);
        while !a.card.is(card::Kind::Breeds) && t.elapsed().as_secs() < 12 {
            go(&mut a, 0.1);
        }
        assert!(a.card.is(card::Kind::Breeds) && a.room.is_none());
        photo("m0-breeds", &a);
        // It is in the middle of the screen, and nobody lives here yet.
        let nobody = |a: &App| unsafe { [a.layer.hwnd, a.yarn.hwnd, a.visitor.hwnd].iter().all(|h| !IsWindowVisible(*h).as_bool()) } && !Config::load().met;
        let (at, w) = (a.card.whole(), &a.world);
        assert!(((at.0 + at.2) - (w.left + w.right)).abs() < 4.0 && ((at.1 + at.3) - (w.top + w.floor)).abs() < 4.0, "{at:?}");
        assert!(nobody(&a));
        // Whatever comes in between, it is there again, and the next start would ask, too.
        a.card.close();
        go(&mut a, 0.4);
        assert!(a.card.is(card::Kind::Breeds) && a.guide.shows().is_none() && nobody(&a));
        // Folded it stays away, until the paw is clicked. Nobody is chosen by that.
        while a.paw.area().is_none() && t.elapsed().as_secs() < 12 {
            go(&mut a, 0.1);
        }
        let ((x, y), h) = (a.card.middle(card::Pick::Fold), a.card.window());
        a.event(Ev::Move(h.0 as isize, x, y));
        photo("m0-fold", &a);
        tap(&mut a, h);
        go(&mut a, 1.0);
        assert!(!a.card.is_open() && nobody(&a) && !a.quit);
        photo("m0-folded", &a);
        let (paw, area) = (a.paw.window(), a.paw.area().expect("the paw has a place"));
        hand((area.0 + area.2) / 2.0, (area.1 + area.3) / 2.0);
        tap(&mut a, paw);
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Breeds) && nobody(&a));
        hand(a.world.left + 600.0, a.world.top + 200.0);
        let press = |a: &mut App, p: card::Pick| {
            let ((x, y), h) = (a.card.middle(p), a.card.window());
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(a, h);
            go(a, 0.4);
        };
        let meets = |a: &mut App, b: usize, c: usize| {
            press(a, card::Pick::Breed(b));
            press(a, card::Pick::Coat(c));
            assert!(a.card.is(card::Kind::Meet(!a.cfg.met)));
        };
        let who = a.cfg.who();
        meets(&mut a, 5, 1);
        // Whoever is new here gets a kitten, unless they want another one.
        assert!(a.card.choice() == ((5, 1), Some(true)) && a.cfg.who() == who);
        photo("m1-kitten", &a);
        press(&mut a, card::Pick::Raise(false));
        photo("m2-grown", &a);
        assert!(a.guide.shows().is_none() && a.guide.lessons.write().contains("starts = 0"));
        press(&mut a, card::Pick::Adopt);
        assert!(a.cfg.who() == (5, 1) && !a.card.is_open() && Config::load().met);
        assert!(a.cat.diary.months >= crate::clock::GROWN && a.cat.diary.young() == 0.0 && a.purse.due().is_none());
        go(&mut a, 1.0);
        photo("m3-lives", &a);
        assert!(unsafe { IsWindowVisible(a.layer.hwnd) }.as_bool());
        // Now there is somebody to show around, and not before.
        assert!(a.guide.shows().is_some());
        a.guide.lessons = Lessons::parse("fed = yes
cooked = yes
toured = yes");
        go(&mut a, 0.4);
        // From now on it is the same cat, whatever it looks like and however often it changes, a kitten as well as a grown one.
        for (i, (months, who)) in [(2.0, (3, 0)), (2.0, (0, 1)), (30.0, (7, 0)), (30.0, (5, 1))].into_iter().enumerate() {
            a.cat.diary.months = months;
            a.cat.diary.photos = vec![crate::diary::Photo { month: months as u32, shape: 2.0, mop: 0.0, act: crate::pose::Act::Sit, wear: crate::dress::BARE, figure: crate::figure::Figure::Free }];
            let has = |a: &App| (a.cat.diary.photos.clone(), a.cat.mind.nature, a.purse.coins(), a.purse.things(), a.cfg.name.clone());
            let was = (has(&a), a.cat.diary.with_you, a.cat.mind.bond.points());
            a.card.open(card::Kind::Breeds, &a.world, a.card.by());
            go(&mut a, 0.4);
            meets(&mut a, who.0, who.1);
            assert_eq!(a.card.choice(), (who, None));
            photo(&format!("m4-change-{i}"), &a);
            press(&mut a, card::Pick::Adopt);
            go(&mut a, 0.6);
            assert!(a.cfg.who() == who && has(&a) == was.0 && a.purse.due().is_none());
            // Only the time has gone on meanwhile.
            assert!((a.cat.diary.months - months).abs() < 0.1 && a.cat.diary.with_you >= was.1 && (a.cat.mind.bond.points() - was.2).abs() < 1.0);
        }
        photo("m4-again", &a);
        sys::HAND.set(None);
    }
    /// Closing the cats to choose from ends the program. No cat is chosen, and none is kept.
    #[test]
    #[ignore = "it shows the cats to choose from on your screen for a second"]
    fn to_close_the_choice_chooses_nobody() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Breeds));
        let ((x, y), h) = (a.card.middle(card::Pick::Close), a.card.window());
        a.event(Ev::Move(h.0 as isize, x, y));
        tap(&mut a, h);
        assert!(a.quit && !a.card.is_open() && !Config::load().met && config::mind().is_none() && config::care().is_empty());
        sys::HAND.set(None);
    }
    /// The room stands on the bar and is no part of it, so the paw stays where it is.
    #[test]
    #[ignore = "it shows a second cat on your screen for some seconds"]
    fn the_room_leaves_the_paw_alone() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        Config { met: true, ..Config::default() }.save();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        go(&mut a, 5.0);
        assert!(a.room.is_none());
        let was = a.paw.area().expect("the paw has a place");
        a.open();
        go(&mut a, 3.0);
        assert!(a.world.room().is_some());
        photo("w1-room", &a);
        assert_eq!(a.paw.area(), Some(was));
        a.close();
        go(&mut a, 2.0);
        assert_eq!((a.world.room(), a.paw.area()), (None, Some(was)));
        sys::HAND.set(None);
    }
    /// The room: its wardrobe, and how one gives it another look. The same folders as below.
    #[test]
    #[ignore = "it shows a second cat on your screen for some seconds"]
    fn a_room_of_ones_own() {
        use crate::decor::Slot;
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        Decor::default().save();
        Config { met: true, ..Config::load() }.save();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        go(&mut a, 1.0);
        assert!(a.room.is_none());
        a.tend(card::Pick::Room);
        go(&mut a, 3.0);
        assert!(a.room.is_some());
        a.tend(card::Pick::Close);
        go(&mut a, 0.4);
        photo("r1-room", &a);
        // As the mouse does it: first there, then down.
        let click = |a: &mut App, d: Do| {
            let (h, x, y) = a.room.as_ref().unwrap().find(d).unwrap_or_else(|| panic!("{d:?}"));
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(a, h);
            go(a, 0.5);
        };
        // The buttons beside it: the settings, and from there another cat.
        let who = a.cfg.who();
        click(&mut a, Do::Settings);
        assert!(a.card.is(card::Kind::Settings));
        photo("r1-settings", &a);
        for (p, kind) in [(card::Pick::Breeds, card::Kind::Breeds), (card::Pick::Breed(5), card::Kind::Coats), (card::Pick::Coat(1), card::Kind::Meet(false))] {
            let (x, y) = a.card.middle(p);
            let h = a.card.window();
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(&mut a, h);
            go(&mut a, 0.5);
            assert!(a.card.is(kind), "{p:?}");
            photo(&format!("r1-{kind:?}"), &a);
        }
        // Nothing has happened to the one that lives here, until you say yes.
        assert_eq!(a.cfg.who(), who);
        let months = a.cat.diary.months;
        a.tend(card::Pick::Adopt);
        assert!(a.cfg.who() == (5, 1) && !a.card.is_open() && a.cat.diary.months >= months);
        (a.cfg.breed, a.cfg.coat) = who;
        a.cfg.save();
        go(&mut a, 0.5);
        // Clicked again it shuts.
        click(&mut a, Do::Settings);
        click(&mut a, Do::Settings);
        assert!(!a.card.is_open());
        // The shop: look at something, and it stands in the room. Buy it, and it stays there.
        config::keep_purse(&Purse::parse("coins = 31"));
        a.purse = Purse::parse("coins = 31");
        let deal = |a: &mut App, p: shop::Pick| {
            let (x, y) = a.shop.middle(p);
            let h = a.shop.window();
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(a, h);
            go(a, 0.5);
        };
        click(&mut a, Do::Shop);
        assert!(a.shop.is_open() && !a.card.is_open());
        photo("r1-shop", &a);
        let castle = Ware::House(Slot::Tree, 5);
        deal(&mut a, shop::Pick::Shelf(8));
        deal(&mut a, shop::Pick::Look(castle));
        photo("r1-tries", &a);
        assert_eq!((a.purse.coins(), a.decor.style(Slot::Tree)), (31, Some(0)));
        deal(&mut a, shop::Pick::Till);
        photo("r1-bought", &a);
        assert_eq!((a.purse.coins(), a.decor.style(Slot::Tree), Decor::load().style(Slot::Tree)), (1, Some(5), Some(5)));
        assert_eq!((config::purse(&crate::dress::BARE, &Decor::default(), 0.0).house(), a.purse.house().has(Slot::Tree, 5)), (a.purse.house(), true));
        // Nothing for one coin.
        deal(&mut a, shop::Pick::Look(Ware::House(Slot::Tree, 6)));
        deal(&mut a, shop::Pick::Till);
        assert_eq!((a.purse.coins(), a.decor.style(Slot::Tree)), (1, Some(5)));
        deal(&mut a, shop::Pick::Look(Ware::House(Slot::Tree, 0)));
        deal(&mut a, shop::Pick::Till);
        assert_eq!((a.purse.coins(), Decor::load().style(Slot::Tree)), (1, Some(0)));
        click(&mut a, Do::Shop);
        assert!(!a.shop.is_open());
        go(&mut a, 0.5);
        // The coin on the card of the cat leads there, too.
        a.tend(card::Pick::Purse);
        go(&mut a, 0.4);
        assert!(a.shop.is_open() && !a.card.is_open());
        deal(&mut a, shop::Pick::Close);
        assert!(!a.shop.is_open());
        go(&mut a, 0.5);
        click(&mut a, Do::Wardrobe);
        assert!(a.card.is(card::Kind::Dress));
        let (card, room) = (sys::area(a.card.window().0 as isize), a.room.as_ref().unwrap().area());
        assert!(card.3 - 12.0 * a.world.k <= room.1 || card.2 - 12.0 * a.world.k <= room.0, "over the room: {card:?} {room:?}");
        go(&mut a, 0.5);
        photo("r2-wardrobe", &a);
        click(&mut a, Do::Wardrobe);
        assert!(!a.card.is_open());
        click(&mut a, Do::Wardrobe);
        click(&mut a, Do::Show(room::Tab::Decor));
        // One card at a time.
        assert!(!a.card.is_open() && a.room.as_ref().unwrap().tab == Some(room::Tab::Decor));
        // Nothing is chosen before you do it.
        assert_eq!(a.room.as_ref().unwrap().chosen(), None);
        photo("r2-decor", &a);
        // On the wall, away from everything.
        let (area, k) = (a.room.as_ref().unwrap().area(), a.world.k);
        let wall = a.room.as_ref().unwrap().window();
        a.event(Ev::Move(wall.0 as isize, (220.0 * k) as i32, (112.0 * k) as i32));
        tap(&mut a, wall);
        assert_eq!(a.room.as_ref().unwrap().chosen(), Some(Slot::Wall));
        go(&mut a, 0.4);
        click(&mut a, Do::Style(Some(1)));
        click(&mut a, Do::Dye(6));
        photo("r3-wall", &a);
        for _ in 0..3 {
            click(&mut a, Do::Next(true));
        }
        assert_eq!(a.room.as_ref().unwrap().chosen(), Some(Slot::Rug));
        click(&mut a, Do::Style(Some(2)));
        let (card, x, y) = a.room.as_ref().unwrap().find(Do::Hue).unwrap();
        let corner = sys::area(card.0 as isize);
        hand(corner.0 as f32 + x as f32, corner.1 as f32 + y as f32);
        click(&mut a, Do::Hue);
        let t = Instant::now();
        for i in 0..20 {
            a.room.as_mut().unwrap().decor.paint(Slot::Rug, crate::dress::mix(i as f32 / 20.0, 0.5));
            a.room.as_mut().unwrap().touched();
            a.frame();
        }
        println!("a new colour: {:.1} ms", t.elapsed().as_secs_f32() * 50.0);
        click(&mut a, Do::Style(None));
        photo("r4-no-rug", &a);
        // The cushion is on the card as well, and gets a colour.
        click(&mut a, Do::Parts);
        click(&mut a, Do::Part(Slot::Bed));
        click(&mut a, Do::Dye(4));
        photo("r4-bed", &a);
        let was = a.room.as_ref().unwrap().decor;
        a.event(Ev::Key(VK_ESCAPE.0));
        assert!(a.room.as_ref().unwrap().tab.is_some() && a.room.as_ref().unwrap().chosen().is_none());
        a.event(Ev::Key(VK_ESCAPE.0));
        assert!(a.room.as_ref().unwrap().tab.is_none());
        go(&mut a, 0.3);
        // A click makes things do something: the shelf, the plant, the wall, the floor. And the cat comes to look.
        for (n, (x, v)) in [(52.0, 140.0), (64.0, 30.0), (30.0, 100.0), (-110.0, -10.0)].into_iter().enumerate() {
            let at = ((x + 190.0) * k, (196.0 - v) * k);
            a.event(Ev::Move(wall.0 as isize, at.0 as i32, at.1 as i32));
            tap(&mut a, wall);
            assert!(a.room.as_ref().unwrap().busy(), "{n}");
            go(&mut a, 0.7);
            photo(&format!("r5-does-{n}"), &a);
        }
        // Up on the wardrobe.
        a.event(Ev::Move(wall.0 as isize, (60.0 * k) as i32, ((area.3 - area.1) - 176.0 * k) as i32));
        tap(&mut a, wall);
        go(&mut a, 6.0);
        photo("r5-up-there", &a);
        // Opened again it is as you left it.
        assert_eq!(Decor::load(), was);
        assert_eq!((was.style(Slot::Wall), was.style(Slot::Rug)), (Some(1), None));
        a.tend(card::Pick::Room);
        go(&mut a, 1.2);
        assert!(a.room.is_none());
        // Back in its corner it lies in the new colour.
        assert_eq!((was.dye(Slot::Bed), a.bed.dye), (crate::dress::DYES[4].0, crate::dress::DYES[4].0));
        a.tend(card::Pick::Home);
        go(&mut a, 6.0);
        photo("r6-bed", &a);
        sys::HAND.set(None);
    }
    /// It brings coins to where the hand is, a click picks them up, and the next day they are still there.
    #[test]
    #[ignore = "it shows a second cat on your screen for half a minute"]
    fn it_brings_coins_to_the_bar() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        // Long enough for a birthday.
        config::keep_purse(&Purse::parse("played = 39600\nbought ="));
        // It knows you, so no room opens.
        Config { met: true, ..Config::default() }.save();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        let w = &a.world;
        let (x, y) = (w.left + (w.right - w.left) * 0.35, w.floor - 160.0 * w.k);
        hand(x, y);
        (a.cat.needs.full, a.cat.needs.wet) = (0.9, 0.9);
        go(&mut a, 1.0);
        // A whole pile. It goes and gets it.
        a.purse.heap();
        let wait = |a: &mut App, what: &str, so: fn(&App) -> bool| {
            let t = Instant::now();
            while !so(a) && t.elapsed().as_secs() < 25 {
                a.cat.hurry();
                go(a, 0.05);
            }
            println!("{what} after {:.1} s", t.elapsed().as_secs_f32());
            assert!(so(a), "{what}: at {} {:?}, {:?}, room {}, covered {}", a.cat.x, a.cat.act, a.cat.care, a.room.is_some(), a.world.covered);
        };
        wait(&mut a, "carries", |a| a.cat.care.load.is_some() && !a.cat.outside() && a.cat.x > a.world.left + 60.0);
        photo("c1-carries", &a);
        wait(&mut a, "lies there", |a| a.purse.piles().len() == 1);
        go(&mut a, 0.9);
        photo("c2-brought", &a);
        assert_eq!((a.purse.coins(), a.purse.piles()[0].n), (crate::clock::GIFT, 20));
        let at = a.coins.middle(0, &a.world, &a.purse);
        assert!((at.0 - x).abs() < 160.0 * a.world.k, "{at:?} {x}");
        // Somebody turns it off, and on again.
        a.remember();
        assert_eq!(config::purse(&crate::dress::BARE, &Decor::default(), 0.0).write(), a.purse.write());
        hand(at.0, at.1);
        go(&mut a, 0.8);
        assert_eq!(a.tip.says(), Some(purse::NAME));
        photo("c3-tip", &a);
        let h = a.coins.window(0);
        tap(&mut a, h);
        assert_eq!((a.purse.coins(), a.purse.piles().len(), config::purse(&crate::dress::BARE, &Decor::default(), 0.0).coins()), (crate::clock::GIFT + 20, 0, crate::clock::GIFT + 20));
        go(&mut a, 0.3);
        photo("c4-flies", &a);
        go(&mut a, 1.5);
        assert!(!a.coins.moving());
        photo("c5-after", &a);
        // Its birthday, once and not again after a restart.
        a.cat.diary.came -= crate::diary::YEAR;
        go(&mut a, 1.5);
        assert_eq!((a.cat.diary.birthdays(), a.purse.due()), (1, Some(crate::clock::PARTY)));
        wait(&mut a, "the birthday", |a| a.purse.piles().len() == 1);
        go(&mut a, 0.9);
        assert_eq!((a.purse.piles()[0].n, a.purse.due()), (crate::clock::PARTY, None));
        photo("c6-birthday", &a);
        a.remember();
        let mut b = App::new(false).unwrap();
        b.icon(false);
        go(&mut b, 1.0);
        assert_eq!((b.cat.diary.birthdays(), b.purse.due(), b.purse.piles().len()), (1, None, 1));
        sys::HAND.set(None);
    }
    /// To the park, where nobody can feed it, and back again. `park::OPEN` has to be true, and `tools/park-server.mjs` has to run there, with nine cats.
    #[test]
    #[ignore = "it shows a second cat on your screen for half a minute"]
    fn it_goes_to_the_park_and_comes_back() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        assert!(std::env::var("CATIO_PARK").is_ok_and(|p| p.starts_with("http://127.0.0.1")));
        register().unwrap();
        Config { met: true, name: "Bơ".into(), ..Config::default() }.save();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        let wait = |a: &mut App, what: &str, so: fn(&App) -> bool| {
            let t = Instant::now();
            while !so(a) && t.elapsed().as_secs() < 15 {
                go(a, 0.05);
            }
            println!("{what} after {:.1} s", t.elapsed().as_secs_f32());
            assert!(so(a), "{what}: {:?} out {} away {} {:?} covered {}", a.park.at(), a.out, a.away, a.park.sees(), a.world.covered);
        };
        let click = |a: &mut App, p: park::Pick| {
            let ((x, y), h) = (a.park.middle(p), a.park.window());
            a.event(Ev::Move(h.0 as isize, x, y));
            tap(a, h);
        };
        wait(&mut a, "the paw is there", |a| a.paw.area().is_some());
        go(&mut a, 0.6);
        let area = a.by_paw();
        a.care(area);
        go(&mut a, 0.5);
        photo("k1-card", &a);
        a.tend(card::Pick::Park);
        assert!(a.park.is_open() && !a.card.is_open());
        wait(&mut a, "nine cats", |a| a.park.sees() == (9, false));
        go(&mut a, 1.5);
        photo("k2-looks-on", &a);
        click(&mut a, park::Pick::Enter);
        wait(&mut a, "inside", |a| a.out && a.park.sees() == (10, true));
        wait(&mut a, "gone from the bar", |a| a.away);
        go(&mut a, 3.0);
        photo("k3-inside", &a);
        // The paw leads to the park now, and to nothing one could feed it with.
        let (paw, area) = (a.paw.window(), a.paw.area().expect("the paw stays"));
        hand((area.0 + area.2) / 2.0, (area.1 + area.3) / 2.0);
        go(&mut a, 0.8);
        assert_eq!(a.tip.says(), Some("Bơ"));
        for open in [false, true] {
            tap(&mut a, paw);
            go(&mut a, 0.4);
            assert!(a.park.is_open() == open && !a.card.is_open() && a.out);
        }
        a.event(Ev::Menu(paw.0 as isize));
        assert!(!a.park.is_open() && !a.card.is_open());
        // The settings are for you, not for the cat.
        a.greet(card::Kind::Settings);
        go(&mut a, 0.3);
        a.tend(card::Pick::Set(crate::prefs::Item::Care));
        a.tend(card::Pick::Set(crate::prefs::Item::Care));
        assert!(a.out && a.away && a.card.is(card::Kind::Settings));
        a.visit(area);
        go(&mut a, 0.5);
        let (t, w) = (Instant::now(), a.world.clone());
        (0..120).for_each(|_| a.park.frame(0.034, &w, true));
        println!("one picture of ten cats: {:.1} ms", t.elapsed().as_secs_f32() * 1000.0 / 120.0);
        go(&mut a, 0.2);
        click(&mut a, park::Pick::Home);
        assert!(!a.out && !a.away);
        wait(&mut a, "home again", |a| a.park.sees() == (9, false) && a.cat.x > a.world.left && a.cat.x < a.world.right);
        go(&mut a, 0.3);
        photo("k4-home", &a);
        // And once more, until the park loses it.
        click(&mut a, park::Pick::Enter);
        wait(&mut a, "inside again", |a| a.out && a.park.sees() == (10, true));
        a.park.close();
        a.fetch();
        assert!(!a.out && a.leaving.is_none() && a.park.at() == park::Mine::Home);
        a.visit(area);
        wait(&mut a, "the others know", |a| a.park.sees() == (9, false));
        go(&mut a, 0.5);
        click(&mut a, park::Pick::Enter);
        wait(&mut a, "and once more", |a| a.away);
        Park::forget();
        let t = Instant::now();
        while a.out && t.elapsed().as_secs() < 45 {
            go(&mut a, 0.1);
        }
        println!("lost and home after {:.1} s", t.elapsed().as_secs_f32());
        assert!(!a.out && !a.away && a.park.is_open());
        go(&mut a, 1.0);
        photo("k5-lost", &a);
        a.park.close();
        a.park.call_home(true);
        sys::HAND.set(None);
    }
    /// A full cat shows that it wants none, and the bowl is in the fridge again, in the file, too.
    #[test]
    #[ignore = "it shows a second cat on your screen for a few seconds"]
    fn what_it_does_not_want_goes_back_into_the_fridge() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        config::keep_care("");
        Config { met: true, ..Config::default() }.save();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        go(&mut a, 0.5);
        a.cat.needs.full = 1.6;
        let had = a.kitchen.pantry.has(Food::Kibble);
        assert!(a.kitchen.pantry.take(Food::Kibble));
        a.cat.serve(Fill::Food(Food::Kibble), a.cat.x - 160.0 * a.world.k);
        let t = Instant::now();
        while !a.cat.says.is_some_and(|s| s.0 == crate::words::NO_MORE && s.1 > 0.4) && t.elapsed().as_secs() < 6 {
            go(&mut a, 0.05);
        }
        assert!(t.elapsed().as_secs() < 6, "{:?}", a.cat.says);
        photo("f1-none", &a);
        // It ends here: nothing is lost.
        a.remember();
        let mut next = Kitchen::new(&a.studio, CAT).unwrap();
        next.read(&config::care());
        assert_eq!((a.kitchen.pantry.has(Food::Kibble), next.pantry.has(Food::Kibble)), (had - 1, had));
        a.cat.dishes[0].as_mut().unwrap().age = crate::clock::DISH_STAYS - 1.0;
        go(&mut a, 1.5);
        assert_eq!((a.kitchen.pantry.has(Food::Kibble), a.cat.dishes[0]), (had, None));
        a.remember();
        next.read(&config::care());
        assert_eq!(next.pantry.has(Food::Kibble), had);
    }
    /// One click puts a toy away, whether it hangs on your hand or lies on the bar. Pulled or held it stays.
    #[test]
    #[ignore = "it shows a second cat on your screen for a few seconds"]
    fn a_click_puts_the_toy_away() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        Config { met: true, ..Config::default() }.save();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        let (x, y) = (a.world.left + 700.0, a.world.bottom - 140.0);
        hand(x, y);
        go(&mut a, 0.5);
        let yarn = a.yarn.hwnd;
        for (i, t) in [Toy::Feather, Toy::Laser].into_iter().enumerate() {
            // On the bar, and also high above it, where the light does not get.
            for up in [0.0, 300.0] {
                hand(x, y - up);
                a.take(t);
                go(&mut a, 0.4);
                photo(&format!("t{i}-{up}"), &a);
                let there = unsafe { WindowFromPoint(POINT { x: x as i32, y: (y - up) as i32 }) };
                assert_eq!(there, yarn, "{t:?} {up}");
                tap(&mut a, yarn);
                assert!(a.cat.ball.is_none() && a.grab == Grab::None, "{t:?}");
            }
            // The cat may be in front of it, and is not poked.
            a.take(t);
            let cat = a.layer.hwnd;
            tap(&mut a, cat);
            assert!(a.cat.ball.is_none(), "{t:?}");
            a.take(t);
            a.event(Ev::Menu(yarn.0 as isize));
            assert!(a.cat.ball.is_none() && !a.card.is_open(), "{t:?}");
        }
        for t in [Toy::Yarn, Toy::Mouse, Toy::Fish, Toy::Cucumber] {
            let give = |a: &mut App| {
                a.take(t);
                go(a, 0.1);
                let b = a.cat.ball.unwrap();
                hand(b.x, b.y);
            };
            give(&mut a);
            tap(&mut a, yarn);
            assert!(a.cat.ball.is_none(), "{t:?} is still there");
            // Thrown.
            give(&mut a);
            a.event(Ev::Down(yarn.0 as isize));
            hand(x + 90.0, y - 60.0);
            go(&mut a, 0.1);
            a.event(Ev::Up);
            assert!(a.cat.ball.is_some_and(|b| !b.held), "{t:?} was thrown");
            a.cat.ball = None;
            // Held for a while.
            give(&mut a);
            a.event(Ev::Down(yarn.0 as isize));
            go(&mut a, 0.6);
            a.event(Ev::Up);
            assert!(a.cat.ball.is_some(), "{t:?} was held");
            a.cat.ball = None;
        }
        sys::HAND.set(None);
    }
    /// What cannot have been paid for is locked when it starts and while it runs: off the cat, out of the room, and out of the files.
    #[test]
    #[ignore = "it shows a second cat on your screen for a second"]
    fn it_loses_what_was_never_paid_for() {
        use crate::decor::Slot;
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        config::keep_care("");
        let things = || crate::dress::THINGS.iter().map(|t| t.id).collect::<Vec<_>>().join(" ");
        let clean = |a: &App| {
            let kept = (Config::load(), Decor::load(), config::purse(&crate::dress::BARE, &Decor::default(), 0.0));
            assert_eq!((a.cfg.wear.any(), a.decor.style(Slot::Tree), kept.0.wear.any(), kept.1.style(Slot::Tree)), (false, Some(0), false, Some(0)));
            assert!(!a.purse.house().has(Slot::Tree, 5) && a.purse.things() == kept.2.things() && a.purse.coins() == kept.2.coins() && a.purse.coins() < 100);
        };
        let mut wear = crate::dress::BARE;
        wear.wear(crate::dress::slot(crate::dress::MANY - 1), Some(crate::dress::MANY - 1));
        let mut decor = Decor::default();
        decor.put(Slot::Tree, Some(5));
        Config { met: true, wear, ..Config::default() }.save();
        decor.save();
        let file = |coins: u32| Purse::parse(&format!("coins = {coins}\nthings = {}\nhouse = tree-castle\nplayed = 60\nbought =", things()));
        config::keep_purse(&file(999_999));
        let mut a = App::new(false).unwrap();
        clean(&a);
        // It says so.
        go(&mut a, 0.5);
        assert!(a.notice.is_open() && a.purse.notice().is_some_and(|n| n.things && n.coins > 999_000));
        photo("notice", &a);
        // And once it runs.
        (a.cfg.wear, a.decor, a.purse) = (wear, decor, file(5));
        go(&mut a, 0.5);
        clean(&a);
        // The shop says so, too.
        assert!(a.notice.is_open());
        a.shop.open(&a.world, a.around().1, Some(Ware::House(Slot::Tree, 5)));
        go(&mut a, 0.5);
        assert!(a.wares().seized.1.has(Slot::Tree, 5));
        photo("notice-shop", &a);
        a.shop.close();
        // Nothing of that comes back the next time, but what nobody has read yet is told again.
        drop(a);
        let mut a = App::new(false).unwrap();
        clean(&a);
        go(&mut a, 0.5);
        assert!(a.notice.is_open());
        let (h, (x, y)) = (a.notice.window(), a.notice.middle());
        a.event(Ev::Move(h.0 as isize, x, y));
        tap(&mut a, h);
        go(&mut a, 0.2);
        assert!(!a.notice.is_open());
        drop(a);
        let mut a = App::new(false).unwrap();
        go(&mut a, 0.3);
        assert!(!a.notice.is_open() && a.wares().seized.1.has(Slot::Tree, 5));
    }
    /// Nobody looks after it any more, also after a new start, and then somebody does again.
    #[test]
    #[ignore = "it shows a second cat on your screen for a few seconds"]
    fn it_lives_without_care() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        config::keep_care("");
        let mut wear = crate::dress::BARE;
        wear.wear(1, Some(4));
        Config { met: true, wear, ..Config::default() }.save();
        config::keep_purse(&Purse::parse("coins = 77\nthings = scarf\nfinds = 100\npile = 0.5 3"));
        let set = card::Pick::Set(crate::prefs::Item::Care);
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        (a.cat.needs.full, a.cat.needs.fur) = (0.15, 0.2);
        a.cat.serve(Fill::Food(crate::pantry::Food::Kibble), a.world.left + 900.0);
        let food = a.kitchen.pantry.all();
        go(&mut a, 1.0);
        // If it has not been there yet, that is in the fridge now.
        let food = food + a.cat.dishes[0].and_then(|d| d.untouched()).is_some() as u32;
        assert!(a.coins.hit(a.coins.window(0).0 as isize).is_some());
        a.tend(set);
        let still = |a: &App| (a.cat.write_care().lines().filter(|l| !l.starts_with("glad") && !l.starts_with("cross")).map(String::from).collect::<Vec<_>>(), a.cat.lasting().write(0), a.purse.write());
        let was = still(&a);
        assert_eq!((a.kitchen.pantry.all(), a.cat.dishes), (food, [None; 2]));
        go(&mut a, 2.0);
        photo("n1-without", &a);
        assert!(a.coins.hit(a.coins.window(0).0 as isize).is_none() && !a.cfg.on().any());
        assert_eq!(still(&a), was);
        a.greet(card::Kind::Care);
        go(&mut a, 4.5);
        photo("n2-card", &a);
        a.remember();
        drop(a);
        // The next day.
        let mut a = App::new(false).unwrap();
        a.icon(false);
        assert!(a.cat.spared() && !a.cfg.care);
        go(&mut a, 1.0);
        assert_eq!(still(&a), was);
        a.tend(set);
        assert!(!a.cat.spared() && a.cat.needs.full < 0.2 && a.cfg.on() == wear);
        go(&mut a, 1.0);
        assert!(a.coins.hit(a.coins.window(0).0 as isize).is_some() && a.purse.coins() == 77);
        photo("n3-again", &a);
        sys::HAND.set(None);
    }
    /// Whoever is new here is a kitten. It eats, grows a little all the time, is a cat in the end, and all of that is still so the next day.
    #[test]
    #[ignore = "it shows a second cat on your screen for twenty seconds"]
    fn it_comes_as_a_kitten_and_grows_up() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        for f in ["mind.txt", "care.txt", "purse.txt"] {
            let _ = std::fs::remove_file(config::dir().join(f));
        }
        Config { met: true, breed: 0, coat: 1, ..Config::default() }.save();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        let grown = config::SIZE * a.world.k / 100.0;
        assert!(a.cat.diary.months < 1.01 && a.cat.diary.young() == 1.0 && a.habits().s < 0.7 * grown);
        go(&mut a, 3.0);
        photo("k1-comes", &a);
        // Something to eat, right where it can see it.
        a.cat.needs.full = 0.2;
        let x = a.cat.x + if a.cfg.right { -160.0 } else { 160.0 } * a.world.k;
        a.cat.serve(Fill::Food(Food::Porridge), x);
        let t = Instant::now();
        while a.cat.act != crate::pose::Act::Eat && t.elapsed().as_secs() < 12 {
            go(&mut a, 0.1);
        }
        go(&mut a, 0.6);
        assert_eq!(a.cat.act, crate::pose::Act::Eat);
        photo("k2-eats", &a);
        // The next day it is as old as it was, and has no picture twice.
        a.cat.diary.months = 2.5;
        go(&mut a, 0.5);
        a.remember();
        let (s, photos) = (a.habits().s, a.cat.diary.photos.clone());
        let mut b = Cat::new(&a.world, &a.habits(), 1);
        b.read_care(&config::care());
        assert_eq!((b.diary.young(), b.diary.photos.len()), (a.cat.diary.young(), photos.len()));
        assert!(s > 0.7 * grown && s < grown);
        photo("k3-half", &a);
        // Half grown, and then a cat. That is no birthday: it has only been here since today.
        a.cat.diary.months = crate::clock::HALF;
        go(&mut a, 0.5);
        assert!(a.cat.diary.grows().is_some_and(|g| !g.0) && a.habits().s > s && a.habits().s < grown);
        photo("k3-teen", &a);
        a.cat.diary.months = 11.9999;
        go(&mut a, 2.5);
        assert!(a.cat.diary.grows().is_none() && a.habits().s == grown && a.purse.due() != Some(crate::clock::PARTY));
        photo("k4-grown", &a);
        sys::HAND.set(None);
    }
    /// All of it once, on the real bar, with a hand that is not yours: `CATIO_TRIAL` is the folder for the pictures, `CATIO_HOME` for the cat.
    #[test]
    #[ignore = "it shows a second cat on your screen for a minute"]
    fn a_day_with_the_cat() {
        assert!(std::env::var_os("CATIO_HOME").is_some() && std::env::var_os("CATIO_TRIAL").is_some());
        register().unwrap();
        let mut a = App::new(false).unwrap();
        a.icon(false);
        hand(a.world.left + 600.0, a.world.top + 200.0);
        // Whatever an earlier day has left.
        (a.kitchen.pantry, a.kitchen.goes) = Default::default();
        a.cat.needs.full = 0.15;
        a.cat.needs.fur = 0.2;
        // Started by hand, it greets you with its card as soon as the paw is there, and with nothing else.
        a.greet(card::Kind::Care);
        go(&mut a, 4.5);
        assert!(a.card.is(card::Kind::Care) && a.room.is_none());
        a.tend(card::Pick::Close);
        go(&mut a, 0.4);
        photo("01-paw", &a);
        let s = a.habits().s;
        let area = a.paw.area().expect("the paw has a place");
        println!("paw {area:?} of {:?}, scale {} cat {s}", (a.world.left, a.world.right, a.world.floor, a.world.bottom), a.world.k);
        // The menu, and from there to the kitchen.
        hand((area.0 + area.2) / 2.0, (area.1 + area.3) / 2.0);
        let paw = a.paw.window();
        tap(&mut a, paw);
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Care));
        photo("02-menu", &a);
        // The pointer rests on something, and there is a word about it. It moves on when it does.
        let over = |a: &mut App, p| {
            let ((x, y), h) = (a.card.middle(p), a.card.window());
            let at = sys::area(h.0 as isize);
            hand(at.0 + x as f32, at.1 + y as f32);
            a.event(Ev::Move(h.0 as isize, x, y));
        };
        over(&mut a, card::Pick::Deep);
        go(&mut a, 0.2);
        assert_eq!(a.tip.says(), None);
        go(&mut a, 0.6);
        assert_eq!(a.tip.says(), Some("Ngủ sâu"));
        photo("02-tip", &a);
        over(&mut a, card::Pick::Fridge);
        go(&mut a, 0.1);
        assert_eq!(a.tip.says(), Some("Tủ lạnh"));
        // The settings are a card, too, and stay open for the next change. No room in sight.
        a.tend(card::Pick::Settings);
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Settings) && a.room.is_none());
        let (was, nest) = (a.cfg.nest, card::Pick::Set(crate::prefs::Item::Nest));
        a.tend(nest);
        over(&mut a, nest);
        go(&mut a, 0.8);
        assert!(a.cfg.nest != was && a.card.is(card::Kind::Settings) && a.room.is_none());
        photo("02-settings", &a);
        a.tend(nest);
        // What it is built like, seen at once and kept. Without one it is as it was.
        use crate::figure::Figure;
        let figure = card::Pick::Figure;
        over(&mut a, card::Pick::Set(crate::prefs::Item::Figure));
        let card = a.card.window();
        tap(&mut a, card);
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Figures));
        over(&mut a, figure(Figure::Long));
        tap(&mut a, card);
        // From now on that stands still.
        let weighs = a.cat.needs.shape;
        go(&mut a, 0.8);
        photo("02-figure", &a);
        assert!(a.cat.shape.long > 0.0 && a.card.is(card::Kind::Figures) && Config::load().figure == Figure::Long);
        a.tend(figure(Figure::Round));
        go(&mut a, 0.2);
        assert!(a.cat.looks() == 4.0 && a.cat.needs.shape == weighs && a.cat.shape.long == 0.0);
        a.tend(figure(Figure::Free));
        go(&mut a, 0.2);
        assert!((a.cat.looks() - weighs).abs() < 0.1);
        a.tend(card::Pick::Settings);
        go(&mut a, 0.4);
        // Its name, letter by letter.
        a.cfg.name.clear();
        a.tend(card::Pick::Close);
        go(&mut a, 0.4);
        hand((area.0 + area.2) / 2.0, (area.1 + area.3) / 2.0);
        tap(&mut a, paw);
        // To the other side of the card, and there to the first thing.
        for k in [VK_LEFT, VK_LEFT, VK_LEFT, VK_LEFT, VK_RETURN, VK_RIGHT, VK_RETURN] {
            a.card.key(k, &known(&a.cfg, &a.cat, &a.kitchen, &a.room, &a.purse));
        }
        "Mướp".encode_utf16().for_each(|c| a.card.letter(c));
        a.card.key(VK_RETURN, &known(&a.cfg, &a.cat, &a.kitchen, &a.room, &a.purse));
        go(&mut a, 0.3);
        assert_eq!(a.cfg.name, "Mướp");
        photo("03-name", &a);
        // The fridge opens on a card at the same place, with nothing on the bar, and a bowl comes from it.
        a.cat.diary.months = 15.0;
        go(&mut a, 0.1);
        a.guide.lessons = Lessons::over();
        a.tend(card::Pick::Fridge);
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Fridge));
        photo("04-fridge", &a);
        let had = a.kitchen.pantry.has(Food::Kibble);
        a.tend(card::Pick::Serve(Food::Kibble));
        let (mid, floor) = (a.world.left + (a.world.right - a.world.left) * 0.45, a.world.floor);
        hand(mid, floor - 130.0);
        go(&mut a, 1.0);
        assert_eq!(a.kitchen.pantry.has(Food::Kibble), had - 1);
        photo("05-hand", &a);
        let w = a.kitchen.window();
        tap(&mut a, w);
        go(&mut a, 0.5);
        hand(mid + 400.0, a.world.top + 200.0);
        let t = Instant::now();
        while a.cat.act != crate::pose::Act::Eat && t.elapsed().as_secs() < 25 {
            go(&mut a, 0.1);
        }
        println!("eats after {:.1} s", t.elapsed().as_secs_f32());
        go(&mut a, 2.5);
        photo("06-eats", &a);
        go(&mut a, 6.0);
        assert!(a.cat.needs.full > 0.3, "{}", a.cat.needs.full);
        photo("07-sated", &a);
        // At the stove.
        a.tend(card::Pick::Stove);
        go(&mut a, 0.6);
        assert!(a.card.is(card::Kind::Stove));
        photo("10-stove", &a);
        let had = a.kitchen.pantry.has(Food::Kibble);
        a.tend(card::Pick::Cook(Food::Kibble));
        go(&mut a, 1.2);
        assert_eq!(a.kitchen.goes.left(Food::Kibble), crate::clock::GOES[0] - 1);
        for i in 0..1500 {
            if !a.card.is(card::Kind::Game) || a.kitchen.pantry.has(Food::Kibble) > had {
                break;
            }
            a.card.plays_well();
            go(&mut a, 0.015);
            if i == 120 {
                photo("11-cooks", &a);
            }
        }
        photo("12-cooked", &a);
        assert_eq!(a.kitchen.pantry.has(Food::Kibble), had + 3);
        go(&mut a, 2.2);
        a.card.close();
        // The comb.
        let t = Instant::now();
        while a.cat.trip_on() && t.elapsed().as_secs() < 15 {
            go(&mut a, 0.1);
        }
        a.tend(card::Pick::Comb);
        let fur = a.cat.needs.fur;
        for i in 0..90 {
            hand(a.cat.x + (i as f32 * 0.9).sin() * 40.0 * s, a.cat.y - 40.0 * s);
            go(&mut a, 0.03);
        }
        photo("13-combs", &a);
        println!("fur {fur} > {}", a.cat.needs.fur);
        assert!(a.cat.needs.fur > fur);
        a.kitchen.release();
        // Up it goes, by the scruff.
        hand(a.cat.x, a.cat.y - 40.0 * s);
        let w = a.layer.hwnd;
        a.event(Ev::Down(w.0 as isize));
        let x = a.cat.x.clamp(a.world.left + 200.0, a.world.right - 200.0);
        for i in 0..40 {
            hand(x + (i as f32 * 0.2).sin() * 6.0, floor - 100.0 - i as f32 * 3.0);
            go(&mut a, 0.03);
        }
        photo("14-held", &a);
        a.event(Ev::Up);
        go(&mut a, 1.5);
        // Fast asleep, and nothing changes.
        let t = Instant::now();
        while a.cat.held() || a.cat.outside() || t.elapsed().as_secs_f32() < 0.5 {
            go(&mut a, 0.1);
        }
        hand(a.world.left + 700.0, a.world.top + 200.0);
        a.tend(card::Pick::Deep);
        let t = Instant::now();
        while !a.cat.deep() && t.elapsed().as_secs() < 25 {
            go(&mut a, 0.1);
        }
        assert!(a.cat.deep());
        let (needs, x) = (a.cat.needs.clone(), a.cat.x);
        go(&mut a, 3.0);
        assert!(a.cat.deep() && a.cat.needs == needs && a.cat.x == x);
        photo("15-deep", &a);
        a.tend(card::Pick::Deep);
        go(&mut a, 1.0);
        assert!(!a.cat.lulled);
        a.tend(card::Pick::Home);
        let t = Instant::now();
        while a.cat.trip_on() && t.elapsed().as_secs() < 12 {
            go(&mut a, 0.1);
        }
        let nest = a.world.nest.map(|n| n.x);
        println!("home: cat {} nest {nest:?}", a.cat.x);
        photo("16-home", &a);
        a.remember();
        println!("{}", config::care());
        sys::HAND.set(None);
    }
}
