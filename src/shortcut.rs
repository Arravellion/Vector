use super::*;
use std::cell::Cell;
use std::sync::mpsc;
use std::thread;
thread_local! {
 static REGISTERED:Cell<bool>=const{Cell::new(false)};
 static DEST:Cell<HWND>=const{Cell::new(nil())};
 static KEY:Cell<VState>=const{Cell::new(VState::Idle)};
 static WORKER:Cell<Option<u32>>=const{Cell::new(None)};
 static MODIFIERS:Cell<WinKeys>=const{Cell::new(WinKeys(0))};
 static LAST_MANAGER:Cell<bool>=const{Cell::new(false)};
 static LAST_EVENT:Cell<u32>=const{Cell::new(0)};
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
        // Observe only Win transitions and V. Async state can be unavailable
        // when a different desktop process owns keyboard focus.
        if matches!(k.vkCode, 0x5b | 0x5c) && k.flags & LLKHF_INJECTED == 0 {
            let mut keys = MODIFIERS.get();
            if !keys.held() && matches!(msg as u32, WM_KEYDOWN | WM_SYSKEYDOWN) && !down(VK_V) {
                KEY.set(VState::Idle);
            }
            keys.update(
                k.vkCode == 0x5c,
                matches!(msg as u32, WM_KEYDOWN | WM_SYSKEYDOWN),
            );
            MODIFIERS.set(keys);
        }
        if k.vkCode == VK_V as u32
            && matches!(
                msg as u32,
                WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP
            )
        {
            let press = matches!(msg as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let mut state = KEY.get();
            let injected = k.flags & LLKHF_INJECTED != 0;
            let win =
                press && !injected && (MODIFIERS.get().held() || down(VK_LWIN) || down(VK_RWIN));
            let extra = win && (down(VK_CONTROL) || down(VK_MENU) || down(VK_SHIFT));
            let action = state.route(press, win, extra, injected);
            KEY.set(state);
            match action {
                Route::Suppress => return 1,
                Route::Open => {
                    // The Windows panel must never receive V after VECTOR accepted it.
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
    if let Some(tid) = WORKER.get() {
        if enabled {
            return true;
        }
        if PostThreadMessageW(tid, WM_QUIT, 0, 0) == 0 && GetLastError() != ERROR_INVALID_THREAD_ID
        {
            return false;
        }
        monitor(hwnd, false);
        WORKER.set(None);
        KillTimer(hwnd, 14);
        MANAGER.set(nil());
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
        .name("VECTOR Win+V".into())
        .stack_size(256 * 1024)
        .spawn(move || {
            DEST.set(dest as HWND);
            KEY.set(VState::at_install(down(VK_V)));
            let mut msg = zeroed();
            PeekMessageW(&mut msg, nil(), 0, 0, PM_NOREMOVE);
            let mut hook =
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), GetModuleHandleW(nil()), 0);
            if hook.is_null() {
                return;
            }
            if tx.send(GetCurrentThreadId()).is_err() {
                UnhookWindowsHookEx(hook);
                return;
            }
            while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
                if msg.message == REFRESH {
                    if KEY.get() == VState::Normal && !down(VK_V) {
                        KEY.set(VState::Idle);
                    }
                    // A V press may follow a physical Win down during a focus change.
                    if msg.wParam == 1 {
                        let mut keys = WinKeys(0);
                        keys.update(false, down(VK_LWIN));
                        keys.update(true, down(VK_RWIN));
                        MODIFIERS.set(keys);
                    }
                    // Keep the old route if Windows refuses a replacement.
                    let next = SetWindowsHookExW(
                        WH_KEYBOARD_LL,
                        Some(callback),
                        GetModuleHandleW(nil()),
                        0,
                    );
                    if !next.is_null() {
                        UnhookWindowsHookEx(hook);
                        hook = next;
                    }
                } else {
                    DispatchMessageW(&msg);
                }
            }
            UnhookWindowsHookEx(hook);
        });
    if started.is_err() {
        return false;
    }
    let Ok(id) = rx.recv() else {
        return false;
    };
    WORKER.set(Some(id));
    monitor(hwnd, true);
    if is_manager(GetForegroundWindow()) {
        MANAGER.set(GetForegroundWindow());
        SetTimer(hwnd, 14, 220, None);
    }
    true
}

pub(super) fn hook_active() -> bool {
    WORKER.get().is_some()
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
pub(super) unsafe fn refresh_hook() {
    if let Some(tid) = WORKER.get() {
        PostThreadMessageW(tid, REFRESH, 0, 0);
    }
}
pub(super) unsafe fn recover(w: HWND) -> bool {
    if let Some(tid) = WORKER.get() {
        if RegisterHotKey(w, 2, MOD_WIN | MOD_NOREPEAT, VK_V as u32) != 0 {
            if apply(w, false) {
                REGISTERED.set(true);
                return true;
            }
            UnregisterHotKey(w, 2);
        }
        monitor(w, true);
        if PostThreadMessageW(tid, REFRESH, 1, 0) != 0 {
            return true;
        }
        if GetLastError() != ERROR_INVALID_THREAD_ID {
            return false;
        }
        WORKER.set(None);
        monitor(w, false);
    }
    apply(w, false) && apply(w, true)
}

// No polling. Only monitor foreground transitions when registration fell back
// to the hook. Retry once per transition into or out of a task manager.
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
thread_local! {
    static WATCH:Cell<HWINEVENTHOOK>=const{Cell::new(nil())};
    static WINDOW:Cell<HWND>=const{Cell::new(nil())};
    static LAST_FOREGROUND:Cell<HWND>=const{Cell::new(nil())};
    static MANAGER:Cell<HWND>=const{Cell::new(nil())};
}
const REFRESH: u32 = WM_APP + 21;
pub(super) fn record(manager: bool, delivered: bool) {
    LAST_MANAGER.set(manager);
    LAST_EVENT.set(if delivered { 1 } else { 2 });
}
pub(super) fn diagnostic(id: bool) -> &'static str {
    match (LAST_MANAGER.get(), LAST_EVENT.get(), id) {
        (true, 1, true) => "Manager / Win + V diterima",
        (true, 1, false) => "Manager / Win + V received",
        (true, 2, true) => "Manager / tombol cadangan",
        (true, 2, false) => "Manager / backup shortcut",
        (_, _, true) => "F6  Sambungkan ulang",
        _ => "F6  Reconnect",
    }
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
    if hw.is_null() || WINDOW.get().is_null() || hw != GetForegroundWindow() {
        return;
    }
    // Opening our overlay is not a change of target. Keep the physical
    // key state until release, even when the manager remains underneath.
    if hw == WINDOW.get() {
        LAST_FOREGROUND.set(nil());
        return;
    }
    // Only probe a new foreground window once, even when it publishes
    // multiple foreground notifications during initialization.
    if LAST_FOREGROUND.replace(hw) == hw {
        return;
    }
    let manager = is_manager(hw);
    let target = if manager { hw } else { nil() };
    if MANAGER.replace(target) != target || manager {
        PostMessageW(WINDOW.get(), ROUTE_CHANGED, manager as usize, 0);
    }
}
pub(super) unsafe fn current_manager(hw: HWND) -> bool {
    if !hw.is_null() && LAST_FOREGROUND.get() == hw {
        MANAGER.get() == hw
    } else {
        is_manager(hw)
    }
}
pub(super) unsafe fn is_manager(hw: HWND) -> bool {
    if hw.is_null() {
        return false;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(hw, &mut pid);
    if pid == GetCurrentProcessId() {
        return false;
    }
    let mut name = [0u16; 512];
    let len = GetClassNameW(hw, name.as_mut_ptr(), 512);
    if [
        "TaskManagerWindow",
        "TaskManagerWindowClass",
        "Argus.TaskManager",
    ]
    .iter()
    .any(|s| {
        name[..len.max(0) as usize]
            .iter()
            .copied()
            .eq(s.encode_utf16())
    }) {
        return true;
    }
    let mut count = name.len() as u32;
    let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if !proc.is_null() {
        let ok = QueryFullProcessImageNameW(proc, 0, name.as_mut_ptr(), &mut count);
        CloseHandle(proc);
        if ok != 0 && manager_name(&name[..count.min(512) as usize]) {
            return true;
        }
    }
    false
}
unsafe fn monitor(w: HWND, enable: bool) {
    if !enable {
        LAST_FOREGROUND.set(nil());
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
            WINEVENT_OUTOFCONTEXT,
        ));
    }
}
