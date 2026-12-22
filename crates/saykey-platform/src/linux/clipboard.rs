//! The clipboard: snapshot and restore, and text that clipboard managers are asked to skip.

use std::borrow::Cow;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use arboard::{Clipboard, ImageData, SetExtLinux};

use super::{is_wayland, os_err, portal, x11};
use crate::types::PlatformError;

/// What was on the clipboard.
pub enum Snapshot {
    /// Nothing Saykey could put back.
    Empty,
    Text(String),
    Image {
        width: usize,
        height: usize,
        rgba: Vec<u8>,
    },
    /// Everything the desktop portal offered, by MIME type.
    Portal(portal::remote::Offer),
}

static WRITES: AtomicU32 = AtomicU32::new(0);

/// Kept open: an X11 app has to answer for as long as others may paste.
fn open() -> Result<MutexGuard<'static, Clipboard>, PlatformError> {
    static CLIPBOARD: OnceLock<Mutex<Clipboard>> = OnceLock::new();
    if CLIPBOARD.get().is_none() {
        let _ = CLIPBOARD.set(Mutex::new(Clipboard::new().map_err(os_err)?));
    }
    let clipboard = CLIPBOARD.get().ok_or(PlatformError::ClipboardBusy)?;
    Ok(clipboard.lock().unwrap_or_else(PoisonError::into_inner))
}

fn retry<T>(
    retries: u32,
    delay: Duration,
    mut attempt: impl FnMut() -> Result<T, arboard::Error>,
) -> Result<T, PlatformError> {
    for _ in 1..retries.max(1) {
        match attempt() {
            Err(arboard::Error::ClipboardOccupied) => std::thread::sleep(delay),
            result => return result.map_err(os_err),
        }
    }
    attempt().map_err(os_err)
}

/// Copies the clipboard, unless it holds more than `max_bytes` (then `None`: it will not be restored).
pub fn snapshot(
    max_bytes: usize,
    _retries: u32,
    _delay: Duration,
) -> Result<Option<Snapshot>, PlatformError> {
    if is_wayland() && portal::remote::has_clipboard() {
        return Ok(portal::remote::read_clipboard(max_bytes)?.map(Snapshot::Portal));
    }
    let mut clipboard = open()?;
    if let Ok(text) = clipboard.get_text() {
        return Ok((text.len() <= max_bytes).then_some(Snapshot::Text(text)));
    }
    let Ok(image) = clipboard.get_image() else {
        return Ok(Some(Snapshot::Empty));
    };
    Ok((image.bytes.len() <= max_bytes).then(|| Snapshot::Image {
        width: image.width,
        height: image.height,
        rgba: image.bytes.into_owned(),
    }))
}

/// Replaces the clipboard with `text`, marked so clipboard managers do not keep it.
pub fn set_private_text(text: &str, retries: u32, delay: Duration) -> Result<(), PlatformError> {
    WRITES.fetch_add(1, Ordering::Relaxed);
    if is_wayland() && portal::remote::has_clipboard() {
        return portal::remote::offer(portal::remote::private_text(text));
    }
    let mut clipboard = open()?;
    retry(retries, delay, || {
        clipboard.set().exclude_from_history().text(text)
    })?;
    if !is_wayland() {
        // `sequence` asks on another connection; reading back makes the server take the copy first.
        let _ = clipboard.get_text();
    }
    Ok(())
}

/// Puts a snapshot back.
pub fn restore(snapshot: &Snapshot, retries: u32, delay: Duration) -> Result<(), PlatformError> {
    WRITES.fetch_add(1, Ordering::Relaxed);
    match snapshot {
        Snapshot::Portal(offer) => portal::remote::offer(offer.clone()),
        Snapshot::Empty => open()?.clear().map_err(os_err),
        Snapshot::Text(text) => {
            let mut clipboard = open()?;
            retry(retries, delay, || clipboard.set_text(text))
        }
        Snapshot::Image { width, height, rgba } => {
            let mut clipboard = open()?;
            retry(retries, delay, || {
                clipboard.set_image(ImageData {
                    width: *width,
                    height: *height,
                    bytes: Cow::Borrowed(rgba),
                })
            })
        }
    }
}

/// Changes when Saykey writes the clipboard, and when another app takes it over.
pub fn sequence() -> u32 {
    let owner = if is_wayland() {
        portal::remote::owner_changes()
    } else {
        x11::window::clipboard_owner()
    };
    WRITES.load(Ordering::Relaxed).wrapping_mul(0x9E37_79B1) ^ owner
}
