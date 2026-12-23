//! The utterance lifecycle: start a session in the most likely pack, let language ID confirm or
//! switch packs (replaying the buffered audio), stream previews, then finish.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;

use super::hud::HudEvent;
use super::replay::replay;
use crate::asr::engine::{AsrEngine, AsrSession, EngineProvider, SessionOptions};
use crate::asr::events::{AsrEvent, Word};
use crate::asr::session::{Preview, Transcript};
use crate::audio::TARGET_RATE;
use crate::audio::ring::UtteranceBuffer;
use crate::catalog::manifest::Catalog;
use crate::catalog::routing::Routing;
use crate::lid::decision::{LidDecision, blend, decide, final_choice};
use crate::lid::detector::LanguageId;
use crate::postproc::assemble::{assemble, join_words};
use crate::postproc::commands::{contains_command, delete_sentences, ends_with_command};
use crate::settings::limits;
use crate::settings::schema::VoiceCommands;

/// Audio and control messages for a running utterance.
#[derive(Clone, Debug, PartialEq)]
pub enum AudioInput {
    /// 16 kHz mono samples.
    Samples(Vec<f32>),
    /// Recording continues hands-free: end-of-utterance may finish it.
    HandsFree,
    /// The user chose a language mid-utterance: restart in it, or detect it again with `None`.
    Pin(Option<String>),
    End,
    Cancel,
}

#[derive(Clone, Copy, Debug)]
pub struct EouConfig {
    pub min_p: f32,
    pub silence_secs: f32,
}

#[derive(Clone, Debug)]
pub struct UtteranceConfig {
    pub routing: Routing,
    /// The user's languages, in order.
    pub langs: Vec<String>,
    /// The language to start in (pinned, the app's last, or the last used).
    pub start_lang: String,
    /// `start_lang` is pinned: no language ID, one language only.
    pub pinned: bool,
    pub prior: Option<BTreeMap<String, f32>>,
    pub lid_confidence: f32,
    pub beam: usize,
    pub low_cpu: bool,
    /// End-of-utterance auto-stop in hands-free mode; `None` disables it.
    pub eou: Option<EouConfig>,
    pub commands: VoiceCommands,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Text {
        words: Vec<Word>,
        lang: String,
        audio_secs: f32,
    },
    NoSpeech,
    Cancelled,
    Failed(String),
}

/// Language-ID audio is not checked past this point; the running pack is kept.
const LID_MAX_AUDIO_SECS: f32 = 30.0;
/// New audio between language-ID checks.
const LID_CHECK_EVERY_SECS: f32 = 0.25;

struct Running {
    pack: String,
    session: Box<dyn AsrSession>,
}

struct Utterance<'a> {
    cfg: &'a UtteranceConfig,
    engines: &'a dyn EngineProvider,
    lid: Option<&'a dyn LanguageId>,
    emit: &'a mut dyn FnMut(HudEvent),
    running: Running,
    transcript: Transcript,
    ring: UtteranceBuffer,
    lid_settled: bool,
    next_checkpoint: usize,
    checked_at: usize,
    chip: Option<String>,
    hands_free: bool,
    dirty: bool,
    last_preview: Option<Instant>,
}

fn base_lang(code: &str) -> String {
    code.split(['_', '-']).next().unwrap_or(code).to_ascii_lowercase()
}

fn rtl(lang: Option<&str>) -> bool {
    lang.is_some_and(|l| Catalog::embedded().is_rtl(l))
}

/// Whether the full-context pass wrote words (the streaming tail alone does not detect a language).
fn has_recognized_words(e: &AsrEvent) -> bool {
    match e {
        AsrEvent::Commit(w) | AsrEvent::Replace(w) | AsrEvent::Partial { open: w, .. } => !w.is_empty(),
        AsrEvent::Language(_) | AsrEvent::Eou { .. } => false,
    }
}

fn start_session(
    engines: &dyn EngineProvider,
    cfg: &UtteranceConfig,
    pack: &str,
    lang: &str,
    pinned: bool,
) -> Result<Running, String> {
    let engine: Arc<dyn AsrEngine> = engines.engine(pack)?;
    let langs = if pinned {
        vec![lang.to_string()]
    } else {
        cfg.routing.session_langs(pack).to_vec()
    };
    let opts = SessionOptions {
        start_lang: lang.to_string(),
        beam: cfg.beam,
        low_cpu: cfg.low_cpu,
    };
    Ok(Running {
        pack: pack.to_string(),
        session: engine.start(&langs, opts),
    })
}

