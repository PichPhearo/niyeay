//! Words that were corrected for everybody after a version of Niyeay was made.

use std::collections::BTreeMap;

use crate::{OwnWord, Pick};

/// The first line of a list, so that nothing else is mistaken for one.
const TITLE: &str = "# Niyeay corrections 1";

/// What everybody should get for some letters. Always valid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction(Pick);

impl Correction {
    /// `text` is one Khmer text, or `latin` itself to keep the letters as typed.
    /// `None` if one of them could not be an own word of a user either.
    #[must_use]
    pub fn new(latin: &str, text: &str) -> Option<Self> {
        let text = if text.eq_ignore_ascii_case(latin) {
            text.to_owned()
        } else {
            OwnWord::new(latin, &[text]).ok()?.khmer().first()?.clone()
        };
        Pick::new(latin, &text, Pick::MAX_TIMES).map(Self)
    }

    /// Reads a list with one word in each line: the letters, a tab and the text.
    /// More columns are for later versions. Lines that cannot be used are left
    /// out, and of two lines for the same letters the last one counts. `None` if
    /// it is not such a list.
    #[must_use]
    pub fn read_list(list: &str) -> Option<Vec<Self>> {
        let mut lines = list.lines();
        if lines.next()?.trim_end() != TITLE {
            return None;
        }
        let words: BTreeMap<String, Self> = lines
            .filter_map(|line| {
                let mut columns = line.split('\t');
                Self::new(columns.next()?, columns.next()?)
            })
            .map(|word| (word.0.latin().to_owned(), word))
            .collect();
        Some(words.into_values().collect())
    }

    /// The same as if everybody had picked the text many times.
    #[must_use]
    pub fn pick(&self) -> &Pick {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(list: &str) -> Option<Vec<(String, String)>> {
        let words = Correction::read_list(list)?;
        let pair = |word: &Correction| (word.0.latin().to_owned(), word.0.text().to_owned());
        Some(words.iter().map(pair).collect())
    }

    #[test]
    fn reads_the_list_of_the_website() {
        let list =
            "# Niyeay corrections 1\nPrek\tព្រែក\nsaleng\tសំឡេង\t2027\nprek\tព្រឹក\nbabe\tbabe\n";
        let pair = |latin: &str, text: &str| (latin.to_owned(), text.to_owned());
        assert_eq!(
            read(list).unwrap(),
            [
                pair("babe", "babe"),
                pair("prek", "ព្រឹក"),
                pair("saleng", "សំឡេង")
            ]
        );
        assert_eq!(read("# Niyeay corrections 1\r\n").unwrap(), []);
    }

    #[test]
    fn leaves_out_what_it_cannot_use() {
        let list = "# Niyeay corrections 1\n\nprek\ntv2\tទៅ\n\tទៅ\ntv\thello\ntv\t\nmor\tមក";
        let words = read(list).unwrap();
        assert_eq!(words, [("mor".to_owned(), "មក".to_owned())]);
        for other in ["", "<!doctype html>", "prek\tព្រឹក"] {
            assert_eq!(read(other), None, "{other}");
        }
    }
}
