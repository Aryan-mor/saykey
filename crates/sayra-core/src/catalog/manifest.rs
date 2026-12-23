//! Catalog schema. The catalog is embedded at build time and pinned to one Hugging Face revision,
//! so it only changes with an app release.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const EMBEDDED: &str = include_str!("../../../../catalog/catalog.json");

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Catalog {
    pub schema: u32,
    pub catalog_version: String,
    pub source: Source,
    pub artifacts: Vec<Artifact>,
    pub languages: Vec<Language>,
    /// Language-ID codes that mean one of our languages (`pes` → `fa`).
    pub lang_aliases: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Source {
    pub repo: String,
    pub revision: String,
    pub path_prefix: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ArtifactKind {
    Asr,
    Vad,
    Lid,
    Para,
}

/// Size and hash of one file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Blob {
    #[ts(type = "number")]
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Artifact {
    pub id: String,
    pub kind: ArtifactKind,
    pub file: String,
    pub langs: Vec<String>,
    pub gz: Blob,
    /// The uncompressed file; `None` until measured, then only the gz hash is checked.
    pub raw: Option<Blob>,
    #[serde(rename = "ramMiB")]
    pub ram_mib: f32,
    /// Published word error rate per language (FLEURS, %).
    pub wer: BTreeMap<String, f32>,
    pub dedicated: bool,
    pub required: bool,
    pub license: String,
}

impl Artifact {
    /// The file name once decompressed (`en-fa.tzf`).
    pub fn raw_file(&self) -> &str {
        self.file.strip_suffix(".gz").unwrap_or(&self.file)
    }

    pub fn covers(&self, lang: &str) -> bool {
        self.langs.iter().any(|l| l == lang)
    }

    /// Bytes on disk once installed (the raw size, estimated from gz when unknown).
    pub fn disk_bytes(&self) -> u64 {
        self.raw
            .as_ref()
            .map_or(self.gz.bytes + self.gz.bytes / 4, |r| r.bytes)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Language {
    pub code: String,
    pub name: String,
    pub native_name: String,
    pub rtl: bool,
}

impl Catalog {
    /// The catalog compiled into this binary.
    pub fn embedded() -> &'static Catalog {
        static CATALOG: OnceLock<Catalog> = OnceLock::new();
        CATALOG.get_or_init(|| Catalog::parse(EMBEDDED).expect("embedded catalog.json is valid"))
    }

    pub fn parse(json: &str) -> Result<Catalog, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn artifact(&self, id: &str) -> Option<&Artifact> {
        self.artifacts.iter().find(|a| a.id == id)
    }

    pub fn language(&self, code: &str) -> Option<&Language> {
        self.languages.iter().find(|l| l.code == code)
    }

    pub fn is_rtl(&self, code: &str) -> bool {
        self.language(code).is_some_and(|l| l.rtl)
    }

    pub fn shared(&self, kind: ArtifactKind) -> Option<&Artifact> {
        self.artifacts.iter().find(|a| a.kind == kind)
    }

    /// Artifacts every installation needs (VAD, language ID, paragraphs).
    pub fn required(&self) -> impl Iterator<Item = &Artifact> {
        self.artifacts.iter().filter(|a| a.required)
    }

    pub fn asr_packs(&self) -> impl Iterator<Item = &Artifact> {
        self.artifacts.iter().filter(|a| a.kind == ArtifactKind::Asr)
    }

    pub fn download_url(&self, a: &Artifact) -> String {
        let s = &self.source;
        format!(
            "https://huggingface.co/{}/resolve/{}/{}/{}",
            s.repo, s.revision, s.path_prefix, a.file
        )
    }

    /// Our language for a language-ID code, through the aliases (`pes` → `fa`).
    pub fn canonical_lang<'a>(&'a self, code: &'a str) -> &'a str {
        self.lang_aliases
            .iter()
            .find(|(_, aliases)| aliases.iter().any(|a| a.eq_ignore_ascii_case(code)))
            .map_or(code, |(canon, _)| canon.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_is_consistent() {
        let c = Catalog::embedded();
        assert_eq!(c.schema, 1);
        assert_eq!(c.required().count(), 3);
        for a in &c.artifacts {
            assert_eq!(a.gz.sha256.len(), 64, "{}", a.id);
            for l in &a.langs {
                assert!(c.language(l).is_some(), "{} names unknown language {l}", a.id);
            }
        }
        let en_fa = c.artifact("asr/en-fa").unwrap();
        assert_eq!(en_fa.raw_file(), "en-fa.tzf");
        assert!(c.download_url(en_fa).ends_with("/models/en-fa.tzf.gz"));
        assert_eq!(c.canonical_lang("pes"), "fa");
        assert_eq!(c.canonical_lang("de"), "de");
        assert!(c.is_rtl("fa") && !c.is_rtl("en"));
    }
}
