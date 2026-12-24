use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::Path,
};

use serde::Deserialize;

use crate::{LoadError, Problem, khmer};

const WORDS_FILE: &str = "words.tsv";
const SPELLINGS_FILE: &str = "spellings.tsv";
const RULES_FILE: &str = "rules.tsv";
const PAIRS_FILE: &str = "pairs.tsv";
const ENGLISH_FILE: &str = "english.txt";
const SOURCES_FILE: &str = "sources.toml";

/// The longest letter group a [`SpellingRule`] may contain.
pub const MAX_RULE_LETTERS: usize = 4;

/// Whether native Khmer speakers have checked an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Unverified,
    Verified,
}

impl Status {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "unverified" => Some(Self::Unverified),
            "verified" => Some(Self::Verified),
            _ => None,
        }
    }
}

/// How a Romanized spelling relates to its word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellingKind {
    /// Spells out the sound of the word.
    Variant,
    /// A chat abbreviation.
    Shortcut,
    /// Worked out from other spellings. No person has checked it.
    Guess,
}

impl SpellingKind {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "variant" => Some(Self::Variant),
            "shortcut" => Some(Self::Shortcut),
            "guess" => Some(Self::Guess),
            _ => None,
        }
    }
}

/// A Khmer word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub khmer: String,
    /// How often the word occurs in its source, or `None` when unknown.
    pub frequency: Option<u64>,
    pub source: String,
    pub status: Status,
}

/// A Romanized spelling of a Khmer word. One spelling may have several words,
/// and one word several spellings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spelling {
    pub latin: String,
    pub khmer: String,
    pub kind: SpellingKind,
    pub source: String,
    pub status: Status,
}

/// Letter groups that people use for each other when they spell the same word.
#[derive(Debug, Clone, PartialEq)]
pub struct SpellingRule {
    /// What the user types. Empty when letters are left out.
    pub typed: String,
    /// What the known spelling has instead. Empty when letters are added.
    pub known: String,
    /// How unusual the difference is. Always above 0; higher is rarer.
    pub cost: f32,
    pub source: String,
    pub status: Status,
}

/// How often one word directly follows another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordPair {
    /// `None` when the second word starts a sentence.
    pub first: Option<String>,
    pub second: String,
    pub count: u64,
    pub source: String,
}

/// The contents of the dictionary files.
#[derive(Debug, Clone, Copy)]
pub struct DictionaryFiles<'a> {
    pub words: &'a str,
    pub spellings: &'a str,
    pub rules: &'a str,
    pub pairs: &'a str,
    pub english: &'a str,
    pub sources: &'a str,
}

/// Where entries came from and under which terms they may be used.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub name: String,
    pub license: String,
    pub version: String,
    pub url: Option<String>,
}

/// A checked set of words, spellings and everything needed to rank them.
#[derive(Debug, Clone, PartialEq)]
pub struct Dictionary {
    words: Vec<Word>,
    spellings: Vec<Spelling>,
    rules: Vec<SpellingRule>,
    pairs: Vec<WordPair>,
    english: HashSet<String>,
    sources: BTreeMap<String, Source>,
}

impl Dictionary {
    /// Loads the files described in `data/dictionary/README.md` from a folder.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be read, or with every mistake found.
    pub fn load(folder: &Path) -> Result<Self, LoadError> {
        let read = |name: &str| {
            let path = folder.join(name);
            fs::read_to_string(&path).map_err(|source| LoadError::Io { path, source })
        };
        Self::parse(DictionaryFiles {
            words: &read(WORDS_FILE)?,
            spellings: &read(SPELLINGS_FILE)?,
            rules: &read(RULES_FILE)?,
            pairs: &read(PAIRS_FILE)?,
            english: &read(ENGLISH_FILE)?,
            sources: &read(SOURCES_FILE)?,
        })
    }

