thread_local! {static SURFACE:RefCell<Option<Canvas>>=const{RefCell::new(None)};}
struct OwnedIcon(HICON);
impl Drop for OwnedIcon {
    fn drop(&mut self) {
        unsafe {
            DestroyIcon(self.0);
        }
    }
}
thread_local! {
static ICONS:RefCell<Vec<((usize,u32),OwnedIcon)>>=const{RefCell::new(Vec::new())};
static FRAME_US:std::cell::Cell<u128>=const{std::cell::Cell::new(0)};
static DRAG_BLITS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}
fn release_surface() {
    ICONS.with(|v| v.borrow_mut().clear());
    SURFACE.with(|s| {
        if let Ok(mut slot) = s.try_borrow_mut() {
            slot.take();
        }
    })
}
struct Canvas(
    HDC,
    RefCell<[HFONT; 23]>,
    RECT,
    HBITMAP,
    HGDIOBJ,
    u32,
    RefCell<MiniCache>,
    RefCell<Option<Tile>>,
    RefCell<Vec<((i32, i32, u32, Option<bool>), Tile)>>,
);
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.0, self.4);
            DeleteObject(self.3);
            DeleteDC(self.0);
            for f in self.1.get_mut() {
                if !f.is_null() {
                    DeleteObject(*f);
                }
            }
        }
    }
}
unsafe fn client_scale(w: HWND) -> u32 {
    let mut r = zeroed();
    GetClientRect(w, &mut r);
    ((r.right * 96 + WIDTH / 2) / WIDTH).max(1) as u32
}
unsafe fn paint(w: HWND) {
    let started = std::time::Instant::now();
    let mut ps = zeroed();
    let region = if MOVING.get().is_none() {
        CreateRectRgn(0, 0, 0, 0)
    } else {
        nil()
    };
    let complex = !region.is_null() && GetUpdateRgn(w, region, 0) == COMPLEXREGION;
    let dc = BeginPaint(w, &mut ps);
    let r = ps.rcPaint;
    let dpi = client_scale(w);
    SURFACE.with(|slot| {
        let Ok(mut buf) = slot.try_borrow_mut() else {
            return;
        };
        if MOVING.get().is_some() && STATE.with(|s| s.try_borrow().is_ok_and(|a| !a.privacy)) {
            if let Some(c) = buf.as_ref().filter(|c| c.5 == dpi) {
                DRAG_BLITS.set(DRAG_BLITS.get() + 1);
                BitBlt(
                    dc,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    c.0,
                    r.left,
                    r.top,
                    SRCCOPY,
                );
                return;
            }
        }
        let fresh = buf.as_ref().is_none_or(|c| c.5 != dpi);
        if fresh {
            let mem = CreateCompatibleDC(dc);
            if mem.is_null() {
                return;
            }
            let bmp = CreateCompatibleBitmap(dc, px(WIDTH, dpi), px(HEIGHT, dpi));
            if bmp.is_null() {
                DeleteDC(mem);
                return;
            }
            let old = SelectObject(mem, bmp);
            if old.is_null() {
                DeleteObject(bmp);
                DeleteDC(mem);
                return;
            }

            *buf = Some(Canvas(
                mem,
                RefCell::new([nil(); 23]),
                zeroed(),
                bmp,
                old,
                dpi,
                RefCell::default(),
                RefCell::default(),
                RefCell::default(),
            ));
        }
        let c = buf.as_mut().unwrap();
        let r = if fresh {
            c.physical(0, 0, WIDTH, HEIGHT)
        } else {
            r
        };
        c.2 = RECT {
            left: 0,
            right: WIDTH,
            top: units(r.top, dpi) - 1,
            bottom: units(r.bottom, dpi) + 2,
        };
        STATE.with(|s| {
            if let Ok(a) = s.try_borrow() {
                if a.p.v[22] != 0 {
                    c.6.borrow_mut().0.clear()
                } else {
                    c.6.borrow_mut().0.truncate(a.visible_rows)
                }
                let saved = SaveDC(c.0);
                if complex && !fresh && saved != 0 {
                    SelectClipRgn(c.0, region);
                } else {
                    IntersectClipRect(c.0, r.left, r.top, r.right, r.bottom);
                }
                if let Some(m) = a.list_motion.as_ref().filter(|m| {
                    m.old.dpi == dpi
                        && !a.settings_open
                        && !a.privacy
                        && !a.preview
                        && !a.draft
                        && a.fly.is_none()
                }) {
                    let top = px(136, dpi);
                    let bottom = px(FOOT, dpi);
                    if r.top < top || r.bottom > bottom {
                        let state = SaveDC(c.0);
                        if state != 0 {
                            ExcludeClipRect(c.0, 0, top, px(WIDTH, dpi), bottom);
                            layout(c, &a);
                            RestoreDC(c.0, state);
                        }
                    }
                    if r.bottom > top && r.top < bottom {
                        m.paint(c)
                    }
                } else {
                    layout(c, &a);
                }
                RestoreDC(c.0, saved);
                BitBlt(
                    dc,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    c.0,
                    r.left,
                    r.top,
                    SRCCOPY,
                );
            }
        });
    });
    if !region.is_null() {
        DeleteObject(region);
    }
    EndPaint(w, &ps);
    FRAME_US.set(started.elapsed().as_micros());
}
unsafe fn font(dc: HDC, size: i32, dpi: u32) -> HFONT {
    let create = |family| {
        CreateFontW(
            -px(size, dpi).max(11),
            0,
            0,
            0,
            if size >= 18 { 700 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            family,
        )
    };
    if size <= 12 {
        return create(w!("Consolas"));
    }
    let f = create(w!("Segoe UI Variable Text"));
    if !f.is_null() {
        let mut name = [0; 64];
        let prev = SelectObject(dc, f);
        GetTextFaceW(dc, 64, name.as_mut_ptr());
        SelectObject(dc, prev);
        if name.starts_with(&"Segoe UI Variable".encode_utf16().collect::<Vec<_>>()) {
            return f;
        }
        DeleteObject(f);
    }
    create(w!("Segoe UI"))
}
impl Canvas {
    fn physical(&self, x: i32, y: i32, w: i32, h: i32) -> RECT {
        RECT {
            left: px(x, self.5),
            top: px(y, self.5),
            right: px(x + w, self.5),
            bottom: px(y + h, self.5),
        }
    }
    // Borrow the live window class icon. Never load an executable or message another UI thread.
    fn source_icon(&self, c: &Clip, y: i32) -> bool {
        let Some((window, pid)) = c.origin else {
            return false;
        };
        unsafe {
            let icon = ICONS.with(|slot| {
                let mut icons = slot.borrow_mut();
                if let Some((_, h)) = icons.iter().find(|(k, _)| *k == (window, pid)) {
                    return h.0;
                }
                let hwnd = window as HWND;
                let mut current = 0;
                if GetWindowThreadProcessId(hwnd, &mut current) == 0 || current != pid {
                    return nil();
                }
                let icon = GetClassLongPtrW(hwnd, GCLP_HICON) as HICON;
                if icon.is_null() {
                    return nil();
                }
                let owned = CopyIcon(icon);
                if !owned.is_null() {
                    if icons.len() >= ROWS {
                        icons.remove(0);
                    }
                    icons.push(((window, pid), OwnedIcon(owned)));
                }
                owned
            });
            if icon.is_null() {
                return false;
            }
            let r = self.physical(34, y + 19, 22, 22);
            DrawIconEx(
                self.0,
                r.left,
                r.top,
                icon,
                r.right - r.left,
                r.bottom - r.top,
                0,
                nil(),
                DI_NORMAL,
            ) != 0
        }
    }
    fn thumb(&self, c: &Clip, y: i32, lazy: bool) {
        unsafe {
            let mut cache = self.6.borrow_mut();
            if lazy
                && !cache
                    .0
                    .iter()
                    .any(|t| t.key.as_ptr() == Arc::as_ptr(&c.data))
            {
                self.rounded(Area(22, y + 11, 46, 38), 4, EDGE);
                return;
            }
            let Some(t) = cache.scaled(c, self.5) else {
                return;
            };
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
            info.bmiHeader.biWidth = t.width as i32;
            info.bmiHeader.biHeight = -(t.height as i32);
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let scale = (48. / t.width as f64).min(38. / t.height as f64);
            let width = (scale * t.width as f64).max(1.) as i32;
            let height = (scale * t.height as f64).max(1.) as i32;
            let r = self.physical(
                21 + (48 - width) / 2,
                y + (ROW_H - height) / 2,
                width,
                height,
            );
            SetStretchBltMode(self.0, HALFTONE);
            SetBrushOrgEx(self.0, 0, 0, nil());
            StretchDIBits(
                self.0,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                0,
                0,
                t.width as _,
                t.height as _,
                t.bgra.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    }
}
impl Canvas {
    fn preview(&self, c: &Clip, zoom: i8) {
        unsafe {
            c.data.read(|b| {
                if c.format == 8 {
                    let Some((w, h)) = dib(b) else { return };
                    let scale = if zoom == 5 {
                        96. / self.5 as f64
                    } else {
                        (376.0 / w as f64).min(320.0 / h as f64) * 1.5f64.powi(zoom as i32)
                    };
                    let saved = SaveDC(self.0);
                    if saved == 0 {
                        return;
                    }
                    let bounds = self.physical(15, 60, 386, 320);
                    IntersectClipRect(self.0, bounds.left, bounds.top, bounds.right, bounds.bottom);
                    let dx = (scale * w as f64).max(1.) as i32;
                    let dy = (scale * h as f64).max(1.) as i32;
                    let r = self.physical((WIDTH - dx) / 2, 60 + (320 - dy) / 2, dx, dy);
                    let mut info: BITMAPINFO = zeroed();
                    info.bmiHeader = std::ptr::read_unaligned(b.as_ptr().cast());
                    SetStretchBltMode(self.0, HALFTONE);
                    SetBrushOrgEx(self.0, 0, 0, nil());
                    StretchDIBits(
                        self.0,
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        0,
                        0,
                        w,
                        h,
                        b[40..].as_ptr().cast(),
                        &info,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                    RestoreDC(self.0, saved);
                    self.center(Area(16, 384, 384, 30), 15, SUB, &c.label);
                } else {
                    let mut text: Vec<_> = b
                        .chunks_exact(2)
                        .take(4096)
                        .map(|v| u16::from_le_bytes([v[0], v[1]]))
                        .collect();
                    let mut r = self.physical(20, 74, 376, 330);
                    let f = if is_code(&c.label) {
                        CreateFontW(
                            -px(15, self.5),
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
                            w!("Consolas"),
                        )
                    } else {
                        font(self.0, 17, self.5)
                    };
                    let prev = SelectObject(self.0, f);
                    SetTextColor(self.0, color(WHITE));
                    SetBkMode(self.0, TRANSPARENT as _);
                    DrawTextW(
                        self.0,
                        text.as_mut_ptr(),
                        text.len() as i32,
                        &mut r,
                        DT_NOPREFIX | DT_WORDBREAK | DT_END_ELLIPSIS | DT_EDITCONTROL,
                    );
                    SelectObject(self.0, prev);
                    DeleteObject(f);
                }
            });
        }
    }
}

// Keep only the resolved header until the panel closes. Supersampling buffers
// belong to the current paint pass, never to the background listener.
struct Tile(HDC, HBITMAP, HGDIOBJ);
impl Drop for Tile {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.0, self.2);
            DeleteObject(self.1);
            DeleteDC(self.0);
        }
    }
}
impl Tile {
    unsafe fn new(dc: HDC, w: i32, h: i32) -> Option<Self> {
        let mem = CreateCompatibleDC(dc);
        if mem.is_null() {
            return None;
        }
        let bmp = CreateCompatibleBitmap(dc, w, h);
        if bmp.is_null() {
            DeleteDC(mem);
            return None;
        }
        let old = SelectObject(mem, bmp);
        if old.is_null() {
            DeleteObject(bmp);
            DeleteDC(mem);
            return None;
        }
        Some(Self(mem, bmp, old))
    }
    unsafe fn render(dc: HDC, r: RECT, bg: u32, draw: impl FnOnce(HDC, i32, i32)) -> Option<Self> {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let hi = Self::new(dc, w * 4, h * 4)?;
        let out = Self::new(dc, w, h)?;
        SelectObject(hi.0, GetStockObject(DC_BRUSH));
        SelectObject(hi.0, GetStockObject(NULL_PEN));
        SetDCBrushColor(hi.0, color(bg));
        PatBlt(hi.0, 0, 0, 4 * w, 4 * h, PATCOPY);
        draw(hi.0, 4 * w, 4 * h);
        SetStretchBltMode(out.0, HALFTONE);
        SetBrushOrgEx(out.0, 0, 0, nil());
        (StretchBlt(out.0, 0, 0, w, h, hi.0, 0, 0, 4 * w, 4 * h, SRCCOPY) != 0).then_some(out)
    }
    unsafe fn show(&self, dc: HDC, r: RECT) {
        BitBlt(
            dc,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            self.0,
            0,
            0,
            SRCCOPY,
        );
    }
}
impl Canvas {
    fn control(&self, r: Area, bg: u32, toggle: Option<bool>) {
        self.slider(r, bg, toggle, None)
    }
    fn slider(&self, Area(x, y, w, h): Area, bg: u32, toggle: Option<bool>, progress: Option<f32>) {
        if !self.visible(y, h) {
            return;
        }
        let r = self.physical(x, y, w, h);
        unsafe {
            let key = (r.right - r.left, r.bottom - r.top, bg, toggle);
            let mut cache = self.8.borrow_mut();
            if let Some((_, tile)) = cache.iter().find(|(k, _)| progress.is_none() && *k == key) {
                tile.show(self.0, r);
                return;
            }
            if let Some(tile) = Tile::render(self.0, r, bg, |dc, w, h| {
                if let Some(on) = toggle {
                    SetDCBrushColor(
                        dc,
                        color(shade_between(
                            0x616771,
                            ACCENT,
                            progress.unwrap_or(on as u8 as f32),
                        )),
                    );
                    RoundRect(dc, 0, 0, w, h, h, h);
                    let pad = (h / 9).max(2);
                    let x = ((w - h) as f32 * progress.unwrap_or(on as u8 as f32)).round() as i32;
                    SetDCBrushColor(dc, color(WHITE));
                    Ellipse(dc, x + pad, pad, x + h - pad, h - pad);
                } else {
                    let edge = px(4, self.5).max(3);
                    SetDCBrushColor(dc, color(SUB));
                    RoundRect(dc, 0, 0, w, h, h / 3, h / 3);
                    SetDCBrushColor(dc, color(INK));
                    RoundRect(dc, edge, edge, w - edge, h - edge, h / 4, h / 4);
                }
            }) {
                tile.show(self.0, r);
                if progress.is_none()
                    && matches!(bg, INK | BG | ACTIVE | 0x202225 | 0x303438)
                    && cache.len() < 12
                {
                    cache.push((key, tile));
                }
            }
        }
    }
}

// Repaint only the intersecting glyphs using the same font, origin and ellipsis.
impl Canvas {
    fn highlight(&self, x: i32, y: i32, width: i32, text: &str, term: &str) {
        if term.is_empty() {
            return;
        }
        let Some(start) = text
            .as_bytes()
            .windows(term.len())
            .position(|part| part.eq_ignore_ascii_case(term.as_bytes()))
        else {
            return;
        };
        if !text.is_char_boundary(start) || !text.is_char_boundary(start + term.len()) {
            return;
        }
        unsafe {
            let dc = self.0;
            let saved = SaveDC(dc);
            if saved == 0 {
                return;
            }
            SelectObject(dc, self.1.borrow()[16]);
            let mut prefix = [0u16; 256];
            let mut n = 0;
            let mut extent = |part: &str| {
                for c in part.encode_utf16().take(256 - n) {
                    prefix[n] = c;
                    n += 1;
                }
                let mut sz = zeroed();
                if n > 0 {
                    GetTextExtentPoint32W(dc, prefix.as_ptr(), n as i32, &mut sz);
                }
                sz.cx
            };
            let left = extent(&text[..start]);
            let right = extent(&text[start..start + term.len()]);
            let r = self.physical(x, y, width, 23);
            IntersectClipRect(
                dc,
                r.left + left,
                r.top,
                (r.left + right).min(r.right),
                r.bottom,
            );
            self.text(x, y, width, 16, ACCENT, text);
            RestoreDC(dc, saved);
        }
    }
}
