//! The tray icon: status at a glance (icon dot and tooltip) and the everyday actions.

use std::sync::Arc;
use std::time::Duration;

use sayra_core::sync::lock;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::dictation::insert;
use crate::events::AppStatus;
use crate::state::AppState;
use crate::updates::{self, UpdateStatus, Updates};
use crate::windows::open_main;
use crate::{commands, settings_sync};

const TRAY_ID: &str = "main";
const RELEASES_URL: &str = "https://github.com/Aryan-mor/sayra/releases";

fn status_label(status: AppStatus) -> &'static str {
    match status {
        AppStatus::Ready => "Ready. Hold the hotkey to dictate",
        AppStatus::Recording => "Listening…",
        AppStatus::Downloading => "Downloading models…",
        AppStatus::NeedsModels => "Setup needed. Open Settings",
        AppStatus::Paused => "Hotkey paused",
    }
}

/// The status dot drawn on the icon: `None` keeps the plain icon.
fn status_color(status: AppStatus) -> Option<[u8; 3]> {
    match status {
        AppStatus::Ready => None,
        AppStatus::Recording => Some([239, 68, 68]),
        AppStatus::Downloading => Some([59, 130, 246]),
        AppStatus::NeedsModels => Some([245, 158, 11]),
        AppStatus::Paused => Some([148, 163, 184]),
    }
}

/// The base icon with a filled dot in its lower-right corner.
fn icon_with_dot(base: &Image<'_>, color: [u8; 3]) -> Image<'static> {
    let (w, h) = (base.width(), base.height());
    let mut rgba = base.rgba().to_vec();
    let r = w.min(h) as f32 * 0.24;
    let (cx, cy) = (w as f32 - r - 0.5, h as f32 - r - 0.5);
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            let idx = ((y * w + x) * 4) as usize;
            if d <= r {
                rgba[idx..idx + 4].copy_from_slice(&[color[0], color[1], color[2], 255]);
            } else if d <= r + 1.5 {
                rgba[idx + 3] = 0;
            }
        }
    }
    Image::new_owned(rgba, w, h)
}

fn item(app: &AppHandle, id: &str, text: &str, enabled: bool) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, text, enabled, None::<&str>)
}

fn check(app: &AppHandle, id: &str, text: &str, checked: bool) -> tauri::Result<CheckMenuItem<Wry>> {
    CheckMenuItem::with_id(app, id, text, true, checked, None::<&str>)
}

fn language_menu(state: &AppState) -> tauri::Result<Submenu<Wry>> {
    let app = &state.app;
    let settings = state.settings();
    let pinned = settings.languages.pinned.as_deref();
    let mut items = vec![check(app, "lang:", "Auto-detect", pinned.is_none())?];
    for code in &settings.languages.selected {
        let name = state
            .catalog
            .language(code)
            .map_or(code.as_str(), |l| l.name.as_str());
        items.push(check(
            app,
            &format!("lang:{code}"),
            name,
            pinned == Some(code.as_str()),
        )?);
    }
    let refs: Vec<&dyn IsMenuItem<Wry>> = items.iter().map(|i| i as &dyn IsMenuItem<Wry>).collect();
    Submenu::with_id_and_items(app, "language", "Default language", true, &refs)
}

fn microphone_menu(state: &AppState) -> tauri::Result<Submenu<Wry>> {
    let app = &state.app;
    let current = state.settings().microphone.device_id;
    let mut items = vec![check(app, "mic:", "System default", current.is_none())?];
    for d in lock(&state.devices).iter() {
        items.push(check(
            app,
            &format!("mic:{}", d.id),
            &d.name,
            current.as_deref() == Some(d.id.as_str()),
        )?);
    }
    let refs: Vec<&dyn IsMenuItem<Wry>> = items.iter().map(|i| i as &dyn IsMenuItem<Wry>).collect();
    Submenu::with_id_and_items(app, "microphone", "Microphone", true, &refs)
}

fn update_status(app: &AppHandle) -> UpdateStatus {
    app.try_state::<Updates>().map(|u| u.status()).unwrap_or_default()
}

