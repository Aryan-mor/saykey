//! [`AsrEngine`] on top of the vendored `tinyasr` crate.

use std::sync::Arc;
use std::time::Instant;

use tinyasr::{Event, Files, Models, Options, Session};

use super::engine::{AsrEngine, AsrSession, SessionOptions};
use super::events::{AsrEvent, Word};

/// Loading settings shared by every pack.
#[derive(Clone, Copy, Debug)]
pub struct LoadOptions {
    pub threads: usize,
}

/// A loaded `.tzf` pack.
pub struct TinyAsrEngine {
    models: Arc<Models>,
}

impl TinyAsrEngine {
    /// Parses a pack. `Models` copies what it needs, so the byte buffers can be dropped afterwards.
    pub fn load(asr: &[u8], vad: &[u8], para: Option<&[u8]>, opts: LoadOptions) -> Result<Self, String> {
        let mut models = Models::load(Files { asr, vad }).map_err(str::to_string)?;
        models.set_para(para).map_err(str::to_string)?;
        models.set_threads(opts.threads.max(1));
        Ok(Self {
            models: Arc::new(models),
        })
    }

    /// The streaming chunk of the model (ms).
    pub fn chunk_ms(&self) -> u32 {
        self.models.chunk_ms()
    }
}

type BorrowedSession<'a> = Session<'a>;

self_cell::self_cell!(
    struct OwnedSession {
        owner: Arc<Models>,
        #[not_covariant]
        dependent: BorrowedSession,
    }
);

struct TinySession(OwnedSession);

impl AsrSession for TinySession {
    fn push(&mut self, pcm: &[f32]) -> Vec<AsrEvent> {
        self.0.with_dependent_mut(|_, s| convert_all(s.push(pcm)))
    }

    fn finish(&mut self) -> Vec<AsrEvent> {
        self.0.with_dependent_mut(|_, s| convert_all(s.finish()))
    }

    fn lang(&self) -> String {
        self.0.with_dependent(|_, s| s.lang().to_string())
    }
}

impl AsrEngine for TinyAsrEngine {
    fn langs(&self) -> Vec<String> {
        self.models.langs().into_iter().map(str::to_string).collect()
    }

    fn start(&self, langs: &[String], options: SessionOptions) -> Box<dyn AsrSession> {
        let langs: Vec<String> = langs.to_vec();
        let owned = OwnedSession::new(Arc::clone(&self.models), move |models| {
            let codes: Vec<&str> = langs.iter().map(String::as_str).collect();
            let started = Instant::now();
            let opts = Options {
                start_lang: options.start_lang,
                clock: Some(Box::new(move || started.elapsed().as_secs_f64())),
                beam: options.beam.max(1),
                low_cpu: options.low_cpu,
                ..Options::default()
            };
            Session::new(models, &codes, opts)
        });
        Box::new(TinySession(owned))
    }
}

fn convert_words(words: Vec<tinyasr::Word>) -> Vec<Word> {
    words
        .into_iter()
        .map(|w| Word {
            text: w.text,
            start: w.start,
            end: w.end,
            join: w.join,
        })
        .collect()
}

fn convert(e: Event) -> AsrEvent {
    match e {
        Event::Commit(w) => AsrEvent::Commit(convert_words(w)),
        Event::Replace(w) => AsrEvent::Replace(convert_words(w)),
        Event::Partial { open, tail } => AsrEvent::Partial {
            open: convert_words(open),
            tail: convert_words(tail),
        },
        Event::Language(l) => AsrEvent::Language(l),
        Event::Eou { at, p } => AsrEvent::Eou { at, p },
    }
}

fn convert_all(events: Vec<Event>) -> Vec<AsrEvent> {
    events.into_iter().map(convert).collect()
}
