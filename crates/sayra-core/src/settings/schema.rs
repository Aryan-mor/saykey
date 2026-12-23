//! The persisted settings (`settings.json`). Unknown or missing fields fall back to defaults, and
//! [`Settings::sanitized`] clamps every value to [`super::limits`].

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::limits;
use crate::postproc::commands::fold;

/// All user settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Settings {
    pub onboarding_done: bool,
    pub general: GeneralSettings,
    pub hotkey: HotkeySettings,
    pub microphone: MicrophoneSettings,
    pub languages: LanguageSettings,
    pub text: TextSettings,
    pub voice_commands: VoiceCommands,
    pub dictionary: Vec<DictionaryEntry>,
    pub insertion: InsertionSettings,
    pub history: HistorySettings,
    pub privacy: PrivacySettings,
    pub advanced: AdvancedSettings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HudPosition {
    #[default]
    Bottom,
    Top,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct GeneralSettings {
    pub start_with_windows: bool,
    pub launch_hidden: bool,
    pub sounds: bool,
    pub hud_position: HudPosition,
    pub theme: Theme,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            start_with_windows: true,
            launch_hidden: true,
            sounds: false,
            hud_position: HudPosition::Bottom,
            theme: Theme::System,
        }
    }
}

/// A key chord: the modifiers that must be held, plus an optional non-modifier key (virtual-key code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
#[expect(clippy::struct_excessive_bools, reason = "one flag per modifier key")]
pub struct HotkeyBinding {
    pub ctrl: bool,
    pub win: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: Option<u16>,
}

impl Default for HotkeyBinding {
    fn default() -> Self {
        Self {
            ctrl: true,
            win: true,
            alt: false,
            shift: false,
            key: None,
        }
    }
}

