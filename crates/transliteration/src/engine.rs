use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

use niyeay_dictionary::{Correction, Dictionary, OwnWord, Pick};

use crate::{
    Composition, SentenceReader,
    index::{Index, WordId},
    language::Context,
    search::{Layer, Tolerance},
    signs::is_digit,
    split::splits,
};

/// The longest Khmer word looked for before the caret, in characters.
const MAX_CONTEXT_LETTERS: usize = 30;

/// The cost of the first own word for exactly the typed letters. Far below any
/// other cost, so that the user always gets what they asked for.
const OWN_WORD_COST: f32 = -1000.0;
/// Added for each own word after the first. More than the words around it can
/// change, so that the order of the user stays.
const NEXT_OWN_WORD_COST: f32 = 100.0;

/// What people mean by some letters, as if they had picked it before. The
/// others are words that sound more alike but are hardly ever meant. A later
/// entry for the same letters comes first.
const USUAL_PICKS: &[(&str, &str)] = &[
    ("ok", "អូខេ"),
    ("ok", "ok"),
    ("hi", "hi"),
    ("yes", "yes"),
    ("no", "no"),
    ("lol", "lol"),
    ("bro", "bro"),
    ("sis", "sis"),
    ("bestie", "bestie"),
    ("babe", "babe"),
    ("sleng", "សំឡេង"),
    ("saleng", "សំឡេង"),
    ("somleg", "សំឡេង"),
    ("somlaeng", "សំឡេង"),
    ("slanh", "ស្រឡាញ់"),
    ("sbay", "សប្បាយ"),
    ("ak", "អរគុណ"),
    ("mex", "ម៉េច"),
    ("pg", "កំពុង"),
    ("bbros", "បងប្រុស"),
    ("stos", "សុំទោស"),
];

/// How strongly each signal counts. Costs are added up; the lowest total wins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weights {
    /// Preference for likely words.
    pub rarity: f32,
    /// How much the previous word counts against the word on its own, 0 to 1.
    pub context: f32,
    /// Cost of a differing vowel that no spelling rule explains.
    pub unknown_vowel: f32,
    /// The same for a consonant. People leave out or change vowels much more
    /// often.
    pub unknown_consonant: f32,
    /// Extra cost of a spelling that was only guessed.
    pub guess: f32,
    /// Extra cost of a word that is spelled differently, when the typed text
    /// is a known spelling of another word.
    pub not_exact: f32,
    /// Cost of suggesting a word before it is fully typed.
    pub unfinished: f32,
    /// Extra cost for every letter still to be typed.
    pub missing_letter: f32,
    /// Cost of reading the letters as one more word.
    pub missing_space: f32,
    /// Cost of a space that is inside a word, for each space.
    pub space_inside: f32,
    /// Cost of keeping a word from the English list as typed.
    pub english: f32,
    /// Cost of keeping any other word as typed.
    pub unknown_word: f32,
    /// Taken off when the word starts with a capital letter, and once more
    /// when it has several.
    pub capital: f32,
    /// How far a word that the user picked before is put ahead of all others,
    /// for each time.
    pub pick: f32,
    /// How much all these costs count next to the opinion of a
    /// [`SentenceReader`](crate::SentenceReader).
    pub own_opinion: f32,
    /// The same for the suggestions after the first.
    pub own_choice: f32,
    /// Cost of a word that only the reader found for the typed letters.
    pub unexpected: f32,
    /// Cost of a text from the reader that is not a known word.
    pub unknown_text: f32,
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            rarity: 0.6,
            context: 0.5,
            unknown_vowel: 3.0,
            unknown_consonant: 5.0,
            guess: 0.3,
            not_exact: 1.5,
            unfinished: 2.0,
            missing_letter: 0.7,
            missing_space: 6.0,
            space_inside: 1.0,
            english: 6.0,
            unknown_word: 13.0,
            capital: 2.5,
            // The word before usually changes a cost by about 1, so it can
            // still win against a single pick, but not against several.
            pick: 1.5,
            own_opinion: 0.3,
            own_choice: 0.6,
            unexpected: 6.0,
            unknown_text: 16.0,
        }
    }
}

