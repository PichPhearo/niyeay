//! What only macOS needs: it tells Niyeay when the user goes to another program,
//! and when they click on Niyeay in the Dock.

use tauri::{AppHandle, Manager, RunEvent, Window, WindowEvent};

use crate::{external_window, home_window, insertion};

/// Remembers the program in front, before a click on the icon changes it.
pub fn watch_programs(app: &AppHandle) {
    external_window::watch(app, insertion::remember);
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::Focused(is_focused) = event else {
        return;
    };
    if window.label() == home_window::LABEL {
        external_window::set_in_home(*is_focused);
        if *is_focused {
            insertion::remember_home(window.app_handle());
        }
    } else if *is_focused
        && !external_window::is_niyeay_active()
        && let Err(error) = window.set_focus()
    {
        // A click on the floating window lets the user type there, but the other
        // program would stay in front.
        eprintln!("Niyeay did not come to the front: {error}");
    }
}

pub fn on_run_event(app: &AppHandle, event: &RunEvent) {
    if let RunEvent::Reopen { .. } = event {
        home_window::open(app);
    }
}
