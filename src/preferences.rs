const CENTERED: usize = 2;
const MB: usize = 1024 * 1024;
const SHORTCUTS: [&str; 4] = [
    "Ctrl + Alt + V",
    "Ctrl + Shift + V",
    "Alt + V",
    "Ctrl + Alt + C",
];
const COUNTS: [usize; 3] = [25, 10, 20];
const SIZES: [usize; 4] = [48, 4, 8, 16];
const SINGLE: [usize; 5] = [40, 1, 4, 8, 16];
const TIMEOUT: [u64; 4] = [0, 15, 60, 720];
const OPTIONS: [usize; 24] = [
    4, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 3, 4, 5, 4, 1, 1, 4, 2, 2, 2, 2, 3,
];
#[derive(Clone, Default, PartialEq, Debug)]
struct Prefs {
    v: [usize; 24],
    x: i32,
    y: i32,
    placed: bool,
    indonesian: bool,
    fuzzy: bool,
    pin_lock: bool,
    clear_lock: bool,
    expire_private: bool,
    hide_age: bool,
    hide_app: bool,
    remember: bool,
}
impl Prefs {
    fn bytes(&self) -> Vec<u8> {
        let mut out = b"RLY5".to_vec();
        out.extend(self.v.map(|n| n as u8));
        out.extend(self.x.to_le_bytes());
        out.extend(self.y.to_le_bytes());
        out.push(self.placed as u8);
        out.extend([
            self.indonesian as u8,
            0,
            self.remember as u8,
            self.fuzzy as u8
                | ((self.pin_lock as u8) << 1)
                | ((self.clear_lock as u8) << 2)
                | ((self.expire_private as u8) << 3)
                | ((self.hide_age as u8) << 4)
                | ((self.hide_app as u8) << 5),
        ]);
        out
    }
    fn parse(b: &[u8]) -> Option<Self> {
        let mut p = Self::default();
        match (b.get(..4)?, b.len()) {
            (b"RLY2", 37) => {}
            (b"RLY3", 39) | (b"RLY4", 40) | (b"RLY5", 41)
                if b[37] <= 1 && b[38] < 3 && b.get(39).is_none_or(|&v| v < 2) =>
            {
                p.remember = b.get(39) == Some(&1);
                p.indonesian = b[37] == 1;
                if let Some(&flags) = b.get(40) {
                    if flags > 63 {
                        return None;
                    }
                    p.fuzzy = flags & 1 == 1;
                    p.pin_lock = flags & 2 != 0;
                    p.clear_lock = flags & 4 != 0;
                    p.expire_private = flags & 8 != 0;
                    p.hide_age = flags & 16 != 0;
                    p.hide_app = flags & 32 != 0;
                }
            }
            _ => return None,
        }
        for (i, n) in b[4..28].iter().enumerate() {
            if *n as usize >= OPTIONS[i] {
                return None;
            }
            p.v[i] = *n as usize;
        }
        p.x = i32::from_le_bytes(b[28..32].try_into().ok()?);
        p.y = i32::from_le_bytes(b[32..36].try_into().ok()?);
        p.placed = b[36] == 1;
        Some(p)
    }
    fn scale(&self, dpi: u32) -> u32 {
        ((dpi * 83 + 48) / 96).max(1)
    }
    fn tr(&self, en: &'static str, id: &'static str) -> &'static str {
        if self.indonesian {
            id
        } else {
            en
        }
    }
    fn count(&self) -> usize {
        COUNTS[self.v[12]]
    }
    fn limit(&self) -> usize {
        SIZES[self.v[13]] * MB
    }
    fn single(&self) -> usize {
        self.limit().min(SINGLE[self.v[14]] * MB)
    }
    fn position(
        &self,
        mouse: (i32, i32),
        area: (i32, i32, i32, i32),
        size: (i32, i32),
    ) -> (i32, i32) {
        let (l, t, r, b) = area;
        let (w, h) = size;
        let (x, y) = match self.v[18] {
            0 if self.placed => (self.x, self.y),
            CENTERED => (l + (r - l - w) / 2, t + (b - t - h) / 2),
            _ => (mouse.0 - 42, mouse.1 - 24),
        };
        (x.min(r - w).max(l), y.min(b - h).max(t))
    }
}
fn sensitive(s: &str) -> bool {
    let t = s.trim();
    let lo = t.to_ascii_lowercase();
    [
        "-----begin ",
        "ghp_",
        "github_pat_",
        "sk-",
        "bearer ",
        "api_key",
        "password=",
        "password:",
        "passwd=",
        "authorization:",
        "api-key:",
        "api_key=",
        "client_secret",
        "access_token",
        "refresh_token",
        "otp:",
        "otp ",
        "one-time code",
        "verification code",
        "kode verifikasi",
        "xoxp-",
        "gho_",
        "ghs_",
        "glpat-",
        "token=",
        "akia",
        "xoxb-",
    ]
    .iter()
    .any(|x| lo.contains(x))
        || (t.split('.').count() == 3 && t.starts_with("eyJ"))
        || (t
            .chars()
            .all(|c| c.is_ascii_digit() || c == ' ' || c == '-')
            && matches!(t.bytes().filter(u8::is_ascii_digit).count(),4..=8|13..=19))
}
impl History {
    fn fit(&mut self, p: &Prefs) {
        let mut bytes = self.0.iter().map(|c| c.data.len()).sum::<usize>();
        while self.0.len() > p.count() || bytes > p.limit() {
            let Some(i) = self.0.iter().rposition(|c| !c.pin) else {
                break;
            };
            bytes -= self.0.remove(i).data.len();
        }
    }
    fn expire(&mut self, p: &Prefs, now: u64) {
        let age = TIMEOUT[p.v[15]] * 60;
        if age > 0 {
            self.0
                .retain(|c| c.pin || now.saturating_sub(c.created) < age)
        }
    }
}
#[cfg(test)]
mod pref_tests {
    use super::*;
    #[test]
    fn placement() {
        let mut p = Prefs {
            x: -640,
            y: 84,
            placed: true,
            ..Default::default()
        };
        let pos = |p: &Prefs| p.position((100, 120), (-1280, 0, 0, 960), (440, 530));
        assert_eq!(pos(&p), (-640, 84));
        p.v[18] = 2;
        assert_eq!(pos(&p), (-860, 215));
        p.v[18] = 1;
        assert_eq!(pos(&p), (-440, 96));
        p.v[18] = 0;
        assert_eq!(p.position((5, 6), (0, 0, 1920, 1080), (440, 530)), (0, 84));
    }
    #[test]
    fn preferences() {
        let mut p = Prefs::default();
        p.v[18] = 2;
        p.x = -750;
        let mut b = p.bytes();
        assert_eq!(Prefs::parse(&b), Some(p));
        b[4] = 255;
        assert!(Prefs::parse(&b).is_none());
        assert!(Prefs::parse(&b[..10]).is_none())
    }
    #[test]
    fn masking() {
        assert!(sensitive("Bearer test"));
        assert!(sensitive("123 456"));
        assert!(!sensitive("VECTOR"))
    }
    #[test]
    fn limits() {
        let mut p = Prefs::default();
        p.v[12] = 1;
        p.v[15] = 1;
        let mut h = History::default();
        for i in 1..=20 {
            let mut c = Clip::new(13, vec![i, 0, 0, 0]).unwrap();
            c.created = 0;
            c.pin = i == 1;
            h.add(c);
        }
        h.fit(&p);
        assert_eq!(h.0.len(), 10);
        h.expire(&p, 900);
        assert_eq!(h.0.len(), 1);
        assert!(h.0[0].pin)
    }
}

