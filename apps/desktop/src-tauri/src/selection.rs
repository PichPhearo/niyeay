//! Converts the text that is selected in another program. The result replaces the
//! selection, or is shown in the typing box first.
//!
//! The text goes through the clipboard, like when the user copies and pastes.
//! What was there before comes back afterwards.

use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

use niyeay_transliteration::ConvertedText;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::{
    external_window::{
        ExternalWindow, InFront, can_insert, clipboard, keep_menus_closed, shortcut_keys_are_up,
    },
    home_window,
    insertion::{RELEASE_TIME, front, open_box, wait_until},
    suggestions::Suggestions,
    user_data,
};

/// Tells the floating window whether it worked.
const CONVERTED: &str = "selection-converted";
/// Sent to the typing box with a list of [`TextPart`].
const SELECTED: &str = "text-selected";
/// How long the other program may take to copy.
const COPY_TIME: Duration = Duration::from_millis(800);
/// Nobody tells when the other program has read the clipboard.
const PASTE_TIME: Duration = Duration::from_secs(1);

/// A part of the converted text.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct TextPart {
    text: String,
    /// What it was before, or `None` if it did not change.
    typed: Option<String>,
    is_sign: bool,
}

/// True while a selection is converted.
#[derive(Default)]
pub struct Converting(AtomicBool);

/// Not every system can do this yet.
pub const fn is_possible() -> bool {
    cfg!(any(windows, target_os = "macos"))
}

/// The shortcut was pressed or let go.
pub fn on_key(app: &AppHandle, is_pressed: bool) {
    if is_pressed {
        keep_menus_closed();
    } else {
        // Only now, because a held key would replace the selection with its letter.
        convert(app);
    }
}

/// Converts the selection in the window in front, without holding up Niyeay.
fn convert(app: &AppHandle) {
    if app.state::<Converting>().0.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        match convert_selection(&app) {
            // The box itself shows that it worked.
            Ok(None) => {}
            Ok(Some(previous)) => {
                tell_icon(&app, true);
                previous.put_back_later();
            }
            Err(problem) => {
                eprintln!("The selection was not converted: {problem}");
                tell_icon(&app, false);
            }
        }
        app.state::<Converting>().0.store(false, Ordering::Release);
    });
}

fn tell_icon(app: &AppHandle, worked: bool) {
    if let Err(error) = app.emit_to("main", CONVERTED, worked) {
        eprintln!("The icon does not show it: {error}");
    }
}

/// What the user had on the clipboard.
struct Previous {
    owner: ExternalWindow,
    /// `None` if it could not be kept.
    saved: Option<clipboard::Saved>,
}

impl Previous {
    fn put_back(self) {
        if let Some(saved) = self.saved
            && !clipboard::restore(self.owner, &saved)
        {
            eprintln!("The clipboard could not be put back.");
        }
    }

    fn put_back_later(self) {
        thread::sleep(PASTE_TIME);
        // The user may have copied something else in the meantime.
        if clipboard::belongs_to(self.owner) {
            self.put_back();
        }
    }
}

/// Returns what must go back to the clipboard after the other program has pasted.
fn convert_selection(app: &AppHandle) -> Result<Option<Previous>, String> {
    let window = app
        .get_webview_window("main")
        .ok_or("The window is closed.")?;
    let owner = ExternalWindow::of(&window).map_err(|error| error.to_string())?;
    if !can_insert() {
        // The settings explain what the user has to allow.
        home_window::open_settings(app);
        return Err("macOS does not let Niyeay copy and paste yet.".to_owned());
    }
    let InFront::Other(target) = front(app) else {
        return Err("No other program is in front.".to_owned());
    };
    if target.is_terminal() {
        return Err("This is a command line.".to_owned());
    }
    // Ctrl+Alt together with the pressed keys would be another shortcut.
    if !wait_until(RELEASE_TIME, shortcut_keys_are_up) {
        return Err("The keys are still pressed.".to_owned());
    }
    let saved = clipboard::save();
    let before = clipboard::version();
    if !target.copy() || !wait_until(COPY_TIME, || clipboard::version() != before) {
        return Err("Nothing is selected.".to_owned());
    }
    let selected = clipboard::text();
    let previous = Previous { owner, saved };
    let settings = user_data::with(app, |store| store.settings()).unwrap_or_default();
    let result = converted(app, selected, settings.khmer_numbers);
    if settings.convert_in_box {
        previous.put_back();
        show_in_box(app, window, &result?)?;
        return Ok(None);
    }
    match result.and_then(|(selected, new)| replace(target, owner, &selected, &new.text)) {
        Ok(()) => Ok(Some(previous)),
        Err(problem) => {
            previous.put_back();
            Err(problem)
        }
    }
}

