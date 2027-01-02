use windows_sys::Win32::UI::Controls::{EM_GETSEL, EM_SETCUEBANNER, EM_SETLIMITTEXT, EM_SETSEL};
const FILTER_MENU: u32 = WM_APP + 13;
const EDIT_DONE: u32 = WM_APP + 14;
const EDIT_PASS: u32 = WM_APP + 15;
unsafe extern "system" fn edit_proc(
    e: HWND,
    m: u32,
    k: usize,
    l: isize,
    _: usize,
    draft: usize,
) -> isize {
    let w = GetParent(e);
    match m {
        WM_SYSKEYDOWN if draft == 0 && (0x31..=0x35).contains(&k) && !down(VK_CONTROL) => {
            PostMessageW(w, m, k, l);
            return 0;
        }
        WM_KEYDOWN => {
            let key = k as u16;
            if key == VK_F8 && draft == 1 {
                PostMessageW(w, TOOLS, 53, 0);
                return 0;
            }
            if draft == 0
                && matches!(key, VK_V | VK_RETURN | VK_Q)
                && down(VK_CONTROL)
                && down(VK_SHIFT)
            {
                PostMessageW(w, EDIT_PASS, k, l);
                return 0;
            }
            if key == VK_A && down(VK_CONTROL) {
                SendMessageW(e, EM_SETSEL, 0, -1);
                return 0;
            }
            if key == VK_ESCAPE || key == VK_RETURN && (draft != 1 || down(VK_CONTROL)) {
                PostMessageW(w, EDIT_DONE, key as usize, 0);
                return 0;
            }
            if draft == 0
                && (matches!(
                    key,
                    VK_UP
                        | VK_DOWN
                        | VK_TAB
                        | VK_F2
                        | VK_F3
                        | VK_F4
                        | VK_F5
                        | VK_F6
                        | VK_F7
                        | VK_F8
                ) || down(VK_CONTROL) && matches!(key, VK_L | VK_P | VK_SPACE | 0x31..=0x35))
            {
                PostMessageW(w, EDIT_PASS, k, l);
                return 0;
            }
            if key == VK_C && down(VK_CONTROL) && draft == 0 {
                let pos = SendMessageW(e, EM_GETSEL, 0, 0) as u32;
                if pos >> 16 == pos & 65535 {
                    PostMessageW(w, EDIT_PASS, k, l);
                    return 0;
                }
            }
        }
        WM_CHAR
            if matches!(k, 1 | 9 | 27)
                || (k == 13 || k == 10) && (draft != 1 || down(VK_CONTROL)) =>
        {
            return 0
        }
        WM_MOUSEWHEEL if draft == 0 => {
            PostMessageW(w, m, k, l);
            return 0;
        }
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(nil(), IDC_IBEAM));
            return 1;
        }
        _ => {}
    }
    DefSubclassProc(e, m, k, l)
}
impl App {
    unsafe fn end_edit(&mut self, w: HWND) {
        if !self.edit.is_null() {
            let edit = std::mem::replace(&mut self.edit, nil());
            if GetFocus() == edit && IsWindowVisible(w) != 0 && GetForegroundWindow() == w {
                SetFocus(w);
            }
            DestroyWindow(edit);
            if !self.edit_font.is_null() {
                DeleteObject(self.edit_font);
                self.edit_font = nil();
            }
            self.draft = false;
            self.naming = None;
            InvalidateRect(w, nil(), 0);
        }
    }
    unsafe fn begin_edit(&mut self, w: HWND, draft: bool) {
        if self.privacy || self.settings_open || self.preview {
            return;
        }
        if !self.edit.is_null() && self.draft == draft {
            SetFocus(self.edit);
            return;
        }
        self.end_edit(w);
        let mut text = if self.naming.is_some() && self.name_mode >= 100 {
            Vec::new()
        } else if draft {
            let Some(&i) = self.list().get(self.pos) else {
                return;
            };
            let c = &self.h.0[i];
            if self.naming.is_some() {
                match self.name_mode {
                    75 => "",
                    76 => c.alias.as_deref().unwrap_or(""),
                    _ => c.custom.as_deref().unwrap_or(""),
                }
                .encode_utf16()
                .collect()
            } else {
                if c.format != 13 || c.private && self.p.v[6] == 0 {
                    return;
                }
                let Some(text) = c.data.read(|b| {
                    b.chunks_exact(2)
                        .map(|u| u16::from_le_bytes([u[0], u[1]]))
                        .collect::<Vec<_>>()
                }) else {
                    return;
                };
                text
            }
        } else {
            self.query.clone()
        };
        text.push(0);
        let scale = client_scale(w);
        let (x, y, width, height, style) = if self.naming.is_some() {
            (26, 90, 360, 26, ES_AUTOHSCROLL as u32)
        } else if draft {
            (
                24,
                80,
                368,
                310,
                WS_VSCROLL | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
            )
        } else {
            (49, 70, 304, 23, ES_AUTOHSCROLL as u32)
        };
        let e = CreateWindowExW(
            0,
            w!("EDIT"),
            text.as_ptr(),
            WS_CHILD | style,
            px(x, scale),
            px(y, scale),
            px(width, scale),
            px(height, scale),
            w,
            1001usize as HMENU,
            GetModuleHandleW(nil()),
            nil(),
        );
        if e.is_null() {
            return;
        }
        if SetWindowSubclass(
            e,
            Some(edit_proc),
            1,
            if self.naming.is_some() {
                2
            } else {
                draft as usize
            },
        ) == 0
        {
            DestroyWindow(e);
            return;
        }
        self.draft = draft;
        self.edit = e;
        let dc = GetDC(w);
        self.edit_font = font(dc, 16, scale);
        ReleaseDC(w, dc);
        SendMessageW(e, WM_SETFONT, self.edit_font as usize, 0);
        SendMessageW(
            e,
            EM_SETLIMITTEXT,
            if self.naming.is_some() && self.name_mode >= 100 {
                96
            } else if self.naming.is_some() {
                24
            } else if draft {
                65536
            } else {
                96
            },
            0,
        );
        if !draft {
            SendMessageW(
                e,
                EM_SETCUEBANNER,
                1,
                wide(self.p.tr("Search history", "Cari riwayat")).as_ptr() as isize,
            );
        }
        ShowWindow(e, SW_SHOW);
        if draft && self.naming.is_none() {
            self.count_draft(w);
        }
        if !draft {
            self.transition(w, Effect::Focus, 0., 1., 110.);
        }
        SetFocus(e);
        SendMessageW(e, EM_SETSEL, text.len() - 1, (text.len() - 1) as isize);
        InvalidateRect(w, nil(), 0);
    }
    unsafe fn read_edit(&self) -> Vec<u16> {
        let mut buf = vec![0; (GetWindowTextLengthW(self.edit).max(0) as usize).min(65536) + 1];
        let n = GetWindowTextW(self.edit, buf.as_mut_ptr(), buf.len() as i32);
        buf.truncate(n.max(0) as usize);
        buf
    }
    unsafe fn finish_edit(&mut self, w: HWND, key: u16) {
        if self.edit.is_null() {
            return;
        }
        let naming = self.naming.take();
        let draft = self.draft;
        let text = self.read_edit();
        self.end_edit(w);
        if key == VK_ESCAPE {
            if !draft && naming.is_none() {
                self.query.clear();
                self.pos = 0;
                self.clamp();
                InvalidateRect(w, nil(), 0);
            }
            return;
        }
        if let Some(key) = naming {
            if self.name_mode >= 100 {
                self.submit(w, self.name_mode, &String::from_utf16_lossy(&text), key);
                return;
            }
            if self.name_mode == 75 {
                self.separator = String::from_utf16_lossy(&text);
                self.choose_action(w, 75);
                self.separator = String::new();
                return;
            }
            if self.name_mode == 76 {
                if !self.private_session && self.job.is_none() {
                    let mut h = self.h.clone();
                    if let Some(c) =
                        h.0.iter_mut()
                            .find(|c| c.pin && Arc::as_ptr(&c.data) == key.as_ptr())
                    {
                        let raw = String::from_utf16_lossy(&text);
                        let name = raw.trim();
                        if name.chars().any(char::is_control) {
                            return;
                        }
                        c.alias = (!name.is_empty()).then(|| Arc::from(name));
                        self.begin_io(w, DiskOp::Save, h);
                    }
                }
                return;
            }
            if let (Some(pos), Some(name)) = (
                self.list()
                    .iter()
                    .position(|&i| Arc::as_ptr(&self.h.0[i].data) == key.as_ptr()),
                collection_name(&String::from_utf16_lossy(&text)),
            ) {
                self.pos = pos;
                self.action(w, 40, Some(name.into()));
            } else {
                self.status = self
                    .p
                    .tr("Invalid name or clip", "Nama atau item tidak valid");
            }
            return;
        }
        if !draft {
            self.act(w, 1);
            return;
        }
        let b = text
            .into_iter()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        if let Some(clip) = Clip::new(13, b) {
            if write(w, &clip) {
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
                self.status = self.p.tr("Clipboard busy", "Clipboard sibuk")
            }
        }
    }
    unsafe fn choose_action(&mut self, w: HWND, id: usize) {
        match id {
            110 => {
                PostMessageW(w, TOOLS, 52, 0);
            }
            111 => {
                PostMessageW(w, TOOLS, 51, 0);
            }
            89..=95 | 97 => self.clipboard_tool(w, id),
            96 => self.arm_queue(w),
            54..=58 => {
                let Some(&i) = self.list().get(self.pos) else {
                    return;
                };
                let c = &self.h.0[i];
                if c.private && self.p.v[6] == 0 {
                    return;
                }
                match id {
                    54 | 55 => {
                        if self.exporting || self.private_session {
                            return;
                        }
                        let items = if id == 54 {
                            vec![c.clone()]
                        } else {
                            let Some(list) = self.selection.ordered(&self.h, true) else {
                                self.status = self.p.tr("Check selection", "Periksa pilihan");
                                return;
                            };
                            list.into_iter().cloned().collect()
                        };
                        let dest = w as usize;
                        self.exporting = std::thread::Builder::new()
                            .spawn(move || {
                                let ok = export_selection(items).is_some();
                                PostMessageW(dest as HWND, EXPORT_DONE, ok as usize, 0);
                            })
                            .is_ok();
                        if self.exporting {
                            self.status = self.p.tr("Exporting…", "Mengekspor…");
                        }
                    }
                    56 => {
                        if let Some(path) = c.paths().and_then(|v| v.into_iter().next()) {
                            if let Some(dir) = std::path::Path::new(&path)
                                .parent()
                                .filter(|p| p.is_absolute() && p.is_dir())
                            {
                                open_file(w, &dir.to_string_lossy());
                            }
                        }
                    }
                    57 => {
                        let result = c
                            .paths()
                            .and_then(|v| v.into_iter().next())
                            .filter(|s| {
                                !s.starts_with(r"\") && s.to_ascii_lowercase().ends_with(".png")
                            })
                            .and_then(|s| {
                                use std::io::Read;
                                let mut data = Vec::new();
                                fs::File::open(s)
                                    .ok()?
                                    .take((self.p.single() + 1) as u64)
                                    .read_to_end(&mut data)
                                    .ok()?;
                                if data.len() > self.p.single() {
                                    return None;
                                }
                                png_clip(data, self.p.single())
                            });
                        if result.is_some_and(|img| write(w, &img)) {
                            self.own = GetClipboardSequenceNumber();
                            self.copied = SetTimer(w, 18, 1000, None) != 0;
                        } else {
                            self.status = self.p.tr("PNG unavailable", "PNG tidak tersedia");
                        }
                    }
                    _ => {
                        self.status = match c.format {
                            13 => "CF_UNICODETEXT",
                            8 if c.data.png => "PNG → CF_DIB",
                            8 => "CF_DIB",
                            FILES => "CF_HDROP",
                            _ => "—",
                        };
                    }
                }
            }
            59..=61 => {
                let Some(&i) = self.list().get(self.pos) else {
                    return;
                };
                let c = &self.h.0[i];
                if c.private && self.p.v[6] == 0 {
                    return;
                }
                let Some(text) = c.full_text() else { return };
                let text = match id {
                    59 => text.to_uppercase(),
                    60 => text.to_lowercase(),
                    _ => markdown(&text),
                };
                if let Some(clip) = Clip::new(
                    13,
                    wide(&text).into_iter().flat_map(u16::to_le_bytes).collect(),
                ) {
                    if write(w, &clip) {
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
                } else {
                    self.status = self.p.tr("Text too long", "Teks terlalu panjang");
                }
            }
            50..=53 | 70..=75 | 80..=88 => {
                let Some(&i) = self.list().get(self.pos) else {
                    return;
                };
                let c = &self.h.0[i];
                if c.private && self.p.v[6] == 0 {
                    return;
                }
                let text = match id {
                    50 => {
                        let Some(paths) = c.paths() else { return };
                        paths.join("\r\n")
                    }
                    51 | 70..=75 => {
                        let Some(clips) = self.selection.ordered(&self.h, self.p.v[6] == 0) else {
                            return;
                        };
                        let Some(lines) = clips
                            .iter()
                            .map(|c| c.full_text())
                            .collect::<Option<Vec<_>>>()
                        else {
                            self.status = self.p.tr("Select text only", "Pilih teks saja");
                            return;
                        };
                        merge_lines(&lines, id, &self.separator)
                    }
                    80..=88 => {
                        let Some(value) = c.full_text().and_then(|s| transform(&s, id)) else {
                            self.status = self
                                .p
                                .tr("Cannot transform selection", "Format tidak sesuai");
                            return;
                        };
                        value
                    }
                    52 => {
                        let Some(text) = c.full_text() else { return };
                        markdown(&text)
                    }
                    _ => {
                        let mut next = self.h.clone();
                        for c in &mut next.0 {
                            if self.selection.selected(c) {
                                if self.private_session
                                    || c.private && self.p.v[6] == 0
                                    || c.paths().is_some_and(|paths| {
                                        paths.iter().any(|s| {
                                            cache_path().is_some_and(|d| {
                                                std::path::Path::new(s).starts_with(d)
                                            })
                                        })
                                    })
                                {
                                    self.status = self
                                        .p
                                        .tr("Cannot pin selection", "Tidak dapat menyematkan");
                                    return;
                                }
                                c.pin = true;
                                c.until = None;
                            }
                        }
                        if self.job.is_none() {
                            self.begin_io(w, DiskOp::Save, next);
                        }
                        return;
                    }
                };
                if Clip::new(
                    13,
                    wide(&text).into_iter().flat_map(u16::to_le_bytes).collect(),
                )
                .is_some_and(|c| write(w, &c))
                {
                    self.own = GetClipboardSequenceNumber();
                    self.copied = SetTimer(w, 18, 1000, None) != 0;
                } else {
                    self.status = self.p.tr("Copy failed", "Gagal menyalin")
                };
            }
            44..=46 | 49 => {
                let Some(&i) = self.list().get(self.pos) else {
                    return;
                };
                let c = &self.h.0[i];
                if c.format != 13 || (c.private && self.p.v[6] == 0) {
                    return;
                }
                let Some(text) = c.data.read(|bytes| {
                    let units: Vec<_> = bytes
                        .chunks_exact(2)
                        .map(|b| u16::from_le_bytes([b[0], b[1]]))
                        .take_while(|v| *v != 0)
                        .collect();
                    String::from_utf16_lossy(&units)
                }) else {
                    return;
                };
                let value = match id {
                    49 => {
                        let Some(url) = clean_url(&text) else { return };
                        url
                    }
                    44 => text.trim().to_owned(),
                    45 => text.to_uppercase(),
                    _ => text.to_lowercase(),
                };
                let bytes = wide(&value)
                    .into_iter()
                    .flat_map(u16::to_le_bytes)
                    .collect();
                self.status = if Clip::new(13, bytes).is_some_and(|c| write(w, &c)) {
                    self.own = GetClipboardSequenceNumber();
                    self.copied = SetTimer(w, 18, 1200, None) != 0;
                    if self.copied {
                        ""
                    } else {
                        self.p.tr("Copied", "Disalin")
                    }
                } else {
                    self.p.tr("Cannot copy text", "Gagal menyalin teks")
                };
            }
            11 => self.begin_edit(w, true),
            12 | 13 if self.only && self.job.is_none() => {
                let (Some(&i), Some(&j)) = (
                    self.list().get(self.pos),
                    self.list().get(if id == 12 {
                        self.pos.wrapping_sub(1)
                    } else {
                        self.pos + 1
                    }),
                ) else {
                    return;
                };
                let mut h = self.h.clone();
                h.arrange(i, j);
                self.pos = if id == 12 { self.pos - 1 } else { self.pos + 1 };
                self.begin_io(w, DiskOp::Save, h);
            }
            14 => {
                if let Some(&i) = self.list().get(self.pos) {
                    self.selection.toggle(&self.h.0[i])
                }
            }
            16 => {
                if let Some(app) = self
                    .list()
                    .get(self.pos)
                    .and_then(|&i| self.h.0[i].source.as_ref())
                {
                    self.query = format!("@{}", app.replace(' ', "_"))
                        .encode_utf16()
                        .collect();
                    self.pos = 0;
                    self.clamp();
                }
            }
            47 | 76 | 77 => {
                self.name_mode = if id == 77 { 75 } else { id };
                if let Some(&i) = self.list().get(self.pos) {
                    self.naming = Some(Arc::downgrade(&self.h.0[i].data));
                    self.begin_edit(w, true);
                    if self.edit.is_null() {
                        self.naming = None;
                    }
                }
            }
            48 => self.start_batch(w),
            17 => self.remove_selection(w, None),
            18 => self.undo_removal(w),
            1..=5 | 10 | 40..=43 => self.act(w, id as u32),
            _ => {}
        }
        InvalidateRect(w, nil(), 0);
    }
}
unsafe fn popup(w: HWND, l: isize) {
    let mut pt = POINT {
        x: l as i16 as i32,
        y: (l >> 16) as i16 as i32,
    };
    if l == -1 {
        GetCursorPos(&mut pt);
    }
    let mut client = pt;
    ScreenToClient(w, &mut client);
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }

    let mut selected = None;
    let bg = CreateSolidBrush(color(ACTIVE));
    let mut info: MENUINFO = zeroed();
    info.cbSize = size_of::<MENUINFO>() as _;
    info.fMask = MIM_BACKGROUND | MIM_APPLYTOSUBMENUS;
    info.hbrBack = bg;
    let mut ready = false;
    STATE.with(|s| {
        let Ok(mut a) = s.try_borrow_mut() else {
            return;
        };
        if a.privacy || a.preview || a.settings_open || a.draft {
            return;
        }
        a.end_edit(w);
        let add = |id: usize, t: &str| {
            menu_label(menu, 0, id, t);
        };
        let p = a.p.clone();
        {
            if l != -1 {
                let d = client_scale(w);
                let Some(j) = a
                    .viewport()
                    .hit(units(client.x, d), units(client.y, d))
                    .row()
                else {
                    return;
                };
                a.pos = a.top + j;
            }
            let Some(&i) = a.list().get(a.pos) else {
                return;
            };
            let c = &a.h.0[i];
            selected = Some(Arc::clone(&c.data));
            add(1, p.tr("Use    Enter", "Pakai    Enter"));
            add(2, p.tr("Copy    Ctrl+C", "Salin    Ctrl+C"));
            if c.format == 13 && !(c.private && p.v[6] == 0) {
                add(
                    10,
                    p.tr(
                        "Paste plain text    Ctrl+Shift+V",
                        "Tempel teks biasa    Ctrl+Shift+V",
                    ),
                );
                add(
                    11,
                    p.tr("Edit before paste    F7", "Edit sebelum tempel    F7"),
                );
                if clean_url(&c.label).is_some() {
                    add(49, p.tr("Copy clean URL", "Salin URL bersih"));
                }
                let sub = CreatePopupMenu();
                if !sub.is_null() {
                    menu_label(
                        sub,
                        0,
                        80,
                        p.tr("Remove duplicate lines", "Hapus baris duplikat"),
                    );
                    menu_label(sub, 0, 81, p.tr("Remove indentation", "Hapus indentasi"));
                    if c.label.trim_start().starts_with(['{', '[']) {
                        menu_label(sub, 0, 82, "Format JSON");
                        menu_label(sub, 0, 83, "Minify JSON");
                    }
                    if !c.private
                        && (["date", "time", "datetime", "year", "month", "day", "uuid"]
                            .iter()
                            .any(|v| c.label.contains(&format!("{{{{{v}}}}}"))))
                    {
                        menu_label(
                            sub,
                            0,
                            89,
                            p.tr("Copy expanded template", "Salin hasil templat"),
                        );
                    }
                    if is_link(&c.label) {
                        if !c.private {
                            menu_label(sub, 0, 90, p.tr("Open link", "Buka tautan"));
                        }
                        menu_label(sub, 0, 84, p.tr("Copy domain", "Salin domain"));
                    }
                    if c.label.starts_with("mailto:") {
                        menu_label(sub, 0, 88, p.tr("Copy email", "Salin email"));
                    }
                    if hex_color(&c.label).is_some() {
                        for (i, label) in [(85, "RGB"), (86, "HEX"), (87, "HSL")] {
                            menu_label(sub, 0, i, label);
                        }
                    }
                    menu_label(
                        menu,
                        MF_POPUP,
                        sub as usize,
                        p.tr("Transform and copy", "Ubah dan salin"),
                    );
                }
                add(59, p.tr("Paste uppercase", "Tempel huruf besar"));
                add(60, p.tr("Paste lowercase", "Tempel huruf kecil"));
                add(61, p.tr("Paste Markdown", "Tempel Markdown"));
                add(44, p.tr("Copy trimmed", "Salin tanpa spasi luar"));
                add(45, p.tr("Copy uppercase", "Salin huruf besar"));
                add(46, p.tr("Copy lowercase", "Salin huruf kecil"));
            }
            if !a.private_session && c.format == 8 {
                add(54, p.tr("Export PNG", "Ekspor PNG"));
            }
            if !a.private_session && !a.selection.keys.is_empty() {
                add(
                    55,
                    p.tr("Export selection to disk", "Ekspor pilihan ke disk"),
                );
            }
            add(58, p.tr("Show format", "Tampilkan format"));
            if c.format == FILES {
                add(56, p.tr("Open file location", "Buka lokasi berkas"));
                if c.label.to_ascii_lowercase().ends_with(".png") {
                    add(57, p.tr("Copy as image", "Salin sebagai gambar"));
                }
                add(50, p.tr("Copy paths", "Salin lokasi"));
            }
            if c.format == 13 && !(c.private && p.v[6] == 0) {
                add(52, p.tr("Copy as Markdown", "Salin sebagai Markdown"));
            }
            if !a.selection.keys.is_empty() {
                let sub = CreatePopupMenu();
                if !sub.is_null() {
                    for (id, name) in [
                        (51, p.tr("New line", "Baris baru")),
                        (70, p.tr("Space", "Spasi")),
                        (71, p.tr("Comma", "Koma")),
                        (72, "Tab"),
                        (73, p.tr("Numbered", "Bernomor")),
                        (74, "Markdown"),
                        (77, p.tr("Custom…", "Kustom…")),
                    ] {
                        menu_label(sub, 0, id, name);
                    }
                    menu_label(
                        menu,
                        MF_POPUP,
                        sub as usize,
                        p.tr("Merge and copy", "Gabung dan salin"),
                    );
                }
                add(53, p.tr("Pin selected", "Pin pilihan"));
            }
            if c.pin && !a.private_session && !c.private {
                add(76, p.tr("Rename favorite…", "Ubah label favorit…"));
            }
            add(3, if c.pin { "Unpin" } else { "Pin" });
            add(
                47,
                p.tr("Pin to named collection…", "Pin ke koleksi kustom…"),
            );
            if c.collection != 0 || c.custom.is_some() {
                add(40, p.tr("Remove from collection", "Keluarkan dari koleksi"))
            }
            for (group, label) in [
                (1, p.tr("Pin to Work", "Pin ke Kerja")),
                (2, p.tr("Pin to Personal", "Pin ke Pribadi")),
                (3, p.tr("Pin to Ideas", "Pin ke Ide")),
            ] {
                if group != c.collection {
                    add(40 + group as usize, label)
                }
            }
            if a.only {
                if a.pos > 0 {
                    add(12, p.tr("Move up", "Naik"))
                }
                if a.pos + 1 < a.list().len() {
                    add(13, p.tr("Move down", "Turun"))
                }
            }
            if !c.pin {
                let expiry = CreatePopupMenu();
                if !expiry.is_null() {
                    for (id, label) in [
                        (91, "30 s"),
                        (92, "1 min"),
                        (93, "5 min"),
                        (97, "15 min"),
                        (94, p.tr("Until exit", "Sampai keluar")),
                        (95, p.tr("Default", "Bawaan")),
                    ] {
                        menu_label(expiry, 0, id, label);
                    }
                    menu_label(
                        menu,
                        MF_POPUP,
                        expiry as usize,
                        p.tr("History expiry", "Masa simpan"),
                    );
                }
                add(14, p.tr("Select    Ctrl+Click", "Pilih    Ctrl+Klik"));
            }
            if c.source.is_some() && !(c.private && a.p.v[6] == 0) {
                add(16, p.tr("Filter by app", "Filter aplikasi"));
            }
            if !a.selection.keys.is_empty() {
                add(
                    48,
                    p.tr(
                        "Paste in order    Ctrl+Enter",
                        "Tempel berurutan    Ctrl+Enter",
                    ),
                );
                add(
                    96,
                    p.tr(
                        "Manual queue   Ctrl+Shift+Q",
                        "Antrean manual   Ctrl+Shift+Q",
                    ),
                );
                add(17, p.tr("Delete selection", "Hapus pilihan"));
            }
            if !a.selection.undo.is_empty() {
                add(
                    18,
                    p.tr("Undo delete    Ctrl+Z", "Batalkan hapus    Ctrl+Z"),
                );
            }
            add(110, p.tr("Paste special…", "Tempel khusus…"));
            add(111, p.tr("Tools   F8", "Alat   F8"));
            add(5, p.tr("Delete", "Hapus"));
        }
        ready = true;
    });
    SetMenuInfo(menu, &info);
    let id = if ready {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            w,
            nil(),
        )
    } else {
        0
    };
    DestroyMenu(menu);
    DeleteObject(bg);
    LABELS.with(|v| *v.borrow_mut() = Vec::new());
    let mut cursor = zeroed();
    if GetCursorPos(&mut cursor) != 0 && WindowFromPoint(cursor) == w {
        let packed = ((cursor.x as u16 as u32) | ((cursor.y as u16 as u32) << 16)) as isize;
        let hit = SendMessageW(w, WM_NCHITTEST, 0, packed);
        SendMessageW(w, WM_SETCURSOR, w as usize, hit);
    }
    if id > 0 {
        STATE.with(|s| {
            if let Ok(mut a) = s.try_borrow_mut() {
                if a.privacy || a.settings_open || IsWindowVisible(w) == 0 {
                    return;
                }
                if let Some(payload) = selected {
                    let Some(pos) = a
                        .list()
                        .iter()
                        .position(|&i| Arc::ptr_eq(&a.h.0[i].data, &payload))
                    else {
                        return;
                    };
                    a.pos = pos;
                }
                a.choose_action(w, id as usize);
                InvalidateRect(w, nil(), 0);
            }
        })
    }
}

