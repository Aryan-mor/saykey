//! Event names and payloads sent to the windows.

use sayra_core::dictation::hud::HudEvent;
use serde::Serialize;
use ts_rs::TS;

pub const HUD_EVENT: &str = "hud://event";
pub const HUD_LEVELS: &str = "hud://levels";
pub const MODELS_STATUS: &str = "models://status";
pub const MIC_LEVEL: &str = "mic://level";
pub const MIC_ERROR: &str = "mic://error";
pub const HOTKEY_RECORDED: &str = "hotkey://recorded";
pub const HOTKEY_HELD: &str = "hotkey://held";
pub const PRACTICE_TEXT: &str = "practice://text";
pub const SETTINGS_CHANGED: &str = "settings://changed";
pub const APP_STATUS: &str = "app://status";
pub const NAVIGATE: &str = "app://navigate";
pub const UPDATE_STATUS: &str = "update://status";

/// A HUD state; `ttl_ms`: the HUD hides itself after this long (final states only).
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HudMessage {
    pub event: HudEvent,
    pub ttl_ms: Option<u32>,
}

/// What the app is doing, for the tray and the settings window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AppStatus {
    Ready,
    Recording,
    Downloading,
    NeedsModels,
    Paused,
}

/// The result of recording a new hotkey.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum HotkeyRecorded {
    Binding {
        binding: sayra_core::settings::schema::HotkeyBinding,
    },
    Cancelled,
}
