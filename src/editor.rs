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
        WM_KEYDOWN => {
            let key = k as u16;
            if draft == 0 && key == VK_V && down(VK_CONTROL) && down(VK_SHIFT) {
                PostMessageW(w, EDIT_PASS, k, l);
                return 0;
            }
            if key == VK_A && down(VK_CONTROL) {
                SendMessageW(e, EM_SETSEL, 0, -1);
                return 0;
            }
            if key == VK_ESCAPE || key == VK_RETURN && (draft == 0 || down(VK_CONTROL)) {
                PostMessageW(w, EDIT_DONE, key as usize, 0);
                return 0;
            }
            if draft == 0
                && (matches!(
                    key,
                    VK_UP | VK_DOWN | VK_TAB | VK_F2 | VK_F3 | VK_F4 | VK_F5 | VK_F6 | VK_F7
                ) || down(VK_CONTROL) && matches!(key, VK_L | VK_P | VK_SPACE | 0x31..=0x36))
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
                || (k == 13 || k == 10) && (draft == 0 || down(VK_CONTROL)) =>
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
        let mut text = if draft {
            let Some(&i) = self.list().get(self.pos) else {
                return;
            };
            let c = &self.h.0[i];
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
        } else {
            self.query.clone()
        };
        text.push(0);
        let scale = client_scale(w);
        let (x, y, width, height, style) = if draft {
            (
                24,
                80,
                368,
                390,
                WS_VSCROLL | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
            )
        } else {
            (47, 70, 306, 23, ES_AUTOHSCROLL as u32)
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
        if SetWindowSubclass(e, Some(edit_proc), 1, draft as usize) == 0 {
            DestroyWindow(e);
            return;
        }
        self.draft = draft;
        self.edit = e;
        let dc = GetDC(w);
        self.edit_font = font(dc, 16, scale);
        ReleaseDC(w, dc);
        SendMessageW(e, WM_SETFONT, self.edit_font as usize, 0);
        SendMessageW(e, EM_SETLIMITTEXT, if draft { 65536 } else { 96 }, 0);
        if !draft {
            SendMessageW(
                e,
                EM_SETCUEBANNER,
                1,
                wide(self.p.tr("Search history", "Cari riwayat")).as_ptr() as isize,
            );
        }
        ShowWindow(e, SW_SHOW);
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
        let draft = self.draft;
        let text = self.read_edit();
        self.end_edit(w);
        if key == VK_ESCAPE {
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
            44..=46 => {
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
                    self.p.tr("Copied", "Disalin")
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
                h.0.swap(i, j);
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
            17 => self.remove_selection(w, None),
            18 => self.undo_removal(w),
            1..=5 | 10 | 40..=43 => self.act(w, id as u32),
            20..=33 => {
                let tag = [
                    "",
                    "#text",
                    "#image",
                    "#video",
                    "#file",
                    "#link",
                    "#color",
                    "#code",
                    "~",
                    "#today",
                    "#yesterday",
                    "#work",
                    "#personal",
                    "#ideas",
                ][id - 20];
                let old = String::from_utf16_lossy(&self.query);
                let text = old
                    .split_whitespace()
                    .filter(|s| !s.starts_with('#'))
                    .collect::<Vec<_>>()
                    .join(" ");
                let q = if id == 20 {
                    String::new()
                } else if id == 28 {
                    format!("~{}", text.trim_start_matches('~'))
                } else {
                    format!("{tag} {text}")
                };
                self.query = q.encode_utf16().take(96).collect();
                self.pos = 0;
                self.clamp();
                if id != 20 {
                    self.begin_edit(w, false);
                }
            }
            _ => {}
        }
        InvalidateRect(w, nil(), 0);
    }
}
unsafe fn popup(w: HWND, filter: bool, l: isize) {
    let mut pt = POINT {
        x: l as i16 as i32,
        y: (l >> 16) as i16 as i32,
    };
    if filter {
        let Area(x, y, _, height) = Hit::Filter.area(0);
        let d = client_scale(w);
        pt = POINT {
            x: px(x, d),
            y: px(y + height, d),
        };
        ClientToScreen(w, &mut pt);
    } else if l == -1 {
        GetCursorPos(&mut pt);
    }
    let mut client = pt;
    ScreenToClient(w, &mut client);
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let mut selected = None;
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
            AppendMenuW(menu, MF_STRING, id, wide(t).as_ptr());
        };
        let p = a.p.clone();
        if filter {
            for (j, t) in [
                p.tr("All", "Semua"),
                p.tr("Text", "Teks"),
                p.tr("Images", "Gambar"),
                "Video",
                p.tr("Files", "Berkas"),
                p.tr("Links", "Tautan"),
                p.tr("Colors", "Warna"),
                p.tr("Code", "Kode"),
                p.tr("Fuzzy search    ~", "Pencarian samar    ~"),
                p.tr("Today", "Hari ini"),
                p.tr("Yesterday", "Kemarin"),
                p.tr("Work", "Kerja"),
                p.tr("Personal", "Pribadi"),
                p.tr("Ideas", "Ide"),
            ]
            .iter()
            .enumerate()
            {
                add(20 + j, t)
            }
        } else {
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
                add(44, p.tr("Copy trimmed", "Salin tanpa spasi luar"));
                add(45, p.tr("Copy uppercase", "Salin huruf besar"));
                add(46, p.tr("Copy lowercase", "Salin huruf kecil"));
            }
            add(3, if c.pin { "Unpin" } else { "Pin" });
            if c.collection != 0 {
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
                add(14, p.tr("Select    Ctrl+Click", "Pilih    Ctrl+Klik"));
            }
            if c.source.is_some() && !(c.private && a.p.v[6] == 0) {
                add(16, p.tr("Filter by app", "Filter aplikasi"));
            }
            if !a.selection.keys.is_empty() {
                add(17, p.tr("Delete selection", "Hapus pilihan"));
            }
            if !a.selection.undo.is_empty() {
                add(
                    18,
                    p.tr("Undo delete    Ctrl+Z", "Batalkan hapus    Ctrl+Z"),
                );
            }
            add(5, p.tr("Delete", "Hapus"));
        }
        ready = true;
    });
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
            }
        })
    }
}