// The popup owns labels only for the duration of TrackPopupMenu's nested loop.
thread_local! {static LABELS:RefCell<Vec<Vec<u16>>>=const{RefCell::new(Vec::new())};}
unsafe fn menu_label(menu: HMENU, flags: u32, id: usize, text: &str) {
    let n = LABELS.with(|slot| {
        let mut labels = slot.borrow_mut();
        labels.push(wide(text));
        labels.len()
    });
    AppendMenuW(menu, flags | MF_OWNERDRAW, id, n as *const u16);
}
unsafe fn draw_popup(w: HWND, m: u32, l: isize) -> bool {
    use windows_sys::Win32::UI::Controls::{
        DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU,
    };
    let d = client_scale(w);
    if m == WM_MEASUREITEM {
        let item = &mut *(l as *mut MEASUREITEMSTRUCT);
        if item.CtlType != ODT_MENU {
            return false;
        }
        item.itemWidth = px(238, d) as u32;
        item.itemHeight = px(29, d) as u32;
        return true;
    }
    let item = &*(l as *const DRAWITEMSTRUCT);
    if item.CtlType != ODT_MENU {
        return false;
    }
    LABELS.with(|slot| {
        let rows = slot.borrow();
        let Some(s) = rows.get(item.itemData.wrapping_sub(1)) else {
            return false;
        };
        let dc = item.hDC;
        let mut r = item.rcItem;
        let saved = SaveDC(dc);
        if saved == 0 {
            return false;
        }
        let hot = item.itemState & ODS_SELECTED != 0;
        let brush = GetStockObject(DC_BRUSH);
        SetDCBrushColor(dc, color(if hot { EDGE } else { ACTIVE }));
        FillRect(dc, &r, brush);
        if hot {
            let mut mark = r;
            mark.right = mark.left + px(3, d);
            SetDCBrushColor(dc, color(ACCENT));
            FillRect(dc, &mark, brush);
        }
        r.left += px(14, d);
        r.right -= px(20, d);
        let f = CreateFontW(
            -px(14, d),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            w!("Segoe UI"),
        );
        SelectObject(dc, f);
        SetTextColor(dc, color(if hot { ACCENT } else { WHITE }));
        SetBkMode(dc, TRANSPARENT as i32);
        DrawTextW(
            dc,
            s.as_ptr(),
            -1,
            &mut r,
            DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
        );
        RestoreDC(dc, saved);
        DeleteObject(f);
        true
    })
}
impl Clip {
    fn full_text(&self) -> Option<String> {
        if self.format != 13 {
            return None;
        }
        self.data.read(|bytes| {
            String::from_utf16_lossy(
                &bytes
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes([b[0], b[1]]))
                    .take_while(|&n| n != 0)
                    .collect::<Vec<_>>(),
            )
        })
    }
}
const EXPORT_DONE: u32 = WM_APP + 22;
fn export_selection(items: Vec<Clip>) -> Option<()> {
    let folder = auxiliary("Exports")?.join(format!("{}-{}", now(), std::process::id()));
    fs::create_dir_all(&folder).ok()?;
    for (n, c) in items.into_iter().enumerate() {
        let path = folder.join(format!(
            "{:02}.{}",
            n + 1,
            if c.format == 8 { "png" } else { "txt" }
        ));
        let mut file = fs::File::create_new(&path).ok()?;
        let result = if c.format == 8 {
            if c.data.png {
                c.data.stored(|b| file.write_all(b).ok()).flatten()
            } else {
                c.data.read(|b| save_png(b, &mut file)).flatten()
            }
        } else {
            c.full_text()
                .or_else(|| c.paths().map(|v| v.join("\r\n")))
                .and_then(|s| file.write_all(s.as_bytes()).ok())
        };
        if result.is_none() || file.flush().is_err() {
            drop(file);
            let _ = fs::remove_file(path);
            return None;
        }
    }
    Some(())
}
