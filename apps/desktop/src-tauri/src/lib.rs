mod about;
mod autostart;
mod click_area;
mod corrections;
mod external_window;
mod home_window;
mod insertion;
mod links;
#[cfg(target_os = "macos")]
mod mac;
mod own_words;
mod picks;
mod preferences;
mod report;
mod saved_place;
mod selection;
mod sentence_model;
mod shortcut;
mod shortcuts;
mod suggestions;
mod tray;
mod updates;
mod user_data;
mod voice;
mod web;
mod window_mode;

use std::thread;

use insertion::Insertion;
use selection::Converting;
use shortcuts::Shortcuts;
use suggestions::Suggestions;
use tauri::Manager;
use updates::Updates;
use user_data::UserData;
use voice::{Voice, setup::Installer};
use window_mode::WindowMode;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let suggestions = Suggestions::default();
    suggestions.start_loading();
    let builder = tauri::Builder::default()
        // First, so that a second Niyeay stops before it does anything else.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::on_second_start(app);
        }))
        .manage(suggestions)
        .manage(UserData::default())
        .manage(WindowMode::default())
        .manage(Insertion::default())
        .manage(Shortcuts::default())
        .manage(Converting::default())
        .manage(Voice::default())
        .manage(Installer::default())
        .manage(Updates::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(shortcuts::plugin())
        .on_window_event(tray::on_window_event);
    #[cfg(target_os = "macos")]
    let builder = builder.on_window_event(mac::on_window_event);
    builder
        .setup(|app| {
            #[cfg(target_os = "macos")]
            mac::watch_programs(app.handle());
            preferences::apply(app.handle());
            let handle = app.handle().clone();
            thread::spawn(move || {
                own_words::use_in_suggestions(&handle);
                picks::use_in_suggestions(&handle);
                corrections::use_in_suggestions(&handle);
                sentence_model::use_in_suggestions(&handle);
            });
            if let Err(error) = tray::create(app.handle(), preferences::language(app.handle())) {
                eprintln!("The tray symbol could not be shown: {error}");
            }
            for window in app.webview_windows().values() {
                window_mode::start_as_icon(window)?;
            }
            // Not at every sign-in, only when the user asked for Niyeay.
            if autostart::is_opened_by_user() {
                home_window::open(app.handle());
            }
            updates::keep_looking(app.handle().clone());
            corrections::keep_current(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            suggestions::suggest,
            suggestions::convert_sentence,
            suggestions::convert_text,
            suggestions::dictionary_info,
            window_mode::window_state,
            window_mode::set_page_scale,
            window_mode::show_icon,
            window_mode::drag_box,
            window_mode::move_icon,
            window_mode::drop_icon,
            insertion::remember_program,
            insertion::open_box,
            insertion::close_box,
            insertion::hide_window,
            insertion::insertion_info,
            insertion::can_insert,
            insertion::ask_to_insert,
            insertion::copy_text,
            insertion::paste_into_target,
            voice::has_voice,
            voice::voice_setup,
            voice::setup::install_voice,
            voice::setup::cancel_voice_install,
            voice::setup::remove_voice,
            voice::start_recording,
            voice::recording_level,
            voice::finish_recording,
            voice::cancel_recording,
            home_window::open_home,
            home_window::open_report,
            links::open_link,
            report::send_report,
            preferences::preferences,
            preferences::set_language,
            preferences::set_theme,
            preferences::set_sounds,
            preferences::set_shortcut,
            preferences::set_talk_shortcut,
            preferences::set_hold_to_talk,
            preferences::set_remember_picks,
            preferences::set_khmer_numbers,
            preferences::set_sentence_model,
            preferences::set_use_corrections,
            preferences::set_convert_shortcut,
            preferences::set_convert_in_box,
            preferences::set_start_with_windows,
            preferences::set_microphone,
            preferences::set_welcomed,
            preferences::set_check_updates,
            updates::update_state,
            updates::check_for_update,
            updates::install_update,
            updates::postpone_update,
            own_words::own_words,
            own_words::save_own_word,
            own_words::delete_own_word,
            own_words::export_own_words,
            own_words::import_own_words,
            picks::remember_pick,
            picks::forget_picks,
            about::licenses
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            mac::on_run_event(_app, &_event);
        });
}
