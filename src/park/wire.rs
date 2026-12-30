//! Asking a server over HTTP, and listening to one that goes on talking. Everything here waits, so it is only for threads of their own.
use std::ffi::c_void;
use std::sync::OnceLock;
use windows::core::*;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);
impl Handle {
    fn of(h: *mut c_void) -> Result<Handle> {
        if h.is_null() { Err(Error::from_thread()) } else { Ok(Handle(h)) }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}
// WinHTTP lets every thread use them.
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}

/// One for all, so that connections are used again.
fn session() -> Result<&'static Handle> {
    static ALL: OnceLock<Handle> = OnceLock::new();
    if let Some(s) = ALL.get() {
        return Ok(s);
    }
    let new = Handle::of(unsafe { WinHttpOpen(w!("Catio"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0) })?;
    Ok(ALL.get_or_init(|| new))
}
/// Whether it is safe, the server, its port, and what is asked of it.
fn split(url: &str) -> Option<(bool, &str, u16, &str)> {
    let (how, rest) = url.split_once("://")?;
    let safe = how == "https";
    let cut = rest.find('/').unwrap_or(rest.len());
    let (host, path) = rest.split_at(cut);
    let (host, port) = match host.split_once(':') {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (host, if safe { INTERNET_DEFAULT_HTTPS_PORT } else { INTERNET_DEFAULT_HTTP_PORT }),
    };
    Some((safe, host, port, if path.is_empty() { "/" } else { path }))
}
/// Days since 1970, after Howard Hinnant.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let of_era = y - era * 400;
    let of_year = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719468
}

struct Call {
    request: Handle,
    _connection: Handle,
    status: u32,
    /// What the clock of the server says, in whole seconds since 1970.
    date: Option<f64>,
}
/// `patience`: for how many seconds nothing at all may come.
fn call(method: &str, url: &str, headers: &str, body: &str, patience: i32) -> Result<Call> {
    let (safe, host, port, path) = split(url).ok_or_else(Error::empty)?;
    let session = session()?;
    unsafe {
        let connection = Handle::of(WinHttpConnect(session.0, &HSTRING::from(host), port, 0))?;
        let flags = if safe { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let request = Handle::of(WinHttpOpenRequest(connection.0, &HSTRING::from(method), &HSTRING::from(path), None, None, std::ptr::null(), flags))?;
        WinHttpSetTimeouts(request.0, 10_000, 10_000, 10_000, patience * 1000)?;
        let headers: Vec<u16> = headers.encode_utf16().collect();
        let n = body.len() as u32;
        WinHttpSendRequest(request.0, (!headers.is_empty()).then_some(&headers[..]), (n > 0).then_some(body.as_ptr().cast()), n, n, 0)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some((&raw mut status).cast()), &mut size, std::ptr::null_mut())?;
        let mut t = SYSTEMTIME::default();
        let mut size = size_of::<SYSTEMTIME>() as u32;
        let date = WinHttpQueryHeaders(request.0, WINHTTP_QUERY_DATE | WINHTTP_QUERY_FLAG_SYSTEMTIME, None, Some((&raw mut t).cast()), &mut size, std::ptr::null_mut())
            .is_ok()
            .then(|| (days(t.wYear as i64, t.wMonth as i64, t.wDay as i64) * 86400 + t.wHour as i64 * 3600 + t.wMinute as i64 * 60 + t.wSecond as i64) as f64);
        Ok(Call { request, _connection: connection, status, date })
    }
}
impl Call {
    /// What comes next. Nothing: that was all.
    fn more(&self) -> Result<Vec<u8>> {
        unsafe {
            let mut n = 0;
            WinHttpQueryDataAvailable(self.request.0, &mut n)?;
            let mut some = vec![0u8; n.min(1 << 16) as usize];
            let mut got = 0;
            if n > 0 {
                WinHttpReadData(self.request.0, some.as_mut_ptr().cast(), some.len() as u32, &mut got)?;
            }
            some.truncate(got as usize);
            Ok(some)
        }
    }
}

pub struct Answer {
    pub status: u32,
    pub text: String,
    pub date: Option<f64>,
}
/// No answer is longer than this. Nothing in the park is nearly as long.
const MOST: usize = 1 << 20;

pub fn ask(method: &str, url: &str, headers: &str, body: &str) -> Result<Answer> {
    let c = call(method, url, headers, body, 15)?;
    let mut all = vec![];
    loop {
        let some = c.more()?;
        if some.is_empty() || all.len() > MOST {
            return Ok(Answer { status: c.status, text: String::from_utf8_lossy(&all).into_owned(), date: c.date });
        }
        all.extend(some);
    }
}

/// The status, and all of a file that is not longer than `most`. `so_far` hears how much of it there is.
pub fn fetch(url: &str, most: usize, mut so_far: impl FnMut(usize)) -> Result<(u32, Vec<u8>)> {
    let c = call("GET", url, "", "", 30)?;
    let mut all = vec![];
    loop {
        let some = c.more()?;
        if some.is_empty() || all.len() > most {
            return Ok((c.status, all));
        }
        all.extend(some);
        if c.status == 200 {
            so_far(all.len());
        }
    }
}

/// Takes what comes apart into events: what happened, and what about it.
#[derive(Default)]
struct Ear {
    rest: Vec<u8>,
    event: String,
    data: String,
}
impl Ear {
    fn hear(&mut self, some: &[u8]) -> Vec<(String, String)> {
        self.rest.extend(some);
        let mut out = vec![];
        while let Some(i) = self.rest.iter().position(|c| *c == b'\n') {
            let line: Vec<u8> = self.rest.drain(..=i).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                if !self.event.is_empty() {
                    out.push((std::mem::take(&mut self.event), std::mem::take(&mut self.data)));
                }
            } else if let Some(e) = line.strip_prefix("event:") {
                self.event = e.trim().into();
            } else if let Some(d) = line.strip_prefix("data:") {
                self.data.push_str(d.trim_start());
            }
        }
        out
    }
}
/// Listen until `heard` has had enough, or nobody talks any more. The status, or 0 if there was no answer at all.
pub fn listen(url: &str, begins: impl FnOnce(Option<f64>), mut heard: impl FnMut(&str, &str) -> bool) -> u32 {
    // It says at least every thirty seconds that it is still there.
    let Ok(c) = call("GET", url, "Accept: text/event-stream", "", 50) else { return 0 };
    if c.status != 200 {
        return c.status;
    }
    begins(c.date);
    let mut ear = Ear::default();
    while let Ok(some) = c.more() {
        if some.is_empty() || ear.rest.len() > MOST || ear.data.len() > MOST {
            break;
        }
        if !ear.hear(&some).iter().all(|(e, d)| heard(e, d)) {
            break;
        }
    }
    c.status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_knows_where_to_ask() {
        assert_eq!(split("https://a.b/c/d?e=f"), Some((true, "a.b", 443, "/c/d?e=f")));
        assert_eq!(split("http://127.0.0.1:9123"), Some((false, "127.0.0.1", 9123, "/")));
        assert_eq!(split("nowhere"), None);
        assert_eq!([days(1970, 1, 1), days(2000, 3, 1), days(2026, 12, 29)], [0, 11017, 20816]);
    }
    #[test]
    fn events_come_in_pieces() {
        let mut e = Ear::default();
        assert_eq!(e.hear(b"event: put\nda"), []);
        assert_eq!(e.hear(b"ta: {\"a\":1}\r\n"), []);
        assert_eq!(e.hear(b"\nevent: keep-alive\ndata: null\n\nevent"), [("put".into(), "{\"a\":1}".into()), ("keep-alive".into(), "null".into())]);
    }
}
