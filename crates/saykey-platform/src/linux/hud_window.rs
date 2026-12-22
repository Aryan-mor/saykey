//! Makes a window a HUD: on top, out of the taskbar and the window switcher, and never focused.

use super::x11;
use crate::types::PlatformError;

/// Takes the X11 window `raw` out of the window manager's hands (once, before it is first shown).
pub fn make_hud(raw: isize) -> Result<(), PlatformError> {
    x11::window::bypass_manager(raw as u32)
}

/// Where a HUD of `size` goes: centred on the focused window's monitor, `margin` px from the edge.
pub fn position(size: (i32, i32), top: bool, margin: i32) -> (i32, i32) {
    x11::window::work_area().place(size, top, margin)
}
