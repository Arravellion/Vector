#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Hit {
    #[default]
    None,
    Drag,
    Pause,
    Settings,
    Back,
    Close,
    Search,
    Filter,
    Undo,
    Chip(usize),
    ResetQuery,
    History,
    Pinned,
    Clear,
    Diagnostic(usize),
    Tab(usize),
    Setting(usize),
    Paste(usize),
    More(usize),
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
            Self::Drag => Area(1, 1, 260, 50),
            Self::Pause => Area(266, 8, 42, 36),
            Self::Settings => Area(316, 8, 42, 36),
            Self::Back => Area(273, 8, 86, 36),
            Self::Close => Area(367, 8, 36, 36),
            Self::Search => Area(16, 62, 384, 36),
            Self::Chip(i) => Area(48 + i as i32 * 102, 66, 99, 28),
            Self::Undo => Area(260, FOOT + 4, 142, 34),
            Self::Filter => Area(182, 101, 86, 33),
            Self::ResetQuery => Area(365, 66, 28, 28),
            Self::History => Area(16, 101, 80, 33),
            Self::Pinned => Area(100, 101, 76, 33),
            Self::Clear => Area(362, 101, 38, 33),
            Self::Diagnostic(i) => Area(
                16 + (i % 2) as i32 * 196,
                320 + (i / 2) as i32 * 46,
                188,
                39,
            ),
            Self::Tab(j) => Area(12 + j as i32 * 79, 61, 76, 34),
            Self::Setting(j) => Area(
                14,
                136 + menu_height(page) * j as i32,
                388,
                menu_height(page),
            ),
            Self::Paste(j) => Area(14, 136 + ROW_H * j as i32, 294, ROW_H - 1),
            Self::Pin(j) => Area(308, 149 + ROW_H * j as i32, 28, 34),
            Self::More(j) => Area(337, 149 + ROW_H * j as i32, 29, 34),
            Self::Delete(j) => Area(368, 149 + ROW_H * j as i32, 34, 34),
        }
    }
    fn row(self) -> Option<usize> {
        match self {
            Self::More(j) | Self::Paste(j) | Self::Delete(j) | Self::Pin(j) => Some(j),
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
            for h in [Search, Filter, History, Pinned] {
                if inside(h) {
                    return h;
                }
            }
        } else if y < FOOT {
            let j = ((y - 136) / ROW_H) as usize;
            if j < self.rows {
                for h in [Paste(j), Pin(j), More(j), Delete(j)] {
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
    keyboard: bool,
    clicked_at: Option<(i32, i32)>,
}
impl Pointer {
    fn after_click(&mut self, x: i32, y: i32) {
        self.keyboard = false;
        self.hot = Hit::None;
        self.clicked_at = Some((x, y));
    }
    fn moved(&mut self, x: i32, y: i32) -> bool {
        if self.clicked_at == Some((x, y)) {
            return false;
        }
        self.clicked_at = None;
        self.keyboard = false;
        true
    }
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
        assert_eq!(v.hit(284, 22), Pause);
        assert_eq!(v.hit(311, 20), None);
        assert_eq!(v.hit(322, 24), Settings);
        assert_eq!(v.hit(402, 43), Close);
        assert_eq!(v.hit(407, 2), None);
        v.settings = true;
        assert_eq!(v.hit(284, 22), Back);
        assert_eq!(v.hit(322, 24), Back);
    }
    #[test]
    fn row_gaps() {
        let v = View {
            rows: 1,
            ..Default::default()
        };
        for (x, y, h) in [
            (20, 160, Paste(0)),
            (311, 170, Pin(0)),
            (350, 170, More(0)),
            (379, 170, Delete(0)),
            (367, 170, None),
            (373, 137, None),
            (30, 195, None),
            (30, 210, None),
            (406, 165, None),
            (386, 80, Search),
            (334, 116, None),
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
        assert_eq!(v.hit(120, 136 + 4 * menu_height(4) + 12), Setting(4));
        assert_eq!(v.hit(89, 77), None);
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
            for y in 0..HEIGHT {
                for x in 0..416 {
                    let h = v.hit(x, y);
                    if h.clickable() {
                        assert!(h.area(page).has(x, y));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn click_clears_focus_until_real_movement() {
    let mut p = Pointer {
        keyboard: true,
        hot: Hit::Setting(2),
        ..Default::default()
    };
    p.after_click(120, 180);
    assert!(!p.keyboard);
    assert_eq!(p.hot, Hit::None);
    assert!(!p.moved(120, 180));
    assert!(p.moved(121, 180));
}

#[test]
fn search_includes_shortcut_and_reserves_clear() {
    let mut v = View::default();
    for dpi in [80, 96, 120, 144, 168, 192] {
        let x = units(px(380, dpi), dpi);
        v.query = false;
        assert_eq!(v.hit(x, 80), Hit::Search);
        v.query = true;
        assert_eq!(v.hit(x, 80), Hit::ResetQuery);
        assert_eq!(v.hit(399, 80), Hit::Search);
        assert_eq!(v.hit(400, 80), Hit::None);
    }
}

#[test]
fn filter_never_overlaps_drag() {
    for d in [80, 96, 120, 144, 192] {
        for (x, y, expected) in [
            (54, 25, Hit::Drag),
            (228, 117, Hit::Filter),
            (373, 82, Hit::Search),
        ] {
            let map = |v| units(px(v, d), d);
            assert_eq!(View::default().hit(map(x), map(y)), expected);
        }
    }
}

#[test]
fn diagnostic_buttons_and_clear_do_not_intersect_other_actions() {
    for i in 0..4 {
        let Area(x, y, w, h) = Hit::Diagnostic(i).area(4);
        assert!(y + h <= FOOT && x + w < WIDTH);
        for j in 0..4 {
            assert_eq!(Hit::Diagnostic(j).area(4).has(x + w / 2, y + h / 2), i == j);
        }
    }
    let v = View {
        clear: true,
        ..Default::default()
    };
    assert_eq!(v.hit(320, 117), Hit::None);
    assert_eq!(v.hit(380, 117), Hit::Clear);
}
