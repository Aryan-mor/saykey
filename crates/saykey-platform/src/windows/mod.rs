//! Win32 implementation.

pub mod clipboard;
pub mod focus;
pub mod hook;
pub mod hud_window;
pub mod inject;
mod mouse_hook;
pub mod permission;
pub mod system;
pub mod uipi;

use windows::Win32::Foundation::HWND;

fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut core::ffi::c_void)
}

fn os_err(e: &windows::core::Error) -> crate::types::PlatformError {
    crate::types::PlatformError::Os(e.message())
}
