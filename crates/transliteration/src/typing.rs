//! Suggestions for the word being typed, together with the words before it.

use std::sync::Arc;

use crate::{
    Candidate, CandidateSource, Composition, Engine, engine::Ranked, language::Context,
    signs::add_signs,
};

/// A word may be typed with spaces inside it, as in `sil pak`. This many
/// earlier pieces can belong to the word being typed.
pub const MAX_EARLIER_PIECES: usize = 2;

/// A word that was converted just before the one being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarlierWord {
    /// What the user typed.
    pub typed: String,
    /// What it became.
    pub text: String,
}

/// The input of one user. Keeps its work between letters, so that a new letter
/// only costs a few steps.
#[derive(Debug)]
pub struct Typing {
    engine: Arc<Engine>,
    current: Composition,
    /// The current word together with the last one, two... earlier words.
    joined: Vec<Composition>,
    earlier: Earlier,
}

#[derive(Debug, Default)]
struct Earlier {
    before: String,
    words: Vec<EarlierWord>,
    /// For the last one, two... words.
    pieces: Vec<Pieces>,
}

/// Earlier words that may belong to the current one.
#[derive(Debug, Clone, Copy)]
struct Pieces {
    /// What is before them.
    context: Context,
    cost: f32,
    /// Whether one of them stayed as typed.
    has_latin: bool,
}

impl Typing {
    #[must_use]
    pub fn new(engine: Arc<Engine>) -> Self {
        let empty = Composition::new(Arc::clone(&engine));
        Self {
            engine,
            joined: vec![empty.clone(); MAX_EARLIER_PIECES],
            current: empty,
            earlier: Earlier::default(),
        }
    }

    /// The word of the last call of [`Typing::candidates`].
    #[must_use]
    pub fn word(&self) -> &Composition {
        &self.current
    }

    /// Suggests like [`Composition::candidates_after`]. `before` is all text in
    /// front of the word, and `earlier` are the words at its end that may be
    /// pieces of this word, in the order of the text.
    pub fn candidates(
        &mut self,
        typed: &str,
        before: &str,
        earlier: &[EarlierWord],
        limit: usize,
    ) -> Vec<Candidate> {
        self.current.set(typed);
        if self.earlier.before != before || self.earlier.words != earlier {
            self.earlier = Earlier::new(&self.engine, before, earlier);
        }
        let context = self.engine.context_after(before);
        let mut ranked = self.current.rank(context);
        let is_word = self.engine.is_english(typed)
            || ranked
                .iter()
                .any(|r| r.source == CandidateSource::KnownSpelling);
        let has_own = ranked.iter().any(|r| r.source == CandidateSource::OwnWord);
        let separately = ranked
            .iter()
            .map(|other| other.cost)
            .fold(self.engine.original_cost(typed), f32::min);
        // Capital letters start a name or an English word, not the rest of a
        // Khmer word.
        if typed.bytes().all(|b| b.is_ascii_lowercase()) {
            let mut whole = typed.to_owned();
            let mut separate = String::new();
            let pieces = earlier.iter().rev().zip(&self.earlier.pieces);
            for (n, (word, pieces)) in pieces.enumerate() {
                whole.insert_str(0, &word.typed);
                separate.insert_str(0, &word.text);
                let composition = &mut self.joined[n];
                composition.set(&whole);
                let spaces = self.engine.space_inside_cost(n + 1);
                for found in &composition.single_words() {
                    // An English word such as `bro` stays, unless the letters
                    // are exactly one Khmer word. Even then it stays at first if
                    // the current letters are a word of their own.
                    let is_sure = matches!(
                        found.source,
                        CandidateSource::KnownSpelling | CandidateSource::OwnWord
                    );
                    if pieces.has_latin && !is_sure {
                        continue;
                    }
                    let text = self.engine.text(found);
                    // Compared with keeping the earlier words.
                    let mut cost =
                        self.engine.cost_after(pieces.context, found) + spaces - pieces.cost;
                    if pieces.has_latin && is_word && found.source != CandidateSource::OwnWord {
                        cost = cost.max(separately + spaces);
                    }
                    if let Some(ahead) = self.engine.picked_ahead(&whole, &text)
                        && !has_own
                    {
                        cost = cost.min(separately - ahead);
                    }
                    // The same text without joining: only the end is new.
                    let end = text.strip_prefix(&separate);
                    let same = ranked
                        .iter_mut()
                        .find(|other| other.joins == 0 && Some(other.text.as_str()) == end);
                    if let Some(same) = same {
                        same.cost = same.cost.min(cost);
                    } else {
                        ranked.push(Ranked {
                            cost,
                            text,
                            source: found.source,
                            joins: n + 1,
                        });
                    }
                }
            }
        }
        let mut candidates = self.engine.list(ranked, typed, limit);
        add_signs(&self.engine, &mut candidates, before, limit);
        candidates
    }
}

impl Earlier {
    fn new(engine: &Arc<Engine>, before: &str, words: &[EarlierWord]) -> Self {
        let mut pieces = Vec::new();
        let mut rest = before;
        let mut total = 0.0;
        let mut has_latin = false;
        for word in words.iter().rev().take(MAX_EARLIER_PIECES) {
            // A name or an English word, not a piece of a Khmer word.
            let is_latin = word.text == word.typed;
            if is_latin && word.typed.bytes().any(|b| b.is_ascii_uppercase()) {
                break;
            }
            let Some(front) = rest.trim_end_matches(' ').strip_suffix(&word.text) else {
                break;
            };
            let context = engine.context_after(front);
            let Some(cost) = cost_of(engine, word, context) else {
                break;
            };
            total += cost;
            has_latin |= is_latin;
            pieces.push(Pieces {
                context,
                cost: total,
                has_latin,
            });
            rest = front;
        }
        Self {
            before: before.to_owned(),
            words: words.to_vec(),
            pieces,
        }
    }
}

/// The cost of what an earlier word became, or `None` if the engine would not
/// have chosen it.
fn cost_of(engine: &Arc<Engine>, word: &EarlierWord, context: Context) -> Option<f32> {
    if word.text == word.typed {
        return Some(engine.original_cost(&word.typed));
    }
    let composition = Composition::of(engine, &word.typed);
    let found = composition.matches().into_iter();
    found
        .filter(|found| engine.text(found) == word.text)
        .map(|found| engine.cost_after(context, &found))
        .min_by(f32::total_cmp)
}
