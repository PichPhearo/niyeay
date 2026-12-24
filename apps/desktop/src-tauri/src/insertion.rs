//! Opens Niyeay from any program with a shortcut, and puts text back into that
//! program.
//!
//! Only the shortcut is registered with the system. Other keys are never seen.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow, plugin::TauriPlugin};
use tauri_plugin_global_shortcut::{Builder, GlobalShortcutExt, Shortcut, ShortcutState};

use crate::{
    external_window::{ExternalWindow, InFront, in_front, shortcut_keys_are_up},
    home_window, shortcut,
    window_mode::{self, Form},
};

/// Sent to the page when `InsertionInfo` changed.
const CHANGED: &str = "insertion-changed";
/// Tells the page to show Niyeay shrinking, and then to call `show_icon`.
const SHRINKING: &str = "window-shrinking";
/// How long the user may hold the keys before nothing is inserted.
const RELEASE_TIME: Duration = Duration::from_secs(2);
/// How long the other window may take to come to the front.
const ACTIVATE_TIME: Duration = Duration::from_secs(1);
const CHECK_EVERY: Duration = Duration::from_millis(10);

#[derive(Default)]
pub struct Insertion(Mutex<Target>);

#[derive(Default)]
struct Target {
    /// Where the user was when they pressed the shortcut.
    window: Option<ExternalWindow>,
    /// `None` only before [`register_shortcut`].
    shortcut: Option<Shortcut>,
    shortcut_taken: bool,
}

impl Target {
    fn shortcut_label(&self) -> String {
        self.shortcut
            .as_ref()
            .map(shortcut::label)
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertionInfo {
    /// The title of the window that gets the text. Empty if it has none.
    target: Option<String>,
    /// The keys that open Niyeay, such as `Ctrl+Alt+K`.
    shortcut: String,
    /// True if another program already uses the shortcut.
    shortcut_taken: bool,
}

impl Insertion {
    fn lock(&self) -> MutexGuard<'_, Target> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn info(&self) -> InsertionInfo {
        let target = self.lock();
        InsertionInfo {
            target: target.window.map(ExternalWindow::title),
            shortcut: target.shortcut_label(),
            shortcut_taken: target.shortcut_taken,
        }
    }
}

/// Handles the shortcut. It works after [`register_shortcut`].
pub fn shortcut_plugin() -> TauriPlugin<tauri::Wry> {
    Builder::new()
        .with_handler(|app, _, event| {
            if event.state == ShortcutState::Pressed
                && let Err(error) = open_or_leave(app)
            {
                eprintln!("The shortcut failed: {error}");
            }
        })
        .build()
}

/// Niyeay also works without the shortcut, so a failure only shows a message.
pub fn register_shortcut(app: &AppHandle, saved: &str) {
    let usual = niyeay_user_data::Settings::default().shortcut;
    let Ok(shortcut) = shortcut::parse(saved).or_else(|_| shortcut::parse(&usual)) else {
        return;
    };
    let failed = app.global_shortcut().register(shortcut).is_err();
    let insertion = app.state::<Insertion>();
    let mut target = insertion.lock();
    target.shortcut = Some(shortcut);
    target.shortcut_taken = failed;
}

/// The keys of the shortcut, and whether another program already uses them.
pub fn shortcut_state(app: &AppHandle) -> (String, bool) {
    let insertion = app.state::<Insertion>();
    let target = insertion.lock();
    (target.shortcut_label(), target.shortcut_taken)
}

/// Uses another shortcut from now on. `save` gets its name. After an error the
/// old shortcut still works.
// The lock is never held while the system is asked: it answers on the thread
// that also handles the shortcut, which needs the lock.
pub fn change_shortcut(
    app: &AppHandle,
    text: &str,
    save: impl FnOnce(String) -> Result<(), String>,
) -> Result<(), String> {
    let new = shortcut::parse(text)?;
    let label = shortcut::label(&new);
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
    let insertion = app.state::<Insertion>();
    let old = {
        let mut target = insertion.lock();
        target.shortcut_taken = false;
        target.shortcut.replace(new)
    };
    if let Some(old) = old.filter(|old| *old != new && shortcuts.is_registered(*old))
        && let Err(error) = shortcuts.unregister(old)
    {
        eprintln!("The old shortcut still works: {error}");
    }
    app.emit(CHANGED, insertion.info()).map_err(describe)
}

/// The window in front. The main window of Niyeay counts as another program.
fn front(app: &AppHandle) -> InFront {
    in_front(home(app))
}

fn home(app: &AppHandle) -> Option<ExternalWindow> {
    let window = app.get_webview_window(home_window::LABEL)?;
    ExternalWindow::of(&window).ok()
}

/// The main window is hidden now, so text can no longer go there.
pub fn forget_home(app: &AppHandle) -> Result<(), String> {
    let insertion = app.state::<Insertion>();
    let home = home(app);
    {
        let mut target = insertion.lock();
        if home.is_none() || target.window != home {
            return Ok(());
        }
        target.window = None;
    }
    app.emit(CHANGED, insertion.info()).map_err(describe)
}

/// Opens the typing box, or closes it if Niyeay is already in front.
fn open_or_leave(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("The window is closed.")?;
    if front(app) == InFront::Niyeay {
        close_box(window)
    } else {
        open_box(window)
    }
}

/// Remembers the program in front, for when a click on the icon takes the
/// focus. The page hears about a change, because an open box shows the title.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn remember_program(window: WebviewWindow) -> Result<(), String> {
    let insertion = window.state::<Insertion>();
    if remember_front(&insertion, front(window.app_handle())) {
        window.emit(CHANGED, insertion.info()).map_err(describe)?;
    }
    Ok(())
}

