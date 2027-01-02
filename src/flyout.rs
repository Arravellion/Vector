// All coordinates are panel design units. One hit map drives cursor, click and keyboard focus.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pick {
    Group(usize),
    Item(usize),
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum PanelMenu {
    Filter,
    Pause,
    Clear,
    Option(usize),
}
struct Flyout {
    kind: PanelMenu,
    groups: Vec<(&'static str, Vec<(String, String)>)>,
    group: usize,
    top: usize,
    focus: Option<Pick>,
    pressed: Option<Pick>,
    confirm: Option<usize>,
}
impl Flyout {
    fn new(kind: PanelMenu, a: &App) -> Self {
        let t = |en, id| a.p.tr(en, id);
        let entries = |items: &[(&str, &str)]| {
            items
                .iter()
                .map(|&(k, v)| (k.to_string(), v.to_string()))
                .collect::<Vec<_>>()
        };
        let mut groups = vec![(
            t("Type", "Jenis"),
            entries(&[
                ("", t("All clips", "Semua item")),
                ("#text", t("Text", "Teks")),
                ("#image", t("Images", "Gambar")),
                ("#video", "Video"),
                ("#file", t("Files", "Berkas")),
            ]),
        )];
        if kind == PanelMenu::Pause {
            groups = vec![(
                t("Pause", "Jeda"),
                entries(&[
                    ("5", t("5 minutes", "5 menit")),
                    ("15", t("15 minutes", "15 menit")),
                    ("30", t("30 minutes", "30 menit")),
                    ("60", t("60 minutes", "60 menit")),
                    ("0", t("Resume", "Lanjutkan")),
                ]),
            )];
        } else if kind == PanelMenu::Clear {
            groups[0].1.push((
                "#old1".into(),
                t("Older than 1 hour", "Lebih dari 1 jam").into(),
            ));
            groups[0].1.push((
                "#old24".into(),
                t("Older than 1 day", "Lebih dari 1 hari").into(),
            ));
            groups[0].0 = t("Clear", "Hapus");
        } else {
            groups.push((
                t("Content", "Konten"),
                entries(&[
                    ("#link", t("Links", "Tautan")),
                    ("#color", t("Colors", "Warna")),
                    ("#code", t("Code", "Kode")),
                    ("#email", "Email"),
                ]),
            ));
            groups.push((
                t("Properties", "Properti"),
                entries(&[
                    ("#temporary", t("Temporary", "Sementara")),
                    ("#sensitive", t("Sensitive", "Sensitif")),
                    ("#pin", t("Favorites", "Favorit")),
                    ("#duplicate", t("Duplicates", "Duplikat")),
                    ("#large", t("Large clips", "Item besar")),
                ]),
            ));
            groups.push((
                t("Date", "Tanggal"),
                entries(&[
                    ("#today", t("Today", "Hari ini")),
                    ("#yesterday", t("Yesterday", "Kemarin")),
                    ("#week", t("This week", "Minggu ini")),
                    ("!date", t("Choose date…", "Pilih tanggal…")),
                ]),
            ));
            let mut pins: Vec<(String, String)> = entries(&[
                ("#work", t("Work", "Kerja")),
                ("#personal", t("Personal", "Pribadi")),
                ("#ideas", t("Ideas", "Ide")),
            ]);
            for apps in [false, true] {
                let mut names = std::collections::BTreeSet::new();
                for c in &a.h.0 {
                    if c.private && a.p.v[6] == 0 {
                        continue;
                    }
                    if let Some(name) = if apps { &c.source } else { &c.custom } {
                        names.insert(name.as_ref());
                    }
                }
                let mut list: Vec<_> = names
                    .into_iter()
                    .map(|s| {
                        (
                            if apps {
                                format!("@={}", s.replace(' ', "_"))
                            } else {
                                format!("+={s}")
                            },
                            s.to_string(),
                        )
                    })
                    .collect();
                if apps {
                    if !list.is_empty() {
                        groups.push((t("Source", "Sumber"), list));
                    }
                } else {
                    pins.append(&mut list);
                    groups.push((t("Collections", "Koleksi"), std::mem::take(&mut pins)));
                }
            }
        }
        if kind == PanelMenu::Filter {
            let mut cache = SearchCache::default();
            cache.fuzzy_enabled = a.p.fuzzy;
            let query = String::from_utf16_lossy(&a.query);
            for (_, entries) in &mut groups {
                for (tag, name) in entries {
                    if tag == "!date" {
                        continue;
                    }
                    let filtered = if !tag.is_empty() && query.split_whitespace().any(|q| q == tag)
                    {
                        query.to_string()
                    } else {
                        toggle_filter(&query, tag)
                    };
                    cache.refresh(
                        &a.h,
                        &filtered.encode_utf16().collect::<Vec<_>>(),
                        a.only,
                        a.p.v[6] == 0,
                    );
                    name.push_str(&format!("   {}", cache.result.len()));
                }
            }
        }
        let mut f = Self {
            kind,
            groups,
            group: 0,
            top: 0,
            focus: None,
            pressed: None,
            confirm: None,
        };
        if kind == PanelMenu::Filter {
            let q = String::from_utf16_lossy(&a.query);
            for (i, (_, items)) in f.groups.iter().enumerate() {
                if let Some(j) = items
                    .iter()
                    .position(|(tag, _)| q.split_whitespace().any(|s| s == tag))
                {
                    f.group = i;
                    f.top = j.saturating_sub(6);
                    break;
                }
            }
        }
        f
    }
    fn count(&self) -> usize {
        self.groups[self.group].1.len()
    }
    fn visible(&self) -> usize {
        self.count().saturating_sub(self.top).min(7)
    }
    fn compact(&self) -> bool {
        self.kind == PanelMenu::Filter && self.group == 0
    }
    fn hit(&self, x: i32, y: i32) -> Option<Pick> {
        if self.compact() {
            if !(194..393).contains(&x) || y < 147 {
                return None;
            }
            if (147..177).contains(&y) {
                return Some(Pick::Item(0));
            }
            if (197..309).contains(&y) {
                return Some(Pick::Item(1 + ((y - 197) / 28) as usize));
            }
            if y >= 315 {
                let i = 1 + ((y - 315) / 20) as usize;
                return (i < self.groups.len()).then_some(Pick::Group(i));
            }
            return None;
        }
        if !(148..386).contains(&y) {
            return None;
        }
        let i = ((y - 148) / 34) as usize;
        if (25..159).contains(&x) && i < self.groups.len() {
            Some(Pick::Group(i))
        } else if (166..390).contains(&x) && i < self.visible() {
            Some(Pick::Item(i + self.top))
        } else {
            None
        }
    }
    fn group(&mut self, i: usize) {
        self.group = i;
        self.top = 0;
        self.focus = Some(Pick::Item(0));
        self.confirm = None;
    }
    fn paint(&self, g: &Canvas, a: &App) {
        if self.compact() {
            let height = 177 + 20 * (self.groups.len() as i32 - 1);
            g.rounded(Area(186, 139, 214, height + 4), 8, 0x53585e);
            g.rounded(Area(187, 140, 212, height + 2), 7, 0x22262b);
            let q = String::from_utf16_lossy(&a.query);
            let row = |pick, y, h, label: &str, icon: &str, active| {
                let v = a.level(Effect::Menu(pick), (self.focus == Some(pick)) as u8 as f32);
                if v > 0. {
                    g.rounded(
                        Area(194, y, 199, h - 1),
                        5,
                        shade_between(0x22262b, 0x3a4047, v),
                    )
                }
                let group = matches!(pick, Pick::Group(_));
                if !group {
                    g.center(
                        Area(195, y, 30, h),
                        14,
                        if active { ACCENT } else { SUB },
                        if active { "✓" } else { icon },
                    );
                }
                g.text(
                    if group { 203 } else { 231 },
                    y + (h - 21) / 2,
                    144,
                    14,
                    if active { ACCENT } else { WHITE },
                    label,
                );
                if group {
                    g.center(Area(365, y, 24, h), 14, SUB, "›");
                }
            };
            g.text(204, 176, 145, 12, SUB, a.p.tr("TYPE", "JENIS"));
            for (i, (tag, name)) in self.groups[0].1.iter().enumerate() {
                let active = if i == 0 {
                    !q.split_whitespace().any(|s| facet(s) != 0)
                } else {
                    q.split_whitespace().any(|s| s == tag)
                };
                row(
                    Pick::Item(i),
                    if i == 0 {
                        147
                    } else {
                        197 + (i as i32 - 1) * 28
                    },
                    28,
                    name,
                    ["", "", "", "", ""][i],
                    active,
                );
            }
            g.rect(197, 311, 192, 1, EDGE);
            for (i, (name, _)) in self.groups.iter().enumerate().skip(1) {
                row(
                    Pick::Group(i),
                    315 + 20 * (i as i32 - 1),
                    20,
                    name,
                    "",
                    false,
                );
            }
            return;
        }
        let n = self.visible().max(self.groups.len()) as i32;
        let h = 16 + 34 * n;
        g.rounded(Area(16, 139, 384, h + 2), 8, EDGE);
        g.rounded(Area(17, 140, 382, h), 7, ACTIVE);
        g.rect(162, 148, 1, h - 16, EDGE);
        for (i, (name, _)) in self.groups.iter().enumerate() {
            let y = 148 + 34 * i as i32;
            let level = a.level(
                Effect::Menu(Pick::Group(i)),
                (self.focus == Some(Pick::Group(i))) as u8 as f32,
            );
            if i == self.group || level > 0. {
                g.rounded(
                    Area(25, y, 134, 33),
                    5,
                    shade_between(
                        if i == self.group { 0x35251e } else { ACTIVE },
                        0x383e44,
                        level,
                    ),
                )
            }
            if i == self.group {
                g.rect(25, y + 8, 2, 17, ACCENT)
            }
            g.text(
                36,
                y + 6,
                119,
                14,
                if i == self.group { ACCENT } else { WHITE },
                name,
            );
        }
        let q = String::from_utf16_lossy(&a.query);
        for j in 0..self.visible() {
            let i = self.top + j;
            let y = 148 + 34 * j as i32;
            let (tag, name) = &self.groups[self.group].1[i];
            let active = if let PanelMenu::Option(id) = self.kind {
                i == if id == 31 {
                    a.p.indonesian as usize
                } else {
                    a.p.v[id]
                }
            } else {
                self.kind == PanelMenu::Filter
                    && if tag.is_empty() {
                        !q.split_whitespace().any(|s| facet(s) != 0)
                    } else {
                        q.split_whitespace().any(|s| s == tag)
                    }
            };
            let level = a.level(
                Effect::Menu(Pick::Item(i)),
                (self.focus == Some(Pick::Item(i))) as u8 as f32,
            );
            if level > 0. {
                g.rounded(
                    Area(166, y, 224, 33),
                    5,
                    shade_between(ACTIVE, 0x383e44, level),
                )
            }
            if !active {
                let icon = match tag.as_str() {
                    "#text" => "",
                    "#image" => "",
                    "#file" => "",
                    "#video" => "",
                    "#code" => "",
                    "#link" => "",
                    "#color" => "",
                    "#temporary" => "",
                    "#sensitive" => "",
                    "#pin" => "",
                    "#duplicate" => "",
                    "#large" => "",
                    "#email" => "",
                    "!date" | "#today" | "#yesterday" | "#week" => "",
                    _ => "",
                };
                g.center(Area(166, y, 26, 33), 14, SUB, icon);
            }
            if active {
                g.center(Area(166, y, 26, 33), 14, ACCENT, "✓")
            }
            let ask = self.confirm == Some(i);
            if self.kind == PanelMenu::Filter {
                if let Some((title, count)) = name.rsplit_once("   ") {
                    g.text(
                        193,
                        y + 6,
                        148,
                        15,
                        if active { ACCENT } else { WHITE },
                        title,
                    );
                    g.center(Area(344, y, 42, 33), 13, SUB, count);
                    continue;
                }
            }
            g.text(
                193,
                y + 6,
                188,
                15,
                if active || ask { ACCENT } else { WHITE },
                if ask {
                    a.p.tr("Confirm deletion", "Konfirmasi hapus")
                } else {
                    name
                },
            );
        }
        if self.count() > 7 {
            g.rect(
                392,
                148 + 238 * self.top as i32 / self.count() as i32,
                2,
                1666 / self.count() as i32,
                SUB,
            )
        }
    }
}
impl App {
    unsafe fn menu_open(&mut self, w: HWND, kind: PanelMenu) {
        if self.privacy
            || self.settings_open
            || self.preview
            || self.draft
            || IsWindowVisible(w) == 0
        {
            return;
        }
        self.end_edit(w);
        self.list_motion = None;
        self.hover(w, Hit::None);
        self.transitions
            .retain(|t| !matches!(t.effect, Effect::Menu(_) | Effect::Reveal));
        self.transition(w, Effect::Reveal, 0., 1., 100.);
        self.fly = Some(Flyout::new(kind, self));
        SetCursor(LoadCursorW(nil(), IDC_HAND));
        InvalidateRect(w, nil(), 0);
    }
    unsafe fn menu_event(&mut self, w: HWND, m: u32, k: usize, l: isize) -> bool {
        let Some(f) = self.fly.as_mut() else {
            return false;
        };
        let old_focus = f.focus;
        let mut choose = None;
        let mut close = false;
        match m {
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                let d = client_scale(w);
                let x = units(l as i16 as i32, d);
                let y = units((l >> 16) as i16 as i32, d);
                let hit = f.hit(x, y);
                SetCursor(LoadCursorW(
                    nil(),
                    if hit.is_some() || !self.settings_open && Hit::Filter.area(0).has(x, y) {
                        IDC_HAND
                    } else {
                        IDC_ARROW
                    },
                ));
                if m == WM_MOUSEMOVE && !self.pointer.tracking {
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                        dwFlags: TME_LEAVE,
                        hwndTrack: w,
                        dwHoverTime: 0,
                    };
                    self.pointer.tracking = TrackMouseEvent(&mut t) != 0;
                }
                if m == WM_MOUSEMOVE && f.focus == hit {
                    return true;
                }
                f.focus = hit;
                if m == WM_LBUTTONDOWN {
                    f.pressed = hit;
                    close = hit.is_none()
                }
                if m == WM_LBUTTONUP && f.pressed.take() == hit {
                    choose = hit
                }
            }
            WM_MOUSEWHEEL => {
                let limit = f.count().saturating_sub(7);
                f.top = if (k >> 16) as i16 > 0 {
                    f.top.saturating_sub(1)
                } else {
                    (f.top + 1).min(limit)
                };
                f.focus = None;
                f.pressed = None;
            }
            WM_MOUSELEAVE => {
                f.focus = None;
                f.pressed = None;
                self.pointer.tracking = false;
            }
            WM_KEYDOWN => match k as u16 {
                VK_ESCAPE => close = true,
                VK_LEFT | VK_RIGHT | VK_TAB => {
                    let n = f.groups.len();
                    f.group((f.group + if k == VK_LEFT as usize { n - 1 } else { 1 }) % n)
                }
                VK_UP | VK_DOWN => {
                    let i = match f.focus {
                        Some(Pick::Item(j)) => {
                            if k == VK_UP as usize {
                                j.saturating_sub(1)
                            } else {
                                (j + 1).min(f.count() - 1)
                            }
                        }
                        _ => f.top,
                    };
                    f.focus = Some(Pick::Item(i));
                    f.top = f.top.min(i).max(i.saturating_sub(6));
                }
                VK_RETURN | VK_SPACE if l & (1 << 30) == 0 => choose = f.focus,
                _ => {
                    self.fly = None;
                    InvalidateRect(w, nil(), 0);
                    return false;
                }
            },
            WM_CHAR => return true,
            WM_CANCELMODE => close = true,
            _ => return false,
        }
        match choose {
            Some(Pick::Group(i)) => f.group(i),
            Some(Pick::Item(i)) if f.kind == PanelMenu::Clear && f.confirm != Some(i) => {
                f.confirm = Some(i)
            }
            Some(Pick::Item(i)) => {
                let tag = f.groups[f.group].1[i].0.clone();
                let kind = f.kind;
                self.fly = None;
                self.status = "";
                match kind {
                    PanelMenu::Option(id) => {
                        let old = if id == 31 {
                            self.p.indonesian as usize
                        } else {
                            self.p.v[id]
                        };
                        if old != i {
                            self.option = Some(i);
                            self.change(w, id);
                            if self.ask != Some(id) {
                                self.option = None;
                            }
                        }
                    }
                    PanelMenu::Filter if tag == "!date" => {
                        self.prompt(w, 101);
                    }
                    PanelMenu::Filter => {
                        let old = String::from_utf16_lossy(&self.query);
                        let query = toggle_filter(&old, &tag);
                        self.query = query.encode_utf16().collect();
                        self.pos = 0;
                        self.clamp();
                    }
                    PanelMenu::Pause => {
                        KillTimer(w, 17);
                        let mins = tag.parse::<u32>().unwrap_or(0);
                        self.timed = mins != 0 && SetTimer(w, 17, mins * 60000, None) != 0;
                        self.paused = self.timed;
                        self.p.v[4] = 0;
                        self.store();
                        KillTimer(w, 1);
                    }
                    PanelMenu::Clear => {
                        if self.job.is_none() {
                            let t = now();
                            self.selection = Selection::default();
                            for c in &self.h.0 {
                                if clear_match(c, &tag, t) {
                                    self.selection.toggle(c);
                                }
                            }
                            self.remove_selection(w, None);
                            self.search.valid = false;
                            self.expiry(w);
                            self.clamp();
                        } else {
                            self.status = self.p.tr("Saving…", "Menyimpan…")
                        }
                    }
                }
                InvalidateRect(w, nil(), 0);
                return true;
            }
            None => {}
        }
        let focus = f.focus;
        if old_focus != focus {
            if let Some(h) = old_focus {
                self.transition(w, Effect::Menu(h), 1., 0., 105.)
            }
            if let Some(h) = focus {
                self.transition(w, Effect::Menu(h), 0., 1., 85.)
            }
        }
        if close {
            self.fly = None;
            InvalidateRect(w, nil(), 0);
        } else {
            let d = client_scale(w);
            let r = RECT {
                left: px(15, d),
                top: px(138, d),
                right: px(402, d),
                bottom: px(FOOT, d),
            };
            InvalidateRect(w, &r, 0);
        }
        true
    }
}

#[test]
fn menu_geometry_and_scroll() {
    let mut a = App::default();
    for n in 1..15 {
        let mut clip = Clip::new(13, vec![64 + n, 0, 0, 0]).unwrap();
        clip.source = Some(format!("app{n}").into());
        a.h.add(clip);
    }
    let mut f = Flyout::new(PanelMenu::Filter, &a);
    assert_eq!(f.hit(220, 117), None);
    assert_eq!(f.hit(220, 151), Some(Pick::Item(0)));
    assert_eq!(f.hit(220, 230), Some(Pick::Item(2)));
    assert_eq!(f.hit(220, 350), Some(Pick::Group(2)));
    assert_eq!(f.hit(100, 220), None);
    f.group(f.groups.len() - 1);
    f.top = 7;
    assert_eq!(f.visible(), 7);
    assert_eq!(f.hit(220, 380), Some(Pick::Item(13)));
    assert_eq!(f.hit(220, 386), None);
    assert_eq!(f.hit(25, 148), Some(Pick::Group(0)));
}
