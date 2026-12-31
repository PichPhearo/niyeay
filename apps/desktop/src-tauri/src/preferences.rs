//! What the user can choose on the pages "General", "Typing" and "Voice".

use niyeay_user_data::{Language, Settings, Theme};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::{
    autostart, corrections, insertion, picks, selection, sentence_model,
    shortcuts::{self, Action},
    tray, updates, user_data, voice,
};

/// Sent to the pages with the new [`Preferences`].
const CHANGED: &str = "preferences-changed";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    /// `en` or `km`.
    language: &'static str,
    /// `system`, `light` or `dark`.
    theme: &'static str,
    sounds: bool,
    shortcut: String,
    /// True if another program already uses the shortcut.
    shortcut_taken: bool,
    starts_with_windows: bool,
    /// False if this copy of Niyeay cannot start with Windows.
    can_start_with_windows: bool,
    /// The `id` of a microphone, or `None` for the one that Windows uses.
    microphone: Option<String>,
    /// The keys for speaking.
    talk_shortcut: String,
    talk_shortcut_taken: bool,
    /// Listen while the keys are held. Otherwise they start and stop it.
    hold_to_talk: bool,
    /// Put words that the user picked before first.
    remember_picks: bool,
    /// Offer ១២៣ before 123.
    khmer_numbers: bool,
    /// A small AI model helps to choose the words of a sentence.
    sentence_model: bool,
    /// Get words that were corrected for everybody once a day.
    use_corrections: bool,
    /// False if selected text cannot be converted on this system yet.
    can_convert: bool,
    /// The keys that convert the selected text.
    convert_shortcut: String,
    convert_shortcut_taken: bool,
    /// Show the converted selection in the typing box first.
    convert_in_box: bool,
    /// The user has seen the guide for new users, or skipped it.
    welcomed: bool,
    /// Look for a newer version once a day.
    check_updates: bool,
    /// False if this copy of Niyeay cannot update itself.
    can_update: bool,
}

/// Uses the saved settings when Niyeay starts. Problems must not stop it.
pub fn apply(app: &AppHandle) {
    let settings = user_data::with(app, |store| store.settings()).unwrap_or_else(|error| {
        eprintln!("The settings could not be read: {error}");
        Settings::default()
    });
    app.set_theme(window_theme(settings.theme));
    shortcuts::register(app, &settings);
}

/// For the few texts that are not on a page.
pub fn language(app: &AppHandle) -> Language {
    user_data::with(app, |store| store.settings())
        .map(|settings| settings.language)
        .unwrap_or_default()
}

/// Whether Niyeay may look for a newer version by itself.
pub fn checks_updates(app: &AppHandle) -> bool {
    user_data::with(app, |store| store.settings()).is_ok_and(|settings| settings.check_updates)
}

/// Whether Niyeay may download corrected words and use them.
pub fn uses_corrections(app: &AppHandle) -> bool {
    user_data::with(app, |store| store.settings()).is_ok_and(|settings| settings.use_corrections)
}

fn window_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

fn current(app: &AppHandle) -> Result<Preferences, String> {
    let settings = user_data::with(app, |store| store.settings())?;
    let (shortcut, shortcut_taken) = shortcuts::state(app, Action::Open);
    let (talk_shortcut, talk_shortcut_taken) = shortcuts::state(app, Action::Talk);
    let (convert_shortcut, convert_shortcut_taken) = shortcuts::state(app, Action::Convert);
    Ok(Preferences {
        language: settings.language.name(),
        theme: settings.theme.name(),
        sounds: settings.sounds,
        shortcut,
        shortcut_taken,
        starts_with_windows: autostart::is_possible() && autostart::is_on(),
        can_start_with_windows: autostart::is_possible(),
        microphone: settings.microphone,
        talk_shortcut,
        talk_shortcut_taken,
        hold_to_talk: settings.hold_to_talk,
        remember_picks: settings.remember_picks,
        khmer_numbers: settings.khmer_numbers,
        sentence_model: settings.sentence_model,
        use_corrections: settings.use_corrections,
        can_convert: selection::is_possible(),
        convert_shortcut,
        convert_shortcut_taken,
        convert_in_box: settings.convert_in_box,
        welcomed: settings.welcomed,
        check_updates: settings.check_updates,
        can_update: updates::is_possible(app),
    })
}

