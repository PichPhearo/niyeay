//! Words that a user adds to their own copy of Niyeay.

use std::fmt;

use crate::khmer::{self, WordError};

/// The typing screen looks at no more letters than this for one word.
pub const MAX_OWN_LETTERS: usize = 40;
/// The typing screen offers no more Khmer texts than this for one word.
pub const MAX_OWN_TEXTS: usize = 5;
/// Long enough for a sentence.
const MAX_TEXT_CHARACTERS: usize = 100;

/// What a user wants to get for some Romanized letters. Always valid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnWord {
    latin: String,
    khmer: Vec<String>,
}

impl OwnWord {
    /// Checks the input of a user and puts it into its stored form: small
    /// letters without spaces, and normalized Khmer. Empty and repeated Khmer
    /// texts are left out.
    ///
    /// # Errors
    ///
    /// Returns the first thing that the user has to correct.
    pub fn new<T: AsRef<str>>(latin: &str, khmer: &[T]) -> Result<Self, OwnWordError> {
        let latin = normalize_letters(latin);
        if latin.is_empty() {
            return Err(OwnWordError::NoLetters);
        }
        if !latin.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(OwnWordError::NotLatin);
        }
        if latin.len() > MAX_OWN_LETTERS {
            return Err(OwnWordError::TooManyLetters);
        }

        let mut texts: Vec<String> = Vec::new();
        for text in khmer {
            let text = normalize_text(text.as_ref());
            if text.is_empty() || texts.contains(&text) {
                continue;
            }
            check_text(&text)?;
            texts.push(text);
        }
        if texts.is_empty() {
            return Err(OwnWordError::NoKhmer);
        }
        if texts.len() > MAX_OWN_TEXTS {
            return Err(OwnWordError::TooManyTexts);
        }
        Ok(Self {
            latin,
            khmer: texts,
        })
    }

    /// The letters to type, using only `a` to `z`.
    #[must_use]
    pub fn latin(&self) -> &str {
        &self.latin
    }

    /// At least one Khmer text. The first is the one to use automatically.
    #[must_use]
    pub fn khmer(&self) -> &[String] {
        &self.khmer
    }

    /// Whether a search for `text` should find this word.
    #[must_use]
    pub fn matches(&self, text: &str) -> bool {
        let khmer = normalize_text(text);
        self.latin.contains(&normalize_letters(text))
            || self.khmer.iter().any(|own| own.contains(&khmer))
    }
}

/// People do not agree on spaces in Romanized Khmer, and the engine joins
/// pieces such as `sil pak`, so words are stored without them.
fn normalize_letters(text: &str) -> String {
    let letters = text.chars().filter(|c| !c.is_whitespace());
    letters.map(|c| c.to_ascii_lowercase()).collect()
}

/// Also drops the invisible spaces that other programs put between words.
fn normalize_text(text: &str) -> String {
    let visible = text.replace(['\u{200B}', '\u{FEFF}'], "");
    let words: Vec<String> = visible.split_whitespace().map(khmer::normalize).collect();
    words.join(" ")
}

/// Allows several words, Khmer numbers and Khmer punctuation.
fn check_text(text: &str) -> Result<(), OwnWordError> {
    if text.chars().count() > MAX_TEXT_CHARACTERS {
        return Err(OwnWordError::TextTooLong);
    }
    let is_between_words = |c: char| matches!(c, ' ' | '\u{17D4}'..='\u{17D6}' | '\u{17D8}'..='\u{17DB}' | '\u{17E0}'..='\u{17E9}');
    let words = text.split(is_between_words).filter(|word| !word.is_empty());
    for word in words {
        khmer::check_word(word).map_err(|reason| match reason {
            WordError::UnexpectedCharacter { character, .. } if !is_khmer(character) => {
                OwnWordError::NotKhmer(character)
            }
            _ => OwnWordError::BrokenKhmer(word.to_owned()),
        })?;
    }
    Ok(())
}

