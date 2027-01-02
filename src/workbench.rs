// No workbench timers or persistent workers. Only load filters on explicit request.
const TOOLS: u32 = WM_APP + 25;
const THUMB_DONE: u32 = WM_APP + 24;
#[derive(Default)]
struct Extras {
    lock: bool,
    snap: bool,
    monitors: bool,
    no_icons: bool,
    interval: u64,
    places: Vec<[i32; 6]>,
}
fn store_small(name: &str, bytes: &[u8]) -> Option<()> {
    let p = auxiliary(name)?;
    fs::create_dir_all(p.parent()?).ok()?;
    let tmp = p.with_extension("pending");
    fs::write(&tmp, bytes).ok()?;
    fs::rename(tmp, p).ok()
}
impl Extras {
    fn days(&self) -> u64 {
        match self.interval {
            3 | 7 => self.interval,
            _ => 1,
        }
    }
    fn load() -> Self {
        let mut a = Self::default();
        if let Some(v) = auxiliary("panel.json").and_then(|p| {
            if fs::metadata(&p).ok()?.len() > 4096 {
                return None;
            }
            json::parse(&fs::read_to_string(p).ok()?).ok()
        }) {
            a.lock = v["lock"].as_bool() == Some(true);
            a.snap = v["snap"].as_bool() == Some(true);
            a.monitors = v["monitors"].as_bool() == Some(true);
            a.no_icons = v["no_icons"].as_bool() == Some(true);
            a.interval = v["days"].as_u64().unwrap_or(1);
            for p in v["places"].members().take(12) {
                if let Ok(r) = p
                    .members()
                    .filter_map(|n| n.as_i32())
                    .collect::<Vec<_>>()
                    .try_into()
                {
                    a.places.push(r);
                }
            }
        }
        a
    }
    fn save(&self) -> bool {
        let places = self.places.iter().map(|p| p.to_vec()).collect::<Vec<_>>();
        store_small("panel.json",json::object!{lock:self.lock,snap:self.snap,monitors:self.monitors,no_icons:self.no_icons,days:self.days(),places:places}.dump().as_bytes()).is_some()
    }
    fn record(&mut self, r: RECT, x: i32, y: i32) {
        let v = [r.left, r.top, r.right, r.bottom, x, y];
        self.places.retain(|p| p[..4] != v[..4]);
        self.places.insert(0, v);
        self.places.truncate(12);
        self.save();
    }
    fn position(&self, r: RECT, size: (i32, i32)) -> (i32, i32) {
        self.places
            .iter()
            .find(|p| p[..4] == [r.left, r.top, r.right, r.bottom])
            .map(|p| (p[4], p[5]))
            .unwrap_or((
                r.left + (r.right - r.left - size.0) / 2,
                r.top + (r.bottom - r.top - size.1) / 2,
            ))
    }
}
impl App {
    unsafe fn plan_mini(&mut self, w: HWND) {
        if self.thumb_job.is_some()
            || self.p.v[22] != 0
            || self.defer_thumbs
            || self.motion.is_some()
            || self.list_motion.is_some()
            || self.privacy
            || self.locked
            || self.preview
            || self.draft
            || self.settings_open
            || MOVING.get().is_some()
            || IsWindowVisible(w) == 0
        {
            return;
        }
        let dpi = client_scale(w);
        self.bad_mini.retain(|k| k.strong_count() > 0);
        let Some(c) = SURFACE.with(|s| {
            let b = s.try_borrow().ok()?;
            self.list()
                .iter()
                .skip(self.top)
                .take(self.visible_rows.min(ROWS))
                .map(|&i| &self.h.0[i])
                .find(|c| {
                    c.format == 8
                        && !(c.private && self.p.v[6] == 0)
                        && !self
                            .bad_mini
                            .iter()
                            .any(|k| k.as_ptr() == Arc::as_ptr(&c.data))
                        && !b.as_ref().is_some_and(|g| {
                            g.5 == dpi
                                && g.6
                                    .borrow()
                                    .0
                                    .iter()
                                    .any(|t| t.key.as_ptr() == Arc::as_ptr(&c.data))
                        })
                })
                .cloned()
        }) else {
            return;
        };
        let dest = w as usize;
        self.thumb_job = std::thread::Builder::new()
            .spawn(move || {
                let mut cache = MiniCache::default();
                let key = Arc::downgrade(&c.data);
                cache.scaled(&c, dpi);
                drop(c);
                let result = (dpi, key, cache.0.pop());
                PostMessageW(dest as HWND, THUMB_DONE, 0, 0);
                result
            })
            .ok();
    }
    unsafe fn finish_mini(&mut self, w: HWND) {
        let Some((dpi, key, t)) = self.thumb_job.take().and_then(|job| job.join().ok()) else {
            return;
        };
        if IsWindowVisible(w) == 0
            || self.privacy
            || self.locked
            || self.settings_open
            || self.p.v[22] != 0
            || client_scale(w) != dpi
            || MOVING.get().is_some()
        {
            return;
        }
        let Some(j) = self
            .list()
            .iter()
            .skip(self.top)
            .take(self.visible_rows)
            .position(|&i| key.as_ptr() == Arc::as_ptr(&self.h.0[i].data))
        else {
            return;
        };
        let Some(t) = t else {
            self.bad_mini.push(key);
            return;
        };

        let ok = SURFACE.with(|s| {
            let b = s.borrow();
            let Some(g) = b.as_ref().filter(|g| g.5 == dpi) else {
                return false;
            };
            let mut cache = g.6.borrow_mut();
            cache.0.retain(|m| {
                !m.key.ptr_eq(&key)
                    && self
                        .list()
                        .iter()
                        .skip(self.top)
                        .take(self.visible_rows)
                        .any(|&i| {
                            let c = &self.h.0[i];
                            m.key.as_ptr() == Arc::as_ptr(&c.data)
                                || self
                                    .file_info(c)
                                    .and_then(|d| d.thumb.as_ref())
                                    .is_some_and(|v| m.key.as_ptr() == Arc::as_ptr(&v.data))
                        })
            });
            cache.0.insert(0, t);
            cache.0.truncate(ROWS);
            true
        });
        if ok {
            self.redraw_hit(w, Hit::Paste(j));
        } else {
            self.bad_mini.push(key);
        }
    }
    unsafe fn count_draft(&mut self, w: HWND) {
        let text = String::from_utf16_lossy(&self.read_edit());
        self.draft_stats = format!(
            "F8   /   {} {}   ·   {} {}   ·   {} {}",
            text.chars().count(),
            self.p.tr("chars", "karakter"),
            text.split_whitespace().count(),
            self.p.tr("words", "kata"),
            text.lines().count(),
            self.p.tr("lines", "baris")
        );
        let d = client_scale(w);
        InvalidateRect(
            w,
            &RECT {
                left: 0,
                top: px(445, d),
                right: px(WIDTH, d),
                bottom: px(475, d),
            },
            0,
        );
    }
    unsafe fn prompt(&mut self, w: HWND, id: usize) {
        self.end_edit(w);
        self.settings(false);
        self.name_mode = id;
        self.naming = Some(
            self.list()
                .get(self.pos)
                .map(|&i| Arc::downgrade(&self.h.0[i].data))
                .unwrap_or_default(),
        );
        self.begin_edit(w, true);
    }
    unsafe fn submit(&mut self, w: HWND, id: usize, s: &str, key: Weak<Payload>) {
        let name = s.trim();
        match id {
            101 if iso_day(name).is_some() => {
                let old = String::from_utf16_lossy(&self.query);
                let next = toggle_filter(&old, &format!("on:{name}"));
                if next.encode_utf16().count() > 96 {
                    self.status = self.p.tr("Query too long", "Pencarian terlalu panjang");
                    return;
                }
                self.query = next.encode_utf16().collect();
                self.pos = 0;
                self.clamp();
            }
            102 if name.to_lowercase().ends_with(".exe")
                && name.len() > 4
                && !name.contains(['/', '\\', ':', '#', '*', '?'])
                && !name.chars().any(char::is_control) =>
            {
                if let Some(p) = auxiliary("exclude.txt") {
                    let mut buf = if p.exists() {
                        let Ok(b) = fs::read_to_string(&p) else {
                            return;
                        };
                        b
                    } else {
                        String::new()
                    };
                    if !buf.lines().any(|l| l.trim().eq_ignore_ascii_case(name)) {
                        buf.push_str(&format!("\r\n{name}\r\n"));
                        if store_small("exclude.txt", buf.as_bytes()).is_none() {
                            self.status = self.p.tr("Save failed", "Gagal menyimpan");
                            return;
                        }
                        self.excluded.stamp = None;
                        self.excluded.refresh();
                    }
                    self.settings(true);
                    self.page = 1;
                    self.cursor = 4;
                }
            }
            103 | 105 if !self.private_session && self.job.is_none() => {
                let Some(old) = self
                    .h
                    .0
                    .iter()
                    .find(|c| Arc::as_ptr(&c.data) == key.as_ptr())
                    .and_then(|c| c.custom.clone())
                else {
                    return;
                };
                let new = if id == 105 {
                    None
                } else if let Some(v) = collection_name(name) {
                    Some(Arc::<str>::from(v))
                } else {
                    self.status = "Invalid name";
                    return;
                };
                let mut h = self.h.clone();
                for c in &mut h.0 {
                    if c.pin && c.custom.as_ref() == Some(&old) {
                        c.custom = new.clone();
                        c.collection = if new.is_some() { c.collection } else { 0 };
                    }
                }
                self.begin_io(w, DiskOp::Save, h);
            }
            _ => self.status = self.p.tr("Invalid input", "Masukan tidak valid"),
        }
        InvalidateRect(w, nil(), 0);
    }
    unsafe fn presets(&self) -> Vec<String> {
        if self.private_session {
            return Vec::new();
        }
        auxiliary("filters.bin")
            .and_then(|p| {
                if fs::metadata(&p).ok()?.len() > 16384 {
                    return None;
                }
                String::from_utf8(crypt(&fs::read(p).ok()?, false)?).ok()
            })
            .unwrap_or_default()
            .lines()
            .filter(|s| !s.is_empty() && s.encode_utf16().count() <= 96)
            .take(5)
            .map(str::to_owned)
            .collect()
    }
    unsafe fn tool(&mut self, w: HWND, id: usize, preset: Option<&str>) {
        self.status = "";
        match id {
            1..=4 => {
                match id {
                    1 => self.extras.lock ^= true,
                    2 => self.extras.snap ^= true,
                    3 => self.extras.monitors ^= true,
                    _ => self.extras.no_icons ^= true,
                }
                if !self.extras.save() {
                    self.status = self.p.tr("Save failed", "Gagal menyimpan");
                }
            }
            5 => {
                self.p.placed = false;
                self.p.v[18] = CENTERED;
                self.place(w);
                self.store();
            }
            6 | 7 | 8 => {
                self.extras.interval = match id {
                    7 => 3,
                    8 => 7,
                    _ => 1,
                };
                if !self.extras.save() {
                    self.status = self.p.tr("Save failed", "Gagal menyimpan");
                }
                if auto_enabled() {
                    SetTimer(w, 10, 1000, None);
                }
            }
            9 => {
                if store_small("defer.update", b"1").is_some() {
                    self.status = self.p.tr("Deferred for 24 hours", "Ditunda 24 jam");
                }
            }
            10 => {
                open_file(w, RELEASES);
            }
            11 => self.prompt(w, 102),
            12 => self.change(w, 109),
            13 => self.prompt(w, 101),
            14 if !self.private_session => {
                let q = String::from_utf16_lossy(&self.query);
                if q.trim().is_empty() || sensitive(&q) || q.chars().any(char::is_control) {
                    self.status = "Check query";
                    return;
                }
                let mut list = self.presets();
                list.retain(|s| s != &q);
                list.insert(0, q);
                list.truncate(5);
                self.status = if crypt(list.join("\n").as_bytes(), true)
                    .and_then(|v| store_small("filters.bin", &v))
                    .is_some()
                {
                    self.p.tr("Saved", "Disimpan")
                } else {
                    "Save failed"
                };
            }
            15 => {
                if let Some(p) = auxiliary("filters.bin") {
                    if fs::remove_file(p).is_err() {
                        self.status = "Delete failed";
                    }
                }
            }
            16 => self.prompt(w, 103),
            17 => {
                let Some(&i) = self.list().get(self.pos) else {
                    return;
                };
                self.submit(w, 105, "", Arc::downgrade(&self.h.0[i].data));
            }
            18 => {
                self.manual.paused ^= true;
                self.queue_focus();
            }
            19 => {
                self.manual.items.pop_front();
                if self.manual.items.is_empty() {
                    self.manual = ManualQueue::default();
                }
                self.manual.total = self.manual.total.saturating_sub(1);
                self.queue_focus();
            }
            20 => self.manual = ManualQueue::default(),
            21 => {
                self.manual.items.make_contiguous().reverse();
                self.queue_focus();
            }
            22 => self.arm_queue(w),
            23 => self.begin_edit(w, true),
            24 => {
                PostMessageW(w, TOOLS, 52, 0);
            }
            25 => {
                PostMessageW(w, TOOLS, 49, 0);
            }
            26 => {
                PostMessageW(w, TOOLS, 50, 0);
            }
            30..=34 if !self.private_session => {
                if let Some(p) = preset {
                    self.end_edit(w);
                    self.query = p.encode_utf16().collect();
                    self.pos = 0;
                    self.clamp();
                }
            }
            40 => self.act(w, 1),
            41..=48 => {
                let Some(c) = self
                    .list()
                    .get(self.pos)
                    .map(|&i| &self.h.0[i])
                    .filter(|c| !c.private)
                else {
                    return;
                };
                let result = if id == 48 {
                    c.paths().map(|v| v.join("\r\n"))
                } else {
                    c.full_text().map(|s| match id {
                        42 => markdown(&s),
                        43 => format!("\"{s}\""),
                        44 => s.to_uppercase(),
                        45 => s.to_lowercase(),
                        46 => s.lines().collect::<Vec<_>>().join(" "),
                        47 => s.trim().to_owned(),
                        _ => s,
                    })
                };
                let Some(text) = result else {
                    return;
                };
                if Clip::new(
                    13,
                    wide(&text).into_iter().flat_map(u16::to_le_bytes).collect(),
                )
                .is_some_and(|c| write(w, &c))
                {
                    self.own = GetClipboardSequenceNumber();
                    ShowWindow(w, SW_HIDE);
                    if !self.target.is_null()
                        && self.target != w
                        && SetForegroundWindow(self.target) != 0
                    {
                        self.pending = 30;
                        SetTimer(w, 2, 20, None);
                    }
                } else {
                    self.status = self.p.tr("Clipboard busy", "Clipboard sibuk");
                }
            }
            60..=66 if self.draft && !self.edit.is_null() && self.naming.is_none() => {
                let s = String::from_utf16_lossy(&self.read_edit());
                let text = match id {
                    60 => s.trim().to_owned(),
                    61 => s
                        .lines()
                        .filter(|s| !s.trim().is_empty())
                        .collect::<Vec<_>>()
                        .join("\r\n"),
                    62 => {
                        let mut v = s.lines().collect::<Vec<_>>();
                        v.sort_unstable();
                        v.join("\r\n")
                    }
                    63 => transform(&s, 80).unwrap_or(s),
                    64 => {
                        if self.job.is_some()
                            || self.paused
                            || self.private_session
                            || self.locked
                            || sensitive(&s)
                        {
                            return;
                        }
                        if let Some(c) = Clip::new(
                            13,
                            wide(&s).into_iter().flat_map(u16::to_le_bytes).collect(),
                        ) {
                            if !c.private {
                                self.end_edit(w);
                                self.receive(w, std::iter::once(c));
                            }
                        }
                        return;
                    }
                    65 => {
                        let Some((rule, body)) = s.split_once('\n') else {
                            return;
                        };
                        let Some((from, to)) = rule.trim_end_matches('\r').split_once("=>") else {
                            return;
                        };
                        if from.is_empty()
                            || body.matches(from).count().saturating_mul(to.len()) > 65536
                        {
                            return;
                        }
                        body.replace(from, to)
                    }
                    _ => {
                        let Ok(v) = json::parse(&s) else {
                            MessageBeep(0);
                            return;
                        };
                        v.pretty(2).replace('\n', "\r\n")
                    }
                };
                if text.encode_utf16().count() <= 65536 {
                    SetWindowTextW(self.edit, wide(&text).as_ptr());
                    self.count_draft(w);
                    SetFocus(self.edit);
                }
            }
            _ => {}
        }
    }
}
unsafe fn tools_popup(w: HWND, kind: usize) {
    if IsWindowVisible(w) == 0 {
        return;
    }
    let mut rows = Vec::<(usize, String)>::new();
    let mut saved = Vec::new();
    let mut selected = None;
    STATE.with(|slot| {
        let Ok(a) = slot.try_borrow() else {
            return;
        };
        if a.privacy
            || a.locked
            || a.preview
            || a.fly.is_some()
            || a.draft != (kind == 53)
            || a.naming.is_some()
        {
            return;
        }
        let t = |en, id| a.p.tr(en, id);
        let mark = |on: bool, label: &str| format!("{}  {label}", if on { "✓" } else { "  " });
        let clip = a.list().get(a.pos).map(|&i| &a.h.0[i]);
        selected = clip.map(|c| Arc::downgrade(&c.data));
        match kind {
            49 => {
                rows.extend([
                    (1, mark(a.extras.lock, t("Lock position", "Kunci posisi"))),
                    (2, mark(a.extras.snap, t("Snap to edges", "Tempel ke tepi"))),
                    (
                        3,
                        mark(
                            a.extras.monitors,
                            t("Remember per monitor", "Ingat per monitor"),
                        ),
                    ),
                    (
                        4,
                        mark(!a.extras.no_icons, t("Source icons", "Ikon aplikasi")),
                    ),
                    (5, t("Center panel", "Tengahkan panel").into()),
                ]);
            }
            50 => {
                for (id, d) in [(6, 1), (7, 3), (8, 7)] {
                    rows.push((
                        id,
                        mark(
                            a.extras.days() == d,
                            &format!(
                                "{}  {}  {}",
                                t("Every", "Setiap"),
                                d,
                                t(if d == 1 { "day" } else { "days" }, "hari")
                            ),
                        ),
                    ));
                }
                if a.ready {
                    rows.push((
                        9,
                        t("Defer startup install 24h", "Tunda instalasi 24 jam").into(),
                    ));
                }
                rows.push((10, t("Releases and previews", "Rilis dan pratinjau").into()));
            }
            9 => {
                rows.push((11, t("Add executable…", "Tambah aplikasi…").into()));
                rows.push((
                    12,
                    format!(
                        "{}  ({})",
                        t("Edit list", "Edit daftar"),
                        a.excluded.names.len()
                    ),
                ));
            }
            52 => {
                if a.settings_open {
                    return;
                }
                if let Some(c) = clip.filter(|c| !c.private) {
                    rows.push((40, t("Original", "Asli").into()));
                    if c.format == 13 {
                        for (i, l) in [
                            t("Plain text", "Teks biasa"),
                            "Markdown",
                            t("Quoted", "Tanda kutip"),
                            "UPPERCASE",
                            "lowercase",
                            t("One line", "Satu baris"),
                            t("Trim", "Pangkas"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            rows.push((41 + i, (*l).into()));
                        }
                    }
                    if c.format == FILES {
                        rows.push((48, t("File paths", "Lokasi berkas").into()));
                    }
                }
            }
            53 => {
                for (i, l) in [
                    t("Trim", "Pangkas"),
                    t("Remove empty lines", "Hapus baris kosong"),
                    t("Sort lines", "Urutkan baris"),
                    t("Remove duplicates", "Hapus duplikat"),
                    t("Save as clip", "Simpan sebagai item"),
                    t("First line   old=>new", "Baris awal   lama=>baru"),
                    "Format JSON",
                ]
                .iter()
                .enumerate()
                {
                    rows.push((60 + i, (*l).into()));
                }
            }
            51 => {
                rows.push((25, t("Panel behavior…", "Perilaku panel…").into()));
                rows.push((26, t("Update options…", "Opsi pembaruan…").into()));
                if a.settings_open {
                    return;
                }
                if let Some(c) = clip.filter(|c| !c.private) {
                    rows.push((24, t("Paste special…", "Tempel khusus…").into()));
                    if c.format == 13 {
                        rows.push((23, t("Edit   F7", "Edit   F7").into()));
                    }
                    if c.custom.is_some() && !a.private_session {
                        rows.push((16, t("Rename collection", "Ganti nama koleksi").into()));
                        rows.push((
                            17,
                            t("Ungroup, keep pins", "Pisahkan, tetap sematkan").into(),
                        ));
                    }
                }
                rows.push((13, t("Date…", "Tanggal…").into()));
                if !a.selection.keys.is_empty() {
                    rows.push((22, t("Queue selection", "Antrekan pilihan").into()));
                }
                if !a.manual.items.is_empty() {
                    rows.extend([
                        (
                            18,
                            if a.manual.paused {
                                t("Resume queue", "Lanjut antrean")
                            } else {
                                t("Pause queue", "Jeda antrean")
                            }
                            .into(),
                        ),
                        (19, t("Skip next", "Lewati berikutnya").into()),
                        (21, t("Reverse queue", "Balik antrean").into()),
                        (20, t("Stop queue", "Hentikan antrean").into()),
                    ]);
                }
                if !a.private_session {
                    saved = a.presets();
                    if !a.query.is_empty() {
                        rows.push((14, t("Save filter", "Simpan filter").into()));
                    }
                    for (j, q) in saved.iter().enumerate() {
                        rows.push((30 + j, format!("{}   {}", j + 1, q)));
                    }
                    if !saved.is_empty() {
                        rows.push((
                            15,
                            t("Clear saved filters", "Hapus filter tersimpan").into(),
                        ));
                    }
                }
            }
            _ => {}
        }
    });
    if rows.is_empty() {
        return;
    }
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let bg = CreateSolidBrush(color(ACTIVE));
    let mut info: MENUINFO = zeroed();
    info.cbSize = size_of::<MENUINFO>() as _;
    info.fMask = MIM_BACKGROUND;
    info.hbrBack = bg;
    SetMenuInfo(menu, &info);
    for (id, label) in rows {
        menu_label(menu, 0, id, &label);
    }
    let d = client_scale(w);
    let mut pt = POINT {
        x: px(WIDTH / 2, d),
        y: px(HEIGHT / 2, d),
    };
    ClientToScreen(w, &mut pt);
    let id = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_CENTERALIGN | TPM_VCENTERALIGN | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        w,
        nil(),
    ) as usize;
    DestroyMenu(menu);
    DeleteObject(bg);
    LABELS.with(|s| *s.borrow_mut() = Vec::new());
    if id == 0 || IsWindowVisible(w) == 0 {
        return;
    }
    STATE.with(|slot| {
        let Ok(mut a) = slot.try_borrow_mut() else {
            return;
        };
        if a.privacy || a.locked || a.draft != (kind == 53) || a.preview {
            return;
        }
        if matches!(id, 16 | 17 | 23 | 24 | 40..=48) {
            if a.settings_open {
                return;
            }
            let Some(key) = selected else {
                return;
            };
            let Some(pos) = a
                .list()
                .iter()
                .position(|&i| Arc::as_ptr(&a.h.0[i].data) == key.as_ptr() && !a.h.0[i].private)
            else {
                return;
            };
            a.pos = pos;
        }
        a.tool(w, id, saved.get(id.wrapping_sub(30)).map(String::as_str));
        a.schedule_info(w);
        InvalidateRect(w, nil(), 0);
    });
}

#[test]
fn independent_work_areas_and_interval_limits() {
    let mut v = Extras::default();
    let area = RECT {
        left: -1920,
        top: 0,
        right: 0,
        bottom: 1040,
    };
    assert_eq!(v.position(area, (400, 500)), (-1160, 270));
    v.places.push([-1920, 0, 0, 1040, -1860, 55]);
    assert_eq!(v.position(area, (400, 500)), (-1860, 55));
    for i in [0, 1, 3, 7, 9, u64::MAX] {
        v.interval = i;
        assert_eq!(v.days(), if i == 3 || i == 7 { i } else { 1 });
    }
}
