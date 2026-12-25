//! The letters that the model knows, as numbers.

use std::collections::HashMap;

use serde::Deserialize;

pub const START: i32 = 1;
pub const END: i32 = 2;
const UNKNOWN: i32 = 3;
/// The numbers before this one are signs like [`START`], not letters.
const FIRST_LETTER: i32 = 4;

/// The file `letters.json`.
#[derive(Debug, Deserialize)]
struct File {
    src_vocab: Vec<String>,
    tgt_vocab: Vec<String>,
    layers: usize,
    heads: usize,
    head_dim: usize,
}

#[derive(Debug)]
pub struct Letters {
    typed: HashMap<char, i32>,
    khmer: Vec<char>,
    khmer_numbers: HashMap<char, i32>,
    pub shape: Shape,
}

/// The size of the decoder's memory.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub layers: usize,
    pub heads: usize,
    pub width: usize,
}

impl Letters {
    pub fn parse(json: &str) -> Result<Self, String> {
        let file: File = serde_json::from_str(json).map_err(|error| error.to_string())?;
        let khmer = single_letters(&file.tgt_vocab)?;
        Ok(Self {
            typed: numbers(&single_letters(&file.src_vocab)?),
            khmer_numbers: numbers(&khmer),
            khmer,
            shape: Shape {
                layers: file.layers,
                heads: file.heads,
                width: file.head_dim,
            },
        })
    }

    /// The typed letters, and the sign for the end.
    pub fn typed(&self, text: &str) -> Vec<i32> {
        encode(&self.typed, text)
    }

    /// The letters of a converted text, and the sign for the end.
    pub fn converted(&self, text: &str) -> Vec<i32> {
        encode(&self.khmer_numbers, text)
    }

    pub fn text(&self, numbers: &[i32]) -> String {
        let letters = numbers.iter().filter_map(|&number| {
            let position = usize::try_from(number - FIRST_LETTER).ok()?;
            self.khmer.get(position)
        });
        letters.collect()
    }
}

fn single_letters(texts: &[String]) -> Result<Vec<char>, String> {
    let single = |text: &String| {
        let mut letters = text.chars();
        match (letters.next(), letters.next()) {
            (Some(letter), None) => Ok(letter),
            _ => Err(format!("{text:?} is not one letter")),
        }
    };
    texts.iter().map(single).collect()
}

fn numbers(letters: &[char]) -> HashMap<char, i32> {
    letters.iter().copied().zip(FIRST_LETTER..).collect()
}

fn encode(numbers: &HashMap<char, i32>, text: &str) -> Vec<i32> {
    let number = |letter| numbers.get(&letter).copied().unwrap_or(UNKNOWN);
    text.chars().map(number).chain([END]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"src_vocab": ["a", "b"], "tgt_vocab": ["ក", "ខ"],
        "layers": 2, "heads": 4, "head_dim": 64}"#;

    #[test]
    fn letters_become_numbers_and_back() {
        let letters = Letters::parse(FILE).unwrap();
        assert_eq!(letters.typed("ba?"), [5, 4, UNKNOWN, END]);
        assert_eq!(letters.converted("ខក"), [5, 4, END]);
        assert_eq!(letters.text(&[START, 5, 4, UNKNOWN, 99, END]), "ខក");
    }

    #[test]
    fn a_damaged_file_is_reported() {
        assert!(Letters::parse("{}").is_err());
        assert!(Letters::parse(&FILE.replace("\"ក\"", "\"កខ\"")).is_err());
    }
}
