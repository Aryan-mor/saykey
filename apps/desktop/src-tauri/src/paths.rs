//! Where Saykey keeps its files: settings and history in `%APPDATA%\Saykey`, models in
//! `%LOCALAPPDATA%\Saykey\models`.

use std::path::PathBuf;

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
            .unwrap_or_else(|_| local.join("Saykey").join("logs"));
        Self {
            data: roaming.join("Saykey"),
            models: local.join("Saykey").join("models"),
            logs,
        }
    }
}
