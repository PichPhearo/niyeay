use std::{fs, path::Path};

use rusqlite::Connection;

use crate::Error;

/// One script for every version of the file, oldest first. Never change a
/// script that was released. Add a new one instead.
const VERSIONS: [&str; 2] = [
    "
    CREATE TABLE settings (
        name TEXT PRIMARY KEY,
        value TEXT NOT NULL
    ) STRICT;

    CREATE TABLE own_words (
        id INTEGER PRIMARY KEY,
        latin TEXT NOT NULL UNIQUE
    ) STRICT;

    -- The Khmer texts of a word. Position 0 is used automatically.
    CREATE TABLE own_word_texts (
        word_id INTEGER NOT NULL REFERENCES own_words (id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        khmer TEXT NOT NULL,
        PRIMARY KEY (word_id, position)
    ) STRICT;
",
    "
    -- What the user picked instead of the first suggestion: only the last word
    -- for each spelling, without a date. Rows are kept in the order of the
    -- alphabet, so that nobody can tell when something was typed.
    CREATE TABLE picks (
        latin TEXT PRIMARY KEY,
        text TEXT NOT NULL,
        times INTEGER NOT NULL
    ) STRICT, WITHOUT ROWID;
",
];

/// The file with the user's data.
#[derive(Debug)]
pub struct Store {
    pub(crate) connection: Connection,
}

impl Store {
    /// Opens the file, or creates it together with its folder.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be used. It is then left as it is.
    pub fn open(path: &Path) -> Result<Self, Error> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(Error::Folder)?;
        }
        Self::prepare(Connection::open(path)?)
    }

    /// A store that is gone when it is dropped, for tests.
    ///
    /// # Errors
    ///
    /// Fails when there is not enough memory.
    pub fn in_memory() -> Result<Self, Error> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(mut connection: Connection) -> Result<Self, Error> {
        connection.pragma_update(None, "foreign_keys", true)?;
        // What the user deletes must not stay readable in the file.
        connection.pragma_update_and_check(None, "secure_delete", true, |_| Ok(()))?;
        let saved: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let done = usize::try_from(saved).map_err(|_| Error::TooNew)?;
        let missing = VERSIONS.get(done..).ok_or(Error::TooNew)?;
        for (version, script) in (saved + 1..).zip(missing) {
            // Together, so that a crash leaves the old version.
            let change = connection.transaction()?;
            change.execute_batch(script)?;
            change.pragma_update(None, "user_version", version)?;
            change.commit()?;
        }
        Ok(Self { connection })
    }
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use super::*;
    use crate::{Language, Settings, Theme};

    #[test]
    fn keeps_everything_when_it_is_opened_again() {
        let folder = env::temp_dir().join(format!("niyeay-store-{}", process::id()));
        let path = folder.join("new folder").join("test.sqlite");
        let settings = Settings {
            language: Language::Khmer,
            theme: Theme::Dark,
            sounds: false,
            shortcut: "Ctrl+Shift+J".to_owned(),
            microphone: Some("wasapi:{1}".to_owned()),
            talk_shortcut: "Alt+Shift+T".to_owned(),
            hold_to_talk: true,
            remember_picks: false,
            khmer_numbers: true,
            sentence_model: false,
            use_corrections: false,
            convert_shortcut: "Ctrl+Shift+L".to_owned(),
            convert_in_box: false,
            welcomed: true,
            check_updates: false,
        };
        {
            let mut store = Store::open(&path).unwrap();
            store.save_settings(&settings).unwrap();
            store.add_word("tv", &["ទៅ"]).unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.settings().unwrap(), settings);
        assert_eq!(store.words("").unwrap().len(), 1);
        drop(store);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn keeps_the_words_of_the_first_version() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(VERSIONS[0]).unwrap();
        connection.pragma_update(None, "user_version", 1).unwrap();
        let old = "INSERT INTO own_words VALUES (1, 'tv');
                   INSERT INTO own_word_texts VALUES (1, 0, 'ទៅ')";
        connection.execute_batch(old).unwrap();
        let mut store = Store::prepare(connection).unwrap();
        assert_eq!(store.words("").unwrap()[0].word.latin(), "tv");
        store.remember_pick("tv", "តូវ").unwrap();
        assert_eq!(store.picks().unwrap().len(), 1);
    }

    #[test]
    fn deleted_words_are_not_left_in_the_file() {
        let path = env::temp_dir().join(format!("niyeay-deleted-{}.sqlite", process::id()));
        let mut store = Store::open(&path).unwrap();
        let has = |text: &str| {
            let file = fs::read(&path).unwrap();
            file.windows(text.len()).any(|part| part == text.as_bytes())
        };
        store.remember_pick("secretword", "ទៅ").unwrap();
        assert!(has("secretword"));
        store.forget_picks().unwrap();
        assert!(!has("secretword"));
        drop(store);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn leaves_the_file_of_a_newer_version_alone() {
        let connection = Connection::open_in_memory().unwrap();
        connection.pragma_update(None, "user_version", 99).unwrap();
        assert!(matches!(Store::prepare(connection), Err(Error::TooNew)));
    }

    #[test]
    fn reports_a_damaged_file_without_replacing_it() {
        let path = env::temp_dir().join(format!("niyeay-damaged-{}.sqlite", process::id()));
        let text = "this is not a database, but long enough to be one".repeat(20);
        fs::write(&path, &text).unwrap();
        assert!(matches!(Store::open(&path), Err(Error::Database(_))));
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        fs::remove_file(&path).unwrap();
    }
}
