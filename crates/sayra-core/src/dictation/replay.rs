//! Feeding the buffered utterance into a fresh session after a cross-pack switch.

use crate::asr::engine::AsrSession;
use crate::asr::events::AsrEvent;
use crate::audio::TARGET_RATE;

/// Pushes `audio` in one-second pieces; returns every event in order.
pub fn replay(session: &mut dyn AsrSession, audio: &[f32]) -> Vec<AsrEvent> {
    audio
        .chunks(TARGET_RATE as usize)
        .flat_map(|chunk| session.push(chunk))
        .collect()
}
