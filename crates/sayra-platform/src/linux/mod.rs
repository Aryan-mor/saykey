//! Linux: X11 directly, and the desktop portals on Wayland, where apps may not watch keys or type
//! into other windows by themselves.

pub mod clipboard;
mod desktop_entry;
pub mod focus;
pub mod hook;
pub mod hud_window;
pub mod inject;
mod keymap;
pub mod permission;
mod portal;
pub mod system;
pub mod uipi;
mod x11;

use std::sync::OnceLock;

use crate::types::PlatformError;

fn is_wayland() -> bool {
    static WAYLAND: OnceLock<bool> = OnceLock::new();
    *WAYLAND.get_or_init(|| std::env::var_os("WAYLAND_DISPLAY").is_some_and(|d| !d.is_empty()))
}

fn os_err(e: impl std::fmt::Display) -> PlatformError {
    PlatformError::Os(e.to_string())
}
