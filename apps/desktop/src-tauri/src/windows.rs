//! The app's two windows: the settings/onboarding window (created on demand) and the HUD (created
//! once, never focused).

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::events::NAVIGATE;

pub const MAIN: &str = "main";
pub const HUD: &str = "hud";

const HUD_SIZE: (f64, f64) = (480.0, 84.0);

/// Creates the hidden HUD window and gives it non-activating styles; returns its handle.
pub fn create_hud(app: &AppHandle) -> tauri::Result<isize> {
    let window = WebviewWindowBuilder::new(app, HUD, WebviewUrl::App("hud.html".into()))
        .title("Saykey HUD")
        .inner_size(HUD_SIZE.0, HUD_SIZE.1)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()?;
    let raw = hud_handle(&window);
    if let Err(e) = saykey_platform::hud_window::make_hud(raw) {
        log::warn!("HUD styles not applied: {e}");
    }
    Ok(raw)
}

#[cfg(windows)]
fn hud_handle(window: &tauri::WebviewWindow) -> isize {
    window.hwnd().map_or(0, |h| h.0 as isize)
}

#[cfg(not(windows))]
fn hud_handle(_window: &tauri::WebviewWindow) -> isize {
    0
}

/// Shows the settings window at `route` (e.g. `settings/languages`, `onboarding`).
pub fn open_main(app: &AppHandle, route: Option<&str>) {
    let route = route.unwrap_or("settings/general");
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.emit(NAVIGATE, route);
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let url = WebviewUrl::App(format!("index.html#/{route}").into());
    let built = WebviewWindowBuilder::new(app, MAIN, url)
        .title("Saykey")
        .inner_size(980.0, 700.0)
        .min_inner_size(820.0, 580.0)
        .center()
        .visible(true)
        .build();
    if let Err(e) = built {
        log::error!("opening the settings window failed: {e}");
    }
}
