//! The real model, which is part of the repository.

use std::sync::{Arc, LazyLock};

use niyeay_sentence_model::{ModelFiles, SentenceModel};

const FILES: ModelFiles = ModelFiles {
    encoder: include_bytes!("../../../data/sentence-model/encoder.onnx"),
    decoder: include_bytes!("../../../data/sentence-model/decoder.onnx"),
    letters: include_str!("../../../data/sentence-model/letters.json"),
};
static MODEL: LazyLock<Arc<SentenceModel>> =
    LazyLock::new(|| Arc::new(SentenceModel::load(FILES).unwrap()));

#[test]
fn reads_whole_sentences() {
    for (typed, meant) in [
        ("knhom jong tov phsar", "ខ្ញុំចង់ទៅផ្សារ"),
        ("ot mean wifi te", "អត់មាន wifi ទេ"),
        ("som bong juy", "សូមបងជួយ"),
    ] {
        let readings = MODEL.read(typed).unwrap().likeliest(5).unwrap();
        assert_eq!(readings.len(), 5);
        assert_eq!(readings[0].text, meant);
        assert!(readings.is_sorted_by(|a, b| a.cost <= b.cost));
    }
}

#[test]
fn a_given_text_costs_the_same_as_a_found_one() {
    let sentence = MODEL.read("ot mean wifi te").unwrap();
    let readings = sentence.likeliest(3).unwrap();
    let texts: Vec<&str> = readings.iter().map(|r| r.text.as_str()).collect();
    let costs = sentence.costs(&texts, f32::INFINITY).unwrap();
    for (reading, cost) in readings.iter().zip(costs) {
        // The numbers of the network are rounded differently for more texts.
        assert!((reading.cost - cost).abs() < 0.2, "{reading:?}, {cost}");
    }
    assert!(sentence.costs(&[], 1.0).unwrap().is_empty());
}

#[test]
fn unusual_input_does_no_harm() {
    for typed in ["", " ", "?", "ខ្ញុំ", "😀", &"tov ".repeat(200)] {
        let sentence = MODEL.read(typed).unwrap();
        sentence.likeliest(2).unwrap();
        assert!(
            sentence
                .costs(&["😀", ""], 9.0)
                .unwrap()
                .iter()
                .all(|c| *c >= 0.0)
        );
    }
}

#[test]
fn damaged_files_are_reported() {
    let damaged = ModelFiles {
        encoder: b"not a model",
        ..FILES
    };
    assert!(SentenceModel::load(damaged).is_err());
}
