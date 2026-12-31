//! Offline Romanized Khmer to Khmer transliteration engine.
//!
//! - [`Composition`] suggests Khmer words for one word while it is typed.
//! - [`Typing`] does the same, and also joins words that were typed in pieces.
//! - [`suggest_signs`] offers Khmer numbers and full stops.
//! - [`Engine::convert_text`] converts a whole text, such as a message.
//! - [`Engine::convert_sentence`] chooses the words of a sentence together.
//! - [`Engine::set_own_words`] adds the words of the user.
//! - [`Engine::set_corrections`] adds words that were corrected for everybody.
//! - [`Engine::set_picks`] prefers what the user picked before.
//! - [`Engine::set_reader`] lets a [`SentenceReader`] help with sentences.
//!
//! Suggestions come from known spellings that are close to the typed letters,
//! ranked by how common the word is and what comes before it. English words
//! compete with them and stay as typed when they win.
//!
//! The crate is independent of Tauri, the user interface and any AI model. It
//! works completely without a [`SentenceReader`].

#![forbid(unsafe_code)]

mod advice;
mod composition;
mod engine;
mod index;
mod language;
mod search;
mod sentence;
mod signs;
mod split;
mod typing;
mod whole_text;

pub use advice::{Advice, SentenceReader};
pub use composition::Composition;
pub use engine::{Candidate, CandidateSource, Engine, Weights};
pub use sentence::SentenceWord;
pub use signs::suggest_signs;
pub use typing::{EarlierWord, MAX_EARLIER_PIECES, Typing};
pub use whole_text::{Change, ConvertedText};
