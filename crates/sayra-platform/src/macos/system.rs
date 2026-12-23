//! System facts: languages, memory, power.

use objc2_foundation::{NSLocale, NSProcessInfo};

/// Base codes of the languages the user reads, in their order. The keyboard layouts can only be
/// listed on the main thread, and the two rarely differ.
pub fn keyboard_languages() -> Vec<String> {
    let mut langs: Vec<String> = Vec::new();
    for locale in &NSLocale::preferredLanguages() {
        let locale = locale.to_string();
        let base = locale.split('-').next().unwrap_or_default().to_ascii_lowercase();
        if !base.is_empty() && !langs.contains(&base) {
            langs.push(base);
        }
    }
    langs
}

/// Base language code of the system's language.
pub fn ui_language() -> Option<String> {
    keyboard_languages().into_iter().next()
}

pub fn total_ram_bytes() -> u64 {
    NSProcessInfo::processInfo().physicalMemory()
}

/// Whether to spare the battery: macOS says so itself with Low Power Mode.
pub fn on_battery() -> bool {
    NSProcessInfo::processInfo().isLowPowerModeEnabled()
}