impl HotkeyBinding {
    /// A binding needs at least one modifier or a key.
    pub fn is_valid(&self) -> bool {
        self.key.is_some() || self.ctrl || self.win || self.alt || self.shift
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HotkeyMode {
    /// Hold to talk; a short tap toggles hands-free.
    #[default]
    HoldAndTap,
    HoldOnly,
    ToggleOnly,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct HotkeySettings {
    pub binding: HotkeyBinding,
    pub hold_threshold_ms: u32,
    pub mode: HotkeyMode,
    pub eou_auto_stop: bool,
    pub eou_silence_ms: u32,
    pub paused: bool,
    /// Holding the left and right mouse buttons together records too.
    pub mouse_chord: bool,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            binding: HotkeyBinding::default(),
            hold_threshold_ms: limits::DEFAULT_HOLD_THRESHOLD_MS,
            mode: HotkeyMode::HoldAndTap,
            eou_auto_stop: true,
            eou_silence_ms: limits::DEFAULT_EOU_SILENCE_MS,
            paused: false,
            mouse_chord: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct MicrophoneSettings {
    /// `None`: the system default input device.
    pub device_id: Option<String>,
    /// Keep the capture stream open so dictation starts immediately. Off by default.
    pub keep_warm: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ResidencyPolicy {
    #[default]
    KeepAll,
    LowMemory,
}

/// The language chosen for one application, matched by executable name (case-insensitive).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AppLanguage {
    pub exe: String,
    /// `None`: auto-detect, even when a default language is pinned.
    pub lang: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct LanguageSettings {
    pub selected: Vec<String>,
    pub prefer_quality: bool,
    pub residency: ResidencyPolicy,
    pub lid_confidence: f32,
    /// The default language for apps without their own choice; `None` detects it.
    pub pinned: Option<String>,
    /// Choices made while dictating into an app, the latest last.
    pub app_languages: Vec<AppLanguage>,
}

impl Default for LanguageSettings {
    fn default() -> Self {
        Self {
            selected: Vec::new(),
            prefer_quality: false,
            residency: ResidencyPolicy::KeepAll,
            lid_confidence: limits::DEFAULT_LID_CONFIDENCE,
            pinned: None,
            app_languages: Vec::new(),
        }
    }
}

impl LanguageSettings {
    /// The language to dictate in for an executable: its own choice, else the default; `None` detects it.
    pub fn pinned_for(&self, exe: Option<&str>) -> Option<&str> {
        exe.and_then(|exe| {
            self.app_languages
                .iter()
                .find(|a| a.exe.eq_ignore_ascii_case(exe))
        })
        .map_or(self.pinned.as_deref(), |a| a.lang.as_deref())
    }

    /// Remembers `lang` for an executable, or as the default when the app is unknown.
    pub fn choose(&mut self, exe: Option<&str>, lang: Option<String>) {
        let Some(exe) = exe else {
            self.pinned = lang;
            return;
        };
        self.app_languages.retain(|a| !a.exe.eq_ignore_ascii_case(exe));
        self.app_languages.push(AppLanguage {
            exe: exe.to_string(),
            lang,
        });
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
#[allow(clippy::struct_excessive_bools)]
pub struct TextSettings {
    /// Full-context punctuation and paragraphs (tinypar).
    pub punctuation: bool,
    pub fillers: bool,
    pub stutter_collapse: bool,
    pub fa_normalize: bool,
    pub fa_zwnj: bool,
    pub fa_punctuation: bool,
    pub fa_digits: bool,
    pub trailing_space: bool,
}

impl Default for TextSettings {
    fn default() -> Self {
        Self {
            punctuation: true,
            fillers: true,
            stutter_collapse: false,
            fa_normalize: true,
            fa_zwnj: true,
            fa_punctuation: true,
            fa_digits: false,
            trailing_space: true,
        }
    }
}

/// Phrases that act on the recording instead of being written; a command without phrases is off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct VoiceCommands {
    /// Deletes the sentence said before the phrase.
    pub delete_sentence: Vec<String>,
    /// Discards the recording when the phrase is the last thing said.
    pub cancel: Vec<String>,
}

impl VoiceCommands {
    /// Trims and cuts the phrases; empty ones and repeats (also across commands) are dropped.
    fn sanitize(&mut self) {
        let mut seen = Vec::new();
        for phrases in [&mut self.delete_sentence, &mut self.cancel] {
            for p in phrases.iter_mut() {
                *p = p.trim().to_string();
                truncate_chars(p, limits::VOICE_PHRASE_MAX_CHARS);
            }
            phrases.retain(|p| {
                let key = fold(p);
                let fresh = !key.is_empty() && !seen.contains(&key);
                seen.push(key);
                fresh
            });
            phrases.truncate(limits::VOICE_PHRASES_MAX);
        }
    }
}

/// A user dictionary replacement. `lang`: `None` applies in every language.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct DictionaryEntry {
    pub id: String,
    pub from: String,
    pub to: String,
    pub lang: Option<String>,
    pub case_sensitive: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum InsertMethod {
    /// Paste for anything longer than one character, typing otherwise.
    #[default]
    Auto,
    Paste,
    Type,
}

/// Insertion override for one application, matched by executable name (case-insensitive).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AppRule {
    pub exe: String,
    pub method: InsertMethod,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct InsertionSettings {
    pub method: InsertMethod,
    pub restore_clipboard: bool,
    pub restore_delay_ms: u32,
    pub app_rules: Vec<AppRule>,
}

impl Default for InsertionSettings {
    fn default() -> Self {
        Self {
            method: InsertMethod::Auto,
            restore_clipboard: true,
            restore_delay_ms: limits::DEFAULT_CLIPBOARD_RESTORE_DELAY_MS,
            app_rules: Vec::new(),
        }
    }
}

impl InsertionSettings {
    /// The method for an executable: its rule if one matches, else the global method.
    pub fn method_for(&self, exe: Option<&str>) -> InsertMethod {
        exe.and_then(|exe| self.app_rules.iter().find(|r| r.exe.eq_ignore_ascii_case(exe)))
            .map_or(self.method, |r| r.method)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Retention {
    Off,
    Days7,
    #[default]
    Days30,
    Forever,
}

impl Retention {
    /// How long entries are kept; `None` keeps them forever, `Some(0)` keeps none.
    pub fn days(self) -> Option<u32> {
        match self {
            Retention::Off => Some(0),
            Retention::Days7 => Some(7),
            Retention::Days30 => Some(30),
            Retention::Forever => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct HistorySettings {
    pub retention: Retention,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct PrivacySettings {
    pub update_checks: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self { update_checks: true }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AdvancedSettings {
    pub threads: u32,
    pub low_cpu_on_battery: bool,
    pub beam: u32,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            threads: limits::DEFAULT_THREADS,
            low_cpu_on_battery: true,
            beam: limits::DEFAULT_BEAM,
        }
    }
}

impl Settings {
    /// The settings with every value inside its limits, languages de-duplicated and oversize lists cut.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        let h = &mut self.hotkey;
        h.hold_threshold_ms = clamp_range(h.hold_threshold_ms, &limits::HOLD_THRESHOLD_MS);
        h.eou_silence_ms = clamp_range(h.eou_silence_ms, &limits::EOU_SILENCE_MS);
        if !h.binding.is_valid() {
            h.binding = HotkeyBinding::default();
        }

        let l = &mut self.languages;
        let mut seen = Vec::new();
        l.selected.retain(|c| {
            let fresh = !c.is_empty() && !seen.contains(c);
            seen.push(c.clone());
            fresh
        });
        l.selected.truncate(limits::MAX_LANGUAGES);
        l.lid_confidence = l
            .lid_confidence
            .clamp(*limits::LID_CONFIDENCE.start(), *limits::LID_CONFIDENCE.end());
        if l.pinned.as_ref().is_some_and(|p| !l.selected.contains(p)) {
            l.pinned = None;
        }
        let selected = &l.selected;
        l.app_languages
            .retain(|a| !a.exe.trim().is_empty() && a.lang.as_ref().is_none_or(|c| selected.contains(c)));
        let oldest = l.app_languages.len().saturating_sub(limits::APP_LANGUAGES_MAX);
        l.app_languages.drain(..oldest);

        self.voice_commands.sanitize();

        self.dictionary.retain(|e| !e.from.trim().is_empty());
        self.dictionary.truncate(limits::DICTIONARY_MAX_ENTRIES);
        for e in &mut self.dictionary {
            truncate_chars(&mut e.from, limits::DICTIONARY_FIELD_MAX_CHARS);
            truncate_chars(&mut e.to, limits::DICTIONARY_FIELD_MAX_CHARS);
        }

        let i = &mut self.insertion;
        i.restore_delay_ms = clamp_range(i.restore_delay_ms, &limits::CLIPBOARD_RESTORE_DELAY_MS);
        i.app_rules.retain(|r| !r.exe.trim().is_empty());
        i.app_rules.truncate(limits::APP_RULES_MAX);

        let a = &mut self.advanced;
        a.threads = clamp_range(a.threads, &limits::THREADS);
        a.beam = clamp_range(a.beam, &limits::BEAM);
        self
    }
}

fn clamp_range(v: u32, r: &std::ops::RangeInclusive<u32>) -> u32 {
    v.clamp(*r.start(), *r.end())
}

fn truncate_chars(s: &mut String, max: usize) {
    if let Some((i, _)) = s.char_indices().nth(max) {
        s.truncate(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_take_defaults() {
        let s: Settings = serde_json::from_str(r#"{"hotkey":{"holdThresholdMs":300}}"#).unwrap();
        assert_eq!(s.hotkey.hold_threshold_ms, 300);
        assert_eq!(s.hotkey.binding, HotkeyBinding::default());
        assert!(s.text.punctuation);
    }

    #[test]
    fn sanitize_clamps_and_dedups() {
        let mut s = Settings::default();
        s.hotkey.hold_threshold_ms = 5;
        s.advanced.threads = 99;
        s.languages.selected = vec!["en".into(), "fa".into(), "en".into(), String::new()];
        s.languages.pinned = Some("de".into());
        let s = s.sanitized();
        assert_eq!(s.hotkey.hold_threshold_ms, 150);
        assert_eq!(s.advanced.threads, 16);
        assert_eq!(s.languages.selected, ["en", "fa"]);
        assert_eq!(s.languages.pinned, None);
    }

    #[test]
    fn app_language_overrides_the_default_and_can_go_back_to_auto() {
        let mut l = LanguageSettings {
            pinned: Some("en".into()),
            ..LanguageSettings::default()
        };
        l.choose(Some("Telegram.exe"), Some("fa".into()));
        assert_eq!(l.pinned_for(Some("telegram.exe")), Some("fa"));
        assert_eq!(l.pinned_for(Some("notepad.exe")), Some("en"));
        l.choose(Some("telegram.exe"), None);
        assert_eq!(l.pinned_for(Some("Telegram.exe")), None);
        assert_eq!(l.app_languages.len(), 1);
        l.choose(None, None);
        assert_eq!(l.pinned_for(Some("notepad.exe")), None);
    }

    #[test]
    fn sanitize_drops_removed_languages_and_the_oldest_app_choices() {
        let mut s = Settings::default();
        s.languages.selected = vec!["en".into()];
        s.languages.choose(Some("old.exe"), Some("fa".into()));
        for i in 0..=limits::APP_LANGUAGES_MAX {
            s.languages.choose(Some(&format!("{i}.exe")), Some("en".into()));
        }
        let apps = s.sanitized().languages.app_languages;
        assert_eq!(apps.len(), limits::APP_LANGUAGES_MAX);
        assert_eq!(apps[0].exe, "1.exe");
    }

    #[test]
    fn sanitize_cleans_voice_phrases() {
        let mut s = Settings::default();
        s.voice_commands.delete_sentence =
            vec![" scratch that ".into(), "Scratch That!".into(), "...".into()];
        s.voice_commands.cancel = vec![
            "scratch that".into(),
            "x".repeat(limits::VOICE_PHRASE_MAX_CHARS + 1),
        ];
        let v = s.sanitized().voice_commands;
        assert_eq!(v.delete_sentence, ["scratch that"]);
        assert_eq!(v.cancel, ["x".repeat(limits::VOICE_PHRASE_MAX_CHARS)]);
    }

    #[test]
    fn app_rule_overrides_method() {
        let i = InsertionSettings {
            app_rules: vec![AppRule {
                exe: "WindowsTerminal.exe".into(),
                method: InsertMethod::Type,
            }],
            ..InsertionSettings::default()
        };
        assert_eq!(i.method_for(Some("windowsterminal.exe")), InsertMethod::Type);
        assert_eq!(i.method_for(Some("notepad.exe")), InsertMethod::Auto);
        assert_eq!(i.method_for(None), InsertMethod::Auto);
    }
}
