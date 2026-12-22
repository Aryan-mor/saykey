//! Saykey OS integration: the global keyboard hook, text insertion, clipboard, focus, the HUD's
//! window styles and system facts. Windows is implemented; other platforms report `Unsupported`
//! until their phases (Linux: X11/Wayland portals, macOS: `CGEventTap`/`NSPanel`).

pub mod types;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use crate::windows::{clipboard, focus, hook, hud_window, inject, system, uipi};

#[cfg(not(windows))]
mod unsupported;
#[cfg(not(windows))]
pub use crate::unsupported::{clipboard, focus, hook, hud_window, inject, system, uipi};
