//! Pack selection: the smallest set of ASR packs that covers the user's languages.
//!
//! Every subset of candidate packs that covers the languages is scored lexicographically by
//! (pack count, summed quality, download size); "prefer quality" swaps the first two keys.
//! Ties keep catalog order.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::Serialize;
use ts_rs::TS;

use super::manifest::{Artifact, Catalog};
use super::routing::Routing;
use crate::settings::limits;

/// The packs to install for a set of languages, and which pack serves each language.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Plan {
    /// ASR pack ids, catalog order.
    pub packs: Vec<String>,
    pub routing: Routing,
    /// Languages no pack covers.
    pub missing: Vec<String>,
    /// Download size of the packs plus every required shared artifact.
    #[ts(type = "number")]
    pub download_bytes: u64,
    /// Estimated resident RAM of the packs plus shared models.
    #[serde(rename = "ramMiB")]
    pub ram_mib: f32,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.packs.is_empty()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Cost {
    first: u32,
    second: u32,
    bytes: u64,
}

/// Quality of pack `p` for `lang` in half WER points: the published WER, else an estimate.
fn quality(p: &Artifact, lang: &str) -> u32 {
    let wer = p.wer.get(lang).copied().unwrap_or(if p.dedicated {
        limits::UNKNOWN_WER_DEDICATED
    } else {
        limits::UNKNOWN_WER_MULTI
    });
    (wer * 2.0).round() as u32
}

/// The pack in `set` that serves `lang` best: lower quality score, then smaller file.
fn best_for<'a>(set: &[&'a Artifact], lang: &str) -> Option<&'a Artifact> {
    set.iter().copied().filter(|p| p.covers(lang)).min_by(|a, b| {
        quality(a, lang)
            .cmp(&quality(b, lang))
            .then(a.disk_bytes().cmp(&b.disk_bytes()))
    })
}

/// Routes every language of `langs` inside `set`; `None` if a language is uncovered or a pack serves nothing.
fn route(set: &[&Artifact], langs: &[String]) -> Option<BTreeMap<String, String>> {
    let mut routes = BTreeMap::new();
    for l in langs {
        routes.insert(l.clone(), best_for(set, l)?.id.clone());
    }
    let every_pack_used = set.iter().all(|p| routes.values().any(|id| *id == p.id));
    every_pack_used.then_some(routes)
}

fn cost(set: &[&Artifact], routes: &BTreeMap<String, String>, prefer_quality: bool) -> Cost {
    let count = set.len() as u32;
    let q: u32 = routes
        .iter()
        .filter_map(|(l, id)| set.iter().find(|p| p.id == *id).map(|p| quality(p, l)))
        .sum();
    let bytes = set.iter().map(|p| p.gz.bytes).sum();
    if prefer_quality {
        Cost {
            first: q,
            second: count,
            bytes,
        }
    } else {
        Cost {
            first: count,
            second: q,
            bytes,
        }
    }
}

/// Lexicographic order of two subsets given as sorted candidate indexes.
fn catalog_order(a: &[usize], b: &[usize]) -> Ordering {
    a.cmp(b)
}

/// Chooses packs for `langs` (in the user's order).
pub fn select(catalog: &Catalog, langs: &[String], prefer_quality: bool) -> Plan {
    let candidates: Vec<&Artifact> = catalog
        .asr_packs()
        .filter(|p| langs.iter().any(|l| p.covers(l)))
        .collect();
    let (covered, missing): (Vec<String>, Vec<String>) = langs
        .iter()
        .cloned()
        .partition(|l| candidates.iter().any(|p| p.covers(l)));
    let candidates = &candidates[..candidates.len().min(limits::MAX_SELECTION_CANDIDATES)];

    let mut best: Option<(Cost, Vec<usize>, BTreeMap<String, String>)> = None;
    for mask in 1u32..(1 << candidates.len()) {
        let idx: Vec<usize> = (0..candidates.len()).filter(|i| mask & (1 << i) != 0).collect();
        let set: Vec<&Artifact> = idx.iter().map(|&i| candidates[i]).collect();
        let Some(routes) = route(&set, &covered) else {
            continue;
        };
        let c = cost(&set, &routes, prefer_quality);
        let better = best
            .as_ref()
            .is_none_or(|(bc, bi, _)| c.cmp(bc).then_with(|| catalog_order(&idx, bi)) == Ordering::Less);
        if better {
            best = Some((c, idx, routes));
        }
    }

    let (packs, routes) = best.map_or_else(
        || (Vec::new(), BTreeMap::new()),
        |(_, idx, routes)| (idx.iter().map(|&i| candidates[i].id.clone()).collect(), routes),
    );
    plan_for(catalog, packs, routes, langs, missing)
}

