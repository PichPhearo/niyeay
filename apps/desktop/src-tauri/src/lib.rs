mod about;
mod autostart;
mod click_area;
mod external_window;
mod home_window;
mod insertion;
mod own_words;
mod preferences;
mod saved_place;
mod shortcut;
mod suggestions;
mod tray;
mod user_data;
mod voice;
mod window_mode;

use std::thread;

use insertion::Insertion;
use suggestions::Suggestions;
use tauri::Manager;
use user_data::UserData;
use voice::Voice;
use window_mode::WindowMode;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let suggestions = Suggestions::default();
    suggestions.start_loading();
    tauri::Builder::default()
        // First, so that a second Niyeay stops before it does anything else.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::on_second_start(app);
        }))
        .manage(suggestions)
        .manage(UserData::default())
        .manage(WindowMode::default())
        .manage(Insertion::default())
        .manage(Voice::default())
        .plugin(insertion::shortcut_plugin())
        .on_window_event(tray::on_window_event)
        .setup(|app| {
            preferences::apply(app.handle());
            let handle = app.handle().clone();
            thread::spawn(move || own_words::use_in_suggestions(&handle));
            if let Err(error) = tray::create(app.handle()) {
                eprintln!("The tray symbol could not be shown: {error}");
            }
            // Only the floating window. The main window is made when it is opened.
            for window in app.webview_windows().values() {
                window_mode::start_as_icon(window)?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            suggestions::suggest,
            suggestions::convert_sentence,
            suggestions::dictionary_info,
            window_mode::window_state,
            window_mode::show_icon,
            window_mode::show_full_window,
            window_mode::drag_box,
            window_mode::move_icon,
            window_mode::drop_icon,
            insertion::remember_program,
            insertion::open_box,
            insertion::close_box,
            insertion::hide_window,
            insertion::insertion_info,
            insertion::paste_into_target,
            voice::has_voice,
            voice::voice_setup,
            voice::start_recording,
            voice::recording_level,
            voice::finish_recording,
            voice::cancel_recording,
            preferences::preferences,
            preferences::set_theme,
            preferences::set_sounds,
            preferences::set_shortcut,
            preferences::set_start_with_windows,
            preferences::set_microphone,
            own_words::own_words,
            own_words::save_own_word,
            own_words::delete_own_word,
            about::licenses
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
