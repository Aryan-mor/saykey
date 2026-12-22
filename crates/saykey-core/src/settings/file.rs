//! `settings.json` persistence: atomic writes, defaults when missing, a backup when unreadable.

use std::fs;
use std::path::{Path, PathBuf};

use super::schema::Settings;
use crate::fsutil::write_atomic;

/// Reads and writes one settings file.
#[derive(Clone, Debug)]
pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The stored settings, or defaults when the file is missing. An unreadable file is kept as
    /// `settings.json.bad` so a parse error never silently loses the user's settings.
    pub fn load(&self) -> Settings {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return Settings::default();
        };
        match serde_json::from_str::<Settings>(&text) {
            Ok(s) => s.sanitized(),
            Err(e) => {
                log::warn!("settings unreadable ({e}); keeping a copy and using defaults");
                let _ = fs::copy(&self.path, self.path.with_extension("json.bad"));
                Settings::default()
            }
        }
    }

    pub fn save(&self, settings: &Settings) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(settings).map_err(std::io::Error::other)?;
        write_atomic(&self.path, json.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_bad_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile::new(dir.path().join("settings.json"));
        assert_eq!(file.load(), Settings::default());

        let mut s = Settings::default();
        s.languages.selected = vec!["fa".into()];
        file.save(&s).unwrap();
        assert_eq!(file.load(), s);

        fs::write(file.path(), "{not json").unwrap();
        assert_eq!(file.load(), Settings::default());
        assert!(dir.path().join("settings.json.bad").exists());
    }
}
