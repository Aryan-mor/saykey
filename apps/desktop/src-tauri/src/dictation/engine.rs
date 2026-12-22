//! The engine thread: runs one recording at a time, then post-processes, inserts and records it.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use crossbeam_channel::{Receiver, Sender, unbounded};
use saykey_core::dictation::controller::{AudioInput, EouConfig, Outcome, UtteranceConfig, run_utterance};
use saykey_core::dictation::hud::HudEvent;
use saykey_core::history::repo::NewEntry;
use saykey_core::lid::decision::prior_from_counts;
use saykey_core::postproc::assemble::assemble;
use saykey_core::postproc::commands::contains_command;
use saykey_core::postproc::pipeline::process;
use saykey_core::settings::limits;
use saykey_core::settings::schema::Settings;
use saykey_core::sync::lock;
use saykey_platform::system;

use super::JobFlags;
use super::insert::{Delivered, deliver};
use crate::state::{AppState, LastTranscript};

/// One recording for the engine.
pub struct Job {
    /// From `Dictation::begin`.
    pub id: u64,
    pub audio: Receiver<AudioInput>,
    pub flags: Arc<JobFlags>,
    /// The app dictated into; `None` for Saykey itself.
    pub app_exe: Option<String>,
    /// The language chosen for that app; `None` detects it.
    pub pinned: Option<String>,
}

pub fn spawn(state: Arc<AppState>, jobs: Receiver<Job>) {
    std::thread::Builder::new()
        .name("saykey-engine".into())
        .spawn(move || {
            for job in &jobs {
                run_job(&state, &job);
                state.dictation.ended(job.id);
                state.refresh_status();
            }
        })
        .map_err(|e| log::error!("engine thread: {e}"))
        .ok();
}

/// A channel for queuing jobs.
pub fn channel() -> (Sender<Job>, Receiver<Job>) {
    unbounded()
}

/// The first guess while detecting: the app's usual language, else the last used, else the first.
fn likely_language(state: &AppState, settings: &Settings, app_exe: Option<&str>) -> String {
    let langs = &settings.languages.selected;
    let memory = lock(&state.langs);
    let by_app = app_exe.and_then(|exe| memory.by_app.get(exe));
    by_app
        .or(memory.last.as_ref())
        .filter(|l| langs.contains(l))
        .or_else(|| langs.first())
        .cloned()
        .unwrap_or_default()
}

fn utterance_config(state: &AppState, settings: &Settings, job: &Job) -> UtteranceConfig {
    let app_exe = job.app_exe.as_deref();
    let start_lang = job
        .pinned
        .clone()
        .unwrap_or_else(|| likely_language(state, settings, app_exe));
    let prior = app_exe
        .zip(state.history.as_ref())
        .and_then(|(exe, h)| h.lang_counts(exe).ok())
        .filter(|c| !c.is_empty())
        .map(|c| prior_from_counts(&c, &settings.languages.selected));
    let hk = &settings.hotkey;
    UtteranceConfig {
        routing: state.plan().routing,
        langs: settings.languages.selected.clone(),
        start_lang,
        pinned: job.pinned.is_some(),
        prior,
        lid_confidence: settings.languages.lid_confidence,
        beam: settings.advanced.beam as usize,
        low_cpu: settings.advanced.low_cpu_on_battery && system::on_battery(),
        eou: hk.eou_auto_stop.then(|| EouConfig {
            min_p: limits::EOU_MIN_P,
            silence_secs: hk.eou_silence_ms as f32 / 1000.0,
        }),
        commands: settings.voice_commands.clone(),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn remember(state: &AppState, settings: &Settings, text: &str, lang: &str, app_exe: Option<&str>, secs: f32) {
    *lock(&state.last) = Some(LastTranscript {
        text: text.to_string(),
    });
    let mut memory = lock(&state.langs);
    memory.last = Some(lang.to_string());
    if let Some(exe) = app_exe {
        memory.by_app.insert(exe.to_string(), lang.to_string());
    }
    drop(memory);
    if settings.history.retention.days() == Some(0) {
        return;
    }
    if let Some(h) = &state.history {
        let entry = NewEntry {
            created_at: now_ms(),
            text,
            lang,
            app: app_exe,
            duration_ms: (secs * 1000.0) as u32,
        };
        if let Err(e) = h.insert(&entry) {
            log::warn!("history not saved: {e}");
        }
    }
}

fn run_job(state: &Arc<AppState>, job: &Job) {
    let settings = state.settings();
    let cfg = utterance_config(state, &settings, job);
    let lid = state.residency.lid();
    let outcome = run_utterance(
        &cfg,
        state.residency.as_ref(),
        lid.as_deref(),
        &job.audio,
        &mut |e| state.hud.emit(e),
    );
    log::info!("dictation ended: {}", outcome_summary(&outcome));
    if !job.flags.by_user.load(Ordering::Relaxed) {
        lock(&state.machine).reset();
    }
    let event = match lock(&job.flags.mic_error).take() {
        Some(message) => HudEvent::Error { message },
        None => outcome_event(state, &settings, job, outcome),
    };
    state.hud.emit(event);
}

/// What a recording produced, without the words (logs must not hold what the user said).
fn outcome_summary(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Text {
            words,
            lang,
            audio_secs,
        } => format!("{} words in {lang} from {audio_secs:.1} s", words.len()),
        Outcome::NoSpeech => "no speech".into(),
        Outcome::Cancelled => "cancelled".into(),
        Outcome::Failed(message) => format!("failed: {message}"),
    }
}

fn outcome_event(state: &AppState, settings: &Settings, job: &Job, outcome: Outcome) -> HudEvent {
    match outcome {
        Outcome::Text {
            words,
            lang,
            audio_secs,
        } => {
            let commands = &settings.voice_commands;
            let text = process(&words, &lang, &settings.text, commands, &settings.dictionary);
            if text.trim().is_empty() {
                if contains_command(&assemble(&words), &commands.delete_sentence) {
                    HudEvent::Cancelled
                } else {
                    HudEvent::NoSpeech
                }
            } else {
                let delivered = deliver(state, &text);
                remember(state, settings, &text, &lang, job.app_exe.as_deref(), audio_secs);
                match delivered {
                    Delivered::Inserted => HudEvent::Inserted { text },
                    Delivered::Copied(reason) => {
                        log::info!("transcript copied, not inserted: {reason:?}");
                        HudEvent::Copied { reason }
                    }
                }
            }
        }
        Outcome::NoSpeech => HudEvent::NoSpeech,
        Outcome::Cancelled if job.flags.silent.load(Ordering::Relaxed) => HudEvent::Hidden,
        Outcome::Cancelled => HudEvent::Cancelled,
        Outcome::Failed(message) => {
            log::error!("dictation failed: {message}");
            HudEvent::Error {
                message: "Model missing. Open Settings".into(),
            }
        }
    }
}
