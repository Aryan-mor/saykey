//! Language plans and model files.

use saykey_core::catalog::select::{Plan, select};
use saykey_core::settings::limits;
use saykey_core::store::model_store::ArtifactStatus;

use super::{AppStateArg, fail};
use crate::models;

/// The packs a language selection would need (for the plan card while choosing).
#[tauri::command]
pub fn compute_plan(
    state: AppStateArg<'_>,
    langs: Vec<String>,
    prefer_quality: bool,
) -> Result<Plan, String> {
    if langs.len() > limits::MAX_LANGUAGES {
        return Err(format!("Choose at most {} languages", limits::MAX_LANGUAGES));
    }
    if let Some(bad) = langs.iter().find(|l| state.catalog.language(l).is_none()) {
        return Err(format!("Unknown language: {bad}"));
    }
    Ok(select(state.catalog, &langs, prefer_quality))
}

#[tauri::command(async)]
pub fn model_statuses(state: AppStateArg<'_>) -> Vec<ArtifactStatus> {
    state.store.statuses()
}

#[tauri::command]
pub fn install_models(state: AppStateArg<'_>) {
    models::install(&state);
}

#[tauri::command]
pub fn cancel_install(state: AppStateArg<'_>) {
    models::cancel(&state);
}

/// Removes a model the plan does not use.
#[tauri::command(async)]
pub fn remove_model(state: AppStateArg<'_>, id: String) -> Result<(), String> {
    if state.needed_artifacts().contains(&id) {
        return Err("This model is in use by your languages".into());
    }
    state.store.remove(&id).map_err(fail)?;
    state.refresh_status();
    Ok(())
}

/// Re-checks every installed model; returns the ids that failed (they are marked missing).
#[tauri::command(async)]
pub fn verify_models(state: AppStateArg<'_>) -> Vec<String> {
    let bad = state.store.verify_all();
    state.refresh_status();
    bad
}
