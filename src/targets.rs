#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Hit {
    #[default]
    None,
    Drag,
    Pause,
    Settings,
    Back,
    Close,
    ResetQuery,
    History,
    Pinned,
    Clear,
    Tab(usize),
    Setting(usize),
    Paste(usize),
    Pin(usize),
    Delete(usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Area(i32, i32, i32, i32);
impl Area {
    fn has(self, x: i32, y: i32) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
}
impl Hit {
    fn area(self, page: usize) -> Area {
        match self {
            Self::None => Area(0, 0, 0, 0),
            Self::Drag => Area(1, 1, 228, 50),
            Self::Pause => Area(229, 8, 82, 36),
            Self::Settings | Self::Back => Area(317, 8, 86, 36),
            Self::Close => Area(411, 8, 36, 36),
            Self::ResetQuery => Area(409, 63, 34, 34),
            Self::History => Area(16, 101, 80, 33),
            Self::Pinned => Area(100, 101, 76, 33),
            Self::Clear => Area(318, 101, 126, 33),
            Self::Tab(j) => Area(14 + j as i32 * 87, 61, 84, 34),
            Self::Setting(j) => Area(
                14,
                136 + menu_height(page) * j as i32,
                432,
                menu_height(page) - 1,
            ),
            Self::Paste(j) => Area(14, 136 + 60 * j as i32, 338, 59),
            Self::Pin(j) => Area(352, 149 + 60 * j as i32, 58, 34),
            Self::Delete(j) => Area(412, 149 + 60 * j as i32, 34, 34),
        }
    }
    fn row(self) -> Option<usize> {
        match self {
            Self::Paste(j) | Self::Delete(j) | Self::Pin(j) => Some(j),
            _ => None,
        }
    }
    fn clickable(self) -> bool {
        !matches!(self, Self::None | Self::Drag)
    }
}
#[derive(Default, Clone, Copy)]
struct View {
    settings: bool,
    page: usize,
    rows: usize,
    query: bool,
    clear: bool,
}
impl View {
    fn hit(self, x: i32, y: i32) -> Hit {
        use Hit::*;
        let inside = |h: Hit| h.area(self.page).has(x, y);
        if y < 52 {
            for h in [Drag, Close, if self.settings { Back } else { Settings }] {
                if inside(h) {
                    return h;
                }
            }
            if !self.settings && inside(Pause) {
                return Pause;
            }
        } else if self.settings {
            if y < 100 {
                for j in 0..5 {
                    if inside(Tab(j)) {
                        return Tab(j);
                    }
                }
            }
            if let Some(j) = menu_row(self.page, y) {
                if !(24..28).contains(&menu_items(self.page)[j]) && inside(Setting(j)) {
                    return Setting(j);
                }
            }
        } else if y < 136 {
            if self.query && inside(ResetQuery) {
                return ResetQuery;
            }
            if self.clear && inside(Clear) {
                return Clear;
            }
            for h in [History, Pinned] {
                if inside(h) {
                    return h;
                }
            }
        } else if y < 496 {
            let j = ((y - 136) / 60) as usize;
            if j < self.rows {
                for h in [Paste(j), Pin(j), Delete(j)] {
                    if inside(h) {
                        return h;
                    }
                }
            }
        }
        None
    }
}
#[derive(Default)]
struct Pointer {
    hot: Hit,
    pressed: Hit,
    tracking: bool,
}
impl Pointer {
    fn release(&mut self, hit: Hit) -> Hit {
        let start = std::mem::take(&mut self.pressed);
        if start == hit && hit.clickable() {
            hit
        } else {
            Hit::None
        }
    }
}
#[cfg(test)]
mod target_tests {
    use super::*;
    use Hit::*;
    #[test]
    fn header() {
        let mut v = View::default();
        assert_eq!(v.hit(90, 24), Drag);
        assert_eq!(v.hit(238, 22), Pause);
        assert_eq!(v.hit(313, 20), None);
        assert_eq!(v.hit(366, 24), Settings);
        assert_eq!(v.hit(446, 43), Close);
        assert_eq!(v.hit(451, 2), None);
        v.settings = true;
        assert_eq!(v.hit(238, 22), None);
        assert_eq!(v.hit(366, 24), Back);
    }
    #[test]
    fn row_gaps() {
        let v = View {
            rows: 1,
            ..Default::default()
        };
        for (x, y, h) in [
            (20, 160, Paste(0)),
            (355, 170, Pin(0)),
            (423, 170, Delete(0)),
            (411, 170, None),
            (417, 137, None),
            (30, 195, None),
            (30, 210, None),
            (450, 165, None),
            (430, 80, None),
            (378, 116, None),
        ] {
            assert_eq!(v.hit(x, y), h)
        }
    }
    #[test]
    fn passive_items() {
        let v = View {
            settings: true,
            page: 4,
            ..Default::default()
        };
        assert_eq!(v.hit(120, 150), None);
        assert_eq!(v.hit(120, 399), Setting(4));
        assert_eq!(v.hit(99, 77), None);
    }
    #[test]
    fn press_release() {
        let mut p = Pointer {
            pressed: Pin(0),
            ..Default::default()
        };
        assert_eq!(p.release(Delete(0)), None);
        assert_eq!(p.release(Pin(0)), None);
        p.pressed = Settings;
        assert_eq!(p.release(Settings), Settings);
    }
    #[test]
    fn round_trip() {
        for page in 0..5 {
            let v = View {
                settings: true,
                page,
                ..Default::default()
            };
            for y in 0..540 {
                for x in 0..460 {
                    let h = v.hit(x, y);
                    if h.clickable() {
                        assert!(h.area(page).has(x, y));
                    }
                }
            }
        }
    }
}
