#[derive(Clone, Copy)]
struct WinKeys(u8);
impl WinKeys {
    fn update(&mut self, right: bool, press: bool) {
        let mask = 1 << u8::from(right);
        if press {
            self.0 |= mask
        } else {
            self.0 &= !mask
        }
    }
    fn held(self) -> bool {
        self.0 != 0
    }
}
fn manager_name(path: &[u16]) -> bool {
    let exe = path
        .rsplit(|&c| c == 92 || c == 47)
        .next()
        .unwrap_or_default();
    [
        "taskmgr.exe",
        "argus.exe",
        "argus-taskmanager.exe",
        "argus.taskmanager.exe",
        "argus task manager.exe",
        "argusmanager.exe",
        "argustaskmanager.exe",
        "argus-task-manager.exe",
    ]
    .iter()
    .any(|v| {
        exe.len() == v.len()
            && exe
                .iter()
                .zip(v.bytes())
                .all(|(&c, b)| c < 128 && (c as u8).eq_ignore_ascii_case(&b))
    })
}
#[test]
fn simultaneous_windows_keys() {
    let mut keys = WinKeys(0);
    keys.update(false, true);
    keys.update(true, true);
    keys.update(false, false);
    assert!(keys.held());
    keys.update(true, false);
    assert!(!keys.held());
}
#[test]
fn manager_paths_match_only_exact_executables() {
    for (name, expected) in [
        (r"C:\Windows\System32\Taskmgr.EXE", true),
        ("Argus.exe", true),
        ("ArgusTaskManager.exe", true),
        ("Argus-Task-Manager.exe", true),
        ("argus.taskmanager.exe", true),
        ("Taskmgr.exe.bak", false),
        ("otherargus.exe", false),
    ] {
        assert_eq!(
            manager_name(&name.encode_utf16().collect::<Vec<_>>()),
            expected
        );
    }
}
// This state machine sees only physical V transitions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum VState {
    #[default]
    Idle,
    Normal,
    Captured,
}
#[derive(Debug, PartialEq)]
enum Route {
    Pass,
    Open,
    Suppress,
}
impl VState {
    fn at_install(held: bool) -> Self {
        if held {
            Self::Normal
        } else {
            Self::Idle
        }
    }
    fn delivery(queued: bool) -> (Self, bool) {
        if queued {
            (Self::Captured, true)
        } else {
            (Self::Normal, false)
        }
    }
    fn route(&mut self, press: bool, win: bool, extra: bool, injected: bool) -> Route {
        if injected {
            return Route::Pass;
        }
        if !press {
            let was = std::mem::take(self);
            return if was == Self::Captured {
                Route::Suppress
            } else {
                Route::Pass
            };
        }
        match *self {
            Self::Captured => Route::Suppress,
            Self::Normal => Route::Pass,
            Self::Idle if win && !extra => {
                *self = Self::Captured;
                Route::Open
            }
            Self::Idle => {
                *self = Self::Normal;
                Route::Pass
            }
        }
    }
}
#[cfg(test)]
mod winv_tests {
    use super::*;
    #[test]
    fn single_activation_until_release() {
        let mut s = VState::Idle;
        assert_eq!(s.route(true, true, false, false), Route::Open);
        for _ in 0..10 {
            assert_eq!(s.route(true, true, false, false), Route::Suppress)
        }
        assert_eq!(s.route(true, false, true, false), Route::Suppress);
        assert_eq!(s.route(false, false, false, false), Route::Suppress);
        assert_eq!(s.route(true, true, false, false), Route::Open);
    }
    #[test]
    fn extra_modifiers_and_ordinary_v_pass() {
        for (win, extra) in [(true, true), (false, false), (false, true)] {
            let mut s = VState::Idle;
            assert_eq!(s.route(true, win, extra, false), Route::Pass);
            assert_eq!(s.route(true, true, false, false), Route::Pass);
            assert_eq!(s.route(false, true, false, false), Route::Pass);
        }
    }
    #[test]
    fn synthetic_paste_cannot_reset_physical_key() {
        let mut s = VState::Idle;
        assert_eq!(s.route(true, true, false, true), Route::Pass);
        assert_eq!(s.route(true, true, false, false), Route::Open);
        assert_eq!(s.route(false, false, false, true), Route::Pass);
        assert_eq!(s.route(false, false, false, false), Route::Suppress);
    }
}

#[cfg(test)]
#[test]
fn winv_delivery_chooses_one_panel() {
    for accepted in [false, true] {
        let (mut state, block) = VState::delivery(accepted);
        assert_eq!(block, accepted);
        let route = if accepted {
            Route::Suppress
        } else {
            Route::Pass
        };
        assert_eq!(state.route(true, true, false, false), route);
        assert_eq!(state.route(false, false, false, false), route);
        assert_eq!(state, VState::Idle);
    }
}

#[cfg(test)]
#[test]
fn held_v_at_enable_and_failed_dispatch_do_not_steal_repeats() {
    for mut state in [VState::at_install(true), VState::delivery(false).0] {
        assert_eq!(state.route(true, true, false, false), Route::Pass);
        assert_eq!(state.route(false, true, false, false), Route::Pass);
        assert_eq!(state.route(true, true, false, false), Route::Open);
        assert_eq!(state.route(false, false, true, false), Route::Suppress);
        assert_eq!(state.route(true, false, false, false), Route::Pass);
    }
}
#[cfg(test)]
#[test]
fn win_v_interleaved_with_injected_paste_opens_once() {
    let mut s = VState::at_install(false);
    assert_eq!(s.route(true, true, false, false), Route::Open);
    for press in [true, false] {
        assert_eq!(s.route(press, true, true, true), Route::Pass);
    }
    assert_eq!(s.route(true, true, false, false), Route::Suppress);
    assert_eq!(s.route(false, true, false, false), Route::Suppress);
    assert_eq!(s.route(true, true, true, false), Route::Pass);
}
