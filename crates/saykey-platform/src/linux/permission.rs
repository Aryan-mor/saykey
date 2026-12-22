//! Leave to type into other apps: X11 never asks, Wayland desktops ask the user once.

use std::path::Path;

use super::{is_wayland, portal};
use crate::types::TypingPermission;

/// Remembers where the desktop's answer is kept, and uses an earlier one if there is any.
pub fn init(data_dir: &Path) {
    if is_wayland() {
        portal::remote::init(data_dir);
    }
}

pub fn typing() -> TypingPermission {
    if !is_wayland() {
        TypingPermission::NotNeeded
    } else if portal::remote::is_open() {
        TypingPermission::Granted
    } else {
        TypingPermission::Missing
    }
}

/// Shows the desktop's dialog; returns at once.
pub fn request_typing() {
    if is_wayland() {
        portal::remote::open_in_background();
    }
}
