//! Matches typed letters against known spellings, allowing differences.
//!
//! After each typed letter we keep a [`Layer`]: every place in the index that
//! the typed letters could have reached, with the cost of the differences so
//! far. The next layer depends only on the last few, so typing a letter adds
//! one layer and backspace removes one.

use std::{cmp::Reverse, collections::BinaryHeap, collections::HashMap};

use niyeay_dictionary::MAX_RULE_LETTERS;

use crate::index::{Index, NodeId, ROOT};

/// Matches much worse than the best one are dropped.
const MAX_COST_ABOVE_BEST: f32 = 9.0;
const MAX_MATCHES: usize = 600;

/// How different the typed letters may be from a known spelling.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tolerance {
    /// Costs of a differing letter that no spelling rule explains.
    pub unknown_vowel: f32,
    pub unknown_consonant: f32,
    /// Matches with more differences than this are dropped.
    pub max_cost: f32,
}

impl Tolerance {
    fn unknown(&self, letter: u8) -> f32 {
        match letter {
            b'a' | b'e' | b'i' | b'o' | b'u' => self.unknown_vowel,
            _ => self.unknown_consonant,
        }
    }
}

/// Places reached, cheapest first.
pub(crate) type Layer = Vec<(NodeId, f32)>;

/// The layer before anything is typed.
pub(crate) fn first_layer(index: &Index, tolerance: &Tolerance) -> Layer {
    finish_layer(index, tolerance, HashMap::from([(ROOT, 0.0)]))
}

/// The layer after the last letter of `typed`. `layers` holds one layer for
/// every shorter beginning of `typed`.
pub(crate) fn next_layer(
    index: &Index,
    tolerance: &Tolerance,
    typed: &[u8],
    layers: &[Layer],
) -> Layer {
    let mut reached = HashMap::new();
    let Some((&letter, before)) = typed.split_last() else {
        return first_layer(index, tolerance);
    };

    for &(node, cost) in &layers[before.len()] {
        for &(child_letter, child) in index.children(node) {
            let difference = if child_letter == letter {
                0.0
            } else {
                tolerance
                    .unknown(letter)
                    .max(tolerance.unknown(child_letter))
            };
            keep_cheapest(&mut reached, child, cost + difference);
        }
        // The typed letter is not in the known spelling at all.
        keep_cheapest(&mut reached, node, cost + tolerance.unknown(letter));
    }

    for length in 1..=MAX_RULE_LETTERS.min(typed.len()) {
        let start = typed.len() - length;
        for replacement in index.replacements(&typed[start..]) {
            for &(node, cost) in &layers[start] {
                if let Some(end) = index.walk(node, &replacement.known) {
                    keep_cheapest(&mut reached, end, cost + replacement.cost);
                }
            }
        }
    }
    finish_layer(index, tolerance, reached)
}

fn keep_cheapest(reached: &mut HashMap<NodeId, f32>, node: NodeId, cost: f32) {
    let known = reached.entry(node).or_insert(cost);
    *known = known.min(cost);
}

/// A place waiting to be expanded, ordered by cost and then by id.
#[derive(PartialEq)]
struct Pending(f32, NodeId);

impl Eq for Pending {}

impl PartialOrd for Pending {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Pending {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0).then(self.1.cmp(&other.1))
    }
}

/// Adds places reached by known letters the user left out, cheapest first, and
/// drops matches that are too poor to matter.
fn finish_layer(index: &Index, tolerance: &Tolerance, mut reached: HashMap<NodeId, f32>) -> Layer {
    let mut pending: BinaryHeap<Reverse<Pending>> = reached
        .iter()
        .map(|(&node, &cost)| Reverse(Pending(cost, node)))
        .collect();
    let mut layer = Layer::new();
    let mut limit = tolerance.max_cost;
    while let Some(Reverse(Pending(cost, node))) = pending.pop() {
        if cost > limit || layer.len() == MAX_MATCHES {
            break;
        }
        if cost > reached[&node] {
            continue; // a cheaper way here was already handled
        }
        if layer.is_empty() {
            limit = limit.min(cost + MAX_COST_ABOVE_BEST);
        }
        layer.push((node, cost));

        let mut reach = |next: NodeId, next_cost: f32| {
            if next_cost <= limit && reached.get(&next).is_none_or(|&known| next_cost < known) {
                reached.insert(next, next_cost);
                pending.push(Reverse(Pending(next_cost, next)));
            }
        };
        for &(letter, child) in index.children(node) {
            reach(child, cost + tolerance.unknown(letter));
        }
        for omitted in index.replacements(&[]) {
            if let Some(end) = index.walk(node, &omitted.known) {
                reach(end, cost + omitted.cost);
            }
        }
    }
    layer
}
