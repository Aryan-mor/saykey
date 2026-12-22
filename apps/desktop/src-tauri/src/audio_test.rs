//! The microphone test in onboarding and settings: streams input levels to the settings window
//! and reports a microphone that stops mid-test.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crossbeam_channel::bounded;
use saykey_core::audio::capture::{DISCONNECTED, MicStream};
use saykey_core::audio::levels::LevelMeter;
use tauri::{AppHandle, Emitter};

use crate::events::{MIC_ERROR, MIC_LEVEL};
use crate::windows::MAIN;

const EMIT_EVERY: Duration = Duration::from_millis(50);

/// A running microphone test; dropping it stops it.
pub struct MicTest {
    stop: Arc<AtomicBool>,
}

impl Drop for MicTest {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl MicTest {
    /// Opens the device and starts sending levels (0–1) to the settings window.
    pub fn start(app: AppHandle, device: Option<String>) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let (ready_tx, ready_rx) = bounded::<Result<(), String>>(1);
        std::thread::Builder::new()
            .name("saykey-mic-test".into())
            .spawn(move || {
                let mut mic = match MicStream::open(device.as_deref()) {
                    Ok(m) => m,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.to_string()));
                        return;
                    }
                };
                let _ = ready_tx.send(Ok(()));
                let mut meter = LevelMeter::new(mic.rate(), EMIT_EVERY.as_millis() as u32);
                let (mut raw, mut bars) = (Vec::new(), Vec::new());
                while !stopped.load(Ordering::Relaxed) {
                    if mic.has_failed() {
                        let _ = app.emit_to(MAIN, MIC_ERROR, DISCONNECTED);
                        return;
                    }
                    std::thread::sleep(EMIT_EVERY);
                    raw.clear();
                    mic.read(&mut raw);
                    bars.clear();
                    meter.push(&raw, &mut bars);
                    let level = bars.iter().copied().fold(0.0_f32, f32::max);
                    let _ = app.emit_to(MAIN, MIC_LEVEL, level);
                }
            })
            .map_err(|e| e.to_string())?;
        ready_rx.recv().map_err(|e| e.to_string())??;
        Ok(Self { stop })
    }
}
