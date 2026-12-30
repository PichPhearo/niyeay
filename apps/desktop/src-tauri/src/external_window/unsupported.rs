//! Other systems than Windows and macOS: text cannot be inserted yet.

use tauri::WebviewWindow;

use super::InFront;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalWindow;

impl ExternalWindow {
    pub fn of(_window: &WebviewWindow) -> tauri::Result<Self> {
        Ok(Self)
    }

    pub fn title(self) -> String {
        String::new()
    }

    pub fn exists(self) -> bool {
        false
    }

    pub fn activate(self) {}

    pub fn paste(self) -> bool {
        false
    }

    pub fn copy(self) -> bool {
        false
    }

    pub fn is_terminal(self) -> bool {
        false
    }
}

pub mod clipboard {
    use super::ExternalWindow;

    pub struct Saved;

    pub fn version() -> u32 {
        0
    }

    pub fn belongs_to(_owner: ExternalWindow) -> bool {
        false
    }

    pub fn text() -> Option<String> {
        None
    }

    pub fn save() -> Option<Saved> {
        None
    }

    pub fn put_text(_owner: ExternalWindow, _text: &str) -> bool {
        false
    }

    pub fn restore(_owner: ExternalWindow, _saved: &Saved) -> bool {
        false
    }
}

pub fn in_front(_home: Option<ExternalWindow>) -> InFront {
    InFront::Nothing
}

pub fn keep_menus_closed() {}

pub fn shortcut_keys_are_up() -> bool {
    true
}
