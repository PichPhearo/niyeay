//! The main window of Niyeay, with the settings and the user's own words.
//!
//! It is called "home" in the code, because the floating window has the name
//! "main". It opens together with Niyeay, unless Windows started Niyeay. Then it is
//! made when the user first opens it, so typing alone never needs its memory.
//! Closing it only hides it.

use std::{sync::Once, thread};

use tauri::{
    AppHandle, Emitter, Manager, WebviewWindow, WebviewWindowBuilder, webview::PageLoadEvent,
};

/// The name in `tauri.conf.json`.
pub const LABEL: &str = "home";
/// Tells the page to show the settings.
const SHOW_SETTINGS: &str = "show-settings";

/// Opens the window as the user left it.
pub fn open(app: &AppHandle) {
    report(match app.get_webview_window(LABEL) {
        Some(window) => show(&window),
        None => {
            create(app.clone());
            Ok(())
        }
    });
}

/// For the menu of the floating icon.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn open_home(app: AppHandle) {
    open(&app);
}

/// Opens the window with the settings. A new window starts with them.
pub fn open_settings(app: &AppHandle) {
    report(app.emit_to(LABEL, SHOW_SETTINGS, ()));
    open(app);
}

/// In a thread of its own, because Windows can stop responding when a window is
/// made while it handles a click.
fn create(app: AppHandle) {
    thread::spawn(move || {
        let windows = &app.config().app.windows;
        let Some(config) = windows.iter().find(|config| config.label == LABEL) else {
            return;
        };
        // Shown when the page is ready, so that no empty window flashes.
        let first_load = Once::new();
        let window = WebviewWindowBuilder::from_config(&app, config).and_then(|builder| {
            builder
                .on_page_load(move |window, page| {
                    if page.event() == PageLoadEvent::Finished {
                        first_load.call_once(|| report(show(&window)));
                    }
                })
                .build()
        });
        report(window.map(|_| ()));
    });
}

fn show(window: &WebviewWindow) -> tauri::Result<()> {
    window.show()?;
    window.unminimize()?;
    window.set_focus()
}

fn report(result: tauri::Result<()>) {
    if let Err(error) = result {
        eprintln!("The main window could not be opened: {error}");
    }
}
