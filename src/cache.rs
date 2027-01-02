use std::sync::{Arc, Weak};
#[derive(Default)]
struct SearchCache {
    fuzzy_enabled: bool,
    key: Vec<u16>,
    folded: String,
    flags: (bool, bool),
    valid: bool,
    result: Vec<usize>,
}
impl SearchCache {
    fn refresh(&mut self, h: &History, query: &[u16], only: bool, mask: bool) {
        if self.valid && self.key == query && self.flags == (only, mask) {
            return;
        }
        let folded = String::from_utf16_lossy(query).to_lowercase();
        let narrow = self.valid
            && self.flags == (only, mask)
            && !folded.contains(['#', '@', '~', ':', '+'])
            && folded.starts_with(&self.folded);
        if !narrow {
            self.result.clear();
            self.result.extend(0..h.0.len());
        }
        let today = if folded.contains("#today")
            || folded.contains("#yesterday")
            || folded.contains("#week")
        {
            local_day(now())
        } else {
            0
        };
        self.result.retain(|&i| {
            let c = &h.0[i];
            if only && !c.pin {
                return false;
            }
            if folded.is_empty() {
                return true;
            }
            if mask && c.private {
                return false;
            }
            folded.split_whitespace().all(|q| match q {
                "#image" | "#gambar" => c.format == 8,
                "#file" | "#berkas" => c.format == FILES,
                "#video" => c.video(),
                "#url" => is_link(&c.label),
                "#text" | "#teks" => c.format == 13,
                "#pin" => c.pin,
                "#today" => local_day(c.created) == today,
                "#yesterday" => local_day(c.created) == today - 1,
                "#week" => {
                    (today - (today + 3).rem_euclid(7)..=today).contains(&local_day(c.created))
                }
                "#email" => c.format == 13 && email_match(&c.label),
                "#sensitive" => c.private,
                "#temporary" => c.until.is_some(),
                "#large" => c.format != FILES && c.data.len() >= MB,
                "#duplicate" => c.copies > 1,
                _ if q.starts_with("app:") && q.len() > 4 => c
                    .source
                    .as_ref()
                    .is_some_and(|s| s.to_lowercase().replace(' ', "_").contains(&q[4..])),
                _ if q.starts_with("ext:") && q.len() > 4 => c.paths().is_some_and(|paths| {
                    paths.iter().any(|path| {
                        std::path::Path::new(path)
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case(&q[4..]))
                    })
                }),
                _ if q.starts_with("size:") => {
                    c.format != FILES && size_filter(c.data.len(), &q[5..])
                }
                "#work" => c.collection == 1,
                "#personal" => c.collection == 2,
                _ if q.starts_with("+=") => c.custom.as_deref() == Some(&q[2..]),
                _ if q.starts_with("@=") => c
                    .source
                    .as_deref()
                    .is_some_and(|s| s.to_lowercase().replace(' ', "_") == q[2..]),
                _ if q.starts_with('+') && q.len() > 1 => {
                    c.custom.as_deref().is_some_and(|s| s.starts_with(&q[1..]))
                }
                "#ideas" => c.collection == 3,
                _ if q.starts_with("on:") => iso_day(&q[3..]) == Some(local_day(c.created)),
                "#link" => is_link(&c.label),
                "#color" | "#warna" => hex_color(&c.label).is_some(),
                "#code" | "#kode" => is_code(&c.label),
                _ if q.starts_with('@') => c
                    .source
                    .as_deref()
                    .is_some_and(|s| s.contains(&q[1..]) || s.replace(' ', "_").contains(&q[1..])),
                _ if q.starts_with('~') => fuzzy(&c.label, &q[1..]),
                _ => {
                    c.alias.as_ref().is_some_and(|s| matches_label(s, q))
                        || matches_label(&c.label, q)
                        || self.fuzzy_enabled && fuzzy(&c.label, q)
                }
            })
        });
        if only {
            self.result.sort_by_key(|&i| h.0[i].rank);
        }
        self.folded = folded;
        self.key.clear();
        self.key.extend_from_slice(query);
        self.flags = (only, mask);
        self.valid = true;
    }
}
fn fuzzy(label: &str, q: &str) -> bool {
    let mut letters = label.chars().flat_map(char::to_lowercase);
    q.chars().all(|needle| letters.any(|c| c == needle))
}
#[test]
fn source_fuzzy_and_masking() {
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.source = Some("notepad".into());
    c.label = "Clipboard Manager".into();
    let mut h = History::default();
    h.add(c);
    for (q, n) in [
        ("@note #text ~clpm", 1),
        ("@browser", 0),
        ("clpm", 0),
        ("~xzc", 0),
    ] {
        let mut cache = SearchCache::default();
        cache.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, true);
        assert_eq!(cache.result.len(), n);
    }
    h.0[0].private = true;
    let mut cache = SearchCache::default();
    cache.refresh(&h, &"@note".encode_utf16().collect::<Vec<_>>(), false, true);
    assert!(cache.result.is_empty());
}
fn matches_label(label: &str, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    if label.is_ascii() {
        let needle = q.as_bytes();
        return q.is_ascii()
            && label
                .as_bytes()
                .windows(needle.len())
                .any(|w| w[0].to_ascii_lowercase() == needle[0] && w.eq_ignore_ascii_case(needle));
    }
    label.to_lowercase().contains(q)
}
// Weak keys keep a removed clipboard payload from being retained by a preview.
struct Mini {
    key: Weak<Payload>,
    width: usize,
    height: usize,
    bgra: Vec<u8>,
}
#[derive(Default)]
struct MiniCache(Vec<Mini>);
impl MiniCache {
    #[cfg(test)]
    fn get(&mut self, clip: &Clip) -> Option<&Mini> {
        self.scaled(clip, 192)
    }
    fn scaled(&mut self, clip: &Clip, dpi: u32) -> Option<&Mini> {
        self.0.retain(|t| t.key.strong_count() > 0);
        let key = Arc::downgrade(&clip.data);
        if let Some(i) = self.0.iter().position(|t| t.key.ptr_eq(&key)) {
            self.0[..=i].rotate_right(1);
            return self.0.first();
        }
        let mini = clip.data.read(|b| {
            let (w, h) = dib(b)?;
            let (w, h) = (w as usize, h as usize);
            let scale = ((96. / w as f64).min(76. / h as f64) * dpi.min(192) as f64 / 192.).min(1.);
            let width = ((w as f64 * scale) as usize).max(1);
            let height = ((h as f64 * scale) as usize).max(1);
            let pixel = b[14] as usize / 8;
            let stride = (w * pixel).next_multiple_of(4);
            let mut bgra = vec![0; 4 * width * height];
            for y in 0..height {
                let line = (2 * y + 1) * h / (2 * height);
                let sy = if b[11] & 128 != 0 { line } else { h - 1 - line };
                for x in 0..width {
                    let i = 40 + sy * stride + ((2 * x + 1) * w / (2 * width)) * pixel;
                    let j = (y * width + x) * 4;
                    bgra[j..j + 3].copy_from_slice(&b[i..i + 3])
                }
            }
            Some(Mini {
                key,
                width,
                height,
                bgra,
            })
        })??;
        self.0.truncate(ROWS - 1);
        self.0.insert(0, mini);
        self.0.first()
    }
}
#[cfg(test)]
mod cache_tests {
    use super::*;
    #[test]
    fn lazy_bounded() {
        let mut c = MiniCache::default();
        let mut clips = vec![];
        for i in 0..9 {
            let mut b = vec![0; 48];
            b[0] = 40;
            b[4] = 1;
            b[8] = 2;
            b[12] = 1;
            b[14] = 24;
            b[44] = i;
            clips.push(Clip::new(8, b).unwrap());
            let t = c.get(clips.last().unwrap()).unwrap();
            assert_eq!(t.bgra[0], i);
            assert_eq!((t.width, t.height), (1, 2));
        }
        assert_eq!(c.0.len(), ROWS);
        let last = clips.pop().unwrap();
        drop(clips);
        c.get(&last);
        assert_eq!(c.0.len(), 1);
    }
    #[test]
    fn query_cache() {
        let mut c = SearchCache::default();
        let mut h = History::default();
        h.add(Clip::new(13, vec![65, 0, 0, 0]).unwrap());
        c.refresh(&h, &[97], false, true);
        assert_eq!(c.result, [0]);
        let ptr = c.result.as_ptr();
        c.refresh(&h, &[97], false, true);
        assert_eq!(ptr, c.result.as_ptr());
        c.refresh(&h, &[97], true, true);
        assert!(c.result.is_empty());
        h.0[0].pin = true;
        c.valid = false;
        c.refresh(&h, &[97], true, true);
        assert_eq!(c.result, [0]);
    }
}
#[cfg(test)]
#[test]
fn smart_search() {
    let mut h = History::default();
    let mut s = SearchCache::default();
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.label = "https://example.com/notes".into();
    c.pin = true;
    h.add(c);
    for q in ["#l", "#link", "#link notes #pin", "notes example", "#image"] {
        s.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, true);
        assert_eq!(s.result.len(), usize::from(q != "#l" && q != "#image"));
    }
}

