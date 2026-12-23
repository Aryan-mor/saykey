//! The recognition engine abstraction: everything outside `asr::tinyasr_engine` uses only this.

use super::events::AsrEvent;

/// Options for one recognition session.
#[derive(Clone, Debug)]
pub struct SessionOptions {
    /// The language to assume until the engine picks one (with several languages).
    pub start_lang: String,
    pub beam: usize,
    pub low_cpu: bool,
}

/// A live recognition over one utterance. 16 kHz mono f32 in, events out.
pub trait AsrSession {
    fn push(&mut self, pcm: &[f32]) -> Vec<AsrEvent>;
    fn finish(&mut self) -> Vec<AsrEvent>;
    /// The language the session currently writes in.
    fn lang(&self) -> String;
}

/// A loaded recognizer that can run many sessions.
pub trait AsrEngine: Send + Sync {
    /// The language codes the model knows.
    fn langs(&self) -> Vec<String>;
    /// Starts a session restricted to `langs` (empty: all of the model's).
    fn start(&self, langs: &[String], options: SessionOptions) -> Box<dyn AsrSession>;
}

/// Hands out engines by pack id, loading them if needed.
pub trait EngineProvider {
    fn engine(&self, pack_id: &str) -> Result<std::sync::Arc<dyn AsrEngine>, String>;
}
