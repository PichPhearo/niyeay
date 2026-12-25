//! Chooses the words of a sentence together.

use std::sync::Arc;

use crate::{Composition, Engine, engine::Match, language::Context};

/// Readings of one typed word that are compared with its neighbours.
const READINGS_PER_WORD: usize = 16;

/// One word of a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentenceWord<'a> {
    /// Romanized text to convert.
    Typed(&'a str),
    /// Text that must not change, such as a word the user picked.
    Fixed(&'a str),
    /// Like [`SentenceWord::Fixed`], for a word whose letters are known.
    Chosen { typed: &'a str, text: &'a str },
}

/// One way to read a word, and the best way to get there.
struct Reading {
    text: String,
    context: Context,
    cost: f32,
    /// Position of the best reading of the word before.
    previous: usize,
}

impl Engine {
    /// Converts the words of a sentence, so that each fits its neighbours.
    /// `before` is the text in front of the sentence. Returns one text for each
    /// word.
    #[must_use]
    pub fn convert_sentence(
        self: &Arc<Self>,
        before: &str,
        words: &[SentenceWord<'_>],
    ) -> Vec<String> {
        let mut steps: Vec<Vec<Reading>> = vec![vec![Reading {
            text: String::new(),
            context: self.context_after(before),
            cost: 0.0,
            previous: 0,
        }]];
        // The advice needs them again.
        let mut matches: Vec<Vec<Match>> = Vec::with_capacity(words.len());
        for word in words {
            matches.push(match *word {
                SentenceWord::Typed(typed) => Composition::of(self, typed).matches(),
                _ => Vec::new(),
            });
            let found = &matches[matches.len() - 1];
            let step = match *word {
                SentenceWord::Fixed(text) | SentenceWord::Chosen { text, .. } => {
                    let context = self.context_after(text);
                    vec![best_after(&steps[steps.len() - 1], text, context, |_| 0.0)]
                }
                SentenceWord::Typed(text) => self.readings(text, found, &steps[steps.len() - 1]),
            };
            steps.push(step);
        }

        let mut position = steps.last().map_or(0, |readings| cheapest(readings));
        let mut texts: Vec<String> = Vec::with_capacity(words.len());
        for readings in steps.iter_mut().skip(1).rev() {
            let reading = &mut readings[position];
            texts.push(std::mem::take(&mut reading.text));
            position = reading.previous;
        }
        texts.reverse();
        self.advised(before, words, &matches, texts)
    }

    fn readings(&self, typed: &str, matches: &[Match], before: &[Reading]) -> Vec<Reading> {
        let mut matches: Vec<(f32, &Match)> = matches
            .iter()
            .map(|found| {
                // Good after at least one possible word before.
                let contexts = before.iter().map(|reading| reading.context);
                let cost = contexts
                    .map(|context| self.cost_after(context, found))
                    .fold(f32::INFINITY, f32::min);
                (cost, found)
            })
            .collect();
        matches.sort_by(|(a_cost, a), (b_cost, b)| {
            a_cost.total_cmp(b_cost).then_with(|| a.words.cmp(&b.words))
        });
        matches.truncate(READINGS_PER_WORD);

        let mut readings = vec![best_after(before, typed, Context::Unknown, |_| {
            self.original_cost(typed)
        })];
        for (_, found) in &matches {
            let last = found.words.last();
            let context = last.map_or(Context::Unknown, |&word| Context::After(word));
            readings.push(best_after(before, &self.text(found), context, |context| {
                self.cost_after(context, found)
            }));
        }
        readings
    }
}

/// Connects a reading to whichever earlier reading suits it best.
fn best_after(
    before: &[Reading],
    text: &str,
    context: Context,
    cost_in: impl Fn(Context) -> f32,
) -> Reading {
    let costs = before.iter().map(|b| b.cost + cost_in(b.context));
    let (previous, cost) = costs
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((0, 0.0));
    Reading {
        text: text.to_owned(),
        context,
        cost,
        previous,
    }
}

fn cheapest(readings: &[Reading]) -> usize {
    let costs = readings.iter().map(|reading| reading.cost).enumerate();
    costs
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(i, _)| i)
}
