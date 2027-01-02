// Temporary, DPI-specific list snapshots. No clipboard data is cloned.
// The before/after surfaces are rendered once and released at the final tick.
struct ListFrame {
    tile: Tile,
    keys: Vec<Weak<Payload>>,
    dpi: u32,
}
struct ListMotion {
    old: ListFrame,
    new: ListFrame,
    start: std::time::Instant,
}
impl App {
    unsafe fn snapshot(&self, w: HWND) -> Option<ListFrame> {
        if !self.search.valid
            || !self.animate
            || self.p.v[23] != 0
            || self.motion.is_some()
            || self.closing.is_some()
            || self.settings_open
            || self.privacy
            || self.preview
            || self.draft
            || self.fly.is_some()
            || self.locked
            || MOVING.get().is_some()
            || IsWindowVisible(w) == 0
        {
            return None;
        }
        SURFACE.with(|s| {
            let mut slot = s.try_borrow_mut().ok()?;
            let c = slot.as_mut()?;
            let dpi = c.5;
            if dpi != client_scale(w) {
                return None;
            }
            let r = c.physical(0, 136, WIDTH, FOOT - 136);
            // Bound transient GDI allocations on very large displays.
            if r.right * (r.bottom - r.top) > 600_000 {
                return None;
            }
            let tile = Tile::new(c.0, r.right, r.bottom - r.top)?;
            let saved = SaveDC(c.0);
            if saved == 0 {
                return None;
            }
            let clip = c.2;
            c.2 = RECT {
                left: 0,
                right: WIDTH,
                top: 136,
                bottom: FOOT,
            };
            IntersectClipRect(c.0, 0, r.top, r.right, r.bottom);
            panel(c, self);
            RestoreDC(c.0, saved);
            c.2 = clip;
            if BitBlt(
                tile.0,
                0,
                0,
                r.right,
                r.bottom - r.top,
                c.0,
                0,
                r.top,
                SRCCOPY,
            ) == 0
            {
                return None;
            }
            let keys = self
                .list()
                .iter()
                .skip(self.top)
                .take(ROWS)
                .map(|&i| Arc::downgrade(&self.h.0[i].data))
                .collect();
            Some(ListFrame { keys, tile, dpi })
        })
    }
    unsafe fn animate_list(&mut self, w: HWND, old: Option<ListFrame>) {
        self.list_motion = None;
        if self.pointer.pressed.row().is_some() || self.drag_start.is_some() {
            self.pointer.pressed = Hit::None;
            self.drag_start = None;
            self.reorder = None;
            if GetCapture() == w {
                ReleaseCapture();
            }
        }
        let Some(old) = old else { return };
        if self
            .list()
            .iter()
            .skip(self.top)
            .take(ROWS)
            .map(|&i| Arc::as_ptr(&self.h.0[i].data))
            .eq(old.keys.iter().map(Weak::as_ptr))
        {
            return;
        }
        self.pointer.hot = Hit::None;
        self.hint = false;
        KillTimer(w, 7);
        self.transitions
            .retain(|t| !matches!(t.effect,Effect::Hover(h) if h.row().is_some()));
        let Some(new) = self.snapshot(w) else { return };
        if old.dpi == new.dpi
            && (!self.transitions.is_empty() || SetTimer(w, 6, self.frame_ms(), None) != 0)
        {
            self.list_motion = Some(ListMotion {
                old,
                new,
                start: std::time::Instant::now(),
            });
        }
    }
}
impl ListMotion {
    unsafe fn paint(&self, c: &Canvas) {
        let d = c.5;
        let top = px(136, d);
        let bottom = px(FOOT, d);
        let width = px(WIDTH, d);
        let ms = self.start.elapsed().as_secs_f32() * 1000.;
        let (fade, slide, appear) = list_phase(ms);
        let y = |i: usize| px(136 + ROW_H * i as i32, d) - top;
        let copy = |src: &Tile, src_y: i32, h: i32, dest_y: i32, x: i32, alpha: f32| {
            if alpha <= 0. {
                return;
            }
            if alpha >= 1. {
                BitBlt(c.0, x, top + dest_y, width, h, src.0, 0, src_y, SRCCOPY);
            } else {
                AlphaBlend(
                    c.0,
                    x,
                    top + dest_y,
                    width,
                    h,
                    src.0,
                    0,
                    src_y,
                    width,
                    h,
                    BLENDFUNCTION {
                        BlendOp: 0,
                        BlendFlags: 0,
                        SourceConstantAlpha: (alpha * 255.).round() as u8,
                        AlphaFormat: 0,
                    },
                );
            }
        };
        let save = SaveDC(c.0);
        if save == 0 {
            return;
        }
        IntersectClipRect(c.0, 0, top, width, bottom);
        c.rect(0, 136, WIDTH, FOOT - 136, BG);
        if self.old.keys.is_empty() {
            copy(&self.old.tile, 0, bottom - top, 0, 0, 1. - fade);
        }
        for (i, key) in self.old.keys.iter().enumerate() {
            if !self.new.keys.iter().any(|k| k.ptr_eq(key)) {
                copy(
                    &self.old.tile,
                    y(i),
                    y(i + 1) - y(i),
                    y(i),
                    (px(8, d) as f32 * fade) as i32,
                    1. - fade,
                );
            }
        }
        for (i, key) in self.new.keys.iter().enumerate() {
            let prev = self.old.keys.iter().position(|k| k.ptr_eq(key));
            let offset = prev.map_or(if i == 0 { -px(5, d) } else { px(5, d) }, |p| y(p) - y(i));
            let dest = y(i) + (offset as f32 * (1. - slide)).round() as i32;
            copy(
                &self.new.tile,
                y(i),
                y(i + 1) - y(i),
                dest,
                0,
                if prev.is_some() { 1. } else { appear },
            );
        }
        if self.new.keys.is_empty() {
            copy(&self.new.tile, 0, bottom - top, 0, 0, appear);
        }
        RestoreDC(c.0, save);
    }
}
