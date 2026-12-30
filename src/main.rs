#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
fn main() {
    unsafe { desktop::run() }
}
#[cfg(not(windows))]
fn main() {
    println!("Relay requires Windows x64")
}

include!("geometry.rs");
include!("payload.rs");
include!("cache.rs");
include!("preferences.rs");
include!("winv.rs");
include!("targets.rs");
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
const LIMIT: usize = 16 * 1024 * 1024;
const COUNT: usize = 25;
#[derive(Clone, PartialEq, Debug)]
struct Clip {
    format: u32,
    data: Arc<Payload>,
    label: Arc<str>,
    pin: bool,
    created: u64,
    private: bool,
}
fn dib(b: &[u8]) -> Option<(i32, i32)> {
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
    (40 + stride * h as usize <= b.len()).then_some((w, h))
}
impl Clip {
    fn new(format: u32, mut data: Vec<u8>) -> Option<Self> {
        if data.len() > LIMIT {
            return None;
        }
        let label = match format {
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
            private: format == 13 && sensitive(&label),
            created: now(),
            label: label.into(),
            pin: false,
        })
    }
}
#[derive(Clone, Default)]
struct History(Vec<Clip>);
impl History {
    fn clear_unpinned(&mut self) {
        self.0.retain(|c| c.pin)
    }
    fn add(&mut self, mut clip: Clip) -> bool {
        if let Some(i) = self
            .0
            .iter()
            .position(|c| c.format == clip.format && c.data == clip.data)
        {
            clip.pin = self.0.remove(i).pin
        }
        let mut bytes = clip.data.len() + self.0.iter().map(|c| c.data.len()).sum::<usize>();
        if self
            .0
            .iter()
            .filter(|c| c.pin)
            .map(|c| c.data.len())
            .sum::<usize>()
            + clip.data.len()
            > LIMIT
        {
            return false;
        }
        while bytes > LIMIT || self.0.len() >= COUNT {
            let Some(i) = self.0.iter().rposition(|c| !c.pin) else {
                return false;
            };
            bytes -= self.0.remove(i).data.len()
        }
        self.0.insert(0, clip);
        true
    }
    fn visible(&self, q: &str, only: bool) -> Vec<usize> {
        let q = q.to_lowercase();
        self.0
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                (!only || c.pin) && (q.is_empty() || c.label.to_lowercase().contains(&q))
            })
            .map(|(i, _)| i)
            .collect()
    }
    fn encode(&self) -> Option<Vec<u8>> {
        let mut b = b"RLY1".to_vec();
        for c in self.0.iter().filter(|c| c.pin) {
            b.push(c.format as u8);
            b.extend((c.data.len() as u32).to_le_bytes());
            c.data.read(|data| b.extend_from_slice(data))?;
        }
        Some(b)
    }
    fn decode(b: &[u8]) -> Option<Self> {
        let mut b = b.strip_prefix(b"RLY1")?;
        let mut h = Self::default();
        let mut size = 0;
        while !b.is_empty() {
            let n = u32::from_le_bytes(b.get(1..5)?.try_into().ok()?) as usize;
            size += n;
            if size > LIMIT || h.0.len() >= COUNT {
                return None;
            }
            let mut c = Clip::new(b[0] as u32, b.get(5..5 + n)?.to_vec())?;
            c.pin = true;
            h.0.push(c);
            b = &b[5 + n..];
        }
        Some(h)
    }
}
#[cfg(test)]
mod tests {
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
        assert_eq!(h.visible("ábc", true), [1]);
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
