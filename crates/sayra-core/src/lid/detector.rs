//! Language identification behind [`LanguageId`]; [`TinyLid`] wraps `tinyasr::lid`.

use std::collections::BTreeMap;

use tinyasr::lid::{Mode, Model};

/// Language probabilities restricted to the user's languages.
pub trait LanguageId: Send + Sync {
    /// Only the speech in 16 kHz mono audio, as the VAD hears it.
    fn speech(&self, pcm: &[f32]) -> Vec<f32>;
    /// Probabilities over `allowed` (our language codes), best first, summing to 1.
    fn predict(&self, speech: &[f32], allowed: &[String]) -> Vec<(String, f32)>;
}

pub struct TinyLid {
    model: Model,
    aliases: BTreeMap<String, Vec<String>>,
}

impl TinyLid {
    /// `aliases`: our code → language-ID codes that mean it (`fa` → `pes`, `prs`).
    pub fn load(
        lid: &[u8],
        vad: &[u8],
        threads: usize,
        aliases: BTreeMap<String, Vec<String>>,
    ) -> Result<Self, String> {
        let mut model = Model::from_bytes(lid).map_err(str::to_string)?;
        model.set_vad(vad).map_err(str::to_string)?;
        model.set_threads(threads.max(1));
        Ok(Self { model, aliases })
    }

    pub fn languages(&self) -> &[String] {
        self.model.languages()
    }

    fn canonical<'a>(&'a self, code: &'a str) -> &'a str {
        let base = code.split(['-', '_']).next().unwrap_or(code);
        self.aliases
            .iter()
            .find(|(_, a)| a.iter().any(|x| x.eq_ignore_ascii_case(base)))
            .map_or(base, |(canon, _)| canon.as_str())
    }
}

impl LanguageId for TinyLid {
    fn speech(&self, pcm: &[f32]) -> Vec<f32> {
        self.model.speech(pcm).unwrap_or_else(|| pcm.to_vec())
    }

    fn predict(&self, speech: &[f32], allowed: &[String]) -> Vec<(String, f32)> {
        if speech.is_empty() || allowed.is_empty() {
            return Vec::new();
        }
        let mut codes: Vec<&str> = allowed.iter().map(String::as_str).collect();
        for l in allowed {
            codes.extend(self.aliases.get(l).into_iter().flatten().map(String::as_str));
        }
        let probs = self.model.predict_parallel(speech, Mode::Fast);
        let restricted = self.model.restrict(&probs, &codes);
        let mut acc: BTreeMap<&str, f32> = allowed.iter().map(|l| (l.as_str(), 0.0)).collect();
        for (code, p) in self.model.languages().iter().zip(&restricted) {
            if let Some(v) = acc.get_mut(self.canonical(code)) {
                *v += p;
            }
        }
        normalize_sorted(acc.into_iter().map(|(l, p)| (l.to_string(), p)).collect())
    }
}

/// Scales probabilities to sum to 1 (uniform if all are 0) and sorts best first.
pub fn normalize_sorted(mut probs: Vec<(String, f32)>) -> Vec<(String, f32)> {
    let sum: f32 = probs.iter().map(|(_, p)| p).sum();
    let n = probs.len() as f32;
    for (_, p) in &mut probs {
        *p = if sum > 0.0 { *p / sum } else { 1.0 / n };
    }
    probs.sort_by(|a, b| b.1.total_cmp(&a.1));
    probs
}
