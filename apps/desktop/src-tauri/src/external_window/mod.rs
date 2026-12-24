//! Windows of other programs. The only place that calls the operating system.
//!
//! Nothing here reads keys, text or passwords from other programs.

#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
pub use unsupported::{ExternalWindow, in_front, shortcut_keys_are_up};
#[cfg(windows)]
pub use windows::{ExternalWindow, in_front, shortcut_keys_are_up};

/// The window the user is working in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InFront {
    /// The floating window of Niyeay, or one of its menus.
    Niyeay,
    Other(ExternalWindow),
    /// The desktop, the taskbar or no window at all.
    Nothing,
}
