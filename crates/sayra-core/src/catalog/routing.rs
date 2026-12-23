//! Which pack serves which language, and which languages each pack's session may use.

use std::collections::BTreeMap;

use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Routing {
    /// Language → pack id.
    pub routes: BTreeMap<String, String>,
    /// Pack id → the user's languages it serves, in the user's order.
    pub sessions: BTreeMap<String, Vec<String>>,
}

impl Routing {
    /// Builds the routing from per-language routes, keeping `order` (the user's language order).
    pub fn new(routes: BTreeMap<String, String>, order: &[String]) -> Self {
        let mut sessions: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for lang in order {
            if let Some(pack) = routes.get(lang) {
                sessions.entry(pack.clone()).or_default().push(lang.clone());
            }
        }
        Self { routes, sessions }
    }

    pub fn pack_for(&self, lang: &str) -> Option<&str> {
        self.routes.get(lang).map(String::as_str)
    }

    /// The languages a session of `pack` is allowed to use (never a pack language the user did not pick).
    pub fn session_langs(&self, pack: &str) -> &[String] {
        self.sessions.get(pack).map_or(&[], Vec::as_slice)
    }

    /// Whether switching between the user's languages can cross packs (and so needs language ID).
    pub fn is_multi_pack(&self) -> bool {
        self.sessions.len() > 1
    }

    pub fn languages(&self) -> impl Iterator<Item = &String> {
        self.sessions.values().flatten()
    }
}
