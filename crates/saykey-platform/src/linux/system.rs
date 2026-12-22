//! System facts: languages, memory, power.

use std::fs::read_to_string;
use std::path::Path;

use super::x11;

/// Keyboard layouts are named after countries; these are the ones whose language has another code.
const LAYOUT_LANGUAGES: [(&str, &str); 24] = [
    ("us", "en"),
    ("gb", "en"),
    ("au", "en"),
    ("ir", "fa"),
    ("at", "de"),
    ("ch", "de"),
    ("latam", "es"),
    ("br", "pt"),
    ("be", "nl"),
    ("cz", "cs"),
    ("dk", "da"),
    ("ee", "et"),
    ("gr", "el"),
    ("il", "he"),
    ("in", "hi"),
    ("jp", "ja"),
    ("kr", "ko"),
    ("cn", "zh"),
    ("ara", "ar"),
    ("rs", "sr"),
    ("se", "sv"),
    ("si", "sl"),
    ("ua", "uk"),
    ("vn", "vi"),
];

fn language_of(layout: &str) -> String {
    LAYOUT_LANGUAGES
        .iter()
        .find(|(name, _)| *name == layout)
        .map_or(layout, |(_, lang)| lang)
        .to_string()
}

/// Base language codes of the keyboard layouts in use, without duplicates.
pub fn keyboard_languages() -> Vec<String> {
    let mut langs: Vec<String> = Vec::new();
    for layout in x11::keyboard_layouts() {
        let lang = language_of(&layout);
        if !langs.contains(&lang) {
            langs.push(lang);
        }
    }
    langs
}

fn base_language(locale: &str) -> Option<String> {
    let base = locale.split(['_', '-', '.', '@']).next()?;
    (base.len() >= 2 && base != "POSIX").then(|| base.to_ascii_lowercase())
}

/// Base language code of the desktop's language.
pub fn ui_language() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|v| !v.is_empty())
        .and_then(|v| base_language(&v))
}

fn memory_total(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|l| l.strip_prefix("MemTotal:"))?;
    let kib: u64 = line.split_whitespace().next()?.parse().ok()?;
    Some(kib * 1024)
}

pub fn total_ram_bytes() -> u64 {
    read_to_string("/proc/meminfo")
        .ok()
        .and_then(|m| memory_total(&m))
        .unwrap_or(0)
}

fn is_discharging(supply: &Path) -> bool {
    let is = |file: &str, value: &str| read_to_string(supply.join(file)).is_ok_and(|v| v.trim() == value);
    // Wireless mice and headsets report batteries too, with the scope "Device".
    is("type", "Battery") && is("status", "Discharging") && !is("scope", "Device")
}

pub fn on_battery() -> bool {
    std::fs::read_dir("/sys/class/power_supply")
        .is_ok_and(|entries| entries.flatten().any(|e| is_discharging(&e.path())))
}

#[cfg(test)]
mod tests {
    use super::{base_language, language_of, memory_total};

    #[test]
    fn layouts_and_locales_become_language_codes() {
        assert_eq!(language_of("ir"), "fa");
        assert_eq!(language_of("de"), "de");
        assert_eq!(base_language("de_DE.UTF-8").as_deref(), Some("de"));
        assert_eq!(base_language("C.UTF-8"), None);
    }

    #[test]
    fn reads_the_memory_size() {
        assert_eq!(memory_total("MemTotal:       2 kB\nMemFree: 1 kB\n"), Some(2048));
        assert_eq!(memory_total(""), None);
    }
}
