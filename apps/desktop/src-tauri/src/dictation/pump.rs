//! The audio pump of one recording: microphone → 16 kHz → the utterance, plus HUD levels, until the
//! hotkey (or the engine) ends it.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, TryRecvError};
use sayra_core::audio::TARGET_RATE;
use sayra_core::audio::capture;
use sayra_core::audio::levels::LevelMeter;
use sayra_core::audio::resample::Resampler;
use sayra_core::dictation::controller::AudioInput;
use sayra_core::settings::limits;
use sayra_core::sync::lock;

use super::warm_mic::Capture;
use super::{Control, JobFlags};
use crate::state::AppState;

const POLL: Duration = Duration::from_millis(10);
const LEVELS_EVERY: Duration = Duration::from_millis(33);

struct Pump {
    mic: Capture,
    resampler: Resampler,
    meter: LevelMeter,
    raw: Vec<f32>,
    bars: Vec<f32>,
    last_levels: Instant,
}

impl Pump {
    /// Reads what the microphone captured, as 16 kHz samples.
    fn read(&mut self) -> Vec<f32> {
        self.raw.clear();
        self.mic.read(&mut self.raw);
        let mut out = Vec::with_capacity(self.raw.len() / 2);
        self.resampler.process(&self.raw, &mut out);
        self.meter.push(&out, &mut self.bars);
        out
    }

    fn levels(&mut self, state: &AppState) {
        if self.last_levels.elapsed() >= LEVELS_EVERY && !self.bars.is_empty() {
            let keep = self.bars.len().saturating_sub(limits::LEVEL_BARS);
            self.bars.drain(..keep);
            state.hud.levels(&self.bars);
            self.bars.clear();
            self.last_levels = Instant::now();
        }
    }
}

/// Starts the pump thread for one recording.
pub fn spawn(
    state: Arc<AppState>,
    device: Option<String>,
    control: Receiver<Control>,
    audio: Sender<AudioInput>,
    flags: Arc<JobFlags>,
) {
    std::thread::Builder::new()
        .name("sayra-pump".into())
        .spawn(move || run(&state, device.as_deref(), &control, &audio, &flags))
        .map_err(|e| log::error!("pump thread: {e}"))
        .ok();
}

fn run(
    state: &AppState,
    device: Option<&str>,
    control: &Receiver<Control>,
    audio: &Sender<AudioInput>,
    flags: &JobFlags,
) {
    let mic = match state.warm_mic.acquire(device) {
        Ok(m) => m,
        Err(e) => {
            log::error!("{e}");
            *lock(&flags.mic_error) = Some("Microphone unavailable".into());
            let _ = audio.send(AudioInput::Cancel);
            return;
        }
    };
    let mut pump = Pump {
        resampler: Resampler::new(mic.rate(), TARGET_RATE),
        meter: LevelMeter::new(TARGET_RATE, limits::LEVEL_WINDOW_MS),
        mic,
        raw: Vec::new(),
        bars: Vec::new(),
        last_levels: Instant::now(),
    };
    let mut tail_until: Option<Instant> = None;
    let mut wait = false;
    loop {
        if wait {
            std::thread::sleep(POLL);
        }
        wait = true;
        let samples = pump.read();
        pump.levels(state);
        if !samples.is_empty() && audio.send(AudioInput::Samples(samples)).is_err() {
            return;
        }
        if pump.mic.has_failed() {
            *lock(&flags.mic_error) = Some(capture::DISCONNECTED.into());
            let _ = audio.send(AudioInput::End);
            return;
        }
        if let Some(until) = tail_until {
            if Instant::now() >= until {
                let mut rest = Vec::new();
                pump.resampler.flush(&mut rest);
                let _ = audio.send(AudioInput::Samples(rest));
                let _ = audio.send(AudioInput::End);
                return;
            }
            continue;
        }
        let msg = match control.try_recv() {
            Ok(c) => c,
            Err(TryRecvError::Empty) => continue,
            Err(TryRecvError::Disconnected) => Control::Finish,
        };
        match msg {
            Control::Finish => {
                flags.by_user.store(true, Ordering::Relaxed);
                tail_until = Some(Instant::now() + Duration::from_millis(limits::RELEASE_TAIL_MS));
            }
            Control::Cancel | Control::Abort => {
                flags.by_user.store(true, Ordering::Relaxed);
                flags.silent.store(msg == Control::Abort, Ordering::Relaxed);
                let _ = audio.send(AudioInput::Cancel);
                return;
            }
            Control::Lock => {
                let _ = audio.send(AudioInput::HandsFree);
            }
            Control::Pin(lang) => {
                let _ = audio.send(AudioInput::Pin(lang));
            }
        }
    }
}
