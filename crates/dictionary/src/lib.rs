//! Khmer dictionary loading and validation for Niyeay.
//!
//! - [`khmer`] puts Khmer text into one consistent Unicode form and checks it.
//! - [`Dictionary`] loads the word list files described in
//!   `data/dictionary/README.md`.
//! - [`OwnWord`] checks a word that the user adds.
//!
//! This crate does not convert Romanized Khmer. That belongs to
//! `niyeay-transliteration`.

#![forbid(unsafe_code)]

mod dictionary;
mod error;
pub mod khmer;
mod own_word;

pub use dictionary::{
    Dictionary, DictionaryFiles, MAX_RULE_LETTERS, Source, Spelling, SpellingKind, SpellingRule,
    Status, Word, WordPair,
};
pub use error::{LoadError, Problem};
pub use own_word::{MAX_OWN_LETTERS, MAX_OWN_TEXTS, OwnWord, OwnWordError};
