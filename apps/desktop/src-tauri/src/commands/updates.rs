//! Checking for and installing updates.

use tauri::{AppHandle, State};

use crate::updates::{self, UpdateStatus, Updates};

#[tauri::command]
pub fn update_status(updates: State<'_, Updates>) -> UpdateStatus {
    updates.status()
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) {
    updates::check(app).await;
}

#[tauri::command(async)]
pub fn install_update(app: AppHandle) -> Result<(), String> {
    updates::install(&app)
}
