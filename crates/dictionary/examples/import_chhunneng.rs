//! Imports the Chhunneng word list for local development.
//!
//! The origin of that list is not settled, so its output must not be published:
//! write it to `data/local/`, which Git ignores.
//!
//! ```text
//! cargo run -p niyeay-dictionary --example import_chhunneng -- SPELLINGS COUNTS OWN OUTPUT [GUESSES]
//! ```
//!
//! - SPELLINGS: `khmer_text_transliteration/data/raw/eng_khm_data.txt` from
//!   <https://github.com/Chhunneng/khmer-text-transliteration>
//! - COUNTS: `lm/wordfull_nowiki_p25.json.gz`, unpacked, from
//!   <https://huggingface.co/samdei/samdei-type-mini>
//! - OWN: `data/dictionary`. Its words and spellings are added, so words that
//!   the project collects also work with the imported list. English words that
//!   are common in the counted Khmer text are added to its `english.txt`.
//! - GUESSES: the output of `scripts/guess_spellings.py`, made from an earlier
//!   OUTPUT. Only words without a real spelling are taken from it.
//!
//! It also learns `rules.tsv`: where two spellings of one word differ, the
//! differing letters are counted as interchangeable. No rule is written by hand.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    env,
    error::Error,
    fmt::Write as _,
    fs,
    path::Path,
};

use niyeay_dictionary::{Dictionary, MAX_RULE_LETTERS, SpellingKind, khmer};
use serde::Deserialize;

/// Differences seen fewer times than this are treated as chance.
const MIN_RULE_COUNT: u32 = 5;
/// English words seen fewer times than this in Khmer text are not added.
const MIN_ENGLISH_COUNT: u64 = 50;
/// Marks the start of a sentence in the counts.
const SENTENCE_START: &str = "<s>";

type Spellings = BTreeMap<String, BTreeSet<String>>;

/// Word counts of a large amount of Khmer text.
#[derive(Deserialize)]
struct Counts {
    unigrams: BTreeMap<String, u64>,
    bigrams: Vec<(String, String, u64)>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let ([pairs, counts, own, output], guesses) = (match arguments.as_slice() {
        [required @ .., guesses] if required.len() == 4 => (required, Some(guesses)),
        required => (required, None),
    }) else {
        return Err("usage: import_chhunneng SPELLINGS COUNTS OWN OUTPUT [GUESSES]".into());
    };
    let (spellings, skipped) = read_pairs(&fs::read_to_string(pairs)?);
    let counts: Counts = serde_json::from_str(&fs::read_to_string(counts)?)?;
    let mut frequencies: HashMap<String, u64> = HashMap::new();
    for (word, count) in &counts.unigrams {
        *frequencies.entry(khmer::normalize(word)).or_default() += count;
    }
    let rules = learn_rules(&spellings);
    let own_folder = Path::new(own);
    let own = Dictionary::load(own_folder)?;

    let mut words_file = String::from("khmer\tfrequency\tsource\tstatus\n");
    let mut spellings_file = String::from("latin\tkhmer\tkind\tsource\tstatus\n");
    for (word, latin_spellings) in &spellings {
        let frequency = frequencies.get(word).map(u64::to_string);
        let frequency = frequency.unwrap_or_default();
        writeln!(words_file, "{word}\t{frequency}\tchhunneng\tunverified")?;
        for latin in latin_spellings {
            writeln!(
                spellings_file,
                "{latin}\t{word}\tvariant\tchhunneng\tunverified"
            )?;
        }
    }
    let mut known: HashSet<String> = spellings.keys().cloned().collect();
    for word in own.words() {
        if known.insert(word.khmer.clone()) {
            let (khmer, source) = (&word.khmer, &word.source);
            let frequency = frequencies.get(khmer).map(u64::to_string);
            let frequency = frequency.unwrap_or_default();
            writeln!(words_file, "{khmer}\t{frequency}\t{source}\tunverified")?;
        }
    }
    for own in own.spellings() {
        let (latin, khmer, source) = (&own.latin, &own.khmer, &own.source);
        let is_new = spellings.get(khmer).is_none_or(|all| !all.contains(latin));
        if is_new {
            let kind = match own.kind {
                SpellingKind::Variant => "variant",
                SpellingKind::Shortcut => "shortcut",
                SpellingKind::Guess => "guess",
            };
            writeln!(
                spellings_file,
                "{latin}\t{khmer}\t{kind}\t{source}\tunverified"
            )?;
        }
    }
    if let Some(guesses) = guesses {
        let guesses = read_guesses(&fs::read_to_string(guesses)?, &known);
        for (word, latin_spellings) in guesses {
            let frequency = frequencies.get(&word).map(u64::to_string);
            let frequency = frequency.unwrap_or_default();
            writeln!(words_file, "{word}\t{frequency}\tsamdei\tunverified")?;
            for latin in latin_spellings {
                writeln!(
                    spellings_file,
                    "{latin}\t{word}\tguess\tchhunneng\tunverified"
                )?;
            }
            known.insert(word);
        }
    }
    let mut rules_file = String::from("typed\tknown\tcost\tsource\tstatus\n");
    for ((typed, known), cost) in &rules {
        writeln!(
            rules_file,
            "{typed}\t{known}\t{cost:.2}\tchhunneng\tunverified"
        )?;
    }