/// Returns the selected text and what it becomes.
fn converted(
    app: &AppHandle,
    selected: Option<String>,
    khmer_numbers: bool,
) -> Result<(String, ConvertedText), String> {
    let selected = selected.ok_or("The selection is not text.")?;
    if selected.trim().is_empty() {
        return Err("Nothing is selected.".to_owned());
    }
    let new = app
        .state::<Suggestions>()
        .convert_text(&selected, khmer_numbers)?;
    Ok((selected, new))
}

fn replace(
    target: ExternalWindow,
    owner: ExternalWindow,
    selected: &str,
    new: &str,
) -> Result<(), String> {
    if new == selected {
        return Err("There is nothing to convert.".to_owned());
    }
    if !clipboard::put_text(owner, new) {
        return Err("The clipboard is in use.".to_owned());
    }
    // The user may have gone somewhere else in the meantime.
    if target.paste() {
        Ok(())
    } else {
        Err("The other window is no longer in front.".to_owned())
    }
}

/// Opens the typing box with the text. The other program keeps its selection, so
/// inserting the text replaces it.
fn show_in_box(
    app: &AppHandle,
    window: WebviewWindow,
    (_, new): &(String, ConvertedText),
) -> Result<(), String> {
    let parts = parts(new);
    // The thread that owns the window has to open it.
    app.run_on_main_thread(move || {
        let shown = open_box(window.clone())
            .and_then(|()| window.emit(SELECTED, parts).map_err(|e| e.to_string()));
        if let Err(error) = shown {
            eprintln!("The selection is not shown: {error}");
        }
    })
    .map_err(|error| error.to_string())
}

fn parts(converted: &ConvertedText) -> Vec<TextPart> {
    // A text field in a page only has simple line ends.
    let part = |text: &str, typed: Option<&str>, is_sign| TextPart {
        text: text.replace("\r\n", "\n").replace('\r', "\n"),
        typed: typed.map(str::to_owned),
        is_sign,
    };
    let mut parts = Vec::new();
    let mut end = 0;
    for change in &converted.changes {
        parts.push(part(&converted.text[end..change.place.start], None, false));
        let new = &converted.text[change.place.clone()];
        parts.push(part(new, Some(&change.typed), change.is_sign));
        end = change.place.end;
    }
    parts.push(part(&converted.text[end..], None, false));
    parts.retain(|part| !part.text.is_empty());
    parts
}

#[cfg(test)]
mod tests {
    use niyeay_transliteration::Change;

    use super::*;

    #[test]
    fn the_box_gets_each_changed_word() {
        let text = "Hi ទៅ។\r\nok".to_owned();
        let change = |new: &str, typed: &str, is_sign| {
            let start = text.find(new).unwrap();
            Change {
                place: start..start + new.len(),
                typed: typed.to_owned(),
                is_sign,
            }
        };
        let changes = vec![change("ទៅ", "tov", false), change("។", ".", true)];
        let converted = ConvertedText {
            text: text.clone(),
            changes,
        };
        let parts = parts(&converted);
        let parts: Vec<_> = parts
            .iter()
            .map(|part| (part.text.as_str(), part.typed.as_deref(), part.is_sign))
            .collect();
        assert_eq!(
            parts,
            [
                ("Hi ", None, false),
                ("ទៅ", Some("tov"), false),
                ("។", Some("."), true),
                ("\nok", None, false),
            ]
        );
    }
}
