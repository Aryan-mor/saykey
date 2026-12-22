//! Every tunable limit and default in one place.

use std::ops::RangeInclusive;

/// Hold threshold: a chord held shorter than this is a tap (hands-free toggle).
pub const HOLD_THRESHOLD_MS: RangeInclusive<u32> = 150..=500;
pub const DEFAULT_HOLD_THRESHOLD_MS: u32 = 250;
/// Left and right mouse buttons pressed within this time count as pressed together.
pub const MOUSE_CHORD_WINDOW_MS: u32 = 100;

/// Longest single utterance; recording finishes automatically after this.
pub const MAX_UTTERANCE_SECS: u32 = 300;
/// Audio kept after the chord is released so the last phoneme is not cut.
pub const RELEASE_TAIL_MS: u64 = 100;

/// Below this much speech, language ID is skipped and the prior language is used.
pub const LID_MIN_SPEECH_SECS: f32 = 0.5;
/// Cumulative speech at which language ID decides (first check, then re-checks while ambiguous).
pub const LID_CHECKPOINTS_SECS: [f32; 3] = [1.0, 2.0, 3.0];
/// Confidence the top language needs before a cross-pack switch.
pub const LID_CONFIDENCE: RangeInclusive<f32> = 0.5..=0.99;
pub const DEFAULT_LID_CONFIDENCE: f32 = 0.80;
/// Margin between the top two languages before a cross-pack switch.
pub const LID_SWITCH_MARGIN: f32 = 0.30;
/// Exponents of the language-ID / per-app prior blend: p ∝ `p_lid^LID_WEIGHT` · `prior^PRIOR_WEIGHT`.
pub const LID_WEIGHT: f32 = 0.8;
pub const PRIOR_WEIGHT: f32 = 0.2;
/// How many recent history entries of an app form its language prior.
pub const PRIOR_HISTORY_ENTRIES: u32 = 50;

/// End-of-utterance probability that finishes a hands-free recording.
pub const EOU_MIN_P: f32 = 0.85;
pub const EOU_SILENCE_MS: RangeInclusive<u32> = 500..=5000;
pub const DEFAULT_EOU_SILENCE_MS: u32 = 1500;

/// Silence after a spoken cancel phrase before it takes effect, so talking on keeps the recording.
pub const CANCEL_PHRASE_SILENCE_SECS: f32 = 0.8;
/// Phrases per spoken command.
pub const VOICE_PHRASES_MAX: usize = 10;
pub const VOICE_PHRASE_MAX_CHARS: usize = 60;

/// HUD preview updates are throttled to about 30 Hz.
pub const PREVIEW_MIN_INTERVAL_MS: u64 = 33;
/// One waveform bar per this many milliseconds of audio.
pub const LEVEL_WINDOW_MS: u32 = 20;
/// Bars kept in the HUD waveform.
pub const LEVEL_BARS: usize = 24;

pub const CLIPBOARD_RESTORE_DELAY_MS: RangeInclusive<u32> = 100..=1000;
pub const DEFAULT_CLIPBOARD_RESTORE_DELAY_MS: u32 = 250;
/// Above this size the clipboard is not snapshotted (and so not restored).
pub const CLIPBOARD_SNAPSHOT_MAX_BYTES: usize = 32 * 1024 * 1024;
pub const CLIPBOARD_OPEN_RETRIES: u32 = 10;
pub const CLIPBOARD_RETRY_DELAY_MS: u64 = 10;
/// How long insertion waits for the user to release modifier keys before sending synthetic key-ups.
pub const MODIFIER_RELEASE_WAIT_MS: u64 = 150;
/// Lets the target handle the paste before the space after it is typed.
pub const PASTE_SETTLE_MS: u64 = 30;
/// UTF-16 units per `SendInput` batch when typing.
pub const TYPE_BATCH_UNITS: usize = 64;

pub const DOWNLOAD_PARALLEL: usize = 2;
pub const DOWNLOAD_MAX_RETRIES: u32 = 5;
pub const DOWNLOAD_BACKOFF_BASE_MS: u64 = 1000;
pub const DOWNLOAD_CONNECT_TIMEOUT_SECS: u64 = 20;

pub const THREADS: RangeInclusive<u32> = 1..=16;
pub const DEFAULT_THREADS: u32 = 4;
pub const BATTERY_THREADS: u32 = 2;
pub const BEAM: RangeInclusive<u32> = 1..=8;
pub const DEFAULT_BEAM: u32 = 4;

/// Low-memory residency unloads every pack after this much idle time.
pub const LOW_MEMORY_IDLE_UNLOAD_SECS: u64 = 300;
/// Machines with at least this much RAM default to keeping every pack loaded.
pub const KEEP_ALL_MIN_RAM_GIB: u64 = 16;

/// Pack-selection quality estimate when a pack has no published WER for a language.
pub const UNKNOWN_WER_DEDICATED: f32 = 8.0;
pub const UNKNOWN_WER_MULTI: f32 = 10.0;
/// More candidate packs than this are not enumerated (2^n subsets).
pub const MAX_SELECTION_CANDIDATES: usize = 14;

pub const MAX_LANGUAGES: usize = 8;
pub const DICTIONARY_MAX_ENTRIES: usize = 2000;
pub const DICTIONARY_FIELD_MAX_CHARS: usize = 200;
pub const APP_RULES_MAX: usize = 200;
/// Apps with a remembered language; the oldest choice goes first.
pub const APP_LANGUAGES_MAX: usize = 200;
pub const HISTORY_PAGE_MAX: u32 = 200;