fn plan_for(
    catalog: &Catalog,
    packs: Vec<String>,
    routes: BTreeMap<String, String>,
    langs: &[String],
    missing: Vec<String>,
) -> Plan {
    let chosen: Vec<&Artifact> = packs.iter().filter_map(|id| catalog.artifact(id)).collect();
    let shared: Vec<&Artifact> = catalog.required().collect();
    let download_bytes = chosen.iter().chain(&shared).map(|a| a.gz.bytes).sum();
    let ram_mib = chosen.iter().chain(&shared).map(|a| a.ram_mib).sum();
    let routing = Routing::new(routes, langs);
    Plan {
        packs,
        routing,
        missing,
        download_bytes,
        ram_mib,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn langs(l: &[&str]) -> Vec<String> {
        l.iter().map(|s| (*s).to_string()).collect()
    }

    fn plan(l: &[&str]) -> Plan {
        select(Catalog::embedded(), &langs(l), false)
    }

    #[test]
    fn english_prefers_the_pack_with_published_english_wer() {
        // en-ru-uk publishes 7.8% English WER; en-fa and en-es-it-pt publish none (estimated 10%).
        assert_eq!(plan(&["en"]).packs, ["asr/en-ru-uk"]);
        assert_eq!(plan(&["en"]).routing.session_langs("asr/en-ru-uk"), ["en"]);
    }

    #[test]
    fn english_and_persian_share_one_pack() {
        let p = plan(&["en", "fa"]);
        assert_eq!(p.packs, ["asr/en-fa"]);
        assert_eq!(p.routing.session_langs("asr/en-fa"), ["en", "fa"]);
    }

    #[test]
    fn three_languages_need_two_packs() {
        let p = plan(&["en", "fa", "de"]);
        assert_eq!(p.packs, ["asr/en-fa", "asr/fr-de"]);
        assert_eq!(p.routing.pack_for("de"), Some("asr/fr-de"));
        assert_eq!(p.routing.pack_for("en"), Some("asr/en-fa"));
        assert_eq!(p.routing.session_langs("asr/fr-de"), ["de"]);
        let packs_gz: u64 = p
            .packs
            .iter()
            .map(|id| Catalog::embedded().artifact(id).unwrap().gz.bytes)
            .sum();
        assert_eq!(packs_gz, 62_386_224);
    }

    #[test]
    fn persian_alone_takes_the_dedicated_pack() {
        assert_eq!(plan(&["fa"]).packs, ["asr/fa"]);
    }

    #[test]
    fn german_alone() {
        assert_eq!(plan(&["de"]).packs, ["asr/fr-de"]);
    }

    #[test]
    fn prefer_quality_trades_packs_for_wer() {
        let p = select(Catalog::embedded(), &langs(&["en", "fa"]), true);
        assert_eq!(p.packs, ["asr/en-ru-uk", "asr/fa"]);
    }

    #[test]
    fn unknown_language_is_reported() {
        let p = plan(&["en", "xx"]);
        assert_eq!(p.missing, ["xx"]);
        assert_eq!(p.packs.len(), 1);
        assert!(plan(&[]).is_empty());
    }
}
