//! Connects the typing screen to the transliteration engine.

use std::{
    sync::{
        Arc, Mutex, OnceLock, PoisonError, RwLock,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

use niyeay_dictionary::{Correction, Dictionary, DictionaryFiles, LoadError, OwnWord, Pick};
use niyeay_transliteration::{
    Candidate, CandidateSource, ConvertedText, EarlierWord, Engine, MAX_EARLIER_PIECES,
    SentenceReader, SentenceWord, Typing, suggest_signs,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::user_data;

/// Khmer words offered for one typed word, besides the original text.
const MAX_SUGGESTIONS: usize = 5;
/// The sentence model chooses from this many. More were hardly ever better.
const COMPARED_SUGGESTIONS: usize = 12;
/// Longer input is not a word. Keep in step with `composition.ts`.
const MAX_WORD_LENGTH: usize = 40;
/// More words than this are not converted together. Keep in step with
/// `sentence.ts`.
const MAX_SENTENCE_WORDS: usize = 8;
/// Longer texts would take several seconds.
const MAX_TEXT_LENGTH: usize = 5_000;

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    text: String,
    /// True for the text exactly as the user typed it.
    is_original: bool,
    /// True for numbers and punctuation, which are not remembered.
    is_sign: bool,
    /// How many of the earlier words it replaces.
    joins: usize,
}

impl From<Candidate> for Suggestion {
    fn from(candidate: Candidate) -> Self {
        Self {
            text: candidate.text,
            joins: candidate.joins,
            is_original: candidate.source == CandidateSource::Original,
            is_sign: candidate.source == CandidateSource::Sign,
        }
    }
}

impl Suggestion {
    /// One for a number or full stop. The typed text then is a sign as well.
    fn sign(candidate: Candidate) -> Self {
        Self {
            is_sign: true,
            ..candidate.into()
        }
    }
}

/// A word before the one being typed.
#[derive(Debug, Deserialize)]
pub struct Piece {
    /// What the user typed.
    typed: String,
    /// What it became.
    text: String,
}

/// One word of a sentence that was already converted.
#[derive(Debug, Deserialize)]
pub struct ConvertedWord {
    /// What the user typed.
    typed: String,
    /// What it became.
    text: String,
    /// False when the text must stay, for example because the user picked it.
    changeable: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryInfo {
    words: usize,
}

struct Loaded {
    words: usize,
    engine: Arc<Engine>,
    /// The word being typed. Kept between calls, so that a new letter only
    /// costs a few steps. `None` before the first letter.
    typing: Mutex<Option<Typing>>,
}

impl Loaded {
    fn new(dictionary: &Dictionary) -> Self {
        Self {
            words: dictionary.words().len(),
            engine: Arc::new(Engine::new(dictionary)),
            typing: Mutex::default(),
        }
    }

    /// Changes what the engine knows about the user.
    fn change(&mut self, change: impl FnOnce(&mut Engine)) -> Result<(), String> {
        // It uses the engine, and belongs to the old state.
        *self
            .typing
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner) = None;
        change(Arc::get_mut(&mut self.engine).ok_or("The engine is in use.")?);
        Ok(())
    }

    fn suggest(
        &self,
        word: &str,
        before: &str,
        pieces: Vec<Piece>,
        sentence: Vec<Piece>,
        is_newest: impl Fn() -> bool,
    ) -> Result<Vec<Suggestion>, String> {
        let is_long = |text: &str| text.chars().count() > MAX_WORD_LENGTH;
        let has_long_piece = pieces.iter().chain(&sentence).any(|p| is_long(&p.typed));
        if is_long(word)
            || has_long_piece
            || pieces.len() > MAX_EARLIER_PIECES
            || sentence.len() >= MAX_SENTENCE_WORDS
        {
            return Err("The word is too long.".to_owned());
        }
        let earlier_words = |pieces: Vec<Piece>| -> Vec<EarlierWord> {
            let words = pieces.into_iter();
            words
                .map(|Piece { typed, text }| EarlierWord { typed, text })
                .collect()
        };
        let (mut candidates, advised) = {
            let mut typing = self.typing.lock().unwrap_or_else(PoisonError::into_inner);
            let typing = typing.get_or_insert_with(|| Typing::new(Arc::clone(&self.engine)));
            // Reading the sentence takes longer than typing a letter on slow computers.
            let is_advised = self.engine.has_reader() && is_newest();
            let count = if is_advised {
                COMPARED_SUGGESTIONS
            } else {
                MAX_SUGGESTIONS
            };
            let candidates = typing.candidates(word, before, &earlier_words(pieces), count);
            (candidates, is_advised.then(|| typing.word().clone()))
        };
        if let Some(word) = advised {
            let sentence = earlier_words(sentence);
            self.engine
                .advise(&mut candidates, &word, before, &sentence, MAX_SUGGESTIONS);
        }
        Ok(candidates.into_iter().map(Suggestion::from).collect())
    }

    fn convert_sentence(
        &self,
        before: &str,
        words: &[ConvertedWord],
    ) -> Result<Vec<String>, String> {
        let is_long = |word: &ConvertedWord| word.typed.chars().count() > MAX_WORD_LENGTH;
        if words.len() > MAX_SENTENCE_WORDS || words.iter().any(is_long) {
            return Err("The sentence is too long.".to_owned());
        }
        let words: Vec<SentenceWord<'_>> = words
            .iter()
            .map(|word| {
                if word.changeable {
                    SentenceWord::Typed(&word.typed)
                } else {
                    SentenceWord::Chosen {
                        typed: &word.typed,
                        text: &word.text,
                    }
                }
            })
            .collect();
        Ok(self.engine.convert_sentence(before, &words))
    }
}

/// The engine, loaded once in the background. Only locked for writing when the
/// user changes their own words or picks a suggestion.
#[derive(Clone, Default)]
pub struct Suggestions {
    loaded: Arc<OnceLock<Result<RwLock<Loaded>, String>>>,
    /// Counts the calls of [`suggest`].
    calls: Arc<AtomicUsize>,
}

impl Suggestions {
    /// Starts loading without holding up the window.
    pub fn start_loading(&self) {
        let suggestions = self.clone();
        thread::spawn(move || {
            let _ = suggestions.lock();
        });
    }

    /// Uses the words that `read` returns instead of the earlier own words.
    pub fn refresh_own_words(
        &self,
        read: impl FnOnce() -> Result<Vec<OwnWord>, String>,
    ) -> Result<(), String> {
        let mut loaded = self.lock()?.write().unwrap_or_else(PoisonError::into_inner);
        // Read only now, so that of two changes the later one wins.
        let words = read()?;
        loaded.change(|engine| engine.set_own_words(&words))
    }

    /// Uses the corrected words that `read` returns instead of the earlier ones.
    pub fn refresh_corrections(
        &self,
        read: impl FnOnce() -> Result<Vec<Correction>, String>,
    ) -> Result<(), String> {
        let mut loaded = self.lock()?.write().unwrap_or_else(PoisonError::into_inner);
        let words = read()?;
        loaded.change(|engine| engine.set_corrections(words))
    }

    /// Uses the picks that `read` returns instead of the earlier ones.
    pub fn refresh_picks(
        &self,
        read: impl FnOnce() -> Result<Vec<Pick>, String>,
    ) -> Result<(), String> {
        let mut loaded = self.lock()?.write().unwrap_or_else(PoisonError::into_inner);
        let picks = read()?;
        loaded.change(|engine| engine.set_picks(picks))
    }

    /// Lets the reader that `load` returns help with sentences, or nobody.
    pub fn refresh_reader(
        &self,
        load: impl FnOnce() -> Result<Option<Arc<dyn SentenceReader>>, String>,
    ) -> Result<(), String> {
        let mut loaded = self.lock()?.write().unwrap_or_else(PoisonError::into_inner);
        let reader = load()?;
        loaded.change(|engine| engine.set_reader(reader))
    }

    /// Converts all Romanized words of a text.
    pub fn convert_text(&self, text: &str, khmer_numbers: bool) -> Result<ConvertedText, String> {
        if text.chars().count() > MAX_TEXT_LENGTH {
            return Err("The text is too long.".to_owned());
        }
        self.with(|loaded| Ok(loaded.engine.convert_text(text, khmer_numbers)))
    }

    /// Lets `action` use the engine. Waits if it is still loading.
    fn with<T>(&self, action: impl FnOnce(&Loaded) -> Result<T, String>) -> Result<T, String> {
        let loaded = self.lock()?.read().unwrap_or_else(PoisonError::into_inner);
        action(&loaded)
    }

    fn lock(&self) -> Result<&RwLock<Loaded>, String> {
        self.loaded
            .get_or_init(|| match built_in_dictionary() {
                Ok(dictionary) => Ok(RwLock::new(Loaded::new(&dictionary))),
                Err(error) => Err(format!("The dictionary could not be loaded: {error}")),
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

fn built_in_dictionary() -> Result<Dictionary, LoadError> {
    Dictionary::parse(DictionaryFiles {
        words: include_str!("../../../../data/dictionary/words.tsv"),
        spellings: include_str!("../../../../data/dictionary/spellings.tsv"),
        rules: include_str!("../../../../data/dictionary/rules.tsv"),
        pairs: include_str!("../../../../data/dictionary/pairs.tsv"),
        english: include_str!("../../../../data/dictionary/english.txt"),
        sources: include_str!("../../../../data/dictionary/sources.toml"),
    })
}

/// Suggests texts for one Romanized word, number or full stop, best first. `before` is the text in
/// front of it, and `pieces` are the last words of that text if they may belong
/// to this word. `sentence` are the last words that lead up to it.
#[tauri::command(async)]
pub fn suggest(
    word: &str,
    before: &str,
    pieces: Vec<Piece>,
    sentence: Vec<Piece>,
    khmer_numbers: bool,
    suggestions: State<'_, Suggestions>,
) -> Result<Vec<Suggestion>, String> {
    let call = suggestions.calls.fetch_add(1, Ordering::Relaxed) + 1;
    let is_newest = || suggestions.calls.load(Ordering::Relaxed) == call;
    if word.len() <= MAX_WORD_LENGTH
        && let Some(signs) = suggest_signs(word, before, khmer_numbers)
    {
        return Ok(signs.into_iter().map(Suggestion::sign).collect());
    }
    suggestions.with(|loaded| loaded.suggest(word, before, pieces, sentence, is_newest))
}

/// Chooses the changeable words of a sentence again, now that more of it is
/// known. Returns one text for each word.
#[tauri::command(async)]
pub fn convert_sentence(
    before: &str,
    words: Vec<ConvertedWord>,
    suggestions: State<'_, Suggestions>,
) -> Result<Vec<String>, String> {
    suggestions.with(|loaded| loaded.convert_sentence(before, &words))
}

/// What Niyeay writes for a text. For the report of a wrong word.
#[tauri::command(async)]
pub fn convert_text(text: &str, app: AppHandle) -> Result<String, String> {
    let khmer_numbers =
        user_data::with(&app, |data| data.settings()).is_ok_and(|settings| settings.khmer_numbers);
    let suggestions = app.state::<Suggestions>();
    Ok(suggestions.convert_text(text, khmer_numbers)?.text)
}

#[tauri::command(async)]
pub fn dictionary_info(suggestions: State<'_, Suggestions>) -> Result<DictionaryInfo, String> {
    suggestions.with(|loaded| {
        Ok(DictionaryInfo {
            words: loaded.words,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loaded() -> Loaded {
        Loaded::new(&built_in_dictionary().unwrap())
    }

    #[test]
    fn suggests_khmer_first_and_the_original_last() {
        let suggestions = loaded()
            .suggest("knh", "", vec![], vec![], || true)
            .unwrap();
        assert_eq!(suggestions[0].text, "ខ្ញុំ");
        assert!(!suggestions[0].is_original);
        let last = suggestions.last().unwrap();
        assert_eq!((last.text.as_str(), last.is_original), ("knh", true));
    }

    #[test]
    fn earlier_words_do_not_change_the_result() {
        let reused = loaded();
        for word in ["knh", "k", "Kn", "rean", "", "tv", "tv2", "ខ្ញុំ", "tv"] {
            assert_eq!(
                reused.suggest(word, "", vec![], vec![], || true),
                loaded().suggest(word, "", vec![], vec![], || true),
                "{word}"
            );
        }
    }

    #[test]
    fn own_words_work_while_the_user_is_typing() {
        let suggestions = Suggestions::default();
        let loaded = RwLock::new(loaded());
        assert!(suggestions.loaded.set(Ok(loaded)).is_ok());
        let best = |typed: &str| {
            let found =
                suggestions.with(|loaded| loaded.suggest(typed, "", vec![], vec![], || true));
            found.unwrap().remove(0).text
        };
        let sentence = || {
            let word = ConvertedWord {
                typed: "tv".to_owned(),
                text: String::new(),
                changeable: true,
            };
            let texts = suggestions.with(|loaded| loaded.convert_sentence("", &[word]));
            texts.unwrap().remove(0)
        };
        assert_eq!(best("tv"), "ទៅ");
        let own = OwnWord::new("tv", &["ទូរទស្សន៍", "ទៅ"]).unwrap();
        suggestions.refresh_own_words(|| Ok(vec![own])).unwrap();
        assert_eq!(best("tv"), "ទូរទស្សន៍");
        assert_eq!(sentence(), "ទូរទស្សន៍");
        // A failure keeps the words.
        let failed = suggestions.refresh_own_words(|| Err("no file".to_owned()));
        assert_eq!(failed, Err("no file".to_owned()));
        assert_eq!(best("tv"), "ទូរទស្សន៍");
        suggestions.refresh_own_words(|| Ok(vec![])).unwrap();
        assert_eq!(best("tv"), "ទៅ");
        assert_eq!(sentence(), "ទៅ");
    }

    #[test]
    fn picks_work_while_the_user_is_typing() {
        let suggestions = Suggestions::default();
        assert!(suggestions.loaded.set(Ok(RwLock::new(loaded()))).is_ok());
        let find = || {
            let found =
                suggestions.with(|loaded| loaded.suggest("tv", "", vec![], vec![], || true));
            found.unwrap()
        };
        let before = find();
        assert!(!before[0].is_original);
        let keep = Pick::new("tv", "tv", 1).unwrap();
        suggestions.refresh_picks(|| Ok(vec![keep])).unwrap();
        assert!(find()[0].is_original);
        suggestions.refresh_picks(|| Ok(vec![])).unwrap();
        assert_eq!(find(), before);
    }

    #[test]
    fn converts_whole_texts() {
        let suggestions = Suggestions::default();
        assert!(suggestions.loaded.set(Ok(RwLock::new(loaded()))).is_ok());
        let text = suggestions.convert_text("knh tv Game 3", true);
        assert_eq!(text.unwrap().text, "ខ្ញុំទៅ Game ៣");
        let long = "a".repeat(MAX_TEXT_LENGTH + 1);
        assert!(suggestions.convert_text(&long, true).is_err());
    }

    #[test]
    fn rejects_very_long_input() {
        let loaded = loaded();
        assert!(
            loaded
                .suggest(&"a".repeat(MAX_WORD_LENGTH), "", vec![], vec![], || true)
                .is_ok()
        );
        assert!(
            loaded
                .suggest(&"a".repeat(MAX_WORD_LENGTH + 1), "", vec![], vec![], || {
                    true
                })
                .is_err()
        );
    }

    #[test]
    fn joins_a_word_typed_with_a_space() {
        let piece = |typed: &str, text: &str| Piece {
            typed: typed.to_owned(),
            text: text.to_owned(),
        };
        let suggestions = loaded()
            .suggest("an", "រេ", vec![piece("re", "រេ")], vec![], || true)
            .unwrap();
        assert_eq!(
            (suggestions[0].text.as_str(), suggestions[0].joins),
            ("រៀន", 1)
        );
        // `bro` stays, although `bropg` is close to other words.
        let suggestions = loaded()
            .suggest("pg", "bro ", vec![piece("bro", "bro")], vec![], || true)
            .unwrap();
        assert_eq!(suggestions[0].text, "កំពុង");
        assert!(suggestions.iter().all(|s| s.joins == 0));
        let many = ["a", "b", "c"].map(|letter| piece(letter, letter)).into();
        assert!(loaded().suggest("d", "abc", many, vec![], || true).is_err());
    }

    #[test]
    fn the_sentence_model_helps_only_with_the_newest_word() {
        let suggestions = Suggestions::default();
        assert!(suggestions.loaded.set(Ok(RwLock::new(loaded()))).is_ok());
        let first = |is_newest: bool| {
            let sentence = [("knhom", "ខ្ញុំ")].map(|(typed, text)| Piece {
                typed: typed.to_owned(),
                text: text.to_owned(),
            });
            let found = suggestions.with(|loaded| {
                loaded.suggest("nuk", "ខ្ញុំ", vec![], sentence.into(), || {
                    is_newest
                })
            });
            found.unwrap().remove(0).text
        };
        assert_eq!(first(true), "អ្នក");
        let load = || crate::sentence_model::load().map_err(|error| error.to_string());
        suggestions.refresh_reader(|| load().map(Some)).unwrap();
        assert_eq!(first(true), "នឹក");
        assert_eq!(first(false), "អ្នក");
        suggestions.refresh_reader(|| Ok(None)).unwrap();
        assert_eq!(first(true), "អ្នក");
    }

    #[test]
    fn the_sentence_model_finds_words_that_sound_alike() {
        let mut loaded = loaded();
        let reader = crate::sentence_model::load().unwrap();
        loaded
            .change(|engine| engine.set_reader(Some(reader)))
            .unwrap();
        let suggest = |typed: &str, is_newest: bool| -> Vec<String> {
            let found = loaded.suggest(typed, "", vec![], vec![], || is_newest);
            found.unwrap().into_iter().map(|s| s.text).collect()
        };
        for typed in ["sleng", "somleng", "samleng"] {
            assert_eq!(suggest(typed, true)[0], "សំឡេង", "{typed}");
        }
        // Common, but it only shares two letters.
        assert!(suggest("psar", true).iter().all(|text| text != "បន្ត"));
        for is_newest in [true, false] {
            assert_eq!(suggest("psar", is_newest).len(), MAX_SUGGESTIONS + 1);
        }
    }

    #[test]
    fn everyday_short_forms_work_with_and_without_the_sentence_model() {
        let short_forms = [
            ("slg", "សំឡេង"),
            ("somleg", "សំឡេង"),
            ("somlaeng", "សំឡេង"),
            ("saleng", "សំឡេង"),
            ("slanh", "ស្រឡាញ់"),
            ("srlg", "ស្រឡាញ់"),
            ("sb", "សប្បាយ"),
            ("sbay", "សប្បាយ"),
            ("ak", "អរគុណ"),
            ("mg", "ម៉ោង"),
            ("pt", "ផ្ទះ"),
            ("mn", "មាន"),
            ("bt", "បាទ"),
            ("js", "ចាស"),
            ("jm", "ចាំ"),
            ("jt", "ចិត្ត"),
            ("nhm", "ញ៉ាំ"),
            ("yp", "យប់"),
            ("rn", "រៀន"),
            ("mj", "ម៉េច"),
            ("mex", "ម៉េច"),
            ("pg", "កំពុង"),
            ("png", "ផង"),
            ("ny", "និយាយ"),
            ("nyy", "និយាយ"),
            ("ns", "ណាស់"),
            ("bsrey", "បងស្រី"),
            ("bbros", "បងប្រុស"),
            ("tl", "ថ្លៃ"),
            ("lk", "លក់"),
            ("btt", "បន្តិច"),
            ("smt", "សុំទោស"),
            ("stos", "សុំទោស"),
        ];
        let mut loaded = loaded();
        let check = |loaded: &Loaded| {
            for (typed, khmer) in short_forms {
                let found = loaded.suggest(typed, "", vec![], vec![], || true);
                assert_eq!(found.unwrap()[0].text, khmer, "{typed}");
            }
        };
        check(&loaded);
        for typed in ["bro", "sis", "bestie", "babe"] {
            let found = loaded.suggest(typed, "", vec![], vec![], || true);
            assert!(found.unwrap()[0].is_original, "{typed}");
        }
        let reader = crate::sentence_model::load().unwrap();
        loaded
            .change(|engine| engine.set_reader(Some(reader)))
            .unwrap();
        check(&loaded);
    }

    #[test]
    fn usual_words_are_used_unless_another_suits_better() {
        let mut loaded = loaded();
        let reader = crate::sentence_model::load().unwrap();
        loaded
            .change(|engine| engine.set_reader(Some(reader)))
            .unwrap();
        for (typed, khmer) in [
            ("nham by prek hz nv?", "ញ៉ាំបាយព្រឹកហើយនៅ?"),
            ("bong nham bay prek nov", "បងញ៉ាំបាយព្រឹកនៅ"),
            ("Prek nis", "ព្រឹកនេះ"),
            ("maong 7 prek", "ម៉ោង 7 ព្រឹក"),
            ("knhom nov prek pnov", "ខ្ញុំនៅព្រែកព្នៅ"),
            ("tov prek leap", "ទៅព្រែកលៀប"),
            ("Prek Leap", "ព្រែក Leap"),
            ("bong mor hz nov", "បងមកហើយនៅ"),
            ("yor loy", "យកលុយ"),
            ("ngai nis", "ថ្ងៃនេះ"),
            ("ngai srul", "ងាយស្រួល"),
            ("maong boun", "ម៉ោងបួន"),
            ("bong boun", "បងប្អូន"),
            ("knhom plex hz", "ខ្ញុំភ្លេចហើយ"),
            ("ey neung", "អីហ្នឹង"),
            ("bay neung samlor", "បាយនិងសម្ល"),
            ("Dara tov na", "ដារ៉ាទៅណា"),
            ("Dara Rithy mok hz", "ដារ៉ា Rithy មកហើយ"),
            ("dara lbey", "តារាល្បី"),
        ] {
            let converted = loaded.engine.convert_text(typed, false);
            assert_eq!(converted.text, khmer, "{typed}");
        }
        for (typed, usual, other) in [
            ("prek", "ព្រឹក", "ព្រែក"),
            ("boun", "បួន", "ប្អូន"),
            ("neung", "ហ្នឹង", "និង"),
            ("dara", "ដារ៉ា", "តារា"),
        ] {
            let found = loaded.suggest(typed, "", vec![], vec![], || true).unwrap();
            assert_eq!(found[0].text, usual);
            assert!(found.iter().any(|found| found.text == other), "{typed}");
        }
    }

    #[test]
    fn english_words_come_first() {
        let suggestions = loaded()
            .suggest("Game", "", vec![], vec![], || true)
            .unwrap();
        assert_eq!(
            (suggestions[0].text.as_str(), suggestions[0].is_original),
            ("Game", true)
        );
    }

    #[test]
    fn sentences_keep_words_that_must_stay() {
        let word = |typed: &str, text: &str, changeable| ConvertedWord {
            typed: typed.to_owned(),
            text: text.to_owned(),
            changeable,
        };
        let loaded = loaded();
        let words = [word("knh", "?", true), word("tv", "picked", false)];
        assert_eq!(
            loaded.convert_sentence("", &words).unwrap(),
            ["ខ្ញុំ", "picked"]
        );
        let many: Vec<_> = (0..=MAX_SENTENCE_WORDS)
            .map(|_| word("tv", "", true))
            .collect();
        assert!(loaded.convert_sentence("", &many).is_err());
    }
}
