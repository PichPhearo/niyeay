//! The Windows version. Every `unsafe` block calls one documented function with
//! plain values or buffers that outlive the call. Window handles may be out of
//! date; Windows then reports a failure.

use tauri::WebviewWindow;
use windows::Win32::{
    Foundation::HWND,
    System::Threading::GetCurrentProcessId,
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
            KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_INSERT,
            VK_LWIN, VK_MENU, VK_RETURN, VK_RWIN, VK_SHIFT, VK_V,
        },
        WindowsAndMessaging::{
            GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindow,
            SetForegroundWindow,
        },
    },
};

use super::InFront;

/// A key that no keyboard has.
const NO_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

/// Parts of Windows itself that take no text.
const SHELL_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

/// Windows with a command line. Khmer text there would be run as a command.
const TERMINAL_CLASSES: [&str; 4] = [
    "ConsoleWindowClass",
    "CASCADIA_HOSTING_WINDOW_CLASS",
    "mintty",
    "PuTTY",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalWindow {
    /// An `HWND`, kept as a number so that it can move between threads.
    handle: isize,
    /// Windows uses handles again, so the owner is checked too.
    process: u32,
}

impl ExternalWindow {
    /// A window of Niyeay itself that takes text like another program.
    pub fn of(window: &WebviewWindow) -> tauri::Result<Self> {
        Ok(Self::from_hwnd(window.hwnd()?))
    }

    fn from_hwnd(window: HWND) -> Self {
        Self {
            handle: window.0 as isize,
            process: process_of(window),
        }
    }

    pub fn title(self) -> String {
        let mut buffer = [0; 256];
        let length = unsafe { GetWindowTextW(self.hwnd(), &mut buffer) };
        text(&buffer, length)
    }

    pub fn exists(self) -> bool {
        unsafe { IsWindow(Some(self.hwnd())) }.as_bool() && process_of(self.hwnd()) == self.process
    }

    /// Asks Windows to bring the window to the front. Check with [`in_front`].
    pub fn activate(self) {
        // A refusal is found by the check.
        let _ = unsafe { SetForegroundWindow(self.hwnd()) };
    }

    /// Presses Ctrl+V, but only if this window is in front.
    pub fn paste(self) -> bool {
        self.press_with_control(VK_V, KEYBD_EVENT_FLAGS(0))
    }

    /// Presses Ctrl+Insert, but only if this window is in front. It copies like
    /// Ctrl+C, which would also stop programs in a command line.
    pub fn copy(self) -> bool {
        self.press_with_control(VK_INSERT, KEYEVENTF_EXTENDEDKEY)
    }

    pub fn is_terminal(self) -> bool {
        TERMINAL_CLASSES.contains(&class_of(self.hwnd()).as_str())
    }

    fn press_with_control(self, pressed: VIRTUAL_KEY, kind: KEYBD_EVENT_FLAGS) -> bool {
        if Self::from_hwnd(unsafe { GetForegroundWindow() }) != self || !self.exists() {
            return false;
        }
        send(&[
            key(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
            key(pressed, kind),
            key(pressed, kind | KEYEVENTF_KEYUP),
            key(VK_CONTROL, KEYEVENTF_KEYUP),
        ])
    }

    pub(super) fn hwnd(self) -> HWND {
        HWND(self.handle as *mut _)
    }
}

/// `home` is the main window of Niyeay, if it is there. It counts as another
/// program, so that the user can type into it with the typing box.
pub fn in_front(home: Option<ExternalWindow>) -> InFront {
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() {
        return InFront::Nothing;
    }
    let found = ExternalWindow::from_hwnd(window);
    if found.process == unsafe { GetCurrentProcessId() } && home != Some(found) {
        return InFront::Niyeay;
    }
    if SHELL_CLASSES.contains(&class_of(window).as_str()) {
        return InFront::Nothing;
    }
    InFront::Other(found)
}

/// Call while the keys of a shortcut are down. Programs never see its last key, so
/// for them Alt was pressed alone. That opens a menu when the user lets go of it.
pub fn keep_menus_closed() {
    send(&[
        key(NO_KEY, KEYBD_EVENT_FLAGS(0)),
        key(NO_KEY, KEYEVENTF_KEYUP),
    ]);
}

/// Returns false if Windows did not accept all of them.
fn send(inputs: &[INPUT]) -> bool {
    let size = i32::try_from(size_of::<INPUT>()).unwrap_or_default();
    let sent = unsafe { SendInput(inputs, size) };
    usize::try_from(sent) == Ok(inputs.len())
}

/// Whether the user has let go of Enter and the keys used in shortcuts. No
/// other key is looked at.
pub fn shortcut_keys_are_up() -> bool {
    let keys = [VK_RETURN, VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN];
    keys.iter()
        // Negative means that the key is down.
        .all(|key| unsafe { GetAsyncKeyState(i32::from(key.0)) } >= 0)
}

fn class_of(window: HWND) -> String {
    let mut buffer = [0; 64];
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    text(&buffer, length)
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&raw mut process)) };
    process
}

fn key(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

pub(super) fn text(buffer: &[u16], length: i32) -> String {
    let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
    String::from_utf16_lossy(&buffer[..length])
}

#[cfg(test)]
mod tests {
    use windows::{
        Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
        },
        core::w,
    };

    use super::*;

    #[test]
    fn notices_closed_windows_and_reused_handles() {
        // An invisible window that never takes the focus.
        let created = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Test ខ្មែរ"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        };
        let hwnd = created.unwrap();
        let window = ExternalWindow::from_hwnd(hwnd);
        assert!(window.exists());
        assert_eq!(window.title(), "Test ខ្មែរ");
        let other_owner = ExternalWindow {
            process: window.process + 1,
            ..window
        };
        assert!(!other_owner.exists());

        unsafe { DestroyWindow(hwnd) }.unwrap();
        assert!(!window.exists());
        assert!(!window.paste());
        assert!(!window.copy());
    }
}