/// How a candidate was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CandidateSource {
    /// The user added the word for exactly the typed text.
    OwnWord,
    /// The typed text is a known spelling of the word.
    KnownSpelling,
    /// The typed text is close to a known spelling.
    SimilarSpelling,
    /// The typed text is the beginning of the word.
    Completion,
    /// The typed text is several words without spaces.
    SeveralWords,
    /// A Khmer number or punctuation mark.
    Sign,
    /// The text exactly as the user typed it.
    Original,
}

/// One suggestion.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// The text to insert.
    pub text: String,
    pub source: CandidateSource,
    /// For ordering only: lower is better. It is not a probability.
    pub cost: f32,
    /// How many earlier words this one replaces, because they were typed as
    /// pieces of it. Only [`Typing`](crate::Typing) gives more than 0.
    pub joins: usize,
}

/// A Khmer text that may be meant, before the best are chosen.
#[derive(Debug, Clone)]
pub(crate) struct Ranked {
    pub cost: f32,
    pub text: String,
    pub source: CandidateSource,
    pub joins: usize,
}

/// Khmer words that may be meant by the typed letters.
#[derive(Debug, Clone)]
pub(crate) struct Match {
    pub words: Vec<WordId>,
    /// Everything except how likely the words are.
    pub difference: f32,
    pub source: CandidateSource,
}

/// Converts Romanized Khmer. Create one and share it.
#[derive(Debug)]
pub struct Engine {
    pub(crate) index: Index,
    english: HashSet<String>,
    pub(crate) weights: Weights,
    own_words: Vec<OwnWord>,
    /// By the typed letters.
    corrections: BTreeMap<String, Correction>,
    /// What the user picked before, by the typed letters.
    picks: HashMap<String, Pick>,
    /// [`USUAL_PICKS`]
    usual_picks: Vec<Pick>,
    pub(crate) reader: Option<Arc<dyn SentenceReader>>,
}

impl Engine {
    #[must_use]
    pub fn new(dictionary: &Dictionary) -> Self {
        Self::with_weights(dictionary, Weights::default())
    }

    #[must_use]
    pub fn with_weights(dictionary: &Dictionary, weights: Weights) -> Self {
        Self {
            index: Index::new(dictionary, &weights),
            english: dictionary.english().clone(),
            weights,
            own_words: Vec::new(),
            corrections: BTreeMap::new(),
            picks: HashMap::new(),
            usual_picks: USUAL_PICKS
                .iter()
                .filter_map(|(latin, text)| Pick::new(latin, text, Pick::MAX_TIMES))
                .collect(),
            reader: None,
        }
    }

    /// Replaces the words that the user added. The first text of an own word is
    /// always the best candidate for its letters. Otherwise own words behave
    /// like those of the dictionary. This is much faster than a new engine.
    pub fn set_own_words(&mut self, words: &[OwnWord]) {
        self.own_words = words.to_vec();
        self.update_index();
    }

    /// Replaces the words that were corrected for everybody. A corrected word is
    /// put ahead of the others for exactly its letters, unless a neighbour says
    /// that another one is meant. Own words and picks of the user win against it.
    pub fn set_corrections(&mut self, words: Vec<Correction>) {
        let by_letters = words.into_iter();
        self.corrections = by_letters
            .map(|word| (word.pick().latin().to_owned(), word))
            .collect();
        self.update_index();
    }

    fn update_index(&mut self) {
        let corrected = self.corrections.values().map(Correction::pick);
        self.index
            .set_added_words(&self.own_words, corrected, &self.weights);
    }

    /// Replaces what the user picked before. For exactly the same letters, the
    /// picked word is then put a little ahead of the best other one, unless
    /// there is an own word for them.
    pub fn set_picks(&mut self, picks: Vec<Pick>) {
        let by_letters = picks.into_iter();
        self.picks = by_letters
            .map(|pick| (pick.latin().to_owned(), pick))
            .collect();
    }

    /// Suggests up to `limit` Khmer words for one typed word without context.
    /// See [`Composition::candidates`].
    #[must_use]
    pub fn convert(self: &Arc<Self>, text: &str, limit: usize) -> Vec<Candidate> {
        Composition::of(self, text).candidates(limit)
    }

    pub(crate) fn tolerance(&self) -> Tolerance {
        Tolerance {
            unknown_vowel: self.weights.unknown_vowel,
            unknown_consonant: self.weights.unknown_consonant,
            max_cost: f32::INFINITY,
        }
    }

