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
fn exclusions() -> Vec<String> {
    auxiliary("exclude.txt")
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default()
        .lines()
        .map(|s| s.trim_start_matches('\u{feff}').trim().to_lowercase())
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .collect()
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
impl App {
    unsafe fn place(&self, w: HWND) {
        let mut p = zeroed();
        GetCursorPos(&mut p);
        let anchor = if self.p.v[18] == 0 && self.p.placed {
            POINT {
                x: self.p.x,
                y: self.p.y,
            }
        } else {
            p
        };
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as _;
        GetMonitorInfoW(MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST), &mut mi);
        let r = mi.rcWork;
        let (x, y) = self.p.position(
            (p.x, p.y),
            (r.left, r.top, r.right, r.bottom),
            (WIDTH, HEIGHT),
        );
        SetWindowPos(
            w,
            if self.p.v[20] == 0 {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            },
            x,
            y,
            WIDTH,
            HEIGHT,
            SWP_SHOWWINDOW,
        );
    }
    fn store(&mut self) {
        if persist(&self.p).is_none() {
            self.status = "Pengaturan gagal disimpan"
        }
    }
    unsafe fn expiry(&mut self, w: HWND) {
        KillTimer(w, 3);
        let age = TIMEOUT[self.p.v[15]] * 60;
        if age != 0 {
            let t = now();
            self.h.expire(&self.p, t);
            if let Some(first) = self.h.0.iter().filter(|c| !c.pin).map(|c| c.created).min() {
                SetTimer(
                    w,
                    3,
                    ((first + age).saturating_sub(t).clamp(1, age) * 1000) as u32,
                    None,
                );
            }
        }
        self.clamp();
    }
    fn settings(&mut self, on: bool) {
        self.settings_open = on;
        self.status = "";
        self.confirm = false;
        self.ask = None;
        self.pointer.hot = Hit::None;
        self.cursor = if self.page == 4 { 4 } else { 0 };
    }
    unsafe fn change(&mut self, w: HWND, i: usize) {
        self.status = "";
        if matches!(i, 10 | 11 | 16 | 17) && self.ask != Some(i) {
            self.ask = Some(i);
            self.status = "Klik lagi untuk konfirmasi · Esc batal";
            return;
        }
        let confirmed = self.ask.take() == Some(i);
        if i < 24 && OPTIONS[i] > 1 {
            let old = self.p.v[i];
            let mut n = (old + 1) % OPTIONS[i];
            if i == 5 {
                if !shortcut::apply(w, n == 1) {
                    self.status = "Win + V gagal diubah · Pengaturan tetap";
                    return;
                }
                self.p.v[5] = n;
                if persist(&self.p).is_none() {
                    if shortcut::apply(w, old == 1) {
                        self.p.v[5] = old;
                    }
                    self.status = "Gagal menyimpan · Periksa status Win + V";
                } else {
                    self.status = if n == 1 {
                        "Win + V membuka Relay"
                    } else {
                        "Win + V kembali ke Windows"
                    }
                }
                return;
            }
            if i == 0 {
                UnregisterHotKey(w, 1);
                while n != old && !hotkey(w, n) {
                    n = (n + 1) % OPTIONS[i]
                }
                if n == old {
                    hotkey(w, old);
                    self.status = "Pintasan lain sedang digunakan";
                    return;
                }
            }
            if i == 2 && startup(n != 0).is_none() {
                self.status = "Gagal memperbarui startup";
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
                while n != old && !allowed(n) {
                    n = (n + 1) % OPTIONS[i]
                }
                if n == old {
                    self.status = "Lepas sematan untuk menurunkan batas";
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
                self.ask = Some(i);
                self.status = "Item lama akan dihapus · Klik lagi atau Esc batal";
                return;
            }
            self.p.v[i] = n;
            match i {
                3 if n == 1 => {
                    MessageBeep(0);
                }
                4 => {
                    self.paused = n != 0;
                    KillTimer(w, 1);
                }
                12 | 13 => self.h.fit(&self.p),
                18 | 20 => self.place(w),
                _ => {}
            }
            self.store();
            self.expiry(w);
            return;
        }
        let ok = match i {
            30 => open_file(w, "ms-settings:clipboard"),
            9 => auxiliary("exclude.txt").is_some_and(|f| {
                if let Some(parent) = f.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if !f.exists()
                    && fs::write(
                        &f,
                        "# Satu nama aplikasi per baris, contoh: notepad.exe\r\n",
                    )
                    .is_err()
                {
                    return false;
                }
                open_file(w, &f.to_string_lossy())
            }),
            10 => {
                self.h.clear_unpinned();
                true
            }
            11 => {
                let h = History::default();
                if save(&h).is_some() {
                    self.h = h;
                    true
                } else {
                    false
                }
            }
            16 => auxiliary("pins.backup").is_some_and(|f| {
                let Some(data) = crypt(&self.h.encode(), true) else {
                    return false;
                };
                let Some(dir) = f.parent() else { return false };
                if fs::create_dir_all(dir).is_err() {
                    return false;
                }
                let tmp = f.with_extension("part");
                fs::write(&tmp, data)
                    .and_then(|_| fs::rename(tmp, f))
                    .is_ok()
            }),
            17 => auxiliary("pins.backup").is_some_and(|f| {
                if !fs::metadata(&f).is_ok_and(|m| m.len() <= LIMIT as u64 + 65536) {
                    return false;
                }
                let Some(h) = fs::read(f)
                    .ok()
                    .and_then(|b| crypt(&b, false))
                    .and_then(|b| History::decode(&b))
                else {
                    return false;
                };
                if h.0.len() > self.p.count()
                    || h.0.iter().map(|c| c.data.len()).sum::<usize>() > self.p.limit()
                    || save(&h).is_none()
                {
                    return false;
                }
                self.h = h;
                true
            }),
            23 => {
                self.p.placed = false;
                self.p.v[18] = 2;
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
        self.status = if ok {
            "Selesai"
        } else {
            "Gagal · Periksa berkas dan batas data"
        };
        self.expiry(w)
    }
    unsafe fn settings_input(&mut self, w: HWND, m: u32, k: usize, l: isize) {
        match m {
            WM_KEYDOWN => match k as u16 {
                VK_ESCAPE if self.ask.is_some() => {
                    self.ask = None;
                    self.status = ""
                }
                VK_ESCAPE => self.settings(false),
                VK_TAB | VK_RIGHT | VK_LEFT => {
                    self.page = (self.page + if k == VK_LEFT as usize { 4 } else { 1 }) % 5;
                    self.cursor = if self.page == 4 { 4 } else { 0 };
                    self.ask = None;
                    self.status = ""
                }
                VK_UP | VK_DOWN => {
                    let start = if self.page == 4 { 4 } else { 0 };
                    let len = menu_items(self.page).len() - start;
                    self.cursor = start
                        + (self.cursor.saturating_sub(start)
                            + if k == VK_UP as usize { len - 1 } else { 1 })
                            % len;
                    self.ask = None;
                    self.status = ""
                }
                VK_RETURN | VK_SPACE if l & (1 << 30) == 0 => {
                    self.change(w, menu_items(self.page)[self.cursor])
                }
                _ => return,
            },
            _ => return,
        }
        InvalidateRect(w, nil(), 0);
    }
}
