//! Start-up data, settings, windows and links.

use std::sync::atomic::Ordering;

use saykey_core::catalog::manifest::Catalog;
use saykey_core::catalog::select::Plan;
use saykey_core::dictation::hud::HudEvent;
use saykey_core::settings::limits;
use saykey_core::settings::schema::Settings;
use saykey_core::store::model_store::ArtifactStatus;
use saykey_core::sync::lock;
use saykey_platform::types::TypingPermission;
use saykey_platform::{hook, permission, system};
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;
use ts_rs::TS;

use super::{AppStateArg, fail};
use crate::dictation::Control;
use crate::events::AppStatus;
use crate::settings_sync;
use crate::state::AppState;
use crate::windows::open_main;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// Links the app may open in the browser.
const ALLOWED_URL_PREFIXES: [&str; 3] = [
    "https://github.com/Aryan-mor/saykey",
    "https://huggingface.co/TelegramMessenger/TinyASR",
    "https://www.gnu.org/licenses/",
];

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppInfo {
    pub version: String,
    pub commit: String,
    pub repository: String,
    pub data_dir: String,
    pub models_dir: String,
    pub logs_dir: String,
}

/// The operating system, for its names of keys and settings.
#[derive(Clone, Copy, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Os {
    Windows,
    Macos,
    Linux,
}

impl Os {
    const CURRENT: Self = if cfg!(windows) {
        Self::Windows
    } else if cfg!(target_os = "macos") {
        Self::Macos
    } else {
        Self::Linux
    };
}

/// Whether the hotkey and typing work, on systems that ask the user first.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InputStatus {
    /// The user still has to allow Saykey to type into other apps.
    pub typing_missing: bool,
    /// The desktop's words for the shortcut it watches.
    pub shortcut_label: Option<String>,
    pub shortcut_error: Option<String>,
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SystemHints {
    pub os: Os,
    /// The system asks the user before an app may type into others.
    pub asks_for_typing: bool,
    /// The desktop chooses and watches the hotkey (Wayland), not Saykey.
    pub desktop_shortcut: bool,
    pub mouse_chord: bool,
    /// Languages suggested from the keyboard layouts and the display language.
    pub suggested: Vec<String>,
    #[ts(type = "number")]
    pub ram_bytes: u64,
    pub cpu_threads: u32,
}

/// An inclusive range for a settings control.
#[derive(Clone, Copy, Debug, Serialize, TS)]
#[ts(export)]
pub struct Range {
    pub min: f32,
    pub max: f32,
}

impl Range {
    fn of<T: Copy + Into<f64>>(r: &std::ops::RangeInclusive<T>) -> Self {
        Self {
            min: (*r.start()).into() as f32,
            max: (*r.end()).into() as f32,
        }
    }
}

/// The limits the settings UI enforces, from the one place they are defined.
#[derive(Clone, Copy, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UiLimits {
    pub hold_threshold_ms: Range,
    pub eou_silence_ms: Range,
    pub lid_confidence: Range,
    pub restore_delay_ms: Range,
    pub threads: Range,
    pub beam: Range,
    pub max_languages: u32,
    pub dictionary_max_entries: u32,
    pub dictionary_field_max_chars: u32,
    pub app_rules_max: u32,
    pub voice_phrases_max: u32,
    pub voice_phrase_max_chars: u32,
    pub history_page_max: u32,
    pub max_utterance_secs: u32,
    #[ts(type = "number")]
    pub keep_all_min_ram_bytes: u64,
}

