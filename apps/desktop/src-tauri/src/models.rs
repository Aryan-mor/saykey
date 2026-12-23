//! Installing the models the language plan needs, in the background, with progress events.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sayra_core::store::model_store::{ArtifactStatus, ProgressFn};
use sayra_core::sync::lock;
use tauri::Emitter;

use crate::events::MODELS_STATUS;
use crate::state::AppState;

/// Starts installing whatever the plan lacks; if an install is running, it re-checks when done.
pub fn install(state: &Arc<AppState>) {
    {
        let mut slot = lock(&state.install_cancel);
        if slot.is_some() {
            state.install_again.store(true, Ordering::Relaxed);
            return;
        }
        *slot = Some(Arc::new(AtomicBool::new(false)));
    }
    state.refresh_status();
    let state = Arc::clone(state);
    std::thread::Builder::new()
        .name("sayra-install".into())
        .spawn(move || run(&state))
        .map_err(|e| log::error!("install thread: {e}"))
        .ok();
}

pub fn cancel(state: &AppState) {
    if let Some(flag) = lock(&state.install_cancel).as_ref() {
        flag.store(true, Ordering::Relaxed);
    }
}

fn run(state: &Arc<AppState>) {
    let app = state.app.clone();
    let progress: ProgressFn = Arc::new(move |s: &ArtifactStatus| {
        let _ = app.emit(MODELS_STATUS, s);
    });
    loop {
        state.install_again.store(false, Ordering::Relaxed);
        let Some(cancel) = lock(&state.install_cancel).clone() else {
            return;
        };
        let ids = state.needed_artifacts();
        let result = state.store.ensure(&ids, &progress, &cancel);
        if let Err(e) = &result {
            log::warn!("install stopped: {e}");
        }
        let again = state.install_again.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed);
        if !again {
            break;
        }
    }
    *lock(&state.install_cancel) = None;
    warm_up(state);
    state.refresh_status();
    crate::tray::refresh(state);
}

/// Loads the planned packs so the first dictation starts at once.
pub fn warm_up(state: &Arc<AppState>) {
    if !state.models_ready() {
        return;
    }
    let packs = state.plan().packs;
    state.residency.retain(&packs);
    state.residency.preload(&packs);
    crate::dictation::warm_mic::sync(state);
}

/// Warms up on a background thread.
pub fn warm_up_later(state: &Arc<AppState>) {
    let state = Arc::clone(state);
    std::thread::spawn(move || warm_up(&state));
}
