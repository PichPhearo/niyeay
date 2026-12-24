//! The words that the user adds. A change works in the typing box at once.

use niyeay_user_data::SavedWord;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::{suggestions::Suggestions, user_data};

#[derive(Debug, Serialize)]
pub struct OwnWordInfo {
    id: i64,
    /// What the user types.
    latin: String,
    /// The first is used automatically.
    khmer: Vec<String>,
}

impl From<SavedWord> for OwnWordInfo {
    fn from(SavedWord { id, word }: SavedWord) -> Self {
        Self {
            id,
            latin: word.latin().to_owned(),
            khmer: word.khmer().to_vec(),
        }
    }
}

/// The words that match a search, or all.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn own_words(search: &str, app: AppHandle) -> Result<Vec<OwnWordInfo>, String> {
    let words = user_data::with(&app, |store| store.words(search))?;
    Ok(words.into_iter().map(OwnWordInfo::from).collect())
}

/// Adds a word, or replaces the one with this `id`.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn save_own_word(
    id: Option<i64>,
    latin: &str,
    khmer: Vec<String>,
    app: AppHandle,
) -> Result<OwnWordInfo, String> {
    let saved = user_data::with(&app, |store| match id {
        Some(id) => store.change_word(id, latin, &khmer),
        None => store.add_word(latin, &khmer),
    })?;
    use_in_suggestions(&app);
    Ok(saved.into())
}

#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn delete_own_word(id: i64, app: AppHandle) -> Result<(), String> {
    user_data::with(&app, |store| store.delete_word(id))?;
    use_in_suggestions(&app);
    Ok(())
}

/// Gives the saved words to the engine. Waits while the dictionary loads.
pub fn use_in_suggestions(app: &AppHandle) {
    let result = app.state::<Suggestions>().refresh_own_words(|| {
        let words = user_data::with(app, |store| store.words(""))?;
        Ok(words.into_iter().map(|saved| saved.word).collect())
    });
    // The words are saved. They are used when Niyeay starts again.
    if let Err(error) = result {
        eprintln!("The own words could not be used: {error}");
    }
}
