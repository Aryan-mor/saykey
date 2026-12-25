//! The HUD's window on each system: shown and hidden from any thread, without taking the focus.

use sayra_platform::hud_window;
#[cfg(not(target_os = "linux"))]
use sayra_platform::types::PlatformError;
use tauri::WebviewWindow;

#[cfg(target_os = "linux")]
use crate::windows::HUD_SIZE;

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

    fn prepare(&self) -> Result<(), PlatformError> {
        self.set_low_memory(true);
        hud_window::make_hud(self.raw())
    }

    fn set_low_memory(&self, low: bool) {
        let queued = self.window.with_webview(move |webview| {
            if let Err(e) = hud_window::set_low_memory(&webview.controller(), low) {
                log::warn!("the HUD's memory level was not changed: {e}");
            }
        });
        if let Err(e) = queued {
            log::warn!("the HUD's memory level was not changed: {e}");
        }
    }

    pub fn show(&self, top: bool) {
        self.set_low_memory(false);
        if let Err(e) = hud_window::show(self.raw(), top, MARGIN_PX) {
            log::warn!("showing the HUD failed: {e}");
        }
    }

    pub fn hide(&self) {
        hud_window::hide(self.raw());
        self.set_low_memory(true);
    }
}

/// `AppKit` windows may only be touched on the main thread.
#[cfg(target_os = "macos")]
impl HudSurface {
    fn raw(&self) -> isize {
        self.window.ns_window().map_or(0, |w| w as isize)
    }

    fn prepare(&self) -> Result<(), PlatformError> {
        hud_window::make_hud(self.raw())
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
    /// Creates the still hidden window for real, so that it can be sized and kept from the window
    /// manager: unmanaged windows are placed exactly, stay out of every list and never get the focus.
    fn prepare(&self) -> tauri::Result<()> {
        use gtk::prelude::WidgetExt as _;
        let window = self.window.gtk_window()?;
        window.set_size_request(HUD_SIZE.0 as i32, HUD_SIZE.1 as i32);
        window.realize();
        match window.window() {
            Some(surface) => surface.set_override_redirect(true),
            None => log::warn!("the HUD has no window to style"),
        }
        Ok(())
    }

    fn place(&self, top: bool) -> tauri::Result<()> {
        // The window's own size is wrong until it has been on screen.
        let size = tauri::LogicalSize::<f64>::from(HUD_SIZE).to_physical::<i32>(self.window.scale_factor()?);
        let (x, y) = hud_window::position((size.width, size.height), top, MARGIN_PX);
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
        if let Err(e) = surface.prepare() {
            log::warn!("HUD styles not applied: {e}");
        }
        surface
    }
}