    /// Like [`Dictionary::load`], from the contents of the files.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError::Invalid`] with every mistake found.
    pub fn parse(files: DictionaryFiles<'_>) -> Result<Self, LoadError> {
        let mut problems = Vec::new();
        let sources = parse_sources(files.sources, &mut problems);
        let words = parse_words(files.words, &sources, &mut problems);
        let known: HashSet<&str> = words.iter().map(|word| word.khmer.as_str()).collect();
        let spellings = parse_spellings(files.spellings, &known, &sources, &mut problems);
        let rules = parse_rules(files.rules, &sources, &mut problems);
        let pairs = parse_pairs(files.pairs, &known, &sources, &mut problems);
        let english = parse_english(files.english, &mut problems);
        if problems.is_empty() {
            Ok(Self {
                words,
                spellings,
                rules,
                pairs,
                english,
                sources,
            })
        } else {
            Err(LoadError::Invalid(problems))
        }
    }

    #[must_use]
    pub fn words(&self) -> &[Word] {
        &self.words
    }

    #[must_use]
    pub fn spellings(&self) -> &[Spelling] {
        &self.spellings
    }

    #[must_use]
    pub fn rules(&self) -> &[SpellingRule] {
        &self.rules
    }

    #[must_use]
    pub fn pairs(&self) -> &[WordPair] {
        &self.pairs
    }

    /// English words, in lower case.
    #[must_use]
    pub fn english(&self) -> &HashSet<String> {
        &self.english
    }

    /// Sources by the identifier used in the `source` column.
    #[must_use]
    pub fn sources(&self) -> &BTreeMap<String, Source> {
        &self.sources
    }
}

fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{FEFF}').unwrap_or(text)
}

fn parse_sources(text: &str, problems: &mut Vec<Problem>) -> BTreeMap<String, Source> {
    let mut report = |message: String| {
        problems.push(Problem {
            file: SOURCES_FILE,
            line: None,
            message,
        });
    };
    let sources: BTreeMap<String, Source> = match toml::from_str(strip_bom(text)) {
        Ok(sources) => sources,
        Err(error) => {
            report(error.to_string());
            return BTreeMap::new();
        }
    };
    for (id, source) in &sources {
        for (field, value) in [
            ("name", &source.name),
            ("license", &source.license),
            ("version", &source.version),
        ] {
            if value.trim().is_empty() {
                report(format!("source \"{id}\" has an empty {field}"));
            }
        }
    }
    sources
}

fn parse_words(
    text: &str,
    sources: &BTreeMap<String, Source>,
    problems: &mut Vec<Problem>,
) -> Vec<Word> {
    let mut words = Vec::new();
    let mut seen = HashSet::new();
    let columns = ["khmer", "frequency", "source", "status"];
    read_table(WORDS_FILE, text, columns, problems, |row| {
        let [khmer, frequency, source, status] = row;
        let mut messages = Vec::new();
        check_khmer(khmer, &mut messages);
        check_source(source, sources, &mut messages);
        if !seen.insert(khmer.to_owned()) {
            messages.push(format!("\"{khmer}\" is listed twice"));
        }
        let parsed_frequency = if frequency.is_empty() {
            None
        } else {
            let number = frequency.parse().ok();
            if number.is_none() {
                messages.push(format!(
                    "frequency \"{frequency}\" must be a whole number or empty"
                ));
            }
            number
        };
        let status = parse_status(status, &mut messages);
        if let (Some(status), true) = (status, messages.is_empty()) {
            words.push(Word {
                khmer: khmer.to_owned(),
                frequency: parsed_frequency,
                source: source.to_owned(),
                status,
            });
        }
        messages
    });
    words
}

