//! Updates from GitHub Releases: found and downloaded in the background, then installed when
//! Sayra is not being used.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sayra_core::sync::lock;
use serde::Serialize;
use tauri::utils::config::BundleType;
use tauri::utils::platform::bundle_type;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use ts_rs::TS;

use crate::events::UPDATE_STATUS;
use crate::state::AppState;
use crate::windows::MAIN;

const FIRST_CHECK_AFTER: Duration = Duration::from_secs(30);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
const TICK: Duration = Duration::from_secs(60);
/// Left behind by a background install, so the new version starts without opening a window.
const QUIET_MARKER: &str = "relaunch-quietly";

/// Where the updater stands, for the tray and the About page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Downloading {
        version: String,
    },
    /// Downloaded; `automatic`: this kind of install may replace itself unasked.
    Ready {
        version: String,
        automatic: bool,
    },
    /// This kind of install cannot replace itself; the user downloads the new one.
    Available {
        version: String,
    },
    Failed {
        message: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InstallKind {
    Automatic,
    /// macOS may ask for typing access again after an update, so the user picks the moment.
    OnRequest,
    /// Linux packages belong to the system's package manager and need the root password.
    Manual,
}

fn install_kind() -> InstallKind {
    if cfg!(windows) {
        InstallKind::Automatic
    } else if cfg!(target_os = "macos") {
        InstallKind::OnRequest
    } else if bundle_type() == Some(BundleType::AppImage) {
        // Not `$APPIMAGE`: a package install started from another AppImage inherits it.
        InstallKind::Automatic
    } else {
        InstallKind::Manual
    }
}

/// The updater's state, managed by Tauri.
#[derive(Default)]
pub struct Updates {
    status: Mutex<UpdateStatus>,
    downloaded: Mutex<Option<(Update, Vec<u8>)>>,
    checking: AtomicBool,
    /// A failed unasked install is not retried every minute; the button still works.
    automatic_failed: AtomicBool,
}

impl Updates {
    pub fn status(&self) -> UpdateStatus {
        lock(&self.status).clone()
    }
}

fn set_status(app: &AppHandle, status: UpdateStatus) {
    let updates = app.state::<Updates>();
    lock(&updates.status).clone_from(&status);
    let _ = app.emit(UPDATE_STATUS, status);
    if let Some(state) = app.try_state::<Arc<AppState>>() {
        crate::tray::refresh(&state);
    }
}

fn downloaded_version(updates: &Updates) -> Option<String> {
    lock(&updates.downloaded)
        .as_ref()
        .map(|(update, _)| update.version.clone())
}

fn checks_enabled(app: &AppHandle) -> bool {
    app.try_state::<Arc<AppState>>()
        .is_some_and(|state| state.settings().privacy.update_checks)
}

async fn find_and_download(app: &AppHandle) -> Result<UpdateStatus, tauri_plugin_updater::Error> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(UpdateStatus::UpToDate);
    };
    let version = update.version.clone();
    let kind = install_kind();
    if kind == InstallKind::Manual {
        return Ok(UpdateStatus::Available { version });
    }
    let updates = app.state::<Updates>();
    if downloaded_version(&updates).as_ref() != Some(&version) {
        set_status(
            app,
            UpdateStatus::Downloading {
                version: version.clone(),
            },
        );
        let bytes = update.download(|_, _| {}, || {}).await?;
        *lock(&updates.downloaded) = Some((update, bytes));
    }
    Ok(UpdateStatus::Ready {
        version,
        automatic: kind == InstallKind::Automatic,
    })
}

/// Looks for a newer release and downloads it; does nothing while a check is already running.
pub async fn check(app: AppHandle) {
    if app.state::<Updates>().checking.swap(true, Ordering::SeqCst) {
        return;
    }
    let before = app.state::<Updates>().status();
    set_status(&app, UpdateStatus::Checking);
    let next = find_and_download(&app).await.unwrap_or_else(|e| {
        log::warn!("update check failed: {e}");
        // A downloaded update stays installable when a later check cannot reach GitHub.
        match before {
            UpdateStatus::Ready { .. } => before,
            _ => UpdateStatus::Failed {
                message: e.to_string(),
            },
        }
    });
    set_status(&app, next);
    app.state::<Updates>().checking.store(false, Ordering::SeqCst);
}

fn in_use(state: &AppState) -> bool {
    state.dictation.is_active()
        || state.is_installing()
        || state.practice_active()
        || lock(&state.mic_test).is_some()
        || lock(&state.recorder).is_some()
}

fn window_open(app: &AppHandle) -> bool {
    app.get_webview_window(MAIN)
        .is_some_and(|w| w.is_visible().unwrap_or(false))
}

fn quiet_marker(state: &AppState) -> PathBuf {
    state.paths.data.join(QUIET_MARKER)
}

/// True once after a background install.
pub fn take_quiet_relaunch(state: &AppState) -> bool {
    std::fs::remove_file(quiet_marker(state)).is_ok()
}

/// Installs the downloaded update and restarts. On Windows the installer ends this process.
pub fn install(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<Arc<AppState>>();
    if in_use(&state) {
        return Err("Sayra is busy. Try again in a moment.".into());
    }
    let updates = app.state::<Updates>();
    let downloaded = lock(&updates.downloaded);
    let Some((update, bytes)) = downloaded.as_ref() else {
        return Err("No update has been downloaded.".into());
    };
    if !window_open(app)
        && let Err(e) = std::fs::write(quiet_marker(&state), [])
    {
        log::warn!("the update will open the window: {e}");
    }
    if let Err(e) = update.install(bytes) {
        take_quiet_relaunch(&state);
        log::error!("installing the update failed: {e}");
        return Err(format!("Installing the update failed: {e}"));
    }
    app.restart()
}

fn installs_by_itself(app: &AppHandle) -> bool {
    let updates = app.state::<Updates>();
    matches!(updates.status(), UpdateStatus::Ready { automatic: true, .. })
        && !updates.automatic_failed.load(Ordering::Relaxed)
        && !window_open(app)
}

/// Checks now and then, and installs a waiting update; follows the privacy setting. Release builds
/// only, so a dev run never replaces itself.
pub fn spawn(state: &Arc<AppState>) {
    if cfg!(debug_assertions) {
        return;
    }
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_CHECK_AFTER);
        let mut checked: Option<Instant> = None;
        loop {
            if checks_enabled(&state.app) {
                if checked.is_none_or(|at| at.elapsed() >= CHECK_EVERY) {
                    tauri::async_runtime::block_on(check(state.app.clone()));
                    checked = Some(Instant::now());
                }
                if installs_by_itself(&state.app) && !in_use(&state) {
                    // `install` logs why it failed.
                    if install(&state.app).is_err() && !in_use(&state) {
                        let updates = state.app.state::<Updates>();
                        updates.automatic_failed.store(true, Ordering::Relaxed);
                    }
                }
            }
            std::thread::sleep(TICK);
        }
    });
}