fn update_label(app: &AppHandle) -> String {
    match update_status(app) {
        UpdateStatus::Ready { version, .. } => format!("Restart to update to {version}"),
        UpdateStatus::Available { version } => format!("Download Sayra {version}…"),
        _ => "Check for updates…".into(),
    }
}

/// The tray's update item: install what is ready, or show the About page while looking.
fn on_updates(app: &AppHandle) {
    let app = app.clone();
    match update_status(&app) {
        UpdateStatus::Ready { .. } => {
            std::thread::spawn(move || {
                if updates::install(&app).is_err() {
                    open_main(&app, Some("settings/about"));
                }
            });
        }
        UpdateStatus::Available { .. } => commands::open_external(&app, RELEASES_URL),
        _ => {
            open_main(&app, Some("settings/about"));
            tauri::async_runtime::spawn(updates::check(app));
        }
    }
}

fn build_menu(state: &AppState) -> tauri::Result<Menu<Wry>> {
    let app = &state.app;
    let has_last = lock(&state.last).is_some();
    let paused = state.settings().hotkey.paused;
    let sep = || PredefinedMenuItem::separator(app);
    Menu::with_items(
        app,
        &[
            &item(app, "status", status_label(state.status()), false)?,
            &sep()?,
            &language_menu(state)?,
            &microphone_menu(state)?,
            &sep()?,
            &item(app, "paste_last", "Paste last transcript", has_last)?,
            &item(app, "copy_last", "Copy last transcript", has_last)?,
            &sep()?,
            &item(app, "history", "History…", true)?,
            &item(app, "settings", "Settings…", true)?,
            &check(app, "pause", "Pause hotkey", paused)?,
            &item(app, "updates", &update_label(app), true)?,
            &sep()?,
            &item(app, "quit", "Quit Sayra", true)?,
        ],
    )
}

fn on_menu(app: &AppHandle, event: &MenuEvent) {
    let Some(state) = app.try_state::<Arc<AppState>>() else {
        return;
    };
    let state = Arc::clone(&state);
    let id = event.id().as_ref();
    if let Some(lang) = id.strip_prefix("lang:") {
        crate::hotkey::choose_language(&state, None, (!lang.is_empty()).then(|| lang.to_string()));
        return;
    }
    if let Some(device) = id.strip_prefix("mic:") {
        let mut next = state.settings();
        next.microphone.device_id = (!device.is_empty()).then(|| device.to_string());
        let _ = settings_sync::apply(&state, next);
        return;
    }
    match id {
        "paste_last" => paste_last_later(&state),
        "copy_last" => {
            let _ = commands::copy_last_text(&state);
        }
        "history" => open_main(app, Some("settings/history")),
        "settings" => open_main(app, None),
        "pause" => {
            let mut next = state.settings();
            next.hotkey.paused = !next.hotkey.paused;
            let _ = settings_sync::apply(&state, next);
        }
        "updates" => on_updates(app),
        "quit" => app.exit(0),
        _ => {}
    }
}

/// Pastes after the menu has closed and focus is back in the previous app.
fn paste_last_later(state: &Arc<AppState>) {
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        let text = lock(&state.last).as_ref().map(|l| l.text.clone());
        if let Some(text) = text {
            insert::deliver(&state, &text);
        }
    });
}

fn on_icon(app: &AppHandle, event: &TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        open_main(app, None);
    }
}

/// Creates the tray icon.
pub fn create(state: &AppState) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Sayra")
        .menu(&build_menu(state)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| on_menu(app, &event))
        .on_tray_icon_event(|tray, event| on_icon(tray.app_handle(), &event));
    if let Some(icon) = state.app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(&state.app)?;
    Ok(())
}

/// Updates the icon, tooltip and menu (status, settings, devices or the last transcript changed).
pub fn refresh(state: &Arc<AppState>) {
    let state = Arc::clone(state);
    let app = state.app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = state.app.tray_by_id(TRAY_ID) else {
            return;
        };
        let status = state.status();
        let _ = tray.set_tooltip(Some(format!("Sayra: {}", status_label(status))));
        if let Some(base) = state.app.default_window_icon() {
            let icon =
                status_color(status).map_or_else(|| base.clone().to_owned(), |c| icon_with_dot(base, c));
            let _ = tray.set_icon(Some(icon));
        }
        if let Ok(menu) = build_menu(&state) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}
