//! Windows of other programs. The only place that calls the operating system.
//!
//! Nothing here reads keys or passwords from other programs. Selected text is only
//! copied when the user presses the shortcut for it.

#[cfg(windows)]
pub mod clipboard;
#[cfg(target_os = "macos")]
#[path = "mac_clipboard.rs"]
pub mod clipboard;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(windows, target_os = "macos")))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
pub use macos::{
    ExternalWindow, ask_to_insert, can_insert, float_everywhere, in_front, is_niyeay_active,
    keep_menus_closed, set_in_home, shortcut_keys_are_up, watch,
};
#[cfg(not(any(windows, target_os = "macos")))]
pub use unsupported::{
    ExternalWindow, clipboard, in_front, keep_menus_closed, shortcut_keys_are_up,
};
#[cfg(windows)]
pub use windows::{ExternalWindow, in_front, keep_menus_closed, shortcut_keys_are_up};

/// Whether the user has allowed Niyeay to press keys in other programs. Only macOS
/// asks for that.
#[cfg(not(target_os = "macos"))]
pub const fn can_insert() -> bool {
    true
}

#[cfg(not(target_os = "macos"))]
#[expect(clippy::unnecessary_wraps, reason = "same as on macOS")]
pub const fn ask_to_insert() -> Result<(), String> {
    Ok(())
}

/// The window the user is working in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InFront {
    /// The floating window of Niyeay, or one of its menus.
    Niyeay,
    Other(ExternalWindow),
    /// The desktop, the taskbar or no window at all.
    Nothing,
}
