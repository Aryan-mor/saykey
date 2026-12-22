//! The dictation history.

use saykey_core::history::repo::HistoryEntry;
use saykey_core::settings::limits;

use super::{AppStateArg, fail};

fn repo<'a>(state: &'a AppStateArg<'_>) -> Result<&'a saykey_core::history::repo::HistoryRepo, String> {
    state
        .history
        .as_ref()
        .ok_or_else(|| "History is unavailable".to_string())
}

#[tauri::command(async)]
pub fn history_list(
    state: AppStateArg<'_>,
    query: Option<String>,
    limit: u32,
    offset: u32,
) -> Result<Vec<HistoryEntry>, String> {
    let query = query.as_deref().map(str::trim).filter(|q| !q.is_empty());
    repo(&state)?
        .list(query, limit.min(limits::HISTORY_PAGE_MAX), offset)
        .map_err(fail)
}

#[tauri::command(async)]
pub fn history_delete(state: AppStateArg<'_>, id: i64) -> Result<(), String> {
    repo(&state)?.delete(id).map_err(fail)
}

#[tauri::command(async)]
pub fn history_clear(state: AppStateArg<'_>) -> Result<(), String> {
    repo(&state)?.clear().map_err(fail)
}