    let mut english_file = fs::read_to_string(own_folder.join("english.txt"))?;
    for (word, count) in &counts.unigrams {
        if *count >= MIN_ENGLISH_COUNT
            && word.len() > 1
            && word.bytes().all(|b| b.is_ascii_alphabetic())
        {
            writeln!(english_file, "{}", word.to_ascii_lowercase())?;
        }
    }

    let folder = Path::new(output);
    fs::create_dir_all(folder)?;
    fs::write(folder.join("words.tsv"), words_file)?;
    fs::write(folder.join("spellings.tsv"), spellings_file)?;
    fs::write(folder.join("rules.tsv"), rules_file)?;
    fs::write(
        folder.join("pairs.tsv"),
        pairs_file(&counts.bigrams, &known)?,
    )?;
    fs::write(folder.join("english.txt"), english_file)?;
    let own_sources = fs::read_to_string(own_folder.join("sources.toml"))?;
    fs::write(
        folder.join("sources.toml"),
        format!("{SOURCES}\n{own_sources}"),
    )?;

    let dictionary = Dictionary::load(folder)?;
    println!(
        "{} words, {} spellings, {} rules, {} pairs; skipped {skipped} unusable rows",
        dictionary.words().len(),
        dictionary.spellings().len(),
        dictionary.rules().len(),
        dictionary.pairs().len()
    );
    Ok(())
}

const SOURCES: &str = r#"# Local development only. Do not publish: the origin of this data is not settled.

[chhunneng]
name = "Khmer Text Transliteration by Chrea Chanchhunneng; word frequencies from Samdei Type"
license = "Stated as MIT; words match the Chuon Nath data (LGPL-2.1); unconfirmed"
version = "downloaded 2026-12-23"
url = "https://github.com/Chhunneng/khmer-text-transliteration"

[samdei]
name = "Samdei Type word language model"
license = "Apache-2.0"
version = "v4.0"
url = "https://huggingface.co/samdei/samdei-type-mini"
"#;

/// Reads `khmer: latin` lines. Returns the usable ones and how many were not.
///
/// Some spellings separate the syllables, as in `ov puk` or `s'at`. People type
/// them without that. Spellings with a capital letter are English names, such as
/// `Syria`, and are left out.
fn read_pairs(text: &str) -> (Spellings, usize) {
    let mut spellings = Spellings::new();
    let mut skipped = 0;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let usable = line.split_once(':').and_then(|(word, latin)| {
            let word = khmer::normalize(word.trim());
            let latin = latin.trim().replace([' ', '-', '\'', '’'], "");
            let latin_ok = !latin.is_empty() && latin.bytes().all(|b| b.is_ascii_lowercase());
            (latin_ok && khmer::check_word(&word).is_ok()).then_some((word, latin))
        });
        match usable {
            Some((word, latin)) => {
                spellings.entry(word).or_default().insert(latin);
            }
            None => skipped += 1,
        }
    }
    (spellings, skipped)
}

