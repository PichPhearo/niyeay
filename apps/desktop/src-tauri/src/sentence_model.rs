//! Lets the sentence model help the engine, if the user wants that.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, PoisonError},
};

use niyeay_sentence_model::{ModelError, ModelFiles, SentenceModel};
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
    model: SentenceModel,
    /// The last typed texts with what they may mean, newest last.
    last: Mutex<VecDeque<(String, Vec<Advice>)>>,
}

impl Reader {
    /// The likeliest texts for the typed letters, and those of `texts`.
    fn texts(&self, typed: &str, texts: &[&str], most: f32) -> Result<Vec<Advice>, ModelError> {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let known = last.iter().find(|(known, _)| known == typed);
        let known = known.map(|(_, texts)| texts.clone());
        let is_missing = |advice: &[Advice], text: &str| advice.iter().all(|a| a.text != text);
        if let Some(known) = &known
            && !texts.iter().any(|text| is_missing(known, text))
        {
            return Ok(known.clone());
        }
        let sentence = self.model.read(typed)?;
        let mut advice = if let Some(known) = known {
            known
        } else {
            let found = sentence.likeliest(TEXTS)?.into_iter();
            let found: Vec<Advice> = found
                .map(|reading| Advice {
                    text: reading.text,
                    cost: reading.cost,
                })
                .collect();
            if last.len() == REMEMBERED {
                last.pop_front();
            }
            last.push_back((typed.to_owned(), found.clone()));
            found
        };
        let missing = texts.iter().copied();
        let missing: Vec<&str> = missing.filter(|text| is_missing(&advice, text)).collect();
        let costs = sentence.costs(&missing, most)?;
        advice.extend(missing.iter().zip(costs).map(|(text, cost)| Advice {
            text: (*text).to_owned(),
            cost,
        }));
        Ok(advice)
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
        model,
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
