//! Own words as a file for a backup, another computer or other people.
//!
//! The file is a table that Excel can open: the typed letters, then the Khmer
//! texts. Neither can contain a comma, so nothing needs quotes.

use std::collections::HashMap;

use niyeay_dictionary::{MAX_OWN_TEXTS, OwnWord, OwnWordError};

use crate::{Error, SavedWord, Store, words};

/// Without this mark at the start, Excel does not show Khmer.
const UTF8_MARK: char = '\u{FEFF}';
const TITLES: [&str; 2] = ["Latin", "Khmer"];

/// What became of the lines of a file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ImportedWords {
    pub added: usize,
    /// Words that were there and got another Khmer text.
    pub extended: usize,
    /// Words that were there with all of these texts.
    pub unchanged: usize,
    /// The number of each line that could not be used, and why.
    pub problems: Vec<(usize, OwnWordError)>,
}

impl Store {
    /// All own words as a file, and how many they are.
    ///
    /// # Errors
    ///
    /// Fails when the words cannot be read.
    pub fn export_words(&self) -> Result<(String, usize), Error> {
        let words = self.words("")?;
        let mut file = format!("{UTF8_MARK}{}\r\n", TITLES.join(","));
        for SavedWord { word, .. } in &words {
            file.push_str(word.latin());
            for text in word.khmer() {
                file.push(',');
                file.push_str(text);
            }
            file.push_str("\r\n");
        }
        Ok((file, words.len()))
    }

    /// Adds the words of a file. Nothing of the user is lost: if a word is
    /// already there, its texts stay in front and new ones come after them.
    /// Lines that cannot be used are left out.
    ///
    /// # Errors
    ///
    /// Fails when the words cannot be saved. Then none is added.
    pub fn import_words(&mut self, file: &str) -> Result<ImportedWords, Error> {
        let mut known: HashMap<String, SavedWord> = self
            .words("")?
            .into_iter()
            .map(|saved| (saved.word.latin().to_owned(), saved))
            .collect();
        let mut result = ImportedWords::default();
        let change = self.connection.transaction()?;
        let lines = file.trim_start_matches(UTF8_MARK).lines();
        for (number, line) in (1..).zip(lines) {
            let cells = cells(line);
            let is_title = number == 1
                && cells.len() >= TITLES.len()
                && cells
                    .iter()
                    .zip(TITLES)
                    .all(|(a, b)| a.eq_ignore_ascii_case(b));
            if is_title || cells.iter().all(|cell| cell.is_empty()) {
                continue;
            }
            let word = match OwnWord::new(cells[0], &cells[1..]) {
                Ok(word) => word,
                Err(problem) => {
                    result.problems.push((number, problem));
                    continue;
                }
            };
            let saved = match known.get(word.latin()) {
                None => {
                    result.added += 1;
                    words::insert(&change, word)?
                }
                Some(old) => {
                    let texts = old.word.khmer();
                    let new = word.khmer().iter().filter(|text| !texts.contains(text));
                    let all: Vec<&String> = texts.iter().chain(new).take(MAX_OWN_TEXTS).collect();
                    if all.len() == texts.len() {
                        result.unchanged += 1;
                        continue;
                    }
                    result.extended += 1;
                    let word = OwnWord::new(word.latin(), &all)?;
                    words::replace_texts(&change, old.id, &word)?;
                    SavedWord { id: old.id, word }
                }
            };
            known.insert(saved.word.latin().to_owned(), saved);
        }
        change.commit()?;
        Ok(result)
    }
}

/// Other programs may save the table with tabs, semicolons or quotes.
fn cells(line: &str) -> Vec<&str> {
    line.split([',', ';', '\t'])
        .map(|cell| cell.trim().trim_matches('"').trim())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(store: &Store) -> Vec<(String, Vec<String>)> {
        let words = store.words("").unwrap().into_iter();
        words
            .map(|s| (s.word.latin().to_owned(), s.word.khmer().to_vec()))
            .collect()
    }

    #[test]
    fn an_exported_file_restores_everything() {
        let mut store = Store::in_memory().unwrap();
        store.add_word("der", &["ដើរ", "ដែរ"]).unwrap();
        store.add_word("tovder", &["ទៅ ដើរ។"]).unwrap();
        let (file, count) = store.export_words().unwrap();
        assert_eq!(count, 2);
        assert_eq!(
            file,
            "\u{FEFF}Latin,Khmer\r\nder,ដើរ,ដែរ\r\ntovder,ទៅ ដើរ។\r\n"
        );

        let mut other = Store::in_memory().unwrap();
        let result = other.import_words(&file).unwrap();
        assert_eq!((result.added, result.problems.len()), (2, 0));
        assert_eq!(words(&other), words(&store));
        // Once more changes nothing.
        let again = other.import_words(&file).unwrap();
        assert_eq!((again.added, again.extended, again.unchanged), (0, 0, 2));
        assert_eq!(words(&other), words(&store));
    }

    #[test]
    fn words_of_the_user_stay_in_front() {
        let mut store = Store::in_memory().unwrap();
        store.add_word("der", &["ដែរ"]).unwrap();
        store.add_word("many", &["ក", "ខ", "គ", "ឃ", "ង"]).unwrap();
        let result = store.import_words("der,ដើរ,ដែរ\nder,ទៅ\nmany,ច").unwrap();
        assert_eq!((result.extended, result.unchanged), (2, 1));
        assert_eq!(
            store.words("der").unwrap()[0].word.khmer(),
            ["ដែរ", "ដើរ", "ទៅ"]
        );
        assert_eq!(store.words("many").unwrap()[0].word.khmer().len(), 5);
    }

    #[test]
    fn reads_what_other_programs_save_and_reports_bad_lines() {
        let mut store = Store::in_memory().unwrap();
        let file = "latin;khmer;\r\n\"Tov\";\"ទៅ\";\r\n;;\r\n\r\nder\tដើរ\r\n\
                    go,went\r\n12,ទៅ\r\nalone\r\n";
        let result = store.import_words(file).unwrap();
        assert_eq!(result.added, 2);
        assert_eq!(
            result.problems,
            [
                (6, OwnWordError::NotKhmer('w')),
                (7, OwnWordError::NotLatin),
                (8, OwnWordError::NoKhmer)
            ]
        );
        assert_eq!(words(&store).len(), 2);
        assert_eq!(store.import_words("").unwrap(), ImportedWords::default());
    }
}
