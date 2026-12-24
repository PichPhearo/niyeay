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
        for word in words {
            let step = match *word {
                SentenceWord::Fixed(text) => {
                    let context = self.context_after(text);
                    vec![best_after(&steps[steps.len() - 1], text, context, |_| 0.0)]
                }
                SentenceWord::Typed(text) => self.readings(text, &steps[steps.len() - 1]),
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
        texts
    }

    fn readings(self: &Arc<Self>, typed: &str, before: &[Reading]) -> Vec<Reading> {
        let composition = Composition::of(self, typed);
        let mut matches: Vec<(f32, Match)> = composition
            .matches()
            .into_iter()
            .map(|found| {
                // Good after at least one possible word before.
                let contexts = before.iter().map(|reading| reading.context);
                let cost = contexts
                    .map(|context| self.cost_after(context, &found))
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
