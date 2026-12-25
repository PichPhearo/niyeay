//! The symbol near the clock. It keeps Niyeay reachable while its windows are
//! hidden, and is the place to quit.

use niyeay_user_data::Language;
use tauri::{
    AppHandle, Manager, WebviewWindow, Window, WindowEvent, Wry,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::{home_window, insertion, preferences, updates::Updates, voice::Voice, window_mode};

const TRAY: &str = "main";
const OPEN: &str = "open";
const SETTINGS: &str = "settings";
const TOGGLE: &str = "toggle";
const QUIT: &str = "quit";
const UPDATE: &str = "update";

fn menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let [open, settings, toggle, quit] = match language {
        Language::English => ["Open Niyeay", "Settings", "Show or hide the icon", "Exit"],
        Language::Khmer => ["បើក Niyeay", "ការកំណត់", "បង្ហាញ ឬលាក់រូបតំណាង", "ចាកចេញ"],
    };
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let line = || PredefinedMenuItem::separator(app);
    let menu = Menu::with_items(
        app,
        &[
            &item(OPEN, open)?,
            &item(SETTINGS, settings)?,
            &line()?,
            &item(TOGGLE, toggle)?,
            &line()?,
            &item(QUIT, quit)?,
        ],
    )?;
    // For users who seldom open the main window.
    if let Some(version) = app.state::<Updates>().version() {
        let update = match language {
            Language::English => format!("Update to {version}"),
            Language::Khmer => format!("ដំឡើងកំណែថ្មី {version}"),
        };
        menu.prepend_items(&[&item(UPDATE, &update)?, &line()?])?;
    }
    Ok(menu)
}

/// Shows or removes the item for a newer version.
pub fn refresh(app: &AppHandle) {
    if let Err(error) = set_language(app, preferences::language(app)) {
        eprintln!("The tray menu could not be changed: {error}");
    }
}

/// Without a tray symbol nothing happens.
pub fn set_language(app: &AppHandle, language: Language) -> tauri::Result<()> {
    match app.tray_by_id(TRAY) {
        Some(tray) => tray.set_menu(Some(menu(app, language)?)),
        None => Ok(()),
    }
}

pub fn create(app: &AppHandle, language: Language) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("Niyeay")
        .menu(&menu(app, language)?)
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
        // The main window shows the update and asks before it installs it.
        OPEN | UPDATE => home_window::open(app),
        SETTINGS => home_window::open_settings(app),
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

fn with_window(app: &AppHandle, action: impl FnOnce(&WebviewWindow) -> Result<(), String>) {
    if let Some(window) = app.get_webview_window("main")
        && let Err(error) = action(&window)
    {
        eprintln!("The window could not be changed: {error}");
    }
}
