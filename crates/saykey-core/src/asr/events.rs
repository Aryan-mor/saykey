//! Recognition events, independent of the engine crate.

/// A recognized word. `join`: written without a space before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub start: f32,
    pub end: f32,
    pub join: bool,
}

impl Word {
    pub fn new(text: impl Into<String>, join: bool) -> Self {
        Self {
            text: text.into(),
            start: 0.0,
            end: 0.0,
            join,
        }
    }
}

/// What a session reports, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum AsrEvent {
    /// Final words, appended after earlier commits.
    Commit(Vec<Word>),
    /// Replaces every committed word (full-context formatting at finish).
    Replace(Vec<Word>),
    /// Words not final yet: `open` from the full-context re-decode, `tail` from the streaming pass.
    Partial { open: Vec<Word>, tail: Vec<Word> },
    /// The session switched to this language (inside one pack).
    Language(String),
    /// End-of-turn estimate at a pause: time (s) and P(speaker finished).
    Eou { at: f32, p: f32 },
}
