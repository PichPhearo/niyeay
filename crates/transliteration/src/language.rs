//! How likely words are, alone and after another word.

use std::collections::HashMap;

use niyeay_dictionary::Dictionary;

use crate::{Weights, index::WordId};

/// Words that only the user knows are taken to be this much rarer than the most
/// common word. They are then suggested while they are typed, but do not push
/// common words aside.
const OWN_WORD_RARITY: f32 = 1000.0;

/// What comes before a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Context {
    /// Nothing is known, for example after an English word.
    Unknown,
    SentenceStart,
    After(WordId),
}

#[derive(Debug)]
pub(crate) struct Language {
    counts: Vec<f32>,
    /// All counts together, plus one for every word.
    total: f32,
    /// How often each context occurs, for contexts that have pairs.
    contexts: HashMap<Context, f32>,
    pairs: HashMap<(Context, WordId), f32>,
    /// Makes the most common word cost nothing on its own.
    base: f32,
    /// The count given to words that only the user knows.
    own_count: f32,
    rarity: f32,
    context: f32,
}

impl Language {
    pub fn new(dictionary: &Dictionary, ids: &HashMap<&str, WordId>, weights: &Weights) -> Self {
        let counts: Vec<f32> = dictionary
            .words()
            .iter()
            .map(|word| as_f32(word.frequency.unwrap_or(0)) + 1.0)
            .collect();
        let total: f32 = counts.iter().sum();
        let highest = counts.iter().copied().fold(1.0, f32::max);

        let mut contexts: HashMap<Context, f32> = HashMap::new();
        let mut pairs = HashMap::new();
        for pair in dictionary.pairs() {
            let context = match &pair.first {
                None => Some(Context::SentenceStart),
                Some(first) => ids.get(first.as_str()).map(|&id| Context::After(id)),
            };
            let second = ids.get(pair.second.as_str());
            if let (Some(context), Some(&second)) = (context, second) {
                pairs.insert((context, second), as_f32(pair.count));
                *contexts.entry(context).or_default() += as_f32(pair.count);
            }
        }
        // Rare pairs are not in the data, so a word can occur more often than
        // its listed pairs.
        for (context, count) in &mut contexts {
            if let Context::After(id) = context {
                *count = count.max(counts[*id as usize]);
            }
        }
        Self {
            base: (highest / total).ln(),
            own_count: (highest / OWN_WORD_RARITY).max(1.0),
            counts,
            total,
            contexts,
            pairs,
            rarity: weights.rarity,
            context: weights.context,
        }
    }

    /// Adds a word that only the user knows. Its id is the next free one. The
    /// cost of other words stays the same.
    pub fn add_own_word(&mut self) {
        self.counts.push(self.own_count);
    }

    /// Forgets all words from the id `length` on.
    pub fn truncate(&mut self, length: usize) {
        self.counts.truncate(length);
    }

    /// Higher for less likely words.
    pub fn cost(&self, context: Context, word: WordId) -> f32 {
        let alone = self.counts[word as usize] / self.total;
        let probability = match self.contexts.get(&context) {
            Some(occurs) => {
                let together = self.pairs.get(&(context, word)).copied().unwrap_or(0.0);
                self.context * together / occurs + (1.0 - self.context) * alone
            }
            None => alone,
        };
        self.rarity * (self.base - probability.ln())
    }

    /// The cost of a word when nothing is known about its context.
    pub fn cost_alone(&self, word: WordId) -> f32 {
        self.cost(Context::Unknown, word)
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "word counts only need to be approximate"
)]
fn as_f32(count: u64) -> f32 {
    count as f32
}
