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
            KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RETURN,
            VK_RWIN, VK_SHIFT, VK_V,
        },
        WindowsAndMessaging::{
            GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindow,
            SetForegroundWindow,
        },
    },
};

use super::InFront;

/// Parts of Windows itself that take no text.
const SHELL_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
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
        if Self::from_hwnd(unsafe { GetForegroundWindow() }) != self || !self.exists() {
            return false;
        }
        let inputs = [
            key(VK_CONTROL, true),
            key(VK_V, true),
            key(VK_V, false),
            key(VK_CONTROL, false),
        ];
        let size = i32::try_from(size_of::<INPUT>()).unwrap_or_default();
        let sent = unsafe { SendInput(&inputs, size) };
        usize::try_from(sent) == Ok(inputs.len())
    }

    fn hwnd(self) -> HWND {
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
    let mut buffer = [0; 64];
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    if SHELL_CLASSES.contains(&text(&buffer, length).as_str()) {
        return InFront::Nothing;
    }
    InFront::Other(found)
}

/// Whether the user has let go of Enter and the keys used in shortcuts. No
/// other key is looked at.
pub fn shortcut_keys_are_up() -> bool {
    let keys = [VK_RETURN, VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN];
    keys.iter()
        // Negative means that the key is down.
        .all(|key| unsafe { GetAsyncKeyState(i32::from(key.0)) } >= 0)
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&raw mut process)) };
    process
}

fn key(key: VIRTUAL_KEY, down: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: if down {
                    KEYBD_EVENT_FLAGS(0)
                } else {
                    KEYEVENTF_KEYUP
                },
                ..Default::default()
            },
        },
    }
}

fn text(buffer: &[u16], length: i32) -> String {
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
    }
}
