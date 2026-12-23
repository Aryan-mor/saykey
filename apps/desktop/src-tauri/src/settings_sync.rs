//! Applying a new settings value: persist it, then bring every running part in line.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sayra_core::settings::schema::{HudPosition, Settings};
use sayra_core::sync::{lock, write};
use tauri::Emitter;
use tauri_plugin_autostart::ManagerExt;

use crate::events::SETTINGS_CHANGED;
use crate::state::AppState;
use crate::{hotkey, models};

const DAY_MS: i64 = 86_400_000;

/// Saves `next` (clamped to valid ranges) and applies what changed; returns what was saved.
pub fn apply(state: &Arc<AppState>, next: Settings) -> Result<Settings, String> {
    let _serial = lock(&state.settings_apply);
    let next = next.sanitized();
    let prev = state.settings();
    state
        .settings_file
        .save(&next)
        .map_err(|e| format!("Saving settings failed: {e}"))?;
    *write(&state.settings) = next.clone();

    if prev.hotkey != next.hotkey {
        let hk = &next.hotkey;
        let mut machine = lock(&state.machine);
        machine.configure(hotkey::active_binding(hk), hk.mode, hk.hold_threshold_ms);
        machine.set_paused(hk.paused);
        drop(machine);
        hotkey::sync(state, hk);
    }
    let plan_changed = prev.languages.selected != next.languages.selected
        || prev.languages.prefer_quality != next.languages.prefer_quality;
    let load_changed = AppState::load_config(&prev) != AppState::load_config(&next);
    if plan_changed {
        state.refresh_plan();
        if next.onboarding_done && !state.models_ready() {
            models::install(state);
        }
    }
    if load_changed {
        state.residency.configure(AppState::load_config(&next));
    }
    if plan_changed || load_changed {
        models::warm_up_later(state);
    }
    if prev.general.start_with_windows != next.general.start_with_windows {
        set_autostart(state, next.general.start_with_windows);
    }
    state.hud.set_top(next.general.hud_position == HudPosition::Top);
    crate::dictation::warm_mic::sync_later(state);
    if prev.history.retention != next.history.retention {
        purge_history(state);
    }
    let _ = state.app.emit(SETTINGS_CHANGED, &next);
    state.refresh_status();
    crate::tray::refresh(state);
    Ok(next)
}

pub fn set_autostart(state: &AppState, enabled: bool) {
    let launcher = state.app.autolaunch();
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };
    if let Err(e) = result {
        log::warn!("autostart not changed: {e}");
    }
}

/// Deletes history older than the retention period (all of it when history is off).
pub fn purge_history(state: &AppState) {
    let Some(history) = &state.history else { return };
    let result = match state.settings().history.retention.days() {
        None => return,
        Some(0) => history.clear().map(|()| 0),
        Some(days) => {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as i64);
            history.purge_before(now - i64::from(days) * DAY_MS)
        }
    };
    if let Err(e) = result {
        log::warn!("history purge failed: {e}");
    }
}
