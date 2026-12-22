//! Delivering text to the focused app: paste (keeping the user's clipboard), type, or fall back to the
//! clipboard when the system would block input.

use std::time::Duration;

use saykey_core::dictation::hud::CopyReason;
use saykey_core::settings::limits;
use saykey_core::settings::schema::{InsertMethod, InsertionSettings};
use saykey_platform::types::{Foreground, PlatformError};
use saykey_platform::{clipboard, focus, inject, uipi};
use tauri::Emitter;

use crate::events::PRACTICE_TEXT;
use crate::state::AppState;
use crate::windows::MAIN;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivered {
    Inserted,
    Copied(CopyReason),
}

fn retry_delay() -> Duration {
    Duration::from_millis(limits::CLIPBOARD_RETRY_DELAY_MS)
}

/// Puts `text` on the clipboard only (the user pastes it).
pub fn copy_only(text: &str) -> Result<(), PlatformError> {
    clipboard::set_private_text(text, limits::CLIPBOARD_OPEN_RETRIES, retry_delay())
}

/// Splits the text from the whitespace after it.
fn split_trailing_space(text: &str) -> (&str, &str) {
    text.split_at(text.trim_end().len())
}

/// Pastes `text`. Many editors trim what is pasted, so the space after it is typed instead.
fn paste(text: &str, settings: &InsertionSettings) -> Result<(), PlatformError> {
    let snapshot = if settings.restore_clipboard {
        clipboard::snapshot(
            limits::CLIPBOARD_SNAPSHOT_MAX_BYTES,
            limits::CLIPBOARD_OPEN_RETRIES,
            retry_delay(),
        )?
    } else {
        None
    };
    let (body, space) = split_trailing_space(text);
    copy_only(body)?;
    let ours = clipboard::sequence();
    inject::release_modifiers(Duration::from_millis(limits::MODIFIER_RELEASE_WAIT_MS));
    inject::send_paste()?;
    std::thread::sleep(Duration::from_millis(limits::PASTE_SETTLE_MS));
    if let Err(e) = inject::type_text(space, limits::TYPE_BATCH_UNITS) {
        log::warn!("the space after the text was not typed: {e}");
    }
    if let Some(snapshot) = snapshot {
        let delay = Duration::from_millis(u64::from(settings.restore_delay_ms));
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            if clipboard::sequence() == ours
                && let Err(e) = clipboard::restore(&snapshot, limits::CLIPBOARD_OPEN_RETRIES, retry_delay())
            {
                log::warn!("clipboard not restored: {e}");
            }
        });
    }
    Ok(())
}

fn type_text(text: &str) -> Result<(), PlatformError> {
    inject::release_modifiers(Duration::from_millis(limits::MODIFIER_RELEASE_WAIT_MS));
    inject::type_text(text, limits::TYPE_BATCH_UNITS)
}

fn method_for(settings: &InsertionSettings, target: &Foreground, text: &str) -> InsertMethod {
    match settings.method_for(target.exe.as_deref()) {
        InsertMethod::Auto if text.chars().count() > 1 => InsertMethod::Paste,
        InsertMethod::Auto => InsertMethod::Type,
        m => m,
    }
}

fn fallback(text: &str, reason: CopyReason) -> Delivered {
    if let Err(e) = copy_only(text) {
        log::error!("copying the transcript failed: {e}");
    }
    Delivered::Copied(reason)
}

/// Inserts `text` into the window that has focus now.
pub fn deliver(state: &AppState, text: &str) -> Delivered {
    let Some(target) = focus::foreground() else {
        return fallback(text, CopyReason::NoTarget);
    };
    if target.is_own && state.practice_active() {
        let _ = state.app.emit_to(MAIN, PRACTICE_TEXT, text);
        return Delivered::Inserted;
    }
    if target.is_own || target.is_shell {
        return fallback(text, CopyReason::NoTarget);
    }
    if uipi::is_above_us(target.pid) {
        return fallback(text, CopyReason::Elevated);
    }
    let settings = state.settings().insertion;
    let result = match method_for(&settings, &target, text) {
        InsertMethod::Paste => paste(text, &settings).or_else(|e| {
            log::warn!("paste failed ({e}); typing instead");
            type_text(text)
        }),
        InsertMethod::Type | InsertMethod::Auto => type_text(text),
    };
    match result {
        Ok(()) => Delivered::Inserted,
        Err(e) => {
            log::error!("inserting failed: {e}");
            let reason = match e {
                PlatformError::NotAllowed => CopyReason::NotAllowed,
                _ => CopyReason::InsertFailed,
            };
            fallback(text, reason)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::split_trailing_space;

    #[test]
    fn only_the_space_after_the_text_is_split_off() {
        assert_eq!(split_trailing_space("One two. "), ("One two.", " "));
        assert_eq!(split_trailing_space("سلام. "), ("سلام.", " "));
        assert_eq!(split_trailing_space("One two."), ("One two.", ""));
    }
}
