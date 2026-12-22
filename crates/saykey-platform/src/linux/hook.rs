//! The global hotkey: raw key events on X11, the desktop's own shortcut on Wayland.

use super::{is_wayland, portal, x11};
use crate::types::{Chord, DesktopShortcut, KeyHandler, MouseHandler, PlatformError};

/// Neither X11 nor Wayland lets an app hold back a click and replay it reliably.
pub const SUPPORTS_MOUSE_CHORD: bool = false;

/// The desktop's shortcut, if it is the desktop that watches it.
pub fn desktop_shortcut() -> Option<DesktopShortcut> {
    is_wayland().then(portal::shortcut::current)
}

/// The running hotkey; dropping it stops it.
pub struct InputHook {
    x11: Option<x11::hook::KeyWatcher>,
}

impl InputHook {
    pub fn install(on_key: KeyHandler, _on_mouse: MouseHandler) -> Result<Self, PlatformError> {
        if is_wayland() {
            portal::shortcut::watch(on_key)?;
            return Ok(Self { x11: None });
        }
        x11::hook::KeyWatcher::start(on_key).map(|w| Self { x11: Some(w) })
    }

    pub fn watch_mouse(&self, _on: bool) {}

    /// Keeps the hotkey's own key away from the focused app.
    pub fn reserve(&self, chord: Option<Chord>) {
        if let Some(w) = &self.x11 {
            w.reserve(chord);
        }
    }

    /// While recording, Escape belongs to Saykey.
    pub fn set_recording(&self, on: bool) {
        if let Some(w) = &self.x11 {
            w.set_recording(on);
        }
    }
}
