//! The installed models: where they live, what state each is in, and installing the missing ones.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::download::{self, DownloadError};
use super::install::{self, InstallError};
use super::verify::{quick_check, sha256_file};
use crate::catalog::manifest::{Artifact, Catalog};
use crate::fsutil::write_atomic;
use crate::settings::limits;
use crate::sync::lock;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum ArtifactState {
    Missing,
    Queued,
    Downloading {
        #[ts(type = "number")]
        done: u64,
        #[ts(type = "number")]
        total: u64,
    },
    Installing,
    Installed,
    Failed {
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ArtifactStatus {
    pub id: String,
    pub state: ArtifactState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstalledEntry {
    revision: String,
    raw_path: PathBuf,
    raw_sha256: String,
    raw_bytes: u64,
    verified_at: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("not enough disk space: {needed_mib} MiB needed")]
    DiskFull { needed_mib: u64 },
    #[error("{0} is not installed")]
    NotInstalled(String),
    #[error("unknown artifact {0}")]
    Unknown(String),
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    Install(#[from] InstallError),
    #[error("disk: {0}")]
    Io(#[from] std::io::Error),
}

pub type ProgressFn = Arc<dyn Fn(&ArtifactStatus) + Send + Sync>;

pub struct ModelStore {
    root: PathBuf,
    catalog: &'static Catalog,
    index: Mutex<BTreeMap<String, InstalledEntry>>,
    live: Mutex<HashMap<String, ArtifactState>>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The index, with every path under `root`: the folder may have moved since it was written.
fn read_index(root: &Path) -> BTreeMap<String, InstalledEntry> {
    let mut index: BTreeMap<String, InstalledEntry> = fs::read_to_string(root.join("installed.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    for entry in index.values_mut() {
        if let Some(name) = entry.raw_path.file_name() {
            entry.raw_path = root.join(&entry.revision).join(name);
        }
    }
    index
}

impl ModelStore {
    /// Opens the store at `root` (`%LOCALAPPDATA%\Sayra\models`).
    pub fn open(root: impl Into<PathBuf>, catalog: &'static Catalog) -> Self {
        let root = root.into();
        let index = read_index(&root);
        Self {
            root,
            catalog,
            index: Mutex::new(index),
            live: Mutex::new(HashMap::new()),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn catalog(&self) -> &'static Catalog {
        self.catalog
    }

    fn raw_path(&self, a: &Artifact) -> PathBuf {
        self.root.join(&self.catalog.source.revision).join(a.raw_file())
    }

    fn part_path(&self, a: &Artifact) -> PathBuf {
        self.root.join(".tmp").join(format!("{}.part", a.file))
    }

    fn save_index(&self, index: &BTreeMap<String, InstalledEntry>) -> std::io::Result<()> {
        let json = serde_json::to_vec_pretty(index).map_err(std::io::Error::other)?;
        write_atomic(&self.root.join("installed.json"), &json)
    }

    /// Installed at the catalog's revision, with the recorded size (the cheap startup check).
    pub fn is_installed(&self, id: &str) -> bool {
        let index = lock(&self.index);
        index.get(id).is_some_and(|e| {
            e.revision == self.catalog.source.revision && quick_check(&e.raw_path, e.raw_bytes)
        })
    }

    pub fn status(&self, id: &str) -> ArtifactStatus {
        let live = lock(&self.live).get(id).cloned();
        let state = match live {
            Some(s) => s,
            None if self.is_installed(id) => ArtifactState::Installed,
            None => ArtifactState::Missing,
        };
        ArtifactStatus {
            id: id.to_string(),
            state,
        }
    }

    pub fn statuses(&self) -> Vec<ArtifactStatus> {
        self.catalog
            .artifacts
            .iter()
            .map(|a| self.status(&a.id))
            .collect()
    }

    fn set_live(&self, id: &str, state: Option<ArtifactState>, progress: &ProgressFn) {
        {
            let mut live = lock(&self.live);
            match state {
                Some(s) => live.insert(id.to_string(), s),
                None => live.remove(id),
            };
        }
        progress(&self.status(id));
    }

    /// The raw bytes of an installed artifact.
    pub fn read(&self, id: &str) -> Result<Vec<u8>, StoreError> {
        if !self.is_installed(id) {
            return Err(StoreError::NotInstalled(id.to_string()));
        }
        let a = self
            .catalog
            .artifact(id)
            .ok_or_else(|| StoreError::Unknown(id.to_string()))?;
        Ok(fs::read(self.raw_path(a))?)
    }

    fn check_space(&self, todo: &[&Artifact]) -> Result<(), StoreError> {
        let needed: u64 = todo.iter().map(|a| a.gz.bytes + a.disk_bytes()).sum();
        fs::create_dir_all(&self.root)?;
        if let Ok(free) = fs4::available_space(&self.root)
            && free < needed
        {
            return Err(StoreError::DiskFull {
                needed_mib: needed / (1 << 20),
            });
        }
        Ok(())
    }

    /// Downloads and installs every listed artifact that is missing, `DOWNLOAD_PARALLEL` at a time.
    /// Returns the first error; the other artifacts still finish.
    pub fn ensure(
        &self,
        ids: &[String],
        progress: &ProgressFn,
        cancel: &AtomicBool,
    ) -> Result<(), StoreError> {
        let todo: Vec<&Artifact> = ids
            .iter()
            .filter_map(|id| self.catalog.artifact(id))
            .filter(|a| !self.is_installed(&a.id))
            .collect();
        if todo.is_empty() {
            return Ok(());
        }
        self.check_space(&todo)?;
        for a in &todo {
            self.set_live(&a.id, Some(ArtifactState::Queued), progress);
        }
        let client = download::client()?;
        let queue = Mutex::new(todo);
        let first_error: Mutex<Option<StoreError>> = Mutex::new(None);
        std::thread::scope(|s| {
            for _ in 0..limits::DOWNLOAD_PARALLEL {
                s.spawn(|| {
                    while let Some(a) = lock(&queue).pop() {
                        if let Err(e) = self.install_one(&client, a, progress, cancel) {
                            let failed = ArtifactState::Failed {
                                message: e.to_string(),
                            };
                            let state = if matches!(e, StoreError::Download(DownloadError::Cancelled)) {
                                None
                            } else {
                                Some(failed)
                            };
                            self.set_live(&a.id, state, progress);
                            lock(&first_error).get_or_insert(e);
                        }
                    }
                });
            }
        });
        match first_error
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    fn install_one(
        &self,
        client: &reqwest::blocking::Client,
        a: &Artifact,
        progress: &ProgressFn,
        cancel: &AtomicBool,
    ) -> Result<(), StoreError> {
        let part = self.part_path(a);
        if let Some(dir) = part.parent() {
            fs::create_dir_all(dir)?;
        }
        let total = a.gz.bytes;
        let mut last_reported = 0u64;
        let mut on_progress = |done: u64| {
            if done - last_reported >= (1 << 18) || done == total {
                last_reported = done;
                self.set_live(&a.id, Some(ArtifactState::Downloading { done, total }), progress);
            }
        };
        download::download(
            client,
            &self.catalog.download_url(a),
            &part,
            &a.gz,
            &mut on_progress,
            cancel,
        )?;
        self.set_live(&a.id, Some(ArtifactState::Installing), progress);
        let target = self.raw_path(a);
        let (raw_bytes, raw_sha256) = install::install(&part, &target, a.raw.as_ref())?;
        {
            let mut index = lock(&self.index);
            index.insert(
                a.id.clone(),
                InstalledEntry {
                    revision: self.catalog.source.revision.clone(),
                    raw_path: target,
                    raw_sha256,
                    raw_bytes,
                    verified_at: now_secs(),
                },
            );
            self.save_index(&index)?;
        }
        self.set_live(&a.id, None, progress);
        Ok(())
    }

    /// Deletes an installed artifact.
    pub fn remove(&self, id: &str) -> Result<(), StoreError> {
        let mut index = lock(&self.index);
        if let Some(e) = index.remove(id) {
            let _ = fs::remove_file(&e.raw_path);
            self.save_index(&index)?;
        }
        Ok(())
    }

    /// Full re-hash of every installed artifact; a corrupted one is removed. Returns the ids that failed.
    pub fn verify_all(&self) -> Vec<String> {
        let entries: Vec<(String, InstalledEntry)> = {
            let index = lock(&self.index);
            index.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
        };
        let bad: Vec<String> = entries
            .into_iter()
            .filter(|(_, e)| sha256_file(&e.raw_path).map_or(true, |h| h != e.raw_sha256))
            .map(|(id, _)| id)
            .collect();
        for id in &bad {
            let _ = self.remove(id);
        }
        bad
    }

    /// Ids of every installed artifact.
    pub fn installed(&self) -> Vec<String> {
        let ids: Vec<String> = lock(&self.index).keys().cloned().collect();
        ids.into_iter().filter(|id| self.is_installed(id)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_models_after_their_folder_moved() {
        let root = tempfile::tempdir().unwrap();
        let index = r#"{"asr/x":{"revision":"r1","rawPath":"/gone/models/r1/x.tzf","rawSha256":"","rawBytes":1,"verifiedAt":0}}"#;
        fs::write(root.path().join("installed.json"), index).unwrap();
        let entry = read_index(root.path()).remove("asr/x").unwrap();
        assert_eq!(entry.raw_path, root.path().join("r1").join("x.tzf"));
    }
}
