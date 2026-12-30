//! As much of JSON as the park needs.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Text(String),
    List(Vec<Json>),
    Map(BTreeMap<String, Json>),
}
impl Json {
    pub fn parse(s: &str) -> Option<Json> {
        let mut r = Reader { s: s.as_bytes(), i: 0 };
        let v = r.value(0)?;
        r.space();
        (r.i == r.s.len()).then_some(v)
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Map(m) = self { m.get(key) } else { None }
    }
    pub fn text(&self, key: &str) -> Option<&str> {
        if let Some(Json::Text(s)) = self.get(key) { Some(s) } else { None }
    }
    pub fn num(&self, key: &str) -> Option<f64> {
        if let Some(Json::Num(n)) = self.get(key) { Some(*n) } else { None }
    }
    /// Put something in this place, or with `Null` take away what is there.
    pub fn put(&mut self, path: &[&str], v: Json) {
        let Some((first, rest)) = path.split_first() else {
            *self = v;
            return;
        };
        if !matches!(self, Json::Map(_)) {
            *self = Json::Map(BTreeMap::new());
        }
        let Json::Map(m) = self else { return };
        if rest.is_empty() && v == Json::Null {
            m.remove(*first);
        } else {
            m.entry(first.to_string()).or_insert(Json::Null).put(rest, v);
        }
    }
}
/// In quotes.
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if (c as u32) < 32 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out + "\""
}

struct Reader<'a> {
    s: &'a [u8],
    i: usize,
}
impl Reader<'_> {
    fn space(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
    }
    fn next(&mut self) -> Option<u8> {
        self.space();
        let c = *self.s.get(self.i)?;
        self.i += 1;
        Some(c)
    }
    fn word(&mut self, w: &str, v: Json) -> Option<Json> {
        self.s[self.i..].starts_with(w.as_bytes()).then(|| self.i += w.len())?;
        Some(v)
    }
    /// It comes from outside: nothing in it may go on for ever.
    fn value(&mut self, deep: u32) -> Option<Json> {
        self.space();
        if deep > 32 {
            return None;
        }
        match self.s.get(self.i)? {
            b'n' => self.word("null", Json::Null),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'"' => self.string().map(Json::Text),
            b'[' => {
                self.i += 1;
                let mut all = vec![];
                self.space();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Some(Json::List(all));
                }
                loop {
                    all.push(self.value(deep + 1)?);
                    match self.next()? {
                        b',' => {}
                        b']' => return Some(Json::List(all)),
                        _ => return None,
                    }
                }
            }
            b'{' => {
                self.i += 1;
                let mut all = BTreeMap::new();
                self.space();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Some(Json::Map(all));
                }
                loop {
                    self.space();
                    let k = self.string()?;
                    if self.next()? != b':' {
                        return None;
                    }
                    all.insert(k, self.value(deep + 1)?);
                    match self.next()? {
                        b',' => {}
                        b'}' => return Some(Json::Map(all)),
                        _ => return None,
                    }
                }
            }
            _ => {
                let from = self.i;
                while self.s.get(self.i).is_some_and(|c| matches!(c, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) {
                    self.i += 1;
                }
                std::str::from_utf8(&self.s[from..self.i]).ok()?.parse().ok().map(Json::Num)
            }
        }
    }
    fn hex(&mut self) -> Option<u32> {
        let h = std::str::from_utf8(self.s.get(self.i..self.i + 4)?).ok()?;
        self.i += 4;
        u32::from_str_radix(h, 16).ok()
    }
    fn string(&mut self) -> Option<String> {
        if *self.s.get(self.i)? != b'"' {
            return None;
        }
        self.i += 1;
        let mut out: Vec<u8> = vec![];
        loop {
            let c = *self.s.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let e = *self.s.get(self.i)?;
                    self.i += 1;
                    let c = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let mut c = self.hex()?;
                            if (0xd800..0xdc00).contains(&c) && self.s[self.i..].starts_with(b"\\u") {
                                self.i += 2;
                                c = 0x10000 + ((c - 0xd800) << 10) + (self.hex()?.wrapping_sub(0xdc00) & 0x3ff);
                            }
                            char::from_u32(c).unwrap_or('\u{fffd}')
                        }
                        e => e as char,
                    };
                    out.extend(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c => out.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_what_the_server_says() {
        let j = Json::parse(r#" {"path":"/a","data":{"name":"M\u01b0\u1edbp \"\ud83d\ude3a\"","seen":1.5e3,"l":[1,null,true],"e":{},"n":[]}} "#).unwrap();
        let d = j.get("data").unwrap();
        assert_eq!((j.text("path"), d.text("name"), d.num("seen")), (Some("/a"), Some("Mướp \"😺\""), Some(1500.0)));
        assert_eq!(d.get("l"), Some(&Json::List(vec![Json::Num(1.0), Json::Null, Json::Bool(true)])));
        let s = "a\"\\\n ướ 😺";
        assert_eq!(Json::parse(&quote(s)), Some(Json::Text(s.into())));
    }
    #[test]
    fn nonsense_is_nothing() {
        for s in ["", "{", "[1,", "{\"a\"}", "\"\\u12", "\"\\ud83d\\u", "tru", "1 2", "{\"a\":1,}", "\"\u{0}", "-"] {
            assert_eq!(Json::parse(s), None, "{s}");
        }
        assert_eq!(Json::parse(&"[".repeat(100_000)), None);
    }
    #[test]
    fn it_puts_things_in_their_places() {
        let mut j = Json::Null;
        j.put(&["a", "seen"], Json::Num(1.0));
        j.put(&["b"], Json::Bool(true));
        assert_eq!(j.get("a").and_then(|a| a.num("seen")), Some(1.0));
        j.put(&["a"], Json::Null);
        j.put(&["c"], Json::Null);
        assert_eq!(j, Json::parse("{\"b\":true}").unwrap());
        j.put(&[], Json::Null);
        assert_eq!(j, Json::Null);
    }
}
