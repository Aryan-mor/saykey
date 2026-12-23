//! Sayra: hold a hotkey, speak, and the text appears where you type.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio_test;
mod commands;
mod dictation;
mod events;
mod hotkey;
mod models;
mod paths;
mod settings_sync;
mod setup;
mod state;
mod tray;
mod updates;
mod windows;

use tauri::{DeviceEventFilter, RunEvent};
use tauri_plugin_autostart::MacosLauncher;

use crate::commands::{app, audio, history, models as model_cmds, transcript, updates as update_cmds};

/// Wayland lets no app place a window or keep it on top, so the HUD needs `XWayland` where it exists.
#[cfg(target_os = "linux")]
fn prefer_x11() {
    gtk::gdk::set_allowed_backends("x11,*");
}

fn main() {
    #[cfg(target_os = "linux")]
    prefer_x11();
    let log = tauri_plugin_log::Builder::new()
        .level(log::LevelFilter::Info)
        .max_file_size(2_000_000)
        .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(5))
        .build();
    let built = tauri::Builder::default()
        // Windows skips our keyboard hook while a window of ours is focused if the process also
        // takes raw keyboard input, which Tauri registers for unless device events are off.
        .device_event_filter(DeviceEventFilter::Always)
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::open_main(app, None);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![setup::HIDDEN_ARG]),
        ))
        .plugin(log)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            app::get_bootstrap,
            app::save_settings,
            app::open_settings,
            app::open_url,
            app::open_logs,
            app::open_models_dir,
            app::set_practice,
            app::cycle_language,
            app::hud_cancel,
            app::input_status,
            app::request_typing,
            app::record_hotkey_start,
            app::record_hotkey_cancel,
            app::quit,
            model_cmds::compute_plan,
            model_cmds::model_statuses,
            model_cmds::install_models,
            model_cmds::cancel_install,
            model_cmds::remove_model,
            model_cmds::verify_models,
            audio::list_microphones,
            audio::mic_test_start,
            audio::mic_test_stop,
            history::history_list,
            history::history_delete,
            history::history_clear,
            transcript::copy_last,
            transcript::last_transcript,
            update_cmds::update_status,
            update_cmds::check_for_updates,
            update_cmds::install_update,
        ])
        .setup(|app| setup::run(app))
        .build(tauri::generate_context!());
    let app = match built {
        Ok(app) => app,
        Err(e) => {
            log::error!("Sayra could not start: {e}");
            std::process::exit(1);
        }
    };
    app.run(|_app, event| {
        if let RunEvent::ExitRequested { code: None, api, .. } = event {
            api.prevent_exit();
        }
    });
}
