//! Microphone capture, resampling to 16 kHz mono, levels and the utterance buffer.

pub mod capture;
pub mod levels;
pub mod resample;
pub mod ring;

/// The sample rate everything downstream of capture uses.
pub const TARGET_RATE: u32 = 16_000;
