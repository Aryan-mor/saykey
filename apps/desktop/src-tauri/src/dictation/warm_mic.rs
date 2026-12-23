//! Keeps the microphone open while Sayra is ready to dictate, so a recording starts at once.
//!
//! Opening WASAPI takes a few hundred milliseconds. Idle samples are discarded; speech is only
//! kept while a recording is running.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use sayra_core::audio::capture::{CaptureError, MicStream};
use sayra_core::sync::lock;

use crate::state::AppState;

const DRAIN_EVERY: Duration = Duration::from_millis(20);

struct Slot {
    device: Option<String>,
    stream: Option<Arc<Mutex<MicStream>>>,
    stop: Option<Arc<AtomicBool>>,
    drain: Option<JoinHandle<()>>,
}

enum Wanted {
    Off,
    On(Option<String>),
}

/// The idle microphone, shared by the drain thread and the recording pump.
pub struct WarmMic {
    slot: Mutex<Slot>,
    opening: Mutex<()>,
    recording: AtomicBool,
    wanted: Mutex<Wanted>,
}

/// One recording's view of the microphone: the warm stream, or a stream opened for this utterance.
pub enum Capture {
    Warm {
        stream: Arc<Mutex<MicStream>>,
        hub: Arc<WarmMic>,
        rate: u32,
    },
    Fresh(MicStream),
}

impl WarmMic {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            slot: Mutex::new(Slot {
                device: None,
                stream: None,
                stop: None,
                drain: None,
            }),
            opening: Mutex::new(()),
            recording: AtomicBool::new(false),
            wanted: Mutex::new(Wanted::Off),
        })
    }

    /// Opens or closes the idle stream to match whether dictation is available.
    pub fn sync(self: &Arc<Self>, on: bool, device: Option<String>) {
        *lock(&self.wanted) = if on {
            Wanted::On(device.clone())
        } else {
            Wanted::Off
        };
        if self.recording.load(Ordering::Relaxed) {
            return;
        }
        if on {
            self.ensure(device);
        } else {
            self.close();
        }
    }

    /// The microphone for one recording: the warm stream when it is ready, otherwise a new open.
    pub fn acquire(self: &Arc<Self>, device: Option<&str>) -> Result<Capture, CaptureError> {
        if let Some(capture) = self.take_warm(device) {
            return Ok(capture);
        }
        MicStream::open(device).map(Capture::Fresh)
    }

    fn take_warm(self: &Arc<Self>, device: Option<&str>) -> Option<Capture> {
        let stream = {
            let slot = lock(&self.slot);
            if slot.device.as_deref() != device {
                return None;
            }
            Arc::clone(slot.stream.as_ref()?)
        };
        let rate = {
            let mic = lock(&stream);
            if mic.has_failed() {
                return None;
            }
            mic.rate()
        };
        // Claiming stops the idle drain before leftovers are cleared, so it cannot eat the first speech.
        if !self.claim() {
            return None;
        }
        drain_samples(&stream);
        Some(Capture::Warm {
            stream,
            hub: Arc::clone(self),
            rate,
        })
    }

    /// Takes the warm stream for one recording; false while the previous one still records its tail.
    fn claim(&self) -> bool {
        !self.recording.swap(true, Ordering::Relaxed)
    }

    fn release(self: &Arc<Self>) {
        self.recording.store(false, Ordering::Relaxed);
        let wanted = match &*lock(&self.wanted) {
            Wanted::On(device) => Some(device.clone()),
            Wanted::Off => None,
        };
        match wanted {
            Some(device) => self.ensure(device),
            None => self.close(),
        }
    }

    fn ensure(self: &Arc<Self>, device: Option<String>) {
        let _opening = lock(&self.opening);
        if self.recording.load(Ordering::Relaxed) {
            return;
        }
        {
            let slot = lock(&self.slot);
            let ready = slot.device == device && slot.stream.as_ref().is_some_and(|s| !lock(s).has_failed());
            if ready {
                return;
            }
        }
        self.close_held();
        let started = Instant::now();
        let stream = match MicStream::open(device.as_deref()) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("microphone not kept ready: {e}");
                return;
            }
        };
        log::info!("microphone ready in {} ms", started.elapsed().as_millis());
        let stream = Arc::new(Mutex::new(stream));
        let stop = Arc::new(AtomicBool::new(false));
        let drain = spawn_drain(Arc::clone(self), Arc::clone(&stream), Arc::clone(&stop));
        *lock(&self.slot) = Slot {
            device,
            stream: Some(stream),
            stop: Some(stop),
            drain,
        };
    }

    fn close(&self) {
        let _opening = lock(&self.opening);
        self.close_held();
    }

    fn close_held(&self) {
        let mut slot = lock(&self.slot);
        if let Some(stop) = slot.stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
        if let Some(drain) = slot.drain.take() {
            let _ = drain.join();
        }
        slot.stream = None;
        slot.device = None;
    }
}

impl Capture {
    pub fn rate(&self) -> u32 {
        match self {
            Self::Warm { rate, .. } => *rate,
            Self::Fresh(mic) => mic.rate(),
        }
    }

    pub fn has_failed(&self) -> bool {
        match self {
            Self::Warm { stream, .. } => lock(stream).has_failed(),
            Self::Fresh(mic) => mic.has_failed(),
        }
    }

    pub fn read(&mut self, out: &mut Vec<f32>) {
        match self {
            Self::Warm { stream, .. } => lock(stream).read(out),
            Self::Fresh(mic) => mic.read(out),
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        if let Self::Warm { hub, .. } = self {
            hub.release();
        }
    }
}

/// Brings the idle microphone in line with the current settings.
pub fn sync(state: &Arc<AppState>) {
    let settings = state.settings();
    let on = settings.microphone.keep_warm && state.models_ready() && !settings.hotkey.paused;
    state.warm_mic.sync(on, settings.microphone.device_id);
}

/// Opens the idle microphone on a background thread.
pub fn sync_later(state: &Arc<AppState>) {
    let state = Arc::clone(state);
    std::thread::spawn(move || sync(&state));
}

fn spawn_drain(
    hub: Arc<WarmMic>,
    stream: Arc<Mutex<MicStream>>,
    stop: Arc<AtomicBool>,
) -> Option<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("sayra-mic-warm".into())
        .spawn(move || {
            let mut junk = Vec::new();
            while !stop.load(Ordering::Relaxed) {
                std::thread::sleep(DRAIN_EVERY);
                if hub.recording.load(Ordering::Relaxed) {
                    continue;
                }
                junk.clear();
                let failed = {
                    let mut mic = lock(&stream);
                    mic.read(&mut junk);
                    mic.has_failed()
                };
                if failed {
                    log::warn!("warm microphone stopped");
                    break;
                }
            }
        })
        .map_err(|e| log::error!("warm microphone thread: {e}"))
        .ok()
}

fn drain_samples(stream: &Mutex<MicStream>) {
    let mut junk = Vec::new();
    lock(stream).read(&mut junk);
}

#[cfg(test)]
mod tests {
    use super::WarmMic;

    #[test]
    fn only_one_recording_at_a_time_owns_the_warm_stream() {
        let mic = WarmMic::new();
        assert!(mic.claim());
        assert!(!mic.claim());
        mic.release();
        assert!(mic.claim());
    }
}
