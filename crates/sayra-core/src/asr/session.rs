//! The transcript of one utterance as events arrive: committed words, the open sentence and the
//! streaming tail.

use super::events::{AsrEvent, Word};
use crate::postproc::assemble::join_words;

/// The three preview layers the HUD shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preview {
    pub committed: String,
    pub open: String,
    pub tail: String,
}

#[derive(Debug, Default)]
pub struct Transcript {
    committed: Vec<Word>,
    replaced: Option<Vec<Word>>,
    open: Vec<Word>,
    tail: Vec<Word>,
    lang: Option<String>,
    last_eou: Option<(f32, f32)>,
}

impl Transcript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies an event; returns whether the visible text changed.
    pub fn apply(&mut self, event: AsrEvent) -> bool {
        match event {
            AsrEvent::Commit(words) => {
                self.committed.extend(words);
                self.open.clear();
                self.tail.clear();
                true
            }
            AsrEvent::Replace(words) => {
                self.replaced = Some(words);
                true
            }
            AsrEvent::Partial { open, tail } => {
                self.open = open;
                self.tail = tail;
                true
            }
            AsrEvent::Language(l) => {
                self.lang = Some(l);
                false
            }
            AsrEvent::Eou { at, p } => {
                self.last_eou = Some((at, p));
                false
            }
        }
    }

    pub fn preview(&self) -> Preview {
        let committed = self.replaced.as_ref().unwrap_or(&self.committed);
        Preview {
            committed: join_words(committed),
            open: join_words(&self.open),
            tail: join_words(&self.tail),
        }
    }

    /// The words the full-context pass wrote so far, without the unstable streaming tail.
    pub fn recognized_words(&self) -> Vec<Word> {
        let mut words = self.replaced.clone().unwrap_or_else(|| self.committed.clone());
        words.extend(self.open.iter().cloned());
        words
    }

    /// The words to insert: the full-context replacement if there is one, else the commits, plus
    /// anything still open (only non-empty before `finish`).
    pub fn final_words(&self) -> Vec<Word> {
        let mut words = self.recognized_words();
        words.extend(self.tail.iter().cloned());
        words
    }

    pub fn is_empty(&self) -> bool {
        self.final_words().iter().all(|w| w.text.trim().is_empty())
    }

    /// The language the engine last reported.
    pub fn lang(&self) -> Option<&str> {
        self.lang.as_deref()
    }

    /// End time (s) of the newest word, committed or not.
    pub fn last_word_end(&self) -> f32 {
        self.committed
            .iter()
            .chain(&self.open)
            .chain(&self.tail)
            .map(|w| w.end)
            .fold(0.0, f32::max)
    }

    /// The last end-of-turn estimate: (time s, probability).
    pub fn last_eou(&self) -> Option<(f32, f32)> {
        self.last_eou
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(t: &str, join: bool) -> Word {
        Word::new(t, join)
    }

    #[test]
    fn layers_and_replace() {
        let mut t = Transcript::new();
        t.apply(AsrEvent::Commit(vec![w("Hello", false), w(",", true)]));
        t.apply(AsrEvent::Partial {
            open: vec![w("my", false)],
            tail: vec![w("frie", false)],
        });
        assert_eq!(
            t.preview(),
            Preview {
                committed: "Hello,".into(),
                open: "my".into(),
                tail: "frie".into()
            }
        );
        t.apply(AsrEvent::Commit(vec![w("my", false), w("friend", false)]));
        t.apply(AsrEvent::Replace(vec![
            w("Hello,", false),
            w("my", false),
            w("friend.", false),
        ]));
        assert_eq!(join_words(&t.final_words()), "Hello, my friend.");
        assert!(!t.is_empty());
    }
}
