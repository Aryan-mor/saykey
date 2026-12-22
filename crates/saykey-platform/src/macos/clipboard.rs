//! The pasteboard: snapshot and restore, and text that clipboard managers are asked to skip.

use std::time::Duration;

use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::sel;
use objc2_app_kit::{
    NSPasteboard, NSPasteboardAccessBehavior, NSPasteboardItem, NSPasteboardTypeString, NSPasteboardWriting,
};
use objc2_foundation::{NSArray, NSData, NSString, ns_string};

use crate::types::PlatformError;

/// Every item on the pasteboard, as bytes per type.
pub struct Snapshot {
    items: Vec<Vec<(String, Vec<u8>)>>,
}

/// Newer versions of macOS ask the user each time an app reads the pasteboard, unless they chose to
/// always allow it.
fn may_read(pasteboard: &NSPasteboard) -> bool {
    if !pasteboard.respondsToSelector(sel!(accessBehavior)) {
        return true;
    }
    matches!(
        pasteboard.accessBehavior(),
        NSPasteboardAccessBehavior::Default | NSPasteboardAccessBehavior::AlwaysAllow
    )
}

/// Copies the pasteboard, unless it holds more than `max_bytes` (then `None`: it will not be restored).
/// Fails where reading would ask the user, so that Saykey types instead of losing what they copied.
pub fn snapshot(
    max_bytes: usize,
    _retries: u32,
    _delay: Duration,
) -> Result<Option<Snapshot>, PlatformError> {
    let pasteboard = NSPasteboard::generalPasteboard();
    if !may_read(&pasteboard) {
        return Err(PlatformError::Unsupported(
            "macOS asks before every clipboard read",
        ));
    }
    let mut items = Vec::new();
    let mut total = 0usize;
    for item in pasteboard.pasteboardItems().iter().flat_map(|items| items.iter()) {
        let mut types = Vec::new();
        for kind in &item.types() {
            let Some(data) = item.dataForType(&kind) else {
                continue;
            };
            total += data.len();
            if total > max_bytes {
                log::warn!("clipboard over {max_bytes} bytes; it will not be restored");
                return Ok(None);
            }
            types.push((kind.to_string(), data.to_vec()));
        }
        items.push(types);
    }
    Ok(Some(Snapshot { items }))
}

fn write(items: &[Retained<NSPasteboardItem>]) -> Result<(), PlatformError> {
    let pasteboard = NSPasteboard::generalPasteboard();
    pasteboard.clearContents();
    if items.is_empty() {
        return Ok(());
    }
    let objects: Vec<&ProtocolObject<dyn NSPasteboardWriting>> =
        items.iter().map(|i| ProtocolObject::from_ref(&**i)).collect();
    if pasteboard.writeObjects(&NSArray::from_slice(&objects)) {
        Ok(())
    } else {
        Err(PlatformError::ClipboardBusy)
    }
}

/// Replaces the pasteboard with `text`, with the marks clipboard managers agreed on for contents they
/// should not keep.
pub fn set_private_text(text: &str, _retries: u32, _delay: Duration) -> Result<(), PlatformError> {
    let item = NSPasteboardItem::new();
    item.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString });
    item.setData_forType(&NSData::new(), ns_string!("org.nspasteboard.ConcealedType"));
    item.setData_forType(&NSData::new(), ns_string!("org.nspasteboard.TransientType"));
    write(&[item])
}

/// Puts a snapshot back.
pub fn restore(snapshot: &Snapshot, _retries: u32, _delay: Duration) -> Result<(), PlatformError> {
    let items: Vec<Retained<NSPasteboardItem>> = snapshot
        .items
        .iter()
        .map(|types| {
            let item = NSPasteboardItem::new();
            for (kind, bytes) in types {
                item.setData_forType(&NSData::with_bytes(bytes), &NSString::from_str(kind));
            }
            item
        })
        .collect();
    write(&items)
}

/// Changes every time anyone writes the pasteboard.
pub fn sequence() -> u32 {
    NSPasteboard::generalPasteboard().changeCount() as u32
}
