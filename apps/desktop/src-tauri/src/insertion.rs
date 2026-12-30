//! Opens Niyeay from any program, and puts text back into that program.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{
    external_window::{self, ExternalWindow, InFront, clipboard, in_front, shortcut_keys_are_up},
    home_window,
    shortcuts::{self, Action},
    window_mode::{self, Form},
};

/// Sent to the page when `InsertionInfo` changed.
const CHANGED: &str = "insertion-changed";
/// Tells the page to show Niyeay shrinking, and then to call `show_icon`.
const SHRINKING: &str = "window-shrinking";
/// How long the user may hold the keys before nothing is inserted.
pub const RELEASE_TIME: Duration = Duration::from_secs(2);
/// How long the other window may take to come to the front.
const ACTIVATE_TIME: Duration = Duration::from_secs(1);
const CHECK_EVERY: Duration = Duration::from_millis(10);
const NOT_OPENED: &str = if cfg!(target_os = "macos") {
    "The other window did not open. Your text is copied: press Command+V there."
} else {
    "The other window did not open. Your text is copied: press Ctrl+V there."
};

#[derive(Default)]
pub struct Insertion(Mutex<Target>);

#[derive(Default)]
struct Target {
    /// Where the user was when they pressed the shortcut.
    window: Option<ExternalWindow>,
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
}

fn info(app: &AppHandle) -> InsertionInfo {
    let window = app.state::<Insertion>().lock().window;
    let (shortcut, shortcut_taken) = shortcuts::state(app, Action::Open);
    InsertionInfo {
        target: window.map(ExternalWindow::title),
        shortcut,
        shortcut_taken,
    }
}

/// Tells the page about a new target or shortcut.
pub fn announce(app: &AppHandle) -> Result<(), String> {
    app.emit(CHANGED, info(app)).map_err(describe)
}

/// The window in front. The main window of Niyeay counts as another program.
pub fn front(app: &AppHandle) -> InFront {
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
    announce(app)
}

/// Opens the typing box, or closes it if Niyeay is already in front.
pub fn open_or_leave(app: &AppHandle) -> Result<(), String> {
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
        announce(window.app_handle())?;
    }
    Ok(())
}

/// The user went to this program.
#[cfg(target_os = "macos")]
pub fn remember(app: &AppHandle, window: ExternalWindow) {
    if remember_front(&app.state::<Insertion>(), InFront::Other(window))
        && let Err(error) = announce(app)
    {
        eprintln!("The page does not know the program in front: {error}");
    }
}

/// The user went to the main window.
#[cfg(target_os = "macos")]
pub fn remember_home(app: &AppHandle) {
    if let Some(home) = home(app) {
        remember(app, home);
    }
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
    announce(window.app_handle())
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn insertion_info(app: AppHandle) -> InsertionInfo {
    info(&app)
}

/// Whether the user has allowed Niyeay to insert text. Only macOS asks for that.
#[tauri::command]
pub fn can_insert() -> bool {
    external_window::can_insert()
}

/// Shows where the user allows it.
#[tauri::command]
pub fn ask_to_insert() -> Result<(), String> {
    external_window::ask_to_insert()
}

/// Copies the text on systems where the page may not do that itself.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn copy_text(text: String, window: WebviewWindow) -> Result<(), String> {
    let owner = ExternalWindow::of(&window).map_err(describe)?;
    if clipboard::put_text(owner, &text) {
        Ok(())
    } else {
        Err("The clipboard is in use.".to_owned())
    }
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
    if !external_window::can_insert() {
        return Err(
            "Niyeay may not insert text yet. Open Niyeay and allow it on the page “General”. Your text is copied."
                .to_owned(),
        );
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
        Err(NOT_OPENED.to_owned())
    }
}

/// Checks until `condition` is true. Returns false if that takes too long.
pub fn wait_until(limit: Duration, condition: impl Fn() -> bool) -> bool {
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
