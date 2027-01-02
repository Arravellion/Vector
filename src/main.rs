#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
fn main() {
    unsafe { desktop::run() }
}
#[cfg(not(windows))]
fn main() {
    println!("VECTOR requires Windows x64")
}

include!("geometry.rs");
include!("files.rs");
include!("images.rs");
include!("payload.rs");
include!("cache.rs");
include!("tools.rs");
include!("refine.rs");
include!("selection.rs");
include!("preferences.rs");
include!("release.rs");
include!("winv.rs");
include!("targets.rs");
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
const LIMIT: usize = 48 * 1024 * 1024;
const COUNT: usize = 25;
#[derive(Clone, PartialEq, Debug)]
struct Clip {
    format: u32,
    data: Arc<Payload>,
    label: Arc<str>,
    pin: bool,
    collection: u8,
    alias: Option<Arc<str>>,
    custom: Option<Arc<str>>,
    created: u64,
    until: Option<u64>,
    rank: u8,
    #[cfg(windows)]
    origin: Option<(usize, u32)>,
    private: bool,
    copies: u32,
    source: Option<Arc<str>>,
}
fn dib(b: &[u8]) -> Option<(i32, i32)> {
    let (w, h, len) = dib_dimensions(b)?;
    (40 + len <= b.len()).then_some((w, h))
}
fn dib_dimensions(b: &[u8]) -> Option<(i32, i32, usize)> {
    if b.len() < 40
        || b[..4] != 40u32.to_le_bytes()
        || b[12..14] != [1, 0]
        || !matches!(b[14], 24 | 32)
        || b[15] != 0
        || b[16..20] != [0; 4]
        || b[32..36] != [0; 4]
    {
        return None;
    }
    let w = i32::from_le_bytes(b[4..8].try_into().ok()?);
    let h = i32::from_le_bytes(b[8..12].try_into().ok()?).checked_abs()?;
    if !(1..=16384).contains(&w) || !(1..=16384).contains(&h) {
        return None;
    }
    let stride = (w as usize * b[14] as usize).div_ceil(32) * 4;
    Some((w, h, stride * h as usize))
}
impl Clip {
    fn new(format: u32, mut data: Vec<u8>) -> Option<Self> {
        if data.len() > LIMIT {
            return None;
        }
        let label = match format {
            FILES => file_label(&file_list(&data)?),
            13 => {
                let units: Vec<_> = data
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .take_while(|v| *v != 0)
                    .collect();
                if units.len() > 65536 || units.is_empty() || units.len() * 2 + 2 > data.len() {
                    return None;
                }
                data.truncate(units.len() * 2 + 2);
                String::from_utf16_lossy(&units).replace(['\n', '\r', '\t'], " ")
            }
            8 => {
                let (w, h) = dib(&data)?;
                format!("{w} × {h} px")
            }
            _ => return None,
        };
        Some(Self {
            format,
            data: Arc::new(Payload::new(data)),
            source: None,
            copies: 1,
            collection: 0,
            alias: None,
            custom: None,
            private: format == 13 && sensitive(&label),
            created: now(),
            until: None,
            rank: 0,
            #[cfg(windows)]
            origin: None,
            label: label.into(),
            pin: false,
        })
    }
}
#[derive(Default)]
struct Inbox(std::collections::VecDeque<Clip>);
impl Inbox {
    fn push(&mut self, clip: Clip, p: &Prefs) {
        if clip.data.len() > p.single() {
            return;
        }
        let mut bytes = self.0.iter().map(|c| c.data.len()).sum::<usize>() + clip.data.len();
        while self.0.len() >= p.count() || bytes > p.limit() {
            let Some(old) = self.0.pop_front() else {
                return;
            };
            bytes -= old.data.len();
        }
        self.0.push_back(clip);
    }
}
#[derive(Clone, Default)]
struct History(Vec<Clip>);
impl History {
    fn clear_unpinned(&mut self) {
        self.0.retain(|c| c.pin)
    }
    #[cfg(test)]
    fn add(&mut self, clip: Clip) -> bool {
        self.insert_clip(clip, &Prefs::default())
    }
    fn insert_clip(&mut self, mut clip: Clip, p: &Prefs) -> bool {
        let duplicate = self
            .0
            .iter()
            .position(|c| c.format == clip.format && c.data == clip.data);
        let mut slots = 1;
        let mut bytes = clip.data.len();
        for (i, c) in self.0.iter().enumerate() {
            if c.pin && Some(i) != duplicate {
                slots += 1;
                bytes += c.data.len();
            }
        }
        if slots > p.count() || bytes > p.limit() {
            return false;
        }
        if let Some(i) = duplicate {
            if self.0[i].pin {
                self.arrange(i, i);
            }
            let old = self.0.remove(i);
            clip.rank = old.rank;
            clip.copies = old.copies.saturating_add(1);
            clip.pin = old.pin;
            clip.until = old.until;
            clip.collection = old.collection;
            clip.alias = old.alias;
            clip.custom = old.custom;
            clip.data = old.data;
            clip.label = old.label;
        }
        self.0.insert(0, clip);
        self.fit(p);
        true
    }
    fn encode(&self) -> Option<Vec<u8>> {
        self.archive(false)
    }
    fn archive(&self, session: bool) -> Option<Vec<u8>> {
        let labels = !session && self.0.iter().any(|c| c.pin && c.alias.is_some());
        let named = labels || (!session && self.0.iter().any(|c| c.pin && c.custom.is_some()));
        let mut b = if session {
            b"VCH2"
        } else if labels {
            b"VCP4"
        } else if named {
            b"VCP3"
        } else {
            b"VCP2"
        }
        .to_vec();
        let slots = if session {
            (0..self.0.len()).collect()
        } else {
            self.pinned_indices()
        };
        for i in slots {
            let c = &self.0[i];
            if session {
                if c.pin
                    || c.until.is_some()
                    || c.private
                    || !matches!(c.format, 8 | 13)
                    || b.len() + 14 + c.data.len() > 4 * MB
                {
                    continue;
                }
            } else if !c.pin {
                continue;
            }
            b.extend([c.format as u8, c.collection]);
            b.extend(c.created.to_le_bytes());
            if named {
                let name = c.custom.as_deref().unwrap_or("");
                b.push(u8::try_from(name.len()).ok()?);
                b.extend(name.as_bytes());
            }
            if labels {
                let name = c.alias.as_deref().unwrap_or("");
                b.push(u8::try_from(name.len()).ok()?);
                b.extend(name.as_bytes());
            }
            b.extend((c.data.len() as u32).to_le_bytes());
            c.data.read(|data| b.extend_from_slice(data))?;
        }
        Some(b)
    }
    fn decode(b: &[u8]) -> Option<Self> {
        Self::unpack(b, false)
    }
    fn unpack(b: &[u8], session: bool) -> Option<Self> {
        if session && b.len() > 4 * MB {
            return None;
        }
        let legacy = !session && b.starts_with(b"RLY1");
        let labels = !session && b.starts_with(b"VCP4");
        let named = labels || !session && b.starts_with(b"VCP3");
        let mut b = if legacy || named {
            &b[4..]
        } else {
            b.strip_prefix(if session { b"VCH2" } else { b"VCP2" })?
        };
        let mut h = Self::default();
        let mut size = 0;
        while !b.is_empty() {
            let format = b[0] as u32;
            let (collection, created) = if legacy {
                (0, now())
            } else {
                let group = *b.get(1)?;
                if group > 3 || session && (group != 0 || !matches!(format, 8 | 13)) {
                    return None;
                }
                let timestamp = u64::from_le_bytes(b.get(2..10)?.try_into().ok()?);

                (group, timestamp.min(now()))
            };
            let mut offset = if legacy { 1 } else { 10 };
            let mut custom = None;
            if named {
                let len = *b.get(offset)? as usize;
                offset += 1;
                if len > 0 {
                    if collection != 0 {
                        return None;
                    }
                    let name = std::str::from_utf8(b.get(offset..offset + len)?).ok()?;
                    custom = Some(collection_name(name)?.into());
                    offset += len;
                }
            }
            let mut alias = None;
            if labels {
                let len = *b.get(offset)? as usize;
                offset += 1;
                if len > 0 {
                    let name = std::str::from_utf8(b.get(offset..offset + len)?).ok()?;
                    if name.chars().count() > 24 || name.chars().any(char::is_control) {
                        return None;
                    }
                    alias = Some(Arc::from(name));
                    offset += len;
                }
            }
            let n = u32::from_le_bytes(b.get(offset..offset + 4)?.try_into().ok()?) as usize;
            b = &b[offset + 4..];
            size += n;
            if size > LIMIT || h.0.len() >= COUNT {
                return None;
            }
            let mut c = Clip::new(format, b.get(..n)?.to_vec())?;
            if session && c.private {
                return None;
            }
            c.created = created;
            c.collection = collection;
            c.alias = alias;
            c.custom = custom;
            c.pin = !session;
            h.0.push(c);
            b = &b[n..];
        }
        Some(h)
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn bounded_inbox_keeps_newest_in_order() {
        let mut p = Prefs::default();
        p.v[12] = 1;
        p.v[13] = 1;
        let mut queue = Inbox::default();
        for i in 0..15 {
            queue.push(clip(&i.to_string()), &p);
        }
        assert_eq!(queue.0.len(), 10);
        assert_eq!(&*queue.0[0].label, "5");
        let mut h = History::default();
        for c in queue.0.drain(..) {
            assert!(h.insert_clip(c, &p));
        }
        assert_eq!(&*h.0[0].label, "14");
        for s in ["a", "b", "c"] {
            let mut c = clip(s);
            c.data = Arc::new(Payload::new(vec![0; 2 * MB]));
            queue.push(c, &p);
        }
        assert_eq!(queue.0.len(), 2);
        assert_eq!(&*queue.0[0].label, "b");
    }
    #[test]
    fn duplicate_preserves_pin_and_buffer_at_capacity() {
        let mut p = Prefs::default();
        p.v[12] = 1;
        let mut h = History::default();
        for i in 0..p.count() {
            let mut c = clip(&i.to_string());
            c.pin = true;
            assert!(h.insert_clip(c, &p));
        }
        let data = h.0[9].data.clone();
        assert!(!h.insert_clip(clip("other"), &p));
        assert!(h.insert_clip(clip("0"), &p));
        assert!(Arc::ptr_eq(&h.0[0].data, &data) && h.0[0].pin);
    }
    #[test]
    fn incremental_search_backspace_mask_and_surrogates() {
        let mut cache = SearchCache::default();
        let mut h = History(vec![
            clip("Alpha"),
            clip("ALTO"),
            clip("Á🦀"),
            clip("Alpha private"),
        ]);
        h.0[3].private = true;
        for (q, expected) in [
            ("a", vec![0, 1]),
            ("alP", vec![0]),
            ("al", vec![0, 1]),
            ("á", vec![2]),
            ("á🦀", vec![2]),
        ] {
            cache.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, true);
            assert_eq!(cache.result, expected);
        }
        cache.refresh(&h, &[0xd83e], false, true);
        assert!(cache.result.is_empty());
        cache.refresh(&h, &[0xd83e, 0xdd80], false, true);
        assert_eq!(cache.result, [2]);
        cache.refresh(&h, &[97], false, false);
        assert_eq!(cache.result, [0, 1, 3]);
    }
    use super::*;
    fn clip(s: &str) -> Clip {
        Clip::new(
            13,
            s.encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect(),
        )
        .unwrap()
    }
    #[test]
    fn retention() {
        let mut h = History::default();
        h.add(clip("A"));
        h.0[0].pin = true;
        for i in 0..40 {
            h.add(clip(&i.to_string()));
        }
        assert_eq!(h.0.len(), 25);
        assert!(h.0[24].pin);
        h.add(clip("A"));
        assert!(h.0[0].pin);
        assert_eq!(h.0.len(), 25)
    }
    #[test]
    fn pins_only() {
        let mut h = History::default();
        h.add(clip("ÁBC 🦀"));
        h.0[0].pin = true;
        h.add(clip("private"));
        let b = h.encode().unwrap();
        assert_eq!(History::decode(&b).unwrap().encode().unwrap(), b);
        let mut search = SearchCache::default();
        search.refresh(&h, &"ábc".encode_utf16().collect::<Vec<_>>(), true, false);
        assert_eq!(search.result, [1]);
        assert!(History::decode(&b[..b.len() - 1]).is_none())
    }
    #[test]
    fn invalid() {
        assert!(Clip::new(13, vec![1, 0]).is_none());
        assert!(History::decode(b"RLY1\x08").is_none());
        assert!(dib(&[0; 40]).is_none())
    }
    #[test]
    fn bitmap() {
        let mut b = vec![0; 44];
        b[0] = 40;
        b[4] = 1;
        b[8] = 1;
        b[12] = 1;
        b[14] = 24;
        assert_eq!(dib(&b), Some((1, 1)));
        b.pop();
        assert!(dib(&b).is_none())
    }
    #[test]
    fn full() {
        let mut h = History::default();
        for i in 0..25 {
            h.add(clip(&i.to_string()));
            h.0[0].pin = true
        }
        assert!(!h.add(clip("other")));
        assert_eq!(h.0.len(), 25)
    }