/// Reads `latin <tab> khmer` rows after a heading. Leaves out words that are
/// already known and those that are not correct Khmer text.
fn read_guesses(text: &str, known: &HashSet<String>) -> Spellings {
    let mut guesses = Spellings::new();
    for (latin, word) in text.lines().skip(1).filter_map(|l| l.split_once('\t')) {
        let word = khmer::normalize(word);
        if !known.contains(&word) && khmer::check_word(&word).is_ok() {
            guesses.entry(word).or_default().insert(latin.to_owned());
        }
    }
    guesses
}

/// The pairs whose words are both in the word list.
fn pairs_file(
    bigrams: &[(String, String, u64)],
    words: &HashSet<String>,
) -> Result<String, std::fmt::Error> {
    let mut pairs: BTreeMap<(String, String), u64> = BTreeMap::new();
    for (first, second, count) in bigrams {
        let first = if first == SENTENCE_START {
            String::new()
        } else {
            khmer::normalize(first)
        };
        let second = khmer::normalize(second);
        let first_known = first.is_empty() || words.contains(&first);
        if first_known && words.contains(&second) {
            *pairs.entry((first, second)).or_default() += count;
        }
    }
    let mut file = String::from("first\tsecond\tcount\tsource\n");
    for ((first, second), count) in &pairs {
        writeln!(file, "{first}\t{second}\t{count}\tsamdei")?;
    }
    Ok(file)
}

/// Cost of each replacement: `-ln(times replaced / times the letters occur)`.
fn learn_rules(spellings: &Spellings) -> BTreeMap<(String, String), f64> {
    let mut replaced: BTreeMap<(String, String), u32> = BTreeMap::new();
    let mut occurs: HashMap<String, u32> = HashMap::new();
    for variants in spellings.values() {
        for typed in variants {
            for known in variants.iter().filter(|&known| known != typed) {
                let Some(differences) = differences(typed, known) else {
                    continue;
                };
                for start in 0..=typed.len() {
                    for length in 0..=MAX_RULE_LETTERS.min(typed.len() - start) {
                        let group = &typed[start..start + length];
                        *occurs.entry(group.to_owned()).or_default() += 1;
                    }
                }
                for difference in differences {
                    *replaced.entry(difference).or_default() += 1;
                }
            }
        }
    }
    replaced
        .into_iter()
        .filter(|((typed, known), count)| {
            *count >= MIN_RULE_COUNT && typed.len().max(known.len()) <= MAX_RULE_LETTERS
        })
        .map(|(rule, count)| {
            let probability = f64::from(count) / f64::from(occurs[&rule.0]);
            (rule, (-probability.ln()).max(0.05))
        })
        .collect()
}

/// The letter groups that differ between two spellings, or `None` when the
/// spellings are too different to be versions of each other.
fn differences(typed: &str, known: &str) -> Option<Vec<(String, String)>> {
    let (a, b) = (typed.as_bytes(), known.as_bytes());
    // distance[i][j]: edits needed between the ends a[i..] and b[j..]
    let mut distance = vec![vec![0_usize; b.len() + 1]; a.len() + 1];
    for i in (0..=a.len()).rev() {
        for j in (0..=b.len()).rev() {
            distance[i][j] = if i == a.len() {
                b.len() - j
            } else if j == b.len() {
                a.len() - i
            } else if a[i] == b[j] {
                distance[i + 1][j + 1]
            } else {
                1 + distance[i + 1][j + 1]
                    .min(distance[i + 1][j])
                    .min(distance[i][j + 1])
            };
        }
    }
    if distance[0][0] * 2 > a.len().max(b.len()) {
        return None;
    }

    let mut result = Vec::new();
    let (mut i, mut j) = (0, 0);
    let (mut from_i, mut from_j) = (0, 0);
    loop {
        let at_end = i == a.len() && j == b.len();
        let same = i < a.len() && j < b.len() && a[i] == b[j];
        if at_end || same {
            if (from_i, from_j) != (i, j) {
                result.push((typed[from_i..i].to_owned(), known[from_j..j].to_owned()));
            }
            if at_end {
                return Some(result);
            }
            i += 1;
            j += 1;
            (from_i, from_j) = (i, j);
        } else {
            let here = distance[i][j];
            if i < a.len() && j < b.len() && distance[i + 1][j + 1] + 1 == here {
                i += 1;
                j += 1;
            } else if i < a.len() && distance[i + 1][j] + 1 == here {
                i += 1;
            } else {
                j += 1;
            }
        }
    }
}
