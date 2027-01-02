use super::*;
use windows_sys::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
#[path = "shortcut.rs"]
mod shortcut;
use std::{
    cell::RefCell,
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::null_mut as nil,
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Security::Cryptography::*,
        System::{DataExchange::*, LibraryLoader::*, Memory::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe fn alert(s: &str) {
    MessageBoxW(nil(), wide(s).as_ptr(), w!("VECTOR"), MB_ICONWARNING);
}
fn path() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("RelayClip")
            .join("pins.bin"),
    )
}
unsafe fn crypt(bytes: &[u8], seal: bool) -> Option<Vec<u8>> {
    let b = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as _,
    };
    let mut o = zeroed();
    let ok = if seal {
        CryptProtectData(
            &b,
            nil(),
            nil(),
            nil(),
            nil(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut o,
        )
    } else {
        CryptUnprotectData(
            &b,
            nil(),
            nil(),
            nil(),
            nil(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut o,
        )
    };
    if ok == 0 {
        return None;
    }
    let v = std::slice::from_raw_parts(o.pbData, o.cbData as usize).to_vec();
    LocalFree(o.pbData as _);
    Some(v)
}
unsafe fn load() -> Option<History> {
    let p = path()?;
    if !p.try_exists().ok()? {
        return Some(History::default());
    }
    if fs::metadata(&p).ok()?.len() > LIMIT as u64 + 65536 {
        return None;
    }
    History::decode(&crypt(&fs::read(p).ok()?, false)?)
}
unsafe fn save(h: &History) -> Option<()> {
    let p = path()?;
    let tmp = p.with_extension("tmp");
    fs::create_dir_all(p.parent()?).ok()?;
    fs::write(&tmp, crypt(&h.encode()?, true)?).ok()?;
    fs::rename(tmp, p).ok()
}
struct Open;
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
unsafe fn read(f: u32, limit: usize) -> Option<Vec<u8>> {
    with_clipboard_bytes(f, limit, |b| b.to_vec())
}
unsafe fn with_clipboard_bytes<R>(
    f: u32,
    limit: usize,
    consume: impl FnOnce(&[u8]) -> R,
) -> Option<R> {
    let h = GetClipboardData(f);
    if h.is_null() {
        return None;
    }
    let n = GlobalSize(h);
    if n == 0 || n > limit {
        return None;
    }
    let p = GlobalLock(h);
    if p.is_null() {
        return None;
    }
    let v = consume(std::slice::from_raw_parts(p as *const u8, n));
    GlobalUnlock(h);
    Some(v)
}
#[cfg(test)]
unsafe fn capture(
    w: HWND,
    p: &Prefs,
    e: &[String],
    prev: Option<&Clip>,
) -> Result<Option<Clip>, ()> {
    capture_inner(w, p, e, prev, &mut None, &mut None)
}
unsafe fn capture_inner(
    hwnd: HWND,
    p: &Prefs,
    excluded: &[String],
    previous: Option<&Clip>,
    video: &mut Option<VideoRequest>,
    source: &mut Option<Arc<str>>,
) -> Result<Option<Clip>, ()> {
    if OpenClipboard(hwnd) == 0 {
        return Err(());
    }
    let _guard = Open;
    let exclude = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
    let allow = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
    if exclude == 0
        || allow == 0
        || IsClipboardFormatAvailable(exclude) != 0
        || IsClipboardFormatAvailable(RegisterClipboardFormatW(w!("Clipboard Viewer Ignore"))) != 0
    {
        return Ok(None);
    }
    if IsClipboardFormatAvailable(allow) != 0
        && read(allow, 64).and_then(|v| v.get(..4).map(|b| b == [1, 0, 0, 0])) != Some(true)
    {
        return Ok(None);
    }
    let mut pid = 0;
    GetWindowThreadProcessId(GetClipboardOwner(), &mut pid);
    if pid != 0 {
        let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if !proc.is_null() {
            let mut buf = [0u16; 1024];
            let mut n = 1024;
            let ok = QueryFullProcessImageNameW(proc, 0, buf.as_mut_ptr(), &mut n);
            CloseHandle(proc);
            if ok != 0 {
                let s = String::from_utf16_lossy(&buf[..n as usize]).to_lowercase();
                *source = s
                    .rsplit('\\')
                    .next()
                    .map(|name| Arc::from(name.trim_end_matches(".exe")));
                if excluded
                    .iter()
                    .any(|name| s.rsplit('\\').next() == Some(name.as_str()))
                    || [
                        "keepass",
                        "1password",
                        "bitwarden",
                        "dashlane",
                        "lastpass",
                        "protonpass",
                    ]
                    .iter()
                    .any(|name| s.contains(name))
                {
                    return Ok(None);
                }
            }
        }
    }
    if IsClipboardFormatAvailable(FILES) != 0 {
        return drop_files().map(Some).ok_or(());
    }
    *video = request_video();
    if video.is_some() {
        return Ok(None);
    }
    if p.v[7] == 0 {
        let url = RegisterClipboardFormatW(w!("UniformResourceLocatorW"));
        if url != 0 && IsClipboardFormatAvailable(url) != 0 {
            if let Some(c) = read(url, 131088)
                .and_then(|v| Clip::new(13, v))
                .filter(|c| is_link(&c.label))
            {
                return Ok(Some(c));
            }
        }
    }
    let mut busy = false;
    let mut png = None;
    if p.v[8] == 0 {
        let formats = [
            RegisterClipboardFormatW(w!("PNG")),
            RegisterClipboardFormatW(w!("image/png")),
        ];
        // Keep large PNG captures compressed when both clipboard formats are offered.
        for f in formats {
            if f == 0 || IsClipboardFormatAvailable(f) == 0 {
                continue;
            }
            // Look at the PNG header before requesting a synthesized DIB.
            if let Some(Some(c)) = with_clipboard_bytes(f, p.single() + 256, |b| {
                if b.get(..8)? != b"\x89PNG\r\n\x1a\n" {
                    return None;
                }
                let width = u32::from_be_bytes(b.get(16..20)?.try_into().ok()?) as usize;
                let height = u32::from_be_bytes(b.get(20..24)?.try_into().ok()?) as usize;
                let size = width.checked_mul(height)?.checked_mul(4)?;
                if size < 2 * MB || size.checked_add(40)? > p.single() || b.len() >= size {
                    return None;
                }
                png_clip(b.to_vec(), p.single())
            }) {
                return Ok(Some(c));
            }
        }
        for f in [8, 17, formats[0], formats[1]] {
            if f == 0 || IsClipboardFormatAvailable(f) == 0 {
                continue;
            }
            if matches!(f, 8 | 17) {
                match with_clipboard_bytes(f, p.single() + 256, |b| {
                    bitmap_clip(b, p.single(), previous)
                }) {
                    Some(Some(c)) => return Ok(Some(c)),
                    Some(None) => continue,
                    None => busy |= GetClipboardData(f).is_null(),
                }
            } else if let Some(bytes) = read(f, p.single() + 256) {
                png = Some(bytes);
                break;
            } else {
                busy |= GetClipboardData(f).is_null();
            }
        }
    }
    let text = if p.v[7] == 0 && IsClipboardFormatAvailable(13) != 0 {
        let data = read(13, 131088);
        if data.is_none() {
            busy |= GetClipboardData(13).is_null();
        }
        data
    } else {
        None
    };
    drop(_guard);
    if let Some(c) = png.and_then(|bytes| png_clip(bytes, p.single())) {
        return Ok(Some(c));
    }
    if busy {
        return Err(());
    }
    Ok(text.and_then(|data| Clip::new(13, data)))
}
unsafe fn global_copy(c: &Clip) -> Option<HGLOBAL> {
    let h = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, c.data.len());
    if h.is_null() {
        return None;
    }
    let p = GlobalLock(h);
    if p.is_null() {
        GlobalFree(h);
        return None;
    }
    let copied = c
        .data
        .read(|b| std::ptr::copy_nonoverlapping(b.as_ptr(), p.cast(), b.len()))
        .is_some();
    GlobalUnlock(h);
    if !copied {
        GlobalFree(h);
        return None;
    }
    Some(h)
}
unsafe fn write(hwnd: HWND, c: &Clip) -> bool {
    let Some(h) = global_copy(c) else {
        return false;
    };
    if OpenClipboard(hwnd) == 0 {
        GlobalFree(h);
        return false;
    }
    let _guard = Open;
    if EmptyClipboard() == 0 || SetClipboardData(c.format, h).is_null() {
        GlobalFree(h);
        return false;
    }
    true
}
unsafe fn down(k: u16) -> bool {
    GetAsyncKeyState(k as i32) < 0
}
unsafe fn send_paste() -> bool {
    let mut keys: [INPUT; 4] = zeroed();
    for (i, k) in [VK_CONTROL, 86, 86, VK_CONTROL].into_iter().enumerate() {
        keys[i].r#type = INPUT_KEYBOARD;
        keys[i].Anonymous.ki.wVk = k;
        if i >= 2 {
            keys[i].Anonymous.ki.dwFlags = KEYEVENTF_KEYUP
        }
    }
    SendInput(4, keys.as_ptr(), size_of::<INPUT>() as i32) == 4
}
const OPEN_PANEL: u32 = WM_APP + 3;
const AFTER_OPEN: u32 = WM_APP + 8;
const RECONNECT: u32 = WM_APP + 9;
const EVENT: u32 = WM_APP + 2;
const WIN_V: u32 = WM_APP + 4;
const OPEN_SETTINGS: u32 = WM_APP + 5;
#[derive(Default)]
struct App {
    flash: Option<(Weak<Payload>, std::time::Instant)>,
    diag_data: Option<[(&'static str, String); 9]>,
    draft_stats: String,
    extras: Extras,
    hz: i32,
    thumb_job: Option<std::thread::JoinHandle<(u32, Weak<Payload>, Option<Mini>)>>,
    bad_mini: Vec<Weak<Payload>>,
    p: Prefs,
    selection: Selection,
    drag_start: Option<(i32, i32, Weak<Payload>)>,
    drag_clip: Option<Clip>,
    closing: Option<std::time::Instant>,
    edit: HWND,
    edit_font: HFONT,
    draft: bool,
    naming: Option<Weak<Payload>>,
    manual: ManualQueue,
    batch: std::collections::VecDeque<Weak<Payload>>,
    hint: bool,
    scroll: bool,
    list_motion: Option<ListMotion>,
    media_job: Option<std::thread::JoinHandle<Option<Clip>>>,
    next_video: Option<VideoRequest>,
    info_job: Option<std::thread::JoinHandle<Option<FileInfo>>>,
    file_details: Vec<FileInfo>,
    job: Option<DiskJob>,
    inbox: Inbox,
    settings_open: bool,
    page: usize,
    cursor: usize,
    ask: Option<usize>,
    ram: usize,
    cpu_start: Option<(std::time::Instant, u64)>,
    cpu: Option<f64>,
    open_ms: Option<u128>,
    manager_target: bool,
    cycle: Option<(HWND, Weak<Payload>)>,
    exporting: bool,
    private_session: bool,
    drop_after_io: bool,
    locked: bool,
    option: Option<usize>,
    name_mode: usize,
    separator: String,
    reorder: Option<Weak<Payload>>,
    zoom: i8,
    quick: bool,
    diag: bool,
    transitions: Vec<Tween>,
    animate: bool,
    fast_display: bool,
    defer_thumbs: bool,
    excluded: Exclusions,
    h: History,
    query: Vec<u16>,
    only: bool,
    paused: bool,
    timed: bool,
    fly: Option<Flyout>,
    copied: bool,
    privacy: bool,
    preview: bool,
    motion: Option<(std::time::Instant, i32, i32, i32)>,
    checking: bool,
    latest: Option<(String, usize, String)>,
    update_error: usize,
    retry_update: bool,
    newer: bool,
    auto: bool,
    portable: bool,
    restart_update: bool,
    sample: Sample,
    download: Option<usize>,
    last_checked: Option<u64>,
    ready: bool,
    pos: usize,
    top: usize,
    target: HWND,
    own: u32,
    seen: u32,
    retry: u8,
    pending: u8,
    status: &'static str,
    confirm: bool,
    pointer: Pointer,
    visible_rows: usize,
    search: SearchCache,
}
thread_local! {static STATE:RefCell<App>=RefCell::new(App::default());}
include!("workbench.rs");
include!("editor.rs");
include!("flyout.rs");
include!("media.rs");
include!("storage.rs");
include!("settings.rs");
include!("pointer.rs");
include!("diagnostics.rs");
include!("actions.rs");
impl App {
    fn frame_ms(&self) -> u32 {
        if self.fast_display {
            10
        } else {
            15
        }
    }
    fn list(&self) -> &[usize] {
        &self.search.result
    }
    fn clamp(&mut self) {
        self.search.fuzzy_enabled = self.p.fuzzy;
        self.search
            .refresh(&self.h, &self.query, self.only, self.p.v[6] == 0);
        self.selection.keys.retain(|key| {
            self.search
                .result
                .iter()
                .any(|&i| !self.h.0[i].pin && key.as_ptr() == Arc::as_ptr(&self.h.0[i].data))
        });
        let count = self.list().len();
        self.pos = self.pos.min(count.saturating_sub(1));
        self.top = self
            .top
            .min(self.pos)
            .max(self.pos.saturating_sub(ROWS - 1))
            .min(count.saturating_sub(ROWS));
        self.visible_rows = count.saturating_sub(self.top).min(ROWS);
    }
    unsafe fn show(&mut self, w: HWND) {
        self.end_edit(w);
        self.diag = false;
        self.fly = None;
        if self.closing.take().is_some() {
            KillTimer(w, 13);
            ShowWindow(w, SW_HIDE);
        }
        self.selection = Selection::default();
        self.hint = false;
        self.scroll = false;
        self.list_motion = None;
        if IsWindowVisible(w) != 0 {
            let restore = GetForegroundWindow() == w;
            ShowWindow(w, SW_HIDE);
            if restore && !self.target.is_null() && IsWindow(self.target) != 0 {
                SetForegroundWindow(self.target);
            }
            return;
        }
        KillTimer(w, 2);
        self.pending = 0;
        self.batch = Default::default();
        KillTimer(w, 15);
        self.target = GetForegroundWindow();
        self.manager_target = shortcut::current_manager(self.target);
        self.file_details.clear();
        self.preview = false;
        self.query.clear();
        self.pos = 0;
        self.top = 0;
        self.only = false;
        self.confirm = false;
        self.pointer = Pointer::default();
        self.settings(false);
        self.expiry(w);
        self.clamp();
        if let Some((target, key)) = self.cycle.take() {
            if target == self.target && !self.privacy {
                if let Some(pos) = self.list().iter().position(|&i| {
                    key.as_ptr() == Arc::as_ptr(&self.h.0[i].data) && !self.h.0[i].private
                }) {
                    self.pos = pos;
                    self.clamp();
                }
            }
        }
        self.queue_focus();
        self.defer_thumbs = self.p.v[22] == 0
            && self
                .list()
                .iter()
                .take(ROWS)
                .any(|&i| self.h.0[i].format == 8);
        self.transitions.clear();
        self.cpu_start = None;
        self.cpu = None;
        self.place(w);
        KillTimer(w, 4);
        self.motion = None;
        let mut enabled: i32 = 0;
        self.animate = GetSystemMetrics(SM_REMOTESESSION) == 0
            && SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                (&mut enabled as *mut i32).cast(),
                0,
            ) != 0
            && enabled != 0;
        if self.animate && self.p.v[23] == 0 {
            let mut r = zeroed();
            GetWindowRect(w, &mut r);
            let (area, d) = work_area(POINT {
                x: r.left,
                y: r.top,
            });
            let step = px(10, d);
            let offset = if area.bottom - r.bottom >= step {
                step
            } else {
                -(r.top - area.top).clamp(0, step)
            };
            if SetTimer(w, 4, self.frame_ms(), None) != 0 {
                let ex = GetWindowLongW(w, GWL_EXSTYLE);
                SetWindowLongW(w, GWL_EXSTYLE, ex | WS_EX_LAYERED as i32);
                SetLayeredWindowAttributes(w, 0, 182, LWA_ALPHA);
                self.motion = Some((std::time::Instant::now(), r.left, r.top, offset));
                SetWindowPos(
                    w,
                    nil(),
                    r.left,
                    r.top + offset,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                );
            }
        }
        ShowWindow(w, SW_SHOWNOACTIVATE);
        // Keep the panel visible over a topmost task manager without changing
        // the elevation level or injecting any input into it.
        if self.manager_target {
            SetWindowPos(
                w,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        SetForegroundWindow(w);
        SetFocus(w);
        PostMessageW(w, AFTER_OPEN, 0, 0);
    }
    unsafe fn act(&mut self, w: HWND, action: u32) {
        self.action(w, action, None)
    }
    unsafe fn action(&mut self, w: HWND, action: u32, custom: Option<Arc<str>>) {
        if self.private_session && matches!(action, 3 | 40..=43) {
            self.status = self.p.tr("Private session", "Sesi privat");
            return;
        }
        if self.job.is_some() && matches!(action, 3 | 4 | 5 | 15 | 40..=43) {
            return;
        }
        let i = self.list().get(self.pos).copied();
        self.status = "";
        if action != 4 {
            self.confirm = false
        }
        match action {
            1 | 2 | 10 => {
                if action == 10 && i.is_none_or(|j| self.h.0[j].format != 13) {
                    self.status = self.p.tr("Select a text clip", "Pilih item teks");
                    return;
                }
                if let Some(i) = i {
                    if self.h.0[i].paths().is_some_and(|paths| {
                        paths
                            .iter()
                            .any(|name| !std::path::Path::new(name).exists())
                    }) {
                        self.status = self.p.tr(
                            "File moved or unavailable",
                            "Berkas dipindah atau tidak tersedia",
                        );
                        return;
                    }
                    if write(w, &self.h.0[i]) {
                        if !self.manual.paused
                            && self
                                .manual
                                .items
                                .front()
                                .is_some_and(|k| k.as_ptr() == Arc::as_ptr(&self.h.0[i].data))
                            && self.target == self.manual.target
                            && action == 1
                        {
                            self.manual.items.pop_front();
                            if self.manual.items.is_empty() {
                                self.manual = ManualQueue::default();
                            }
                        } else if !self.manual.paused {
                            self.manual = ManualQueue::default();
                        }
                        self.own = GetClipboardSequenceNumber();
                        ShowWindow(w, SW_HIDE);
                        if (action == 10 || action == 1 && self.p.v[1] == 0)
                            && !self.target.is_null()
                            && self.target != w
                            && SetForegroundWindow(self.target) != 0
                        {
                            self.pending = 30;
                            SetTimer(w, 2, 20, None);
                        } else {
                            self.status = self.p.tr("Copied", "Disalin")
                        }
                    } else {
                        self.status = self.p.tr("Clipboard busy", "Clipboard sibuk")
                    }
                }
            }
            3 | 40..=43 => {
                if let Some(i) = i {
                    if !self.h.0[i].pin
                        && self.h.0[i].paths().is_some_and(|paths| {
                            paths.iter().any(|s| {
                                cache_path()
                                    .is_some_and(|dir| std::path::Path::new(s).starts_with(dir))
                            })
                        })
                    {
                        self.status = self.p.tr(
                            "Save temporary video before pinning",
                            "Simpan video sementara sebelum pin",
                        );
                        return;
                    }
                    let mut next = self.h.clone();
                    let clip = &mut next.0[i];
                    clip.custom = custom;
                    if action == 3 {
                        clip.pin = !clip.pin;
                        clip.rank = 0;
                        clip.until = None;
                        if !clip.pin {
                            clip.alias = None;
                            clip.collection = 0
                        }
                    } else {
                        clip.pin = true;
                        clip.until = None;
                        clip.collection = (action - 40) as u8;
                    }
                    self.begin_io(w, DiskOp::Save, next);
                }
            }
            4 => {
                if self.confirm {
                    self.selection = Selection::default();
                    for c in &self.h.0 {
                        self.selection.toggle(c);
                    }
                    self.remove_selection(w, None);
                    self.confirm = false
                } else {
                    self.confirm = true
                }
            }
            5 | 15 => {
                if let Some(i) = i {
                    if self.p.pin_lock && self.h.0[i].pin {
                        self.status = self
                            .p
                            .tr("Unpin before deleting", "Lepas pin sebelum menghapus");
                        return;
                    }
                    if self.h.0[i].pin {
                        let mut next = self.h.clone();
                        next.0.remove(i);
                        self.begin_io(w, DiskOp::Save, next);
                    } else {
                        self.remove_selection(w, Some(i));
                    }
                }
            }
            6 => {
                KillTimer(w, 17);
                self.timed = false;
                self.paused = !self.paused;
                self.p.v[4] = self.paused as usize;
                if self.paused {
                    self.manual = ManualQueue::default();
                }
                self.store();
                KillTimer(w, 1);
            }
            7 => {
                self.only = !self.only;
                self.pos = 0
            }
            8 => {
                self.dismiss(w);
            }
            9 => {
                PostMessageW(w, WM_CLOSE, 0, 0);
            }
            _ => {}
        }
        if matches!(action, 3 | 4 | 5 | 15 | 40..=43) {
            self.search.valid = false
        }
        self.expiry(w)
    }
    unsafe fn receive(&mut self, w: HWND, clips: impl Iterator<Item = Clip>) {
        self.preview = false;
        if IsWindowVisible(w) == 0 {
            self.query.clear();
            self.only = false;
        }
        let selected = if IsWindowVisible(w) != 0 {
            self.list()
                .get(self.pos)
                .map(|&i| Arc::clone(&self.h.0[i].data))
        } else {
            None
        };
        let mut clips = clips.peekable();
        let before = if clips.peek().is_some() {
            self.snapshot(w)
        } else {
            None
        };
        let mut changed = false;
        for c in clips {
            if self.h.insert_clip(c, &self.p) {
                changed = true;
            } else {
                self.status = self
                    .p
                    .tr("Pinned items fill the limit", "Batas pin sudah penuh");
            }
        }
        if changed {
            self.cycle = None;
            if IsWindowVisible(w) != 0 && !self.privacy && !self.settings_open {
                self.copied = SetTimer(w, 18, 1000, None) != 0;
            }
            self.search.valid = false;
            self.selection.undo.clear();
            KillTimer(w, 12);
            if self.p.v[3] == 1 {
                MessageBeep(0);
            }
        }
        self.expiry(w);
        if let Some(data) = selected {
            self.pos = self
                .list()
                .iter()
                .position(|&i| Arc::ptr_eq(&self.h.0[i].data, &data))
                .unwrap_or(0);
            self.clamp();
        }
        if changed {
            self.checkpoint(w, false);
            let at_top = before.is_some() && self.top == 0 && self.list().first() == Some(&0);
            self.animate_list(w, before);
            if at_top
                && self.animate
                && self.p.v[23] == 0
                && SetTimer(w, 6, self.frame_ms(), None) != 0
            {
                self.flash = Some((Arc::downgrade(&self.h.0[0].data), std::time::Instant::now()));
            }
        }
    }
    unsafe fn event(&mut self, w: HWND, m: u32, k: usize, l: isize) {
        if matches!(
            m,
            WM_KEYDOWN | WM_MOUSEWHEEL | WM_CHAR | WM_LBUTTONDOWN | WM_DPICHANGED
        ) || m == WM_TIMER && k == 3
        {
            if self.list_motion.take().is_some() {
                InvalidateRect(w, nil(), 0);
                if m == WM_LBUTTONDOWN {
                    let d = client_scale(w);
                    let y = units((l >> 16) as i16 as i32, d);
                    if (136..FOOT).contains(&y) {
                        self.pointer.pressed = Hit::None;
                        return;
                    }
                }
            }
        }
        if m == WM_MOUSEMOVE && MOVING.get().is_some() {
            return;
        }
        if m == WM_TIMER && k == 19 {
            if MOVING.get().is_some() || self.list_motion.is_some() || self.motion.is_some() {
                SetTimer(w, 19, 750, None);
                return;
            }
            KillTimer(w, 19);
            if self.p.remember
                && !self.privacy
                && !self.private_session
                && save_session(&self.h).is_none()
            {
                let _ = purge_session();
                self.status = self.p.tr("Checkpoint failed", "Penyimpanan sesi gagal");
            }
            return;
        }
        if m == WM_TIMER && k == 12 {
            KillTimer(w, 12);
            self.selection.undo.clear();
            self.status = "";
            InvalidateRect(w, nil(), 0);
            return;
        }
        if m == WM_TIMER && k == 13 {
            if let Some(t) = self.closing {
                let p = (t.elapsed().as_secs_f32() / 0.090).min(1.);
                if p < 1. && IsWindowVisible(w) != 0 {
                    SetLayeredWindowAttributes(w, 0, (255. * (1. - p * p)) as u8, LWA_ALPHA);
                    return;
                }
                self.closing = None;
                ShowWindow(w, SW_HIDE);
            }
            KillTimer(w, 13);
            return;
        }
        if self.closing.is_some()
            && matches!(
                m,
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL
            )
        {
            return;
        }
        if m == WM_TIMER && k == 17 {
            KillTimer(w, 17);
            if self.timed {
                self.paused = false;
                self.timed = false;
                InvalidateRect(w, nil(), 0);
            }
            return;
        }
        if m == WM_TIMER && k == 18 {
            KillTimer(w, 18);
            self.copied = false;
            let d = client_scale(w);
            let r = RECT {
                left: 0,
                top: px(FOOT, d),
                right: px(WIDTH, d),
                bottom: px(HEIGHT, d),
            };
            InvalidateRect(w, &r, 0);
            return;
        }
        if self.menu_event(w, m, k, l) {
            return;
        }
        if m == WM_TIMER && k == 11 {
            if let Some(dir) = cache_path().filter(|d| d.exists()) {
                let _ = std::thread::Builder::new().spawn(move || cache_remaining(&dir));
            } else {
                KillTimer(w, 11);
            }
            return;
        }
        if self.draft
            && matches!(
                m,
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE | WM_MOUSEWHEEL
            )
        {
            return;
        }
        if m == WM_TIMER && k == 7 {
            KillTimer(w, 7);
            self.hint = self.pointer.hot.clickable();
            InvalidateRect(w, nil(), 0);
            return;
        }
        if m == WM_TIMER && k == 8 {
            KillTimer(w, 8);
            self.scroll = false;
            InvalidateRect(w, nil(), 0);
            return;
        }
        if m == WM_MOUSEWHEEL
            || m == WM_KEYDOWN && matches!(k as u16, VK_UP | VK_DOWN | VK_HOME | VK_END)
        {
            self.scroll = SetTimer(w, 8, 900, None) != 0;
        }
        if m == EDIT_DONE {
            self.finish_edit(w, k as u16);
            return;
        }
        if m == EDIT_PASS {
            self.end_edit(w);
            self.event(w, WM_KEYDOWN, k, l);
            return;
        }
        if m == WM_COMMAND
            && k >> 16 == EN_CHANGE as usize
            && !self.edit.is_null()
            && l as HWND == self.edit
        {
            if self.draft {
                if self.naming.is_none() {
                    self.count_draft(w);
                }
                return;
            }
            self.query = self.read_edit();
            self.pos = 0;
            self.clamp();
            InvalidateRect(w, nil(), 0);
            return;
        }
        if m == WM_CHAR && (IsWindowVisible(w) == 0 || k == 32 && self.edit.is_null()) {
            return;
        }
        if m == WM_CHAR
            && k >= 32
            && k != 127
            && !self.settings_open
            && !self.preview
            && !self.privacy
            && self.edit.is_null()
        {
            self.begin_edit(w, false);
            if !self.edit.is_null() {
                SendMessageW(self.edit, WM_CHAR, k, l);
                self.query = self.read_edit();
                self.pos = 0;
                self.clamp();
                InvalidateRect(w, nil(), 0);
                return;
            }
        }
        if m == WM_TIMER && k == 5 {
            KillTimer(w, 5);
            if let (Some((start, base)), Some(end)) = (self.cpu_start.take(), cpu_ticks()) {
                let cores = std::thread::available_parallelism().map_or(1, usize::from);
                self.cpu = Some(
                    (end.saturating_sub(base) as f64
                        / 100000.0
                        / start.elapsed().as_secs_f64().max(0.001)
                        / cores as f64)
                        .min(100.),
                );
                self.sample = sample_process();
                self.diag_data = None;
                self.ram = self.sample.working;
                self.diag_data = Some(self.metrics());
                InvalidateRect(w, nil(), 0);
            }
            return;
        }
        if m == WM_TIMER && k == 6 {
            if MOVING.get().is_some() || IsWindowVisible(w) == 0 {
                KillTimer(w, 6);
                return;
            }
            self.tick_ui(w);
            return;
        }
        if !self.privacy
            && m == WM_KEYDOWN
            && !self.draft
            && !self.preview
            && self.fly.is_none()
            && (k == VK_F8 as usize
                || k == VK_P as usize && down(VK_CONTROL) && down(VK_SHIFT) && !self.settings_open)
        {
            if l & (1 << 30) == 0 {
                PostMessageW(w, TOOLS, if k == VK_F8 as usize { 51 } else { 52 }, 0);
            }
            return;
        }
        if !self.privacy && m == WM_KEYDOWN && k == VK_F5 as usize && l & (1 << 30) == 0 {
            self.settings(true);
            self.diag = true;
            self.page = 4;
            self.cursor = 2;
            self.sample = sample_process();
            self.diag_data = None;
            self.ram = self.sample.working;
            self.cpu = None;
            self.cpu_start = cpu_ticks().map(|n| (std::time::Instant::now(), n));
            if self.cpu_start.is_some() && SetTimer(w, 5, 1000, None) == 0 {
                self.cpu_start = None;
            }
            InvalidateRect(w, nil(), 0);
            return;
        }
        if m == RECONNECT || m == WM_KEYDOWN && k == VK_F6 as usize && l & (1 << 30) == 0 {
            self.status = if self.p.v[5] == 0 {
                self.p.tr("Win + V disabled", "Win + V nonaktif")
            } else if shortcut::recover(w) {
                self.p
                    .tr("Win + V reconnected", "Win + V tersambung kembali")
            } else {
                self.p.tr("Use backup shortcut", "Pakai shortcut cadangan")
            };
            InvalidateRect(w, nil(), 0);
            return;
        }
        if self.motion.is_some() && matches!(m, WM_LBUTTONDOWN | WM_KEYDOWN | WM_MOUSEWHEEL) {
            clear_fade(w);
            KillTimer(w, 4);
            self.defer_thumbs = false;
            InvalidateRect(w, nil(), 0);
            if let Some((_, x, y, _)) = self.motion.take() {
                SetWindowPos(
                    w,
                    nil(),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSIZE,
                );
            }
        }
        if m == WM_TIMER && k == 4 {
            if let Some((start, x, y, delta)) = self.motion {
                let (shift, alpha) = animation_frame(start.elapsed().as_secs_f32(), delta);
                SetLayeredWindowAttributes(w, 0, alpha, LWA_ALPHA);
                if IsWindowVisible(w) != 0 {
                    let mut rect = zeroed();
                    if GetWindowRect(w, &mut rect) == 0 || (rect.left, rect.top) != (x, y + shift) {
                        SetWindowPos(
                            w,
                            nil(),
                            x,
                            y + shift,
                            0,
                            0,
                            SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                        );
                    }
                    if alpha < 255 {
                        return;
                    }
                }
            }
            KillTimer(w, 4);
            self.motion = None;
            self.defer_thumbs = false;
            clear_fade(w);
            InvalidateRect(w, nil(), 0);
            self.schedule_info(w);
            return;
        }
        if m == WM_KEYDOWN && k == VK_F4 as usize && l & (1 << 30) == 0 {
            self.selection = Selection::default();
            self.privacy = !self.privacy;
            self.manual = ManualQueue::default();
            self.batch.clear();
            self.pending = 0;
            self.list_motion = None;
            self.flash = None;
            if self.privacy {
                KillTimer(w, 19);
                self.file_details = Vec::new();
                release_surface();
            } else {
                self.checkpoint(w, false);
            }
            self.preview = false;
            self.query.clear();
            KillTimer(w, 1);
            self.pointer = Pointer::default();
            self.clamp();
            InvalidateRect(w, nil(), 0);
            return;
        }
        if self.privacy
            && matches!(
                m,
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE | WM_CHAR | WM_KEYDOWN | WM_MOUSEWHEEL
            )
        {
            if m == WM_KEYDOWN && k == VK_ESCAPE as usize {
                ShowWindow(w, SW_HIDE);
            }
            return;
        }
        if self.diag && matches!(m, WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL) {
            if m == WM_KEYDOWN {
                match k as u16 {
                    VK_ESCAPE | VK_BACK => self.settings(true),
                    VK_C if down(VK_CONTROL) => self.diagnostic_action(w, 1),
                    _ => {}
                }
            }
            InvalidateRect(w, nil(), 0);
            return;
        }
        if self.preview
            && !self.privacy
            && (m == WM_MOUSEWHEEL
                || m == WM_KEYDOWN
                    && matches!(
                        k as u16,
                        VK_LEFT
                            | VK_RIGHT
                            | VK_UP
                            | VK_DOWN
                            | VK_OEM_PLUS
                            | VK_ADD
                            | VK_SUBTRACT
                            | VK_OEM_MINUS
                            | 0x30
                            | 0x31
                    ))
        {
            let key = if m == WM_MOUSEWHEEL {
                if (k >> 16) as i16 > 0 {
                    VK_ADD
                } else {
                    VK_SUBTRACT
                }
            } else {
                k as u16
            };
            match key {
                VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                    let next = if matches!(key, VK_LEFT | VK_UP) {
                        self.pos.saturating_sub(1)
                    } else {
                        self.pos + 1
                    };
                    if let Some(&i) = self.list().get(next) {
                        let c = &self.h.0[i];
                        if !(c.private && self.p.v[6] == 0 || c.format == 8 && self.p.v[22] != 0) {
                            self.pos = next;
                            self.zoom = 0;
                            self.file_details.retain(|f| f.quality < 2);
                            self.clamp();
                        }
                    }
                }
                VK_ADD | VK_OEM_PLUS => self.zoom = (self.zoom + 1).min(4),
                VK_SUBTRACT | VK_OEM_MINUS => self.zoom = (self.zoom - 1).max(-2),
                0x31 => self.zoom = 5,
                _ => self.zoom = 0,
            }
            InvalidateRect(w, nil(), 0);
            return;
        }
        if self.preview && m == WM_KEYDOWN && k == VK_SPACE as usize && l & (1 << 30) == 0 {
            if self.p.v[22] != 0
                || !self
                    .list()
                    .get(self.pos)
                    .is_some_and(|&i| self.h.0[i].video())
            {
                self.preview = false;
                InvalidateRect(w, nil(), 0);
                return;
            }
            if let Some(path) = self
                .list()
                .get(self.pos)
                .and_then(|&i| self.h.0[i].paths())
                .and_then(|paths| paths.into_iter().next())
                .filter(|path| playable(path))
            {
                self.preview = false;
                ShowWindow(w, SW_HIDE);
                open_file(w, &path);
            }
            return;
        }
        if self.preview
            && matches!(
                m,
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE | WM_CHAR | WM_KEYDOWN | WM_MOUSEWHEEL
            )
        {
            if m == WM_LBUTTONDOWN || (m == WM_KEYDOWN && l & (1 << 30) == 0) {
                self.preview = false;
                self.file_details.retain(|f| f.quality < 2);
                InvalidateRect(w, nil(), 0);
            }
            return;
        }
        if matches!(
            m,
            WM_MOUSEMOVE
                | WM_MOUSELEAVE
                | WM_LBUTTONDOWN
                | WM_LBUTTONUP
                | WM_CAPTURECHANGED
                | WM_CANCELMODE
        ) {
            self.pointer_event(w, m, l);
            return;
        }
        if matches!(
            m,
            WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL | WM_CLIPBOARDUPDATE | WM_TIMER
        ) {
            if m != WM_TIMER || k == 3 {
                self.hover(w, Hit::None);
                self.pointer.pressed = Hit::None;
                if MOVING.get().is_none() && GetCapture() == w {
                    ReleaseCapture();
                }
            }
        }
        if self.settings_open && matches!(m, WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL) {
            self.settings_input(w, m, k, l);
            return;
        }
        if matches!(m, WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL) {
            self.confirm = false;
            self.status = "";
        }
        match m {
            EXPORT_DONE => {
                self.exporting = false;
                self.status = if k != 0 {
                    self.p.tr(
                        "Saved · Data folder / Exports",
                        "Tersimpan · Folder data / Exports",
                    )
                } else {
                    self.p.tr("Export incomplete", "Ekspor tidak lengkap")
                };
            }
            THUMB_DONE => {
                self.finish_mini(w);
                return;
            }
            INFO_DONE => {
                if let Some(t) = self.info_job.take().and_then(|j| j.join().ok().flatten()) {
                    if IsWindowVisible(w) != 0
                        && !self.privacy
                        && t.key.strong_count() != 0
                        && (t.quality < 2 || self.preview)
                    {
                        self.file_details.retain(|v| !v.key.ptr_eq(&t.key));
                        self.file_details.insert(0, t);
                        self.file_details.truncate(ROWS);
                    }
                }
            }
            MEDIA_DONE => {
                if let Some(c) = self.media_job.take().and_then(|j| j.join().ok().flatten()) {
                    SetTimer(w, 11, 86400000, None);
                    if !self.locked && !self.private_session && !self.paused && !self.privacy {
                        if self.job.is_some() {
                            self.inbox.push(c, &self.p)
                        } else {
                            self.receive(w, std::iter::once(c))
                        }
                    }
                } else {
                    self.status = self.p.tr(
                        "Video unavailable or over 100 MiB",
                        "Video tidak tersedia atau >100 MiB",
                    )
                }
                if let Some(req) = self.next_video.take() {
                    if !self.locked && !self.private_session && !self.paused && !self.privacy {
                        self.start_video(w, req)
                    }
                }
            }
            AUTO_CHECK => {
                self.check_updates(w, false);
                return;
            }
            WM_TIMER if k == 10 => {
                KillTimer(w, 10);
                self.check_updates(w, false);
                return;
            }
            UPDATE_PROGRESS => {
                if k == 101 {
                    self.latest = AVAILABLE.lock().ok().and_then(|v| v.clone());
                } else if self.checking {
                    self.download = Some(k.min(100));
                }
                if !self.settings_open || self.page != 4 {
                    return;
                }
            }
            UPDATE_DONE => {
                self.download = None;
                self.update_error = if matches!(k, 1..=5) { 0 } else { k.max(10) };
                if l == 0 && matches!(k, 10 | 11 | 13) && !self.retry_update && auto_enabled() {
                    self.retry_update = true;
                    SetTimer(w, 10, 900_000, None);
                } else {
                    self.retry_update = false;
                }
                if matches!(k, 1..=3 | 5) {
                    self.last_checked = Some(now());
                }
                self.ready = k == 3 && auto_enabled()
                    || self.ready && auxiliary("upgrade.ready").is_some_and(|p| p.is_file());
                if l == 0 && k != 3 && !(self.settings_open && self.page == 4) {
                    self.checking = false;
                    return;
                }

                self.checking = false;
                self.newer = k == 2;
                self.status = match k {
                    4 => self.p.tr("Update cancelled", "Pembaruan dibatalkan"),
                    5 => self.p.tr("Version skipped", "Versi dilewati"),
                    3 => self.p.tr(
                        "Ready · Reopen VECTOR to update",
                        "Siap · Buka ulang VECTOR untuk update",
                    ),
                    1 => self.p.tr("Up to date", "Versi terbaru"),
                    2 => self.p.tr(
                        "Update available · Select Open",
                        "Update tersedia · Pilih Buka",
                    ),
                    10 => self.p.tr(
                        "Network error · Check connection",
                        "Jaringan gagal · Cek koneksi",
                    ),
                    11 => self.p.tr("Request timed out", "Waktu koneksi habis"),
                    12 => self.p.tr(
                        "GitHub access limited · Retry later",
                        "Akses GitHub dibatasi · Coba nanti",
                    ),
                    13 => self.p.tr(
                        "GitHub unavailable · Retry later",
                        "GitHub bermasalah · Coba nanti",
                    ),
                    14 => self
                        .p
                        .tr("Invalid release metadata", "Metadata rilis tidak valid"),
                    15 => self.p.tr(
                        "Release or files unavailable",
                        "Rilis atau berkas belum tersedia",
                    ),
                    16 => self.p.tr(
                        "Verification failed · Update blocked",
                        "Verifikasi gagal · Update diblokir",
                    ),
                    17 => self.p.tr("Cannot save update", "Gagal menyimpan pembaruan"),
                    18 => self.p.tr(
                        "Unexpected download address",
                        "Alamat unduhan tidak dikenali",
                    ),
                    19 => self
                        .p
                        .tr("HTTP request rejected", "Permintaan HTTP ditolak"),
                    _ => self.p.tr("Updater did not finish", "Updater tidak selesai"),
                };
            }
            STORAGE_DONE => self.finish_io(w),
            WIN_V if self.p.v[5] == 0 => return,
            AFTER_OPEN => {
                let dc = GetDC(w);
                if !dc.is_null() {
                    self.hz = GetDeviceCaps(dc, VREFRESH as i32);
                    self.fast_display = self.hz >= 90;
                    ReleaseDC(w, dc);
                }
                if IsWindowVisible(w) == 0 {
                    return;
                }
                self.excluded.refresh();
                let redraw = self.defer_thumbs && self.motion.is_none() || self.p.v[21] == 1;
                if self.motion.is_none() {
                    self.defer_thumbs = false;
                }
                if self.p.v[21] == 1 {
                    self.ram = memory()
                }
                if !redraw {
                    return;
                }
            }
            WM_HOTKEY if (30..=33).contains(&k) => {
                self.quick_paste(w, k);
                return;
            }
            WM_HOTKEY if k == 2 && shortcut::registered() && self.p.v[5] != 0 => self.show(w),
            WM_HOTKEY
                if k == 1
                    && self.p.v[0] == 1
                    && IsWindowVisible(w) != 0
                    && GetForegroundWindow() == w
                    && !self.settings_open
                    && !self.privacy
                    && !self.draft =>
            {
                self.act(w, 10)
            }
            WM_HOTKEY if k == 1 => self.show(w),
            WIN_V if !shortcut::registered() => self.show(w),
            OPEN_PANEL | OPEN_SETTINGS => {
                if IsWindowVisible(w) == 0 {
                    self.show(w)
                } else {
                    let fg = GetForegroundWindow();
                    if fg != w {
                        self.target = fg;
                    }
                    SetForegroundWindow(w);
                    SetFocus(w);
                }
                self.settings(m == OPEN_SETTINGS);
            }
            WM_TIMER if k == 3 => self.expiry(w),
            WM_CLIPBOARDUPDATE | WM_TIMER if m == WM_CLIPBOARDUPDATE || k == 1 => {
                KillTimer(w, 1);
                if m == WM_CLIPBOARDUPDATE {
                    self.retry = 9
                }
                let sequence = GetClipboardSequenceNumber();
                if self.locked
                    || self.privacy
                    || self.paused
                    || (sequence != 0 && (sequence == self.own || sequence == self.seen))
                {
                    return;
                }
                let mut video = None;
                let mut source = None;
                let mut captured = capture_inner(
                    w,
                    &self.p,
                    &self.excluded.names,
                    self.h.0.first(),
                    &mut video,
                    &mut source,
                );
                if let Ok(Some(c)) = &mut captured {
                    c.source = source.clone();
                    let owner = GetClipboardOwner();
                    let mut pid = 0;
                    if !owner.is_null()
                        && GetWindowThreadProcessId(owner, &mut pid) != 0
                        && sequence == GetClipboardSequenceNumber()
                    {
                        c.origin = Some((owner as usize, pid));
                    }
                }
                if let Some(mut req) = video.filter(|_| !self.private_session) {
                    req.source = source;
                    self.start_video(w, req);
                }
                if captured.is_ok() {
                    self.seen = sequence;
                }
                match captured {
                    Ok(Some(c)) if self.job.is_some() => {
                        self.inbox.push(c, &self.p);
                        return;
                    }
                    Ok(Some(c)) => {
                        self.receive(w, std::iter::once(c));
                        if IsWindowVisible(w) == 0 {
                            return;
                        }
                    }
                    Err(_) if self.retry > 0 => {
                        self.retry -= 1;
                        SetTimer(w, 1, 10 * (10 - self.retry as u32).pow(2).min(24), None);
                    }
                    _ => return,
                }
            }
            // The batch timer is one-shot. It must not outlive the paste target.
            WM_TIMER if k == 15 => {
                KillTimer(w, 15);
                let mut queue = std::mem::take(&mut self.batch);
                if GetForegroundWindow() != self.target
                    || self.own != GetClipboardSequenceNumber()
                    || self.privacy
                    || IsWindowVisible(w) != 0
                    || [VK_ESCAPE, VK_LWIN, VK_RWIN, VK_CONTROL, VK_SHIFT, VK_MENU]
                        .into_iter()
                        .any(|v| down(v))
                {
                    return;
                }
                let Some(key) = queue.pop_front() else { return };
                let Some(clip) = self
                    .h
                    .0
                    .iter()
                    .find(|c| key.as_ptr() == Arc::as_ptr(&c.data))
                else {
                    return;
                };
                if !write(w, clip) {
                    return;
                }
                self.own = GetClipboardSequenceNumber();
                if self.target == GetForegroundWindow()
                    && send_paste()
                    && !queue.is_empty()
                    && SetTimer(w, 15, 300, None) != 0
                {
                    self.batch = queue;
                }
                return;
            }
            WM_TIMER if k == 2 => {
                if self.pending == 0 {
                    KillTimer(w, 2);
                    return;
                }
                self.pending -= 1;
                if self.pending > 0
                    && [
                        VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_RETURN, 86,
                    ]
                    .into_iter()
                    .any(|v| down(v))
                {
                    return;
                }
                KillTimer(w, 2);
                let expired = self.pending == 0;
                self.pending = 0;
                if expired
                    || down(VK_ESCAPE)
                    || GetForegroundWindow() != self.target
                    || self.own != GetClipboardSequenceNumber()
                    || !send_paste()
                {
                    self.status = self.p.tr("Press Ctrl+V", "Gunakan Ctrl+V");
                    self.batch.clear();
                } else if !self.batch.is_empty() && SetTimer(w, 15, 300, None) == 0 {
                    self.batch.clear();
                }
                return;
            }
            WM_KEYDOWN | WM_MOUSEWHEEL => {
                let key = if m == WM_MOUSEWHEEL {
                    if l == 0 && k == 0 {
                        return;
                    }
                    if (k >> 16) as i16 > 0 {
                        VK_UP
                    } else {
                        VK_DOWN
                    }
                } else {
                    k as u16
                };
                match key {
                    VK_SPACE if down(VK_CONTROL) => {
                        if let Some(&i) = self.list().get(self.pos) {
                            self.selection.toggle(&self.h.0[i]);
                        }
                    }
                    VK_ESCAPE if !self.manual.items.is_empty() => {
                        self.manual = ManualQueue::default();
                        self.status = self.p.tr("Queue cancelled", "Antrean dibatalkan");
                    }
                    VK_Q if down(VK_CONTROL) && down(VK_SHIFT) && l & (1 << 30) == 0 => {
                        self.arm_queue(w)
                    }
                    VK_F2
                        if self.only
                            && self.list().get(self.pos).is_some_and(|&i| self.h.0[i].pin) =>
                    {
                        self.choose_action(w, 76)
                    }
                    VK_ESCAPE if !self.selection.keys.is_empty() => self.selection.keys.clear(),
                    VK_DELETE if !self.selection.keys.is_empty() => self.remove_selection(w, None),
                    VK_Z if down(VK_CONTROL) => self.undo_removal(w),
                    VK_F7 => self.begin_edit(w, true),
                    VK_F if down(VK_CONTROL) => self.begin_edit(w, false),
                    VK_A | VK_V if down(VK_CONTROL) && !down(VK_SHIFT) && !down(VK_MENU) => {
                        self.begin_edit(w, false);
                        if !self.edit.is_null() {
                            if key == VK_A {
                                SendMessageW(self.edit, EM_SETSEL, 0, -1);
                            } else {
                                SendMessageW(self.edit, WM_PASTE, 0, 0);
                                self.query = self.read_edit();
                                self.pos = 0;
                            }
                        }
                    }
                    VK_DOWN => self.pos += 1,
                    VK_UP => self.pos = self.pos.saturating_sub(1),
                    VK_HOME => self.pos = 0,
                    VK_END => self.pos = self.list().len(),
                    VK_ESCAPE if !self.query.is_empty() => {
                        self.query.clear();
                        self.pos = 0;
                    }
                    VK_ESCAPE => self.act(w, 8),
                    VK_TAB => {
                        self.transition(
                            w,
                            Effect::Tabs(false),
                            self.only as u8 as f32,
                            (!self.only) as u8 as f32,
                            150.,
                        );
                        self.act(w, 7)
                    }
                    VK_F3 | VK_SPACE if l & (1 << 30) == 0 => {
                        self.zoom = 0;
                        if let Some(&i) = self.list().get(self.pos) {
                            let c = &self.h.0[i];
                            self.preview = !(c.private && self.p.v[6] == 0
                                || c.format == 8 && self.p.v[22] != 0);
                        }
                    }
                    VK_F2 => {
                        self.settings(true);
                        self.pointer.keyboard = true;
                    }
                    0x31..=0x35
                        if down(VK_CONTROL)
                            && !down(VK_MENU)
                            && !down(VK_SHIFT)
                            && l & (1 << 30) == 0 =>
                    {
                        let row = (key - 0x31) as usize;
                        if row < self.visible_rows {
                            self.pos = self.top + row;
                            self.act(w, 1);
                        }
                    }
                    VK_V if down(VK_CONTROL)
                        && down(VK_SHIFT)
                        && !down(VK_MENU)
                        && l & (1 << 30) == 0 =>
                    {
                        self.act(w, 10)
                    }
                    VK_RETURN if down(VK_CONTROL) && down(VK_SHIFT) => {
                        if l & (1 << 30) == 0 {
                            self.act(w, 10)
                        }
                    }
                    VK_RETURN if down(VK_CONTROL) && !self.selection.keys.is_empty() => {
                        if l & (1 << 30) == 0 {
                            self.start_batch(w)
                        }
                    }
                    VK_RETURN if down(VK_CONTROL) && l & (1 << 30) == 0 => {
                        let next = self
                            .list()
                            .iter()
                            .skip(self.pos + 1)
                            .chain(self.list().iter().take(self.pos))
                            .map(|&i| &self.h.0[i])
                            .find(|c| !c.private)
                            .map(|c| (self.target, Arc::downgrade(&c.data)));
                        self.act(w, 1);
                        if IsWindowVisible(w) == 0 {
                            self.cycle = next;
                        }
                    }
                    VK_RETURN => self.act(w, 1),
                    VK_DELETE if l & (1 << 30) == 0 => self.act(w, 5),
                    80 if down(VK_CONTROL) => self.act(w, 3),
                    67 if down(VK_CONTROL) => self.act(w, 2),
                    76 if down(VK_CONTROL) => {
                        self.query.clear();
                        self.pos = 0
                    }
                    VK_BACK => {
                        if matches!(self.query.pop(), Some(0xdc00..=0xdfff)) {
                            self.query.pop();
                        }
                        self.pos = 0
                    }
                    _ => return,
                }
                self.clamp()
            }
            WM_CHAR if k >= 32 && k != 127 && self.query.len() < 96 => {
                self.query.push(k as u16);
                self.pos = 0;
                self.clamp()
            }
            _ => return,
        }
        InvalidateRect(w, nil(), 0);
    }
}

include!("paint.rs");
include!("list_motion.rs");
fn color(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | (c >> 16)
}
impl Canvas {
    fn visible(&self, y: i32, h: i32) -> bool {
        y < self.2.bottom && y + h > self.2.top
    }
    fn rect(&self, x: i32, y: i32, width: i32, height: i32, c: u32) {
        unsafe {
            if !self.visible(y, height) {
                return;
            }
            let brush = GetStockObject(DC_BRUSH);
            SetDCBrushColor(self.0, color(c));
            FillRect(self.0, &self.physical(x, y, width, height), brush);
        }
    }
    fn rounded(&self, Area(x, y, width, height): Area, radius: i32, c: u32) {
        if !self.visible(y, height) {
            return;
        }
        unsafe {
            let r = self.physical(x, y, width, height);
            let old_brush = SelectObject(self.0, GetStockObject(DC_BRUSH));
            let old_pen = SelectObject(self.0, GetStockObject(NULL_PEN));
            SetDCBrushColor(self.0, color(c));
            let d = px(radius * 2, self.5);
            RoundRect(self.0, r.left, r.top, r.right, r.bottom, d, d);
            SelectObject(self.0, old_pen);
            SelectObject(self.0, old_brush);
        }
    }
    fn center(&self, area: Area, size: i32, c: u32, s: &str) {
        self.draw(area, size, c, s, DT_CENTER | DT_VCENTER);
    }
    fn text(&self, x: i32, y: i32, width: i32, size: i32, c: u32, s: &str) {
        self.draw(Area(x, y, width, size + 7), size, c, s, 0)
    }
    fn right(&self, x: i32, y: i32, c: u32, s: &str) {
        self.draw(Area(x - 121, y, 121, 21), 14, c, s, DT_RIGHT)
    }
    fn draw(&self, Area(x, y, width, height): Area, size: i32, c: u32, s: &str, align: u32) {
        unsafe {
            if !self.visible(y, height) {
                return;
            }
            let mut fonts = self.1.borrow_mut();
            let symbol = s.starts_with(|c: char| (''..='').contains(&c));
            let f = &mut fonts[if symbol { 22 } else { size as usize }];
            if f.is_null() {
                *f = if symbol {
                    CreateFontW(
                        -px(17, self.5),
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
                        w!("Segoe MDL2 Assets"),
                    )
                } else {
                    font(self.0, size, self.5)
                };
            }
            let old = SelectObject(self.0, *f);
            SetTextColor(self.0, color(c));
            SetBkMode(self.0, TRANSPARENT as _);
            let mut r = self.physical(x, y, width, height);
            let mut t = [0u16; 256];
            let mut len = 0;
            for unit in s.encode_utf16().take(t.len() - 1) {
                t[len] = unit;
                len += 1;
            }
            DrawTextW(
                self.0,
                t.as_mut_ptr(),
                len as i32,
                &mut r,
                DT_NOPREFIX | DT_SINGLELINE | DT_END_ELLIPSIS | align,
            );
            SelectObject(self.0, old);
        }
    }
}
include!("layout.rs");
unsafe fn clear_fade(w: HWND) {
    let ex = GetWindowLongW(w, GWL_EXSTYLE);
    if ex & WS_EX_LAYERED as i32 != 0 {
        SetLayeredWindowAttributes(w, 0, 255, LWA_ALPHA);
        SetWindowLongW(w, GWL_EXSTYLE, ex & !(WS_EX_LAYERED as i32));
        InvalidateRect(w, nil(), 0);
    }
}
// HTCAPTION lets Windows own the move loop and compositor cadence.
thread_local! {
 static MOVING:std::cell::Cell<Option<(i32,i32)>>=const{std::cell::Cell::new(None)};
 static SHELL_RESTART:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
 static LISTENER_RETRIES:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};
}
unsafe fn reconnect_listener(w: HWND) {
    KillTimer(w, 16);
    LISTENING.set(AddClipboardFormatListener(w) != 0);
    if LISTENING.get() {
        PostMessageW(w, WM_CLIPBOARDUPDATE, 0, 0);
    } else if let Some(n) = LISTENER_RETRIES.get().checked_sub(1) {
        LISTENER_RETRIES.set(n);
        SetTimer(w, 16, 500, None);
    }
}
unsafe extern "system" fn proc(w: HWND, m: u32, k: usize, l: isize) -> isize {
    match m {
        TOOLS => {
            tools_popup(w, k);
            return 0;
        }
        WM_SYSKEYDOWN if (0x31..=0x35).contains(&k) && l & (1 << 29) != 0 && !down(VK_CONTROL) => {
            if l & (1 << 30) == 0 {
                STATE.with(|s| {
                    if let Ok(mut a) = s.try_borrow_mut() {
                        let j = k - 0x31;
                        if !a.privacy
                            && !a.settings_open
                            && !a.draft
                            && !a.preview
                            && a.fly.is_none()
                            && j < a.visible_rows
                        {
                            a.pos = a.top + j;
                            a.act(w, 1);
                        }
                    }
                });
            }
            return 0;
        }
        WM_DROPFILES => {
            let h = k as HDROP;
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    if !a.paused && !a.privacy && !a.settings_open && !a.draft {
                        if let Some(mut c) = clip_from_drop(h) {
                            c.source = Some("drop".into());
                            if a.job.is_some() {
                                let p = a.p.clone();
                                a.inbox.push(c, &p)
                            } else {
                                a.receive(w, std::iter::once(c))
                            }
                            InvalidateRect(w, nil(), 0);
                        }
                    }
                }
            });
            DragFinish(h);
            return 0;
        }
        DRAG_CLIP => {
            let clip = STATE.with(|s| {
                s.try_borrow_mut().ok().and_then(|mut a| {
                    a.drag_clip
                        .take()
                        .filter(|_| !a.privacy && IsWindowVisible(w) != 0)
                })
            });
            if let Some(c) = clip {
                let _ = drag_out(w, &c);
            }
            return 0;
        }
        RELEASE_CACHE => {
            if IsWindowVisible(w) == 0 {
                STATE.with(|s| {
                    if let Ok(mut a) = s.try_borrow_mut() {
                        a.discard_ui(w);
                    }
                });
            }
            return 0;
        }
        WM_MEASUREITEM | WM_DRAWITEM if k == 0 && l != 0 && draw_popup(w, m, l) => return 1,
        FILTER_MENU => {
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.menu_open(w, PanelMenu::Filter)
                }
            });
            return 0;
        }
        WM_CONTEXTMENU => {
            let handled = STATE.with(|s| {
                let Ok(mut a) = s.try_borrow_mut() else {
                    return true;
                };
                if a.fly.take().is_some() {
                    InvalidateRect(w, nil(), 0);
                    return true;
                }
                if l == -1 {
                    return false;
                }
                let mut p = POINT {
                    x: l as i16 as i32,
                    y: (l >> 16) as i16 as i32,
                };
                ScreenToClient(w, &mut p);
                let d = client_scale(w);
                match a.viewport().hit(units(p.x, d), units(p.y, d)) {
                    Hit::Pause => a.menu_open(w, PanelMenu::Pause),
                    Hit::Clear => a.menu_open(w, PanelMenu::Clear),
                    _ => return false,
                }
                true
            });
            if !handled {
                popup(w, l);
            }

            return 0;
        }
        WM_CTLCOLOREDIT => {
            let dc = k as HDC;
            SetTextColor(dc, color(WHITE));
            SetBkColor(dc, color(ACTIVE));
            SetDCBrushColor(dc, color(ACTIVE));
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_NCLBUTTONDBLCLK if k == HTCAPTION as usize => {
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.p.placed = false;
                    a.p.v[18] = CENTERED;
                    a.place(w);
                    a.store();
                }
            });
            return 0;
        }
        WM_LBUTTONDBLCLK => return proc(w, WM_LBUTTONDOWN, k, l),
        WM_SETCURSOR if (l as u16) == HTCAPTION as u16 => {
            SetCursor(LoadCursorW(
                nil(),
                if MOVING.get().is_some() {
                    IDC_SIZEALL
                } else {
                    IDC_ARROW
                },
            ));
            return 1;
        }
        WM_SETCURSOR if (l as u16) == HTCLIENT as u16 && k == w as usize => {
            let mut point = zeroed();
            GetCursorPos(&mut point);
            ScreenToClient(w, &mut point);
            let d = client_scale(w);
            let hit = STATE.with(|s| {
                s.try_borrow()
                    .ok()
                    .filter(|a| !a.preview && !a.privacy && !a.draft)
                    .map_or(Hit::None, |a| {
                        let (x, y) = (units(point.x, d), units(point.y, d));
                        if let Some(f) = &a.fly {
                            if f.hit(x, y).is_some() || Hit::Filter.area(0).has(x, y) {
                                Hit::Filter
                            } else {
                                Hit::None
                            }
                        } else {
                            a.hit_at(x, y)
                        }
                    })
            });
            SetCursor(LoadCursorW(
                nil(),
                match hit {
                    Hit::Search => IDC_IBEAM,
                    h if h.clickable() => IDC_HAND,
                    _ => IDC_ARROW,
                },
            ));
            return 1;
        }
        WM_NCHITTEST => {
            let mut p = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(w, &mut p);
            let dpi = client_scale(w);
            if Hit::Drag.area(0).has(units(p.x, dpi), units(p.y, dpi))
                && STATE.with(|s| {
                    s.try_borrow().is_ok_and(|a| {
                        !a.extras.lock && !a.preview && !a.privacy && !a.draft && a.fly.is_none()
                    })
                })
            {
                return HTCAPTION as isize;
            }
            return HTCLIENT as isize;
        }
        shortcut::ROUTE_CHANGED => {
            // Coalesce foreground changes and re-arm after the target has settled.
            KillTimer(w, 14);
            if shortcut::hook_active() {
                if k == 1 {
                    shortcut::refresh_hook();
                }
                if SetTimer(w, 14, if k == 1 { 180 } else { 70 }, None) == 0 {
                    shortcut::recover(w);
                }
            }
            return 0;
        }
        WM_TIMER if k == 14 => {
            KillTimer(w, 14);
            if !shortcut::registered()
                && STATE.with(|s| s.try_borrow().is_ok_and(|a| a.p.v[5] == 1))
            {
                shortcut::recover(w);
            }
            return 0;
        }
        WM_TIMER if k == 16 => {
            reconnect_listener(w);
            return 0;
        }
        WM_WTSSESSION_CHANGE if k == WTS_SESSION_LOCK as usize => {
            KillTimer(w, 15);
            KillTimer(w, 2);
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.batch.clear();
                    a.pending = 0;
                    a.locked = true;
                    a.manual = ManualQueue::default();
                    a.cycle = None;
                    if a.p.clear_lock {
                        a.drop_after_io = a.job.is_some();
                        a.seen = GetClipboardSequenceNumber();
                        a.h.clear_unpinned();
                        a.inbox = Inbox::default();
                        a.search.valid = false;
                        a.selection = Selection::default();
                        KillTimer(w, 19);
                        let _ = purge_session();
                    }
                }
            });
            ShowWindow(w, SW_HIDE);
            return 0;
        }
        _ if (m == WM_POWERBROADCAST && k == PBT_APMRESUMEAUTOMATIC as usize)
            || (m == WM_WTSSESSION_CHANGE && k == WTS_SESSION_UNLOCK as usize)
            || (m != 0 && m == SHELL_RESTART.get()) =>
        {
            if m == WM_WTSSESSION_CHANGE {
                STATE.with(|s| {
                    if let Ok(mut a) = s.try_borrow_mut() {
                        a.locked = false;
                        if a.p.clear_lock {
                            a.seen = GetClipboardSequenceNumber();
                        }
                    }
                });
            }
            RemoveClipboardFormatListener(w);
            LISTENER_RETRIES.set(3);
            reconnect_listener(w);
            PostMessageW(w, RECONNECT, 0, 0);
            return 1;
        }
        WM_MOVING if l != 0 && STATE.with(|s| s.try_borrow().is_ok_and(|a| a.extras.snap)) => {
            let r = &mut *(l as *mut RECT);
            let (area, _) = work_area(POINT {
                x: (r.left + r.right) / 2,
                y: (r.top + r.bottom) / 2,
            });
            let threshold = px(8, client_scale(w));
            let near = |a: i32, b: i32| {
                if a.abs() <= threshold {
                    a
                } else if b.abs() <= threshold {
                    b
                } else {
                    0
                }
            };
            let x = near(area.left - r.left, area.right - r.right);
            let y = near(area.top - r.top, area.bottom - r.bottom);
            OffsetRect(r, x, y);
            return 1;
        }
        WM_ENTERSIZEMOVE => {
            DRAG_BLITS.set(0);
            let mut rect = zeroed();
            GetWindowRect(w, &mut rect);
            let mut dirty = false;
            for id in [4, 6, 7, 8] {
                KillTimer(w, id);
            }
            clear_fade(w);
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    dirty = a.hint
                        || a.scroll
                        || !a.edit.is_null()
                        || a.list_motion.is_some()
                        || a.motion.is_some()
                        || a.pointer.hot.clickable()
                        || !a.transitions.is_empty();
                    a.end_edit(w);
                    a.scroll = false;
                    a.flash = None;
                    a.list_motion = None;
                    a.transitions.clear();
                    a.pointer.hot = Hit::None;
                    a.hint = false;
                    a.motion = None;
                    a.defer_thumbs = false;
                }
            });
            if dirty {
                InvalidateRect(w, nil(), 0);
            }
            UpdateWindow(w);
            MOVING.set(Some((rect.left, rect.top)));
            SetCursor(LoadCursorW(nil(), IDC_SIZEALL));
        }
        WM_EXITSIZEMOVE => {
            let origin = MOVING.take();
            SetCursor(LoadCursorW(nil(), IDC_ARROW));
            let mut r = zeroed();
            GetWindowRect(w, &mut r);
            let (area, _) = work_area(POINT {
                x: (r.left + r.right) / 2,
                y: (r.top + r.bottom) / 2,
            });
            let x = r.left.min(area.right - (r.right - r.left)).max(area.left);
            let y = r.top.min(area.bottom - (r.bottom - r.top)).max(area.top);
            if (x, y) != (r.left, r.top) {
                SetWindowPos(
                    w,
                    nil(),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                GetWindowRect(w, &mut r);
            }
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.defer_thumbs = false;
                    a.schedule_info(w);
                    let mut pt = zeroed();
                    if GetCursorPos(&mut pt) != 0 && WindowFromPoint(pt) == w {
                        ScreenToClient(w, &mut pt);
                        let d = client_scale(w);
                        let hit = a.hit_at(units(pt.x, d), units(pt.y, d));
                        a.hover(w, hit);
                    }
                    if origin.is_none() || origin == Some((r.left, r.top)) {
                        return;
                    }
                    if a.extras.monitors {
                        a.extras.record(area, r.left, r.top);
                    }
                    a.p.x = r.left;
                    a.p.y = r.top;
                    a.p.placed = true;
                    a.p.v[18] = 0;
                    a.store();
                }
            });
            InvalidateRect(w, nil(), 0);
        }
        WM_DISPLAYCHANGE => {
            KillTimer(w, 4);
            clear_fade(w);
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.end_edit(w);
                    a.list_motion = None;
                    a.transitions.clear();
                    a.pointer.hot = Hit::None;
                    a.hint = false;
                    a.motion = None;
                    a.defer_thumbs = false;
                }
            });
            if IsWindowVisible(w) != 0 {
                STATE.with(|s| {
                    if let Ok(a) = s.try_borrow() {
                        a.place(w)
                    }
                });
            }
        }
        WM_SIZE if k != SIZE_MINIMIZED as usize => {
            let width = l as u16 as i32;
            let height = (l >> 16) as u16 as i32;
            if width > 0 && height > 0 {
                let diameter = (width * 20 + WIDTH / 2) / WIDTH;
                let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, diameter, diameter);
                // Windows takes ownership only on success.
                if !region.is_null() && SetWindowRgn(w, region, 1) == 0 {
                    DeleteObject(region);
                }
            }
            return DefWindowProcW(w, m, k, l);
        }
        WM_PAINT => paint(w),
        WM_SHOWWINDOW if k == 0 => {
            MOVING.set(None);
            for timer in [4, 5, 6, 7, 8, 9, 12, 13] {
                KillTimer(w, timer);
            }
            clear_fade(w);
            PostMessageW(w, RELEASE_CACHE, 0, 0);
            release_surface();
            return DefWindowProcW(w, m, k, l);
        }
        WM_DPICHANGED => {
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.list_motion = None;
                }
            });
            KillTimer(w, 4);
            clear_fade(w);
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.end_edit(w);
                    a.list_motion = None;
                    a.transitions.clear();
                    a.pointer.hot = Hit::None;
                    a.hint = false;
                    a.motion = None;
                    a.defer_thumbs = false;
                }
            });
            let r = *(l as *const RECT);
            let (area, d) = work_area(POINT {
                x: r.left,
                y: r.top,
            });
            let Some(d) = STATE.with(|s| {
                s.try_borrow().ok().map(|a| {
                    fit_scale(a.p.scale(d), area.right - area.left, area.bottom - area.top)
                })
            }) else {
                // place() is already applying the size for the destination monitor.
                return 0;
            };
            let (width, height) = (px(WIDTH, d), px(HEIGHT, d));
            SetWindowPos(
                w,
                nil(),
                r.left.min(area.right - width).max(area.left),
                r.top.min(area.bottom - height).max(area.top),
                width,
                height,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
            release_surface();
            InvalidateRect(w, nil(), 0);
        }
        WM_ERASEBKGND => return 1,
        WM_ACTIVATE if (k & 65535) == 0 => {
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    if a.fly.take().is_some() {
                        InvalidateRect(w, nil(), 0);
                    }
                    a.hover(w, Hit::None);
                    a.pointer = Pointer::default();
                }
            });
            STATE.with(|s| {
                if let Ok(a) = s.try_borrow() {
                    if !a.settings_open && a.p.v[19] == 0 {
                        ShowWindow(w, SW_HIDE);
                    }
                }
            });
        }
        WM_ACTIVATE => {
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.excluded.refresh();
                    if a.p.v[21] == 1 && !a.settings_open {
                        a.ram = memory();
                    }
                }
            });
        }
        WM_DESTROY => {
            WTSUnRegisterSessionNotification(w);
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.end_edit(w);
                }
            });
            release_surface();
            shortcut::apply(w, false);
            STATE.with(|s| {
                let mut a = s.borrow_mut();
                if let Some(job) = a.job.take() {
                    if let Ok(Some(h)) = job.join() {
                        a.h = h;
                        if a.drop_after_io {
                            a.h.clear_unpinned();
                        }
                    } else {
                        alert(a.p.tr(
                            "Could not save the last change.",
                            "Gagal menyimpan perubahan terakhir.",
                        ))
                    }
                }
                if a.p.remember && !a.privacy && !a.private_session {
                    let queued = std::mem::take(&mut a.inbox.0);
                    let prefs = a.p.clone();
                    for clip in queued {
                        a.h.insert_clip(clip, &prefs);
                    }
                    if save_session(&a.h).is_none() {
                        alert(a.p.tr(
                            "Could not save encrypted history",
                            "Gagal menyimpan riwayat terenkripsi",
                        ))
                    }
                }
            });

            quick_keys(w, false);
            UnregisterHotKey(w, 1);
            RemoveClipboardFormatListener(w);
            PostQuitMessage(0);
        }
        EXPORT_DONE | AUTO_CHECK | WM_COMMAND | EDIT_PASS | EDIT_DONE | THUMB_DONE | INFO_DONE
        | MEDIA_DONE | AFTER_OPEN | RECONNECT | UPDATE_PROGRESS | UPDATE_DONE | STORAGE_DONE
        | WM_HOTKEY | WIN_V | OPEN_PANEL | OPEN_SETTINGS | WM_CLIPBOARDUPDATE | WM_TIMER
        | WM_LBUTTONUP | WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_CAPTURECHANGED
        | WM_CANCELMODE | WM_MOUSEWHEEL | WM_KEYDOWN | WM_CHAR => {
            if m == THUMB_DONE && IsWindowVisible(w) != 0 && STATE.with(|s| s.try_borrow().is_ok())
            {
                UpdateWindow(w);
            }
            let open = if matches!(m, WIN_V | WM_HOTKEY | OPEN_PANEL | OPEN_SETTINGS)
                && IsWindowVisible(w) == 0
            {
                Some(std::time::Instant::now())
            } else {
                None
            };
            STATE.with(|s| {
                if let Ok(mut a) = s.try_borrow_mut() {
                    a.event(w, m, k, l);
                    if open.is_some() && matches!(m, WIN_V | WM_HOTKEY) && IsWindowVisible(w) != 0 {
                        shortcut::record(a.manager_target, m == WIN_V || k == 2);
                    }
                    if !a.edit.is_null()
                        && (a.privacy || a.settings_open || a.preview || IsWindowVisible(w) == 0)
                    {
                        a.end_edit(w);
                    }
                    if MOVING.get().is_none()
                        && !(m == WM_TIMER && matches!(k, 4..=8 | 13 | 18 | 19))
                        && !matches!(m, WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN)
                    {
                        a.schedule_info(w)
                    }
                } else if matches!(
                    m,
                    WM_COMMAND
                        | EDIT_PASS
                        | EDIT_DONE
                        | THUMB_DONE
                        | INFO_DONE
                        | EXPORT_DONE
                        | MEDIA_DONE
                        | AFTER_OPEN
                        | RECONNECT
                        | WM_HOTKEY
                        | UPDATE_PROGRESS
                        | UPDATE_DONE
                        | STORAGE_DONE
                        | WIN_V
                        | OPEN_PANEL
                        | OPEN_SETTINGS
                ) {
                    PostMessageW(w, m, k, l);
                } else if m == WM_CLIPBOARDUPDATE {
                    PostMessageW(w, EVENT, 0, 0);
                }
            });
            if matches!(m, WIN_V | WM_HOTKEY | OPEN_PANEL | OPEN_SETTINGS)
                && IsWindowVisible(w) != 0
            {
                UpdateWindow(w);
                if let Some(start) = open {
                    STATE.with(|s| {
                        if let Ok(mut a) = s.try_borrow_mut() {
                            a.open_ms = Some(start.elapsed().as_millis());
                        }
                    })
                }
            }
        }
        EVENT => {
            PostMessageW(w, WM_CLIPBOARDUPDATE, 0, 0);
        }
        _ => return DefWindowProcW(w, m, k, l),
    }
    0
}
pub unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let id = w!("RelayClip.Panel.v1");
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() == 1
        && matches!(
            args[0].as_str(),
            "--fetch-release" | "--probe-release" | "--fetch-manual"
        )
    {
        std::process::exit(worker_result(check_version(
            args[0] != "--probe-release",
            args[0] != "--fetch-release",
        )));
    }
    if args.iter().any(|s| s == "--verify-install") {
        let ok = std::env::current_exe()
            .ok()
            .and_then(|path| {
                path.parent().map(|d| {
                    [
                        "GUIDE.md",
                        "LICENSE",
                        "THIRD-PARTY-NOTICES.txt",
                        "Uninstall.exe",
                    ]
                    .iter()
                    .all(|n| d.join(n).is_file())
                })
            })
            .unwrap_or(false);
        std::process::exit(if ok { 0 } else { 3 });
    }
    let background = args
        .iter()
        .any(|s| matches!(s.as_str(), "--background" | "--tray"));
    let quit = args.iter().any(|s| s == "--quit");
    let open = if args.iter().any(|s| s == "--settings") {
        OPEN_SETTINGS
    } else {
        OPEN_PANEL
    };
    let other = FindWindowW(id, nil());
    if !other.is_null() {
        if quit {
            PostMessageW(other, WM_CLOSE, 0, 0);
        } else if !background {
            let mut pid = 0;
            GetWindowThreadProcessId(other, &mut pid);
            AllowSetForegroundWindow(pid);
            PostMessageW(other, open, 0, 0);
        }
        return;
    }
    if quit {
        return;
    }
    // Close the race between two launches before the first window exists.
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    let mut prefs = auxiliary("settings.dat")
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| Prefs::parse(&b))
        .unwrap_or_else(|| {
            let mut p = Prefs::default();
            p.v[18] = CENTERED;
            p.v[5] = 1;
            p
        });
    let id_lang = prefs.indonesian;
    let alert_text = |en, id| if id_lang { id } else { en };
    let handle = CreateMutexW(nil(), 0, w!("Local\\RelayClip.Singleton.v3"));
    if handle.is_null() {
        alert(alert_text(
            "VECTOR could not start this session.",
            "VECTOR tidak dapat memulai sesi.",
        ));
        return;
    }
    let already_running = GetLastError() == ERROR_ALREADY_EXISTS;
    let _instance_guard = OwnedHandle::from_raw_handle(handle);
    if already_running {
        return;
    }
    if !args.iter().any(|s| s == "--configure") && apply_pending(background).is_some() {
        return;
    }
    let Some(h) = load() else {
        alert(alert_text(
            "Cannot read pins. Original file preserved. Check %LOCALAPPDATA%\\RelayClip.",
            "Pin gagal dibaca. File lama tetap aman. Cek %LOCALAPPDATA%\\RelayClip.",
        ));
        return;
    };
    if args.iter().any(|s| s == "--configure") {
        if let Some(dir) = path().and_then(|v| v.parent().map(|v| v.to_owned())) {
            let _ = fs::create_dir_all(dir);
        }
        for (flag, i) in [("--win=", 5), ("--login=", 2)] {
            if let Some(value) = args.iter().find_map(|s| s.strip_prefix(flag)) {
                if matches!(value, "0" | "1") && (i != 2 || startup(value == "1").is_some()) {
                    prefs.v[i] = usize::from(value == "1");
                }
            }
        }
        if args.iter().any(|s| s == "--lang=id") {
            prefs.indonesian = true
        }
        if args.iter().any(|s| s == "--lang=en") {
            prefs.indonesian = false
        }
        if let Some(f) = auxiliary("updates.off") {
            if args.iter().any(|s| s == "--auto=0") {
                let _ = fs::write(f, []);
            } else if args.iter().any(|s| s == "--auto=1") {
                let _ = fs::remove_file(f);
            }
        }
        if persist(&prefs).is_none() {
            std::process::exit(2)
        }
        return;
    }
    if args.iter().any(|s| s == "--replace-win-v") {
        if args.iter().any(|s| s == "--enable-startup") {
            if startup(true).is_some() {
                prefs.v[2] = 1;
            } else {
                alert("Could not enable launch at sign-in.")
            }
        }
        prefs.v[5] = 1;
        if persist(&prefs).is_none() {
            alert("Could not save Win + V preference.")
        }
    }
    if let Some(dir) = cache_path().filter(|dir| dir.exists()) {
        let _ = std::thread::Builder::new().spawn(move || cache_remaining(&dir));
    }
    let override_win_v = prefs.v[5] == 1;
    let shortcut = prefs.v[0];
    STATE.with(|s| {
        let mut a = s.borrow_mut();
        a.portable = !installed();
        a.auto = auto_enabled();
        a.extras = Extras::load();
        a.h = h;
        a.p = prefs;
        a.excluded.refresh();
        a.paused = a.p.v[4] == 1;
    });
    let instance = GetModuleHandleW(nil());
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = instance;
    wc.hIcon = LoadIconW(instance, 101usize as *const u16);
    wc.lpszClassName = id;
    wc.hCursor = LoadCursorW(nil(), IDC_ARROW);
    wc.style = CS_DROPSHADOW | CS_DBLCLKS;
    RegisterClassW(&wc);
    let w = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        id,
        w!("VECTOR"),
        WS_POPUP | WS_CLIPCHILDREN,
        0,
        0,
        WIDTH,
        HEIGHT,
        nil(),
        nil(),
        instance,
        nil(),
    );
    if w.is_null() || AddClipboardFormatListener(w) == 0 {
        alert(alert_text(
            "Could not start VECTOR.",
            "Gagal memulai VECTOR.",
        ));
        return;
    }
    STATE.with(|s| {
        let mut a = s.borrow_mut();
        a.last_checked = auxiliary("updates.last")
            .and_then(|p| {
                fs::metadata(p)
                    .ok()?
                    .modified()
                    .ok()?
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()
            })
            .map(|t| t.as_secs());
        if a.p.remember {
            let p = a.p.clone();
            restore_session(&mut a.h, &p);
            a.checkpoint(w, false);
            a.expiry(w);
        }
    });
    SHELL_RESTART.set(RegisterWindowMessageW(w!("TaskbarCreated")));
    WTSRegisterSessionNotification(w, NOTIFY_FOR_THIS_SESSION);
    DragAcceptFiles(w, 1);
    if cache_path().is_some_and(|d| d.exists()) {
        SetTimer(w, 11, 86400000, None);
    }
    if auto_enabled() {
        PostMessageW(w, AUTO_CHECK, 0, 0);
    }
    let registered = hotkey(w, shortcut);
    if auxiliary("quick.on").is_some_and(|p| p.is_file()) && quick_keys(w, true) {
        STATE.with(|s| s.borrow_mut().quick = true);
    }
    if !registered {
        alert(alert_text(
            "Shortcut in use. Open Vector.exe or change the shortcut in Settings.",
            "Shortcut sudah dipakai. Buka Vector.exe atau ganti shortcut di Settings.",
        ));
    }
    if override_win_v && !shortcut::apply(w, true) {
        STATE.with(|s| {
            let mut a = s.borrow_mut();
            a.status = "Win + V unavailable";
        });
        alert(alert_text(
            "Windows still handles Win + V. Use the backup shortcut.",
            "Win + V tetap di Windows. Pakai shortcut cadangan.",
        ));
    }
    if !background || !registered {
        PostMessageW(w, if registered { open } else { OPEN_SETTINGS }, 0, 0);
    }
    let mut msg = zeroed();
    while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    if STATE.with(|s| s.borrow().restart_update) {
        drop(_instance_guard);
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).spawn();
        }
    }
}

