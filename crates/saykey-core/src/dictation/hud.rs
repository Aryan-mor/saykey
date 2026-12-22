//! What the HUD shows, as events sent to its window.

use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CopyReason {
    /// The target runs elevated; Windows blocks input into it.
    Elevated,
    /// No text field to insert into (desktop, Saykey itself).
    NoTarget,
    /// The user has not allowed Saykey to type into other apps yet.
    NotAllowed,
    /// Typing or pasting failed.
    InsertFailed,
    /// The user asked for a copy ("Copy last").
    Requested,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum HudEvent {
    /// Recording started; `lang` is `None` while language ID is still listening.
    Listening {
        lang: Option<String>,
        pinned: bool,
        rtl: bool,
    },
    Preview {
        committed: String,
        open: String,
        tail: String,
        lang: Option<String>,
        rtl: bool,
    },
    /// The language changed; `switched` when that restarted recognition in another pack.
    Language {
        lang: String,
        switched: bool,
        rtl: bool,
    },
    /// The user chose a language mid-recording; `None` went back to detecting it.
    Pinned {
        lang: Option<String>,
        rtl: bool,
    },
    Locked,
    Processing,
    Inserted {
        text: String,
    },
    Copied {
        reason: CopyReason,
    },
    Cancelled,
    NoSpeech,
    Error {
        message: String,
    },
    Hidden,
}
