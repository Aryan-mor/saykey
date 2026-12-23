//! macOS: an event tap for the keys, `CGEvent` for typing, and `AppKit` for the rest.

pub mod clipboard;
pub mod focus;
pub mod hook;
pub mod hud_window;
pub mod inject;
mod keymap;
pub mod permission;
pub mod system;
pub mod uipi;
