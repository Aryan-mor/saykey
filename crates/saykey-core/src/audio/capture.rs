//! Microphone capture with cpal (WASAPI shared mode on Windows).
//!
//! The cpal stream lives on its own thread (streams are not `Send` on every backend). Its callback
//! only downmixes to mono and pushes into a lock-free SPSC ring; the reader drains the ring.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use crossbeam_channel::{Sender, bounded};
use serde::Serialize;
use ts_rs::TS;

/// Seconds of audio the ring holds before the callback starts dropping samples.
const RING_SECS: usize = 4;

/// The message shown when an open microphone stops delivering audio.
pub const DISCONNECTED: &str = "Microphone disconnected";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("no microphone found")]
    NoDevice,
    #[error("microphone unavailable: {0}")]
    Device(String),
}

fn device_id(d: &cpal::Device) -> Option<String> {
    d.id().ok().map(|id| id.to_string())
}

fn device_name(d: &cpal::Device) -> String {
    d.description().map_or_else(
        |_| "Unknown microphone".to_string(),
        |desc| desc.name().to_string(),
    )
}

/// Every input device; the system default first.
pub fn input_devices() -> Vec<DeviceInfo> {
    let host = cpal::default_host();
    let default_id = host.default_input_device().as_ref().and_then(device_id);
    let Ok(devices) = host.input_devices() else {
        return Vec::new();
    };
    let mut list: Vec<DeviceInfo> = devices
        .filter_map(|d| {
            let id = device_id(&d)?;
            Some(DeviceInfo {
                is_default: default_id.as_ref() == Some(&id),
                name: device_name(&d),
                id,
            })
        })
        .collect();
    list.sort_by_key(|d| !d.is_default);
    list
}

fn find_device(id: Option<&str>) -> Result<cpal::Device, CaptureError> {
    let host = cpal::default_host();
    if let Some(id) = id {
        let found = host
            .input_devices()
            .ok()
            .and_then(|mut it| it.find(|d| device_id(d).as_deref() == Some(id)));
        if let Some(d) = found {
            return Ok(d);
        }
        log::warn!("microphone {id} not found; using the default");
    }
    host.default_input_device().ok_or(CaptureError::NoDevice)
}

/// An open microphone. Dropping it stops and closes the device.
pub struct MicStream {
    consumer: rtrb::Consumer<f32>,
    rate: u32,
    failed: Arc<AtomicBool>,
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl MicStream {
    /// Opens `device_id` (or the default) and starts capturing.
    pub fn open(device_id: Option<&str>) -> Result<Self, CaptureError> {
        let device_id = device_id.map(str::to_string);
        let (ready_tx, ready_rx) = bounded::<Result<(u32, rtrb::Consumer<f32>), CaptureError>>(1);
        let (stop_tx, stop_rx) = bounded::<()>(1);
        let failed = Arc::new(AtomicBool::new(false));
        let failed_cb = Arc::clone(&failed);
        let thread = std::thread::Builder::new()
            .name("saykey-mic".into())
            .spawn(move || {
                let opened = open_stream(device_id.as_deref(), failed_cb);
                match opened {
                    Ok((stream, rate, consumer)) => {
                        let _ = ready_tx.send(Ok((rate, consumer)));
                        let _ = stop_rx.recv();
                        drop(stream);
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                    }
                }
            })
            .map_err(|e| CaptureError::Device(e.to_string()))?;
        let (rate, consumer) = ready_rx
            .recv()
            .map_err(|_| CaptureError::Device("capture thread ended".into()))??;
        Ok(Self {
            consumer,
            rate,
            failed,
            stop: Some(stop_tx),
            thread: Some(thread),
        })
    }

    /// The device's sample rate (before resampling).
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Whether the device reported an error (unplugged, taken away).
    pub fn has_failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }

    /// Moves every captured mono sample into `out`.
    pub fn read(&mut self, out: &mut Vec<f32>) {
        let n = self.consumer.slots();
        if n == 0 {
            return;
        }
        if let Ok(chunk) = self.consumer.read_chunk(n) {
            let (a, b) = chunk.as_slices();
            out.extend_from_slice(a);
            out.extend_from_slice(b);
            chunk.commit_all();
        }
    }
}

impl Drop for MicStream {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

type Opened = (cpal::Stream, u32, rtrb::Consumer<f32>);

fn open_stream(device_id: Option<&str>, failed: Arc<AtomicBool>) -> Result<Opened, CaptureError> {
    let device = find_device(device_id)?;
    let supported = device
        .default_input_config()
        .map_err(|e| CaptureError::Device(e.to_string()))?;
    let rate = supported.sample_rate();
    let channels = usize::from(supported.channels()).max(1);
    let (producer, consumer) = rtrb::RingBuffer::new(rate as usize * RING_SECS);
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, config, channels, producer, failed),
        SampleFormat::I16 => build::<i16>(&device, config, channels, producer, failed),
        SampleFormat::I32 => build::<i32>(&device, config, channels, producer, failed),
        SampleFormat::U16 => build::<u16>(&device, config, channels, producer, failed),
        other => {
            return Err(CaptureError::Device(format!(
                "unsupported sample format {other:?}"
            )));
        }
    }?;
    stream.play().map_err(|e| CaptureError::Device(e.to_string()))?;
    Ok((stream, rate, consumer))
}

/// Errors after which the stream keeps delivering audio, so capture must not stop.
fn is_glitch(kind: cpal::ErrorKind) -> bool {
    matches!(
        kind,
        cpal::ErrorKind::Xrun | cpal::ErrorKind::DeviceChanged | cpal::ErrorKind::RealtimeDenied
    )
}

fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    channels: usize,
    mut producer: rtrb::Producer<f32>,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream, CaptureError>
where
    T: SizedSample + Send + 'static,
    f32: FromSample<T>,
{
    let on_data = move |data: &[T], _: &cpal::InputCallbackInfo| {
        for frame in data.chunks(channels) {
            let sum: f32 = frame.iter().map(|s| s.to_sample::<f32>()).sum();
            let _ = producer.push(sum / channels as f32);
        }
    };
    let on_error = move |e: cpal::Error| {
        if is_glitch(e.kind()) {
            log::warn!("microphone glitch: {e}");
            return;
        }
        log::error!("microphone stream error: {e}");
        failed.store(true, Ordering::Relaxed);
    };
    device
        .build_input_stream(config, on_data, on_error, None)
        .map_err(|e| CaptureError::Device(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xrun_is_a_glitch_but_a_lost_device_is_fatal() {
        assert!(is_glitch(cpal::ErrorKind::Xrun));
        assert!(is_glitch(cpal::ErrorKind::DeviceChanged));
        assert!(!is_glitch(cpal::ErrorKind::DeviceNotAvailable));
        assert!(!is_glitch(cpal::ErrorKind::StreamInvalidated));
    }
}