    /// The single words matching a search result. Each is listed once.
    pub(crate) fn single_words(&self, layer: &Layer) -> Vec<Match> {
        let mut single: HashMap<WordId, (f32, CandidateSource)> = HashMap::new();
        let mut offer = |word: WordId, difference: f32, source: CandidateSource| {
            let known = single.entry(word).or_insert((difference, source));
            if difference < known.0 {
                *known = (difference, source);
            }
        };
        for &(id, difference) in layer {
            // Any difference costs something, so these are the exact letters.
            if difference == 0.0 {
                let mut cost = OWN_WORD_COST;
                for &word in self.index.own_words(id) {
                    offer(word, cost, CandidateSource::OwnWord);
                    cost += NEXT_OWN_WORD_COST;
                }
            }
            let node = self.index.node(id);
            for &(word, extra) in &node.words {
                let difference = difference + extra;
                let source = if difference == 0.0 {
                    CandidateSource::KnownSpelling
                } else {
                    CandidateSource::SimilarSpelling
                };
                offer(word, difference, source);
            }
            for &(word, cost) in &node.completions {
                let missing = cost - self.index.language.cost_alone(word);
                let difference = difference + self.weights.unfinished + missing;
                offer(word, difference, CandidateSource::Completion);
            }
        }
        let is_exact = |source| {
            matches!(
                source,
                CandidateSource::OwnWord | CandidateSource::KnownSpelling
            )
        };
        let has_exact = single.values().any(|&(_, source)| is_exact(source));
        single
            .into_iter()
            .map(|(word, (difference, source))| Match {
                words: vec![word],
                difference: if has_exact && !is_exact(source) {
                    difference + self.weights.not_exact
                } else {
                    difference
                },
                source,
            })
            .collect()
    }

    /// Readings of the letters as several words.
    pub(crate) fn several_words(&self, typed: &[u8]) -> Vec<Match> {
        splits(&self.index, &self.weights, typed)
            .into_iter()
            .map(|split| Match {
                words: split.words,
                difference: split.difference,
                source: CandidateSource::SeveralWords,
            })
            .collect()
    }

    pub(crate) fn cost_after(&self, context: Context, found: &Match) -> f32 {
        if found.source == CandidateSource::OwnWord {
            // The user's order counts, not how likely the words are.
            return found.difference;
        }
        let mut context = context;
        let mut cost = found.difference;
        for &word in &found.words {
            cost += self.index.language.cost(context, word);
            context = Context::After(word);
        }
        cost
    }

    /// Moves what is usually meant by `original`, then the correction, and then
    /// what the user picked before, ahead of the rest.
    pub(crate) fn prefer_picks(&self, original: &str, matches: &mut [Match]) {
        let has_own = matches.iter().any(|m| m.source == CandidateSource::OwnWord);
        if has_own {
            return; // The user already decided the order.
        }
        let letters = original.to_ascii_lowercase();
        let usual = self.usual_picks.iter().filter(|p| p.latin() == letters);
        let corrected = self.corrected(&letters);
        for pick in usual.chain(corrected).chain(self.picks.get(&letters)) {
            self.prefer(pick, original, matches);
        }
    }

    /// How far apart words are varies a lot, so a fixed bonus would not be enough.
    fn prefer(&self, pick: &Pick, original: &str, matches: &mut [Match]) {
        let ahead = self.ahead(pick);
        let original_cost = self.original_cost(original);
        let mut picked: Option<(usize, f32)> = None;
        let mut best = f32::INFINITY;
        for (position, found) in matches.iter().enumerate() {
            let cost = self.cost_after(Context::Unknown, found);
            if self.text(found) != pick.text() {
                best = best.min(cost);
            } else if picked.is_none_or(|(_, known)| cost < known) {
                picked = Some((position, cost));
            }
        }
        if pick.keeps_letters() {
            // The same as making the original cheaper.
            let missing = original_cost + ahead - best;
            if missing > 0.0 {
                for found in matches.iter_mut() {
                    found.difference += missing;
                }
            }
        } else if let Some((position, cost)) = picked {
            let wanted = best.min(original_cost) - ahead;
            matches[position].difference -= (cost - wanted).max(0.0);
        }
    }

