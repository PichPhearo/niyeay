//! The clipboard of macOS.

use std::sync::atomic::{AtomicIsize, Ordering};

use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardTypeString, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSData, NSString, ns_string};

use super::ExternalWindow;

/// More than this is not kept.
const MAX_SAVED: usize = 64 * 1024 * 1024;
/// Files that the other program would only write when somebody asks for them.
const PROMISED: &str = "com.apple.pasteboard.promised";

/// The version after Niyeay put something there.
static OWN_VERSION: AtomicIsize = AtomicIsize::new(-1);

/// What was on the clipboard: for each thing, its forms with their names.
pub struct Saved(Vec<Vec<(String, Vec<u8>)>>);

/// Changes each time something is put on the clipboard.
pub fn version() -> isize {
    NSPasteboard::generalPasteboard().changeCount()
}

/// Whether nobody has copied anything since Niyeay put something there.
pub fn belongs_to(_owner: ExternalWindow) -> bool {
    version() == OWN_VERSION.load(Ordering::Acquire)
}

/// `None` if there is no text.
pub fn text() -> Option<String> {
    // SAFETY: a constant of macOS.
    let kind = unsafe { NSPasteboardTypeString };
    let text = NSPasteboard::generalPasteboard().stringForType(kind)?;
    Some(text.to_string())
}

/// Copies what is on the clipboard, to put it back later.
pub fn save() -> Option<Saved> {
    let mut size = 0;
    let mut saved = Vec::new();
    let items = NSPasteboard::generalPasteboard().pasteboardItems();
    for item in items.iter().flat_map(|items| items.iter()) {
        let mut forms = Vec::new();
        for kind in item.types().iter() {
            let name = kind.to_string();
            if name.starts_with(PROMISED) {
                continue;
            }
            if let Some(data) = item.dataForType(&kind) {
                size += data.len();
                if size > MAX_SAVED {
                    return None;
                }
                forms.push((name, data.to_vec()));
            }
        }
        saved.push(forms);
    }
    Some(Saved(saved))
}

/// Puts text on the clipboard.
pub fn put_text(_owner: ExternalWindow, text: &str) -> bool {
    // SAFETY: a constant of macOS.
    let kind = unsafe { NSPasteboardTypeString };
    let item = NSPasteboardItem::new();
    let is_set = item.setString_forType(&NSString::from_str(text), kind);
    is_set && replace_with(vec![item])
}

/// Replaces what is on the clipboard.
pub fn restore(_owner: ExternalWindow, saved: &Saved) -> bool {
    let items = saved.0.iter().map(|forms| {
        let item = NSPasteboardItem::new();
        for (name, data) in forms {
            item.setData_forType(&NSData::with_bytes(data), &NSString::from_str(name));
        }
        item
    });
    replace_with(items.collect())
}

fn replace_with(items: Vec<Retained<NSPasteboardItem>>) -> bool {
    // Programs that keep a history of the clipboard leave out what has this mark. The
    // text is only there for a moment, or was there before.
    if let Some(first) = items.first() {
        first.setData_forType(&NSData::new(), ns_string!("org.nspasteboard.TransientType"));
    }
    let clipboard = NSPasteboard::generalPasteboard();
    clipboard.clearContents();
    let is_empty = items.is_empty();
    let items: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = items
        .into_iter()
        .map(ProtocolObject::from_retained)
        .collect();
    let worked = is_empty || clipboard.writeObjects(&NSArray::from_retained_slice(&items));
    OWN_VERSION.store(clipboard.changeCount(), Ordering::Release);
    worked
}
