//! New versions. Catio asks GitHub for the newest one when it starts and every three hours, and says so once. Only when
//! you want it, it is fetched, checked and tried, and takes the place of this one. The old file stays next to it, and that
//! old program watches over the first seconds of the new one: if it does not start, everything goes back to how it was.
use crate::app;
use crate::config;
use crate::park::json::Json;
use crate::park::wire;
use std::fmt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING};

/// Where releases come from, and the file of a release that is the program.
const API: &str = "https://api.github.com/";
const SITE: &str = "https://github.com/";
const REPO: &str = "danhtran172/Catio";
const FILE: &str = "catio.exe";
/// Nothing this program has a reason to be bigger than.
const LARGEST: u64 = 128 << 20;
/// From one time to the next, and after nobody has answered: with Windows it often starts before the network does.
const EVERY: Duration = Duration::from_secs(3 * 3600);
const AGAIN: Duration = Duration::from_secs(600);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);
impl Version {
    /// `0.2.0`, also with a `v` in front. A beta has more after that and is not for everybody, so it is none.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim();
        let mut n = s.strip_prefix('v').unwrap_or(s).split('.').map(|p| p.parse().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit())));
        let v = Version(n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(v)
    }
    /// The one that is running.
    pub fn own() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// What did not work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    /// It did not arrive, or not as it was published.
    Fetch,
    /// This program may not change its own file.
    File,
    /// The new one does not run here.
    Start,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Nobody has asked yet.
    Unknown,
    Asking,
    Latest,
    /// GitHub shows no release, or none this program could use.
    Nothing,
    Silent,
    New(Version),
    /// It comes: how much of it is here, in percent.
    Coming(Version, u8),
    Failed(Version, Why),
    /// It is in its place, and this program only has to end.
    Ready,
}
impl State {
    /// The version there is to have.
    pub fn news(self) -> Option<Version> {
        if let State::New(v) | State::Coming(v, _) | State::Failed(v, _) = self { Some(v) } else { None }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Release {
    version: Version,
    /// Where the program can be fetched, and the same for somebody who has signed in.
    url: String,
    api: String,
    size: u64,
    /// SHA-256 in small hexadecimal letters.
    sum: String,
}
/// The answer of `/repos/…/releases/latest`. A release that lacks anything needed to check the file is none.
fn read(json: &str) -> Option<Release> {
    let v = Json::parse(json)?;
    if ["draft", "prerelease"].iter().any(|k| v.get(k) == Some(&Json::Bool(true))) {
        return None;
    }
    let Json::List(files) = v.get("assets")? else { return None };
    let file = files.iter().find(|f| f.text("name") == Some(FILE))?;
    let r = Release {
        version: Version::parse(v.text("tag_name")?)?,
        url: file.text("browser_download_url")?.into(),
        api: file.text("url")?.into(),
        size: file.num("size")? as u64,
        sum: file.text("digest")?.to_lowercase().strip_prefix("sha256:")?.into(),
    };
    let ours = r.url.starts_with(&format!("{SITE}{REPO}/releases/download/")) && r.api.starts_with(&format!("{API}repos/{REPO}/releases/assets/"));
    let whole = r.sum.len() == 64 && r.sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1..=LARGEST).contains(&r.size);
    (ours && whole).then_some(r)
}

/// How it stands, and the newest release that is known.
static NOW: Mutex<(State, Option<Release>)> = Mutex::new((State::Unknown, None));
fn now() -> MutexGuard<'static, (State, Option<Release>)> {
    NOW.lock().unwrap_or_else(|e| e.into_inner())
}
pub fn state() -> State {
    now().0
}

