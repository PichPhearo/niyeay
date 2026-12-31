//! Lets someone else have a say in which words of a sentence are meant.
//!
//! A [`SentenceReader`] proposes texts for a whole sentence, but it knows
//! nothing about the dictionary, English words or the user. So its texts are
//! split into the typed words, and what the engine thinks of each word counts
//! as well. What the user added or picked always stays.

use std::{collections::HashMap, fmt, sync::Arc};

use niyeay_dictionary::{Pick, khmer};

use crate::{
    Candidate, CandidateSource, Composition, EarlierWord, Engine, SentenceWord, engine::Match,
    language::Context,
};

/// A reader gets at most this many words at once.
pub(crate) const MOST_WORDS: usize = 8;
/// While a word is typed, it is read with this many words before it. More take
/// longer for every letter and did not help. The whole sentence is read when
/// the word is finished.
const EARLIER_WORDS: usize = 3;
/// Readings of a word that tell where it may begin and end in a text.
const LANDMARKS: usize = 3;
/// How much a letter counts that is not in any of them.
const DIFFERENT_LETTER: f32 = 0.5;

/// English words of this length are hardly ever meant as Khmer.
const ENGLISH_LENGTH: usize = 5;
/// What people mean by some letters, although the reader hears another word. The
/// other word is right if it is known together with its neighbours, such as
/// `prek pnov` and `bong boun`.
const USUAL_WORDS: &[(&str, &str)] = &[
    (PLACE, "ព្រឹក"),
    ("mor", "មក"),
    ("yor", "យក"),
    ("ngai", "ថ្ងៃ"),
    ("boun", "បួន"),
    ("plex", "ភ្លេច"),
    ("neung", "ហ្នឹង"),
    ("dara", "ដារ៉ា"),
];
/// Many names of places start with it, such as `Prek Leap`.
const PLACE: &str = "prek";
/// Cost of other Latin letters than the typed ones. High enough to never win.
const DAMAGED: f32 = 1000.0;

/// Reads whole sentences, for example with a language model.
pub trait SentenceReader: fmt::Debug + Send + Sync {
    /// Texts that may be meant by the `typed` words. `ours` is the text of the
    /// engine and must be among them. Without an opinion, the list is empty.
    fn read(&self, typed: &str, ours: &str) -> Vec<Advice>;

    /// How unlikely each of these texts is for one `typed` word, and other texts
    /// that may be meant. Texts that do not sound like the word cost infinity.
    /// Without an opinion, the list is empty.
    fn compare(&self, typed: &str, texts: &[&str]) -> Vec<Advice>;
}

/// A text for a whole sentence.
#[derive(Debug, Clone, PartialEq)]
pub struct Advice {
    pub text: String,
    /// The negative logarithm of its probability.
    pub cost: f32,
}

/// A word of the sentence, and what the engine knows about it.
struct Expected<'a> {
    typed: &'a str,
    /// Set when the text must not change.
    fixed: Option<&'a str>,
    /// Empty for a fixed text.
    readings: HashMap<String, &'a Match>,
    /// The likeliest readings, or the fixed text.
    landmarks: Vec<Vec<char>>,
    /// What it costs to keep the letters as typed.
    original: f32,
}

impl Engine {
    /// Asks `reader` about every sentence from now on, or nobody.
    pub fn set_reader(&mut self, reader: Option<Arc<dyn SentenceReader>>) {
        self.reader = reader;
    }

    #[must_use]
    pub fn has_reader(&self) -> bool {
        self.reader.is_some()
    }

