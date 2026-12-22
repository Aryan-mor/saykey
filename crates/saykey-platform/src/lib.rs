//! Saykey OS integration: the global hotkey, text insertion, clipboard, focus, the HUD's window and
//! system facts. Every platform module has the same functions, so the app rarely asks which it is on.

pub mod types;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use crate::windows::{clipboard, focus, hook, hud_window, inject, permission, system, uipi};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use crate::linux::{clipboard, focus, hook, hud_window, inject, permission, system, uipi};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use crate::macos::{clipboard, focus, hook, hud_window, inject, permission, system, uipi};