fn hex_color(s: &str) -> Option<u32> {
    let digits = s.trim().strip_prefix('#')?;
    if !matches!(digits.len(), 3 | 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(digits, 16).ok()?;
    Some(match digits.len() {
        3 => ((n & 0xf00) << 8 | (n & 0xf0) << 4 | (n & 15)) * 17,
        8 => n >> 8,
        _ => n,
    })
}
fn is_link(s: &str) -> bool {
    let s = s.trim_start();
    ["https://", "http://"]
        .iter()
        .any(|p| s.get(..p.len()).is_some_and(|v| v.eq_ignore_ascii_case(p)))
}
fn is_code(s: &str) -> bool {
    let s = s.trim_start();
    [
        "fn ",
        "pub fn ",
        "let ",
        "const ",
        "import ",
        "def ",
        "class ",
        "function ",
        "SELECT ",
        "<div",
        "<html",
        "#!/",
        "export ",
        "using ",
        "#include ",
        "impl ",
        "async fn ",
        "git ",
        "cargo ",
        "npm ",
    ]
    .iter()
    .any(|p| s.starts_with(p))
}
#[cfg(test)]
#[test]
fn formats() {
    assert_eq!(hex_color(" #Fa0 "), Some(0xffaa00));
    assert_eq!(hex_color("#141619ff"), Some(0x141619));
    assert_eq!(hex_color("#12345"), None);
    assert_eq!(hex_color("#🔥a"), None);
    assert!(is_link(" HTTPS://example.net"));
    assert!(is_code("fn main() {}"));
    assert!(!is_code("letter"));
}
#[cfg(test)]
#[test]
fn filter_preserves_mask() {
    let mut h = History::default();
    let mut cache = SearchCache::default();
    for (label, private) in [("#abc", false), ("#fff", true), ("let x = 1", false)] {
        let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
        c.label = label.into();
        c.private = private;
        h.0.push(c);
    }
    for (q, index) in [("#color", 0), ("#warna", 0), ("#code", 2), ("#kode", 2)] {
        cache.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, true);
        assert_eq!(cache.result, [index]);
    }
}

