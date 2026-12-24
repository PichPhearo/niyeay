//! Limits a window to parts of itself, so that clicks beside them reach the
//! program below.

use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow};

/// A rectangle inside the window.
pub type Part = (PhysicalPosition<i32>, PhysicalSize<i32>);

/// Call this once for a window before [`limit`].
#[cfg(windows)]
pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
    on_windows::prepare(window)
}

/// Without parts, the whole window is usable again.
#[cfg(windows)]
pub fn limit(window: &WebviewWindow, parts: &[Part]) -> tauri::Result<()> {
    on_windows::limit(window, parts)
}

#[cfg(not(windows))]
#[expect(clippy::unnecessary_wraps, reason = "same as on Windows")]
pub fn prepare(_window: &WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

/// Other systems cannot do this yet: the see-through part takes the clicks.
#[cfg(not(windows))]
#[expect(clippy::unnecessary_wraps, reason = "same as on Windows")]
pub fn limit(_window: &WebviewWindow, _parts: &[Part]) -> tauri::Result<()> {
    Ok(())
}

#[cfg(windows)]
mod on_windows {
    use std::{ffi::c_void, io};

    use tauri::WebviewWindow;
    use windows::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::{
            Dwm::{DWMWA_FORCE_ICONIC_REPRESENTATION, DwmSetWindowAttribute},
            Gdi::{
                BLACKNESS, CombineRgn, CreateRectRgn, DeleteObject, GetWindowDC, GetWindowRgnBox,
                PatBlt, RGN_ERROR, RGN_OR, ReleaseDC, SetWindowRgn,
            },
        },
        UI::{
            Shell::{DefSubclassProc, SetWindowSubclass},
            WindowsAndMessaging::{WM_NCACTIVATE, WM_NCPAINT},
        },
    };

    use windows::core::BOOL;

    use super::Part;

    /// Windows sends these to paint the frame. They have no official names.
    const WM_NCUAHDRAWCAPTION: u32 = 0xAE;
    const WM_NCUAHDRAWFRAME: u32 = 0xAF;

    pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
        // SAFETY: the window is alive while we hold it, and this runs on its
        // thread. `without_title_bar` uses no data of ours.
        let added = unsafe { SetWindowSubclass(window.hwnd()?, Some(without_title_bar), 1, 0) };
        if added.as_bool() {
            Ok(())
        } else {
            Err(io::Error::last_os_error().into())
        }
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
        if is_limited(window) {
            erase_title_bar(window);
        }
        show_icon_in_preview(window, !parts.is_empty());
        Ok(())
    }

    /// Chooses what the taskbar and Alt+Tab show for the window: the icon of the
    /// app, or a picture of the window. A limited window is mostly see-through,
    /// so its picture looks empty.
    fn show_icon_in_preview(window: HWND, show: bool) {
        let show = BOOL::from(show);
        // SAFETY: Windows only reads `show`, during the call.
        let changed = unsafe {
            DwmSetWindowAttribute(
                window,
                DWMWA_FORCE_ICONIC_REPRESENTATION,
                (&raw const show).cast::<c_void>(),
                size_of::<BOOL>() as u32,
            )
        };
        if let Err(error) = changed {
            // Only the preview is worse. Everything else still works.
            eprintln!("The preview could not be changed: {error}");
        }
    }

    fn is_limited(window: HWND) -> bool {
        let mut bounds = RECT::default();
        // SAFETY: only writes to `bounds`.
        unsafe { GetWindowRgnBox(window, &raw mut bounds) != RGN_ERROR }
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

    /// A window without a frame still has a title bar for Windows. Windows
    /// paints it behind the page when a limited window gains or loses the
    /// focus. This stops that.
    unsafe extern "system" fn without_title_bar(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        let mut lparam = lparam;
        if matches!(
            message,
            WM_NCACTIVATE | WM_NCPAINT | WM_NCUAHDRAWCAPTION | WM_NCUAHDRAWFRAME
        ) && is_limited(window)
        {
            if message != WM_NCACTIVATE {
                return LRESULT(0);
            }
            // Documented: "do not repaint", but still handle the change.
            lparam = LPARAM(-1);
        }
        // SAFETY: passes the message on to the next handler.
        unsafe { DefSubclassProc(window, message, wparam, lparam) }
    }
}
