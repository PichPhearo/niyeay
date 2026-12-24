//! What a user keeps in Niyeay: their settings, their own words and the words
//! that they picked from the suggestions.
//!
//! Everything is in one `SQLite` file on the user's computer. Of what the user
//! types, only picked words are saved, each on its own and without a date.
//!
//! The crate is independent of Tauri and the user interface.

#![forbid(unsafe_code)]

mod error;
mod picks;
mod settings;
mod store;
mod words;
mod words_file;

pub use error::Error;
pub use settings::{Language, Settings, Theme};
pub use store::Store;
pub use words::SavedWord;
pub use words_file::ImportedWords;
