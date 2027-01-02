use std::io::Write;
use windows_sys::Win32::System::{
    Com::{FORMATETC, STGMEDIUM},
    Ole::{OleGetClipboard, OleInitialize, OleUninitialize, ReleaseStgMedium},
};
const MEDIA_DONE: u32 = WM_APP + 11;
const INFO_DONE: u32 = WM_APP + 12;
type RawCom = *mut std::ffi::c_void;
// The three IUnknown methods precede GetData, Read and GetImage respectively.
#[repr(C)]
struct Interface<F> {
    query: usize,
    add_ref: usize,
    release: unsafe extern "system" fn(RawCom) -> u32,
    first: F,
}
struct Object(RawCom);
impl Object {
    unsafe fn table<F>(&self) -> &Interface<F> {
        &**(self.0 as *const *const Interface<F>)
    }
}
impl Drop for Object {
    fn drop(&mut self) {
        unsafe {
            (self.table::<usize>().release)(self.0);
        }
    }
}
struct OleSession;
impl OleSession {
    unsafe fn new() -> Option<Self> {
        (OleInitialize(nil()) >= 0).then(|| Self)
    }
}
impl Drop for OleSession {
    fn drop(&mut self) {
        unsafe { OleUninitialize() }
    }
}
struct Medium(STGMEDIUM);
impl Drop for Medium {
    fn drop(&mut self) {
        unsafe { ReleaseStgMedium(&mut self.0) }
    }
}
unsafe fn get_medium(obj: &Object, f: u32, index: i32, types: u32) -> Option<Medium> {
    type Get = unsafe extern "system" fn(RawCom, *const FORMATETC, *mut STGMEDIUM) -> i32;
    let fmt = FORMATETC {
        cfFormat: f as u16,
        ptd: nil(),
        dwAspect: 1,
        lindex: index,
        tymed: types,
    };
    let mut result = zeroed();
    if (obj.table::<Get>().first)(obj.0, &fmt, &mut result) < 0 {
        return None;
    }
    Some(Medium(result))
}
unsafe fn drop_files() -> Option<Clip> {
    clip_from_drop(GetClipboardData(FILES))
}
unsafe fn clip_from_drop(h: HDROP) -> Option<Clip> {
    if h.is_null() {
        return None;
    }
    let count = DragQueryFileW(h, u32::MAX, nil(), 0);
    if !(1..=256).contains(&count) {
        return None;
    }
    let mut paths = Vec::new();
    let mut total = 0usize;
    for i in 0..count {
        let size = DragQueryFileW(h, i, nil(), 0);
        total += size as usize + 1;
        if size == 0 || size > 32767 || total > MB / 2 {
            return None;
        }
        let mut data = vec![0u16; size as usize + 1];
        if DragQueryFileW(h, i, data.as_mut_ptr(), size + 1) != size {
            return None;
        }
        paths.push(String::from_utf16(&data[..size as usize]).ok()?);
    }
    file_clip(&paths)
}
struct VideoRequest {
    source: Option<Arc<str>>,
    sequence: u32,
    format: u32,
    ext: &'static str,
    index: i32,
}
unsafe fn request_video() -> Option<VideoRequest> {
    let sequence = GetClipboardSequenceNumber();
    if sequence == 0 {
        return None;
    }
    let group = RegisterClipboardFormatW(w!("FileGroupDescriptorW"));
    let content = RegisterClipboardFormatW(w!("FileContents"));
    if IsClipboardFormatAvailable(group) != 0 {
        if let Some(b) = read(group, MB) {
            // FILEGROUPDESCRIPTORW starts with a count and 592-byte FILEDESCRIPTORW entries.
            let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?).min(256);
            for i in 0..n as usize {
                let at = 4 + 592 * i + 72;
                let name: Vec<u16> = b
                    .get(at..at + 520)?
                    .chunks_exact(2)
                    .map(|x| u16::from_le_bytes([x[0], x[1]]))
                    .take_while(|x| *x != 0)
                    .collect();
                if let Some(ext) = video_ext(&String::from_utf16_lossy(&name)) {
                    return Some(VideoRequest {
                        source: None,
                        sequence: GetClipboardSequenceNumber(),
                        format: content,
                        ext,
                        index: i as i32,
                    });
                }
            }
        }
    }
    for (mime, ext) in [
        ("video/mp4", "mp4"),
        ("video/webm", "webm"),
        ("video/quicktime", "mov"),
        ("video/x-msvideo", "avi"),
        ("video/x-matroska", "mkv"),
    ] {
        let format = RegisterClipboardFormatW(wide(mime).as_ptr());
        if format != 0 && IsClipboardFormatAvailable(format) != 0 {
            return Some(VideoRequest {
                source: None,
                sequence,
                format,
                ext,
                index: -1,
            });
        }
    }
    None
}
fn cache_path() -> Option<PathBuf> {
    auxiliary("VideoCache")
}
fn cache_remaining(dir: &std::path::Path) -> Option<u64> {
    fs::create_dir_all(dir).ok()?;
    if fs::symlink_metadata(dir).ok()?.file_type().is_symlink() {
        return None;
    }
    let mut left = CACHE_LIMIT;
    for e in fs::read_dir(dir).ok()? {
        let e = e.ok()?;
        let meta = e.metadata().ok()?;
        if !meta.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if (name.starts_with("Vector-") || name.starts_with("Relay-"))
            && video_ext(&name).is_some()
            && meta
                .modified()
                .ok()?
                .elapsed()
                .is_ok_and(|d| d.as_secs() > 86400)
            && fs::remove_file(e.path()).is_ok()
        {
            continue;
        }
        left = left.saturating_sub(meta.len());
    }
    Some(left)
}
unsafe fn stream_video(req: VideoRequest) -> Option<Clip> {
    let _ole = OleSession::new()?;
    let mut raw = nil();
    if GetClipboardSequenceNumber() != req.sequence
        || OleGetClipboard(&mut raw) < 0
        || raw.is_null()
    {
        return None;
    }
    let obj = Object(raw);
    if GetClipboardSequenceNumber() != req.sequence {
        return None;
    }
    let dir = cache_path()?;
    let left = cache_remaining(&dir)?;
    if left == 0 {
        return None;
    }
    let medium = get_medium(&obj, req.format, req.index, 5)
        .or_else(|| get_medium(&obj, req.format, req.index, 1))?;
    let path = dir.join(format!(
        "Vector-{}-{}-{}.{}",
        now(),
        std::process::id(),
        req.sequence,
        req.ext
    ));
    let mut file = fs::File::create_new(&path).ok()?;
    let copy = || -> Option<()> {
        let mut remaining = left;
        match medium.0.tymed {
            4 => {
                let stream = medium.0.u.pstm;
                if stream.is_null() {
                    return None;
                }
                type ReadFn = unsafe extern "system" fn(RawCom, *mut u8, u32, *mut u32) -> i32;
                let read = (**(stream as *const *const Interface<ReadFn>)).first;
                let mut buf = vec![0; 65536];
                loop {
                    let mut n = 0;
                    let hr = read(stream, buf.as_mut_ptr(), buf.len() as u32, &mut n);
                    if hr < 0 || n as usize > buf.len() {
                        return None;
                    }
                    remaining = remaining.checked_sub(n as u64)?;
                    file.write_all(&buf[..n as usize]).ok()?;
                    if hr == 1 || n == 0 {
                        break;
                    }
                }
            }
            1 => {
                let h = medium.0.u.hGlobal;
                let len = GlobalSize(h);
                remaining = remaining.checked_sub(len as u64)?;
                let data = GlobalLock(h);
                if data.is_null() {
                    return None;
                }
                let ok = file.write_all(std::slice::from_raw_parts(data.cast(), len));
                GlobalUnlock(h);
                ok.ok()?;
            }
            _ => return None,
        }
        (remaining < left).then_some(())
    };
    let mut copy = copy;
    let ok = copy().is_some();
    drop(file);
    if !ok {
        let _ = fs::remove_file(path);
        return None;
    }
    let mut c = file_clip(&[path.to_str()?.into()])?;
    c.source = req.source;
    Some(c)
}
unsafe fn thumbnail(path: &str, large: bool) -> Option<Clip> {
    let _ole = OleSession::new()?;
    let mut ptr = nil();
    let id = windows_sys::core::GUID::from_u128(0xbcc18b79_ba16_442f_80c4_8a590c48046b);
    if SHCreateItemFromParsingName(wide(path).as_ptr(), nil(), &id, &mut ptr) < 0 || ptr.is_null() {
        return None;
    }
    let factory = Object(ptr);
    type Image = unsafe extern "system" fn(RawCom, SIZE, i32, *mut HBITMAP) -> i32;
    let mut bitmap = nil();
    if (factory.table::<Image>().first)(
        ptr,
        if large {
            SIZE { cx: 376, cy: 300 }
        } else {
            SIZE { cx: 96, cy: 76 }
        },
        SIIGBF_THUMBNAILONLY,
        &mut bitmap,
    ) < 0
        || bitmap.is_null()
    {
        return None;
    }
    let result = (|| {
        let mut bm: BITMAP = zeroed();
        if GetObjectW(
            bitmap,
            size_of::<BITMAP>() as i32,
            (&mut bm as *mut BITMAP).cast(),
        ) == 0
        {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight);
        if !(1..=512).contains(&w) || !(1..=512).contains(&h) {
            return None;
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = 40;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut b = vec![0; 40 + 4 * (w * h) as usize];
        let dc = GetDC(nil());
        if dc.is_null() {
            return None;
        }
        let lines = GetDIBits(
            dc,
            bitmap,
            0,
            h as u32,
            b[40..].as_mut_ptr().cast(),
            &mut info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(nil(), dc);
        if lines != h {
            return None;
        }
        std::ptr::copy_nonoverlapping(
            (&info.bmiHeader as *const BITMAPINFOHEADER).cast::<u8>(),
            b.as_mut_ptr(),
            40,
        );
        Clip::new(8, b)
    })();
    DeleteObject(bitmap);
    result
}
struct FileInfo {
    key: Weak<Payload>,
    detail: String,
    thumb: Option<Clip>,
    missing: bool,
    quality: u8,
}
fn inspect_files(c: &Clip, quality: u8) -> Option<FileInfo> {
    let paths = c.paths()?;
    let mut bytes = 0u64;
    let mut missing = false;
    let mut folder = false;
    for path in &paths {
        if path.starts_with(r"\\") {
            continue;
        }
        match fs::metadata(path) {
            Ok(m) if m.is_file() => bytes += m.len(),
            Ok(_) => folder = true,
            Err(_) => missing = true,
        }
    }
    let size = if bytes >= MB as u64 {
        format!("{:.1} MiB", bytes as f64 / MB as f64)
    } else {
        format!("{} B", bytes)
    };
    let detail = if missing {
        "Missing".into()
    } else if paths[0].starts_with(r"\\") {
        "Network".into()
    } else if folder {
        "Folder".into()
    } else {
        size
    };
    let thumb = if quality > 0 && !missing && !folder && !paths[0].starts_with(r"\\") && c.video() {
        unsafe { thumbnail(&paths[0], quality == 2) }
    } else {
        None
    };
    Some(FileInfo {
        key: Arc::downgrade(&c.data),
        detail,
        thumb,
        missing,
        quality,
    })
}
impl App {
    fn file_info(&self, c: &Clip) -> Option<&FileInfo> {
        self.file_details
            .iter()
            .find(|t| t.key.ptr_eq(&Arc::downgrade(&c.data)))
    }
    unsafe fn schedule_info(&mut self, w: HWND) {
        self.plan_mini(w);
        if self.list_motion.is_some()
            || MOVING.get().is_some()
            || self.info_job.is_some()
            || self.settings_open
            || self.privacy
            || IsWindowVisible(w) == 0
            || self.motion.is_some()
        {
            return;
        }
        self.file_details.retain(|t| t.key.strong_count() > 0);
        let current = self.list().get(self.pos).copied();
        let quality = |i: usize| {
            if self.p.v[22] != 0 || !self.h.0[i].video() {
                0
            } else if self.preview && current == Some(i) {
                2
            } else {
                1
            }
        };
        let Some(&i) = self.list().iter().skip(self.top).take(ROWS).find(|&&i| {
            let c = &self.h.0[i];
            (!self.preview || current == Some(i))
                && c.format == FILES
                && self.file_info(c).is_none_or(|d| d.quality < quality(i))
        }) else {
            return;
        };
        let c = self.h.0[i].clone();
        let preview = quality(i);
        let dest = w as usize;
        self.info_job = std::thread::Builder::new()
            .spawn(move || {
                let data = inspect_files(&c, preview);
                PostMessageW(dest as HWND, INFO_DONE, 0, 0);
                data
            })
            .ok();
    }
}
impl App {
    unsafe fn start_video(&mut self, w: HWND, req: VideoRequest) {
        if self.media_job.is_some() {
            self.next_video = Some(req);
            return;
        }
        let dest = w as usize;
        self.media_job = std::thread::Builder::new()
            .spawn(move || {
                let c = stream_video(req);
                PostMessageW(dest as HWND, MEDIA_DONE, 0, 0);
                c
            })
            .ok();
    }
}
