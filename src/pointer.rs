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
            let t = 136 + ROW_H * j as i32;
            RECT {
                left: 14,
                top: t,
                right: 402,
                bottom: t + ROW_H - 1,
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
                top: px(FOOT, dpi),
                right: px(WIDTH, dpi),
                bottom: px(HEIGHT, dpi),
            };
            if !matches!(
                (self.pointer.hot, h),
                (Hit::Paste(_), Hit::Paste(_))
                    | (Hit::Delete(_), Hit::Delete(_))
                    | (Hit::More(_), Hit::More(_))
            ) && !self.diag
            {
                InvalidateRect(w, &r, 0);
            }
            self.redraw_hit(w, self.pointer.hot);
            let old = self.pointer.hot;
            if old.clickable() {
                self.transition(w, Effect::Hover(old), 1., 0., 100.);
            }
            if h.clickable() {
                self.transition(w, Effect::Hover(h), 0., 1., 100.);
            }
            if self.hint {
                InvalidateRect(w, nil(), 0);
            }
            self.hint = false;
            KillTimer(w, 7);
            if !self.diag
                && !self.settings_open
                && h.clickable()
                && !matches!(h, Hit::Paste(_) | Hit::Search | Hit::Diagnostic(_))
            {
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
                self.reorder = None;
                self.drag_start = None;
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
                    if (self.only
                        || !self.manual.paused && self.manual.items.iter().any(|k| k.ptr_eq(key)))
                        && !self.private_session
                        && x >= 0
                        && x < WIDTH
                        && y >= 136
                        && y < FOOT
                    {
                        self.reorder = Some(key.clone());
                        self.drag_start = None;
                        self.pointer.pressed = Hit::None;
                        return;
                    }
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
        let h = self.hit_at(x, y);
        if self.list_motion.is_some() && h.row().is_some() && m == WM_MOUSEMOVE {
            return;
        }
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
        if self.pointer.hot != hot {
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
                    if down(VK_SHIFT) {
                        for n in self.pos.min(self.top + row)..=self.pos.max(self.top + row) {
                            if let Some(&idx) = self.list().get(n) {
                                let clip = &self.h.0[idx];
                                if !self.selection.selected(clip) {
                                    self.selection.toggle(clip)
                                }
                            }
                        }
                        InvalidateRect(w, nil(), 0);
                        return;
                    }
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
        if let Some(key) = self.reorder.take() {
            if GetCapture() == w {
                ReleaseCapture();
            }
            if !self.only && !self.manual.paused && !self.private_session {
                if let Some(i) = h.row().and_then(|j| self.list().get(self.top + j).copied()) {
                    if let (Some(src), Some(dst)) = (
                        self.manual.items.iter().position(|k| k.ptr_eq(&key)),
                        self.manual
                            .items
                            .iter()
                            .position(|k| k.as_ptr() == Arc::as_ptr(&self.h.0[i].data)),
                    ) {
                        if let Some(item) = self.manual.items.remove(src) {
                            self.manual.items.insert(dst, item);
                            self.queue_focus();
                            InvalidateRect(w, nil(), 0);
                        }
                    }
                }
            } else if self.only && !self.private_session && self.job.is_none() {
                if let Some(dest) = h.row().and_then(|j| self.list().get(self.top + j).copied()) {
                    if let Some(src) = self
                        .h
                        .0
                        .iter()
                        .position(|c| c.pin && Arc::as_ptr(&c.data) == key.as_ptr())
                    {
                        if src != dest && self.h.0[dest].pin {
                            let mut next = self.h.clone();
                            next.arrange(src, dest);
                            self.begin_io(w, DiskOp::Save, next);
                        }
                    }
                }
            }
            InvalidateRect(w, nil(), 0);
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
            Hit::Chip(i) => {
                let q = String::from_utf16_lossy(&self.query);
                self.query = q
                    .split_whitespace()
                    .enumerate()
                    .filter_map(|(j, w)| (j != i).then_some(w))
                    .collect::<Vec<_>>()
                    .join(" ")
                    .encode_utf16()
                    .collect();
                self.pos = 0;
                self.clamp();
            }
            Hit::Undo => self.undo_removal(w),
            Hit::Filter => {
                PostMessageW(w, FILTER_MENU, 0, 0);
            }
            Hit::Pause => self.act(w, 6),
            Hit::Close => self.act(w, 8),
            Hit::Settings => self.settings(true),
            Hit::Diagnostic(i) => self.diagnostic_action(w, i),
            Hit::Back => self.settings(self.diag),
            Hit::ResetQuery => {
                self.query.clear();
                self.pos = 0;
                self.clamp()
            }
            Hit::History | Hit::Pinned => {
                if (clicked == Hit::Pinned) != self.only {
                    self.transition(
                        w,
                        Effect::Tabs(false),
                        self.only as u8 as f32,
                        (!self.only) as u8 as f32,
                        130.,
                    );
                    self.act(w, 7)
                }
            }
            Hit::Clear if !self.selection.keys.is_empty() => self.remove_selection(w, None),
            Hit::Clear => self.act(w, 4),
            Hit::Tab(i) => {
                self.transition(w, Effect::Tabs(true), self.page as f32, i as f32, 130.);
                self.page = i;

                self.cursor = if i == 4 { 2 } else { 0 };
                self.ask = None;
                self.option = None;
                self.status = "";
            }
            Hit::Setting(i) => {
                self.cursor = i;
                if let Some(&id) = menu_items(self.page).get(i) {
                    let before = rows(self, id).2;
                    self.change(w, id);
                    let after = rows(self, id).2;
                    if before != after
                        && (after == self.p.tr("Off", "Nonaktif")
                            || after == self.p.tr("On", "Aktif"))
                    {
                        let on = after == self.p.tr("On", "Aktif");
                        self.transition(
                            w,
                            Effect::Switch(self.page, i),
                            (!on) as u8 as f32,
                            on as u8 as f32,
                            125.,
                        );
                    }
                }
            }
            Hit::More(i) => {
                self.pos = self.top + i;
                PostMessageW(w, WM_CONTEXTMENU, w as usize, -1);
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
        if self.fly.is_none()
            && self.hit_at(x, y) == clicked
            && matches!(
                clicked,
                Hit::Setting(_)
                    | Hit::Diagnostic(_)
                    | Hit::Pause
                    | Hit::Tab(_)
                    | Hit::Pinned
                    | Hit::History
            )
        {
            self.pointer.hot = clicked;
        }
        InvalidateRect(w, nil(), 0);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Effect {
    Hover(Hit),
    Menu(Pick),
    Reveal,
    Focus,
    Switch(usize, usize),
    Tabs(bool),
}
struct Tween {
    effect: Effect,
    start: std::time::Instant,
    duration: f32,
    from: f32,
    to: f32,
}
impl Tween {
    fn value(&self) -> f32 {
        self.from + (self.to - self.from) * ease(self.start.elapsed().as_secs_f32() / self.duration)
    }
}
impl App {
    fn level(&self, key: Effect, default: f32) -> f32 {
        self.transitions
            .iter()
            .find(|t| t.effect == key)
            .map_or(default, Tween::value)
    }
    fn heat(&self, h: Hit) -> f32 {
        self.level(Effect::Hover(h), (self.pointer.hot == h) as u8 as f32)
    }
    unsafe fn transition(&mut self, w: HWND, key: Effect, from: f32, to: f32, ms: f32) {
        let old = self.level(key, from);
        self.transitions.retain(|t| t.effect != key);
        if !self.animate || self.p.v[23] == 1 || MOVING.get().is_some() || old == to {
            return;
        }
        if self.transitions.is_empty()
            && self.list_motion.is_none()
            && SetTimer(w, 6, self.frame_ms(), None) == 0
        {
            return;
        }
        self.transitions.push(Tween {
            effect: key,
            start: std::time::Instant::now(),
            duration: ms / 1000.
                * if matches!(key, Effect::Hover(_) | Effect::Menu(_) | Effect::Focus) {
                    (old - to).abs().max(0.35)
                } else {
                    1.
                },
            from: old,
            to,
        });
    }
    unsafe fn tick_ui(&mut self, w: HWND) {
        let mut menu = false;
        for t in &self.transitions {
            match t.effect {
                Effect::Hover(h) => self.redraw_hit(w, h),
                Effect::Switch(page, j) if page == self.page => self.redraw_hit(w, Hit::Setting(j)),
                Effect::Tabs(settings) => {
                    let d = client_scale(w);
                    let y = if settings { 93 } else { 132 };
                    let r = RECT {
                        left: 0,
                        right: px(WIDTH, d),
                        top: px(y, d),
                        bottom: px(y + 3, d),
                    };
                    InvalidateRect(w, &r, 0);
                }
                Effect::Menu(_) | Effect::Reveal => menu = true,
                Effect::Focus => self.redraw_hit(w, Hit::Search),
                _ => {}
            }
        }
        if menu && self.fly.is_some() {
            let d = client_scale(w);
            let r = RECT {
                left: px(16, d),
                right: px(400, d),
                top: px(139, d),
                bottom: px(FOOT, d),
            };
            InvalidateRect(w, &r, 0);
        }
        self.transitions
            .retain(|t| t.start.elapsed().as_secs_f32() < t.duration);
        if let Some(m) = &self.list_motion {
            let d = client_scale(w);
            let r = RECT {
                left: 0,
                top: px(136, d),
                right: px(WIDTH, d),
                bottom: px(FOOT, d),
            };
            InvalidateRect(w, &r, 0);
            if m.start.elapsed().as_millis() >= 160 {
                self.list_motion = None;
                let mut pt = zeroed();
                if GetCursorPos(&mut pt) != 0 && WindowFromPoint(pt) == w {
                    ScreenToClient(w, &mut pt);
                    let h = self.hit_at(units(pt.x, d), units(pt.y, d));
                    if h.row().is_some() {
                        self.hover(w, h)
                    }
                }
                self.schedule_info(w);
            }
        }
        if let Some((_, since)) = &self.flash {
            if since.elapsed().as_millis() >= 250 {
                self.flash = None;
            }
            self.redraw_hit(w, Hit::Paste(0));
        }
        if self.transitions.is_empty() && self.list_motion.is_none() && self.flash.is_none() {
            KillTimer(w, 6);
        }
    }
}
