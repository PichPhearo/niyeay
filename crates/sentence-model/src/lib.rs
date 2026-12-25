//! Reads a whole Romanized Khmer sentence with a small neural network.
//!
//! This crate is optional. It does not know the dictionary or the words of the
//! user, and the transliteration engine works without it. It only says how
//! likely a Khmer text is for the typed letters.
//!
//! The model is Samdei Type Mini. It works letter by letter: the encoder reads
//! what was typed, and the decoder writes the Khmer text, one letter at a time.

#![forbid(unsafe_code)]

mod letters;
mod model;
mod search;

pub use model::{ModelError, ModelFiles, SentenceModel};
pub use search::{Reading, Sentence};