#[cfg(test)]
#[test]
fn dpapi_round_trip() {
    unsafe {
        let data = b"relay test";
        let blob = crypt(data, true).unwrap();
        assert_ne!(blob, data);
        assert_eq!(crypt(&blob, false).unwrap(), data);
    }
}

// Exercise the same window messages as the shortcut worker, without global
// hooks or synthetic keystrokes. Run only on the isolated Windows CI desktop.
#[cfg(test)]
#[test]
fn panel_toggle_windows() {
    if std::env::var_os("VECTOR_TEST_PANEL").is_none() {
        return;
    }
    unsafe {
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.hInstance = GetModuleHandleW(nil());
        assert!(!LoadIconW(wc.hInstance, 101usize as *const u16).is_null());
        wc.lpszClassName = w!("VECTOR.TestPanel.v3");
        assert_ne!(RegisterClassW(&wc), 0);
        let w = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            wc.lpszClassName,
            w!("VECTOR test"),
            WS_POPUP,
            0,
            0,
            WIDTH,
            HEIGHT,
            nil(),
            nil(),
            wc.hInstance,
            nil(),
        );
        assert!(!w.is_null());
        let region = CreateRectRgn(0, 0, 0, 0);
        assert!(!region.is_null());
        assert_eq!(GetWindowRgn(w, region), COMPLEXREGION);
        assert_eq!(PtInRegion(region, 0, 0), 0);
        assert_ne!(PtInRegion(region, WIDTH / 2, HEIGHT / 2), 0);
        DeleteObject(region);
        STATE.with(|s| s.borrow_mut().p.v[19] = 1);
        SendMessageW(w, WIN_V, 0, 0);
        assert_eq!(IsWindowVisible(w), 0);
        STATE.with(|s| s.borrow_mut().p.v[5] = 1);
        for size in 0..3 {
            STATE.with(|s| {
                let mut a = s.borrow_mut();

                a.p.v[23] = usize::from(size == 1);
            });
            SendMessageW(w, WIN_V, 0, 0);
            assert_ne!(IsWindowVisible(w), 0);
            if size == 1 {
                assert_eq!(GetWindowLongW(w, GWL_EXSTYLE) & WS_EX_LAYERED as i32, 0);
                STATE.with(|s| assert!(s.borrow().motion.is_none()));
            }
            UpdateWindow(w);
            assert!(SURFACE.with(|s| s.borrow().is_some()));
            STATE.with(|s| {
                let mut a = s.borrow_mut();
                a.settings(true);
                for id in [false, true] {
                    a.p.indonesian = id;
                    assert_eq!(rows(&a, 31).0, if id { "Bahasa" } else { "Language" });
                    for page in 0..5 {
                        for &item in menu_items(page) {
                            assert!(!rows(&a, item).0.is_empty());
                        }
                    }
                }
                a.settings(false);
            });
            SendMessageW(w, WIN_V, 0, 0);
            assert_eq!(IsWindowVisible(w), 0);
            assert!(SURFACE.with(|s| s.borrow().is_none()));
        }
        SendMessageW(w, WM_HOTKEY, 2, 0);
        assert_eq!(IsWindowVisible(w), 0);
        SendMessageW(w, WM_HOTKEY, 1, 0);
        assert_ne!(IsWindowVisible(w), 0);
        SendMessageW(w, WM_KEYDOWN, VK_F5 as usize, 0);
        STATE.with(|s| {
            let a = s.borrow();
            assert_eq!(a.page, 4);
            assert!(a.diag);
        });
        SendMessageW(w, WM_KEYDOWN, VK_ESCAPE as usize, 0);
        STATE.with(|s| assert!(!s.borrow().diag));
        SendMessageW(w, WM_HOTKEY, 1, 0);
        assert_eq!(IsWindowVisible(w), 0);
        STATE.with(|s| s.borrow_mut().p.v[5] = 0);
        SendMessageW(w, WIN_V, 0, 0);
        assert_eq!(IsWindowVisible(w), 0);
        STATE.with(|s| {
            let mut a = s.borrow_mut();
            a.settings(false);
            a.h.0.push(Clip::new(13, vec![65, 0, 0, 0]).unwrap());
            a.search.valid = false;
        });
        SendMessageW(w, WM_HOTKEY, 1, 0);
        UpdateWindow(w);
        STATE.with(|s| {
            let mut a = s.borrow_mut();
            let count = a.h.0.len();
            a.animate = true;
            a.p.v[23] = 0;
            a.remove_selection(w, Some(0));
            assert_eq!(a.h.0.len() + 1, count);
            a.undo_removal(w);
            assert_eq!(a.h.0.len(), count);
        });
        SendMessageW(w, FILTER_MENU, 0, 0);
        UpdateWindow(w);
        STATE.with(|s| assert!(s.borrow().fly.is_some()));
        SendMessageW(w, WM_KEYDOWN, VK_ESCAPE as usize, 1);
        STATE.with(|s| assert!(s.borrow().fly.is_none()));
        SendMessageW(w, WM_KEYDOWN, VK_SPACE as usize, 1);
        STATE.with(|s| assert!(s.borrow().preview));
        SendMessageW(w, WM_KEYDOWN, VK_SPACE as usize, 1);
        STATE.with(|s| assert!(!s.borrow().preview));
        SendMessageW(w, WM_ENTERSIZEMOVE, 0, 0);
        assert!(MOVING.get().is_some());
        STATE.with(|s| assert!(s.borrow().transitions.is_empty()));
        InvalidateRect(w, nil(), 0);
        UpdateWindow(w);
        SendMessageW(w, WM_EXITSIZEMOVE, 0, 0);
        assert!(MOVING.get().is_none());
        SendMessageW(w, WM_CHAR, 65, 1);
        let e = STATE.with(|s| s.borrow().edit);
        assert!(!e.is_null());
        assert_eq!(GetWindowTextLengthW(e), 1);
        SetWindowTextW(e, w!("missing"));
        STATE.with(|s| assert!(s.borrow().list().is_empty()));
        SetWindowTextW(e, w!("A"));
        SendMessageW(w, EDIT_DONE, VK_ESCAPE as usize, 0);
        SendMessageW(w, WM_KEYDOWN, VK_F7 as usize, 0);
        STATE.with(|s| assert!(s.borrow().draft));
        SendMessageW(w, EDIT_DONE, VK_ESCAPE as usize, 0);
        SendMessageW(w, WM_HOTKEY, 1, 0);
        DestroyWindow(w);
        UnregisterClassW(wc.lpszClassName, wc.hInstance);
    }
}