    /// Improves `ours`, the texts for `words`, with the reader. `matches` are
    /// the readings of each [`SentenceWord::Typed`].
    pub(crate) fn advised(
        &self,
        before: &str,
        words: &[SentenceWord<'_>],
        matches: &[Vec<Match>],
        mut ours: Vec<String>,
    ) -> Vec<String> {
        let Some(reader) = &self.reader else {
            return ours;
        };
        let mut before = before.to_owned();
        let mut end = 0;
        while end < words.len() {
            let start = end;
            end += readable(&words[start..]).max(1);
            let (words, ours) = (&words[start..end], &mut ours[start..end]);
            let matches = &matches[start..end];
            if let Some(better) = self.ask(reader.as_ref(), &before, words, matches, ours) {
                ours.clone_from_slice(&better);
            }
            before.push_str(&ours.concat());
        }
        ours
    }

    /// Puts the text first that suits the words before it best, and then those
    /// that sound most like the typed letters. `before` is all text in front of
    /// the `word`, and `earlier` are the words at its end. Keeps up to `limit`
    /// Khmer texts, so there should be more `candidates` to choose from.
    pub fn advise(
        self: &Arc<Self>,
        candidates: &mut Vec<Candidate>,
        word: &Composition,
        before: &str,
        earlier: &[EarlierWord],
        limit: usize,
    ) {
        let typed = word.original();
        if let Some(reader) = &self.reader
            && !typed.is_empty()
            && typed.bytes().all(|b| b.is_ascii_alphabetic())
        {
            self.advise_first(candidates, word, before, earlier);
            self.sort_by_sound(reader.as_ref(), candidates, typed, limit);
        }
        let mut khmer = 0;
        candidates.retain(|candidate| {
            let is_khmer = candidate.source != CandidateSource::Original;
            khmer += usize::from(is_khmer);
            !is_khmer || khmer <= limit
        });
    }

    /// Sorts all but the first. Joined words, signs and the best completion stay
    /// where they are, because the reader cannot compare them with the letters.
    /// So does what the user picked before.
    fn sort_by_sound(
        &self,
        reader: &dyn SentenceReader,
        candidates: &mut Vec<Candidate>,
        typed: &str,
        limit: usize,
    ) {
        let letters = typed.to_ascii_lowercase();
        if !has_vowel(typed) || self.index.has_own_words(letters.as_bytes()) {
            return;
        }
        let mut completions = 0;
        let stays = |(place, candidate): &(usize, Candidate)| {
            let is_shown = *place < limit;
            let is_completion = candidate.source == CandidateSource::Completion;
            completions += usize::from(is_completion);
            *place == 0
                || candidate.joins > 0
                || matches!(
                    candidate.source,
                    CandidateSource::Sign | CandidateSource::Original
                )
                || (is_shown && is_completion && completions == 1)
                || (is_shown && self.picked_ahead(&letters, &candidate.text).is_some())
        };
        let (staying, moving): (Vec<_>, Vec<_>) = candidates.drain(..).enumerate().partition(stays);
        let texts: Vec<&str> = moving
            .iter()
            .map(|(_, known)| known.text.as_str())
            .collect();
        let advice = reader.compare(typed, &texts);
        let cost_of = |text: &str| {
            let found = advice.iter().find(|advice| advice.text == text);
            found.map_or(f32::INFINITY, |advice| advice.cost)
        };
        let mut sorted: Vec<(f32, Candidate)> = moving
            .iter()
            .map(|(_, known)| (cost_of(&known.text), known.clone()))
            .collect();
        for Advice { text, cost } in &advice {
            let text = khmer::normalize(text);
            let is_new = |(_, known): &(usize, Candidate)| known.text != text;
            if let Some(word) = self.index.word_id(&text)
                && staying.iter().all(is_new)
                && sorted.iter().all(|(_, known)| known.text != text)
            {
                let candidate = Candidate {
                    cost: self.weights.unexpected + self.index.language.cost_alone(word),
                    text,
                    source: CandidateSource::SimilarSpelling,
                    joins: 0,
                };
                sorted.push((*cost, candidate));
            }
        }
        let total = |(cost, known): &(f32, Candidate)| cost + self.weights.own_choice * known.cost;
        // The engine decides between texts that do not sound alike.
        sorted.sort_by(|a, b| {
            let order = total(a).total_cmp(&total(b));
            order.then_with(|| a.1.cost.total_cmp(&b.1.cost))
        });
        candidates.extend(sorted.into_iter().map(|(_, candidate)| candidate));
        for (place, candidate) in staying {
            let is_last = candidate.source == CandidateSource::Original && place > 0;
            let place = if is_last { candidates.len() } else { place };
            candidates.insert(place.min(candidates.len()), candidate);
        }
    }

    fn advise_first(
        self: &Arc<Self>,
        candidates: &mut Vec<Candidate>,
        word: &Composition,
        before: &str,
        earlier: &[EarlierWord],
    ) {
        let typed = word.original();
        let Some(first) = candidates.first() else {
            return;
        };
        if first.joins > 0 || self.is_decided(typed, &first.text) {
            return;
        }
        let mut front = before;
        let mut words = vec![SentenceWord::Typed(typed)];
        let mut matches = vec![word.matches()];
        let mut ours = vec![first.text.clone()];
        for EarlierWord { typed, text } in earlier.iter().rev().take(EARLIER_WORDS) {
            let Some(rest) = front.trim_end_matches(' ').strip_suffix(text.as_str()) else {
                break;
            };
            front = rest;
            words.push(SentenceWord::Chosen { typed, text });
            matches.push(Vec::new());
            ours.push(text.clone());
        }
        words.reverse();
        matches.reverse();
        ours.reverse();
        let Some(best) = self.advised(front, &words, &matches, ours).pop() else {
            return;
        };
        if let Some(place) = candidates.iter().position(|known| known.text == best) {
            candidates[..=place].rotate_right(1);
            return;
        }
        let found = Candidate {
            source: CandidateSource::SimilarSpelling,
            text: best,
            ..first.clone()
        };
        candidates.insert(0, found);
    }

    /// Whether nobody but the engine decides about a word, which it reads as
    /// `our`.
    fn is_decided(&self, typed: &str, our: &str) -> bool {
        let letters = typed.to_ascii_lowercase();
        let is_name = typed.bytes().any(|b| b.is_ascii_uppercase());
        // Many short English words are also Khmer words, as in `ban`.
        let is_english = typed.len() >= ENGLISH_LENGTH && self.is_english(typed);
        // Shortcuts like `hz` do not say how a word sounds.
        let is_shortcut = !has_vowel(typed) && our != typed;
        (our == typed && (is_name || is_english))
            || is_shortcut
            || self.has_pick(&letters)
            || self.corrected(&letters).is_some_and(Pick::keeps_letters)
            || self.index.has_own_words(letters.as_bytes())
    }

    /// The best texts for the words, or `None` if the reader does not help.
    fn ask<'a>(
        &self,
        reader: &dyn SentenceReader,
        before: &str,
        words: &[SentenceWord<'a>],
        matches: &'a [Vec<Match>],
        ours: &'a [String],
    ) -> Option<Vec<String>> {
        let decided = |(word, our): (&SentenceWord<'a>, &'a String)| match *word {
            SentenceWord::Typed(typed) if self.is_decided(typed, our) => {
                SentenceWord::Chosen { typed, text: our }
            }
            word => word,
        };
        let expected: Vec<Expected<'_>> = words
            .iter()
            .zip(ours)
            .zip(matches)
            .map(|(pair, matches)| self.expected(decided(pair), matches))
            .collect::<Option<_>>()?;
        if expected.iter().all(|word| word.fixed.is_some()) {
            return None;
        }
        let typed: Vec<&str> = expected.iter().map(|word| word.typed).collect();
        let our_text = with_spaces(ours);
        let start = self.context_after(before);
        reader
            .read(&typed.join(" "), &our_text)
            .into_iter()
            .filter_map(|advice| {
                let texts = if advice.text == our_text {
                    ours.to_vec()
                } else {
                    self.split(&khmer::normalize(&advice.text), &expected)?
                };
                let cost = self.total_cost(start, &expected, &texts);
                Some((advice.cost + self.weights.own_opinion * cost, texts))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, texts)| self.with_usual_words(start, &expected, texts))
    }

    /// Uses the corrections and the [`USUAL_WORDS`] where nothing speaks for
    /// another word.
    fn with_usual_words(
        &self,
        start: Context,
        words: &[Expected<'_>],
        mut texts: Vec<String>,
    ) -> Vec<String> {
        for (place, word) in words.iter().enumerate() {
            let letters = word.typed.to_ascii_lowercase();
            let usual = USUAL_WORDS.iter().find(|(typed, _)| *typed == letters);
            let usual = usual.map(|&(_, text)| text);
            if let Some(usual) = self.corrected(&letters).map(Pick::text).or(usual)
                && word.fixed.is_none()
                && !self.suits_better(start, words, &texts, place, usual)
            {
                usual.clone_into(&mut texts[place]);
            }
        }
        texts
    }

    /// Whether the text at `place` suits its neighbours better than the `usual` word.
    fn suits_better(
        &self,
        start: Context,
        words: &[Expected<'_>],
        texts: &[String],
        place: usize,
        usual: &str,
    ) -> bool {
        if !self.index.is_in_dictionary(usual) {
            // Nobody knows its neighbours, so they say nothing against it.
            return false;
        }
        let before = match place {
            0 => start,
            _ => self.context_after(&texts[place - 1]),
        };
        let next = texts.get(place + 1);
        let next = next.and_then(|next| self.index.word_id(next));
        // Whether the word is known together with the one before and after it.
        let known = |text: &str| -> [bool; 2] {
            let Some(id) = self.index.word_id(text) else {
                return [false; 2];
            };
            let language = &self.index.language;
            let follows = !matches!(before, Context::SentenceStart) && language.is_pair(before, id);
            let leads = next.is_some_and(|next| language.is_pair(Context::After(id), next));
            [follows, leads]
        };
        let (other, usual) = (known(&texts[place]), known(usual));
        let only = |a: [bool; 2], b: [bool; 2]| (a[0] && !b[0]) || (a[1] && !b[1]);
        let is_capital = |place: usize| {
            let word = words.get(place);
            word.is_some_and(|word| word.typed.starts_with(|c: char| c.is_ascii_uppercase()))
        };
        // Not just a sentence that starts with Prek.
        let is_place = words[place].typed.eq_ignore_ascii_case(PLACE)
            && is_capital(place)
            && is_capital(place + 1);
        only(other, usual) || (is_place && !only(usual, other))
    }

    /// `None` for text whose letters are not known. The reader could not follow.
    fn expected<'a>(&self, word: SentenceWord<'a>, matches: &'a [Match]) -> Option<Expected<'a>> {
        let (typed, fixed) = match word {
            SentenceWord::Typed(typed) => (typed, None),
            SentenceWord::Chosen { typed, text } => (typed, Some(text)),
            SentenceWord::Fixed(text) => (text, Some(text)),
        };
        if !is_readable(word) {
            return None;
        }
        if let Some(fixed) = fixed {
            return Some(Expected {
                typed,
                fixed: Some(fixed),
                landmarks: vec![fixed.chars().collect()],
                readings: HashMap::new(),
                original: self.original_cost(typed),
            });
        }
        let mut matches: Vec<(f32, String, &Match)> = matches
            .iter()
            .map(|found| {
                let cost = self.cost_after(Context::Unknown, found);
                (cost, self.text(found), found)
            })
            .collect();
        matches.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let landmarks = matches.iter().take(LANDMARKS);
        let landmarks = landmarks.map(|(_, text, _)| text.chars().collect());
        let mut expected = Expected {
            typed,
            fixed: None,
            landmarks: landmarks.collect(),
            readings: HashMap::new(),
            original: self.original_cost(typed),
        };
        for (_, text, found) in matches {
            expected.readings.entry(text).or_insert(found);
        }
        Some(expected)
    }

    /// Splits a text into the typed words, so that each gets the part that
    /// suits it best. `None` if there are more words than parts.
    fn split(&self, text: &str, words: &[Expected<'_>]) -> Option<Vec<String>> {
        let parts = parts(text);
        // For each number of used parts: the lowest cost, and how many parts
        // the last word got.
        let mut steps: Vec<Vec<Option<(f32, usize)>>> = Vec::with_capacity(words.len() + 1);
        let mut first = vec![None; parts.len() + 1];
        first[0] = Some((0.0, 0));
        steps.push(first);
        for word in words {
            let before = &steps[steps.len() - 1];
            let longest = 2 * word.typed.len() + 2;
            let mut after: Vec<Option<(f32, usize)>> = vec![None; parts.len() + 1];
            for (start, reached) in before.iter().enumerate() {
                let Some((cost, _)) = *reached else {
                    continue;
                };
                let mut text = String::new();
                for end in start + 1..=parts.len() {
                    text.push_str(parts[end - 1]);
                    if end > start + 1 && text.chars().count() > longest {
                        break;
                    }
                    let cost = cost + self.fit(word, &text);
                    if after[end].is_none_or(|(known, _)| cost < known) {
                        after[end] = Some((cost, end - start));
                    }
                }
            }
            steps.push(after);
        }
        let mut end = parts.len();
        let mut texts = Vec::with_capacity(words.len());
        for (word, step) in words.iter().zip(&steps[1..]).rev() {
            let (_, count) = step[end]?;
            let text = parts[end - count..end].concat();
            texts.push(match word.fixed {
                Some(fixed) => fixed.to_owned(),
                // With the capital letters of the user.
                None if text.eq_ignore_ascii_case(word.typed) => word.typed.to_owned(),
                None => text,
            });
            end -= count;
        }
        texts.reverse();
        Some(texts)
    }

    /// How badly a part of a text suits a word.
    fn fit(&self, word: &Expected<'_>, text: &str) -> f32 {
        let (cost, _) = self.cost_of(Context::Unknown, word, text);
        if word.readings.contains_key(text) || text.eq_ignore_ascii_case(word.typed) {
            return cost;
        }
        let letters: Vec<char> = text.chars().collect();
        let differences = word.landmarks.iter().map(|known| distance(known, &letters));
        let different = differences.min().unwrap_or(0);
        #[expect(clippy::cast_precision_loss, reason = "a small number")]
        let different = different as f32;
        cost + DIFFERENT_LETTER * different
    }

    fn total_cost(&self, start: Context, words: &[Expected<'_>], texts: &[String]) -> f32 {
        let mut context = start;
        let mut total = 0.0;
        for (word, text) in words.iter().zip(texts) {
            let cost;
            (cost, context) = self.cost_of(context, word, text);
            if word.fixed.is_none() {
                total += cost;
            }
        }
        total
    }

    /// What the engine thinks of `text` for a word, and what it says about the
    /// next word.
    fn cost_of(&self, context: Context, word: &Expected<'_>, text: &str) -> (f32, Context) {
        if text.eq_ignore_ascii_case(word.typed) {
            return (word.original, Context::Unknown);
        }
        if let Some(found) = word.readings.get(text) {
            let last = found.words.last();
            let next = last.map_or(Context::Unknown, |&last| Context::After(last));
            return (self.cost_after(context, found), next);
        }
        if text.bytes().any(|b| b.is_ascii_alphabetic()) {
            return (DAMAGED, Context::Unknown);
        }
        match self.index.word_id(text) {
            Some(id) => {
                let cost = self.weights.unexpected + self.index.language.cost(context, id);
                (cost, Context::After(id))
            }
            None => (self.weights.unknown_text, Context::Unknown),
        }
    }
}

fn has_vowel(typed: &str) -> bool {
    typed.contains(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U'])
}

/// How many of the first words the reader can read together.
fn readable(words: &[SentenceWord<'_>]) -> usize {
    let words = words.iter().take(MOST_WORDS);
    words.take_while(|word| is_readable(**word)).count()
}

/// Whether the word has Latin letters or digits, and no Khmer. Other signs
/// separate parts of a sentence.
fn is_readable(word: SentenceWord<'_>) -> bool {
    let (SentenceWord::Typed(typed)
    | SentenceWord::Fixed(typed)
    | SentenceWord::Chosen { typed, .. }) = word;
    typed.bytes().all(|b| b.is_ascii_graphic()) && typed.bytes().any(|b| b.is_ascii_alphanumeric())
}

/// The words as one text. Only Latin words have spaces around them.
fn with_spaces(texts: &[String]) -> String {
    let is_latin = |c: char| c.is_ascii_alphanumeric();
    let mut result = String::new();
    for text in texts {
        if result.ends_with(is_latin) || (text.starts_with(is_latin) && !result.is_empty()) {
            result.push(' ');
        }
        result.push_str(text);
    }
    result
}

/// Splits a text where a word could begin: before a Khmer letter with the signs
/// that belong to it, and before a Latin word. Spaces are left out.
fn parts(text: &str) -> Vec<&str> {
    const SMALL_LETTER_FOLLOWS: char = '\u{17D2}';
    let mut parts = Vec::new();
    let mut start = 0;
    let mut previous = ' ';
    for (place, c) in text.char_indices() {
        let belongs = match c {
            '\u{1780}'..='\u{17B3}' => previous == SMALL_LETTER_FOLLOWS,
            '\u{17B4}'..='\u{17D3}' | '\u{17DD}' => previous != ' ',
            _ => c.is_ascii_alphanumeric() && previous.is_ascii_alphanumeric(),
        };
        if !belongs {
            parts.push(text[start..place].trim());
            start = place;
        }
        previous = c;
    }
    parts.push(text[start..].trim());
    parts.retain(|part| !part.is_empty());
    parts
}

/// How many letters have to be added, removed or replaced.
fn distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let replaced = corner + usize::from(x != y);
            corner = row[j + 1];
            row[j + 1] = replaced.min(corner + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_never_begins_inside_a_letter() {
        assert_eq!(parts("ខ្ញុំទៅ wifi ផ្សារ"), ["ខ្ញុំ", "ទៅ", "wifi", "ផ្សា", "រ"]);
        assert_eq!(parts("new year"), ["new", "year"]);
        assert!(parts(" ").is_empty());
    }

    #[test]
    fn only_latin_words_have_spaces() {
        let texts = ["ខ្ញុំ", "ចង់", "ok", "bye", "ទៅ"].map(str::to_owned);
        assert_eq!(with_spaces(&texts), "ខ្ញុំចង់ ok bye ទៅ");
    }

    #[test]
    fn counts_different_letters() {
        let count = |a: &str, b: &str| {
            let letters = |text: &str| text.chars().collect::<Vec<_>>();
            distance(&letters(a), &letters(b))
        };
        assert_eq!(count("", "ab"), 2);
        assert_eq!(count("kitten", "sitting"), 3);
        assert_eq!(count("ទៅ", "ទៅ"), 0);
    }
}
