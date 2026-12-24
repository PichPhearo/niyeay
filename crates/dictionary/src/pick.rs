//! What a user picked instead of the first suggestion.

/// The word that a user wants for some typed letters. Always has letters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    latin: String,
    text: String,
    times: u8,
}

impl Pick {
    /// More picks of the same word in a row than this do not count.
    pub const MAX_TIMES: u8 = 3;

    /// `text` is a Khmer text, or `typed` itself to keep it as it is. `None` if
    /// `typed` has anything besides the letters A to Z.
    #[must_use]
    pub fn new(typed: &str, text: &str, times: u8) -> Option<Self> {
        let is_word = !typed.is_empty() && typed.bytes().all(|b| b.is_ascii_alphabetic());
        let latin = typed.to_ascii_lowercase();
        let text = if text.eq_ignore_ascii_case(typed) {
            latin.clone()
        } else {
            text.to_owned()
        };
        (is_word && !text.is_empty()).then(|| Self {
            latin,
            text,
            times: times.clamp(1, Self::MAX_TIMES),
        })
    }

    /// The typed letters, using only `a` to `z`.
    #[must_use]
    pub fn latin(&self) -> &str {
        &self.latin
    }

    /// The same as [`Pick::latin`] if the user keeps the letters as typed.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub fn keeps_letters(&self) -> bool {
        self.text == self.latin
    }

    /// How often it was picked in a row, up to [`Pick::MAX_TIMES`].
    #[must_use]
    pub fn times(&self) -> u8 {
        self.times
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_letters_and_ignores_capitals() {
        let pick = Pick::new("Der", "ដើរ", 9).unwrap();
        assert_eq!((pick.latin(), pick.text()), ("der", "ដើរ"));
        assert_eq!(pick.times(), Pick::MAX_TIMES);
        assert!(!pick.keeps_letters());
        assert!(Pick::new("Game", "Game", 1).unwrap().keeps_letters());
        for (typed, text) in [("", "ទៅ"), ("tv2", "ទៅ"), ("ទៅ", "ទៅ"), ("tv", "")] {
            assert_eq!(Pick::new(typed, text, 1), None, "{typed}");
        }
    }
}