fn parse_spellings(
    text: &str,
    known_words: &HashSet<&str>,
    sources: &BTreeMap<String, Source>,
    problems: &mut Vec<Problem>,
) -> Vec<Spelling> {
    let mut spellings = Vec::new();
    let mut seen = HashSet::new();
    let columns = ["latin", "khmer", "kind", "source", "status"];
    read_table(SPELLINGS_FILE, text, columns, problems, |row| {
        let [latin, khmer, kind, source, status] = row;
        let mut messages = Vec::new();
        if latin.is_empty() || !is_a_to_z(latin) {
            messages.push(format!("\"{latin}\" must use only the letters a to z"));
        }
        if !known_words.contains(khmer) {
            messages.push(format!("\"{khmer}\" has no valid entry in {WORDS_FILE}"));
        }
        check_source(source, sources, &mut messages);
        if !seen.insert((latin.to_owned(), khmer.to_owned())) {
            messages.push(format!("\"{latin}\" for \"{khmer}\" is listed twice"));
        }
        let parsed_kind = SpellingKind::parse(kind);
        if parsed_kind.is_none() {
            messages.push(format!(
                "kind \"{kind}\" must be variant, shortcut or guess"
            ));
        }
        let status = parse_status(status, &mut messages);
        if let (Some(kind), Some(status), true) = (parsed_kind, status, messages.is_empty()) {
            spellings.push(Spelling {
                latin: latin.to_owned(),
                khmer: khmer.to_owned(),
                kind,
                source: source.to_owned(),
                status,
            });
        }
        messages
    });
    spellings
}

fn parse_rules(
    text: &str,
    sources: &BTreeMap<String, Source>,
    problems: &mut Vec<Problem>,
) -> Vec<SpellingRule> {
    let mut rules = Vec::new();
    let mut seen = HashSet::new();
    let columns = ["typed", "known", "cost", "source", "status"];
    read_table(RULES_FILE, text, columns, problems, |row| {
        let [typed, known, cost, source, status] = row;
        let mut messages = Vec::new();
        for letters in [typed, known] {
            if letters.len() > MAX_RULE_LETTERS || !is_a_to_z(letters) {
                messages.push(format!(
                    "\"{letters}\" must be at most {MAX_RULE_LETTERS} letters from a to z"
                ));
            }
        }
        if typed == known {
            messages.push("typed and known must differ".to_owned());
        }
        check_source(source, sources, &mut messages);
        if !seen.insert((typed.to_owned(), known.to_owned())) {
            messages.push(format!("\"{typed}\" for \"{known}\" is listed twice"));
        }
        let parsed_cost = cost
            .parse::<f32>()
            .ok()
            .filter(|cost| cost.is_finite() && *cost > 0.0);
        if parsed_cost.is_none() {
            messages.push(format!("cost \"{cost}\" must be a number above 0"));
        }
        let status = parse_status(status, &mut messages);
        if let (Some(cost), Some(status), true) = (parsed_cost, status, messages.is_empty()) {
            rules.push(SpellingRule {
                typed: typed.to_owned(),
                known: known.to_owned(),
                cost,
                source: source.to_owned(),
                status,
            });
        }
        messages
    });
    rules
}

fn parse_pairs(
    text: &str,
    known_words: &HashSet<&str>,
    sources: &BTreeMap<String, Source>,
    problems: &mut Vec<Problem>,
) -> Vec<WordPair> {
    let mut pairs = Vec::new();
    let mut seen = HashSet::new();
    let columns = ["first", "second", "count", "source"];
    read_table(PAIRS_FILE, text, columns, problems, |row| {
        let [first, second, count, source] = row;
        let mut messages = Vec::new();
        for word in [first, second] {
            let starts_sentence = word.is_empty() && !second.is_empty();
            if !starts_sentence && !known_words.contains(word) {
                messages.push(format!("\"{word}\" has no valid entry in {WORDS_FILE}"));
            }
        }
        check_source(source, sources, &mut messages);
        if !seen.insert((first.to_owned(), second.to_owned())) {
            messages.push(format!("\"{first}\" before \"{second}\" is listed twice"));
        }
        let parsed_count = count.parse::<u64>().ok().filter(|count| *count > 0);
        if parsed_count.is_none() {
            messages.push(format!("count \"{count}\" must be a whole number above 0"));
        }
        if let (Some(count), true) = (parsed_count, messages.is_empty()) {
            pairs.push(WordPair {
                first: (!first.is_empty()).then(|| first.to_owned()),
                second: second.to_owned(),
                count,
                source: source.to_owned(),
            });
        }
        messages
    });
    pairs
}

