//! Windows of other programs. The only place that calls the operating system.
//!
//! Nothing here reads keys or passwords from other programs. Selected text is only
//! copied when the user presses the shortcut for it.

#[cfg(windows)]
pub mod clipboard;
#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
pub use unsupported::{
    ExternalWindow, clipboard, in_front, keep_menus_closed, shortcut_keys_are_up,
};
#[cfg(windows)]
pub use windows::{ExternalWindow, in_front, keep_menus_closed, shortcut_keys_are_up};

/// The window the user is working in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InFront {
    /// The floating window of Niyeay, or one of its menus.
    Niyeay,
    Other(ExternalWindow),
    /// The desktop, the taskbar or no window at all.
    Nothing,
}
