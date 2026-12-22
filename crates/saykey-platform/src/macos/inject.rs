//! Synthetic input: the paste shortcut, Unicode typing, modifier release.

use std::time::{Duration, Instant};

use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
    CGEventType, CGMouseButton,
};

use super::keymap::MODIFIERS;
use super::permission::is_trusted;
use crate::types::{MouseButton, MouseInput, PlatformError};

/// Marks input Saykey sends, so the hook passes it on.
pub const OWN_INPUT_TAG: i64 = 0x5341_594B;

const KEY_RETURN: u16 = 36;
const KEY_V: u16 = 9;
/// An event carries at most this many UTF-16 units.
const UNITS_PER_EVENT: usize = 20;
/// Apps drop characters that arrive faster.
const BETWEEN_EVENTS: Duration = Duration::from_millis(3);

fn post(event: &CGEvent) {
    CGEvent::set_integer_value_field(Some(event), CGEventField::EventSourceUserData, OWN_INPUT_TAG);
    CGEvent::post(CGEventTapLocation::SessionEventTap, Some(event));
}

fn key(code: u16, down: bool, flags: CGEventFlags) -> Result<CFRetained<CGEvent>, PlatformError> {
    let event = CGEvent::new_keyboard_event(None, code, down)
        .ok_or_else(|| PlatformError::Os("no keyboard event".into()))?;
    CGEvent::set_flags(Some(&event), flags);
    Ok(event)
}

fn tap_key(code: u16, flags: CGEventFlags) -> Result<(), PlatformError> {
    post(&*key(code, true, flags)?);
    post(&*key(code, false, flags)?);
    Ok(())
}

fn held_flags() -> u64 {
    CGEventSource::flags_state(CGEventSourceStateID::CombinedSessionState).0
}

/// Waits up to `wait` for the user to let go of the modifiers; then releases any still down.
pub fn release_modifiers(wait: Duration) {
    let until = Instant::now() + wait;
    let any_down = || {
        let flags = held_flags();
        MODIFIERS.iter().any(|m| m.is_down(flags))
    };
    while any_down() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    let flags = held_flags();
    for modifier in MODIFIERS.iter().filter(|m| m.is_down(flags)) {
        if let Ok(event) = key(modifier.keycode, false, CGEventFlags(0)) {
            post(&event);
        }
    }
}

/// macOS drops input from apps without the permission and does not say so.
fn ensure_allowed() -> Result<(), PlatformError> {
    is_trusted().then_some(()).ok_or(PlatformError::NotAllowed)
}

/// Command+V.
pub fn send_paste() -> Result<(), PlatformError> {
    ensure_allowed()?;
    tap_key(KEY_V, CGEventFlags::MaskCommand)
}

/// `units` in parts of up to `max`, never splitting a character in two.
fn parts(units: &[u16], max: usize) -> Vec<&[u16]> {
    let mut rest = units;
    let mut parts = Vec::new();
    while rest.len() > max {
        let splits_pair = (0xD800..0xDC00).contains(&rest[max - 1]);
        let (part, next) = rest.split_at(if splits_pair { max - 1 } else { max });
        parts.push(part);
        rest = next;
    }
    if !rest.is_empty() {
        parts.push(rest);
    }
    parts
}

fn type_units(units: &[u16]) -> Result<(), PlatformError> {
    for down in [true, false] {
        let event = key(0, down, CGEventFlags(0))?;
        unsafe { CGEvent::keyboard_set_unicode_string(Some(&event), units.len() as _, units.as_ptr()) };
        post(&event);
    }
    std::thread::sleep(BETWEEN_EVENTS);
    Ok(())
}

/// Types `text`, whatever the keyboard layout.
pub fn type_text(text: &str, _batch: usize) -> Result<(), PlatformError> {
    ensure_allowed()?;
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            tap_key(KEY_RETURN, CGEventFlags(0))?;
        }
        let units: Vec<u16> = line.trim_end_matches('\r').encode_utf16().collect();
        for part in parts(&units, UNITS_PER_EVENT) {
            type_units(part)?;
        }
    }
    Ok(())
}

/// Sends button events at the cursor.
pub(super) fn send_mouse(events: &[MouseInput]) {
    for event in events {
        let (kind, button) = match (event.button, event.down) {
            (MouseButton::Left, true) => (CGEventType::LeftMouseDown, CGMouseButton::Left),
            (MouseButton::Left, false) => (CGEventType::LeftMouseUp, CGMouseButton::Left),
            (MouseButton::Right, true) => (CGEventType::RightMouseDown, CGMouseButton::Right),
            (MouseButton::Right, false) => (CGEventType::RightMouseUp, CGMouseButton::Right),
        };
        let at = CGEvent::location(CGEvent::new(None).as_deref());
        if let Some(event) = CGEvent::new_mouse_event(None, kind, at, button) {
            post(&event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parts;

    #[test]
    fn long_text_is_split_between_characters() {
        let units: Vec<u16> = "ab😀c".encode_utf16().collect();
        let split = parts(&units, 3);
        assert_eq!(split, [&units[..2], &units[2..]]);
        assert_eq!(parts(&[], 3).len(), 0);
    }
}
