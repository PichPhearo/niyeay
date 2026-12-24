//! Other systems than Windows: text cannot be inserted yet.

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
}

pub fn in_front(_home: Option<ExternalWindow>) -> InFront {
    InFront::Nothing
}

pub fn shortcut_keys_are_up() -> bool {
    true
}