    /// What was corrected for everybody for these small letters.
    pub(crate) fn corrected(&self, letters: &str) -> Option<&Pick> {
        self.corrections.get(letters).map(Correction::pick)
    }

    /// How far ahead `text` must be for `letters`, if the user picked it before.
    pub(crate) fn picked_ahead(&self, letters: &str, text: &str) -> Option<f32> {
        let pick = self.picks.get(letters)?;
        (pick.text() == text).then(|| self.ahead(pick))
    }

    /// Whether something was picked, or is usually meant, for these small letters.
    pub(crate) fn has_pick(&self, letters: &str) -> bool {
        let is_usual = |pick: &Pick| pick.latin() == letters;
        self.picks.contains_key(letters) || self.usual_picks.iter().any(is_usual)
    }

    fn ahead(&self, pick: &Pick) -> f32 {
        self.weights.pick * f32::from(pick.times())
    }

    #[expect(clippy::cast_precision_loss, reason = "a small number")]
    pub(crate) fn space_inside_cost(&self, spaces: usize) -> f32 {
        self.weights.space_inside * spaces as f32
    }

    /// The best `limit` texts, best first, and the original text: first when
    /// it is probably meant, and last otherwise.
    pub(crate) fn list(
        &self,
        mut ranked: Vec<Ranked>,
        original: &str,
        limit: usize,
    ) -> Vec<Candidate> {
        ranked.sort_by(|a, b| a.cost.total_cmp(&b.cost).then_with(|| a.text.cmp(&b.text)));
        let mut candidates: Vec<Candidate> = Vec::with_capacity(limit + 1);
        for Ranked {
            cost,
            text,
            source,
            joins,
        } in ranked
        {
            if candidates.len() == limit {
                break;
            }
            // A compound can be both one word and several.
            if candidates.iter().all(|known| known.text != text) {
                candidates.push(Candidate {
                    text,
                    source,
                    cost,
                    joins,
                });
            }
        }
        let original = Candidate {
            text: original.to_owned(),
            source: CandidateSource::Original,
            cost: self.original_cost(original),
            joins: 0,
        };
        let is_best = candidates
            .first()
            .is_none_or(|best| original.cost < best.cost);
        candidates.insert(if is_best { 0 } else { candidates.len() }, original);
        candidates
    }

    pub(crate) fn text(&self, found: &Match) -> String {
        let words = found.words.iter();
        words
            .map(|&w| self.index.khmer[w as usize].as_str())
            .collect()
    }

    pub(crate) fn is_english(&self, text: &str) -> bool {
        self.english.contains(&text.to_ascii_lowercase())
    }

    /// The cost of keeping `text`, made of the letters A to Z, as typed.
    pub(crate) fn original_cost(&self, text: &str) -> f32 {
        let cost = if self.is_english(text) {
            self.weights.english
        } else {
            self.weights.unknown_word
        };
        let capitals = text.bytes().filter(u8::is_ascii_uppercase).count();
        let starts_with_capital = text.starts_with(|c: char| c.is_ascii_uppercase());
        let mut signs = 0.0;
        if starts_with_capital {
            signs += 1.0;
        }
        if capitals > 1 {
            signs += 1.0;
        }
        cost - signs * self.weights.capital
    }

    /// Works out what the text before a word says about that word.
    pub(crate) fn context_after(&self, before: &str) -> Context {
        let before = before.trim_end_matches([' ', '\u{200B}']);
        let Some(last) = before.chars().next_back() else {
            return Context::SentenceStart;
        };
        if matches!(last, '\n' | '។' | '៕' | '?' | '!') {
            return Context::SentenceStart;
        }
        if is_digit(last) {
            let front = before.trim_end_matches(is_digit);
            // The 3 in MP3 does not count anything.
            let is_name = front.ends_with(|c: char| c.is_ascii_alphabetic());
            return if is_name {
                Context::Unknown
            } else {
                Context::Number
            };
        }
        let starts: Vec<usize> = before
            .char_indices()
            .rev()
            .take(MAX_CONTEXT_LETTERS)
            .map(|(start, _)| start)
            .collect();
        starts
            .into_iter()
            .rev() // the longest word first
            .find_map(|start| self.index.word_id(&before[start..]))
            .map_or(Context::Unknown, Context::After)
    }
}