/// Reads one word per line, skipping empty lines and lines starting with `#`.
fn parse_english(text: &str, problems: &mut Vec<Problem>) -> HashSet<String> {
    let mut words = HashSet::new();
    for (index, line) in strip_bom(text).lines().enumerate() {
        let word = line.trim_end();
        if word.is_empty() || word.starts_with('#') {
            continue;
        }
        if is_a_to_z(word) {
            words.insert(word.to_owned());
        } else {
            problems.push(Problem {
                file: ENGLISH_FILE,
                line: Some(index + 1),
                message: format!("\"{word}\" must use only the letters a to z"),
            });
        }
    }
    words
}

fn is_a_to_z(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_lowercase())
}

/// Reads tab-separated rows below a header line. Empty lines and lines starting
/// with `#` are skipped. `handle_row` returns the mistakes found in a row.
fn read_table<const N: usize>(
    file: &'static str,
    text: &str,
    columns: [&str; N],
    problems: &mut Vec<Problem>,
    mut handle_row: impl FnMut([&str; N]) -> Vec<String>,
) {
    let mut report = |line: Option<usize>, message: String| {
        problems.push(Problem {
            file,
            line,
            message,
        });
    };
    let mut lines = strip_bom(text)
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .filter(|(_, line)| !line.trim().is_empty() && !line.starts_with('#'));

    let expected = format!("the header must be: {}", columns.join(" <tab> "));
    match lines.next() {
        Some((_, header)) if header.split('\t').eq(columns) => {}
        Some((number, _)) => return report(Some(number), expected),
        None => return report(None, expected),
    }
    for (number, line) in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        match <[&str; N]>::try_from(cells) {
            Ok(row) => {
                for message in handle_row(row) {
                    report(Some(number), message);
                }
            }
            Err(cells) => report(
                Some(number),
                format!(
                    "expected {N} columns separated by tabs, found {}",
                    cells.len()
                ),
            ),
        }
    }
}

fn check_khmer(text: &str, messages: &mut Vec<String>) {
    match khmer::check_word(text) {
        Ok(()) => {}
        Err(khmer::WordError::NotNormalized) => messages.push(format!(
            "\"{text}\" is not in normalized form, use \"{}\"",
            khmer::normalize(text)
        )),
        Err(error) => messages.push(format!("\"{text}\": {error}")),
    }
}

fn check_source(id: &str, sources: &BTreeMap<String, Source>, messages: &mut Vec<String>) {
    if !sources.contains_key(id) {
        messages.push(format!("source \"{id}\" is not listed in {SOURCES_FILE}"));
    }
}

