//! Builds `data/dictionary` from openly licensed sources.
//!
//! ```text
//! cargo run --release -p niyeay-dictionary --example build_dictionary -- SOURCES OWN OUTPUT [GUESSES]
//! ```
//!
//! SOURCES is a folder with these files:
//!
//! - `counts.json`: `lm/wordfull_nowiki_p25.json.gz`, unpacked, from
//!   <https://huggingface.co/samdei/samdei-type-mini>
//! - `icu.txt`: `khmerdict.txt` from <https://github.com/unicode-org/icu>
//! - `spellings.txt`: `khmer_text_transliteration/data/raw/eng_khm_data.txt` from
//!   <https://github.com/Chhunneng/khmer-text-transliteration>
//! - `chat.jsonl` and `places.jsonl`: `lexicons/chat_lexicon.jsonl` and
//!   `lexicons/places.jsonl` from
//!   <https://huggingface.co/datasets/samdei/samdei-type-resources>
//!
//! A Khmer word is only used if `counts.json` or `icu.txt` contains it, or if it
//! is a place in `places.jsonl`. The other files only say how words are typed.
//!
//! OWN is `data/dictionary`: entries with the source `niyeay` are kept from it.
//! GUESSES is the output of `scripts/guess_spellings.py`, made from an earlier
//! OUTPUT. Only words without a real spelling are taken from it. ADR 13
//! explains the choices.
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
/// The source of entries that were written for this project.
const OWN_SOURCE: &str = "niyeay";

/// Chat spellings that are left out. `phone` is a translation, and `pp` for
/// Phnom Penh also catches `app`, because typing is forgiving.
const SKIPPED_CHAT: [&str; 2] = ["phone", "pp"];

type Spellings = BTreeMap<String, BTreeSet<String>>;

/// Word counts of a large amount of Khmer text.
#[derive(Deserialize)]
struct Counts {
    unigrams: BTreeMap<String, u64>,
    bigrams: Vec<(String, String, u64)>,
}

#[derive(Deserialize)]
struct ChatSpelling {
    khmer: String,
    latin: String,
    is_abbreviation: bool,
}

#[derive(Deserialize)]
struct Place {
    khmer: String,
    latin_variants: Vec<String>,
}

/// The words and spellings chosen so far.
#[derive(Default)]
struct Entries {
    /// Khmer word and its source.
    words: BTreeMap<String, String>,
    /// Khmer word and spelling, with the kind and source.
    spellings: BTreeMap<(String, String), (&'static str, String)>,
}

impl Entries {
    /// Adds a spelling. An earlier entry for the same pair stays.
    fn spell(&mut self, word: &str, latin: &str, kind: &'static str, source: &str) {
        self.spellings
            .entry((word.to_owned(), latin.to_owned()))
            .or_insert_with(|| (kind, source.to_owned()));
    }

