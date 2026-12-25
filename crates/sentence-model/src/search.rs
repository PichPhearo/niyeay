//! Finds the likeliest Khmer texts for a typed sentence.

use rten_tensor::{NdTensor, prelude::*};

use crate::{
    ModelError, SentenceModel,
    letters::{END, START},
    model::Memory,
};

/// Khmer texts are rarely longer than this.
const LONGEST_TEXT: usize = 200;

/// A text that is this much less likely than the best one is never chosen.
const HOPELESS: f32 = 8.0;

/// A Khmer text that may be meant.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub text: String,
    /// Lower is likelier. The negative logarithm of its probability.
    pub cost: f32,
}

/// A typed sentence that the model has read.
#[derive(Debug)]
pub struct Sentence<'m> {
    model: &'m SentenceModel,
    /// For one text. `Memory` for several texts repeats it.
    heard: Vec<Memory>,
    length: usize,
}

/// A text that is still being written.
struct Unfinished {
    letters: Vec<i32>,
    cost: f32,
}

impl<'m> Sentence<'m> {
    pub(crate) fn new(model: &'m SentenceModel, heard: Vec<Memory>, length: usize) -> Self {
        Self {
            model,
            heard,
            length,
        }
    }

    /// Writes the likeliest texts, best first. It keeps the best `count`
    /// beginnings and adds one letter to each of them, until no longer text
    /// can be better.
    pub fn likeliest(&self, count: usize) -> Result<Vec<Reading>, ModelError> {
        let count = count.max(1);
        let heard = self.heard_by(count);
        let mut past = self.empty_past();
        let mut texts = vec![Unfinished {
            letters: Vec::new(),
            cost: 0.0,
        }];
        let mut finished: Vec<Unfinished> = Vec::new();
        for position in 0..LONGEST_TEXT.min(2 * self.length + 10) {
            let last = texts
                .iter()
                .map(|text| *text.letters.last().unwrap_or(&START));
            let scores = self
                .model
                .next(last.collect(), position, &mut past, &heard)?;
            let mut longer: Vec<(f32, usize, i32)> = Vec::new();
            for (row, text) in texts.iter().enumerate() {
                let costs = costs(&row_of(&scores, row));
                longer.extend(
                    costs
                        .into_iter()
                        .zip(0..)
                        .map(|(cost, letter)| (text.cost + cost, row, letter)),
                );
            }
            // Each beginning ends in at most one way, so these are enough.
            let enough = (2 * count).min(longer.len());
            longer.select_nth_unstable_by(enough - 1, |a, b| a.0.total_cmp(&b.0));
            longer.truncate(enough);
            longer.sort_by(|a, b| a.0.total_cmp(&b.0));

            let mut rows = Vec::new();
            let mut next = Vec::new();
            for (cost, row, letter) in longer {
                let mut letters = texts[row].letters.clone();
                if letter == END {
                    finished.push(Unfinished { letters, cost });
                } else if next.len() < count {
                    letters.push(letter);
                    next.push(Unfinished { letters, cost });
                    rows.push(row);
                }
            }
            texts = next;
            finished.sort_by(|a, b| a.cost.total_cmp(&b.cost));
            let best_unfinished = texts.first().map_or(f32::INFINITY, |text| text.cost);
            // Hopeless beginnings only take time.
            if let Some(best) = finished.first() {
                let limit = best.cost + HOPELESS;
                let promising = texts.partition_point(|text| text.cost < limit);
                texts.truncate(promising);
                rows.truncate(promising);
            }
            if texts.is_empty() {
                break;
            }
            // Costs only grow.
            if (finished.get(count - 1)).is_some_and(|text| text.cost <= best_unfinished) {
                break;
            }
            past = past.iter().map(|part| rows_of(part, &rows)).collect();
        }
        finished.truncate(count);
        let readings = finished.into_iter().map(|text| Reading {
            text: self.model.letters.text(&text.letters),
            cost: text.cost,
        });
        Ok(readings.collect())
    }

    /// How unlikely each of these texts is, like [`Reading::cost`], or infinity
    /// if that is more than `most`.
    pub fn costs(&self, texts: &[&str], most: f32) -> Result<Vec<f32>, ModelError> {
        let letters = |text: &&str| self.model.letters.converted(text);
        let texts: Vec<Vec<i32>> = texts.iter().map(letters).collect();
        let heard = self.heard_by(texts.len());
        let mut past = self.empty_past();
        let mut totals = vec![0.0; texts.len()];
        // Texts with the same beginning share a row.
        let mut last = vec![START];
        let mut unfinished: Vec<(usize, usize)> = (0..texts.len()).map(|text| (text, 0)).collect();
        let mut position = 0;
        while !unfinished.is_empty() {
            let count = last.len();
            let scores = self.model.next(last, position, &mut past, &heard)?;
            let costs: Vec<Vec<f32>> = (0..count).map(|r| costs(&row_of(&scores, r))).collect();
            let mut beginnings: Vec<(usize, i32)> = Vec::new();
            unfinished.retain_mut(|(text, row)| {
                let letter = texts[*text][position];
                let cost = usize::try_from(letter)
                    .ok()
                    .and_then(|l| costs[*row].get(l));
                let total = &mut totals[*text];
                *total += cost.copied().unwrap_or(f32::INFINITY);
                if *total > most || position + 1 == LONGEST_TEXT {
                    *total = f32::INFINITY;
                    return false;
                }
                let beginning = (*row, letter);
                let known = beginnings.iter().position(|b| *b == beginning);
                if letter != END {
                    *row = known.unwrap_or(beginnings.len());
                    if known.is_none() {
                        beginnings.push(beginning);
                    }
                }
                letter != END
            });
            let rows: Vec<usize> = beginnings.iter().map(|&(row, _)| row).collect();
            past = rows_of_all(&past, &rows);
            last = beginnings.into_iter().map(|(_, letter)| letter).collect();
            position += 1;
        }
        Ok(totals)
    }

    /// What was heard, for `count` texts.
    fn heard_by(&self, count: usize) -> Vec<Memory> {
        rows_of_all(&self.heard, &vec![0; count])
    }

    /// The memory of one text without letters.
    fn empty_past(&self) -> Vec<Memory> {
        let shape = self.model.shape();
        let empty = || NdTensor::from_data([1, shape.heads, 0, shape.width], Vec::new());
        (0..2 * shape.layers).map(|_| empty()).collect()
    }
}

fn rows_of_all(parts: &[Memory], rows: &[usize]) -> Vec<Memory> {
    parts.iter().map(|part| rows_of(part, rows)).collect()
}

/// The chosen rows of a memory. A row can be chosen several times.
fn rows_of(part: &Memory, rows: &[usize]) -> Memory {
    let [_, heads, letters, width] = part.shape();
    let size = heads * letters * width;
    let numbers = part.to_vec();
    let chosen = rows
        .iter()
        .flat_map(|row| &numbers[row * size..(row + 1) * size]);
    let chosen: Vec<f32> = chosen.copied().collect();
    NdTensor::from_data([rows.len(), heads, letters, width], chosen)
}

fn row_of(scores: &NdTensor<f32, 2>, row: usize) -> Vec<f32> {
    scores.slice(row).to_vec()
}

/// Turns the scores of the network into negative logarithms of probabilities.
fn costs(scores: &[f32]) -> Vec<f32> {
    let best = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let total: f32 = scores.iter().map(|score| (score - best).exp()).sum();
    let total = total.ln() + best;
    scores.iter().map(|score| total - score).collect()
}