fn ui_limits() -> UiLimits {
    UiLimits {
        hold_threshold_ms: Range::of(&limits::HOLD_THRESHOLD_MS),
        eou_silence_ms: Range::of(&limits::EOU_SILENCE_MS),
        lid_confidence: Range::of(&limits::LID_CONFIDENCE),
        restore_delay_ms: Range::of(&limits::CLIPBOARD_RESTORE_DELAY_MS),
        threads: Range::of(&limits::THREADS),
        beam: Range::of(&limits::BEAM),
        max_languages: limits::MAX_LANGUAGES as u32,
        dictionary_max_entries: limits::DICTIONARY_MAX_ENTRIES as u32,
        dictionary_field_max_chars: limits::DICTIONARY_FIELD_MAX_CHARS as u32,
        app_rules_max: limits::APP_RULES_MAX as u32,
        voice_phrases_max: limits::VOICE_PHRASES_MAX as u32,
        voice_phrase_max_chars: limits::VOICE_PHRASE_MAX_CHARS as u32,
        history_page_max: limits::HISTORY_PAGE_MAX,
        max_utterance_secs: limits::MAX_UTTERANCE_SECS,
        keep_all_min_ram_bytes: limits::KEEP_ALL_MIN_RAM_GIB * 1024 * 1024 * 1024,
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Bootstrap {
    pub settings: Settings,
    pub catalog: Catalog,
    pub plan: Plan,
    pub statuses: Vec<ArtifactStatus>,
    pub status: AppStatus,
    pub app: AppInfo,
    pub system: SystemHints,
    pub limits: UiLimits,
    pub autostart: bool,
}

/// Catalog languages a pack covers, from the OS's keyboard layouts and display language.
fn suggested_languages(catalog: &Catalog) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let sources = system::keyboard_languages()
        .into_iter()
        .chain(system::ui_language());
    for tag in sources {
        let base = tag.split(['-', '_']).next().unwrap_or_default().to_lowercase();
        let code = catalog.canonical_lang(&base).to_string();
        let covered = catalog.asr_packs().any(|a| a.covers(&code));
        if covered && !out.contains(&code) {
            out.push(code);
        }
    }
    if out.is_empty() {
        out.push("en".into());
    }
    out
}

fn app_info(state: &AppState) -> AppInfo {
    let path = |p: &std::path::Path| p.display().to_string();
    AppInfo {
        version: env!("CARGO_PKG_VERSION").into(),
        commit: env!("SAYKEY_COMMIT").into(),
        repository: REPOSITORY.into(),
        data_dir: path(&state.paths.data),
        models_dir: path(&state.paths.models),
        logs_dir: path(&state.paths.logs),
    }
}

#[tauri::command(async)]
pub fn get_bootstrap(state: AppStateArg<'_>) -> Bootstrap {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
    Bootstrap {
        settings: state.settings(),
        catalog: state.catalog.clone(),
        plan: state.plan(),
        statuses: state.store.statuses(),
        status: state.status(),
        app: app_info(&state),
        system: SystemHints {
            os: Os::CURRENT,
            asks_for_typing: permission::typing() != TypingPermission::NotNeeded,
            desktop_shortcut: hook::desktop_shortcut().is_some(),
            mouse_chord: hook::SUPPORTS_MOUSE_CHORD,
            suggested: suggested_languages(state.catalog),
            ram_bytes: system::total_ram_bytes(),
            cpu_threads: threads,
        },
        limits: ui_limits(),
        autostart: state.app.autolaunch().is_enabled().unwrap_or(false),
    }
}

#[tauri::command(async)]
pub fn save_settings(state: AppStateArg<'_>, settings: Settings) -> Result<Settings, String> {
    settings_sync::apply(&state, settings)
}

#[tauri::command]
pub fn open_settings(app: AppHandle, route: Option<String>) {
    open_main(&app, route.as_deref());
}

/// Opens an allowed link in the default browser.
pub fn open_external(app: &AppHandle, url: &str) {
    if !ALLOWED_URL_PREFIXES.iter().any(|p| url.starts_with(p)) {
        log::warn!("refused to open {url}");
        return;
    }
    if let Err(e) = app.opener().open_url(url, None::<&str>) {
        log::warn!("opening {url} failed: {e}");
    }
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) {
    open_external(&app, &url);
}

#[tauri::command]
pub fn open_logs(app: AppHandle, state: AppStateArg<'_>) -> Result<(), String> {
    std::fs::create_dir_all(&state.paths.logs).map_err(fail)?;
    app.opener()
        .open_path(state.paths.logs.display().to_string(), None::<&str>)
        .map_err(fail)
}

#[tauri::command]
pub fn open_models_dir(app: AppHandle, state: AppStateArg<'_>) -> Result<(), String> {
    std::fs::create_dir_all(&state.paths.models).map_err(fail)?;
    app.opener()
        .open_path(state.paths.models.display().to_string(), None::<&str>)
        .map_err(fail)
}

/// The onboarding "try it" box is open: text goes there instead of being pasted.
#[tauri::command]
pub fn set_practice(state: AppStateArg<'_>, active: bool) {
    state.practice.store(active, Ordering::Relaxed);
}

/// The HUD's ✕ button.
#[tauri::command]
pub fn hud_cancel(state: AppStateArg<'_>) {
    if !state.dictation.send(Control::Cancel) {
        state.hud.emit(HudEvent::Hidden);
    }
    lock(&state.machine).reset();
}

/// The HUD's language chip: auto-detect, then each language, remembered for the app dictated into.
#[tauri::command]
pub fn cycle_language(state: AppStateArg<'_>) {
    crate::hotkey::cycle_language(&state);
}

#[tauri::command(async)]
pub fn input_status() -> InputStatus {
    let shortcut = hook::desktop_shortcut().unwrap_or_default();
    InputStatus {
        typing_missing: permission::typing() == TypingPermission::Missing,
        shortcut_label: shortcut.label,
        shortcut_error: shortcut.error,
    }
}

/// Has the system ask the user to let Saykey type into other apps.
#[tauri::command]
pub fn request_typing() {
    permission::request_typing();
}

/// Starts recording a new hotkey; the next chord is reported as a `hotkey://recorded` event.
#[tauri::command]
pub fn record_hotkey_start(state: AppStateArg<'_>) {
    *lock(&state.recorder) = Some(saykey_core::hotkey::recorder::ChordRecorder::new());
}

#[tauri::command]
pub fn record_hotkey_cancel(state: AppStateArg<'_>) {
    *lock(&state.recorder) = None;
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

#[cfg(test)]
mod tests {
    use saykey_core::settings::schema::Settings;

    use super::ui_limits;

    /// Writes the defaults the browser preview (mock backend) starts from, so they live only in Rust.
    #[test]
    fn export_ui_fixtures() {
        let Some(dir) = std::env::var_os("TS_RS_EXPORT_DIR") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        let write = |name: &str, json: String| {
            std::fs::write(dir.join(name), json + "\n").expect("fixture written");
        };
        write(
            "default-settings.json",
            serde_json::to_string_pretty(&Settings::default()).expect("json"),
        );
        write(
            "ui-limits.json",
            serde_json::to_string_pretty(&ui_limits()).expect("json"),
        );
    }
}
