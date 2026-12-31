use super::*;
use std::cell::Cell;
use std::sync::mpsc;
use std::thread;
thread_local! {
 static REGISTERED:Cell<bool>=const{Cell::new(false)};
 static DEST:Cell<HWND>=const{Cell::new(nil())};
 static KEY:Cell<VState>=const{Cell::new(VState::Idle)};
 static WORKER:Cell<Option<(HHOOK,u32)>>=const{Cell::new(None)};
}
// Pair an unassigned virtual key with Win so releasing Win alone does not open Start.
unsafe fn mask_start() {
    let mut pair: [INPUT; 2] = zeroed();
    for input in &mut pair {
        input.r#type = INPUT_KEYBOARD;
        input.Anonymous.ki.wVk = 0xe8;
    }
    pair[1].Anonymous.ki.dwFlags = KEYEVENTF_KEYUP;
    SendInput(2, pair.as_ptr(), size_of::<INPUT>() as i32);
}
unsafe extern "system" fn callback(code: i32, msg: usize, data: isize) -> isize {
    if code == HC_ACTION as i32 && data != 0 {
        let k = &*(data as *const KBDLLHOOKSTRUCT);
        if k.vkCode == VK_V as u32
            && matches!(
                msg as u32,
                WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP
            )
        {
            let press = matches!(msg as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let mut state = KEY.get();
            let injected = k.flags & LLKHF_INJECTED != 0;
            let win = press && !injected && (down(VK_LWIN) || down(VK_RWIN));
            let extra = win && (down(VK_CONTROL) || down(VK_MENU) || down(VK_SHIFT));
            let action = state.route(press, win, extra, injected);
            KEY.set(state);
            match action {
                Route::Suppress => return 1,
                Route::Open => {
                    // The Windows panel must never receive V after Relay accepted it.
                    let queued = PostMessageW(DEST.get(), WIN_V, 0, 0) != 0;
                    let (next, consume) = VState::delivery(queued);
                    KEY.set(next);
                    if consume {
                        mask_start();
                        return 1;
                    }
                }
                Route::Pass => {}
            }
        }
    }
    CallNextHookEx(nil(), code, msg, data)
}
// Keep clipboard I/O and drawing off the hook thread. No worker while disabled.
pub(super) unsafe fn apply(hwnd: HWND, enabled: bool) -> bool {
    if REGISTERED.get() {
        if enabled {
            return true;
        }
        if UnregisterHotKey(hwnd, 2) == 0 && GetLastError() != ERROR_HOTKEY_NOT_REGISTERED {
            return false;
        }
        REGISTERED.set(false);
        return true;
    }
    if let Some((hook, tid)) = WORKER.get() {
        if enabled {
            return true;
        }
        if UnhookWindowsHookEx(hook) == 0 && GetLastError() != ERROR_INVALID_HOOK_HANDLE {
            return false;
        }
        monitor(hwnd, false);
        WORKER.set(None);
        PostThreadMessageW(tid, WM_QUIT, 0, 0);
        return true;
    }
    if !enabled {
        return true;
    }
    // A successful system registration needs neither a hook nor a worker.
    if RegisterHotKey(hwnd, 2, MOD_WIN | MOD_NOREPEAT, VK_V as u32) != 0 {
        REGISTERED.set(true);
        return true;
    }
    let dest = hwnd as usize;
    let (tx, rx) = mpsc::channel();
    let started = thread::Builder::new()
        .name("Relay Win+V".into())
        .stack_size(256 * 1024)
        .spawn(move || {
            DEST.set(dest as HWND);
            KEY.set(VState::at_install(down(VK_V)));
            let mut msg = zeroed();
            PeekMessageW(&mut msg, nil(), 0, 0, PM_NOREMOVE);
            let hook =
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), GetModuleHandleW(nil()), 0);
            if hook.is_null() {
                return;
            }
            if tx.send((hook as usize, GetCurrentThreadId())).is_err() {
                UnhookWindowsHookEx(hook);
                return;
            }
            while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
                DispatchMessageW(&msg);
            }
        });
    if started.is_err() {
        return false;
    }
    let Ok((hook, id)) = rx.recv() else {
        return false;
    };
    WORKER.set(Some((hook as HHOOK, id)));
    monitor(hwnd, true);
    true
}

pub(super) fn registered() -> bool {
    REGISTERED.get()
}
pub(super) fn mode() -> &'static str {
    if registered() {
        "Hotkey"
    } else if WORKER.get().is_some() {
        "Hook"
    } else {
        "Off"
    }
}
pub(super) unsafe fn recover(w: HWND) -> bool {
    apply(w, false) && apply(w, true)
}

// No polling. Only monitor foreground transitions when registration fell back
// to the hook. Retry once per transition into or out of a task manager.
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
thread_local! {
    static WATCH:Cell<HWINEVENTHOOK>=const{Cell::new(nil())};
    static WINDOW:Cell<HWND>=const{Cell::new(nil())};
    static MANAGER:Cell<bool>=const{Cell::new(false)};
}
pub(super) const ROUTE_CHANGED: u32 = WM_APP + 20;
unsafe extern "system" fn foreground(
    _: HWINEVENTHOOK,
    _: u32,
    hw: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if hw.is_null() || WINDOW.get().is_null() {
        return;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(hw, &mut pid);
    let mut name = [0u16; 512];
    let mut count = name.len() as u32;
    let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    let manager = if !proc.is_null() {
        let ok = QueryFullProcessImageNameW(proc, 0, name.as_mut_ptr(), &mut count);
        CloseHandle(proc);
        let exe = name[..count.min(512) as usize]
            .rsplit(|&c| c == 92)
            .next()
            .unwrap_or_default();
        ok != 0
            && ["taskmgr.exe", "argus.exe", "argus-taskmanager.exe"]
                .iter()
                .any(|v| {
                    exe.len() == v.len()
                        && exe
                            .iter()
                            .zip(v.bytes())
                            .all(|(&c, b)| c < 128 && (c as u8).eq_ignore_ascii_case(&b))
                })
    } else {
        let len = GetClassNameW(hw, name.as_mut_ptr(), 512);
        name[..len.max(0) as usize]
            .iter()
            .copied()
            .eq("TaskManagerWindow".encode_utf16())
    };
    if MANAGER.replace(manager) != manager {
        PostMessageW(WINDOW.get(), ROUTE_CHANGED, 0, 0);
    }
}
unsafe fn monitor(w: HWND, enable: bool) {
    if !enable {
        WINDOW.set(nil());
        let h = WATCH.replace(nil());
        if !h.is_null() {
            UnhookWinEvent(h);
        }
    } else if WATCH.get().is_null() {
        WINDOW.set(w);
        WATCH.set(SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            nil(),
            Some(foreground),
            0,
            0,
            WINEVENT_SKIPOWNPROCESS,
        ));
    }
}
