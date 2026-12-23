//! Commands the windows invoke. Arguments are validated here, at the edge.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri hands command arguments over by value"
)]

pub mod app;
pub mod audio;
pub mod history;
pub mod models;
pub mod transcript;
pub mod updates;

use std::fmt::Display;
use std::sync::Arc;

use tauri::State;

pub use app::open_external;
pub use transcript::copy_last_text;

use crate::state::AppState;

/// The managed state as commands receive it.
pub type AppStateArg<'a> = State<'a, Arc<AppState>>;

/// A command error, as text the UI can show.
pub fn fail(e: impl Display) -> String {
    e.to_string()
}
