use std::sync::Arc;

use crate::{
    Candidate, Engine,
    engine::{Match, Ranked},
    language::Context,
    search::{Layer, first_layer, next_layer},
};

/// One word while it is being typed.
#[derive(Debug, Clone)]
pub struct Composition {
    engine: Arc<Engine>,
    original: String,
    letters: Vec<u8>,
    /// `layers[n]` is the state after `n` letters.
    layers: Vec<Layer>,
}

impl Composition {
    #[must_use]
    pub fn new(engine: Arc<Engine>) -> Self {
        let layers = vec![first_layer(&engine.index, &engine.tolerance())];
        Self {
            engine,
            original: String::new(),
            letters: Vec::new(),
            layers,
        }
    }

    pub(crate) fn of(engine: &Arc<Engine>, text: &str) -> Self {
        let mut composition = Self::new(Arc::clone(engine));
        text.chars().for_each(|c| composition.push(c));
        composition
    }

    /// Exactly what the user typed.
    #[must_use]
    pub fn original(&self) -> &str {
        &self.original
    }

    /// Adds a typed character.
    pub fn push(&mut self, c: char) {
        let only_letters = self.has_only_letters();
        self.original.push(c);
        if only_letters && c.is_ascii_alphabetic() {
            self.letters.push(c.to_ascii_lowercase() as u8);
            let tolerance = self.engine.tolerance();
            let layer = next_layer(&self.engine.index, &tolerance, &self.letters, &self.layers);
            self.layers.push(layer);
        }
    }

    /// Removes the last character, as backspace does, and returns it.
    pub fn pop(&mut self) -> Option<char> {
        let removed = self.original.pop()?;
        if self.letters.len() > self.original.chars().count() {
            self.letters.pop();
            self.layers.pop();
        }
        Some(removed)
    }

    /// Suggests up to `limit` Khmer words, best first, and the original text.
    ///
    /// The original comes first when it is probably meant, as with English
    /// words, and last otherwise. Text with anything besides the letters A to Z
    /// only gets itself.
    #[must_use]
    pub fn candidates(&self, limit: usize) -> Vec<Candidate> {
        self.ranked(Context::Unknown, limit)
    }

    /// Like [`Composition::candidates`], using the text before the word.
    #[must_use]
    pub fn candidates_after(&self, before: &str, limit: usize) -> Vec<Candidate> {
        self.ranked(self.engine.context_after(before), limit)
    }

    fn has_only_letters(&self) -> bool {
        self.letters.len() == self.original.chars().count()
    }

    pub(crate) fn matches(&self) -> Vec<Match> {
        let mut matches = self.single_words();
        if self.has_only_letters() {
            matches.extend(self.engine.several_words(&self.letters));
            self.engine.prefer_picks(&self.original, &mut matches);
        }
        matches
    }

    /// Like [`Composition::matches`], without reading the letters as several
    /// words and without earlier picks.
    pub(crate) fn single_words(&self) -> Vec<Match> {
        match self.layers.last() {
            Some(layer) if self.has_only_letters() => self.engine.single_words(layer),
            _ => Vec::new(),
        }
    }

    fn ranked(&self, context: Context, limit: usize) -> Vec<Candidate> {
        if self.original.is_empty() {
            return Vec::new();
        }
        self.engine.list(self.rank(context), &self.original, limit)
    }

    pub(crate) fn rank(&self, context: Context) -> Vec<Ranked> {
        let matches = self.matches().into_iter();
        matches
            .map(|found| Ranked {
                cost: self.engine.cost_after(context, &found),
                text: self.engine.text(&found),
                source: found.source,
                joins: 0,
            })
            .collect()
    }

    /// Changes the typed text, keeping the work for its beginning.
    pub(crate) fn set(&mut self, text: &str) {
        while !text.starts_with(&self.original) {
            self.pop();
        }
        let typed = self.original.len();
        text[typed..].chars().for_each(|c| self.push(c));
    }
}