fn parse_status(value: &str, messages: &mut Vec<String>) -> Option<Status> {
    let status = Status::parse(value);
    if status.is_none() {
        messages.push(format!("status \"{value}\" must be unverified or verified"));
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: &str = "[test]\nname = \"Test\"\nlicense = \"CC0-1.0\"\nversion = \"1\"\n";
    const WORDS: &str = "khmer\tfrequency\tsource\tstatus\nទៅ\t12\ttest\tverified\n";
    const SPELLINGS: &str = "latin\tkhmer\tkind\tsource\tstatus\n";

    const RULES: &str = "typed\tknown\tcost\tsource\tstatus\n";

    const PAIRS: &str = "first\tsecond\tcount\tsource\n";

    fn parse(words: &str, spellings: &str, sources: &str) -> Result<Dictionary, LoadError> {
        Dictionary::parse(DictionaryFiles {
            words,
            spellings,
            rules: RULES,
            pairs: PAIRS,
            english: "",
            sources,
        })
    }

    fn problems(words: &str, spellings: &str, sources: &str) -> Vec<String> {
        match parse(words, spellings, sources) {
            Err(LoadError::Invalid(problems)) => problems.iter().map(Problem::to_string).collect(),
            other => panic!("expected problems, got {other:?}"),
        }
    }

    #[test]
    fn reads_all_fields() {
        let spellings = format!("{SPELLINGS}tv\tទៅ\tshortcut\ttest\tunverified\n");
        let dictionary = parse(WORDS, &spellings, SOURCES).unwrap();
        assert_eq!(
            dictionary.words(),
            [Word {
                khmer: "ទៅ".into(),
                frequency: Some(12),
                source: "test".into(),
                status: Status::Verified,
            }]
        );
        assert_eq!(
            dictionary.spellings(),
            [Spelling {
                latin: "tv".into(),
                khmer: "ទៅ".into(),
                kind: SpellingKind::Shortcut,
                source: "test".into(),
                status: Status::Unverified,
            }]
        );
        assert_eq!(dictionary.sources()["test"].license, "CC0-1.0");
    }

    #[test]
    fn accepts_windows_files_comments_and_unknown_frequency() {
        let words =
            "\u{FEFF}# note\r\n\r\nkhmer\tfrequency\tsource\tstatus\r\nទៅ\t\ttest\tverified\r\n";
        let dictionary = parse(words, SPELLINGS, SOURCES).unwrap();
        assert_eq!(dictionary.words()[0].frequency, None);
        assert_eq!(dictionary.words()[0].status, Status::Verified);
    }

    #[test]
    fn one_spelling_may_have_several_words() {
        let words = format!("{WORDS}ដើរ\t\ttest\tverified\nដែរ\t\ttest\tverified\n");
        let spellings = format!(
            "{SPELLINGS}der\tដើរ\tvariant\ttest\tverified\nder\tដែរ\tvariant\ttest\tverified\n"
        );
        let dictionary = parse(&words, &spellings, SOURCES).unwrap();
        assert_eq!(dictionary.spellings().len(), 2);
    }

    #[test]
    fn reports_every_mistake_with_its_line() {
        let words = format!("{WORDS}ទៅ\tmany\tnowhere\tmaybe\nabc\t\ttest\tverified\nទៅ\n");
        assert_eq!(
            problems(&words, SPELLINGS, SOURCES),
            [
                "words.tsv:3: source \"nowhere\" is not listed in sources.toml",
                "words.tsv:3: \"ទៅ\" is listed twice",
                "words.tsv:3: frequency \"many\" must be a whole number or empty",
                "words.tsv:3: status \"maybe\" must be unverified or verified",
                "words.tsv:4: \"abc\": U+0061 is not allowed at character 1",
                "words.tsv:5: expected 4 columns separated by tabs, found 1",
            ]
        );
    }

    #[test]
    fn suggests_the_normalized_form() {
        let words =
            "khmer\tfrequency\tsource\tstatus\n\u{178E}\u{17D2}\u{178A}\t\ttest\tverified\n";
        let found = problems(words, SPELLINGS, SOURCES);
        assert!(
            found[0].ends_with("use \"\u{178E}\u{17D2}\u{178F}\""),
            "{found:?}"
        );
    }

    #[test]
    fn rejects_bad_spellings() {
        let spellings = format!(
            "{SPELLINGS}Tv\tទៅ\tshortcut\ttest\tverified\ntov\tដើរ\tvariant\ttest\tverified\ntov\tទៅ\tslang\ttest\tverified\ntov\tទៅ\tvariant\ttest\tverified\n"
        );
        assert_eq!(
            problems(WORDS, &spellings, SOURCES),
            [
                "spellings.tsv:2: \"Tv\" must use only the letters a to z",
                "spellings.tsv:3: \"ដើរ\" has no valid entry in words.tsv",
                "spellings.tsv:4: kind \"slang\" must be variant, shortcut or guess",
                "spellings.tsv:5: \"tov\" for \"ទៅ\" is listed twice",
            ]
        );
    }

    #[test]
    fn rejects_wrong_or_missing_headers() {
        assert!(problems("ទៅ\t1\ttest\tverified\n", SPELLINGS, SOURCES)[0].contains("header"));
        assert!(problems("", SPELLINGS, SOURCES)[0].contains("header"));
    }

    #[test]
    fn sources_need_a_license() {
        let missing = "[test]\nname = \"Test\"\nversion = \"1\"\n";
        assert!(problems(WORDS, SPELLINGS, missing)[0].contains("license"));
        let empty = SOURCES.replace("CC0-1.0", " ");
        assert_eq!(
            problems(WORDS, SPELLINGS, &empty),
            ["sources.toml: source \"test\" has an empty license"]
        );
    }

    #[test]
    fn reads_and_checks_rules() {
        let parse_rules = |rows: &str| {
            Dictionary::parse(DictionaryFiles {
                words: WORDS,
                spellings: SPELLINGS,
                rules: &format!("{RULES}{rows}"),
                pairs: PAIRS,
                english: "",
                sources: SOURCES,
            })
        };
        let dictionary = parse_rules("j\tch\t1.5\ttest\tunverified\n\th\t2\ttest\tverified\n");
        let dictionary = dictionary.unwrap();
        assert_eq!(dictionary.rules()[0].known, "ch");
        assert_eq!(dictionary.rules()[1].typed, "");

        let Err(LoadError::Invalid(problems)) =
            parse_rules("a\ta\t0\ttest\tverified\nJ\tabcde\t1\ttest\tverified\n")
        else {
            panic!("expected problems");
        };
        let messages: Vec<String> = problems.iter().map(Problem::to_string).collect();
        assert_eq!(
            messages,
            [
                "rules.tsv:2: typed and known must differ",
                "rules.tsv:2: cost \"0\" must be a number above 0",
                "rules.tsv:3: \"J\" must be at most 4 letters from a to z",
                "rules.tsv:3: \"abcde\" must be at most 4 letters from a to z",
            ]
        );
    }

    #[test]
    fn reads_and_checks_pairs_and_english_words() {
        let parse = |rows: &str, english: &str| {
            Dictionary::parse(DictionaryFiles {
                words: WORDS,
                spellings: SPELLINGS,
                rules: RULES,
                pairs: &format!("{PAIRS}{rows}"),
                english,
                sources: SOURCES,
            })
        };
        let dictionary = parse("\tទៅ\t3\ttest\nទៅ\tទៅ\t1\ttest\n", "# note\ngame\n").unwrap();
        assert_eq!(dictionary.pairs()[0].first, None);
        assert_eq!(dictionary.pairs()[1].first.as_deref(), Some("ទៅ"));
        assert!(dictionary.english().contains("game"));

        let Err(LoadError::Invalid(problems)) =
            parse("ទៅ\t\t1\ttest\nទៅ\tដើរ\t0\ttest\n", "Game\n")
        else {
            panic!("expected problems");
        };
        let messages: Vec<String> = problems.iter().map(Problem::to_string).collect();
        assert_eq!(
            messages,
            [
                "pairs.tsv:2: \"\" has no valid entry in words.tsv",
                "pairs.tsv:3: \"ដើរ\" has no valid entry in words.tsv",
                "pairs.tsv:3: count \"0\" must be a whole number above 0",
                "english.txt:1: \"Game\" must use only the letters a to z",
            ]
        );
    }

    #[test]
    fn missing_files_are_reported() {
        let error = Dictionary::load(Path::new("does-not-exist")).unwrap_err();
        assert!(matches!(error, LoadError::Io { .. }));
        assert!(error.to_string().contains(WORDS_FILE));
    }
}
