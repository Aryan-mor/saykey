//! Synthetic input: the paste shortcut and typing.

use std::time::Duration;

use super::{is_wayland, portal, x11};
use crate::types::PlatformError;

/// Waits up to `wait` for the user to let go of the modifiers; then releases any still down.
/// Wayland hides them, so there the wait is all that can be done.
pub fn release_modifiers(wait: Duration) {
    if is_wayland() {
        std::thread::sleep(wait.min(Duration::from_millis(150)));
    } else if let Err(e) = x11::input::release_modifiers(wait) {
        log::warn!("modifiers not released: {e}");
    }
}

pub fn send_paste() -> Result<(), PlatformError> {
    if is_wayland() {
        portal::remote::paste()
    } else {
        x11::input::paste()
    }
}

/// Types `text`, whatever the keyboard layout.
pub fn type_text(text: &str, _batch: usize) -> Result<(), PlatformError> {
    if text.is_empty() {
        return Ok(());
    }
    if is_wayland() {
        portal::remote::type_text(text)
    } else {
        x11::input::type_text(text)
    }
}
