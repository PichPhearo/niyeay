//! Replaces words in the text of the voice model, which has no spaces between
//! words.

use std::ops::Range;

/// The length of `name` if `text` begins with it as a whole word.
pub fn word(text: &str, name: &str) -> Option<usize> {
    let after = text.strip_prefix(name)?;
    // A vowel or sign belongs to the last letter: the រយ in រយៈ is no number.
    let is_cut = after.starts_with(|c| matches!(c, '\u{17B4}'..='\u{17D3}'));
    (!is_cut).then_some(name.len())
}

/// Whether a word can begin after `before`. ្ needs the next letter.
pub fn can_begin(before: &str) -> bool {
    !before.ends_with('្')
}

pub fn starts_with_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.starts_with(word))
}

pub fn ends_with_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.ends_with(word))
}

/// Puts new words in the given places, from left to right, with a space on both
/// sides where text follows.
pub fn replace_apart(
    text: &str,
    places: impl IntoIterator<Item = (Range<usize>, String)>,
) -> String {
    let mut result = String::with_capacity(text.len());
    let mut done = 0;
    for (place, new) in places {
        result.push_str(&text[done..place.start]);
        if result.ends_with(|c: char| !c.is_whitespace() && c != '(') {
            result.push(' ');
        }
        result.push_str(&new);
        done = place.end;
        if text[done..].starts_with(|c: char| c.is_alphabetic()) {
            result.push(' ');
        }
    }
    result.push_str(&text[done..]);
    result
}
