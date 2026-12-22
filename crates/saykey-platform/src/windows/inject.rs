//! Synthetic input: paste shortcut, Unicode typing, modifier release, the Start-menu mask key.

use std::time::{Duration, Instant};

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};

use crate::types::{MouseButton, MouseInput, PlatformError};

const VK_RETURN: u16 = 0x0D;
const VK_CONTROL: u16 = 0x11;
const VK_V: u16 = 0x56;
/// An unassigned virtual key: pressing it between Win down and up keeps the Start menu closed.
const VK_MASK: u16 = 0xFF;
const MODIFIERS: [u16; 8] = [0xA2, 0xA3, 0x5B, 0x5C, 0xA0, 0xA1, 0xA4, 0xA5];
/// Marks input Saykey sends, so the hook skips only its own and still sees keys that keyboard
/// software and remappers re-inject.
pub const OWN_INPUT_TAG: usize = 0x5341_594B;

fn key(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                time: 0,
                dwExtraInfo: OWN_INPUT_TAG,
            },
        },
    }
}

fn unicode(unit: u16, up: bool) -> INPUT {
    let flags = if up {
        KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
    } else {
        KEYEVENTF_UNICODE
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OWN_INPUT_TAG,
            },
        },
    }
}

fn send(inputs: &[INPUT]) -> Result<(), PlatformError> {
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        Err(PlatformError::Os("input was blocked".into()))
    }
}

/// Presses and releases the mask key (called from the hook before a Win key-up passes).
pub fn send_mask_key() {
    let _ = send(&[key(VK_MASK, false), key(VK_MASK, true)]);
}

/// Sends button events at the cursor. `SendInput` takes physical buttons while hooks report logical
/// ones, so they are exchanged when the user swapped the buttons.
pub(super) fn send_mouse(events: &[MouseInput]) {
    if events.is_empty() {
        return;
    }
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let inputs: Vec<INPUT> = events.iter().map(|&e| mouse(e, swapped)).collect();
    if let Err(e) = send(&inputs) {
        log::warn!("mouse input not sent: {e}");
    }
}

fn mouse(event: MouseInput, swapped: bool) -> INPUT {
    let physical_left = (event.button == MouseButton::Left) != swapped;
    let flags = match (physical_left, event.down) {
        (true, true) => MOUSEEVENTF_LEFTDOWN,
        (true, false) => MOUSEEVENTF_LEFTUP,
        (false, true) => MOUSEEVENTF_RIGHTDOWN,
        (false, false) => MOUSEEVENTF_RIGHTUP,
    };
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: flags,
                dwExtraInfo: OWN_INPUT_TAG,
                ..Default::default()
            },
        },
    }
}

fn is_down(vk: u16) -> bool {
    let state = unsafe { GetAsyncKeyState(i32::from(vk)) };
    state < 0
}

/// Waits up to `wait` for the user to let go of Ctrl, Win, Shift and Alt; then releases any still down.
pub fn release_modifiers(wait: Duration) {
    let until = Instant::now() + wait;
    while MODIFIERS.iter().any(|&vk| is_down(vk)) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    let stuck: Vec<u16> = MODIFIERS.iter().copied().filter(|&vk| is_down(vk)).collect();
    if stuck.is_empty() {
        return;
    }
    let mut inputs = Vec::new();
    if stuck.iter().any(|&vk| vk == 0x5B || vk == 0x5C) {
        inputs.extend([key(VK_MASK, false), key(VK_MASK, true)]);
    }
    inputs.extend(stuck.iter().map(|&vk| key(vk, true)));
    let _ = send(&inputs);
}

/// Ctrl+V.
pub fn send_paste() -> Result<(), PlatformError> {
    send(&[
        key(VK_CONTROL, false),
        key(VK_V, false),
        key(VK_V, true),
        key(VK_CONTROL, true),
    ])
}

/// Types `text` as Unicode key events (independent of the keyboard layout), `batch` UTF-16 units per call.
pub fn type_text(text: &str, batch: usize) -> Result<(), PlatformError> {
    let mut inputs = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        match unit {
            0x0D => {}
            0x0A => inputs.extend([key(VK_RETURN, false), key(VK_RETURN, true)]),
            u => inputs.extend([unicode(u, false), unicode(u, true)]),
        }
    }
    for chunk in inputs.chunks(batch.max(1) * 2) {
        send(chunk)?;
    }
    Ok(())
}
