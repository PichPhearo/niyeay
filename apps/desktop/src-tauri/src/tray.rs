//! The symbol near the clock. It keeps Niyeay reachable while its windows are
//! hidden, and is the place to quit.

use tauri::{
    AppHandle, Manager, WebviewWindow, Window, WindowEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::{home_window, insertion, voice::Voice, window_mode};

const TRAY: &str = "main";
const OPEN: &str = "open";
const SETTINGS: &str = "settings";
const FULL: &str = "full";
const TOGGLE: &str = "toggle";
const QUIT: &str = "quit";

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let line = || PredefinedMenuItem::separator(app);
    let menu = Menu::with_items(
        app,
        &[
            &item(OPEN, "Open Niyeay")?,
            &item(SETTINGS, "Settings")?,
            &line()?,
            &item(TOGGLE, "Show or hide the icon")?,
            &item(FULL, "Open full typing window")?,
            &line()?,
            &item(QUIT, "Exit")?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("Niyeay")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                home_window::open(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        OPEN => home_window::open(app),
        SETTINGS => home_window::open_settings(app),
        FULL => with_window(app, open_full),
        TOGGLE => with_window(app, window_mode::toggle),
        QUIT => app.exit(0),
        _ => {}
    }
}

/// Someone started Niyeay while it was already running.
pub fn on_second_start(app: &AppHandle) {
    home_window::open(app);
}

/// Closing a window only hides it. Without a tray symbol, closing the floating
/// window quits, because there would be no other way to do so.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let app = window.app_handle();
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    if window.label() == home_window::LABEL {
        api.prevent_close();
        app.state::<Voice>().cancel(home_window::LABEL);
        let hidden = window.hide().map_err(|error| error.to_string());
        if let Err(error) = hidden.and_then(|()| insertion::forget_home(app)) {
            eprintln!("The main window could not be hidden: {error}");
        }
    } else if app.tray_by_id(TRAY).is_some() {
        api.prevent_close();
        with_window(app, window_mode::hide);
    }
}

fn open_full(window: &WebviewWindow) -> Result<(), String> {
    window_mode::show_full_window(window.clone())
}

fn with_window(app: &AppHandle, action: impl FnOnce(&WebviewWindow) -> Result<(), String>) {
    if let Some(window) = app.get_webview_window("main")
        && let Err(error) = action(&window)
    {
        eprintln!("The window could not be changed: {error}");
    }
}
