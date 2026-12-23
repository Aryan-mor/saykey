//! The clipboard: snapshot and restore, and text that stays out of clipboard history and cloud sync.

use std::time::Duration;

use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardSequenceNumber,
    OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::core::{PCWSTR, w};

use crate::types::PlatformError;

const CF_TEXT: u32 = 1;
const CF_BITMAP: u32 = 2;
const CF_METAFILEPICT: u32 = 3;
const CF_OEMTEXT: u32 = 7;
const CF_DIB: u32 = 8;
const CF_PALETTE: u32 = 9;
const CF_UNICODETEXT: u32 = 13;
const CF_ENHMETAFILE: u32 = 14;
const CF_LOCALE: u32 = 16;
const CF_DIBV5: u32 = 17;
const CF_OWNERDISPLAY: u32 = 0x80;
const CF_DSPBITMAP: u32 = 0x82;
const CF_DSPMETAFILEPICT: u32 = 0x83;
const CF_DSPENHMETAFILE: u32 = 0x8E;

/// Formats whose data is not a global memory block, or is owner-drawn: never copied.
const NOT_MEMORY: [u32; 8] = [
    CF_BITMAP,
    CF_METAFILEPICT,
    CF_PALETTE,
    CF_ENHMETAFILE,
    CF_OWNERDISPLAY,
    CF_DSPBITMAP,
    CF_DSPMETAFILEPICT,
    CF_DSPENHMETAFILE,
];

/// Open clipboard; closed on drop.
struct Open;

impl Open {
    fn new(retries: u32, delay: Duration) -> Result<Self, PlatformError> {
        for _ in 0..retries.max(1) {
            if unsafe { OpenClipboard(None) }.is_ok() {
                return Ok(Open);
            }
            std::thread::sleep(delay);
        }
        Err(PlatformError::ClipboardBusy)
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

/// Everything that was on the clipboard, as raw bytes per format.
pub struct Snapshot {
    formats: Vec<(u32, Vec<u8>)>,
}

fn read_format(format: u32) -> Option<Vec<u8>> {
    let handle = unsafe { GetClipboardData(format) }.ok()?;
    let mem = HGLOBAL(handle.0);
    let size = unsafe { GlobalSize(mem) };
    let ptr = unsafe { GlobalLock(mem) };
    if ptr.is_null() {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), size) }.to_vec();
    let _ = unsafe { GlobalUnlock(mem) };
    Some(bytes)
}

/// Formats Windows synthesizes from another present format; restoring the original is enough.
fn is_synthesized(format: u32, present: &[u32]) -> bool {
    let has = |f| present.contains(&f);
    match format {
        CF_TEXT | CF_OEMTEXT | CF_LOCALE => has(CF_UNICODETEXT),
        CF_DIBV5 => has(CF_DIB),
        _ => false,
    }
}

/// Copies the clipboard, unless it holds more than `max_bytes` (then `None`: it will not be restored).
pub fn snapshot(max_bytes: usize, retries: u32, delay: Duration) -> Result<Option<Snapshot>, PlatformError> {
    let _open = Open::new(retries, delay)?;
    let mut present = Vec::new();
    let mut f = 0;
    loop {
        f = unsafe { EnumClipboardFormats(f) };
        if f == 0 {
            break;
        }
        present.push(f);
    }
    let mut formats = Vec::new();
    let mut total = 0usize;
    for &format in present.iter().filter(|f| !NOT_MEMORY.contains(f)) {
        if is_synthesized(format, &present) {
            continue;
        }
        if let Some(bytes) = read_format(format) {
            total += bytes.len();
            if total > max_bytes {
                log::warn!("clipboard over {max_bytes} bytes; it will not be restored");
                return Ok(None);
            }
            formats.push((format, bytes));
        }
    }
    Ok(Some(Snapshot { formats }))
}

fn put(format: u32, bytes: &[u8]) -> Result<(), PlatformError> {
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)).map_err(|e| super::os_err(&e))?;
        let ptr = GlobalLock(mem);
        if ptr.is_null() {
            let _ = GlobalFree(Some(mem));
            return Err(PlatformError::Os("GlobalLock failed".into()));
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.cast::<u8>(), bytes.len());
        let _ = GlobalUnlock(mem);
        if SetClipboardData(format, Some(HANDLE(mem.0))).is_err() {
            let _ = GlobalFree(Some(mem));
            return Err(PlatformError::Os("SetClipboardData failed".into()));
        }
    }
    Ok(())
}

fn register(name: PCWSTR) -> u32 {
    unsafe { RegisterClipboardFormatW(name) }
}

/// Replaces the clipboard with `text`, marked so clipboard managers, Win+V history and cloud sync skip it.
pub fn set_private_text(text: &str, retries: u32, delay: Duration) -> Result<(), PlatformError> {
    let _open = Open::new(retries, delay)?;
    unsafe { EmptyClipboard() }.map_err(|e| super::os_err(&e))?;
    let utf16: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    put(CF_UNICODETEXT, &utf16)?;
    let zero = 0u32.to_le_bytes();
    put(
        register(w!("ExcludeClipboardContentFromMonitorProcessing")),
        &zero,
    )?;
    put(register(w!("CanIncludeInClipboardHistory")), &zero)?;
    put(register(w!("CanUploadToCloudClipboard")), &zero)?;
    Ok(())
}

/// Puts a snapshot back.
pub fn restore(snapshot: &Snapshot, retries: u32, delay: Duration) -> Result<(), PlatformError> {
    let _open = Open::new(retries, delay)?;
    unsafe { EmptyClipboard() }.map_err(|e| super::os_err(&e))?;
    for (format, bytes) in &snapshot.formats {
        if let Err(e) = put(*format, bytes) {
            log::warn!("clipboard format {format} not restored: {e}");
        }
    }
    Ok(())
}

/// Changes every time anyone writes the clipboard.
pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}