// Opt in only on the isolated CI desktop. The fixture owns that clipboard.
#[test]
fn image_clipboard_windows() {
    if std::env::var_os("VECTOR_TEST_CLIPBOARD").is_none() {
        return;
    }
    unsafe {
        let w = CreateWindowExW(
            0,
            w!("STATIC"),
            w!("VECTOR capture test"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            nil(),
            nil(),
            GetModuleHandleW(nil()),
            nil(),
        );
        assert!(!w.is_null());
        let mut b = vec![0; 128];
        b[0] = 124;
        b[4] = 1;
        b[8] = 1;
        b[12] = 1;
        b[14] = 32;
        b[16] = 3;
        b[42] = 255;
        b[45] = 255;
        b[48] = 255;
        b[124] = 42;
        let mut png = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png, 1, 1);
            encoder.set_color(png::ColorType::Rgb);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&[0, 0, 42])
                .unwrap();
        }
        for (format, bytes) in [(17, b), (RegisterClipboardFormatW(w!("PNG")), png)] {
            assert_ne!(OpenClipboard(w), 0);
            assert_ne!(EmptyClipboard(), 0);
            for (f, data) in [(format, bytes), (13, vec![65, 0, 0, 0])] {
                let handle = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, data.len());
                assert!(!handle.is_null());
                let dst = GlobalLock(handle);
                assert!(!dst.is_null());
                std::ptr::copy_nonoverlapping(data.as_ptr(), dst.cast(), data.len());
                GlobalUnlock(handle);
                assert!(!SetClipboardData(f, handle).is_null());
            }
            CloseClipboard();
            let mut prefs = Prefs::default();
            let c = capture(w, &prefs, &[], None).unwrap().unwrap();
            assert_eq!(c.format, 8);
            assert_eq!(c.data.read(|v| v[40]), Some(42));
            prefs.v[8] = 1;
            assert_eq!(capture(w, &prefs, &[], None).unwrap().unwrap().format, 13);
            assert!(write(w, &c));
            let pasted = capture(w, &Prefs::default(), &[], None).unwrap().unwrap();
            assert_eq!(pasted.data, c.data);
        }
        let files = file_clip(&[r"C:\Videos\Clip.mp4".into(), r"C:\Folder".into()]).unwrap();
        assert!(write(w, &files));
        let grabbed = capture(w, &Prefs::default(), &[], None).unwrap().unwrap();
        assert_eq!(grabbed.paths(), files.paths());
        DestroyWindow(w);
    }
}
