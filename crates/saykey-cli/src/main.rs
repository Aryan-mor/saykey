//! Saykey developer tool. Every command takes the models root (`%LOCALAPPDATA%\Saykey\models` in the app).
//!
//! ```text
//! saykey-cli install    <root> <langs>            select packs for en,fa,de and download/verify/install them
//! saykey-cli info       <root> <pack>             model languages, chunk size, language-ID codes
//! saykey-cli bench      <root> <pack> <wav> [n] [beam]  load time, RAM, real-time factor with n threads
//! saykey-cli transcribe <root> <langs> <wav> [pin] [delete] [cancel]  the full dictation path, as the app
//!                       runs it, with a phrase for each spoken command
//! saykey-cli lid        <root> <langs> <wav>      language-ID probabilities at 0.5 / 1 / 1.5 s of speech
//! ```

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use saykey_core::asr::engine::{AsrEngine, EngineProvider, SessionOptions};
use saykey_core::asr::tinyasr_engine::{LoadOptions, TinyAsrEngine};
use saykey_core::audio::TARGET_RATE;
use saykey_core::audio::resample::Resampler;
use saykey_core::catalog::manifest::{ArtifactKind, Catalog};
use saykey_core::catalog::select::select;
use saykey_core::dictation::controller::{AudioInput, Outcome, UtteranceConfig, run_utterance};
use saykey_core::lid::detector::LanguageId;
use saykey_core::postproc::pipeline::process;
use saykey_core::settings::schema::{ResidencyPolicy, TextSettings, VoiceCommands};
use saykey_core::store::model_store::{ArtifactState, ModelStore, ProgressFn};
use saykey_core::store::residency::{LoadConfig, Residency};