    #[test]
    fn clear() {
        let mut h = History::default();
        h.add(clip("keep"));
        h.0[0].pin = true;
        h.add(clip("remove"));
        h.clear_unpinned();
        assert_eq!(h.0.len(), 1);
        assert_eq!(&*h.0[0].label, "keep");
    }
    #[test]
    fn memory_budget() {
        let mut h = History::default();
        let mut large = clip("keep");
        large.data = Arc::new(Payload::new(vec![0; LIMIT]));
        large.pin = true;
        h.add(large);
        assert!(!h.add(clip("next")));
        assert_eq!(h.0.len(), 1);
        h.0[0].pin = false;
        assert!(h.add(clip("next")));
        assert_eq!(h.0.len(), 1);
    }
    #[test]
    fn text_limit() {
        assert!(Clip::new(13, vec![1; 131076]).is_none());
        assert_eq!(
            Clip::new(13, vec![65, 0, 0, 0, 77, 0])
                .unwrap()
                .data
                .read(|b| b.to_vec())
                .unwrap(),
            [65, 0, 0, 0]
        );
    }
}

#[test]
fn archives_are_separate_and_migrate() {
    let old = b"RLY1\x0d\x04\0\0\0A\0\0\0";
    let mut h = History::decode(old).unwrap();
    h.0[0].collection = 2;
    h.add(Clip::new(13, vec![65, 0, 0, 0]).unwrap());
    assert_eq!(h.0[0].collection, 2);
    let mut c = Clip::new(13, vec![66, 0, 0, 0]).unwrap();
    c.created = 100;
    h.add(c);
    let mut private = Clip::new(13, vec![67, 0, 0, 0]).unwrap();
    private.private = true;
    h.add(private);
    let b = h.archive(true).unwrap();
    assert!(History::decode(&b).is_none());
    assert!(History::unpack(&b[..b.len() - 1], true).is_none());
    let s = History::unpack(&b, true).unwrap();
    assert_eq!(s.0.len(), 1);
    assert_eq!(s.0[0].created, 100);
    assert!(!s.0[0].pin);
    let mut pins = h.encode().unwrap();
    assert_eq!(History::decode(&pins).unwrap().0[0].collection, 2);
    pins[5] = 9;
    assert!(History::decode(&pins).is_none());
    let mut prefs = Prefs::default();
    prefs.remember = true;
    let mut b = prefs.bytes();
    assert!(Prefs::parse(&b).unwrap().remember);
    b.truncate(39);
    b[..4].copy_from_slice(b"RLY3");
    assert!(!Prefs::parse(&b).unwrap().remember);
}
