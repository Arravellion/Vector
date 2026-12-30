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
