//! Measures single-word accuracy and speed.
//!
//! ```text
//! cargo run --release -p niyeay-transliteration --example evaluate -- DICTIONARY TESTS
//! ```
//!
//! TESTS has one `typed <tab> khmer` pair per line. A typed word may be listed
//! with several Khmer words; any of them counts as correct.

use std::{
    collections::{BTreeMap, HashSet},
    env,
    error::Error,
    fs,
    path::Path,
    sync::Arc,
    time::Instant,
};

use niyeay_dictionary::{Dictionary, khmer};
use niyeay_transliteration::{Composition, Engine};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [dictionary, tests] = arguments.as_slice() else {
        return Err("usage: evaluate DICTIONARY TESTS".into());
    };
    let started = Instant::now();
    let dictionary = Dictionary::load(Path::new(dictionary))?;
    let engine = Arc::new(Engine::new(&dictionary));
    println!("loaded in {} ms", started.elapsed().as_millis());

    let mut tests_by_input: BTreeMap<String, HashSet<String>> = BTreeMap::new();
    for line in fs::read_to_string(tests)?.lines() {
        if let Some((typed, word)) = line.split_once('\t') {
            let words = tests_by_input.entry(typed.to_owned()).or_default();
            words.insert(khmer::normalize(word));
        }
    }

    let vocabulary: HashSet<&str> = dictionary
        .words()
        .iter()
        .map(|w| w.khmer.as_str())
        .collect();
    let (mut first, mut top_five, mut absent) = (0, 0, 0);
    let mut times = Vec::new();
    for (typed, words) in &tests_by_input {
        let mut composition = Composition::new(Arc::clone(&engine));
        for c in typed.chars() {
            let started = Instant::now();
            composition.push(c);
            let candidates = composition.candidates(5);
            times.push(started.elapsed());
            assert!(!candidates.is_empty());
        }
        let candidates = composition.candidates(5);
        let position = candidates.iter().position(|c| words.contains(&c.text));
        first += u32::from(position == Some(0));
        top_five += u32::from(position.is_some());
        absent += u32::from(!words.iter().any(|word| vocabulary.contains(word.as_str())));
        if env::var_os("SHOW_MISSES").is_some() && position != Some(0) {
            let shown: Vec<&str> = candidates.iter().map(|c| c.text.as_str()).collect();
            println!("{typed}: wanted {words:?}, got {shown:?}");
        }
    }
    let total = f64::from(u32::try_from(tests_by_input.len())?.max(1));
    println!(
        "{total} typed words: first {:.1}%, top five {:.1}%",
        f64::from(first) / total * 100.0,
        f64::from(top_five) / total * 100.0
    );
    println!("{absent} of them want a word that is not in the dictionary");
    times.sort();
    if let (Some(slowest), Some(typical)) = (times.last(), times.get(times.len() / 2)) {
        let p95 = times[times.len() * 95 / 100];
        println!("per letter: typical {typical:.1?}, 95% under {p95:.1?}, slowest {slowest:.1?}");
    }
    Ok(())
}
