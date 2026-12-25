//! Measures sentence accuracy and how well English words are kept.
//!
//! ```text
//! cargo run --release -p niyeay-transliteration --example evaluate_sentences -- DICTIONARY TESTS
//! ```
//!
//! TESTS has one `typed <tab> khmer` message per line. Spaces are ignored when
//! comparing, because Khmer has no fixed rule for them.

use std::{collections::HashMap, env, error::Error, fs, path::Path, sync::Arc, time::Instant};

use niyeay_dictionary::{Dictionary, khmer};
use niyeay_transliteration::{Composition, Engine, SentenceWord};

#[derive(Default)]
struct Score {
    errors: usize,
    characters: usize,
    exact: usize,
    english: usize,
    english_kept: usize,
    wrongly_kept: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [dictionary, tests] = arguments.as_slice() else {
        return Err("usage: evaluate_sentences DICTIONARY TESTS".into());
    };
    let engine = Arc::new(Engine::new(&Dictionary::load(Path::new(dictionary))?));
    let tests = fs::read_to_string(tests)?;
    let messages: Vec<(&str, &str)> = tests.lines().filter_map(|l| l.split_once('\t')).collect();

    type Convert = fn(&Arc<Engine>, &[SentenceWord<'_>]) -> Vec<String>;
    let methods: [(&str, Convert); 3] = [
        ("each word alone", word_by_word),
        ("using the word before", left_to_right),
        ("whole sentence", |engine, words| {
            engine.convert_sentence("", words)
        }),
    ];
    for (name, convert) in methods {
        let started = Instant::now();
        let mut score = Score::default();
        for (typed, wanted) in &messages {
            let result = convert(&engine, &words(typed)).concat();
            if env::var_os("SHOW").is_some() && name == "whole sentence" {
                println!("{typed}\n  wanted {wanted}\n  got    {result}");
            }
            score.add(&result, wanted);
        }
        score.print(name, messages.len(), started.elapsed().as_secs_f64());
    }
    Ok(())
}

fn word_by_word(engine: &Arc<Engine>, words: &[SentenceWord<'_>]) -> Vec<String> {
    let convert = |word: &SentenceWord<'_>| match *word {
        SentenceWord::Typed(text) => engine.convert(text, 1)[0].text.clone(),
        SentenceWord::Fixed(text) | SentenceWord::Chosen { text, .. } => text.to_owned(),
    };
    words.iter().map(convert).collect()
}

fn left_to_right(engine: &Arc<Engine>, words: &[SentenceWord<'_>]) -> Vec<String> {
    let mut before = String::new();
    let mut result = Vec::new();
    for word in words {
        let text = match *word {
            SentenceWord::Typed(text) => {
                let mut composition = Composition::new(Arc::clone(engine));
                text.chars().for_each(|c| composition.push(c));
                composition.candidates_after(&before, 1)[0].text.clone()
            }
            SentenceWord::Fixed(text) | SentenceWord::Chosen { text, .. } => text.to_owned(),
        };
        before.push_str(&text);
        result.push(text);
    }
    result
}

/// Splits a message into runs of letters and everything else.
fn words(message: &str) -> Vec<SentenceWord<'_>> {
    let mut words = Vec::new();
    for part in message.split_whitespace() {
        let core = part.trim_matches(|c: char| c.is_ascii_punctuation());
        if core.is_empty() || !core.bytes().all(|b| b.is_ascii_alphabetic()) {
            words.push(SentenceWord::Fixed(part));
            continue;
        }
        let start = part.find(core).unwrap_or(0);
        for (text, is_core) in [
            (&part[..start], false),
            (core, true),
            (&part[start + core.len()..], false),
        ] {
            if is_core {
                words.push(SentenceWord::Typed(text));
            } else if !text.is_empty() {
                words.push(SentenceWord::Fixed(text));
            }
        }
    }
    words
}

impl Score {
    fn add(&mut self, result: &str, wanted: &str) {
        let clean = |text: &str| -> Vec<char> {
            let ignored = |c: &char| !c.is_whitespace() && *c != '\u{200B}' && *c != ',';
            khmer::normalize(text).chars().filter(ignored).collect()
        };
        let (result_chars, wanted_chars) = (clean(result), clean(wanted));
        self.errors += distance(&result_chars, &wanted_chars);
        self.characters += wanted_chars.len();
        self.exact += usize::from(result_chars == wanted_chars);

        let (got, want) = (latin_letters(result), latin_letters(wanted));
        let kept: usize = want
            .iter()
            .map(|(letter, count)| (*count).min(got.get(letter).copied().unwrap_or(0)))
            .sum();
        self.english += want.values().sum::<usize>();
        self.english_kept += kept;
        self.wrongly_kept += got.values().sum::<usize>() - kept;
    }

    #[expect(clippy::cast_precision_loss, reason = "only for display")]
    fn print(&self, name: &str, messages: usize, seconds: f64) {
        let percent = |part: usize, whole: usize| part as f64 / whole.max(1) as f64 * 100.0;
        println!(
            "{name}: {:.1}% wrong characters, {:.1}% of messages exact, \
             {:.1}% of English letters kept, {:.2}% of characters wrongly left in Latin ({:.1} ms each)",
            percent(self.errors, self.characters),
            percent(self.exact, messages),
            percent(self.english_kept, self.english),
            percent(self.wrongly_kept, self.characters),
            seconds * 1000.0 / messages.max(1) as f64
        );
    }
}

fn latin_letters(text: &str) -> HashMap<char, usize> {
    let mut letters = HashMap::new();
    for c in text.chars().filter(char::is_ascii_alphabetic) {
        *letters.entry(c).or_default() += 1;
    }
    letters
}

fn distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let replaced = diagonal + usize::from(x != y);
            diagonal = row[j + 1];
            row[j + 1] = replaced.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[b.len()]
}
