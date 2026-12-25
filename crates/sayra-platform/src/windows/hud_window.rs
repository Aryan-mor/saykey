//! Makes a window a HUD: on top, out of the taskbar and Alt+Tab, and never activated, even when clicked.

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    ICoreWebView2_19, ICoreWebView2Controller,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, GetWindowRect, HWND_TOPMOST, MA_NOACTIVATE, SW_HIDE, SWP_NOACTIVATE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, ShowWindow, WM_MOUSEACTIVATE,
    WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};
use windows::core::Interface as _;

use super::{focus, hwnd};
use crate::types::PlatformError;

unsafe extern "system" fn no_activate(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if msg == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

/// Applies the HUD styles to a window (once, after it is created).
pub fn make_hud(raw: isize) -> Result<(), PlatformError> {
    let h = hwnd(raw);
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let wanted = (ex | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0) as isize)
            & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(h, GWL_EXSTYLE, wanted);
        if !SetWindowSubclass(h, Some(no_activate), 1, 0).as_bool() {
            return Err(PlatformError::Os("SetWindowSubclass failed".into()));
        }
    }
    Ok(())
}

fn size(raw: isize) -> (i32, i32) {
    let mut r = RECT::default();
    let _ = unsafe { GetWindowRect(hwnd(raw), &raw mut r) };
    (r.right - r.left, r.bottom - r.top)
}

/// Where the HUD goes: centred on the work area of the foreground window's monitor, `margin` px from the
/// bottom (above the taskbar) or the top.
fn position(raw: isize, top: bool, margin: i32) -> (i32, i32) {
    focus::work_area(None).place(size(raw), top, margin)
}

/// Shows the HUD at its position without activating it.
pub fn show(raw: isize, top: bool, margin: i32) -> Result<(), PlatformError> {
    let (x, y) = position(raw, top, margin);
    unsafe {
        SetWindowPos(
            hwnd(raw),
            Some(HWND_TOPMOST),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )
    }
    .map_err(|e| super::os_err(&e))
}

pub fn hide(raw: isize) {
    let _ = unsafe { ShowWindow(hwnd(raw), SW_HIDE) };
}

/// Asks the HUD's web view to give memory back while it is hidden; its scripts keep running.
pub fn set_low_memory(controller: &ICoreWebView2Controller, low: bool) -> Result<(), PlatformError> {
    let level = if low {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    unsafe {
        controller
            .CoreWebView2()
            .and_then(|view| view.cast::<ICoreWebView2_19>())
            .and_then(|view| view.SetMemoryUsageTargetLevel(level))
    }
    .map_err(|e| super::os_err(&e))
}
