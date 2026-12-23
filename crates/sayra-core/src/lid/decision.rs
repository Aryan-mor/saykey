//! Keep, switch or wait: what to do with a language-ID result mid-utterance.

use std::collections::BTreeMap;

use super::detector::normalize_sorted;
use crate::catalog::routing::Routing;
use crate::settings::limits;

#[derive(Clone, Debug, PartialEq)]
pub enum LidDecision {
    /// The top language is served by the running pack: the session picks inside it.
    Keep,
    /// Confidently another pack's language: restart in that pack and replay the audio.
    Switch(String),
    /// Unsure across packs: check again with more speech.
    Ambiguous,
}

/// A per-app prior from how often each language was used there (Laplace-smoothed).
pub fn prior_from_counts(counts: &BTreeMap<String, u32>, langs: &[String]) -> BTreeMap<String, f32> {
    let total: u32 = langs.iter().map(|l| counts.get(l).copied().unwrap_or(0)).sum();
    let denom = (total + langs.len() as u32) as f32;
    langs
        .iter()
        .map(|l| {
            (
                l.clone(),
                (counts.get(l).copied().unwrap_or(0) + 1) as f32 / denom,
            )
        })
        .collect()
}

/// `p ∝ p_lid^0.8 · prior^0.2`, best first.
pub fn blend(probs: &[(String, f32)], prior: Option<&BTreeMap<String, f32>>) -> Vec<(String, f32)> {
    let Some(prior) = prior else { return probs.to_vec() };
    let blended = probs
        .iter()
        .map(|(l, p)| {
            let q = prior.get(l).copied().unwrap_or(f32::EPSILON);
            (
                l.clone(),
                p.powf(limits::LID_WEIGHT) * q.powf(limits::PRIOR_WEIGHT),
            )
        })
        .collect();
    normalize_sorted(blended)
}

/// The mid-utterance decision for `probs` (best first) while `current_pack` is running.
pub fn decide(probs: &[(String, f32)], current_pack: &str, routing: &Routing, threshold: f32) -> LidDecision {
    let Some((top, p1)) = probs.first() else {
        return LidDecision::Ambiguous;
    };
    if routing.pack_for(top).is_none_or(|p| p == current_pack) {
        return LidDecision::Keep;
    }
    let p2 = probs.get(1).map_or(0.0, |(_, p)| *p);
    if *p1 >= threshold && p1 - p2 >= limits::LID_SWITCH_MARGIN {
        LidDecision::Switch(top.clone())
    } else {
        LidDecision::Ambiguous
    }
}

/// At finish, an undecided utterance moves only if another pack's language beats every language of the
/// running pack; a tie keeps the running pack.
pub fn final_choice(probs: &[(String, f32)], current_pack: &str, routing: &Routing) -> Option<String> {
    let (top, p1) = probs.first()?;
    let in_current = |l: &str| routing.pack_for(l) == Some(current_pack);
    if in_current(top) {
        return None;
    }
    let best_current = probs
        .iter()
        .filter(|(l, _)| in_current(l))
        .map(|(_, p)| *p)
        .fold(0.0, f32::max);
    (*p1 > best_current).then(|| top.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn routing() -> Routing {
        let routes = [("en", "asr/en-fa"), ("fa", "asr/en-fa"), ("de", "asr/fr-de")]
            .iter()
            .map(|(l, p)| ((*l).to_string(), (*p).to_string()))
            .collect();
        Routing::new(routes, &["en".into(), "fa".into(), "de".into()])
    }

    fn probs(v: &[(&str, f32)]) -> Vec<(String, f32)> {
        v.iter().map(|(l, p)| ((*l).to_string(), *p)).collect()
    }

    #[test]
    fn same_pack_keeps() {
        let p = probs(&[("fa", 0.6), ("en", 0.3), ("de", 0.1)]);
        assert_eq!(decide(&p, "asr/en-fa", &routing(), 0.8), LidDecision::Keep);
    }

    #[test]
    fn confident_other_pack_switches() {
        let p = probs(&[("de", 0.9), ("en", 0.08), ("fa", 0.02)]);
        assert_eq!(
            decide(&p, "asr/en-fa", &routing(), 0.8),
            LidDecision::Switch("de".into())
        );
    }

    #[test]
    fn unsure_other_pack_waits() {
        let p = probs(&[("de", 0.7), ("en", 0.3)]);
        assert_eq!(decide(&p, "asr/en-fa", &routing(), 0.8), LidDecision::Ambiguous);
        let p = probs(&[("de", 0.82), ("en", 0.6)]);
        assert_eq!(decide(&p, "asr/en-fa", &routing(), 0.8), LidDecision::Ambiguous);
    }

    #[test]
    fn final_choice_ties_keep() {
        let r = routing();
        assert_eq!(
            final_choice(&probs(&[("de", 0.5), ("en", 0.5)]), "asr/en-fa", &r),
            None
        );
        assert_eq!(
            final_choice(&probs(&[("de", 0.55), ("en", 0.45)]), "asr/en-fa", &r),
            Some("de".into())
        );
        assert_eq!(
            final_choice(&probs(&[("en", 0.55), ("de", 0.45)]), "asr/en-fa", &r),
            None
        );
    }

    #[test]
    fn prior_pulls_toward_the_apps_language() {
        let langs = ["en".to_string(), "de".to_string()];
        let counts = BTreeMap::from([("de".to_string(), 20)]);
        let prior = prior_from_counts(&counts, &langs);
        assert!((prior.values().sum::<f32>() - 1.0).abs() < 1e-5);
        let b = blend(&probs(&[("en", 0.55), ("de", 0.45)]), Some(&prior));
        assert_eq!(b[0].0, "de");
    }
}
