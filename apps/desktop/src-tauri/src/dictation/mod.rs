//! Running dictation: the dispatcher state shared by the hotkey, the HUD and the engine thread.

pub mod engine;
pub mod hud;
pub mod hud_surface;
pub mod insert;
pub mod pump;
pub mod warm_mic;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crossbeam_channel::Sender;
use sayra_core::sync::lock;

/// Controls for the recording in progress, sent to its audio pump.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    Finish,
    Cancel,
    /// The chord was another shortcut: discard without any HUD message.
    Abort,
    Lock,
    /// Dictate in this language, or detect it with `None`.
    Pin(Option<String>),
}

/// Flags one recording's pump and engine share.
#[derive(Debug, Default)]
pub struct JobFlags {
    /// Ended by the hotkey (or the HUD); otherwise by end of utterance, time limit or the microphone.
    pub by_user: AtomicBool,
    /// Aborted: finish silently.
    pub silent: AtomicBool,
    pub mic_error: Mutex<Option<String>>,
}

struct Current {
    id: u64,
    /// The executable being dictated into, whose language a change applies to.
    exe: Option<String>,
    /// `None` once the recording was told to finish: later controls have nowhere to go.
    control: Option<Sender<Control>>,
}

/// The recording in progress, from the hotkey until the engine has delivered its text.
pub struct Dictation {
    current: Mutex<Option<Current>>,
    next_id: AtomicU64,
}

impl Dictation {
    pub fn new() -> Self {
        Self {
            current: Mutex::new(None),
            next_id: AtomicU64::new(1),
        }
    }

    /// Makes `control` the channel of the recording that just started in `exe`; returns its id.
    pub fn begin(&self, control: Sender<Control>, exe: Option<String>) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        *lock(&self.current) = Some(Current {
            id,
            exe,
            control: Some(control),
        });
        id
    }

    /// Sends a control to the current recording; false if it no longer listens.
    pub fn send(&self, control: Control) -> bool {
        let finishing = matches!(control, Control::Finish | Control::Cancel | Control::Abort);
        let mut current = lock(&self.current);
        let Some(c) = current.as_mut() else { return false };
        let sent = c.control.as_ref().is_some_and(|tx| tx.send(control).is_ok());
        if finishing {
            c.control = None;
        }
        sent
    }

    /// The engine finished recording `id`, however it ended (hotkey, end of utterance, time
    /// limit, microphone error); a newer recording stays current.
    pub fn ended(&self, id: u64) {
        let mut current = lock(&self.current);
        if current.as_ref().is_some_and(|c| c.id == id) {
            *current = None;
        }
    }

    /// The executable the current recording goes into.
    pub fn exe(&self) -> Option<String> {
        lock(&self.current).as_ref().and_then(|c| c.exe.clone())
    }

    pub fn is_active(&self) -> bool {
        lock(&self.current).is_some()
    }
}

#[cfg(test)]
mod tests {
    use crossbeam_channel::unbounded;

    use super::{Control, Dictation};

    #[test]
    fn a_recording_that_ends_on_its_own_is_no_longer_active() {
        let d = Dictation::new();
        let (tx, _rx) = unbounded();
        let id = d.begin(tx, None);
        assert!(d.is_active());
        d.ended(id);
        assert!(!d.is_active());
    }

    #[test]
    fn ending_an_older_recording_keeps_the_newer_one() {
        let d = Dictation::new();
        let (tx1, _rx1) = unbounded();
        let (tx2, rx2) = unbounded();
        let first = d.begin(tx1, None);
        d.begin(tx2, None);
        d.ended(first);
        assert!(d.is_active());
        assert!(d.send(Control::Lock));
        assert_eq!(rx2.try_recv().ok(), Some(Control::Lock));
    }

    #[test]
    fn nothing_is_sent_after_finish() {
        let d = Dictation::new();
        let (tx, rx) = unbounded();
        d.begin(tx, None);
        assert!(d.send(Control::Finish));
        assert!(!d.send(Control::Cancel));
        assert_eq!(rx.try_iter().count(), 1);
        assert!(d.is_active());
    }
}
