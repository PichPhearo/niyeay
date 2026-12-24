//! Converts a whole text at once, such as a selection from another program.

use std::{ops::Range, sync::Arc};

use crate::{Engine, SentenceWord, signs};

/// Longer runs of letters are not words.
const MAX_WORD_LENGTH: usize = 40;

/// A text whose Romanized words became Khmer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConvertedText {
    pub text: String,
    /// What was changed, in order.
    pub changes: Vec<Change>,
}

/// A word, number or full stop that was changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Its place in [`ConvertedText::text`], in bytes.
    pub place: Range<usize>,
    /// What was there before.
    pub typed: String,
    /// True for numbers and full stops.
    pub is_sign: bool,
}

impl ConvertedText {
    /// Adds `new`, which stands for `typed`.
    fn push(&mut self, typed: &str, new: &str, is_sign: bool) {
        let start = self.text.len();
        self.text.push_str(new);
        if new != typed {
            self.changes.push(Change {
                place: start..self.text.len(),
                typed: typed.to_owned(),
                is_sign,
            });
        }
    }
}

/// A piece of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part<'a> {
    /// Letters A to Z that may be Romanized Khmer.
    Word(&'a str),
    /// Only spaces.
    Spaces(&'a str),
    Number(&'a str),
    /// A single dot at the end of a word or number.
    FullStop,
    /// Stays as it is.
    Other(&'a str),
}

impl Engine {
    /// Converts the Romanized words of a text and keeps everything else, such as
    /// English words, addresses and names like `MP3`. Words with only spaces
    /// between them are chosen together.
    #[must_use]
    pub fn convert_text(self: &Arc<Self>, text: &str, khmer_numbers: bool) -> ConvertedText {
        let parts = parts(text);
        let mut result = ConvertedText::default();
        let mut ends_with_converted = false;
        let mut rest = parts.as_slice();
        while let Some(part) = rest.first() {
            if let Part::Word(_) = part {
                let sentence;
                (sentence, rest) = split_sentence(rest);
                ends_with_converted = self.add_sentence(&mut result, sentence);
                continue;
            }
            match *part {
                Part::Number(digits) if khmer_numbers => {
                    result.push(digits, &signs::khmer_number(digits), true);
                }
                Part::FullStop if ends_with_converted => result.push(".", signs::FULL_STOP, true),
                Part::FullStop => result.text.push('.'),
                Part::Word(same) | Part::Spaces(same) | Part::Number(same) | Part::Other(same) => {
                    result.text.push_str(same);
                }
            }
            ends_with_converted = false;
            rest = &rest[1..];
        }
        result
    }

    /// `sentence` has words with spaces between them. Returns whether the last
    /// word became Khmer.
    fn add_sentence(self: &Arc<Self>, result: &mut ConvertedText, sentence: &[Part<'_>]) -> bool {
        let words: Vec<&str> = sentence
            .iter()
            .filter_map(|part| match part {
                Part::Word(word) => Some(*word),
                _ => None,
            })
            .collect();
        let typed: Vec<SentenceWord<'_>> = words.iter().map(|w| SentenceWord::Typed(w)).collect();
        let texts = self.convert_sentence(&result.text, &typed);
        let is_converted = |index: usize| texts[index] != words[index];

        let mut index = 0;
        for part in sentence {
            if let Part::Spaces(spaces) = *part {
                // As when typing, one space only ends a Khmer word.
                let is_inside = is_converted(index - 1) && is_converted(index);
                result.text.push_str(&spaces[usize::from(is_inside)..]);
            } else {
                result.push(words[index], &texts[index], false);
                index += 1;
            }
        }
        is_converted(index - 1)
    }
}

/// Splits after the last word that is connected to the first one by spaces.
fn split_sentence<'a, 'b>(parts: &'b [Part<'a>]) -> (&'b [Part<'a>], &'b [Part<'a>]) {
    let mut end = 1;
    while let [Part::Spaces(_), Part::Word(_), ..] = parts[end..] {
        end += 2;
    }
    parts.split_at(end)
}

fn parts(text: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    for chunk in runs(text, |c| u8::from(c.is_whitespace())) {
        if chunk.bytes().all(|b| b == b' ') {
            parts.push(Part::Spaces(chunk));
        } else if must_stay(chunk) {
            parts.push(Part::Other(chunk));
        } else {
            split_chunk(chunk, &mut parts);
        }
    }
    parts
}

/// Splits text without spaces into words, numbers and the rest.
fn split_chunk<'a>(chunk: &'a str, parts: &mut Vec<Part<'a>>) {
    let kind = |c: char| match c {
        'a'..='z' | 'A'..='Z' => 0,
        '0'..='9' => 1,
        _ => 2,
    };
    let runs: Vec<&str> = runs(chunk, kind).collect();
    let mut had_word = false;
    for (index, &run) in runs.iter().enumerate() {
        let next = runs.get(index + 1).and_then(|next| next.chars().next());
        let part = match run.chars().next().map(kind) {
            Some(0) => {
                had_word = true;
                // Such as MP3.
                let is_name = next.is_some_and(|c| c.is_ascii_digit());
                if is_name || run.len() > MAX_WORD_LENGTH {
                    Part::Other(run)
                } else {
                    Part::Word(run)
                }
            }
            Some(1) if !had_word => Part::Number(run),
            Some(2) if next.is_none() && is_full_stop(run) => {
                parts.push(Part::FullStop);
                Part::Other(&run[1..])
            }
            _ => Part::Other(run),
        };
        parts.push(part);
    }
}

