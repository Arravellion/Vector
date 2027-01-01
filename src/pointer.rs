use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
impl App {
    fn viewport(&self) -> View {
        View {
            settings: self.settings_open,
            page: self.page,
            rows: self.visible_rows,
            query: !self.query.is_empty(),
            clear: !self.only && self.h.0.iter().any(|c| !c.pin),
        }
    }
    unsafe fn redraw_hit(&self, w: HWND, h: Hit) {
        if !h.clickable() {
            return;
        }
        let Area(x, y, dx, dy) = if h == Hit::ResetQuery { Hit::Search } else { h }.area(self.page);
        let rect = if let Some(j) = h.row() {
            let t = 136 + 60 * j as i32;
            RECT {
                left: 14,
                top: t,
                right: 402,
                bottom: t + 59,
            }
        } else {
            RECT {
                left: x,
                top: y,
                right: x + dx,
                bottom: y + dy,
            }
        };
        let dpi = client_scale(w);
        let r = RECT {
            left: px(rect.left, dpi),
            top: px(rect.top, dpi),
            right: px(rect.right, dpi),
            bottom: px(rect.bottom, dpi),
        };
        InvalidateRect(w, &r, 0);
    }
    unsafe fn hover(&mut self, w: HWND, h: Hit) {
        if self.pointer.hot != h {
            let dpi = client_scale(w);
            let r = RECT {
                left: 0,
                top: px(498, dpi),
                right: px(WIDTH, dpi),
                bottom: px(HEIGHT, dpi),
            };
            InvalidateRect(w, &r, 0);
            self.redraw_hit(w, self.pointer.hot);
            KillTimer(w, 6);
            self.hover_start = if !matches!(h, Hit::Search | Hit::Drag)
                && h.clickable()
                && self.animate
                && self.p.v[23] == 0
                && SetTimer(w, 6, 16, None) != 0
            {
                Some(std::time::Instant::now())
            } else {
                None
            };
            if self.hint || self.pointer.hot.row().is_some() != h.row().is_some() {
                InvalidateRect(w, nil(), 0);
            }
            self.hint = false;
            KillTimer(w, 7);
            if h.clickable() && !matches!(h, Hit::Paste(_) | Hit::Search) {
                SetTimer(w, 7, 480, None);
            }
            self.pointer.hot = h;
            self.redraw_hit(w, h)
        }
    }
    unsafe fn pointer_event(&mut self, w: HWND, m: u32, l: isize) {
        match m {
            WM_MOUSELEAVE => {
                self.pointer.tracking = false;
                self.pointer.clicked_at = None;
                self.hover(w, Hit::None);
                return;
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                self.pointer.pressed = Hit::None;
                if m == WM_CANCELMODE && GetCapture() == w {
                    ReleaseCapture();
                }
                self.hover(w, Hit::None);
                return;
            }
            _ => {}
        }
        if MOVING.get().is_some() {
            return;
        }
        let dpi = client_scale(w);
        let x = units(l as i16 as i32, dpi);
        let y = units((l >> 16) as i16 as i32, dpi);
        if m != WM_MOUSEMOVE && m != WM_LBUTTONDOWN {
            self.drag_start = None;
        }
        if m == WM_MOUSEMOVE {
            if let Some((sx, sy, ref key)) = self.drag_start {
                if GetCapture() == w
                    && down(VK_LBUTTON)
                    && ((x - sx).abs() >= 6 || (y - sy).abs() >= 6)
                {
                    self.drag_clip = self
                        .h
                        .0
                        .iter()
                        .find(|c| key.as_ptr() == Arc::as_ptr(&c.data))
                        .cloned();
                    self.drag_start = None;
                    self.pointer.pressed = Hit::None;
                    ReleaseCapture();
                    PostMessageW(w, DRAG_CLIP, 0, 0);
                    return;
                }
            }
            let was_keyboard = self.pointer.keyboard;
            if !self.pointer.moved(x, y) {
                return;
            }
            if was_keyboard && self.settings_open {
                self.redraw_hit(w, Hit::Setting(self.cursor));
            }
        }
        let h = self.viewport().hit(x, y);
        if m == WM_MOUSEMOVE && !self.pointer.tracking {
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                dwFlags: TME_LEAVE,
                hwndTrack: w,
                dwHoverTime: 0,
            };
            self.pointer.tracking = TrackMouseEvent(&mut t) != 0;
        }
        let hot = if self.pointer.pressed.clickable() && self.pointer.pressed != h {
            Hit::None
        } else {
            h
        };
        if self.pointer.hot != hot || !hot.clickable() {
            SetCursor(LoadCursorW(
                nil(),
                if hot == Hit::Search {
                    IDC_IBEAM
                } else if hot.clickable() {
                    IDC_HAND
                } else {
                    IDC_ARROW
                },
            ));
        }
        self.hover(w, hot);
        if m == WM_MOUSEMOVE {
            return;
        }
        if m == WM_LBUTTONDOWN {
            if h == Hit::Search {
                self.begin_edit(w, false);
                return;
            }
            self.end_edit(w);
            self.drag_start = None;
            if let Hit::Paste(row) = h {
                if let Some(&i) = self.list().get(self.top + row) {
                    let c = &self.h.0[i];
                    if down(VK_CONTROL) || !self.selection.keys.is_empty() {
                        self.selection.toggle(c);
                        self.pos = self.top + row;
                        self.pointer.pressed = Hit::None;
                        InvalidateRect(w, nil(), 0);
                        return;
                    }
                    if !(c.private && self.p.v[6] == 0) {
                        self.drag_start = Some((x, y, Arc::downgrade(&c.data)));
                    }
                }
            }
            if h.clickable() {
                self.pointer.pressed = h;
                SetCapture(w);
                self.redraw_hit(w, h)
            }
            return;
        }
        let clicked = self.pointer.release(h);
        if GetCapture() == w {
            ReleaseCapture();
        }
        if !clicked.clickable() {
            self.redraw_hit(w, h);
            return;
        }
        match clicked {
            Hit::Filter => {
                PostMessageW(w, FILTER_MENU, 0, 0);
            }
            Hit::Pause => self.act(w, 6),
            Hit::Close => self.act(w, 8),
            Hit::Settings => self.settings(true),
            Hit::Back => self.settings(false),
            Hit::ResetQuery => {
                self.query.clear();
                self.pos = 0;
                self.clamp()
            }
            Hit::History | Hit::Pinned => {
                if (clicked == Hit::Pinned) != self.only {
                    self.act(w, 7)
                }
            }
            Hit::Clear if !self.selection.keys.is_empty() => self.remove_selection(w, None),
            Hit::Clear => self.act(w, 4),
            Hit::Tab(i) => {
                self.page = i;
                if i == 4 {
                    self.ram = memory();
                }
                self.cursor = if i == 4 { 4 } else { 0 };
                self.ask = None;
                self.status = "";
            }
            Hit::Setting(i) => {
                self.cursor = i;
                self.change(w, menu_items(self.page)[i])
            }
            Hit::Pin(i) | Hit::Delete(i) | Hit::Paste(i) => {
                self.pos = self.top + i;
                self.act(
                    w,
                    match clicked {
                        Hit::Pin(_) => 3,
                        Hit::Delete(_) => 5,
                        _ => 1,
                    },
                );
            }
            _ => {}
        }
        self.pointer.after_click(x, y);
        InvalidateRect(w, nil(), 0);
    }
}
