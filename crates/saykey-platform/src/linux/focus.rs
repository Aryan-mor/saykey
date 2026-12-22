//! The window that has the keyboard focus.

use super::{is_wayland, x11};
use crate::types::Foreground;

/// Wayland does not say which window is focused, only that it is not one of the X11 windows.
const UNKNOWN: Foreground = Foreground {
    hwnd: 0,
    pid: 0,
    exe: None,
    is_shell: false,
    is_own: false,
};

pub fn foreground() -> Option<Foreground> {
    x11::window::foreground().or_else(|| is_wayland().then_some(UNKNOWN))
}
