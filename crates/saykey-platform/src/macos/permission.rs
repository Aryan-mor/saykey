//! The Accessibility permission, which covers both seeing the hotkey and typing.

use std::path::Path;

use objc2_application_services::{
    AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt,
};
use objc2_core_foundation::{CFBoolean, CFDictionary};

use crate::types::TypingPermission;

/// macOS keeps the answer itself.
pub fn init(_data_dir: &Path) {}

pub(super) fn is_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub fn typing() -> TypingPermission {
    if is_trusted() {
        TypingPermission::Granted
    } else {
        TypingPermission::Missing
    }
}

/// Shows the system's dialog, which leads to the right page of System Settings; returns at once.
pub fn request_typing() {
    let ask = CFBoolean::new(true);
    let options = CFDictionary::from_slices(&[unsafe { kAXTrustedCheckOptionPrompt }], &[ask]);
    unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) };
}