// Windows applies the local time zone at the capture instant, including DST.
#[cfg(windows)]
fn local_day(seconds: u64) -> i64 {
    use windows_sys::Win32::{Foundation::FILETIME, System::Time::*};
    let ticks = (seconds + 11644473600) * 10000000;
    let stamp = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    unsafe {
        let mut utc = std::mem::zeroed();
        let mut local = std::mem::zeroed();
        let mut adjusted = stamp;
        if FileTimeToSystemTime(&stamp, &mut utc) != 0
            && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) != 0
            && SystemTimeToFileTime(&local, &mut adjusted) != 0
        {
            let v = ((adjusted.dwHighDateTime as u64) << 32) | adjusted.dwLowDateTime as u64;
            return (v / 864000000000) as i64 - 134774;
        }
    }
    (seconds / 86400) as i64
}
#[cfg(not(windows))]
fn local_day(seconds: u64) -> i64 {
    (seconds / 86400) as i64
}
fn iso_day(s: &str) -> Option<i64> {
    if s.len() != 10 || !s.is_ascii() || s.as_bytes()[4] != b'-' || s.as_bytes()[7] != b'-' {
        return None;
    }
    let year = s[..4].parse::<i64>().ok()?;
    let month = s[5..7].parse::<usize>().ok()?.checked_sub(1)?;
    let day = s[8..].parse::<i64>().ok()?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if year < 1 || day < 1 || day > *lengths.get(month)? {
        return None;
    }
    let y = year - 1;
    Some(365 * y + y / 4 - y / 100 + y / 400 + lengths[..month].iter().sum::<i64>() + day - 719163)
}
#[test]
fn calendar_filter() {
    assert_eq!(iso_day("1970-01-01"), Some(0));
    assert_eq!(iso_day("2000-02-29"), Some(11016));
    assert_eq!(iso_day("2025-02-29"), None);
    let mut h = History::default();
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.collection = 1;
    c.pin = true;
    h.add(c);
    let mut cache = SearchCache::default();
    for (q, len) in [
        ("#work #today", 1),
        ("#personal", 0),
        ("#yesterday", 0),
        ("on:2000-02-29", 0),
    ] {
        cache.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, false);
        assert_eq!(cache.result.len(), len);
    }
}

