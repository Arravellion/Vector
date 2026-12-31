thread_local! {static SURFACE:RefCell<Option<Canvas>>=const{RefCell::new(None)};}
fn release_surface() {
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
    HICON,
);
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.0, self.4);
            DeleteObject(self.3);
            if !self.7.is_null() {
                DestroyIcon(self.7);
            }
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
    let mut ps = zeroed();
    let dc = BeginPaint(w, &mut ps);
    let r = ps.rcPaint;
    let dpi = client_scale(w);
    SURFACE.with(|slot| {
        let Ok(mut buf) = slot.try_borrow_mut() else {
            return;
        };
        if buf.as_ref().is_none_or(|c| c.5 != dpi) {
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
            let n = px(32, dpi);
            *buf = Some(Canvas(
                mem,
                RefCell::new([nil(); 23]),
                zeroed(),
                bmp,
                old,
                dpi,
                RefCell::default(),
                LoadImageW(
                    GetModuleHandleW(nil()),
                    101usize as *const u16,
                    IMAGE_ICON,
                    n,
                    n,
                    0,
                ),
            ));
        }
        let c = buf.as_mut().unwrap();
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
                IntersectClipRect(c.0, r.left, r.top, r.right, r.bottom);
                layout(c, &a);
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
    EndPaint(w, &ps);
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
    fn thumb(&self, c: &Clip, y: i32) {
        unsafe {
            let mut cache = self.6.borrow_mut();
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
            let r = self.physical(21 + (48 - width) / 2, y + (60 - height) / 2, width, height);
            SetStretchBltMode(self.0, COLORONCOLOR);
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
    fn preview(&self, c: &Clip) {
        unsafe {
            c.data.read(|b| {
                if c.format == 8 {
                    let Some((w, h)) = dib(b) else { return };
                    let scale = (376.0 / w as f64).min(400.0 / h as f64);
                    let dx = (scale * w as f64).max(1.) as i32;
                    let dy = (scale * h as f64).max(1.) as i32;
                    let r = self.physical((WIDTH - dx) / 2, 60 + (400 - dy) / 2, dx, dy);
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
                    self.center(Area(16, 462, 384, 30), 15, SUB, &c.label);
                } else {
                    let mut text: Vec<_> = b
                        .chunks_exact(2)
                        .take(4096)
                        .map(|v| u16::from_le_bytes([v[0], v[1]]))
                        .collect();
                    let mut r = self.physical(20, 74, 376, 406);
                    let f = font(self.0, 17, self.5);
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