type CliResult = Result<(), String>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(String::as_str);
    let result = match (arg(0), arg(1), arg(2), arg(3)) {
        (Some("install"), Some(root), Some(langs), _) => install(root, langs),
        (Some("info"), Some(root), Some(pack), _) => info(root, pack),
        (Some("bench"), Some(root), Some(pack), Some(wav)) => {
            let num = |i: usize, d: usize| arg(i).and_then(|n| n.parse().ok()).unwrap_or(d);
            bench(root, pack, wav, num(4, 4), num(5, 4))
        }
        (Some("transcribe"), Some(root), Some(langs), Some(wav)) => {
            let phrase = |i: usize| arg(i).map(str::to_string).into_iter().collect();
            let commands = VoiceCommands {
                delete_sentence: phrase(5),
                cancel: phrase(6),
            };
            transcribe(root, langs, wav, arg(4), commands)
        }
        (Some("lid"), Some(root), Some(langs), Some(wav)) => lid(root, langs, wav),
        _ => Err("usage: see the doc comment at the top of crates/saykey-cli/src/main.rs".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn store(root: &str) -> Arc<ModelStore> {
    Arc::new(ModelStore::open(PathBuf::from(root), Catalog::embedded()))
}

fn langs_of(s: &str) -> Vec<String> {
    s.split(',')
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / 1_048_576.0
}

fn rss_mib() -> f64 {
    memory_stats::memory_stats().map_or(0.0, |m| mib(m.physical_mem as u64))
}

fn read_wav(path: &str) -> Result<Vec<f32>, String> {
    let mut reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    let spec = reader.spec();
    let channels = usize::from(spec.channels).max(1);
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().filter_map(Result::ok).collect(),
        hound::SampleFormat::Int => {
            let scale = (1i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .filter_map(Result::ok)
                .map(|s| s as f32 / scale)
                .collect()
        }
    };
    let mono: Vec<f32> = samples
        .chunks(channels)
        .map(|f| f.iter().sum::<f32>() / channels as f32)
        .collect();
    let mut out = Vec::new();
    let mut r = Resampler::new(spec.sample_rate, TARGET_RATE);
    r.process(&mono, &mut out);
    r.flush(&mut out);
    Ok(out)
}

fn install(root: &str, langs: &str) -> CliResult {
    let store = store(root);
    let catalog = store.catalog();
    let plan = select(catalog, &langs_of(langs), false);
    println!(
        "plan: {:?}  download {:.1} MiB  ram ~{:.0} MiB  missing {:?}",
        plan.packs,
        mib(plan.download_bytes),
        plan.ram_mib,
        plan.missing
    );
    let mut ids: Vec<String> = catalog.required().map(|a| a.id.clone()).collect();
    ids.extend(plan.packs.iter().cloned());
    let progress: ProgressFn = Arc::new(|s| match &s.state {
        ArtifactState::Downloading { done, total } if done == total => println!("  {} downloaded", s.id),
        ArtifactState::Installing => println!("  {} installing", s.id),
        ArtifactState::Failed { message } => println!("  {} failed: {message}", s.id),
        _ => {}
    });
    let started = Instant::now();
    store
        .ensure(&ids, &progress, &AtomicBool::new(false))
        .map_err(|e| e.to_string())?;
    println!(
        "installed {:?} in {:.1}s",
        store.installed(),
        started.elapsed().as_secs_f32()
    );
    Ok(())
}

fn residency(root: &str, threads: usize) -> Residency {
    Residency::new(
        store(root),
        LoadConfig {
            threads,
            punctuation: true,
            policy: ResidencyPolicy::KeepAll,
        },
    )
}

fn info(root: &str, pack: &str) -> CliResult {
    let res = residency(root, 4);
    let engine = res.engine(pack)?;
    println!("{pack}: languages {:?}", engine.langs());
    let store = res.store();
    let vad = store
        .read(&store.catalog().shared(ArtifactKind::Vad).ok_or("no vad")?.id)
        .map_err(|e| e.to_string())?;
    let raw = store.read(pack).map_err(|e| e.to_string())?;
    let e = TinyAsrEngine::load(&raw, &vad, None, LoadOptions { threads: 1 })?;
    println!("chunk {} ms, sample rate {TARGET_RATE}", e.chunk_ms());
    let lid_bytes = store.read("lid/tinylid").map_err(|e| e.to_string())?;
    let lid = saykey_core::lid::detector::TinyLid::load(
        &lid_bytes,
        &vad,
        1,
        std::collections::BTreeMap::default(),
    )?;
    let codes = lid.languages();
    println!(
        "tinylid: {} classes; en {} fa {} de {} pes {}",
        codes.len(),
        codes.iter().any(|c| c == "en"),
        codes.iter().any(|c| c == "fa"),
        codes.iter().any(|c| c == "de"),
        codes.iter().any(|c| c == "pes")
    );
    Ok(())
}

fn bench(root: &str, pack: &str, wav: &str, threads: usize, beam: usize) -> CliResult {
    let audio = read_wav(wav)?;
    let secs = audio.len() as f32 / TARGET_RATE as f32;
    let store = store(root);
    let vad = store.read("vad/silero").map_err(|e| e.to_string())?;
    let para = store.read("para/tinypar").map_err(|e| e.to_string())?;
    let raw = store.read(pack).map_err(|e| e.to_string())?;
    let before = rss_mib();
    let t = Instant::now();
    let engine = TinyAsrEngine::load(&raw, &vad, Some(&para), LoadOptions { threads })?;
    let load_ms = t.elapsed().as_secs_f64() * 1000.0;
    drop(raw);
    let after = rss_mib();
    let langs = engine.langs();
    let opts = SessionOptions {
        start_lang: langs[0].clone(),
        beam,
        low_cpu: false,
    };
    let mut session = engine.start(&langs[..1], opts);
    let t = Instant::now();
    let mut n_events = 0;
    for chunk in audio.chunks(TARGET_RATE as usize / 10) {
        n_events += session.push(chunk).len();
    }
    let push = t.elapsed().as_secs_f32();
    let t = Instant::now();
    n_events += session.finish().len();
    let finish_ms = t.elapsed().as_secs_f64() * 1000.0;
    let total = push + (finish_ms / 1000.0) as f32;
    println!(
        "{pack} threads={threads} beam={beam}: load {load_ms:.0} ms, RAM +{:.1} MiB, audio {secs:.1}s, streaming {:.0}x RT, finish {finish_ms:.0} ms, events {n_events}",
        after - before,
        secs / total
    );
    Ok(())
}

fn utterance_config(
    root: &str,
    langs: &[String],
    pin: Option<&str>,
    commands: VoiceCommands,
) -> (UtteranceConfig, Vec<String>) {
    let plan = select(store(root).catalog(), langs, false);
    let start = pin.map_or_else(|| langs[0].clone(), str::to_string);
    let cfg = UtteranceConfig {
        routing: plan.routing.clone(),
        langs: langs.to_vec(),
        start_lang: start,
        pinned: pin.is_some(),
        prior: None,
        lid_confidence: 0.8,
        beam: 4,
        low_cpu: false,
        eou: None,
        commands,
    };
    (cfg, plan.packs)
}

fn transcribe(root: &str, langs: &str, wav: &str, pin: Option<&str>, commands: VoiceCommands) -> CliResult {
    let langs = langs_of(langs);
    let audio = read_wav(wav)?;
    let res = residency(root, 4);
    let (cfg, packs) = utterance_config(root, &langs, pin, commands);
    let t = Instant::now();
    res.preload(&packs);
    println!("preloaded {packs:?} in {} ms", t.elapsed().as_millis());
    let lid = res.lid();
    let (tx, rx) = crossbeam_channel::unbounded();
    for chunk in audio.chunks(TARGET_RATE as usize / 50) {
        let _ = tx.send(AudioInput::Samples(chunk.to_vec()));
    }
    let _ = tx.send(AudioInput::End);
    let t = Instant::now();
    let mut previews = 0;
    let outcome = run_utterance(&cfg, &res, lid.as_deref(), &rx, &mut |e| {
        if matches!(e, saykey_core::dictation::hud::HudEvent::Preview { .. }) {
            previews += 1;
        } else {
            println!("  hud: {e:?}");
        }
    });
    let elapsed = t.elapsed().as_secs_f32();
    match outcome {
        Outcome::Text {
            words,
            lang,
            audio_secs,
        } => {
            let t = Instant::now();
            let text = process(&words, &lang, &TextSettings::default(), &cfg.commands, &[]);
            println!("[{lang}] {text}");
            println!(
                "audio {audio_secs:.1}s processed in {elapsed:.2}s ({:.0}x RT), {previews} previews, post-processing {} µs",
                audio_secs / elapsed,
                t.elapsed().as_micros()
            );
        }
        other => println!("{other:?}"),
    }
    Ok(())
}

fn lid(root: &str, langs: &str, wav: &str) -> CliResult {
    let langs = langs_of(langs);
    let audio = read_wav(wav)?;
    let res = residency(root, 4);
    let lid: Arc<dyn LanguageId> = res.lid().ok_or("language ID model not installed")?;
    let speech = lid.speech(&audio);
    println!(
        "speech {:.2}s of {:.2}s",
        speech.len() as f32 / TARGET_RATE as f32,
        audio.len() as f32 / TARGET_RATE as f32
    );
    for secs in [0.5f32, 1.0, 1.5, 30.0] {
        let n = ((secs * TARGET_RATE as f32) as usize).min(speech.len());
        let t = Instant::now();
        let probs = lid.predict(&speech[..n], &langs);
        let top: Vec<String> = probs.iter().map(|(l, p)| format!("{l} {p:.3}")).collect();
        println!(
            "  {:.1}s: {} ({} ms)",
            n as f32 / TARGET_RATE as f32,
            top.join(", "),
            t.elapsed().as_millis()
        );
    }
    Ok(())
}
