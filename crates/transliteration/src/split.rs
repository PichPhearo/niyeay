//! Finds several words typed without a space between them.

use crate::{
    Weights,
    index::{Index, WordId},
    search::{Layer, Tolerance, first_layer, next_layer},
};

/// Parts must be close to a known spelling. Otherwise anything could be split.
const TOLERANCE: Tolerance = Tolerance {
    unknown_vowel: f32::INFINITY,
    unknown_consonant: f32::INFINITY,
    max_cost: 2.0,
};
const MIN_PART_LETTERS: usize = 2;
const WORDS_PER_PART: usize = 6;
const SPLITS_PER_POSITION: usize = 8;

/// Words that together match the typed letters.
#[derive(Debug, Clone)]
pub(crate) struct Split {
    pub words: Vec<WordId>,
    /// Differences and penalties, without the rarity of the words.
    pub difference: f32,
    total: f32,
}

/// The best ways to read `typed` as two or more words.
pub(crate) fn splits(index: &Index, weights: &Weights, typed: &[u8]) -> Vec<Split> {
    if typed.len() < 2 * MIN_PART_LETTERS {
        return Vec::new();
    }
    let start = Split {
        words: Vec::new(),
        difference: 0.0,
        total: 0.0,
    };
    // best[n]: ways to read the first n letters
    let mut best: Vec<Vec<Split>> = vec![Vec::new(); typed.len() + 1];
    best[0].push(start);
    let first = first_layer(index, &TOLERANCE);
    for from in 0..=typed.len() - MIN_PART_LETTERS {
        keep_best(&mut best[from]);
        if best[from].is_empty() {
            continue;
        }
        let before = best[from].clone();
        let rest = &typed[from..];
        let mut layers = vec![first.clone()];
        for length in 1..=rest.len() {
            let layer = next_layer(index, &TOLERANCE, &rest[..length], &layers);
            if length >= MIN_PART_LETTERS {
                for (word, difference) in part_words(index, &layer) {
                    let rarity = index.language.cost_alone(word);
                    for earlier in &before {
                        let extra = if earlier.words.is_empty() {
                            0.0
                        } else {
                            weights.missing_space
                        };
                        let mut words = earlier.words.clone();
                        words.push(word);
                        best[from + length].push(Split {
                            words,
                            difference: earlier.difference + difference + extra,
                            total: earlier.total + difference + extra + rarity,
                        });
                    }
                }
            }
            layers.push(layer);
        }
    }
    let mut complete = best.pop().unwrap_or_default();
    complete.retain(|split| split.words.len() > 1);
    keep_best(&mut complete);
    complete
}

fn keep_best(splits: &mut Vec<Split>) {
    splits.sort_by(|a, b| a.total.total_cmp(&b.total).then(a.words.cmp(&b.words)));
    splits.dedup_by(|a, b| a.words == b.words);
    splits.truncate(SPLITS_PER_POSITION);
}

fn part_words(index: &Index, layer: &Layer) -> Vec<(WordId, f32)> {
    let mut words: Vec<(WordId, f32)> = Vec::new();
    for &(node, difference) in layer {
        for &(word, extra) in &index.node(node).words {
            let difference = difference + extra;
            match words.iter_mut().find(|(known, _)| *known == word) {
                Some((_, cost)) => *cost = cost.min(difference),
                None => words.push((word, difference)),
            }
        }
    }
    let total = |&(word, difference): &(WordId, f32)| difference + index.language.cost_alone(word);
    words.sort_by(|a, b| total(a).total_cmp(&total(b)).then(a.0.cmp(&b.0)));
    words.truncate(WORDS_PER_PART);
    words
}