    fn word(&mut self, word: &str, source: &str) {
        self.words
            .entry(word.to_owned())
            .or_insert_with(|| source.to_owned());
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let ([sources, own, output], guesses) = (match arguments.as_slice() {
        [required @ .., guesses] if required.len() == 3 => (required, Some(guesses)),
        required => (required, None),
    }) else {
        return Err("usage: build_dictionary SOURCES OWN OUTPUT [GUESSES]".into());
    };
    let read = |name: &str| fs::read_to_string(Path::new(sources).join(name));
    let counts: Counts = serde_json::from_str(&read("counts.json")?)?;
    let mut frequencies: HashMap<String, u64> = HashMap::new();
    for (word, count) in &counts.unigrams {
        *frequencies.entry(khmer::normalize(word)).or_default() += count;
    }
    let icu = read_word_list(&read("icu.txt")?);
    let open_source = |word: &str| {
        if frequencies.contains_key(word) {
            Some("samdei")
        } else {
            icu.contains(word).then_some("icu")
        }
    };

    // Own entries come first, because an earlier entry is not replaced.
    let own_folder = Path::new(own);
    let own = Dictionary::load(own_folder)?;
    let mut entries = Entries::default();
    for word in own.words().iter().filter(|word| word.source == OWN_SOURCE) {
        entries.word(&word.khmer, OWN_SOURCE);
    }
    for own in own.spellings().iter().filter(|s| s.source == OWN_SOURCE) {
        let kind = match own.kind {
            SpellingKind::Variant => "variant",
            SpellingKind::Shortcut => "shortcut",
            SpellingKind::Guess => "guess",
        };
        entries.spell(&own.khmer, &own.latin, kind, OWN_SOURCE);
    }
    for line in read("places.jsonl")?.lines() {
        let place: Place = serde_json::from_str(line)?;
        let word = khmer::normalize(&place.khmer);
        if khmer::check_word(&word).is_err() {
            continue;
        }
        entries.word(&word, "samdei-lexicons");
        for latin in place.latin_variants.iter().filter_map(|l| usable_latin(l)) {
            // Without abbreviations, for the same reason as `SKIPPED_CHAT`.
            if latin.contains(['a', 'e', 'i', 'o', 'u']) {
                entries.spell(&word, &latin, "variant", "samdei-lexicons");
            }
        }
    }
    for line in read("chat.jsonl")?.lines() {
        let chat: ChatSpelling = serde_json::from_str(line)?;
        let word = khmer::normalize(&chat.khmer);
        let (Some(source), Some(latin)) = (open_source(&word), usable_latin(&chat.latin)) else {
            continue;
        };
        if SKIPPED_CHAT.contains(&latin.as_str()) {
            continue;
        }
        let kind = if chat.is_abbreviation {
            "shortcut"
        } else {
            "variant"
        };
        entries.word(&word, source);
        entries.spell(&word, &latin, kind, "samdei-lexicons");
    }
    let (mut spellings, skipped) = read_pairs(&read("spellings.txt")?);
    let all = spellings.len();
    spellings.retain(|word, _| open_source(word).is_some());
    println!(
        "{} of {all} spelled words are in the open lists; skipped {skipped} unusable rows",
        spellings.len()
    );
    for (word, latin_spellings) in &spellings {
        entries.word(word, open_source(word).unwrap_or_default());
        for latin in latin_spellings {
            entries.spell(word, latin, "variant", "chhunneng");
        }
    }
    if let Some(guesses) = guesses {
        let spelled: HashSet<String> = entries.words.keys().cloned().collect();
        for (word, latin_spellings) in read_guesses(&fs::read_to_string(guesses)?, &spelled) {
            let Some(source) = open_source(&word) else {
                continue;
            };
            entries.word(&word, source);
            for latin in latin_spellings {
                entries.spell(&word, &latin, "guess", "chhunneng");
            }
        }
    }

    let mut words_file = String::from("khmer\tfrequency\tsource\tstatus\n");
    for (word, source) in &entries.words {
        let frequency = frequencies.get(word).map(u64::to_string);
        let frequency = frequency.unwrap_or_default();
        writeln!(words_file, "{word}\t{frequency}\t{source}\tunverified")?;
    }
    let mut spellings_file = String::from("latin\tkhmer\tkind\tsource\tstatus\n");
    for ((word, latin), (kind, source)) in &entries.spellings {
        writeln!(
            spellings_file,
            "{latin}\t{word}\t{kind}\t{source}\tunverified"
        )?;
    }
    let mut rules_file = String::from("typed\tknown\tcost\tsource\tstatus\n");
    for ((typed, known), cost) in &learn_rules(&spellings) {
        writeln!(
            rules_file,
            "{typed}\t{known}\t{cost:.2}\tchhunneng\tunverified"
        )?;
    }
    let english = fs::read_to_string(own_folder.join("english.txt"))?;
    let known: HashSet<String> = entries.words.into_keys().collect();

    let folder = Path::new(output);
    fs::create_dir_all(folder)?;
    fs::write(folder.join("words.tsv"), words_file)?;
    fs::write(folder.join("spellings.tsv"), spellings_file)?;
    fs::write(folder.join("rules.tsv"), rules_file)?;
    let pairs = pairs_file(&counts.bigrams, &known)?;
    fs::write(folder.join("pairs.tsv"), pairs)?;
    let english = add_english(english.replace("\r\n", "\n"), &counts.unigrams)?;
    fs::write(folder.join("english.txt"), english)?;
    fs::write(folder.join("sources.toml"), SOURCES)?;

    let dictionary = Dictionary::load(folder)?;
    println!(
        "{} words, {} spellings, {} rules, {} pairs",
        dictionary.words().len(),
        dictionary.spellings().len(),
        dictionary.rules().len(),
        dictionary.pairs().len()
    );
    Ok(())
}

const SOURCES: &str = r#"# Every "source" value in the other files must be listed here. The full notices
# are in THIRD_PARTY_NOTICES.md.

[niyeay]
name = "Niyeay contributors"
license = "Apache-2.0"
version = "2026-12-23"

[samdei]
name = "Samdei Type word language model: words and how often they occur"
license = "Apache-2.0"
version = "v4.0"
url = "https://huggingface.co/samdei/samdei-type-mini"

[samdei-lexicons]
name = "Samdei Type Resources: chat spellings and place names"
license = "CC0-1.0"
version = "downloaded 2026-12-24"
url = "https://huggingface.co/datasets/samdei/samdei-type-resources"

[icu]
name = "ICU Khmer dictionary, khmerdict.txt"
license = "Unicode-3.0"
version = "downloaded 2026-12-24"
url = "https://github.com/unicode-org/icu"

[chhunneng]
name = "Khmer Text Transliteration by Chrea Chanchhunneng: Latin spellings, and rules and guesses learned from them"
license = "MIT"
version = "downloaded 2026-12-23"
url = "https://github.com/Chhunneng/khmer-text-transliteration"
"#;

/// Reads a list with one Khmer word per line and `#` comments.
fn read_word_list(text: &str) -> HashSet<String> {
    text.lines()
        .map(|line| line.trim_start_matches('\u{feff}').trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| khmer::normalize(line.split('\t').next().unwrap_or(line)))
        .filter(|word| khmer::check_word(word).is_ok())
        .collect()
}

/// A spelling as people type it, or `None` if it has other letters than `a` to `z`.
///
/// Some spellings separate the syllables, as in `ov puk` or `s'at`. People type
/// them without that.
fn usable_latin(latin: &str) -> Option<String> {
    let latin = latin.trim().replace([' ', '-', '\'', '’', '.'], "");
    let is_usable = !latin.is_empty() && latin.bytes().all(|b| b.is_ascii_lowercase());
    is_usable.then_some(latin)
}

/// Reads `khmer: latin` lines. Returns the usable ones and how many were not.
/// Spellings with a capital letter are English names, such as `Syria`, and are
/// left out.
fn read_pairs(text: &str) -> (Spellings, usize) {
    let mut spellings = Spellings::new();
    let mut skipped = 0;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let usable = line.split_once(':').and_then(|(word, latin)| {
            let word = khmer::normalize(word.trim());
            let latin = usable_latin(latin)?;
            khmer::check_word(&word).is_ok().then_some((word, latin))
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

/// Adds English words that are common in the counted Khmer text.
fn add_english(
    mut file: String,
    unigrams: &BTreeMap<String, u64>,
) -> Result<String, std::fmt::Error> {
    let known: HashSet<String> = file.lines().map(str::to_owned).collect();
    let common: BTreeSet<String> = unigrams
        .iter()
        .filter(|(word, count)| **count >= MIN_ENGLISH_COUNT && word.len() > 1)
        .filter(|(word, _)| word.bytes().all(|b| b.is_ascii_alphabetic()))
        .map(|(word, _)| word.to_ascii_lowercase())
        .filter(|word| !known.contains(word))
        .collect();
    if !common.is_empty() {
        writeln!(file, "# Common in the Khmer text counted by Samdei Type")?;
        for word in common {
            writeln!(file, "{word}")?;
        }
    }
    Ok(file)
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