impl Utterance<'_> {
    fn apply(&mut self, events: Vec<AsrEvent>) {
        for e in events {
            if let AsrEvent::Language(l) = &e {
                let lang = base_lang(l);
                (self.emit)(HudEvent::Language {
                    rtl: rtl(Some(&lang)),
                    lang: lang.clone(),
                    switched: false,
                });
                self.chip = Some(lang);
            }
            let recognized = has_recognized_words(&e);
            self.dirty |= self.transcript.apply(e);
            if recognized {
                self.show_detected();
            }
        }
    }

    /// The session picks among its languages on each full-context pass, so its first words settle
    /// what until then was only the starting guess.
    fn show_detected(&mut self) {
        if self.chip.is_some() || !self.lid_settled {
            return;
        }
        let lang = base_lang(&self.running.session.lang());
        (self.emit)(HudEvent::Language {
            rtl: rtl(Some(&lang)),
            lang: lang.clone(),
            switched: false,
        });
        self.chip = Some(lang);
    }

    /// The transcript as it will be written: sentences deleted by voice are already gone.
    fn preview(&self) -> Preview {
        let p = self.transcript.preview();
        let phrases = &self.cfg.commands.delete_sentence;
        let heard = join_words(&self.transcript.recognized_words());
        if !contains_command(&heard, phrases) {
            return p;
        }
        Preview {
            committed: delete_sentences(&heard, phrases, &base_lang(&self.running.session.lang())),
            open: String::new(),
            tail: p.tail,
        }
    }

    fn emit_preview(&mut self, force: bool) {
        let due = self
            .last_preview
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(limits::PREVIEW_MIN_INTERVAL_MS));
        if !self.dirty || !(due || force) {
            return;
        }
        let p = self.preview();
        let lang = self.chip.clone();
        (self.emit)(HudEvent::Preview {
            committed: p.committed,
            open: p.open,
            tail: p.tail,
            rtl: rtl(Some(&base_lang(&self.running.session.lang()))),
            lang,
        });
        self.dirty = false;
        self.last_preview = Some(Instant::now());
    }

    /// Starts over in `lang`'s pack with the audio heard so far.
    fn restart(&mut self, lang: &str, pinned: bool) -> Result<(), String> {
        let pack = self
            .cfg
            .routing
            .pack_for(lang)
            .ok_or("no pack for language")?
            .to_string();
        log::info!("switching to {lang} ({pack}), pinned: {pinned}");
        let mut running = start_session(self.engines, self.cfg, &pack, lang, pinned)?;
        self.transcript = Transcript::new();
        let events = replay(running.session.as_mut(), self.ring.samples());
        self.running = running;
        self.dirty = true;
        self.apply(events);
        self.emit_preview(true);
        Ok(())
    }

    fn switch_to(&mut self, lang: &str) -> Result<(), String> {
        self.chip = Some(lang.to_string());
        (self.emit)(HudEvent::Language {
            lang: lang.to_string(),
            switched: true,
            rtl: rtl(Some(lang)),
        });
        self.restart(lang, false)
    }

    fn pin(&mut self, lang: Option<String>) -> Result<(), String> {
        (self.emit)(HudEvent::Pinned {
            rtl: rtl(lang.as_deref()),
            lang: lang.clone(),
        });
        self.chip.clone_from(&lang);
        self.lid_settled = lang.is_some() || self.lid.is_none();
        self.next_checkpoint = 0;
        self.checked_at = 0;
        let pinned = lang.is_some();
        let start = lang.unwrap_or_else(|| base_lang(&self.running.session.lang()));
        self.restart(&start, pinned)
    }

    /// Language-ID probabilities over the speech heard so far, blended with the app prior.
    fn lid_probs(&self, lid: &dyn LanguageId, speech: &[f32]) -> Vec<(String, f32)> {
        let first_30s = &speech[..speech.len().min(30 * TARGET_RATE as usize)];
        blend(&lid.predict(first_30s, &self.cfg.langs), self.cfg.prior.as_ref())
    }

    fn check_language(&mut self) -> Result<(), String> {
        let Some(lid) = self.lid else { return Ok(()) };
        let len = self.ring.samples().len();
        let step = (LID_CHECK_EVERY_SECS * TARGET_RATE as f32) as usize;
        if self.lid_settled || len < self.checked_at + step {
            return Ok(());
        }
        self.checked_at = len;
        if self.ring.secs(TARGET_RATE) > LID_MAX_AUDIO_SECS {
            self.lid_settled = true;
            return Ok(());
        }
        let Some(&checkpoint) = limits::LID_CHECKPOINTS_SECS.get(self.next_checkpoint) else {
            return Ok(());
        };
        let speech = lid.speech(self.ring.samples());
        if (speech.len() as f32 / TARGET_RATE as f32) < checkpoint {
            return Ok(());
        }
        self.next_checkpoint += 1;
        let probs = self.lid_probs(lid, &speech);
        match decide(
            &probs,
            &self.running.pack,
            &self.cfg.routing,
            self.cfg.lid_confidence,
        ) {
            LidDecision::Keep => {
                self.lid_settled = true;
                if self.chip.is_none()
                    && let Some((top, _)) = probs.first()
                {
                    (self.emit)(HudEvent::Language {
                        lang: top.clone(),
                        switched: false,
                        rtl: rtl(Some(top)),
                    });
                    self.chip = Some(top.clone());
                }
                Ok(())
            }
            LidDecision::Switch(lang) => {
                self.lid_settled = true;
                self.switch_to(&lang)
            }
            LidDecision::Ambiguous => Ok(()),
        }
    }

    /// At release: short or still-ambiguous utterances get one last language-ID look.
    fn settle_language(&mut self) -> Result<(), String> {
        let Some(lid) = self.lid else { return Ok(()) };
        if self.lid_settled {
            return Ok(());
        }
        let speech = lid.speech(self.ring.samples());
        if (speech.len() as f32 / TARGET_RATE as f32) < limits::LID_MIN_SPEECH_SECS {
            return Ok(());
        }
        let probs = self.lid_probs(lid, &speech);
        let target = if self.next_checkpoint == 0 {
            match decide(
                &probs,
                &self.running.pack,
                &self.cfg.routing,
                self.cfg.lid_confidence,
            ) {
                LidDecision::Switch(l) => Some(l),
                LidDecision::Keep | LidDecision::Ambiguous => None,
            }
        } else {
            final_choice(&probs, &self.running.pack, &self.cfg.routing)
        };
        match target {
            Some(lang) => self.switch_to(&lang),
            None => Ok(()),
        }
    }

    fn end_of_utterance(&self) -> bool {
        let (Some(eou), true) = (self.cfg.eou, self.hands_free) else {
            return false;
        };
        let Some((_, p)) = self.transcript.last_eou() else {
            return false;
        };
        p >= eou.min_p && self.silence_secs() >= eou.silence_secs && !self.transcript.is_empty()
    }

    fn silence_secs(&self) -> f32 {
        self.ring.secs(TARGET_RATE) - self.transcript.last_word_end()
    }

    /// The last thing said is a cancel phrase.
    fn cancel_said(&self) -> bool {
        let phrases = &self.cfg.commands.cancel;
        !phrases.is_empty() && ends_with_command(&assemble(&self.transcript.final_words()), phrases)
    }

    /// Handles samples; returns true when the utterance should end.
    fn on_samples(&mut self, pcm: &[f32]) -> Result<bool, String> {
        let room = self.ring.push(pcm);
        let events = self.running.session.push(pcm);
        self.apply(events);
        self.check_language()?;
        self.emit_preview(false);
        Ok(!room || self.end_of_utterance())
    }

    fn finish(mut self) -> Outcome {
        (self.emit)(HudEvent::Processing);
        if let Err(e) = self.settle_language() {
            log::warn!("late language switch failed: {e}");
        }
        let events = self.running.session.finish();
        self.apply(events);
        if self.transcript.is_empty() {
            return Outcome::NoSpeech;
        }
        if self.cancel_said() {
            return Outcome::Cancelled;
        }
        let lang = base_lang(&self.running.session.lang());
        Outcome::Text {
            words: self.transcript.final_words(),
            lang,
            audio_secs: self.ring.secs(TARGET_RATE),
        }
    }
}

