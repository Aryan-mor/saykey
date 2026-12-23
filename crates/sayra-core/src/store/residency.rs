//! Which packs are loaded in memory. Shared models (VAD bytes, paragraph model, language ID) stay
//! loaded; packs follow the residency policy.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::model_store::ModelStore;
use crate::asr::engine::{AsrEngine, EngineProvider};
use crate::asr::tinyasr_engine::{LoadOptions, TinyAsrEngine};
use crate::catalog::manifest::ArtifactKind;
use crate::lid::detector::{LanguageId, TinyLid};
use crate::settings::limits;
use crate::settings::schema::ResidencyPolicy;
use crate::sync::lock;

/// What a loaded pack depends on; a change unloads everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadConfig {
    pub threads: usize,
    pub punctuation: bool,
    pub policy: ResidencyPolicy,
}

struct Shared {
    vad: Vec<u8>,
    para: Option<Vec<u8>>,
    lid: Option<Arc<TinyLid>>,
}

struct Loaded {
    engine: Arc<TinyAsrEngine>,
    last_used: Instant,
}

pub struct Residency {
    store: Arc<ModelStore>,
    config: Mutex<LoadConfig>,
    shared: Mutex<Option<Arc<Shared>>>,
    packs: Mutex<HashMap<String, Loaded>>,
}

impl Residency {
    pub fn new(store: Arc<ModelStore>, config: LoadConfig) -> Self {
        Self {
            store,
            config: Mutex::new(config),
            shared: Mutex::new(None),
            packs: Mutex::new(HashMap::new()),
        }
    }

    pub fn store(&self) -> &Arc<ModelStore> {
        &self.store
    }

    /// Applies new load settings; anything loaded with the old ones is dropped.
    pub fn configure(&self, config: LoadConfig) {
        let mut current = lock(&self.config);
        if *current != config {
            *current = config;
            lock(&self.packs).clear();
            *lock(&self.shared) = None;
        }
    }

    fn shared(&self) -> Result<Arc<Shared>, String> {
        let mut slot = lock(&self.shared);
        if let Some(s) = slot.as_ref() {
            return Ok(Arc::clone(s));
        }
        let cfg = *lock(&self.config);
        let catalog = self.store.catalog();
        let read = |kind| {
            let a = catalog.shared(kind).ok_or("catalog lacks a shared model")?;
            self.store.read(&a.id).map_err(|e| e.to_string())
        };
        let vad = read(ArtifactKind::Vad)?;
        let para = if cfg.punctuation {
            read(ArtifactKind::Para).ok()
        } else {
            None
        };
        let lid = read(ArtifactKind::Lid)
            .and_then(|bytes| TinyLid::load(&bytes, &vad, cfg.threads, catalog.lang_aliases.clone()))
            .map(Arc::new)
            .map_err(|e| log::warn!("language ID unavailable: {e}"))
            .ok();
        let shared = Arc::new(Shared { vad, para, lid });
        *slot = Some(Arc::clone(&shared));
        Ok(shared)
    }

    /// The language identifier, if its model is installed.
    pub fn lid(&self) -> Option<Arc<dyn LanguageId>> {
        let lid = self.shared().ok()?.lid.clone()?;
        Some(lid)
    }

    fn load(&self, pack_id: &str) -> Result<Arc<TinyAsrEngine>, String> {
        let shared = self.shared()?;
        let bytes = self.store.read(pack_id).map_err(|e| e.to_string())?;
        let threads = lock(&self.config).threads;
        let started = Instant::now();
        let engine = TinyAsrEngine::load(
            &bytes,
            &shared.vad,
            shared.para.as_deref(),
            LoadOptions { threads },
        )?;
        log::info!("loaded {pack_id} in {} ms", started.elapsed().as_millis());
        Ok(Arc::new(engine))
    }

    /// Loads every listed pack (keep-all policy) or none (low-memory: loaded on first use).
    pub fn preload(&self, pack_ids: &[String]) {
        if let Err(e) = self.shared() {
            log::warn!("shared models not loaded: {e}");
            return;
        }
        if lock(&self.config).policy == ResidencyPolicy::KeepAll {
            for id in pack_ids {
                if let Err(e) = self.engine(id) {
                    log::warn!("preloading {id} failed: {e}");
                }
            }
        }
    }

    /// Drops packs that are no longer selected.
    pub fn retain(&self, pack_ids: &[String]) {
        lock(&self.packs).retain(|id, _| pack_ids.contains(id));
    }

    /// Low-memory policy: after a long idle, unload every pack.
    pub fn unload_idle(&self) {
        if lock(&self.config).policy != ResidencyPolicy::LowMemory {
            return;
        }
        let idle = Duration::from_secs(limits::LOW_MEMORY_IDLE_UNLOAD_SECS);
        lock(&self.packs).retain(|_, l| l.last_used.elapsed() < idle);
    }

    pub fn loaded(&self) -> Vec<String> {
        lock(&self.packs).keys().cloned().collect()
    }
}

impl EngineProvider for Residency {
    fn engine(&self, pack_id: &str) -> Result<Arc<dyn AsrEngine>, String> {
        if let Some(l) = lock(&self.packs).get_mut(pack_id) {
            l.last_used = Instant::now();
            return Ok(Arc::clone(&l.engine) as Arc<dyn AsrEngine>);
        }
        let engine = self.load(pack_id)?;
        let mut packs = lock(&self.packs);
        if lock(&self.config).policy == ResidencyPolicy::LowMemory {
            packs.clear();
        }
        packs.insert(
            pack_id.to_string(),
            Loaded {
                engine: Arc::clone(&engine),
                last_used: Instant::now(),
            },
        );
        Ok(engine)
    }
}
