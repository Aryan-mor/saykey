//! "Paste last" and "Copy last".

use saykey_core::dictation::hud::{CopyReason, HudEvent};
use saykey_core::sync::lock;

use super::{AppStateArg, fail};
use crate::dictation::insert;
use crate::state::AppState;

/// Copies the last transcript; false if there is none.
pub fn copy_last_text(state: &AppState) -> Result<bool, String> {
    let Some(text) = lock(&state.last).as_ref().map(|l| l.text.clone()) else {
        return Ok(false);
    };
    insert::copy_only(&text).map_err(fail)?;
    state.hud.flash(HudEvent::Copied {
        reason: CopyReason::Requested,
    });
    Ok(true)
}

#[tauri::command]
pub fn copy_last(state: AppStateArg<'_>) -> Result<bool, String> {
    copy_last_text(&state)
}

/// The last transcript's text, for the settings window.
#[tauri::command]
pub fn last_transcript(state: AppStateArg<'_>) -> Option<String> {
    lock(&state.last).as_ref().map(|l| l.text.clone())
}