/// Runs one utterance until `End`, `Cancel`, the end of the channel, the time limit or (hands-free) the
/// end of the utterance.
pub fn run_utterance(
    cfg: &UtteranceConfig,
    engines: &dyn EngineProvider,
    lid: Option<&dyn LanguageId>,
    rx: &Receiver<AudioInput>,
    emit: &mut dyn FnMut(HudEvent),
) -> Outcome {
    let lid = lid.filter(|_| cfg.routing.is_multi_pack());
    let Some(pack) = cfg
        .routing
        .pack_for(&cfg.start_lang)
        .or_else(|| cfg.routing.sessions.keys().next().map(String::as_str))
    else {
        return Outcome::Failed("No language model installed".into());
    };
    let running = match start_session(engines, cfg, pack, &cfg.start_lang, cfg.pinned) {
        Ok(r) => r,
        Err(e) => return Outcome::Failed(e),
    };
    let chip = cfg.pinned.then(|| cfg.start_lang.clone());
    emit(HudEvent::Listening {
        lang: chip.clone(),
        pinned: cfg.pinned,
        rtl: rtl(chip.as_deref()),
    });
    let mut u = Utterance {
        cfg,
        engines,
        lid,
        emit,
        running,
        transcript: Transcript::new(),
        ring: UtteranceBuffer::new(limits::MAX_UTTERANCE_SECS, TARGET_RATE),
        lid_settled: cfg.pinned || lid.is_none(),
        next_checkpoint: 0,
        checked_at: 0,
        chip,
        hands_free: false,
        dirty: false,
        last_preview: None,
    };
    loop {
        match rx.recv().unwrap_or(AudioInput::End) {
            AudioInput::Samples(pcm) => match u.on_samples(&pcm) {
                Ok(_) if u.silence_secs() >= limits::CANCEL_PHRASE_SILENCE_SECS && u.cancel_said() => {
                    return Outcome::Cancelled;
                }
                Ok(false) => {}
                Ok(true) => break,
                Err(e) => return Outcome::Failed(e),
            },
            AudioInput::HandsFree => {
                u.hands_free = true;
                (u.emit)(HudEvent::Locked);
            }
            AudioInput::Pin(lang) => {
                if let Err(e) = u.pin(lang) {
                    return Outcome::Failed(e);
                }
            }
            AudioInput::End => break,
            AudioInput::Cancel => return Outcome::Cancelled,
        }
    }
    u.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::unbounded;
    use std::sync::Mutex;

    /// Writes one word per second of speech (non-zero samples): its pack name and language.
    struct FakeSession {
        pack: String,
        lang: String,
        samples: usize,
        speech: usize,
        words: usize,
    }

    impl AsrSession for FakeSession {
        fn push(&mut self, pcm: &[f32]) -> Vec<AsrEvent> {
            self.samples += pcm.len();
            self.speech += pcm.iter().filter(|s| **s != 0.0).count();
            let due = self.speech / TARGET_RATE as usize;
            let mut out = Vec::new();
            while self.words < due {
                self.words += 1;
                let mut word = Word::new(format!("{}:{}", self.pack, self.lang), false);
                word.end = self.samples as f32 / TARGET_RATE as f32;
                out.push(AsrEvent::Commit(vec![word]));
            }
            out
        }
        fn finish(&mut self) -> Vec<AsrEvent> {
            Vec::new()
        }
        fn lang(&self) -> String {
            self.lang.clone()
        }
    }

    struct FakeEngine(String);
    impl AsrEngine for FakeEngine {
        fn langs(&self) -> Vec<String> {
            Vec::new()
        }
        fn start(&self, _: &[String], o: SessionOptions) -> Box<dyn AsrSession> {
            Box::new(FakeSession {
                pack: self.0.clone(),
                lang: o.start_lang,
                samples: 0,
                speech: 0,
                words: 0,
            })
        }
    }

    #[derive(Default)]
    struct Engines(Mutex<Vec<String>>);
    impl EngineProvider for Engines {
        fn engine(&self, pack: &str) -> Result<Arc<dyn AsrEngine>, String> {
            self.0.lock().unwrap().push(pack.to_string());
            Ok(Arc::new(FakeEngine(pack.to_string())))
        }
    }

    /// Every sample is speech; always says `lang` with probability `p`.
    struct FakeLid(&'static str, f32);
    impl LanguageId for FakeLid {
        fn speech(&self, pcm: &[f32]) -> Vec<f32> {
            pcm.to_vec()
        }
        fn predict(&self, _: &[f32], allowed: &[String]) -> Vec<(String, f32)> {
            let rest = (1.0 - self.1) / (allowed.len() - 1) as f32;
            let mut v: Vec<(String, f32)> = allowed
                .iter()
                .map(|l| (l.clone(), if l == self.0 { self.1 } else { rest }))
                .collect();
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
            v
        }
    }

    fn config(start: &str) -> UtteranceConfig {
        let langs: Vec<String> = ["en", "fa", "de"].map(String::from).to_vec();
        let routes = [("en", "en-fa"), ("fa", "en-fa"), ("de", "fr-de")]
            .iter()
            .map(|(l, p)| ((*l).to_string(), (*p).to_string()))
            .collect();
        UtteranceConfig {
            routing: Routing::new(routes, &langs),
            langs,
            start_lang: start.into(),
            pinned: false,
            prior: None,
            lid_confidence: 0.8,
            beam: 1,
            low_cpu: false,
            eou: None,
            commands: VoiceCommands::default(),
        }
    }

    fn run(
        cfg: &UtteranceConfig,
        lid: Option<&dyn LanguageId>,
        inputs: Vec<AudioInput>,
    ) -> (Outcome, Vec<HudEvent>, Vec<String>) {
        let (tx, rx) = unbounded();
        for i in inputs {
            tx.send(i).unwrap();
        }
        drop(tx);
        let engines = Engines::default();
        let mut events = Vec::new();
        let outcome = run_utterance(cfg, &engines, lid, &rx, &mut |e| events.push(e));
        let loaded = engines.0.lock().unwrap().clone();
        (outcome, events, loaded)
    }

    fn secs(n: f32) -> Vec<AudioInput> {
        (0..(n * 4.0) as usize)
            .map(|_| AudioInput::Samples(vec![0.1; TARGET_RATE as usize / 4]))
            .collect()
    }

    fn silence(n: f32) -> AudioInput {
        AudioInput::Samples(vec![0.0; (n * TARGET_RATE as f32) as usize])
    }

    fn config_with_commands(delete_sentence: &[&str], cancel: &[&str]) -> UtteranceConfig {
        let list = |phrases: &[&str]| phrases.iter().map(|p| (*p).to_string()).collect();
        UtteranceConfig {
            commands: VoiceCommands {
                delete_sentence: list(delete_sentence),
                cancel: list(cancel),
            },
            ..config("en")
        }
    }

    fn text(o: &Outcome) -> Vec<String> {
        match o {
            Outcome::Text { words, .. } => words.iter().map(|w| w.text.clone()).collect(),
            other => panic!("expected text, got {other:?}"),
        }
    }

    #[test]
    fn confident_switch_replays_into_the_other_pack() {
        let mut inputs = secs(3.0);
        inputs.push(AudioInput::End);
        let lid = FakeLid("de", 0.95);
        let (o, events, loaded) = run(&config("en"), Some(&lid), inputs);
        assert_eq!(loaded, ["en-fa", "fr-de"]);
        assert_eq!(text(&o), ["fr-de:de", "fr-de:de", "fr-de:de"]);
        assert!(events.contains(&HudEvent::Language {
            lang: "de".into(),
            switched: true,
            rtl: false
        }));
        assert!(matches!(o, Outcome::Text { ref lang, .. } if lang == "de"));
    }

    #[test]
    fn same_pack_language_keeps_running() {
        let mut inputs = secs(2.0);
        inputs.push(AudioInput::End);
        let lid = FakeLid("fa", 0.9);
        let (o, events, loaded) = run(&config("en"), Some(&lid), inputs);
        assert_eq!(loaded, ["en-fa"]);
        assert_eq!(text(&o).len(), 2);
        assert!(events.contains(&HudEvent::Language {
            lang: "fa".into(),
            switched: false,
            rtl: true
        }));
    }

    #[test]
    fn ambiguous_is_settled_at_finish() {
        let mut inputs = secs(4.0);
        inputs.push(AudioInput::End);
        let lid = FakeLid("de", 0.6);
        let (o, _, loaded) = run(&config("en"), Some(&lid), inputs);
        assert_eq!(loaded, ["en-fa", "fr-de"]);
        assert_eq!(text(&o)[0], "fr-de:de");
    }

    #[test]
    fn pinned_language_never_switches() {
        let mut cfg = config("en");
        cfg.pinned = true;
        let mut inputs = secs(2.0);
        inputs.push(AudioInput::End);
        let lid = FakeLid("de", 0.99);
        let (o, events, loaded) = run(&cfg, Some(&lid), inputs);
        assert_eq!(loaded, ["en-fa"]);
        assert_eq!(text(&o)[0], "en-fa:en");
        assert_eq!(
            events[0],
            HudEvent::Listening {
                lang: Some("en".into()),
                pinned: true,
                rtl: false
            }
        );
    }

    #[test]
    fn pin_mid_utterance_restarts_in_that_language() {
        let mut inputs = secs(1.0);
        inputs.push(AudioInput::Pin(Some("de".into())));
        inputs.extend(secs(1.0));
        inputs.push(AudioInput::End);
        let (o, _, loaded) = run(&config("en"), None, inputs);
        assert_eq!(loaded, ["en-fa", "fr-de"]);
        assert_eq!(text(&o), ["fr-de:de", "fr-de:de"]);
    }

    #[test]
    fn auto_shows_a_language_only_once_words_are_recognized() {
        let mut cfg = config("fa");
        cfg.langs = vec!["en".into(), "fa".into()];
        cfg.routing = Routing::new(
            [("en", "en-fa"), ("fa", "en-fa")]
                .map(|(l, p)| (l.to_string(), p.to_string()))
                .into(),
            &cfg.langs,
        );
        let mut inputs = secs(1.0);
        inputs.push(AudioInput::End);
        let (_, events, _) = run(&cfg, None, inputs);
        assert_eq!(
            events[..2],
            [
                HudEvent::Listening {
                    lang: None,
                    pinned: false,
                    rtl: false
                },
                HudEvent::Language {
                    lang: "fa".into(),
                    switched: false,
                    rtl: true
                }
            ]
        );
    }

    #[test]
    fn back_to_auto_mid_utterance_detects_again() {
        let mut cfg = config("en");
        cfg.pinned = true;
        let mut inputs = secs(1.0);
        inputs.push(AudioInput::Pin(None));
        inputs.extend(secs(2.0));
        inputs.push(AudioInput::End);
        let lid = FakeLid("de", 0.95);
        let (o, events, loaded) = run(&cfg, Some(&lid), inputs);
        assert!(events.contains(&HudEvent::Pinned {
            lang: None,
            rtl: false
        }));
        assert_eq!(loaded, ["en-fa", "en-fa", "fr-de"]);
        assert!(matches!(o, Outcome::Text { ref lang, .. } if lang == "de"));
    }

    #[test]
    fn a_cancel_phrase_and_a_pause_cancel_while_recording() {
        let mut inputs = secs(2.0);
        inputs.push(silence(1.0));
        let (o, events, _) = run(&config_with_commands(&[], &["en fa en"]), None, inputs);
        assert_eq!(o, Outcome::Cancelled);
        assert!(!events.contains(&HudEvent::Processing));
    }

    #[test]
    fn a_cancel_phrase_right_before_the_end_cancels() {
        let mut inputs = secs(1.0);
        inputs.push(AudioInput::End);
        let (o, events, _) = run(&config_with_commands(&[], &["en fa en"]), None, inputs);
        assert_eq!(o, Outcome::Cancelled);
        assert!(events.contains(&HudEvent::Processing));
    }

    #[test]
    fn a_pause_after_other_words_keeps_recording() {
        for cancel in [&["stop it"][..], &[]] {
            let mut inputs = secs(1.0);
            inputs.push(silence(1.0));
            inputs.extend(secs(1.0));
            inputs.push(AudioInput::End);
            let (o, ..) = run(&config_with_commands(&[], cancel), None, inputs);
            assert_eq!(text(&o).len(), 2);
        }
    }

    #[test]
    fn the_preview_drops_a_deleted_sentence() {
        let mut inputs = secs(1.0);
        inputs.push(AudioInput::End);
        let (_, events, _) = run(&config_with_commands(&["en fa en"], &[]), None, inputs);
        let shown = events.iter().find_map(|e| match e {
            HudEvent::Preview { committed, .. } => Some(committed.as_str()),
            _ => None,
        });
        assert_eq!(shown, Some(""));
    }

    #[test]
    fn cancel_and_silence() {
        let (o, ..) = run(
            &config("en"),
            None,
            vec![AudioInput::Samples(vec![0.0; 100]), AudioInput::Cancel],
        );
        assert_eq!(o, Outcome::Cancelled);
        let (o, ..) = run(
            &config("en"),
            None,
            vec![AudioInput::Samples(vec![0.0; 100]), AudioInput::End],
        );
        assert_eq!(o, Outcome::NoSpeech);
    }
}