fn save(app: &AppHandle, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
    user_data::with(app, |store| {
        let mut settings = store.settings()?;
        change(&mut settings);
        store.save_settings(&settings)
    })
}

/// Tells all pages about a change.
pub fn announce(app: &AppHandle) -> Result<Preferences, String> {
    let preferences = current(app)?;
    app.emit(CHANGED, &preferences)
        .map_err(|error| error.to_string())?;
    Ok(preferences)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn preferences(app: AppHandle) -> Result<Preferences, String> {
    current(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_language(language: &str, app: AppHandle) -> Result<Preferences, String> {
    let language = Language::from_name(language).ok_or("This language does not exist.")?;
    save(&app, |settings| settings.language = language)?;
    tray::set_language(&app, language).map_err(|error| error.to_string())?;
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_theme(theme: &str, app: AppHandle) -> Result<Preferences, String> {
    let theme = Theme::from_name(theme).ok_or("This theme does not exist.")?;
    save(&app, |settings| settings.theme = theme)?;
    app.set_theme(window_theme(theme));
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_sounds(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.sounds = on)?;
    announce(&app)
}

/// If the new shortcut cannot be used, the old one stays.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_shortcut(shortcut: &str, app: AppHandle) -> Result<Preferences, String> {
    shortcuts::change(&app, Action::Open, shortcut, |label| {
        save(&app, |settings| settings.shortcut = label)
    })?;
    insertion::announce(&app)?;
    announce(&app)
}

/// If the new shortcut cannot be used, the old one stays.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_talk_shortcut(shortcut: &str, app: AppHandle) -> Result<Preferences, String> {
    shortcuts::change(&app, Action::Talk, shortcut, |label| {
        save(&app, |settings| settings.talk_shortcut = label)
    })?;
    announce(&app)
}

/// If the new shortcut cannot be used, the old one stays.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_convert_shortcut(shortcut: &str, app: AppHandle) -> Result<Preferences, String> {
    shortcuts::change(&app, Action::Convert, shortcut, |label| {
        save(&app, |settings| settings.convert_shortcut = label)
    })?;
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_convert_in_box(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.convert_in_box = on)?;
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_hold_to_talk(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.hold_to_talk = on)?;
    announce(&app)
}

/// Turning it off keeps what is saved, but does not use it.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_remember_picks(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.remember_picks = on)?;
    picks::use_in_suggestions(&app);
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_khmer_numbers(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.khmer_numbers = on)?;
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_sentence_model(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.sentence_model = on)?;
    sentence_model::use_in_suggestions(&app);
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_use_corrections(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.use_corrections = on)?;
    corrections::on_setting_changed(&app);
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_start_with_windows(on: bool, app: AppHandle) -> Result<Preferences, String> {
    if !autostart::is_possible() {
        return Err("This copy of Niyeay cannot start with Windows.".to_owned());
    }
    autostart::turn(on).map_err(|error| format!("Windows did not save this: {error}"))?;
    announce(&app)
}

/// Turning it off shows the guide for new users again.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_welcomed(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.welcomed = on)?;
    announce(&app)
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_check_updates(on: bool, app: AppHandle) -> Result<Preferences, String> {
    save(&app, |settings| settings.check_updates = on)?;
    announce(&app)
}

/// Used from the next recording on.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_microphone(id: Option<String>, app: AppHandle) -> Result<Preferences, String> {
    if id.as_ref().is_some_and(|id| !voice::is_connected(id)) {
        return Err("This microphone is not connected.".to_owned());
    }
    save(&app, |settings| settings.microphone = id)?;
    announce(&app)
}
