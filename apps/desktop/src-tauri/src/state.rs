//! Shared application state, managed by Tauri as `Arc<AppState>`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use sayra_core::audio::capture::DeviceInfo;
use sayra_core::catalog::manifest::Catalog;
use sayra_core::catalog::select::{Plan, select};
use sayra_core::history::repo::HistoryRepo;
use sayra_core::hotkey::machine::HotkeyMachine;
use sayra_core::hotkey::recorder::ChordRecorder;
use sayra_core::settings::file::SettingsFile;
use sayra_core::settings::schema::Settings;
use sayra_core::store::model_store::ModelStore;
use sayra_core::store::residency::{LoadConfig, Residency};
use sayra_core::sync::{lock, read, write};
use tauri::{AppHandle, Emitter};

use crate::audio_test::MicTest;
use crate::dictation::Dictation;
use crate::dictation::hud::Hud;
use crate::dictation::warm_mic::WarmMic;
use crate::events::{APP_STATUS, AppStatus};
use crate::paths::Paths;

/// The last transcript, for "Paste last" and "Copy last".
#[derive(Clone, Debug)]
pub struct LastTranscript {
    pub text: String,
}

/// The language each app was last dictated in, and the last one overall.
#[derive(Debug, Default)]
pub struct LangMemory {
    pub by_app: HashMap<String, String>,
    pub last: Option<String>,
}

pub struct AppState {
    pub app: AppHandle,
    pub paths: Paths,
    pub catalog: &'static Catalog,
    pub settings: RwLock<Settings>,
    pub settings_file: SettingsFile,
    /// Held for a whole settings change, so concurrent saves cannot interleave.
    pub settings_apply: Mutex<()>,
    pub plan: RwLock<Plan>,
    pub store: Arc<ModelStore>,
    pub residency: Arc<Residency>,
    pub history: Option<HistoryRepo>,
    pub machine: Arc<Mutex<HotkeyMachine>>,
    pub recorder: Arc<Mutex<Option<ChordRecorder>>>,
    pub dictation: Dictation,
    pub warm_mic: Arc<WarmMic>,
    pub hud: Hud,
    pub last: Mutex<Option<LastTranscript>>,
    pub langs: Mutex<LangMemory>,
    pub install_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub install_again: AtomicBool,
    pub mic_test: Mutex<Option<MicTest>>,
    /// Input devices as last listed (listing is slow, so the tray menu uses this).
    pub devices: Mutex<Vec<DeviceInfo>>,
    pub practice: AtomicBool,
    pub status: Mutex<AppStatus>,
}

impl AppState {
    pub fn settings(&self) -> Settings {
        read(&self.settings).clone()
    }

    pub fn plan(&self) -> Plan {
        read(&self.plan).clone()
    }

    pub fn load_config(settings: &Settings) -> LoadConfig {
        LoadConfig {
            threads: settings.advanced.threads as usize,
            punctuation: settings.text.punctuation,
            policy: settings.languages.residency,
        }
    }

    /// Recomputes the pack plan from the selected languages.
    pub fn refresh_plan(&self) -> Plan {
        let s = self.settings();
        let plan = select(self.catalog, &s.languages.selected, s.languages.prefer_quality);
        *write(&self.plan) = plan.clone();
        plan
    }

    /// Every artifact the current plan needs: the shared models and the packs.
    pub fn needed_artifacts(&self) -> Vec<String> {
        self.artifacts_for(&self.plan())
    }

    fn artifacts_for(&self, plan: &Plan) -> Vec<String> {
        let mut ids: Vec<String> = self.catalog.required().map(|a| a.id.clone()).collect();
        ids.extend(plan.packs.iter().cloned());
        ids
    }

    /// Reads the plan once: a second read on this thread deadlocks if a writer queues in between.
    pub fn models_ready(&self) -> bool {
        let plan = self.plan();
        !plan.is_empty()
            && self
                .artifacts_for(&plan)
                .iter()
                .all(|id| self.store.is_installed(id))
    }

    pub fn is_installing(&self) -> bool {
        lock(&self.install_cancel).is_some()
    }

    fn compute_status(&self) -> AppStatus {
        if self.dictation.is_active() {
            AppStatus::Recording
        } else if self.is_installing() {
            AppStatus::Downloading
        } else if !self.models_ready() {
            AppStatus::NeedsModels
        } else if read(&self.settings).hotkey.paused {
            AppStatus::Paused
        } else {
            AppStatus::Ready
        }
    }

    /// Recomputes the status; tells the tray and the windows when it changed.
    pub fn refresh_status(self: &Arc<Self>) {
        let next = self.compute_status();
        let changed = {
            let mut s = lock(&self.status);
            let changed = *s != next;
            *s = next;
            changed
        };
        if changed {
            crate::hotkey::set_recording(self, next == AppStatus::Recording);
            let _ = self.app.emit(APP_STATUS, next);
            crate::tray::refresh(self);
        }
    }

    pub fn status(&self) -> AppStatus {
        *lock(&self.status)
    }

    pub fn practice_active(&self) -> bool {
        self.practice.load(Ordering::Relaxed)
    }
}