/// When to ask, and what you have been told.
pub struct Rounds {
    last: Option<Instant>,
    told: Option<Version>,
}
impl Rounds {
    pub fn new() -> Rounds {
        Rounds { last: None, told: Version::parse(&config::told()) }
    }
    /// Asks if it is time to. A cat to try things out with leaves that to yours.
    pub fn go(&mut self) {
        if !cfg!(test) && !config::testing() && due(self.last.map(|t| t.elapsed()), state()) {
            self.last = Some(Instant::now());
            look();
        }
    }
    /// A version you have not heard of. It is only once, also when Catio starts again.
    pub fn tell(&mut self) -> Option<Version> {
        let State::New(v) = state() else { return None };
        if self.told >= Some(v) {
            return None;
        }
        self.told = Some(v);
        config::keep_told(&v.to_string());
        Some(v)
    }
}
/// `since`: how long ago it was the last time, if it was.
fn due(since: Option<Duration>, s: State) -> bool {
    since.is_none_or(|t| t >= if s == State::Silent { AGAIN } else { EVERY })
}

/// A click on it: have the new version, or look for one now. `plugin`: how to start again.
pub fn press(plugin: bool) {
    match state() {
        _ if config::testing() => {}
        State::New(_) | State::Failed(..) => fetch(plugin),
        _ => look(),
    }
}

/// GitHub shows a private repository only to those who have signed in, and `gh` has, if it is there. Catio itself never
/// sees a password or a token.
fn gh(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("gh").arg("api").args(args).stdin(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).output().ok()?;
    out.status.success().then_some(out.stdout)
}
fn look() {
    {
        let mut n = now();
        if matches!(n.0, State::Asking | State::Coming(..) | State::Ready) {
            return;
        }
        n.0 = State::Asking;
    }
    std::thread::spawn(|| {
        clean(&exe());
        let path = format!("repos/{REPO}/releases/latest");
        let text = match wire::ask("GET", &format!("{API}{path}"), "Accept: application/vnd.github+json", "") {
            Ok(a) if a.status == 200 => Some(a.text),
            Ok(a) if a.status == 404 => Some(gh(&[&path]).map_or(String::new(), |b| String::from_utf8_lossy(&b).into_owned())),
            _ => None,
        };
        let mut n = now();
        *n = after(text.as_deref(), n.1.take(), Version::own());
    });
}
/// What an answer means. Without one, the news there were are still news.
fn after(answer: Option<&str>, had: Option<Release>, own: Version) -> (State, Option<Release>) {
    let Some(text) = answer else {
        return (had.as_ref().map_or(State::Silent, |r| State::New(r.version)), had);
    };
    match read(text) {
        Some(r) if r.version > own => (State::New(r.version), Some(r)),
        Some(_) => (State::Latest, None),
        None => (State::Nothing, None),
    }
}

fn fetch(plugin: bool) {
    let r = {
        let mut n = now();
        let Some(r) = n.1.clone() else { return };
        n.0 = State::Coming(r.version, 0);
        r
    };
    std::thread::spawn(move || {
        let done = bytes(&r).and_then(|b| replace(&exe(), &b, r.version, plugin));
        now().0 = done.map_or_else(|why| State::Failed(r.version, why), |_| State::Ready);
    });
}
fn bytes(r: &Release) -> Result<Vec<u8>, Why> {
    let so_far = |n: usize| now().0 = State::Coming(r.version, (n as u64 * 100 / r.size).min(100) as u8);
    let b = match wire::fetch(&r.url, r.size as usize, so_far) {
        Ok((200, b)) => b,
        Ok((404, _)) => gh(&["-H", "Accept: application/octet-stream", r.api.strip_prefix(API).unwrap_or(&r.api)]).ok_or(Why::Fetch)?,
        _ => return Err(Why::Fetch),
    };
    if b.len() as u64 == r.size && sha256(&b) == r.sum { Ok(b) } else { Err(Why::Fetch) }
}
/// Nothing if Windows cannot tell, and that is the sum of no file.
pub fn sha256(b: &[u8]) -> String {
    let mut sum = [0u8; 32];
    let ok = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut sum) }.is_ok();
    if ok { sum.iter().map(|b| format!("{b:02x}")).collect() } else { String::new() }
}

fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
/// The files next to the program: the one to come and the one before.
fn new(exe: &Path) -> PathBuf {
    exe.with_extension("new.exe")
}
fn old(exe: &Path) -> PathBuf {
    exe.with_extension("old.exe")
}
/// Nobody needs them any more. The one before stays as long as it still watches.
fn clean(exe: &Path) {
    for f in [new(exe), old(exe)] {
        let _ = std::fs::remove_file(f);
    }
}
fn replace(exe: &Path, bytes: &[u8], v: Version, plugin: bool) -> Result<(), Why> {
    let (new, old) = (new(exe), old(exe));
    let write = || {
        use std::io::Write;
        let mut f = std::fs::File::create(&new)?;
        f.write_all(bytes)?;
        f.sync_all()
    };
    // A folder that belongs to administrators, for example.
    write().map_err(|_| Why::File)?;
    if says(&new).as_deref() != Some(&format!("Catio {v}")) {
        let _ = std::fs::remove_file(&new);
        return Err(Why::Start);
    }
    // Right after an update the program before it still watches over this one.
    let since = Instant::now();
    while std::fs::remove_file(&old).is_err() && old.exists() && since.elapsed() < WATCH + Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(200));
    }
    // Windows lets a program that is running be renamed, but not overwritten.
    std::fs::rename(exe, &old).and_then(|_| std::fs::rename(&new, exe).inspect_err(|_| drop(std::fs::rename(&old, exe)))).map_err(|_| Why::File)?;
    let how = if plugin { "--plugin" } else { "--quiet" };
    Command::new(&old).args(["--handover", &std::process::id().to_string(), how]).creation_flags(APART).spawn().map(drop).map_err(|_| {
        let _ = std::fs::rename(exe, &new);
        let _ = std::fs::rename(&old, exe);
        Why::File
    })
}
const APART: u32 = CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0;
/// For so long the old one watches over the new one.
const WATCH: Duration = Duration::from_secs(20);

