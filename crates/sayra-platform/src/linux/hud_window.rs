//! Where the HUD goes. The app itself makes its GTK window a HUD.

use super::x11;

/// Where a HUD of `size` goes: centred on the focused window's monitor, `margin` px from the edge.
pub fn position(size: (i32, i32), top: bool, margin: i32) -> (i32, i32) {
    x11::window::work_area().place(size, top, margin)
}
