const DRAG_CLIP: u32 = WM_APP + 18;
const RELEASE_CACHE: u32 = WM_APP + 19;

impl App {
    unsafe fn discard_ui(&mut self, w: HWND) {
        self.end_edit(w);
        self.fly = None;
        self.copied = false;
        KillTimer(w, 18);
        self.selection = Selection::default();
        self.diag = false;
        self.transitions = Vec::new();
        self.reorder = None;
        self.zoom = 0;
        self.drag_start = None;
        self.drag_clip = None;
        self.closing = None;
        self.motion = None;
        self.list_motion = None;
        self.file_details = Vec::new();
        self.search = SearchCache::default();
        self.query = Vec::new();
        self.preview = false;
        self.visible_rows = 0;
    }
    unsafe fn dismiss(&mut self, w: HWND) {
        if self.animate
            && self.p.v[23] == 0
            && !self.privacy
            && SetTimer(w, 13, self.frame_ms(), None) != 0
        {
            self.end_edit(w);
            self.fly = None;
            self.copied = false;
            KillTimer(w, 18);
            KillTimer(w, 4);
            self.motion = None;
            SetWindowLongW(
                w,
                GWL_EXSTYLE,
                GetWindowLongW(w, GWL_EXSTYLE) | WS_EX_LAYERED as i32,
            );
            self.closing = Some(std::time::Instant::now());
        } else {
            ShowWindow(w, SW_HIDE);
        }
    }
    unsafe fn remove_selection(&mut self, w: HWND, one: Option<usize>) {
        if self.job.is_some() {
            return;
        }
        let before = self.snapshot(w);
        self.selection.remove(&mut self.h, one);
        self.checkpoint(w, true);
        self.copied = false;
        self.search.valid = false;
        self.expiry(w);
        self.animate_list(w, before);
        if !self.selection.undo.is_empty() && SetTimer(w, 12, 10000, None) == 0 {
            self.selection.undo.clear();
        }
    }
    unsafe fn undo_removal(&mut self, w: HWND) {
        if self.job.is_some() {
            return;
        }
        KillTimer(w, 12);
        let before = self.snapshot(w);
        if self.selection.restore(&mut self.h, &self.p) {
            self.checkpoint(w, false);
            self.search.valid = false;
            self.expiry(w);
            self.animate_list(w, before);
            self.status = self.p.tr("Restored", "Dipulihkan");
        }
    }
}

// The shell owns an independent copy. A drag never modifies the clipboard.
unsafe fn drag_out(w: HWND, c: &Clip) -> Option<()> {
    let _ole = OleSession::new()?;
    let mut raw = nil();
    let iid = windows_sys::core::GUID::from_u128(0x0000010e_0000_0000_c000_000000000046);
    if SHCreateDataObject(nil(), 0, nil(), nil(), &iid, &mut raw) < 0 || raw.is_null() {
        return None;
    }
    let obj = Object(raw);
    let h = global_copy(c)?;
    let fmt = FORMATETC {
        cfFormat: c.format as u16,
        ptd: nil(),
        dwAspect: 1,
        lindex: -1,
        tymed: 1,
    };
    let mut medium: STGMEDIUM = zeroed();
    medium.tymed = 1;
    medium.u.hGlobal = h;
    // IUnknown and four IDataObject members precede SetData.
    type SetData = unsafe extern "system" fn(RawCom, *const FORMATETC, *mut STGMEDIUM, i32) -> i32;
    let set: SetData = std::mem::transmute(*(*(obj.0 as *const *const usize)).add(7));
    if set(raw, &fmt, &mut medium, 1) < 0 {
        GlobalFree(h);
        return None;
    }
    let mut result = 0;
    (SHDoDragDrop(w, raw, nil(), 1, &mut result) >= 0).then_some(())
}

impl App {
    unsafe fn start_batch(&mut self, w: HWND) {
        if self.target.is_null() || self.target == w || self.privacy || self.job.is_some() {
            return;
        }
        let Some(clips) = self.selection.ordered(&self.h, self.p.v[6] == 0) else {
            self.status = self.p.tr("Check selected clips", "Periksa item pilihan");
            return;
        };
        let Some(first) = clips.first() else { return };
        if clips.iter().any(|c| {
            c.paths()
                .is_some_and(|paths| paths.iter().any(|p| !std::path::Path::new(p).exists()))
        }) {
            self.status = self.p.tr("Missing file", "Berkas hilang");
            return;
        }
        if !write(w, first) {
            self.status = self.p.tr("Clipboard busy", "Clipboard sibuk");
            return;
        }
        self.own = GetClipboardSequenceNumber();
        self.batch = clips
            .iter()
            .skip(1)
            .map(|c| Arc::downgrade(&c.data))
            .collect();
        ShowWindow(w, SW_HIDE);
        if SetForegroundWindow(self.target) != 0 && SetTimer(w, 2, 20, None) != 0 {
            self.pending = 30
        } else {
            self.batch.clear();
        }
    }
}

// Optional global actions. Register the complete set or roll it back on conflict.
unsafe fn quick_keys(w: HWND, enable: bool) -> bool {
    for n in 0..4 {
        if !enable {
            UnregisterHotKey(w, 30 + n);
            continue;
        }
        if RegisterHotKey(
            w,
            30 + n,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            0x31 + n as u32,
        ) == 0
        {
            for prev in 0..n {
                UnregisterHotKey(w, 30 + prev);
            }
            return false;
        }
    }
    true
}
impl App {
    unsafe fn quick_paste(&mut self, w: HWND, id: usize) {
        if !self.quick
            || self.privacy
            || self.private_session
            || self.locked
            || self.paused
            || self.pending != 0
            || !self.batch.is_empty()
            || IsWindowVisible(w) != 0
        {
            return;
        }
        let target = GetForegroundWindow();
        if target.is_null() || target == w {
            return;
        }
        let Some(c) = self.h.0.iter().find(|c| match id {
            30 => true,
            31 => c.pin,
            32 => c.format == 13,
            33 => c.format == 8,
            _ => false,
        }) else {
            return;
        };
        if c.private
            || c.paths()
                .is_some_and(|v| v.iter().any(|s| !std::path::Path::new(s).exists()))
            || target != GetForegroundWindow()
        {
            return;
        }
        if write(w, c) {
            self.own = GetClipboardSequenceNumber();
            self.target = target;
            if SetTimer(w, 2, 20, None) != 0 {
                self.pending = 30;
            }
        }
    }
}
