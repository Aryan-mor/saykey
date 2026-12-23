//! The app's two windows: the settings/onboarding window (created on demand) and the HUD (created
//! once, never focused).

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::dictation::hud_surface::HudSurface;
use crate::events::NAVIGATE;

pub const MAIN: &str = "main";
pub const HUD: &str = "hud";

/// Logical px.
pub const HUD_SIZE: (f64, f64) = (480.0, 84.0);

/// Creates the hidden HUD window, which never takes the focus.
pub fn create_hud(app: &AppHandle) -> tauri::Result<HudSurface> {
    let window = WebviewWindowBuilder::new(app, HUD, WebviewUrl::App("hud.html".into()))
        .title("Sayra HUD")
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
    Ok(HudSurface::new(window))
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
        .title("Sayra")
        .inner_size(980.0, 700.0)
        .min_inner_size(820.0, 580.0)
        // On Windows the UI draws the title bar itself (`window-controls.tsx`).
        .decorations(!cfg!(windows))
        .center()
        .visible(true)
        .build();
    if let Err(e) = built {
        log::error!("opening the settings window failed: {e}");
    }
}
