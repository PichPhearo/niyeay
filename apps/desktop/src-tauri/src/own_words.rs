//! The words that the user adds. A change works in the typing box at once.

use std::fs;

use niyeay_user_data::{ImportedWords, Language, SavedWord};
use rfd::{AsyncFileDialog, FileHandle};
use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::{preferences, suggestions::Suggestions, user_data};

const FILE_NAME: &str = "niyeay-words.csv";
/// Room for many thousands of words. Larger files are something else.
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    file: String,
    words: usize,
}

/// What became of the lines of an imported file.
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    added: usize,
    extended: usize,
    unchanged: usize,
    /// Lines that could not be used.
    skipped: usize,
    /// Why the first of them could not be used.
    first_problem: Option<String>,
}

impl From<ImportedWords> for Imported {
    fn from(result: ImportedWords) -> Self {
        let first = result.problems.first();
        Self {
            added: result.added,
            extended: result.extended,
            unchanged: result.unchanged,
            skipped: result.problems.len(),
            first_problem: first.map(|(line, problem)| format!("Line {line}: {problem}")),
        }
    }
}

/// Lets the user save all own words as a file. `None` if they cancel.
#[tauri::command]
pub async fn export_own_words(window: WebviewWindow) -> Result<Option<Exported>, String> {
    let (title, table) = match preferences::language(window.app_handle()) {
        Language::English => ("Export your words", "Table (CSV)"),
        Language::Khmer => ("នាំចេញពាក្យរបស់អ្នក", "តារាង (CSV)"),
    };
    let dialog = AsyncFileDialog::new()
        .set_parent(&window)
        .set_title(title)
        .set_file_name(FILE_NAME)
        .add_filter(table, &["csv"]);
    let Some(file) = dialog.save_file().await else {
        return Ok(None);
    };
    let (text, words) = user_data::with(window.app_handle(), |store| store.export_words())?;
    fs::write(file.path(), text).map_err(|error| format!("The file was not saved: {error}"))?;
    Ok(Some(Exported {
        file: file.file_name(),
        words,
    }))
}

/// Lets the user choose a file and adds its words. `None` if they cancel.
#[tauri::command]
pub async fn import_own_words(window: WebviewWindow) -> Result<Option<Imported>, String> {
    let (title, table) = match preferences::language(window.app_handle()) {
        Language::English => ("Import words", "Table (CSV) or text"),
        Language::Khmer => ("នាំចូលពាក្យ", "តារាង (CSV) ឬអត្ថបទ"),
    };
    let dialog = AsyncFileDialog::new()
        .set_parent(&window)
        .set_title(title)
        .add_filter(table, &["csv", "tsv", "txt"]);
    let Some(file) = dialog.pick_file().await else {
        return Ok(None);
    };
    let text = read(&file)?;
    let app = window.app_handle();
    let result = user_data::with(app, |store| store.import_words(&text))?;
    use_in_suggestions(app);
    Ok(Some(result.into()))
}

fn read(file: &FileHandle) -> Result<String, String> {
    let describe = |error: std::io::Error| format!("The file cannot be read: {error}");
    let size = fs::metadata(file.path()).map_err(describe)?.len();
    if size > MAX_FILE_BYTES {
        return Err("This file is too large for a list of words.".to_owned());
    }
    let bytes = fs::read(file.path()).map_err(describe)?;
    String::from_utf8(bytes).map_err(|_| {
        "This file is not a list of words. In Excel, save it as \"CSV UTF-8\".".to_owned()
    })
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