/// A dot, and perhaps the end of a quotation or bracket.
fn is_full_stop(run: &str) -> bool {
    run.strip_prefix('.')
        .is_some_and(|rest| rest.chars().all(|c| ")]\"'”’»".contains(c)))
}

/// Web and mail addresses, file names, tags, words like "don't", and words with
/// letters of other languages.
fn must_stay(chunk: &str) -> bool {
    let is_foreign =
        |c: char| c.is_alphabetic() && !c.is_ascii() && !matches!(c, '\u{1780}'..='\u{17FF}');
    let chars: Vec<char> = chunk.chars().collect();
    let joins_letters = chars.windows(3).any(|around| {
        matches!(around[1], '.' | '\'' | '’')
            && around[0].is_ascii_alphabetic()
            && around[2].is_ascii_alphabetic()
    });
    joins_letters
        || chunk.starts_with('#')
        || chunk.contains("://")
        || chunk.contains(['@', '_', '\\'])
        || chunk.contains(is_foreign)
}

/// Splits where `kind` changes.
fn runs<K: PartialEq>(text: &str, kind: impl Fn(char) -> K) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let first = kind(rest.chars().next()?);
        let end = rest.find(|c| kind(c) != first).unwrap_or(rest.len());
        let (run, after) = rest.split_at(end);
        rest = after;
        Some(run)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_words_numbers_and_full_stops() {
        assert_eq!(
            parts("tov 3nak.\n(ok.) 1.5"),
            [
                Part::Word("tov"),
                Part::Spaces(" "),
                Part::Number("3"),
                Part::Word("nak"),
                Part::FullStop,
                Part::Other(""),
                Part::Other("\n"),
                Part::Other("("),
                Part::Word("ok"),
                Part::FullStop,
                Part::Other(")"),
                Part::Spaces(" "),
                Part::Number("1"),
                Part::Other("."),
                Part::Number("5"),
            ]
        );
        assert_eq!(parts(""), []);
    }

    #[test]
    fn keeps_names_and_addresses() {
        for text in [
            "a@b.com",
            "https://niyeay.org/tov",
            "facebook.com",
            "tov_mok",
            "C:\\tov",
            "#tov",
            "don't",
            "café",
        ] {
            assert_eq!(parts(text), [Part::Other(text)], "{text}");
        }
        let found = parts("MP3 v1.2 tov...");
        assert!(!found.contains(&Part::Word("MP")));
        assert!(!found.iter().any(|part| matches!(part, Part::Number(_))));
        assert!(!found.contains(&Part::FullStop));
    }
}