/// Returns true if another program is in front than last time.
fn remember_front(insertion: &Insertion, front: InFront) -> bool {
    let front = match front {
        InFront::Niyeay => return false,
        InFront::Other(window) => Some(window),
        InFront::Nothing => None,
    };
    let mut target = insertion.lock();
    let is_new = target.window != front;
    target.window = front;
    is_new
}

/// Opens the typing box for the program in front.
// Like `close_box` not async, so that it runs on the thread that owns the window.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn open_box(window: WebviewWindow) -> Result<(), String> {
    let insertion = window.state::<Insertion>();
    remember_front(&insertion, front(window.app_handle()));
    window.unminimize().map_err(describe)?;
    window_mode::change(&window, Form::Box)?;
    window.show().map_err(describe)?;
    window.set_focus().map_err(describe)?;
    window.emit(CHANGED, insertion.info()).map_err(describe)
}

/// Goes back to the other program and lets the page shrink Niyeay to the icon.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn close_box(window: WebviewWindow) -> Result<(), String> {
    go_back(&window);
    window.emit(SHRINKING, ()).map_err(describe)
}

/// Goes back to the other program and hides Niyeay. The tray symbol stays.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn hide_window(window: WebviewWindow) -> Result<(), String> {
    go_back(&window);
    window_mode::hide(&window)
}

/// Gives the focus back to the other program if Niyeay has it.
fn go_back(window: &WebviewWindow) {
    let target = window.state::<Insertion>().lock().window;
    if front(window.app_handle()) == InFront::Niyeay
        && let Some(target) = target.filter(|target| target.exists())
    {
        target.activate();
    }
}

#[expect(clippy::needless_pass_by_value, reason = "used with `map_err`")]
fn describe(error: tauri::Error) -> String {
    error.to_string()
}

#[tauri::command]
pub fn insertion_info(insertion: State<'_, Insertion>) -> InsertionInfo {
    insertion.info()
}

/// Pastes the clipboard into the window the user came from.
// Async, because it waits for the user and for the other window.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn paste_into_target(app: AppHandle, insertion: State<'_, Insertion>) -> Result<(), String> {
    let home = home(&app);
    let target = insertion.lock().window;
    let target = target.ok_or("First click where you want to type, then open Niyeay.")?;
    if !target.exists() {
        return Err("The other window was closed. Your text is copied.".to_owned());
    }
    // A held Enter would go to the other program, and could send a message.
    if !wait_until(RELEASE_TIME, shortcut_keys_are_up) {
        return Err("Let go of the keys and try again.".to_owned());
    }
    // The user may have gone somewhere else in the meantime.
    if in_front(home) != InFront::Niyeay {
        return Err("Nothing was inserted, because you left Niyeay.".to_owned());
    }
    target.activate();
    let is_ready = wait_until(ACTIVATE_TIME, || in_front(home) == InFront::Other(target));
    if is_ready && target.paste() {
        Ok(())
    } else {
        Err("The other window did not open. Your text is copied: press Ctrl+V there.".to_owned())
    }
}

/// Checks until `condition` is true. Returns false if that takes too long.
fn wait_until(limit: Duration, condition: impl Fn() -> bool) -> bool {
    let started = Instant::now();
    while !condition() {
        if started.elapsed() >= limit {
            return false;
        }
        thread::sleep(CHECK_EVERY);
    }
    true
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn waits_until_the_condition_is_true() {
        let checks = Cell::new(0);
        let third_time = || {
            checks.set(checks.get() + 1);
            checks.get() == 3
        };
        assert!(wait_until(Duration::from_secs(5), third_time));
        assert_eq!(checks.get(), 3);
    }

    #[test]
    fn stops_waiting_after_the_limit() {
        assert!(!wait_until(Duration::from_millis(20), || false));
        assert!(wait_until(Duration::ZERO, || true));
    }
}
