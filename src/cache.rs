use std::sync::{Arc, Weak};
#[derive(Default)]
struct SearchCache {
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
            && !folded.contains(['#', '@', '~'])
            && folded.starts_with(&self.folded);
        if !narrow {
            self.result.clear();
            self.result.extend(0..h.0.len());
        }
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
                "#link" => is_link(&c.label),
                "#color" | "#warna" => hex_color(&c.label).is_some(),
                "#code" | "#kode" => is_code(&c.label),
                _ if q.starts_with('@') => c
                    .source
                    .as_deref()
                    .is_some_and(|s| s.contains(&q[1..]) || s.replace(' ', "_").contains(&q[1..])),
                _ if q.starts_with('~') => fuzzy(&c.label, &q[1..]),
                _ => matches_label(&c.label, q),
            })
        });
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
    fn get(&mut self, clip: &Clip) -> Option<&Mini> {
        self.0.retain(|t| t.key.strong_count() > 0);
        let key = Arc::downgrade(&clip.data);
        if let Some(i) = self.0.iter().position(|t| t.key.ptr_eq(&key)) {
            self.0[..=i].rotate_right(1);
            return self.0.first();
        }
        let mini = clip.data.read(|b| {
            let (w, h) = dib(b)?;
            let (w, h) = (w as usize, h as usize);
            let scale = (96. / w as f64).min(76. / h as f64).min(1.);
            let width = ((w as f64 * scale) as usize).max(1);
            let height = ((h as f64 * scale) as usize).max(1);
            let pixel = b[14] as usize / 8;
            let stride = (w * pixel).next_multiple_of(4);
            let mut bgra = vec![0; 4 * width * height];
            for y in 0..height {
                let line = y * h / height;
                let sy = if b[11] & 128 != 0 { line } else { h - 1 - line };
                for x in 0..width {
                    let i = 40 + sy * stride + (x * w / width) * pixel;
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
        self.0.truncate(5);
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
        }
        assert_eq!(c.0.len(), 6);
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