fn menu_items(page: usize) -> &'static [usize] {
    match page {
        0 => &[5, 0, 47, 1, 2, 3, 4, 37, 31, 51],
        1 => &[43, 6, 7, 8, 9, 38, 40, 41, 30],
        2 => &[12, 13, 14, 15, 36, 16, 17, 10, 11],
        3 => &[18, 19, 20, 21, 22, 23, 44, 45, 39, 49, 34],
        _ => &[24, 25, 33, 35, 46, 48, 50, 42, 28, 29],
    }
}
fn menu_height(page: usize) -> i32 {
    (FOOT - 136) / menu_items(page).len() as i32
}
fn menu_row(page: usize, y: i32) -> Option<usize> {
    if !(136..FOOT).contains(&y) {
        return None;
    }
    let row = ((y - 136) / menu_height(page)) as usize;
    (row < menu_items(page).len()).then_some(row)
}
#[cfg(test)]
#[test]
fn winv_settings() {
    let mut p = Prefs::default();
    assert_eq!(Prefs::parse(&p.bytes()).unwrap().v[5], 0);
    p.v[5] = 1;
    assert_eq!(Prefs::parse(&p.bytes()), Some(p));
    for page in 0..5 {
        for (j, _) in menu_items(page).iter().enumerate() {
            for delta in [0, menu_height(page) - 1] {
                assert_eq!(
                    menu_row(page, 136 + j as i32 * menu_height(page) + delta),
                    Some(j)
                )
            }
        }
    }
    assert_eq!(menu_row(0, 495), None);
    assert_eq!(menu_row(0, 136), Some(0));
}

