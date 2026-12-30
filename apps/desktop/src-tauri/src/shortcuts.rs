//! The shortcuts that work in every program: one opens Niyeay, one is for
//! speaking, and one converts the selected text.
//!
//! Only these are registered with the system. Other keys are never seen.

use std::sync::{Mutex, MutexGuard, PoisonError};

use niyeay_user_data::Settings;
use tauri::{AppHandle, Manager, plugin::TauriPlugin};
use tauri_plugin_global_shortcut::{Builder, GlobalShortcutExt, Shortcut, ShortcutState};

use crate::{insertion, selection, shortcut, user_data, voice};

/// What a shortcut does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Opens the typing box, or closes it.
    Open,
    /// Starts and stops voice typing.
    Talk,
    /// Converts the selected text.
    Convert,
}

#[derive(Default)]
pub struct Shortcuts(Mutex<Keys>);

#[derive(Debug, Default)]
struct Keys {
    open: Key,
    talk: Key,
    convert: Key,
}

#[derive(Debug, Clone, Copy, Default)]
struct Key {
    /// `None` before [`register`], and for speaking without voice typing.
    shortcut: Option<Shortcut>,
    /// True if another program already uses it.
    is_taken: bool,
}

impl Shortcuts {
    fn lock(&self) -> MutexGuard<'_, Keys> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Keys {
    fn of(&mut self, action: Action) -> &mut Key {
        match action {
            Action::Open => &mut self.open,
            Action::Talk => &mut self.talk,
            Action::Convert => &mut self.convert,
        }
    }

    fn action(&self, shortcut: Shortcut) -> Option<Action> {
        if self.open.shortcut == Some(shortcut) {
            Some(Action::Open)
        } else if self.talk.shortcut == Some(shortcut) {
            Some(Action::Talk)
        } else if self.convert.shortcut == Some(shortcut) {
            Some(Action::Convert)
        } else {
            None
        }
    }
}

/// Handles the shortcuts. They work after [`register`].
pub fn plugin() -> TauriPlugin<tauri::Wry> {
    Builder::new()
        .with_handler(|app, shortcut, event| {
            let action = app.state::<Shortcuts>().lock().action(*shortcut);
            let is_pressed = event.state == ShortcutState::Pressed;
            let result = match action {
                Some(Action::Open) if is_pressed => insertion::open_or_leave(app),
                Some(Action::Talk) => voice::on_talk_key(app, is_pressed),
                Some(Action::Convert) => {
                    selection::on_key(app, is_pressed);
                    Ok(())
                }
                _ => Ok(()),
            };
            if let Err(error) = result {
                eprintln!("The shortcut failed: {error}");
            }
        })
        .build()
}

/// Niyeay also works without shortcuts, so a failure only shows a message.
pub fn register(app: &AppHandle, saved: &Settings) {
    let usual = Settings::default();
    register_one(app, Action::Open, &saved.shortcut, &usual.shortcut);
    if selection::is_possible() {
        register_one(
            app,
            Action::Convert,
            &saved.convert_shortcut,
            &usual.convert_shortcut,
        );
    }
    // Without voice typing, other programs can have the keys.
    if voice::is_ready(app) {
        register_one(
            app,
            Action::Talk,
            &saved.talk_shortcut,
            &usual.talk_shortcut,
        );
    }
}

/// Voice typing was installed or removed.
pub fn update_talk(app: &AppHandle) {
    let key = *app.state::<Shortcuts>().lock().of(Action::Talk);
    match (voice::is_ready(app), key.shortcut) {
        (true, None) => {
            let saved = user_data::with(app, |store| store.settings()).unwrap_or_default();
            let usual = Settings::default().talk_shortcut;
            register_one(app, Action::Talk, &saved.talk_shortcut, &usual);
        }
        (false, Some(shortcut)) => {
            *app.state::<Shortcuts>().lock().of(Action::Talk) = Key::default();
            if !key.is_taken
                && let Err(error) = app.global_shortcut().unregister(shortcut)
            {
                eprintln!("The talk shortcut is still in use: {error}");
            }
        }
        _ => {}
    }
}

fn register_one(app: &AppHandle, action: Action, saved: &str, usual: &str) {
    let Ok(shortcut) = shortcut::parse(saved).or_else(|_| shortcut::parse(usual)) else {
        return;
    };
    let is_taken = app.global_shortcut().register(shortcut).is_err();
    *app.state::<Shortcuts>().lock().of(action) = Key {
        shortcut: Some(shortcut),
        is_taken,
    };
}

/// The keys, such as `Ctrl+Alt+K`, and whether another program already uses
/// them.
pub fn state(app: &AppHandle, action: Action) -> (String, bool) {
    let key = *app.state::<Shortcuts>().lock().of(action);
    let label = key.shortcut.as_ref().map(shortcut::label);
    (label.unwrap_or_default(), key.is_taken)
}

/// Uses other keys from now on. `save` gets their name. After an error the old
/// ones still work.
// The lock is never held while the system is asked: it answers on the thread
// that also handles the shortcuts, which needs the lock.
pub fn change(
    app: &AppHandle,
    action: Action,
    text: &str,
    save: impl FnOnce(String) -> Result<(), String>,
) -> Result<(), String> {
    let new = shortcut::parse(text)?;
    let label = shortcut::label(&new);
    let state = app.state::<Shortcuts>();
    let user = state.lock().action(new);
    if user.is_some_and(|user| user != action) {
        return Err(format!("Niyeay already uses {label} for something else."));
    }
    let shortcuts = app.global_shortcut();
    let is_same = shortcuts.is_registered(new);
    if !is_same {
        shortcuts
            .register(new)
            .map_err(|_| format!("Another app already uses {label}."))?;
    }
    if let Err(error) = save(label) {
        if !is_same {
            let _ = shortcuts.unregister(new);
        }
        return Err(error);
    }
    let changed = Key {
        shortcut: Some(new),
        is_taken: false,
    };
    let old = std::mem::replace(state.lock().of(action), changed).shortcut;
    if let Some(old) = old.filter(|old| *old != new && shortcuts.is_registered(*old))
        && let Err(error) = shortcuts.unregister(old)
    {
        eprintln!("The old shortcut still works: {error}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_shortcut_has_its_own_action() {
        let key = |text| Key {
            shortcut: shortcut::parse(text).ok(),
            is_taken: false,
        };
        let mut keys = Keys {
            open: key("Ctrl+Alt+K"),
            talk: key("Ctrl+Alt+J"),
            convert: key("Ctrl+Alt+L"),
        };
        let action = |keys: &Keys, text| keys.action(shortcut::parse(text).unwrap());
        assert_eq!(action(&keys, "Ctrl+Alt+K"), Some(Action::Open));
        assert_eq!(action(&keys, "Ctrl+Alt+J"), Some(Action::Talk));
        assert_eq!(action(&keys, "Ctrl+Alt+L"), Some(Action::Convert));
        *keys.of(Action::Talk) = key("Alt+Shift+T");
        assert_eq!(action(&keys, "Ctrl+Alt+J"), None);
        assert_eq!(action(&keys, "Alt+Shift+T"), Some(Action::Talk));
    }

    #[test]
    fn the_usual_shortcuts_can_be_used() {
        let usual = Settings::default();
        let all = [
            &usual.shortcut,
            &usual.talk_shortcut,
            &usual.convert_shortcut,
        ];
        let all = all.map(|text| shortcut::parse(text).unwrap());
        assert!(all[0] != all[1] && all[1] != all[2] && all[0] != all[2]);
    }
}