/// What a program answers to `--version`, if it does so soon.
fn says(exe: &Path) -> Option<String> {
    let mut p = Command::new(exe).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn().ok()?;
    // Whoever looks for viruses wants to see a new program first, and may take a while.
    let end = wait(&mut p, Duration::from_secs(20));
    if end.is_none() {
        let _ = p.kill();
    }
    let out = p.wait_with_output().ok()?;
    end.filter(|ok| *ok).map(|_| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
/// `Some(true)`: it has ended well. `None`: it is still running after that time.
fn wait(p: &mut Child, time: Duration) -> Option<bool> {
    let since = Instant::now();
    loop {
        if let Ok(Some(s)) = p.try_wait() {
            return Some(s.success());
        }
        if since.elapsed() > time {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The old program, started under its new name: wait for the running copy to end, start the new one, and take its place
/// again if it ends badly or never gets anywhere.
pub fn hand_over(pid: u32, how: &str) {
    if let Ok(p) = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        unsafe {
            WaitForSingleObject(p, 20_000);
            let _ = CloseHandle(p);
        }
    }
    let me = exe();
    // catio.old.exe → catio.exe
    let exe = me.with_extension("").with_extension("exe");
    if exe == me || me != old(&exe) {
        return;
    }
    let start = || Command::new(&exe).arg(how).creation_flags(APART).spawn();
    let ok = start().is_ok_and(|mut p| match wait(&mut p, WATCH) {
        // Somebody may have called it in already.
        Some(ok) => ok,
        None if app::running() => true,
        None => {
            let _ = p.kill();
            let _ = p.wait();
            false
        }
    });
    if ok {
        return;
    }
    let _ = std::fs::remove_file(new(&exe));
    let back = std::fs::rename(&exe, new(&exe)).and_then(|_| std::fs::rename(&me, &exe)).is_ok();
    let _ = start();
    if back {
        let vi = crate::room::vi(&config::Config::load());
        let text = if vi { "Bản mới không chạy được trên máy này, nên Catio đã quay về bản cũ." } else { "The new version does not run on this computer, so Catio went back to the one before." };
        unsafe { MessageBoxW(None, &HSTRING::from(text), windows::core::w!("Catio"), MB_ICONWARNING) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUM: &str = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";
    fn answer(from: &str, to: &str) -> String {
        let s = format!(
            r#"{{"tag_name": "v0.3.0", "draft": false, "prerelease": false, "assets": [{{"name": "notes.txt"}}, {{"name": "catio.exe", "size": 3000000,
            "digest": "sha256:{SUM}", "url": "https://api.github.com/repos/danhtran172/Catio/releases/assets/1",
            "browser_download_url": "https://github.com/danhtran172/Catio/releases/download/v0.3.0/catio.exe"}}]}}"#
        );
        assert!(s.contains(from), "{from}");
        s.replace(from, to)
    }

    #[test]
    fn versions() {
        let v = Version::parse;
        assert_eq!(v("v0.2.10"), Some(Version(0, 2, 10)));
        assert!(v("0.2.10") > v("0.2.9") && v("1.0.0") > v("0.99.99"));
        for bad in ["", "v", "vv1.2.3", "1.2", "1.2.3.4", "0.3.0-beta", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
    }
    /// Whatever cannot be checked, or comes from somewhere else, is not offered.
    #[test]
    fn only_a_whole_release_of_ours_counts() {
        let r = read(&answer("", "")).unwrap();
        assert_eq!((r.version, r.size, r.sum), (Version(0, 3, 0), 3_000_000, SUM.to_lowercase()));
        for (from, to) in [
            ("\"prerelease\": false", "\"prerelease\": true"),
            ("\"draft\": false", "\"draft\": true"),
            ("v0.3.0\", \"draft", "v0.3.0-beta\", \"draft"),
            ("\"catio.exe\"", "\"catio-arm64.exe\""),
            ("sha256:", "sha1:"),
            (SUM, "12"),
            ("3000000", "0"),
            ("3000000", "1e12"),
            ("https://github.com/danhtran172/Catio/", "https://github.com/danhtran172/Another/"),
            ("https://github.com", "http://github.com"),
        ] {
            assert_eq!(read(&answer(from, to)), None, "{from} {to}");
        }
        assert_eq!(read(r#"{"message": "Not Found"}"#), None);
    }
    #[test]
    fn what_an_answer_means() {
        let (yes, own) = (answer("", ""), Version(0, 2, 0));
        let (s, r) = after(Some(&yes), None, own);
        assert_eq!((s, s.news()), (State::New(Version(0, 3, 0)), Some(Version(0, 3, 0))));
        // Nobody answers the next time: it is still there to have.
        assert_eq!(after(None, r.clone(), own), (s, r));
        assert_eq!(after(None, None, own).0, State::Silent);
        assert_eq!(after(Some(&yes), None, Version(0, 3, 0)).0, State::Latest);
        assert_eq!(after(Some(&yes), None, Version(0, 4, 0)).0, State::Latest);
        assert_eq!(after(Some(""), None, own).0, State::Nothing);
    }
    #[test]
    fn it_asks_at_the_start_and_every_three_hours() {
        let h = |n: f32| Some(Duration::from_secs_f32(n * 3600.0));
        assert!(due(None, State::Unknown) && !due(h(0.0), State::Asking));
        assert!(!due(h(2.9), State::Latest) && due(h(3.0), State::Latest) && due(h(3.0), State::New(Version(0, 3, 0))));
        assert!(!due(h(0.1), State::Silent) && due(h(0.2), State::Silent));
    }
    #[test]
    fn the_sum_and_the_names_of_the_files() {
        assert_eq!(sha256(b"abc"), SUM.to_lowercase());
        for name in [r"C:\Some.folder\catio.exe", r"C:\catio-0.2.exe"] {
            let exe = Path::new(name);
            assert_ne!(new(exe), old(exe));
            assert_eq!(old(exe).with_extension("").with_extension("exe"), exe);
        }
    }
    /// Something that is not the program leaves the running one alone.
    #[test]
    fn a_wrong_file_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("catio-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("catio.exe");
        std::fs::write(&exe, "the old one").unwrap();
        assert_eq!(replace(&exe, b"not a program", Version(9, 9, 9), false), Err(Why::Start));
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "the old one");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
