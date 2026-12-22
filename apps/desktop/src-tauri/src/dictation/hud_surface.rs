//! The HUD's window on each system: shown and hidden from any thread, without taking the focus.

use saykey_platform::hud_window;
use tauri::WebviewWindow;

/// Distance between the HUD and the taskbar (or the top of the screen), px.
const MARGIN_PX: i32 = 16;

#[derive(Clone)]
pub struct HudSurface {
    window: WebviewWindow,
}

#[cfg(windows)]
impl HudSurface {
    fn raw(&self) -> isize {
        self.window.hwnd().map_or(0, |h| h.0 as isize)
    }

    pub fn show(&self, top: bool) {
        if let Err(e) = hud_window::show(self.raw(), top, MARGIN_PX) {
            log::warn!("showing the HUD failed: {e}");
        }
    }

    pub fn hide(&self) {
        hud_window::hide(self.raw());
    }
}

/// `AppKit` windows may only be touched on the main thread.
#[cfg(target_os = "macos")]
impl HudSurface {
    fn raw(&self) -> isize {
        self.window.ns_window().map_or(0, |w| w as isize)
    }

    fn on_main_thread(&self, work: impl FnOnce(isize) + Send + 'static) {
        let surface = self.clone();
        if let Err(e) = self.window.run_on_main_thread(move || work(surface.raw())) {
            log::warn!("the HUD was not updated: {e}");
        }
    }

    pub fn show(&self, top: bool) {
        self.on_main_thread(move |raw| {
            if let Err(e) = hud_window::show(raw, top, MARGIN_PX) {
                log::warn!("showing the HUD failed: {e}");
            }
        });
    }

    pub fn hide(&self) {
        self.on_main_thread(hud_window::hide);
    }
}

/// GTK has to show the window itself, or the web view does not draw.
#[cfg(target_os = "linux")]
impl HudSurface {
    /// The X11 window; 0 without `XWayland`, where the desktop places the HUD.
    fn raw(&self) -> isize {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        match self.window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Xlib(h)) => h.window as isize,
            Ok(RawWindowHandle::Xcb(h)) => h.window.get() as isize,
            _ => 0,
        }
    }

    fn place(&self, top: bool) -> tauri::Result<()> {
        let size = self.window.outer_size()?;
        let (x, y) = hud_window::position((size.width as i32, size.height as i32), top, MARGIN_PX);
        self.window.set_position(tauri::PhysicalPosition::new(x, y))
    }

    pub fn show(&self, top: bool) {
        if let Err(e) = self.place(top).and_then(|()| self.window.show()) {
            log::warn!("showing the HUD failed: {e}");
        }
    }

    pub fn hide(&self) {
        let _ = self.window.hide();
    }
}

impl HudSurface {
    /// Gives the (still hidden) window the HUD's behaviour; call it on the main thread.
    pub fn new(window: WebviewWindow) -> Self {
        let surface = Self { window };
        if let Err(e) = hud_window::make_hud(surface.raw()) {
            log::warn!("HUD styles not applied: {e}");
        }
        surface
    }
}
