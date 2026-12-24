//! The clipboard of Windows. Every `unsafe` block calls one documented function.
//! Memory from the clipboard is only read while the clipboard is open.

use std::{ptr, thread, time::Duration};

use windows::{
    Win32::{
        Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
        System::{
            DataExchange::{
                CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
                GetClipboardFormatNameW, GetClipboardOwner, GetClipboardSequenceNumber,
                OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
            },
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
        },
    },
    core::w,
};

use super::ExternalWindow;

/// `CF_UNICODETEXT`
const TEXT: u32 = 13;
/// Bitmaps, metafiles, palettes, and formats that belong to the other program.
/// They are not plain memory. Pictures are also there in another format.
const NOT_MEMORY: [std::ops::RangeInclusive<u32>; 5] =
    [2..=3, 9..=9, 14..=14, 0x80..=0x8E, 0x200..=0x3FF];
/// These point to the program that copied, which has moved on.
const TEMPORARY: [&str; 2] = ["DataObject", "Ole Private Data"];
/// More than this is not kept.
const MAX_SAVED: usize = 64 * 1024 * 1024;
/// Another program can use the clipboard for a moment.
const TRIES: usize = 20;
const TRY_EVERY: Duration = Duration::from_millis(10);

/// What was on the clipboard.
pub struct Saved(Vec<(u32, Vec<u8>)>);

/// Changes each time something is put on the clipboard.
pub fn version() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// Whether nobody has copied anything since `owner` put something there. The
/// version is no help for this: it can also change when a program only reads.
pub fn belongs_to(owner: ExternalWindow) -> bool {
    unsafe { GetClipboardOwner() }.is_ok_and(|window| window == owner.hwnd())
}

/// `None` if there is no text.
pub fn text() -> Option<String> {
    let _open = Open::new(None)?;
    let bytes = data(TEXT)?;
    let (units, _) = bytes.as_chunks::<2>();
    let units = units.iter().map(|&unit| u16::from_ne_bytes(unit));
    let text: Vec<u16> = units.take_while(|&unit| unit != 0).collect();
    Some(String::from_utf16_lossy(&text))
}

/// Copies what is on the clipboard, to put it back later.
pub fn save() -> Option<Saved> {
    let _open = Open::new(None)?;
    let mut saved = Vec::new();
    let mut size = 0;
    let mut format = 0;
    loop {
        format = unsafe { EnumClipboardFormats(format) };
        if format == 0 {
            return Some(Saved(saved));
        }
        if NOT_MEMORY.iter().any(|range| range.contains(&format))
            || TEMPORARY.contains(&name(format).as_str())
        {
            continue;
        }
        if let Some(bytes) = data(format) {
            size += bytes.len();
            if size > MAX_SAVED {
                return None;
            }
            saved.push((format, bytes));
        }
    }
}

/// Puts text on the clipboard. `owner` is a window of Niyeay.
pub fn put_text(owner: ExternalWindow, text: &str) -> bool {
    let units = text.encode_utf16().chain([0]);
    let bytes = units.flat_map(u16::to_ne_bytes).collect();
    restore(owner, &Saved(vec![(TEXT, bytes)]))
}

/// Replaces what is on the clipboard.
pub fn restore(owner: ExternalWindow, saved: &Saved) -> bool {
    let Some(_open) = Open::new(Some(owner.hwnd())) else {
        return false;
    };
    if unsafe { EmptyClipboard() }.is_err() {
        return false;
    }
    let all = saved.0.iter().fold(true, |all, (format, bytes)| {
        put(*format, bytes).is_some() && all
    });
    // Keeps it out of the clipboard history and other computers. It is only
    // there for a moment, or was there before.
    let private =
        unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) };
    if private != 0 && !saved.0.is_empty() {
        put(private, &[0; 4]);
    }
    all
}

/// The clipboard, closed again at the end.
struct Open;

impl Open {
    fn new(owner: Option<HWND>) -> Option<Self> {
        for _ in 0..TRIES {
            if unsafe { OpenClipboard(owner) }.is_ok() {
                return Some(Self);
            }
            thread::sleep(TRY_EVERY);
        }
        None
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

/// Only while the clipboard is open.
fn data(format: u32) -> Option<Vec<u8>> {
    let handle = unsafe { GetClipboardData(format) }.ok()?;
    let memory = HGLOBAL(handle.0);
    let start = unsafe { GlobalLock(memory) }.cast::<u8>();
    if start.is_null() {
        return None;
    }
    let size = unsafe { GlobalSize(memory) };
    // The memory has this size, and nobody changes it while it is locked.
    let bytes = unsafe { std::slice::from_raw_parts(start, size) }.to_vec();
    let _ = unsafe { GlobalUnlock(memory) };
    Some(bytes)
}

/// Only while the clipboard is open, and after it was emptied.
fn put(format: u32, bytes: &[u8]) -> Option<()> {
    // Windows cannot lock memory of size 0.
    let memory = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) }.ok()?;
    let start = unsafe { GlobalLock(memory) }.cast::<u8>();
    if !start.is_null() {
        // The new memory is large enough.
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), start, bytes.len()) };
        let _ = unsafe { GlobalUnlock(memory) };
        if unsafe { SetClipboardData(format, Some(HANDLE(memory.0))) }.is_ok() {
            // It belongs to Windows now.
            return Some(());
        }
    }
    let _ = unsafe { GlobalFree(Some(memory)) };
    None
}

/// Empty for the formats of Windows itself.
fn name(format: u32) -> String {
    let mut buffer = [0; 64];
    let length = unsafe { GetClipboardFormatNameW(format, &mut buffer) };
    super::windows::text(&buffer, length)
}