fn clear_match(c: &Clip, tag: &str, t: u64) -> bool {
    !c.pin
        && match tag {
            "" => true,
            "#text" => c.format == 13,
            "#image" => c.format == 8,
            "#file" => c.format == FILES,
            "#video" => c.video(),
            "#old1" => t.saturating_sub(c.created) >= 3600,
            "#old24" => t.saturating_sub(c.created) >= 86400,
            _ => false,
        }
}
fn clean_url(s: &str) -> Option<String> {
    let s = s.trim();
    if !is_link(s) || s.contains(char::is_whitespace) {
        return None;
    }
    let (base, fragment) = s.split_at(s.find('#').unwrap_or(s.len()));
    let (path, query) = base.split_once('?')?;
    let mut changed = false;
    let mut kept = Vec::new();
    for part in query.split('&') {
        let key = part.split('=').next()?.to_ascii_lowercase();
        if key.starts_with("utm_")
            || matches!(
                key.as_str(),
                "gclid" | "fbclid" | "msclkid" | "dclid" | "mc_cid" | "mc_eid"
            )
        {
            changed = true
        } else {
            kept.push(part)
        }
    }
    changed.then(|| {
        format!(
            "{path}{}{}{fragment}",
            if kept.is_empty() { "" } else { "?" },
            kept.join("&")
        )
    })
}

#[test]
fn clean_url_preserves_destination() {
    assert_eq!(
        clean_url("https://test.invalid/p?a=1&utm_source=x&b=2&FBCLID=z#frag").as_deref(),
        Some("https://test.invalid/p?a=1&b=2#frag")
    );
    assert_eq!(
        clean_url("http://test.invalid/?gclid=abc").as_deref(),
        Some("http://test.invalid/")
    );
    for s in [
        "https://example.org/?id=1",
        "file:///a?utm_x=4",
        "http://a/#?gclid=x",
        "https://a/?gclid=x text",
    ] {
        assert!(clean_url(s).is_none())
    }
}
#[test]
fn quick_clear_never_removes_pins() {
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.created = 1;
    assert!(!clear_match(&c, "#old1", 3600));
    assert!(clear_match(&c, "#old1", 3601));
    assert!(clear_match(&c, "#text", 1));
    assert!(!clear_match(&c, "#video", 1));
    c.pin = true;
    for tag in ["", "#text", "#old1", "#old24"] {
        assert!(!clear_match(&c, tag, 90000))
    }
}
#[test]
fn fuzzy_mode_and_masked_results() {
    let mut h = History::default();
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.label = "VECTOR".into();
    h.add(c);
    let q = "vtr".encode_utf16().collect::<Vec<_>>();
    let mut cache = SearchCache {
        fuzzy_enabled: true,
        ..Default::default()
    };
    cache.refresh(&h, &q, false, true);
    assert_eq!(cache.result, [0]);
    h.0[0].private = true;
    cache.valid = false;
    cache.refresh(&h, &q, false, true);
    assert!(cache.result.is_empty());
}

fn size_filter(n: usize, q: &str) -> bool {
    let (op, part) = match q.as_bytes().first() {
        Some(b'>' | b'<' | b'=') => (q.as_bytes()[0], &q[1..]),
        _ => (b'=', q),
    };
    let (digits, mult) = if let Some(s) = part.strip_suffix("mb") {
        (s, MB)
    } else if let Some(s) = part.strip_suffix("kb") {
        (s, 1024)
    } else {
        (part.trim_end_matches('b'), 1)
    };
    let Some(size) = digits
        .parse::<usize>()
        .ok()
        .and_then(|v| v.checked_mul(mult))
    else {
        return false;
    };
    match op {
        b'>' => n > size,
        b'<' => n < size,
        _ => n == size,
    }
}
#[test]
fn advanced_tokens() {
    let mut h = History::default();
    let mut c = Clip::new(13, vec![65, 0, 0, 0]).unwrap();
    c.source = Some("Chrome".into());
    h.add(c.clone());
    h.add(c);
    h.add(file_clip(&[r"C:\Users\test\A.PDF".into()]).unwrap());
    let mut s = SearchCache::default();
    for (q, n) in [
        ("#duplicate app:chrome", 1),
        ("#week", 2),
        ("ext:pdf", 1),
        ("size:<5b", 1),
        ("size:>1mb", 0),
        ("size:>bad", 0),
        ("#large", 0),
    ] {
        s.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, true);
        assert_eq!(s.result.len(), n, "{q}");
    }
    assert!(!size_filter(33, "<18446744073709551615mb"));
}

fn markdown(text: &str) -> String {
    if is_link(text) && !text.contains(['\r', '\n', '<', '>']) {
        format!("<{text}>")
    } else {
        text.lines()
            .map(|s| format!("> {s}"))
            .collect::<Vec<_>>()
            .join("\r\n")
    }
}
#[test]
fn markdown_multiline() {
    assert_eq!(markdown("a\nb"), "> a\r\n> b");
    assert_eq!(markdown("https://example.com"), "<https://example.com>");
}