fn is_khmer(c: char) -> bool {
    matches!(c, '\u{1780}'..='\u{17FF}' | '\u{200C}')
}

/// What a user has to correct, in words for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnWordError {
    NoLetters,
    NotLatin,
    TooManyLetters,
    NoKhmer,
    TooManyTexts,
    TextTooLong,
    NotKhmer(char),
    BrokenKhmer(String),
}

impl fmt::Display for OwnWordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoLetters => write!(f, "Enter the letters that you type."),
            Self::NotLatin => write!(f, "Use only the letters a to z for what you type."),
            Self::TooManyLetters => {
                write!(
                    f,
                    "Use at most {MAX_OWN_LETTERS} letters for what you type."
                )
            }
            Self::NoKhmer => write!(f, "Enter the Khmer word."),
            Self::TooManyTexts => write!(f, "Use at most {MAX_OWN_TEXTS} Khmer words."),
            Self::TextTooLong => write!(
                f,
                "Use at most {MAX_TEXT_CHARACTERS} characters for a Khmer word."
            ),
            Self::NotKhmer(c) => write!(f, "\"{c}\" is not a Khmer character."),
            Self::BrokenKhmer(word) => write!(
                f,
                "\"{word}\" is not complete Khmer. Check its vowels and signs."
            ),
        }
    }
}

impl std::error::Error for OwnWordError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(latin: &str, khmer: &[&str]) -> OwnWordError {
        OwnWord::new(latin, khmer).unwrap_err()
    }

    #[test]
    fn stores_one_form_of_the_input() {
        let word = OwnWord::new(" Sil Pak ", &[" ទៅ\u{200B}", "", "ទៅ", "ដើរ  ទៅ"]).unwrap();
        assert_eq!(word.latin(), "silpak");
        assert_eq!(word.khmer(), ["ទៅ", "ដើរ ទៅ"]);
        // Subscript DA becomes subscript TA, as in the dictionary.
        let word = OwnWord::new("a", &["\u{178E}\u{17D2}\u{178A}"]).unwrap();
        assert_eq!(word.khmer(), ["\u{178E}\u{17D2}\u{178F}"]);
    }

    #[test]
    fn allows_numbers_and_punctuation() {
        for text in ["២០២៦", "ទៅ។", "ផ្សេងៗ", "ទៅ ១០០៛"] {
            assert!(OwnWord::new("a", &[text]).is_ok(), "{text}");
        }
    }

    #[test]
    fn explains_what_to_correct() {
        assert_eq!(error(" ", &["ទៅ"]), OwnWordError::NoLetters);
        assert_eq!(error("tv2", &["ទៅ"]), OwnWordError::NotLatin);
        assert_eq!(error("ទៅ", &["ទៅ"]), OwnWordError::NotLatin);
        assert_eq!(
            error(&"a".repeat(41), &["ទៅ"]),
            OwnWordError::TooManyLetters
        );
        assert_eq!(error("tv", &[" "]), OwnWordError::NoKhmer);
        assert_eq!(error("tv", &["ទៅ", "go"]), OwnWordError::NotKhmer('g'));
        let vowel_alone = "\u{17B6}";
        assert_eq!(
            error("tv", &[vowel_alone]),
            OwnWordError::BrokenKhmer(vowel_alone.to_owned())
        );
        assert_eq!(error("tv", &[&"ទ".repeat(101)]), OwnWordError::TextTooLong);
        assert_eq!(
            error("tv", &["ក", "ខ", "គ", "ឃ", "ង", "ច"]),
            OwnWordError::TooManyTexts
        );
    }

    #[test]
    fn is_found_by_letters_and_by_khmer() {
        let word = OwnWord::new("silpak", &["ទៅ", "ដើរ"]).unwrap();
        for text in ["", "SIL P", "pak", "ដើ", "ទៅ "] {
            assert!(word.matches(text), "{text}");
        }
        for text in ["tov", "ដែរ"] {
            assert!(!word.matches(text), "{text}");
        }
    }
}
