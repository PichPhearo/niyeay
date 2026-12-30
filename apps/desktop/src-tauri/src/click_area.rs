//! Limits a window to parts of itself, so that clicks beside them reach the
//! program below. Also keeps this window out of the taskbar.

use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow};

/// A rectangle inside the window.
pub type Part = (PhysicalPosition<i32>, PhysicalSize<i32>);

/// Call this once for a window before [`limit`].
#[cfg(windows)]
pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
    on_windows::prepare(window)
}

#[cfg(windows)]
pub fn limit(window: &WebviewWindow, parts: &[Part]) -> tauri::Result<()> {
    on_windows::limit(window, parts)
}

#[cfg(target_os = "macos")]
pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
    crate::external_window::float_everywhere(window)
}

/// The floating window is there on every desktop.
#[cfg(not(any(windows, target_os = "macos")))]
pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
    window.set_visible_on_all_workspaces(true)
}

/// Other systems cannot do this yet: the see-through part takes the clicks.
#[cfg(not(windows))]
#[expect(clippy::unnecessary_wraps, reason = "same as on Windows")]
pub fn limit(_window: &WebviewWindow, _parts: &[Part]) -> tauri::Result<()> {
    Ok(())
}

#[cfg(windows)]
mod on_windows {
    use std::io;

    use tauri::WebviewWindow;
    use windows::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{
            BLACKNESS, CombineRgn, CreateRectRgn, DeleteObject, GetWindowDC, PatBlt, RGN_OR,
            ReleaseDC, SetWindowRgn,
        },
        UI::{
            Shell::{DefSubclassProc, SetWindowSubclass},
            WindowsAndMessaging::{
                GWL_EXSTYLE, GetWindowLongPtrW, STYLESTRUCT, SetWindowLongPtrW, WM_NCACTIVATE,
                WM_NCPAINT, WM_STYLECHANGING, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
            },
        },
    };

    use super::Part;

    /// Windows sends these to paint the frame. They have no official names.
    const WM_NCUAHDRAWCAPTION: u32 = 0xAE;
    const WM_NCUAHDRAWFRAME: u32 = 0xAF;

    pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
        let window = window.hwnd()?;
        // SAFETY: the window is alive while the caller holds it, and this runs on
        // its thread. `as_floating` uses no data of ours.
        let added = unsafe { SetWindowSubclass(window, Some(as_floating), 1, 0) };
        if !added.as_bool() {
            return Err(io::Error::last_os_error().into());
        }
        // SAFETY: only changes numbers. `as_floating` hears about it and adds
        // what a floating window needs.
        unsafe { SetWindowLongPtrW(window, GWL_EXSTYLE, GetWindowLongPtrW(window, GWL_EXSTYLE)) };
        Ok(())
    }

    pub fn limit(window: &WebviewWindow, parts: &[Part]) -> tauri::Result<()> {
        let window = window.hwnd()?;
        let mut region = None;
        for (from, size) in parts {
            // SAFETY: only takes numbers.
            let part =
                unsafe { CreateRectRgn(from.x, from.y, from.x + size.width, from.y + size.height) };
            if let Some(all) = region {
                // SAFETY: both regions were made here. `part` is not used
                // after it is deleted.
                unsafe {
                    CombineRgn(Some(all), Some(all), Some(part), RGN_OR);
                    let _ = DeleteObject(part.into());
                }
            } else {
                region = Some(part);
            }
        }
        // SAFETY: the caller holds the window. Windows owns the region after
        // this call, so it is not used or freed here.
        let changed = unsafe { SetWindowRgn(window, region, true) };
        if changed == 0 {
            return Err(io::Error::last_os_error().into());
        }
        erase_title_bar(window);
        Ok(())
    }

    /// Clears what Windows painted behind the page. It shows through where the
    /// page is see-through.
    fn erase_title_bar(window: HWND) {
        // SAFETY: the drawing context is used only here and released.
        unsafe {
            let context = GetWindowDC(Some(window));
            // More than any screen: Windows cuts it to the size of the window.
            let _ = PatBlt(
                context,
                0,
                0,
                i32::from(i16::MAX),
                i32::from(i16::MAX),
                BLACKNESS,
            );
            ReleaseDC(Some(window), context);
        }
    }

    /// Handles two things that Windows would do wrong:
    ///
    /// - A window without a frame still has a title bar for Windows. Windows
    ///   paints it behind the page when a limited window gains or loses the
    ///   focus. This stops that.
    /// - Only the main window belongs in the taskbar and in Alt+Tab. Tauri sets
    ///   the style of the window again with many changes, so it is corrected
    ///   each time.
    unsafe extern "system" fn as_floating(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        let mut lparam = lparam;
        match message {
            WM_NCPAINT | WM_NCUAHDRAWCAPTION | WM_NCUAHDRAWFRAME => return LRESULT(0),
            // Documented: "do not repaint", but still handle the change.
            WM_NCACTIVATE => lparam = LPARAM(-1),
            // The number is negative, and Windows sends it as a `WPARAM`.
            WM_STYLECHANGING if wparam.0 as i32 == GWL_EXSTYLE.0 => {
                // SAFETY: documented to point to this until the message is handled.
                let style = unsafe { &mut *(lparam.0 as *mut STYLESTRUCT) };
                style.styleNew = style.styleNew & !WS_EX_APPWINDOW.0 | WS_EX_TOOLWINDOW.0;
            }
            _ => {}
        }
        // SAFETY: passes the message on to the next handler.
        unsafe { DefSubclassProc(window, message, wparam, lparam) }
    }
}
