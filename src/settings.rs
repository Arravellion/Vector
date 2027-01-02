use windows_sys::Win32::System::{Diagnostics::Debug::MessageBeep, ProcessStatus::*, Registry::*};
fn auxiliary(name: &str) -> Option<PathBuf> {
    Some(path()?.with_file_name(name))
}
fn persist(p: &Prefs) -> Option<()> {
    let f = auxiliary("settings.dat")?;
    fs::create_dir_all(f.parent()?).ok()?;
    let tmp = f.with_extension("new");
    fs::write(&tmp, p.bytes()).ok()?;
    fs::rename(tmp, f).ok()
}
#[derive(Default)]
struct Exclusions {
    stamp: Option<(std::time::SystemTime, u64)>,
    names: Vec<String>,
}
impl Exclusions {
    fn refresh(&mut self) {
        if let Some(path) = auxiliary("exclude.txt") {
            self.reload(&path);
        }
    }
    fn reload(&mut self, path: &std::path::Path) {
        let meta = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                *self = Self::default();
                return;
            }
            Err(_) => return,
        };
        let stamp = meta.modified().ok().map(|t| (t, meta.len()));
        if stamp.is_some() && self.stamp == stamp {
            return;
        }
        let Ok(text) = fs::read_to_string(path) else {
            return;
        };
        self.names = text
            .lines()
            .map(|s| s.trim_start_matches('\u{feff}').trim().to_lowercase())
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .collect();
        self.stamp = stamp;
    }
}
unsafe fn startup(on: bool) -> Option<()> {
    let exe = std::env::current_exe().ok()?;
    let cmd = wide(&format!("\"{}\" --background", exe.to_str()?));
    let mut key = nil();
    if RegOpenKeyExW(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
        0,
        KEY_SET_VALUE,
        &mut key,
    ) != 0
    {
        return None;
    }
    let result = if on {
        RegSetValueExW(
            key,
            w!("RelayClip"),
            0,
            REG_SZ,
            cmd.as_ptr().cast(),
            (cmd.len() * 2) as _,
        )
    } else {
        RegDeleteValueW(key, w!("RelayClip"))
    };
    RegCloseKey(key);
    (result == 0 || (!on && result == ERROR_FILE_NOT_FOUND)).then_some(())
}
unsafe fn hotkey(w: HWND, index: usize) -> bool {
    let (m, k) = [
        (MOD_CONTROL | MOD_ALT, 86),
        (MOD_CONTROL | MOD_SHIFT, 86),
        (MOD_ALT, 86),
        (MOD_CONTROL | MOD_ALT, 67),
    ][index];
    RegisterHotKey(w, 1, m | MOD_NOREPEAT, k) != 0
}
unsafe fn open_file(w: HWND, s: &str) -> bool {
    ShellExecuteW(w, w!("open"), wide(s).as_ptr(), nil(), nil(), SW_SHOWNORMAL) as isize > 32
}
unsafe fn memory() -> usize {
    let mut m: PROCESS_MEMORY_COUNTERS = zeroed();
    let len = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    m.cb = len;
    GetProcessMemoryInfo(GetCurrentProcess(), &mut m, len);
    m.WorkingSetSize / 1024
}
unsafe fn work_area(anchor: POINT) -> (RECT, u32) {
    let monitor = MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as _;
    GetMonitorInfoW(monitor, &mut mi);
    let r = mi.rcWork;
    let (mut dpi, mut dy) = (96, 96);
    GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy);
    let fit = ((r.right - r.left) * 96 / WIDTH)
        .min((r.bottom - r.top) * 96 / HEIGHT)
        .max(1) as u32;
    (r, dpi.max(96).min(fit))
}
unsafe fn caret(target: HWND) -> Option<(POINT, i32)> {
    if target.is_null() || IsWindow(target) == 0 {
        return None;
    }
    let mut g: GUITHREADINFO = zeroed();
    g.cbSize = size_of::<GUITHREADINFO>() as _;
    if GetGUIThreadInfo(GetWindowThreadProcessId(target, nil()), &mut g) == 0
        || g.hwndCaret.is_null()
        || g.rcCaret.bottom <= g.rcCaret.top
    {
        return None;
    }
    let mut p = POINT {
        x: g.rcCaret.left,
        y: g.rcCaret.bottom,
    };
    if ClientToScreen(g.hwndCaret, &mut p) == 0 {
        return None;
    }
    Some((p, p.y - (g.rcCaret.bottom - g.rcCaret.top)))
}
impl App {
    unsafe fn place(&self, w: HWND) {
        let mut p = zeroed();
        GetCursorPos(&mut p);
        let caret = if self.p.v[18] == 3 || self.p.v[18] == 0 && !self.p.placed {
            caret(self.target)
        } else {
            None
        };
        let anchor = if let Some((point, _)) = caret {
            point
        } else if self.p.v[18] == 0 && self.p.placed && !self.extras.monitors {
            POINT {
                x: self.p.x,
                y: self.p.y,
            }
        } else {
            p
        };
        let (r, d) = work_area(anchor);
        let d = fit_scale(self.p.scale(d), r.right - r.left, r.bottom - r.top);
        let size = (px(WIDTH, d), px(HEIGHT, d));
        let area = (r.left, r.top, r.right, r.bottom);
        let (x, y) = if self.extras.monitors && self.p.v[18] == 0 && self.p.placed {
            let (x, y) = self.extras.position(r, size);
            (
                x.min(r.right - size.0).max(r.left),
                y.min(r.bottom - size.1).max(r.top),
            )
        } else if let Some((point, top)) = caret {
            caret_origin((point.x, point.y), top, area, size, px(8, d))
        } else {
            self.p
                .position((p.x + 42 - px(42, d), p.y + 24 - px(24, d)), area, size)
        };
        SetWindowPos(
            w,
            if self.p.v[20] == 0 {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            },
            x,
            y,
            size.0,
            size.1,
            SWP_NOACTIVATE,
        );
    }
    fn store(&mut self) {
        if persist(&self.p).is_none() {
            self.status = self
                .p
                .tr("Could not save settings", "Settings gagal disimpan")
        }
    }
    unsafe fn expiry(&mut self, w: HWND) {
        KillTimer(w, 3);
        let age = TIMEOUT[self.p.v[15]] * 60;
        let t = now();
        let old = self.h.0.len();
        let mut next = None;
        for group in &mut self.selection.undo {
            group.retain(|(_, c)| remaining(c, age, self.p.expire_private, t) != Some(0));
        }
        self.selection.undo.retain(|v| !v.is_empty());
        self.h.0.retain(|c| {
            let Some(remaining) = remaining(c, age, self.p.expire_private, t) else {
                return true;
            };
            if remaining == 0 {
                return false;
            }
            next = Some(remaining.min(next.unwrap_or(remaining)));
            true
        });
        if self.h.0.len() != old {
            self.checkpoint(w, true);
            self.search.valid = false;
        }
        if let Some(delay) = next {
            SetTimer(w, 3, (delay * 1000) as u32, None);
        }
        if IsWindowVisible(w) != 0 {
            self.clamp();
        }
    }
    fn settings(&mut self, on: bool) {
        self.selection = Selection::default();
        self.fly = None;
        self.diag = false;
        self.transitions.clear();
        self.settings_open = on;
        self.preview = false;

        self.status = "";
        self.confirm = false;
        self.ask = None;
        self.option = None;
        self.pointer.hot = Hit::None;
        self.cursor = if self.page == 4 { 2 } else { 0 };
    }
    unsafe fn change(&mut self, w: HWND, i: usize) {
        if matches!(i, 49..=51 | 9) {
            PostMessageW(w, TOOLS, i, 0);
            return;
        }
        if self.ask != Some(i) && self.ask.is_some() {
            self.option = None;
        }
        if !matches!(i, 0 | 12..=15 | 18 | 23 | 31) {
            self.option = None;
        }
        if i == 47 {
            let Some(flag) = auxiliary("quick.on") else {
                return;
            };
            if self.quick {
                if !flag.exists() || fs::remove_file(flag).is_ok() {
                    quick_keys(w, false);
                    self.quick = false;
                }
            } else if quick_keys(w, true) {
                if flag.parent().is_some_and(|d| fs::create_dir_all(d).is_ok())
                    && fs::write(flag, []).is_ok()
                {
                    self.quick = true;
                } else {
                    quick_keys(w, false);
                }
            } else {
                self.status = self.p.tr("Shortcut in use", "Pintasan sedang dipakai");
                return;
            }
            self.status = if self.quick { "Ctrl+Alt+1–4" } else { "" };
            return;
        }
        if i == 42 {
            PostMessageW(w, WM_KEYDOWN, VK_F5 as _, 0);
            return;
        }
        if self.job.is_some() && i != 29 {
            return;
        }
        self.status = "";
        if self.p.pin_lock && matches!(i, 11 | 17) && self.h.0.iter().any(|c| c.pin) {
            self.status = self
                .p
                .tr("Turn off Pin lock first", "Nonaktifkan kunci pin dahulu");
            return;
        }
        if matches!(i, 10 | 11 | 16 | 17 | 39 | 43) && self.ask != Some(i) {
            self.ask = Some(i);
            self.status = if i == 43 {
                self.p.tr(
                    "Clear unpinned history? Click again",
                    "Hapus riwayat tanpa pin? Klik lagi",
                )
            } else {
                self.p.tr(
                    "Click again to confirm · Esc cancels",
                    "Klik lagi untuk konfirmasi · Esc batal",
                )
            };
            return;
        }
        let confirmed = self.ask.take() == Some(i);
        if matches!(i, 0 | 12..=15 | 18 | 23 | 31) && self.option.is_none() {
            let (title, _, _) = rows(self, i);
            let n = if i == 31 { 2 } else { OPTIONS[i] };
            let saved = self.p.clone();
            let mut items = Vec::new();
            for j in 0..n {
                if i == 31 {
                    self.p.indonesian = j == 1;
                } else {
                    self.p.v[i] = j
                }
                let value = if i == 14 {
                    format!("{} MiB", SINGLE[j])
                } else {
                    rows(self, i).2
                };
                items.push((j.to_string(), value));
            }
            self.p = saved;
            let start = if i == 31 {
                self.p.indonesian as usize
            } else {
                self.p.v[i]
            };
            self.transition(w, Effect::Reveal, 0., 1., 100.);
            self.fly = Some(Flyout {
                kind: PanelMenu::Option(i),
                groups: vec![(title, items)],
                group: 0,
                top: 0,
                focus: Some(Pick::Item(start)),
                pressed: None,
                confirm: None,
            });
            self.hover(w, Hit::None);
            return;
        }
        let chosen = self.option.take();
        if i == 43 {
            if self.media_job.is_some() || self.exporting {
                self.status = self.p.tr("Wait for transfers", "Tunggu transfer selesai");
                return;
            }
            if purge_session().is_none() {
                self.status = self.p.tr("Cannot clear session", "Gagal menghapus sesi");
                return;
            }
            KillTimer(w, 19);
            self.manual = ManualQueue::default();
            self.private_session = !self.private_session;
            self.h.clear_unpinned();
            self.search.valid = false;
            self.selection = Selection::default();
            self.seen = GetClipboardSequenceNumber();
            self.clamp();
            return;
        }
        if matches!(i, 40 | 41 | 44 | 45) {
            let mut next = self.p.clone();
            if i == 44 {
                next.hide_age = !next.hide_age
            } else if i == 45 {
                next.hide_app = !next.hide_app
            } else if i == 40 {
                next.clear_lock = !next.clear_lock
            } else {
                next.expire_private = !next.expire_private
            }
            if persist(&next).is_some() {
                self.p = next;
                self.expiry(w)
            } else {
                self.status = self.p.tr("Save failed", "Gagal menyimpan")
            }
            return;
        }
        if matches!(i, 31 | 36 | 37 | 38) {
            let mut next = self.p.clone();
            if i == 36 {
                next.remember = !next.remember;
                if !next.remember && purge_session().is_none() {
                    self.status = self
                        .p
                        .tr("Cannot remove saved history", "Gagal menghapus riwayat");
                    return;
                }
            } else if i == 31 {
                next.indonesian = !next.indonesian;
            } else {
                if i == 37 {
                    next.fuzzy = !next.fuzzy
                } else {
                    next.pin_lock = !next.pin_lock
                }
            }
            if persist(&next).is_none() {
                self.status = self
                    .p
                    .tr("Could not save settings", "Settings gagal disimpan");
                return;
            }
            self.p = next;
            if i == 36 {
                self.checkpoint(w, false);
            }
            self.search.valid = false;
            self.clamp();
            return;
        }
        if i < 24 && OPTIONS[i] > 1 {
            let old = self.p.v[i];
            let mut n = chosen.unwrap_or((old + 1) % OPTIONS[i]);
            if i == 5 {
                if !shortcut::apply(w, n == 1) {
                    self.status = self
                        .p
                        .tr("Could not change Win + V", "Win + V gagal diubah");
                    return;
                }
                self.p.v[5] = n;
                if persist(&self.p).is_none() {
                    if shortcut::apply(w, old == 1) {
                        self.p.v[5] = old;
                    }
                    self.status = self.p.tr(
                        "Save failed · Check Win + V",
                        "Gagal menyimpan · Cek Win + V",
                    );
                } else {
                    self.status = if n == 1 {
                        self.p.tr("Win + V opens VECTOR", "Win + V membuka VECTOR")
                    } else {
                        self.p
                            .tr("Windows handles Win + V", "Win + V kembali ke Windows")
                    }
                }
                return;
            }
            if i == 0 {
                UnregisterHotKey(w, 1);
                if n != old && !hotkey(w, n) {
                    n = old;
                }
                if n == old {
                    hotkey(w, old);
                    self.status = self
                        .p
                        .tr("Other shortcuts are in use", "Shortcut lain sudah dipakai");
                    return;
                }
            }
            if i == 2 && startup(n != 0).is_none() {
                self.status = self
                    .p
                    .tr("Could not update startup", "Startup gagal diubah");
                return;
            }
            if matches!(i, 12 | 13) {
                let pins = self.h.0.iter().filter(|c| c.pin);
                let allowed = |n: usize| {
                    if i == 12 {
                        pins.clone().count() <= COUNTS[n]
                    } else {
                        pins.clone().map(|c| c.data.len()).sum::<usize>() <= SIZES[n] * MB
                    }
                };
                if !allowed(n) {
                    n = old;
                }
                if n == old {
                    self.status = self.p.tr(
                        "Unpin items to lower the limit",
                        "Lepas pin untuk menurunkan batas",
                    );
                    return;
                }
            }
            if !confirmed
                && match i {
                    12 => self.h.0.len() > COUNTS[n],
                    13 => self.h.0.iter().map(|c| c.data.len()).sum::<usize>() > SIZES[n] * MB,
                    15 => {
                        n > 0
                            && self.h.0.iter().any(|c| {
                                !c.pin && now().saturating_sub(c.created) >= TIMEOUT[n] * 60
                            })
                    }
                    _ => false,
                }
            {
                self.option = Some(n);
                self.ask = Some(i);
                self.status = self.p.tr(
                    "Delete older clips? Click again or Esc",
                    "Hapus item lama? Klik lagi atau Esc",
                );
                return;
            }
            self.p.v[i] = n;
            match i {
                3 if n == 1 => {
                    MessageBeep(0);
                }
                4 => {
                    KillTimer(w, 17);
                    self.timed = false;
                    self.paused = n != 0;
                    KillTimer(w, 1);
                }
                12 | 13 => {
                    self.h.fit(&self.p);
                    self.checkpoint(w, true);
                    self.search.valid = false
                }
                21 if n == 1 => self.ram = memory(),
                23 if n == 1 => {
                    self.transitions.clear();
                    self.list_motion = None;
                    KillTimer(w, 6);
                }
                18 | 20 => self.place(w),
                _ => {}
            }
            self.store();
            self.expiry(w);
            return;
        }
        let ok = match i {
            46 => open_file(w, RELEASES),
            33 if self.checking => {
                let ok = auxiliary("updates.cancel").is_some_and(|p| {
                    p.parent().is_some_and(|d| fs::create_dir_all(d).is_ok())
                        && fs::write(p, []).is_ok()
                });
                self.status = if ok {
                    self.p.tr("Cancelling…", "Membatalkan…")
                } else {
                    self.p.tr("Cannot cancel", "Gagal membatalkan")
                };
                return;
            }
            48 => {
                if self.checking {
                    return;
                }
                let Some((ver, _, _)) = &self.latest else {
                    self.check_updates(w, true);
                    return;
                };
                if !confirmed {
                    self.ask = Some(48);
                    self.status = self.p.tr(
                        "Skip this version? Click again",
                        "Lewati versi ini? Klik lagi",
                    );
                    return;
                }
                let ok = auxiliary("updates.skip").is_some_and(|p| {
                    p.parent().is_some_and(|d| fs::create_dir_all(d).is_ok())
                        && fs::write(p, ver).is_ok()
                });
                if ok {
                    discard_package();
                    self.ready = false;
                    self.newer = false;
                    self.latest = None;
                }
                ok
            }
            33 if self.ready && auto_enabled() => {
                if confirmed {
                    if let Some(f) = auxiliary("defer.update") {
                        let _ = fs::remove_file(f);
                    }
                    self.restart_update = true;
                    PostMessageW(w, WM_CLOSE, 0, 0);
                } else {
                    self.ask = Some(33);
                    self.status = self.p.tr(
                        "Restart? Pin important clips first",
                        "Mulai ulang? Pin item penting dulu",
                    );
                }
                return;
            }
            33 if self.newer && !auto_enabled() => open_file(w, RELEASES),
            33 => {
                self.check_updates(w, true);
                return;
            }
            35 => {
                if !installed() {
                    self.status = self
                        .p
                        .tr("Portable · Manual updates", "Portabel · Update manual");
                    return;
                }
                let Some(f) = auxiliary("updates.off") else {
                    return;
                };
                if auto_enabled() {
                    KillTimer(w, 10);
                    self.ready = false;
                    discard_package();
                    fs::write(f, []).is_ok()
                } else {
                    let ok = fs::remove_file(f).is_ok();
                    if ok {
                        self.newer = false;
                        self.check_updates(w, false);
                    }
                    ok
                }
            }
            30 => open_file(w, "ms-settings:clipboard"),
            109 => auxiliary("exclude.txt").is_some_and(|f| {
                if let Some(parent) = f.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if !f.exists()
                    && fs::write(
                        &f,
                        self.p.tr(
                            "# One app per line, e.g. notepad.exe\r\n",
                            "# Satu nama aplikasi per baris, contoh: notepad.exe\r\n",
                        ),
                    )
                    .is_err()
                {
                    return false;
                }
                open_file(w, &f.to_string_lossy())
            }),
            10 => {
                self.h.clear_unpinned();
                self.checkpoint(w, true);
                self.selection = Selection::default();
                true
            }
            11 => {
                self.begin_io(w, DiskOp::Save, History::default());
                return;
            }
            16 => {
                self.begin_io(w, DiskOp::Backup, self.h.clone());
                return;
            }
            17 => {
                self.begin_io(w, DiskOp::Restore, History::default());
                return;
            }
            39 => {
                let mut next = Prefs::default();
                for j in [0, 2, 4, 5, 6, 7, 8] {
                    next.v[j] = self.p.v[j]
                }
                next.indonesian = self.p.indonesian;
                next.pin_lock = self.p.pin_lock;
                next.clear_lock = self.p.clear_lock;
                next.expire_private = self.p.expire_private;
                next.remember = self.p.remember;
                next.v[18] = CENTERED;
                if persist(&next).is_none() {
                    false
                } else {
                    self.p = next;
                    self.extras = Extras::default();
                    self.extras.save();
                    self.place(w);
                    true
                }
            }
            34 => {
                self.p.placed = false;
                self.p.v[18] = CENTERED;
                self.place(w);
                persist(&self.p).is_some()
            }
            28 => path().is_some_and(|p| {
                let dir = p.parent().unwrap();
                fs::create_dir_all(dir).is_ok() && open_file(w, &dir.to_string_lossy())
            }),
            29 => {
                self.act(w, 9);
                true
            }
            _ => return,
        };
        self.auto = auto_enabled();
        if !self.auto {
            self.ready = false;
        }
        self.search.valid = false;
        self.status = if ok {
            self.p.tr("Done", "Selesai")
        } else {
            self.p.tr(
                "Failed · Check file and limits",
                "Gagal · Cek file dan batas data",
            )
        };
        self.expiry(w)
    }
    unsafe fn settings_input(&mut self, w: HWND, m: u32, k: usize, l: isize) {
        match m {
            WM_KEYDOWN => {
                self.pointer.keyboard = true;
                match k as u16 {
                    VK_ESCAPE if self.ask.is_some() => {
                        self.ask = None;
                        self.option = None;
                        self.status = ""
                    }
                    VK_ESCAPE => self.settings(false),
                    VK_TAB | VK_RIGHT | VK_LEFT => {
                        let old = self.page;
                        self.page = (self.page + if k == VK_LEFT as usize { 4 } else { 1 }) % 5;
                        self.transition(w, Effect::Tabs(true), old as f32, self.page as f32, 150.);

                        self.cursor = if self.page == 4 { 2 } else { 0 };
                        self.ask = None;
                        self.option = None;
                        self.status = ""
                    }
                    VK_UP | VK_DOWN => {
                        let start = if self.page == 4 { 2 } else { 0 };
                        let len = menu_items(self.page).len() - start;
                        self.cursor = start
                            + (self.cursor.saturating_sub(start)
                                + if k == VK_UP as usize { len - 1 } else { 1 })
                                % len;
                        self.ask = None;
                        self.option = None;
                        self.status = ""
                    }
                    VK_RETURN | VK_SPACE if l & (1 << 30) == 0 => {
                        self.change(w, menu_items(self.page)[self.cursor])
                    }
                    _ => return,
                }
            }
            _ => return,
        }
        InvalidateRect(w, nil(), 0);
    }
}

#[cfg(test)]
#[test]
fn exclusion_cache_handles_edit_read_error_and_removal() {
    let file = std::env::temp_dir().join(format!("relay-{}-exclusions.txt", std::process::id()));
    let mut cache = Exclusions::default();
    fs::write(&file, "# relay\nAPP.exe").unwrap();
    cache.reload(&file);
    assert_eq!(cache.names, ["app.exe"]);
    cache.reload(&file);
    fs::write(&file, [0xff]).unwrap();
    cache.reload(&file);
    assert_eq!(cache.names, ["app.exe"]);
    fs::write(&file, "second.exe").unwrap();
    cache.reload(&file);
    assert_eq!(cache.names, ["second.exe"]);
    fs::remove_file(&file).unwrap();
    cache.reload(&file);
    assert!(cache.names.is_empty());
}
const UPDATE_DONE: u32 = WM_APP + 7;
include!("updater.rs");
unsafe fn cpu_ticks() -> Option<u64> {
    let (mut a, mut b, mut k, mut u) = (zeroed(), zeroed(), zeroed(), zeroed());
    if GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u) == 0 {
        return None;
    }
    let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
    Some(ticks(k) + ticks(u))
}
