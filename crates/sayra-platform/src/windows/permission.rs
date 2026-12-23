//! Windows lets every app type into others of its own level.

use std::path::Path;

use crate::types::TypingPermission;

pub fn init(_data_dir: &Path) {}

pub fn typing() -> TypingPermission {
    TypingPermission::NotNeeded
}

pub fn request_typing() {}
