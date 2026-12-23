//! System facts: languages, memory, power.

use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayoutList, HKL};

fn locale_base(lcid: u32) -> Option<String> {
    let mut buf = [0u16; 85];
    let n = unsafe { LCIDToLocaleName(lcid, Some(&mut buf), 0) };
    let n = usize::try_from(n).ok().filter(|&n| n > 1)?;
    let name = String::from_utf16_lossy(&buf[..n - 1]);
    name.split('-').next().map(str::to_ascii_lowercase)
}

/// Base language codes of the installed keyboard layouts (`fa`, `de`, ...), without duplicates.
pub fn keyboard_languages() -> Vec<String> {
    let n = unsafe { GetKeyboardLayoutList(None) };
    let mut layouts = vec![HKL::default(); usize::try_from(n).unwrap_or(0)];
    let got = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) };
    let mut langs: Vec<String> = Vec::new();
    for hkl in layouts.iter().take(usize::try_from(got).unwrap_or(0)) {
        let langid = (hkl.0 as usize & 0xFFFF) as u32;
        if let Some(l) = locale_base(langid)
            && !langs.contains(&l)
        {
            langs.push(l);
        }
    }
    langs
}

/// Base language code of the Windows display language.
pub fn ui_language() -> Option<String> {
    locale_base(u32::from(unsafe { GetUserDefaultUILanguage() }))
}

pub fn total_ram_bytes() -> u64 {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    if unsafe { GlobalMemoryStatusEx(&raw mut m) }.is_ok() {
        m.ullTotalPhys
    } else {
        0
    }
}

pub fn on_battery() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&raw mut s) }.is_ok() && s.ACLineStatus == 0
}
