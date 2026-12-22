//! Makes a window a HUD: on top, out of the taskbar and Alt+Tab, and never activated, even when clicked.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, GetWindowRect, HWND_TOPMOST, MA_NOACTIVATE, SW_HIDE, SWP_NOACTIVATE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, ShowWindow, WM_MOUSEACTIVATE,
    WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

use super::{focus, hwnd};
use crate::types::{PlatformError, Rect};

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
pub fn position(raw: isize, top: bool, margin: i32) -> (i32, i32) {
    let area: Rect = focus::work_area(None);
    let (width, height) = size(raw);
    let x = area.left + (area.right - area.left - width) / 2;
    let y = if top {
        area.top + margin
    } else {
        area.bottom - height - margin
    };
    (x, y)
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
