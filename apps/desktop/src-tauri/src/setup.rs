//! Start-up: load settings, open the stores, create the HUD and tray, install the hotkey.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use sayra_core::audio::capture::input_devices;
use sayra_core::catalog::manifest::Catalog;
use sayra_core::catalog::select::select;
use sayra_core::history::repo::HistoryRepo;
use sayra_core::hotkey::machine::HotkeyMachine;
use sayra_core::settings::file::SettingsFile;
use sayra_core::settings::schema::{HudPosition, Settings};
use sayra_core::store::model_store::ModelStore;
use sayra_core::store::residency::Residency;
use sayra_core::sync::lock;
use sayra_platform::permission;
use tauri::{App, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::dictation::hud::Hud;
use crate::dictation::{Dictation, engine};
use crate::events::AppStatus;
use crate::paths::Paths;
use crate::state::{AppState, LangMemory};
use crate::updates::{self, Updates};
use crate::windows::{create_hud, open_main};
use crate::{hotkey, models, settings_sync, tray};

/// Passed by autostart: start in the tray.
pub const HIDDEN_ARG: &str = "--hidden";
const IDLE_CHECK: Duration = Duration::from_secs(60);

fn machine_for(settings: &Settings) -> HotkeyMachine {
    let hk = &settings.hotkey;
    let mut machine = HotkeyMachine::new(hotkey::active_binding(hk), hk.mode, hk.hold_threshold_ms);
    machine.set_paused(hk.paused);
    machine
}

fn open_history(paths: &Paths) -> Option<HistoryRepo> {
    HistoryRepo::open(&paths.data.join("history.db"))
        .map_err(|e| log::error!("history unavailable: {e}"))
        .ok()
}

fn build_state(app: &App) -> Arc<AppState> {
    let handle = app.handle().clone();
    let paths = Paths::resolve(&handle);
    for dir in [&paths.data, &paths.models] {
        if let Err(e) = std::fs::create_dir_all(dir) {
            log::error!("cannot create {}: {e}", dir.display());
        }
    }
    let settings_file = SettingsFile::new(paths.data.join("settings.json"));
    let settings = settings_file.load().sanitized();
    let catalog = Catalog::embedded();
    let store = Arc::new(ModelStore::open(&paths.models, catalog));
    let residency = Arc::new(Residency::new(
        Arc::clone(&store),
        AppState::load_config(&settings),
    ));
    let plan = select(
        catalog,
        &settings.languages.selected,
        settings.languages.prefer_quality,
    );
    let hud = Hud::new(handle.clone());
    hud.set_top(settings.general.hud_position == HudPosition::Top);
    Arc::new(AppState {
        history: open_history(&paths),
        machine: Arc::new(Mutex::new(machine_for(&settings))),
        app: handle,
        paths,
        catalog,
        settings: RwLock::new(settings),
        settings_file,
        settings_apply: Mutex::default(),
        plan: RwLock::new(plan),
        store,
        residency,
        recorder: Arc::default(),
        dictation: Dictation::new(),
        warm_mic: crate::dictation::warm_mic::WarmMic::new(),
        hud,
        last: Mutex::default(),
        langs: Mutex::new(LangMemory::default()),
        install_cancel: Mutex::default(),
        install_again: AtomicBool::new(false),
        mic_test: Mutex::default(),
        devices: Mutex::default(),
        practice: AtomicBool::new(false),
        status: Mutex::new(AppStatus::Ready),
    })
}

/// Unloads idle packs under the low-memory policy.
fn spawn_idle_unloader(state: &Arc<AppState>) {
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(IDLE_CHECK);
            if !state.dictation.is_active() {
                state.residency.unload_idle();
            }
        }
    });
}

fn spawn_device_scan(state: &Arc<AppState>) {
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        *lock(&state.devices) = input_devices();
        tray::refresh(&state);
    });
}

/// Registers (or removes) the login item to match the setting; release builds only, so a dev run
/// never adds a debug binary to the user's startup items.
fn sync_autostart(state: &AppState) {
    if cfg!(debug_assertions) {
        return;
    }
    let wanted = state.settings().general.start_with_windows;
    if state.app.autolaunch().is_enabled().ok() != Some(wanted) {
        settings_sync::set_autostart(state, wanted);
    }
}

pub fn run(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // Sayra lives in the menu bar, not in the Dock.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    let state = build_state(app);
    permission::init(&state.paths.data);
    app.manage(Arc::clone(&state));
    app.manage(Updates::default());
    state.hud.attach(create_hud(app.handle())?);
    tray::create(&state)?;
    let (jobs_tx, jobs_rx) = engine::channel();
    engine::spawn(Arc::clone(&state), jobs_rx);
    match hotkey::install(&state, jobs_tx) {
        Ok(hook) => {
            app.manage(hook);
        }
        Err(e) => log::error!("hotkey unavailable: {e}"),
    }
    sync_autostart(&state);
    settings_sync::purge_history(&state);
    spawn_device_scan(&state);
    spawn_idle_unloader(&state);
    updates::spawn(&state);
    let settings = state.settings();
    if settings.onboarding_done && !state.models_ready() {
        models::install(&state);
    } else {
        models::warm_up_later(&state);
        crate::dictation::warm_mic::sync_later(&state);
    }
    state.refresh_status();
    tray::refresh(&state);
    let started_hidden = std::env::args().any(|a| a == HIDDEN_ARG);
    let updated_quietly = updates::take_quiet_relaunch(&state);
    if !settings.onboarding_done {
        open_main(app.handle(), Some("onboarding"));
    } else if !(updated_quietly || started_hidden && settings.general.launch_hidden) {
        open_main(app.handle(), None);
    }
    Ok(())
}
