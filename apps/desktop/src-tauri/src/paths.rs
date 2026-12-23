//! Where Sayra keeps its files: settings and history in `%APPDATA%\Sayra`, models in
//! `%LOCALAPPDATA%\Sayra\models`.

use std::path::PathBuf;

use sayra_core::legacy::adopt_dir;
use tauri::{AppHandle, Manager};

#[derive(Clone, Debug)]
pub struct Paths {
    pub data: PathBuf,
    pub models: PathBuf,
    pub logs: PathBuf,
}

fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

impl Paths {
    pub fn resolve(app: &AppHandle) -> Self {
        let resolver = app.path();
        let roaming = env_dir("APPDATA")
            .or_else(|| resolver.config_dir().ok())
            .unwrap_or_default();
        let local = env_dir("LOCALAPPDATA")
            .or_else(|| resolver.local_data_dir().ok())
            .unwrap_or_default();
        let logs = resolver
            .app_log_dir()
            .unwrap_or_else(|_| local.join("Sayra").join("logs"));
        Self {
            data: adopt_dir(&roaming.join("Saykey"), roaming.join("Sayra")),
            // Only `models`: on Windows its parent is also where the former app is installed.
            models: adopt_dir(
                &local.join("Saykey").join("models"),
                local.join("Sayra").join("models"),
            ),
            logs,
        }
    }
}
