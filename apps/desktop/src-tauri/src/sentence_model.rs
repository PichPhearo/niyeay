//! Lets the sentence model help the engine, if the user wants that.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, PoisonError},
};

use niyeay_sentence_model::{ModelError, ModelFiles, Reading, Sentence, SentenceModel};
use niyeay_transliteration::{Advice, SentenceReader};
use tauri::{AppHandle, Manager};

use crate::{suggestions::Suggestions, user_data};

/// More texts than this were hardly ever useful.
const TEXTS: usize = 5;
/// Texts that cost more do not sound like the typed word.
const MOST: f32 = 10.0;
/// The same sentence is often read again when a word is finished.
const REMEMBERED: usize = 4;

#[derive(Debug)]
struct Reader {
    model: Arc<SentenceModel>,
    /// What was read last, newest at the end.
    last: Mutex<VecDeque<Known>>,
}

#[derive(Debug)]
struct Known {
    typed: String,
    sentence: Sentence,
    /// The likeliest texts.
    texts: Vec<Advice>,
}

impl Known {
    fn new(model: &Arc<SentenceModel>, typed: &str) -> Result<Self, ModelError> {
        let sentence = model.read(typed)?;
        let texts = sentence.likeliest(TEXTS)?.into_iter();
        let texts = texts.map(|Reading { text, cost }| Advice { text, cost });
        Ok(Self {
            typed: typed.to_owned(),
            texts: texts.collect(),
            sentence,
        })
    }

    /// The likeliest texts, and those of `texts`.
    fn with(&self, texts: &[&str], most: f32) -> Result<Vec<Advice>, ModelError> {
        let is_missing = |text: &&str| self.texts.iter().all(|known| known.text != *text);
        let missing: Vec<&str> = texts.iter().copied().filter(is_missing).collect();
        let costs = self.sentence.costs(&missing, most)?;
        let others = missing.iter().zip(costs).map(|(text, cost)| Advice {
            text: (*text).to_owned(),
            cost,
        });
        Ok(self.texts.iter().cloned().chain(others).collect())
    }
}

impl Reader {
    /// The likeliest texts for the typed letters, and those of `texts`.
    fn texts(&self, typed: &str, texts: &[&str], most: f32) -> Result<Vec<Advice>, ModelError> {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = last.iter().find(|known| known.typed == typed) {
            return known.with(texts, most);
        }
        let known = Known::new(&self.model, typed)?;
        let found = known.with(texts, most)?;
        if last.len() == REMEMBERED {
            last.pop_front();
        }
        last.push_back(known);
        Ok(found)
    }
}

fn or_nothing(result: Result<Vec<Advice>, ModelError>) -> Vec<Advice> {
    result.unwrap_or_else(|error| {
        eprintln!("{error}");
        Vec::new()
    })
}

impl SentenceReader for Reader {
    fn read(&self, typed: &str, ours: &str) -> Vec<Advice> {
        or_nothing(self.texts(typed, &[ours], f32::INFINITY))
    }

    fn compare(&self, typed: &str, texts: &[&str]) -> Vec<Advice> {
        or_nothing(self.texts(typed, texts, MOST))
    }
}

/// The model is part of the program, so there is nothing to download.
pub fn load() -> Result<Arc<dyn SentenceReader>, ModelError> {
    let model = SentenceModel::load(ModelFiles {
        encoder: include_bytes!("../../../../data/sentence-model/encoder.onnx"),
        decoder: include_bytes!("../../../../data/sentence-model/decoder.onnx"),
        letters: include_str!("../../../../data/sentence-model/letters.json"),
    })?;
    Ok(Arc::new(Reader {
        model: Arc::new(model),
        last: Mutex::default(),
    }))
}

/// Gives the model to the engine, or takes it away if the user does not want
/// it. Typing works without it, so problems are only written down.
pub fn use_in_suggestions(app: &AppHandle) {
    let result = app.state::<Suggestions>().refresh_reader(|| {
        let is_on = user_data::with(app, |store| Ok(store.settings()?.sentence_model))?;
        let model = is_on.then(load).transpose();
        model.map_err(|error| error.to_string())
    });
    if let Err(error) = result {
        eprintln!("The sentence model could not be used: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_model_reads_a_sentence() {
        let texts = load().unwrap().read("knhom jong tov phsar", "ខ្ញុំចុងទៅផ្សារ");
        let cost = |text: &str| {
            texts
                .iter()
                .find(|advice| advice.text == text)
                .unwrap()
                .cost
        };
        assert_eq!(texts[0].text, "ខ្ញុំចង់ទៅផ្សារ");
        // The text of the engine is always among them.
        assert!(cost("ខ្ញុំចង់ទៅផ្សារ") < cost("ខ្ញុំចុងទៅផ្សារ"));
    }
}
