use niyeay_dictionary::OwnWord;
use rusqlite::{ErrorCode, Transaction, params};

use crate::{Error, Store};

/// A word of the user and its number in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedWord {
    pub id: i64,
    pub word: OwnWord,
}

impl Store {
    /// The words that match a search, in the order of their letters. An empty
    /// search finds all.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be read.
    pub fn words(&self, search: &str) -> Result<Vec<SavedWord>, Error> {
        let mut query = self.connection.prepare(
            "SELECT id, latin, khmer FROM own_words JOIN own_word_texts ON word_id = id
             ORDER BY latin, position",
        )?;
        let mut rows = query.query([])?;
        let mut found: Vec<(i64, String, Vec<String>)> = Vec::new();
        while let Some(row) = rows.next()? {
            let (id, latin, khmer): (i64, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
            match found.last_mut() {
                Some((last, _, texts)) if *last == id => texts.push(khmer),
                _ => found.push((id, latin, vec![khmer])),
            }
        }
        // Everything was checked before it was saved. If another program changed
        // the file, only the broken words are missing.
        let words = found.into_iter().filter_map(|(id, latin, khmer)| {
            let word = OwnWord::new(&latin, &khmer).ok()?;
            Some(SavedWord { id, word })
        });
        Ok(words.filter(|saved| saved.word.matches(search)).collect())
    }

    /// # Errors
    ///
    /// Fails when the word is not acceptable, is already there, or cannot be
    /// saved.
    pub fn add_word<T: AsRef<str>>(
        &mut self,
        latin: &str,
        khmer: &[T],
    ) -> Result<SavedWord, Error> {
        let word = OwnWord::new(latin, khmer)?;
        let change = self.connection.transaction()?;
        let saved = insert(&change, word)?;
        change.commit()?;
        Ok(saved)
    }

    /// Replaces the letters and the Khmer texts of a word.
    ///
    /// # Errors
    ///
    /// Like [`Store::add_word`], and when the word is no longer there. Then the
    /// old word stays.
    pub fn change_word<T: AsRef<str>>(
        &mut self,
        id: i64,
        latin: &str,
        khmer: &[T],
    ) -> Result<SavedWord, Error> {
        let word = OwnWord::new(latin, khmer)?;
        let change = self.connection.transaction()?;
        let changed = change
            .execute(
                "UPDATE own_words SET latin = ?2 WHERE id = ?1",
                params![id, word.latin()],
            )
            .map_err(|error| explain(error, &word))?;
        if changed == 0 {
            return Err(Error::NotFound);
        }
        replace_texts(&change, id, &word)?;
        change.commit()?;
        Ok(SavedWord { id, word })
    }

    /// Deletes a word. It is fine if it is already gone.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn delete_word(&mut self, id: i64) -> Result<(), Error> {
        self.connection
            .execute("DELETE FROM own_words WHERE id = ?1", [id])?;
        Ok(())
    }
}

pub(crate) fn insert(change: &Transaction<'_>, word: OwnWord) -> Result<SavedWord, Error> {
    change
        .execute("INSERT INTO own_words (latin) VALUES (?1)", [word.latin()])
        .map_err(|error| explain(error, &word))?;
    let id = change.last_insert_rowid();
    insert_texts(change, id, &word)?;
    Ok(SavedWord { id, word })
}

pub(crate) fn replace_texts(
    change: &Transaction<'_>,
    id: i64,
    word: &OwnWord,
) -> Result<(), Error> {
    change.execute("DELETE FROM own_word_texts WHERE word_id = ?1", [id])?;
    insert_texts(change, id, word)
}

fn insert_texts(change: &Transaction<'_>, id: i64, word: &OwnWord) -> Result<(), Error> {
    let mut insert = change
        .prepare("INSERT INTO own_word_texts (word_id, position, khmer) VALUES (?1, ?2, ?3)")?;
    for (position, khmer) in (0_i64..).zip(word.khmer()) {
        insert.execute(params![id, position, khmer])?;
    }
    Ok(())
}

/// The letters are the only thing that must be unique.
fn explain(error: rusqlite::Error, word: &OwnWord) -> Error {
    if error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation) {
        Error::AlreadyThere(word.latin().to_owned())
    } else {
        error.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latin(words: &[SavedWord]) -> Vec<&str> {
        words.iter().map(|saved| saved.word.latin()).collect()
    }

    #[test]
    fn adds_searches_changes_and_deletes() {
        let mut store = Store::in_memory().unwrap();
        let go = store.add_word("Tov", &["ទៅ"]).unwrap();
        let walk = store.add_word("der", &["ដើរ", "ដែរ"]).unwrap();
        assert_eq!(latin(&store.words("").unwrap()), ["der", "tov"]);
        assert_eq!(latin(&store.words("TO").unwrap()), ["tov"]);
        assert_eq!(store.words("ដែរ").unwrap()[0], walk);

        // The order of the Khmer texts matters and must be kept.
        let changed = store.change_word(walk.id, "der", &["ដែរ", "ដើរ"]).unwrap();
        assert_eq!(changed.word.khmer(), ["ដែរ", "ដើរ"]);
        assert_eq!(store.words("der").unwrap(), [changed]);

        store.delete_word(go.id).unwrap();
        store.delete_word(go.id).unwrap();
        assert_eq!(latin(&store.words("").unwrap()), ["der"]);
        // No texts are left behind.
        let count = "SELECT count(*) FROM own_word_texts";
        let texts: i64 = store
            .connection
            .query_row(count, [], |row| row.get(0))
            .unwrap();
        assert_eq!(texts, 2);
    }

    #[test]
    fn letters_are_unique_and_failures_change_nothing() {
        let mut store = Store::in_memory().unwrap();
        store.add_word("tov", &["ទៅ"]).unwrap();
        let der = store.add_word("der", &["ដើរ"]).unwrap();
        assert!(matches!(
            store.add_word("TOV", &["ដែរ"]),
            Err(Error::AlreadyThere(latin)) if latin == "tov"
        ));
        assert!(matches!(
            store.change_word(der.id, "tov", &["ដែរ"]),
            Err(Error::AlreadyThere(_))
        ));
        assert!(matches!(
            store.change_word(der.id, "der", &["go"]),
            Err(Error::Word(_))
        ));
        assert!(matches!(
            store.change_word(99, "new", &["ទៅ"]),
            Err(Error::NotFound)
        ));
        assert_eq!(store.words("der").unwrap(), [der]);
        assert_eq!(store.words("").unwrap().len(), 2);
    }
}