#[cfg(test)]
#[test]
fn migrate_panel_preferences() {
    let mut p = Prefs::default();
    p.v[5] = 1;
    p.x = -400;
    p.placed = true;
    let mut old = p.bytes();
    old.truncate(37);
    old[..4].copy_from_slice(b"RLY2");
    assert_eq!(Prefs::parse(&old), Some(p.clone()));
    assert_eq!(p.tr("English", "Indonesia"), "English");
    assert_eq!(
        (px(WIDTH, p.scale(96)), px(HEIGHT, p.scale(96))),
        (360, 400)
    );
    p.indonesian = true;
    for size in 0..3 {
        let mut legacy = p.bytes();
        legacy.truncate(40);
        legacy[..4].copy_from_slice(b"RLY4");
        legacy[38] = size;
        assert_eq!(Prefs::parse(&legacy), Some(p.clone()));
        assert_eq!(Prefs::parse(&p.bytes()), Some(p.clone()));
        for d in [96, 120, 144, 168, 192] {
            let scale = p.scale(d);
            assert_eq!((px(WIDTH, scale) * 96 + WIDTH / 2) / WIDTH, scale as i32);
            for page in 0..5 {
                let view = View {
                    settings: true,
                    page,
                    ..Default::default()
                };
                for (row, &id) in menu_items(page).iter().enumerate() {
                    if (24..28).contains(&id) {
                        continue;
                    }
                    let hit = Hit::Setting(row);
                    let Area(x, y, w, h) = hit.area(page);
                    let map = |n| units(px(n, scale), scale);
                    assert_eq!(view.hit(map(x + w / 2), map(y + h / 2)), hit);
                }
            }
        }
    }
    let mut bad = p.bytes();
    bad[38] = 3;
    assert!(Prefs::parse(&bad).is_none());
}
fn version(s: &str) -> Option<[u32; 3]> {
    let mut n = s.split('.');
    let v = [
        n.next()?.parse().ok()?,
        n.next()?.parse().ok()?,
        n.next()?.parse().ok()?,
    ];
    n.next().is_none().then_some(v)
}
#[cfg(test)]
#[test]
fn version_order() {
    assert!(version("0.10.0") > version("0.9.9"));
    assert!(version("0.7.0-beta").is_none());
}

#[test]
fn reduced_motion_keeps_old_preferences() {
    let mut p = Prefs::default();
    p.v[5] = 1;
    let old = p.bytes();
    assert_eq!(Prefs::parse(&old).unwrap().v[23], 0);
    p.v[23] = 1;
    assert_eq!(Prefs::parse(&p.bytes()), Some(p.clone()));
    p.v[23] = 2;
    assert_eq!(Prefs::parse(&p.bytes()), Some(p));
    assert_eq!(menu_items(3).last(), Some(&34));
}

#[test]
fn fixed_panel_and_feature_flags() {
    let p = Prefs {
        hide_app: true,
        hide_age: true,
        clear_lock: true,
        expire_private: true,
        pin_lock: true,
        fuzzy: true,
        remember: true,
        ..Default::default()
    };
    assert_eq!(Prefs::parse(&p.bytes()), Some(p.clone()));
    for dpi in [96, 120, 144, 168, 192] {
        let scale = p.scale(dpi);
        assert!((px(WIDTH, scale) - px(360, dpi)).abs() <= 3);
        assert!((px(HEIGHT, scale) - px(400, dpi)).abs() <= 3);
    }
    assert_eq!(FOOT, HEIGHT - 42);
    assert!(!menu_items(3).contains(&32));
}

#[test]
fn old_profiles_leave_new_removal_options_disabled() {
    let mut bytes = Prefs::default().bytes();
    bytes[40] = 3;
    let p = Prefs::parse(&bytes).unwrap();
    assert!(
        p.fuzzy && p.pin_lock && !p.clear_lock && !p.expire_private && !p.hide_app && !p.hide_age
    );
    bytes[40] = 64;
    assert!(Prefs::parse(&bytes).is_none());
}
