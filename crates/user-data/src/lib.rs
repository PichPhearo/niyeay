//! What a user keeps in Niyeay: their settings and their own words.
//!
//! Everything is in one `SQLite` file on the user's computer. Text that the user
//! types is never saved here.
//!
//! The crate is independent of Tauri and the user interface.

#![forbid(unsafe_code)]

mod error;
mod settings;
mod store;
mod words;

pub use error::Error;
pub use settings::{Settings, Theme};
pub use store::Store;
pub use words::SavedWord;
