//! Behaviour of the engine on a small dictionary.

use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use niyeay_dictionary::{Correction, Dictionary, DictionaryFiles, OwnWord, Pick};
use niyeay_transliteration::{
    Advice, Candidate, CandidateSource, Composition, EarlierWord, Engine, SentenceReader,
    SentenceWord, Typing,
};

fn engine() -> Arc<Engine> {
    let dictionary = Dictionary::parse(DictionaryFiles {
        words: "khmer\tfrequency\tsource\tstatus\n\
                ខ្ញុំ\t900\ttest\tverified\n\
                ទៅ\t500\ttest\tverified\n\
                ចង់\t300\ttest\tverified\n\
                ដើរ\t50\ttest\tverified\n\
                ដែរ\t400\ttest\tverified\n",
        spellings: "latin\tkhmer\tkind\tsource\tstatus\n\
                    knhom\tខ្ញុំ\tvariant\ttest\tverified\n\
                    knh\tខ្ញុំ\tshortcut\ttest\tverified\n\
                    tov\tទៅ\tvariant\ttest\tverified\n\
                    chong\tចង់\tvariant\ttest\tverified\n\
                    der\tដើរ\tvariant\ttest\tverified\n\
                    der\tដែរ\tvariant\ttest\tverified\n",
        rules: "typed\tknown\tcost\tsource\tstatus\n\
                j\tch\t0.8\ttest\tverified\n\
                \th\t2\ttest\tverified\n",
        pairs: "first\tsecond\tcount\tsource\n\
                ខ្ញុំ\tដើរ\t450\ttest\n\
                \tខ្ញុំ\t100\ttest\n",
        english: "game\nder\nplay\n",
        sources: "[test]\nname = \"Test\"\nlicense = \"CC0-1.0\"\nversion = \"1\"\n",
    })
    .unwrap();
    Arc::new(Engine::new(&dictionary))
}

fn texts(candidates: &[Candidate]) -> Vec<&str> {
    candidates.iter().map(|c| c.text.as_str()).collect()
}

#[test]
fn finds_known_spellings_and_shortcuts() {
    for typed in ["knhom", "knh"] {
        let best = &engine().convert(typed, 5)[0];
        assert_eq!(best.text, "ខ្ញុំ");
        assert_eq!(best.source, CandidateSource::KnownSpelling);
    }
}

#[test]
fn rules_match_other_spelling_habits() {
    let best = &engine().convert("jong", 5)[0];
    assert_eq!(best.text, "ចង់");
    assert_eq!(best.source, CandidateSource::SimilarSpelling);
}

#[test]
fn tolerates_typing_mistakes() {
    for typed in ["knhim", "knhm", "knhoom"] {
        assert_eq!(engine().convert(typed, 5)[0].text, "ខ្ញុំ", "{typed}");
    }
}

#[test]
fn ambiguous_spellings_give_the_common_word_first() {
    assert_eq!(texts(&engine().convert("der", 2)), ["ដែរ", "ដើរ", "der"]);
}

#[test]
fn completes_unfinished_words() {
    let candidates = engine().convert("cho", 5);
    assert_eq!(candidates[0].text, "ចង់");
    assert_eq!(candidates[0].source, CandidateSource::Completion);
}

#[test]
fn original_text_is_always_offered() {
    for typed in ["Knhom", "wifi", "zzzzzzzzzzzz", "ok!", "ខ្មែរ", "a1b"] {
        let candidates = engine().convert(typed, 3);
        let originals = candidates
            .iter()
            .filter(|c| c.source == CandidateSource::Original);
        assert_eq!(
            originals.map(|c| c.text.as_str()).collect::<Vec<_>>(),
            [typed]
        );
        assert!(candidates.len() <= 4);
    }
    assert!(engine().convert("", 3).is_empty());
}

#[test]
fn english_words_stay_as_typed() {
    for typed in ["game", "Game", "GAME", "play"] {
        let best = &engine().convert(typed, 5)[0];
        assert_eq!(
            (best.text.as_str(), best.source),
            (typed, CandidateSource::Original)
        );
    }
}

#[test]
fn khmer_spellings_win_over_english_words() {
    let candidates = engine().convert("der", 5);
    assert_eq!(candidates[0].text, "ដែរ");
    assert_eq!(candidates.last().unwrap().text, "der");
}

#[test]
fn text_far_from_any_word_stays_as_typed() {
    assert_eq!(engine().convert("zzzzzzzzzzzz", 5)[0].text, "zzzzzzzzzzzz");
}

#[test]
fn finds_words_typed_without_spaces() {
    let best = &engine().convert("knhomtov", 5)[0];
    assert_eq!(best.text, "ខ្ញុំទៅ");
    assert_eq!(best.source, CandidateSource::SeveralWords);
}

#[test]
fn the_word_before_changes_the_order() {
    let engine = engine();
    let mut composition = Composition::new(engine);
    "der".chars().for_each(|c| composition.push(c));
    assert_eq!(composition.candidates_after("game ", 1)[0].text, "ដែរ");
    for before in ["ខ្ញុំ", "ទៅខ្ញុំ ", "abcខ្ញុំ"] {
        assert_eq!(
            composition.candidates_after(before, 1)[0].text,
            "ដើរ",
            "{before}"
        );
    }
}

#[test]
fn sentences_are_converted_together() {
    use SentenceWord::{Fixed, Typed};
    let engine = engine();
    let convert = |words: &[SentenceWord<'_>]| engine.convert_sentence("", words);
    assert_eq!(convert(&[Typed("knhom"), Typed("der")]), ["ខ្ញុំ", "ដើរ"]);
    assert_eq!(convert(&[Typed("tov"), Typed("der")]), ["ទៅ", "ដែរ"]);
    assert_eq!(
        convert(&[Typed("knhom"), Typed("play"), Typed("Game")]),
        ["ខ្ញុំ", "play", "Game"]
    );
    // Picked words never change, but still count as context.
    assert_eq!(convert(&[Fixed("ទៅ"), Typed("der")]), ["ទៅ", "ដែរ"]);
    assert_eq!(convert(&[Fixed("ខ្ញុំ"), Typed("der")]), ["ខ្ញុំ", "ដើរ"]);
    assert!(convert(&[]).is_empty());
}

#[test]
fn capital_letters_do_not_matter() {
    assert_eq!(engine().convert("KnHom", 1)[0].text, "ខ្ញុំ");
}

#[test]
fn text_with_other_characters_is_left_alone() {
    assert_eq!(texts(&engine().convert("tov2", 5)), ["tov2"]);
}

#[test]
fn backspace_restores_the_earlier_state() {
    let engine = engine();
    let mut composition = Composition::new(Arc::clone(&engine));
    for c in "to2v".chars() {
        composition.push(c);
    }
    for expected in ["to2", "to", "t", ""] {
        composition.pop();
        assert_eq!(composition.original(), expected);
        assert_eq!(composition.candidates(5), engine.convert(expected, 5));
    }
    assert_eq!(composition.pop(), None);
    composition.push('t');
    assert_eq!(composition.candidates(5), engine.convert("t", 5));
}

#[test]
fn project_dictionary_examples_convert() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/dictionary");
    let engine = Arc::new(Engine::new(&Dictionary::load(&folder).unwrap()));
    for (typed, khmer) in [("knh", "ខ្ញុំ"), ("tv", "ទៅ"), ("rean", "រៀន")] {
        assert_eq!(engine.convert(typed, 5)[0].text, khmer, "{typed}");
    }
    // `jg` is also typed for two other words, so it only has to be offered.
    let offered = engine.convert("jg", 3);
    assert!(offered.iter().any(|candidate| candidate.text == "ចង់"));
}

/// The best suggestion for `typed` after words that were already converted.
fn best_after(earlier: &[(&str, &str)], gap: &str, typed: &str) -> (String, usize) {
    let words: Vec<EarlierWord> = earlier
        .iter()
        .map(|&(typed, text)| EarlierWord {
            typed: typed.to_owned(),
            text: text.to_owned(),
        })
        .collect();
    let before: String = earlier.iter().map(|&(_, text)| text).collect();
    let mut typing = Typing::new(engine());
    let best = typing
        .candidates(typed, &(before + gap), &words, 5)
        .remove(0);
    (best.text, best.joins)
}

#[test]
fn joins_a_word_typed_with_spaces() {
    let whole = ("ខ្ញុំ".to_owned(), 1);
    assert_eq!(best_after(&[("kn", "kn")], " ", "hom"), whole);
    let from_three = ("ចង់".to_owned(), 2);
    assert_eq!(
        best_after(&[("c", "c"), ("ho", "ho")], "", "ng"),
        from_three
    );
}

#[test]
fn separate_words_stay_separate() {
    let separate = ("ទៅ".to_owned(), 0);
    assert_eq!(best_after(&[("knhom", "ខ្ញុំ")], "", "tov"), separate);
    assert_eq!(best_after(&[], "", "tov"), separate);
}

#[test]
fn an_english_word_stays_before_a_khmer_one() {
    let engine = engine_with(&[
        ("ផង", 5000, "pg"),
        ("បង", 9000, "brong"),
        ("ចាំ", 4000, "jam"),
        ("ប្រចាំ", 9000, "brojam"),
        ("ប្រទេស", 9000, "broteh"),
    ]);
    let after_bro = |engine: &Arc<Engine>, typed: &str| {
        let bro = EarlierWord {
            typed: "bro".to_owned(),
            text: "bro".to_owned(),
        };
        Typing::new(Arc::clone(engine)).candidates(typed, "bro ", &[bro], 5)
    };
    let found = after_bro(&engine, "pg");
    assert_eq!(found[0].text, "ផង");
    assert!(found.iter().all(|candidate| candidate.joins == 0));
    // An exact spelling is offered, but does not come first.
    let found = after_bro(&engine, "jam");
    assert_eq!((found[0].text.as_str(), found[0].joins), ("ចាំ", 0));
    assert!(found.iter().any(|c| c.text == "ប្រចាំ" && c.joins == 1));
    // Alone, these letters are not a word.
    let found = after_bro(&engine, "teh");
    assert_eq!((found[0].text.as_str(), found[0].joins), ("ប្រទេស", 1));
    // The user wanted it before.
    let mut engine = engine;
    set_picks(&mut engine, &[("brojam", "ប្រចាំ", 1)]);
    assert_eq!(after_bro(&engine, "jam")[0].text, "ប្រចាំ");
}

#[test]
fn capital_letters_are_not_pieces() {
    assert_eq!(best_after(&[("Kn", "Kn")], " ", "hom").1, 0);
    assert_eq!(best_after(&[("kn", "kn")], " ", "Hom").1, 0);
}

#[test]
fn typing_gives_the_same_with_and_without_earlier_letters() {
    let earlier = [EarlierWord {
        typed: "kn".to_owned(),
        text: "kn".to_owned(),
    }];
    let mut reused = Typing::new(engine());
    for typed in ["h", "ho", "hom", "ho", "tov", ""] {
        assert_eq!(
            reused.candidates(typed, "kn ", &earlier, 5),
            Typing::new(engine()).candidates(typed, "kn ", &earlier, 5),
            "{typed}"
        );
    }
}

/// An engine that only knows these words with their frequency and spelling.
fn engine_with(entries: &[(&str, u32, &str)]) -> Arc<Engine> {
    let entries: Vec<_> = entries
        .iter()
        .map(|&(k, f, l)| (k, f, l, "variant"))
        .collect();
    engine_with_kinds(&entries)
}

fn engine_with_kinds(entries: &[(&str, u32, &str, &str)]) -> Arc<Engine> {
    let mut words = "khmer\tfrequency\tsource\tstatus\n".to_owned();
    let mut spellings = "latin\tkhmer\tkind\tsource\tstatus\n".to_owned();
    for (khmer, frequency, latin, kind) in entries {
        words += &format!("{khmer}\t{frequency}\ttest\tverified\n");
        spellings += &format!("{latin}\t{khmer}\t{kind}\ttest\tverified\n");
    }
    let dictionary = Dictionary::parse(DictionaryFiles {
        words: &words,
        spellings: &spellings,
        rules: "typed\tknown\tcost\tsource\tstatus\na\to\t1\ttest\tverified\n",
        pairs: "first\tsecond\tcount\tsource\n",
        english: "",
        sources: "[test]\nname = \"Test\"\nlicense = \"CC0-1.0\"\nversion = \"1\"\n",
    })
    .unwrap();
    Arc::new(Engine::new(&dictionary))
}

#[test]
fn an_exact_spelling_beats_a_more_common_word() {
    let engine = engine_with(&[("ខ្ញុំ", 850, "nhom"), ("ញ៉ាំ", 30, "nham")]);
    assert_eq!(texts(&engine.convert("nham", 2))[..2], ["ញ៉ាំ", "ខ្ញុំ"]);
    assert_eq!(engine.convert("nhom", 2)[0].text, "ខ្ញុំ");
}

#[test]
fn a_known_compound_helps_to_choose_its_last_word() {
    let engine = engine_with(&[
        ("ទៅ", 500, "tov"),
        ("ដែរ", 400, "der"),
        ("ដើរ", 50, "der"),
        ("ទៅដើរ", 4000, "tovder"),
    ]);
    let earlier = [EarlierWord {
        typed: "tov".to_owned(),
        text: "ទៅ".to_owned(),
    }];
    let mut typing = Typing::new(engine);
    assert_eq!(typing.candidates("der", "", &[], 5)[0].text, "ដែរ");
    let best = typing.candidates("der", "ទៅ", &earlier, 5).remove(0);
    assert_eq!((best.text.as_str(), best.joins), ("ដើរ", 0));
}

#[test]
fn guessed_spellings_work_but_real_ones_win() {
    let engine = engine_with_kinds(&[
        ("ដែរ", 100, "der", "variant"),
        ("ដើរ", 110, "der", "guess"),
        ("ភាគី", 100, "pheaki", "guess"),
    ]);
    assert_eq!(texts(&engine.convert("der", 2))[..2], ["ដែរ", "ដើរ"]);
    let best = &engine.convert("pheaki", 2)[0];
    assert_eq!(best.text, "ភាគី");
    assert_eq!(best.source, CandidateSource::SimilarSpelling);
}

/// The small dictionary together with words of the user.
fn engine_with_own(words: &[(&str, &[&str])]) -> Arc<Engine> {
    let mut engine = engine();
    set_own_words(&mut engine, words);
    engine
}

fn set_own_words(engine: &mut Arc<Engine>, words: &[(&str, &[&str])]) {
    let words: Vec<OwnWord> = words
        .iter()
        .map(|(latin, khmer)| OwnWord::new(latin, khmer).unwrap())
        .collect();
    Arc::get_mut(engine).unwrap().set_own_words(&words);
}

#[test]
fn own_words_come_first_in_the_order_of_the_user() {
    // `tov` is a known spelling, `game` an English word, `zz` nothing at all.
    let engine = engine_with_own(&[
        ("tov", &["តូវ", "ដើរ", "ទៅ"]),
        ("game", &["ហ្គេម"]),
        ("zz", &["ណាស់"]),
    ]);
    assert_eq!(texts(&engine.convert("tov", 5))[..3], ["តូវ", "ដើរ", "ទៅ"]);
    for (typed, khmer) in [("tov", "តូវ"), ("game", "ហ្គេម"), ("ZZ", "ណាស់")]
    {
        let best = &engine.convert(typed, 5)[0];
        assert_eq!(best.text, khmer);
        assert_eq!(best.source, CandidateSource::OwnWord);
    }
    // The original is still offered, and each text only once.
    let candidates = engine.convert("tov", 5);
    assert_eq!(texts(&candidates).last(), Some(&"tov"));
    assert_eq!(candidates.iter().filter(|c| c.text == "ទៅ").count(), 1);
}

#[test]
fn own_words_work_in_sentences_and_as_context() {
    use SentenceWord::{Fixed, Typed};
    let engine = engine_with_own(&[("me", &["ខ្ញុំ", "ទៅ"]), ("bong", &["បងប្រុស"])]);
    let convert = |words: &[SentenceWord<'_>]| engine.convert_sentence("", words);
    // After the own spelling of a known word, the next word still fits it.
    assert_eq!(convert(&[Typed("me"), Typed("der")]), ["ខ្ញុំ", "ដើរ"]);
    assert_eq!(
        convert(&[Typed("bong"), Typed("tov"), Typed("me")]),
        ["បងប្រុស", "ទៅ", "ខ្ញុំ"]
    );
    // Another choice of the user is still kept.
    assert_eq!(convert(&[Fixed("ទៅ"), Typed("der")]), ["ទៅ", "ដែរ"]);
}

#[test]
fn own_words_can_be_misspelled_completed_and_joined() {
    let engine = engine_with_own(&[("sokha", &["សុខា"])]);
    for typed in ["sokh", "sokhaa", "skha"] {
        let candidates = engine.convert(typed, 5);
        assert!(texts(&candidates).contains(&"សុខា"), "{typed}");
    }
    assert_eq!(engine.convert("sokhatov", 5)[0].text, "សុខាទៅ");

    let earlier = [EarlierWord {
        typed: "so".to_owned(),
        text: "so".to_owned(),
    }];
    let mut typing = Typing::new(engine);
    let best = typing.candidates("kha", "so ", &earlier, 5).remove(0);
    assert_eq!((best.text.as_str(), best.joins), ("សុខា", 1));
}

#[test]
fn own_words_do_not_change_other_words() {
    let plain = engine();
    let engine = engine_with_own(&[("zokha", &["សុខា"]), ("zz", &["ណាស់", "ទៅ"])]);
    for typed in ["knhom", "jong", "der", "cho", "game", "knhomtov"] {
        assert_eq!(engine.convert(typed, 1), plain.convert(typed, 1), "{typed}");
    }
}

#[test]
fn own_words_can_be_changed_and_removed() {
    let plain = engine();
    let mut engine = engine();
    let inputs = [
        "", "k", "knh", "knhom", "knho", "der", "derr", "tov", "to", "zz", "abc",
    ];
    let words: [&[(&str, &[&str])]; 4] = [
        &[("knhom", &["ទៅ", "ណាស់"]), ("knhomm", &["ណាស់"])],
        &[("k", &["ណាស់"]), ("der", &["ដើរ"]), ("abc", &["តូវ", "ណាស់"])],
        &[("abcd", &["តូវ"]), ("abc", &["ដែរ"]), ("knhom", &["តូវ"])],
        &[],
    ];
    for own in words {
        set_own_words(&mut engine, own);
        // The same as if these had been the first own words.
        let fresh = engine_with_own(own);
        for typed in inputs {
            assert_eq!(engine.convert(typed, 9), fresh.convert(typed, 9), "{typed}");
        }
    }
    for typed in inputs {
        assert_eq!(engine.convert(typed, 9), plain.convert(typed, 9), "{typed}");
    }
}

fn set_picks(engine: &mut Arc<Engine>, picks: &[(&str, &str, u8)]) {
    let picks = picks
        .iter()
        .map(|&(typed, text, times)| Pick::new(typed, text, times).unwrap())
        .collect();
    Arc::get_mut(engine).unwrap().set_picks(picks);
}

#[test]
fn a_picked_word_comes_first_for_the_same_letters_only() {
    let plain = engine();
    let mut engine = engine();
    // A known spelling, a beginning, several words and an English word.
    let picks = [
        ("der", "ដើរ", 1),
        ("cho", "ដែរ", 1),
        ("k", "ខ្ញុំ", 1),
        ("game", "ចង់", 1),
        ("tovder", "ទៅដើរ", 1),
    ];
    set_picks(&mut engine, &picks);
    for typed in ["der", "Der", "k", "game", "tovder"] {
        let wanted = picks.iter().find(|p| p.0 == typed.to_lowercase()).unwrap();
        assert_eq!(engine.convert(typed, 5)[0].text, wanted.1, "{typed}");
    }
    // A text that does not fit the letters is never made up.
    for typed in ["cho", "derr", "de", "tov", "knhom"] {
        assert_eq!(engine.convert(typed, 5), plain.convert(typed, 5), "{typed}");
    }
    set_picks(&mut engine, &[]);
    assert_eq!(engine.convert("der", 5), plain.convert("der", 5));
}

#[test]
fn letters_can_be_picked_to_stay_as_typed() {
    let mut engine = engine();
    assert_eq!(engine.convert("tov", 5)[0].text, "ទៅ");
    set_picks(&mut engine, &[("tov", "tov", 1)]);
    let candidates = engine.convert("tov", 5);
    assert_eq!(texts(&candidates)[..2], ["tov", "ទៅ"]);
    let sentence = [SentenceWord::Typed("knhom"), SentenceWord::Typed("tov")];
    assert_eq!(engine.convert_sentence("", &sentence), ["ខ្ញុំ", "tov"]);
}

#[test]
fn the_word_before_counts_less_the_more_often_a_word_was_picked() {
    // After ខ្ញុំ the dictionary strongly expects ដើរ.
    let mut engine = engine();
    let best = |engine: &Arc<Engine>| {
        let mut typing = Typing::new(Arc::clone(engine));
        typing.candidates("der", "ខ្ញុំ", &[], 5).remove(0).text
    };
    assert_eq!(best(&engine), "ដើរ");
    set_picks(&mut engine, &[("der", "ដែរ", 1)]);
    assert_eq!(engine.convert("der", 5)[0].text, "ដែរ");
    set_picks(&mut engine, &[("der", "ដែរ", Pick::MAX_TIMES)]);
    assert_eq!(best(&engine), "ដែរ");
}

#[test]
fn own_words_win_against_picks() {
    let mut engine = engine_with_own(&[("der", &["ទៅ", "ណាស់"])]);
    set_picks(&mut engine, &[("der", "ដើរ", 3)]);
    assert_eq!(texts(&engine.convert("der", 5))[..2], ["ទៅ", "ណាស់"]);
}

#[test]
fn a_picked_word_can_be_typed_in_pieces_again() {
    let mut engine = engine_with(&[
        ("ទៅ", 5000, "tov"),
        ("ដែរ", 4000, "der"),
        ("ទូដេរ", 1, "tovder"),
    ]);
    let earlier = [EarlierWord {
        typed: "tov".to_owned(),
        text: "ទៅ".to_owned(),
    }];
    let best = |engine: &Arc<Engine>| {
        let mut typing = Typing::new(Arc::clone(engine));
        typing.candidates("der", "ទៅ", &earlier, 5).remove(0)
    };
    assert_eq!(best(&engine).text, "ដែរ");
    set_picks(&mut engine, &[("tovder", "ទូដេរ", 1)]);
    let joined = best(&engine);
    assert_eq!((joined.text.as_str(), joined.joins), ("ទូដេរ", 1));
}

#[test]
fn a_repeated_word_offers_the_sign_for_it() {
    let mut typing = Typing::new(engine());
    let mut offers = |typed: &str, before: &str, limit| {
        let found = typing.candidates(typed, before, &[], limit);
        found.into_iter().map(|c| c.text).collect::<Vec<_>>()
    };
    assert_eq!(offers("tov", "ខ្ញុំទៅ", 5)[..2], ["ទៅ", "ៗ"]);
    for before in ["", "ខ្ញុំ", "ទៅ ", "ទៅៗ", "ទៅ។"] {
        let found = offers("tov", before, 5);
        assert!(found.iter().all(|text| text != "ៗ"), "{before}");
    }
    // The list does not get longer, and keeps the typed letters.
    assert_eq!(offers("der", "ដែរ", 2).len(), 3);
    assert!(offers("der", "ដែរ", 2).contains(&"der".to_owned()));
}

#[test]
fn a_number_decides_between_words_like_a_number_word() {
    let dictionary = Dictionary::parse(DictionaryFiles {
        words: "khmer\tfrequency\tsource\tstatus\n\
                អ្នក\t900\ttest\tverified\n\
                នាក់\t300\ttest\tverified\n\
                បី\t100\ttest\tverified\n",
        spellings: "latin\tkhmer\tkind\tsource\tstatus\n\
                    neak\tអ្នក\tvariant\ttest\tverified\n\
                    neak\tនាក់\tvariant\ttest\tverified\n\
                    bei\tបី\tvariant\ttest\tverified\n",
        rules: "typed\tknown\tcost\tsource\tstatus\n",
        pairs: "first\tsecond\tcount\tsource\n\
                បី\tនាក់\t80\ttest\n",
        english: "",
        sources: "[test]\nname = \"Test\"\nlicense = \"CC0-1.0\"\nversion = \"1\"\n",
    })
    .unwrap();
    let engine = Arc::new(Engine::new(&dictionary));
    let mut typing = Typing::new(Arc::clone(&engine));
    let mut first = |before: &str| typing.candidates("neak", before, &[], 5).remove(0).text;
    for before in ["បី", "3", "3 ", "មាន ១២", "1,500 "] {
        assert_eq!(first(before), "នាក់", "{before}");
    }
    for before in ["", "3។", "MP3 ", "3 ok "] {
        assert_eq!(first(before), "អ្នក", "{before}");
    }
    let sentence = [SentenceWord::Typed("neak"), SentenceWord::Typed("bei")];
    assert_eq!(engine.convert_sentence("3 ", &sentence), ["នាក់", "បី"]);
}

#[test]
fn whole_texts_keep_everything_that_is_not_khmer() {
    let engine = engine();
    for (text, expected) in [
        ("knhom tov", "ខ្ញុំទៅ"),
        ("knhom  tov.\r\nknhom chong!", "ខ្ញុំ ទៅ។\r\nខ្ញុំចង់!"),
        ("knhom play game, tov (tov.)", "ខ្ញុំ play game, ទៅ (ទៅ។)"),
        ("tov 3 tov 2026.", "ទៅ 3 ទៅ 2026."),
        ("ខ្ញុំtov tov", "ខ្ញុំទៅទៅ"),
        ("tov... a@b.com MP3 1,500", "ទៅ... a@b.com MP3 1,500"),
        ("ខ្ញុំទៅ។ 25", "ខ្ញុំទៅ។ 25"),
        ("", ""),
    ] {
        assert_eq!(engine.convert_text(text, false).text, expected, "{text}");
    }
    let numbers = engine.convert_text("tov 1,500 MP3 10:30", true);
    assert_eq!(numbers.text, "ទៅ ១,៥០០ MP3 ១០:៣០");
    let changes = numbers.changes.iter();
    let changes: Vec<_> = changes
        .map(|c| (&numbers.text[c.place.clone()], c.typed.as_str(), c.is_sign))
        .collect();
    assert_eq!(
        changes,
        [
            ("ទៅ", "tov", false),
            ("១", "1", true),
            ("៥០០", "500", true),
            ("១០", "10", true),
            ("៣០", "30", true),
        ]
    );
    // As in a sentence, the words are chosen together.
    assert_eq!(engine.convert_text("knhom der", false).text, "ខ្ញុំដើរ");
}

#[test]
fn short_chat_words_stay_as_typed() {
    let dictionary = Dictionary::parse(DictionaryFiles {
        words: "khmer\tfrequency\tsource\tstatus\n\
                នៅ\t900\ttest\tverified\n\
                អក\t500\ttest\tverified\n\
                អូខេ\t2\ttest\tverified\n",
        spellings: "latin\tkhmer\tkind\tsource\tstatus\n\
                    no\tនៅ\tvariant\ttest\tverified\n\
                    nov\tនៅ\tvariant\ttest\tverified\n\
                    ok\tអក\tvariant\ttest\tverified\n\
                    ok\tអូខេ\tvariant\ttest\tverified\n",
        rules: "typed\tknown\tcost\tsource\tstatus\n",
        pairs: "first\tsecond\tcount\tsource\n\
                អក\tនៅ\t400\ttest\n",
        english: "ok\nno\n",
        sources: "[test]\nname = \"Test\"\nlicense = \"CC0-1.0\"\nversion = \"1\"\n",
    })
    .unwrap();
    let mut engine = Arc::new(Engine::new(&dictionary));
    let find = |engine: &Arc<Engine>, typed: &str| {
        let found = engine.convert(typed, 5);
        found.into_iter().map(|c| c.text).collect::<Vec<_>>()
    };
    assert_eq!(find(&engine, "ok")[..3], ["ok", "អូខេ", "អក"]);
    assert_eq!(find(&engine, "Ok")[0], "Ok");
    assert_eq!(find(&engine, "no")[0], "no");
    assert_eq!(find(&engine, "nov")[0], "នៅ");

    // What the user wants counts more.
    let change = |engine: &mut Arc<Engine>, picks, own: &[OwnWord]| {
        let engine = Arc::get_mut(engine).unwrap();
        engine.set_picks(picks);
        engine.set_own_words(own);
    };
    change(&mut engine, vec![Pick::new("no", "នៅ", 1).unwrap()], &[]);
    assert_eq!(find(&engine, "no")[0], "នៅ");
    change(&mut engine, vec![], &[OwnWord::new("ok", &["អក"]).unwrap()]);
    assert_eq!(find(&engine, "ok")[0], "អក");
}

/// Always proposes the same text, and is very sure.
#[derive(Debug)]
struct Sure(&'static str);

impl SentenceReader for Sure {
    fn read(&self, _typed: &str, ours: &str) -> Vec<Advice> {
        let advice = |text: &str, cost| Advice {
            text: text.to_owned(),
            cost,
        };
        vec![advice(ours, 50.0), advice(self.0, 1.0)]
    }

    fn compare(&self, _typed: &str, _texts: &[&str]) -> Vec<Advice> {
        Vec::new()
    }
}

fn advised_engine(reader: impl SentenceReader + 'static) -> Engine {
    let mut engine = Arc::into_inner(engine()).unwrap();
    engine.set_reader(Some(Arc::new(reader)));
    engine
}

fn sentence_of(engine: Engine, typed: &str) -> Vec<String> {
    let words: Vec<_> = typed.split(' ').map(SentenceWord::Typed).collect();
    Arc::new(engine).convert_sentence("", &words)
}

#[test]
fn a_reader_changes_the_words_of_a_sentence() {
    assert_eq!(
        sentence_of(advised_engine(Sure("")), "knhom der"),
        ["ខ្ញុំ", "ដើរ"]
    );
    let engine = advised_engine(Sure("ខ្ញុំ ដែរ"));
    assert_eq!(sentence_of(engine, "knhom der"), ["ខ្ញុំ", "ដែរ"]);
    // Also words that the dictionary does not have.
    let engine = advised_engine(Sure("ខ្ញុំរៀន"));
    assert_eq!(sentence_of(engine, "knhom rean"), ["ខ្ញុំ", "រៀន"]);
}

#[test]
fn the_user_decides_before_a_reader() {
    let mut engine = advised_engine(Sure("ខ្ញុំដែរ"));
    engine.set_picks(vec![Pick::new("der", "ដើរ", 1).unwrap()]);
    assert_eq!(sentence_of(engine, "knhom der"), ["ខ្ញុំ", "ដើរ"]);

    let mut engine = advised_engine(Sure("ខ្ញុំដែរ"));
    engine.set_own_words(&[OwnWord::new("der", &["ចង់"]).unwrap()]);
    assert_eq!(sentence_of(engine, "knhom der"), ["ខ្ញុំ", "ចង់"]);

    let words = [
        SentenceWord::Typed("knhom"),
        SentenceWord::Chosen {
            typed: "der",
            text: "ដើរ",
        },
    ];
    let engine = Arc::new(advised_engine(Sure("ខ្ញុំដែរ")));
    assert_eq!(engine.convert_sentence("", &words), ["ខ្ញុំ", "ដើរ"]);
}

#[test]
fn a_reader_does_not_change_names_and_shortcuts() {
    let engine = advised_engine(Sure("ចង់ដែរ"));
    assert_eq!(sentence_of(engine, "Play der"), ["Play", "ដែរ"]);
    let engine = advised_engine(Sure("ចង់ដែរ"));
    assert_eq!(sentence_of(engine, "knh der"), ["ខ្ញុំ", "ដែរ"]);
    // Latin letters stay as typed or become Khmer. They are never respelled.
    let engine = advised_engine(Sure("ខ្ញុំ gme"));
    assert_eq!(sentence_of(engine, "knhom game"), ["ខ្ញុំ", "game"]);
}

/// Has no opinion, and remembers what it was asked.
#[derive(Debug, Default, Clone)]
struct Silent(Arc<Mutex<Vec<String>>>);

impl SentenceReader for Silent {
    fn read(&self, typed: &str, _ours: &str) -> Vec<Advice> {
        self.0.lock().unwrap().push(typed.to_owned());
        Vec::new()
    }

    fn compare(&self, _typed: &str, _texts: &[&str]) -> Vec<Advice> {
        Vec::new()
    }
}

#[test]
fn a_reader_gets_a_few_latin_words_at_once() {
    let silent = Silent::default();
    let engine = Arc::new(advised_engine(silent.clone()));
    let mut words = vec![SentenceWord::Typed("tov"); 9];
    words.extend([
        SentenceWord::Fixed("?"),
        SentenceWord::Typed("knhom"),
        SentenceWord::Fixed("ខ្ញុំ"),
        SentenceWord::Fixed("5"),
    ]);
    let texts = engine.convert_sentence("", &words);
    assert_eq!(texts[8..], ["ទៅ", "?", "ខ្ញុំ", "ខ្ញុំ", "5"]);
    let eight = ["tov"; 8].join(" ");
    assert_eq!(*silent.0.lock().unwrap(), [eight.as_str(), "tov", "knhom"]);
}

#[test]
fn a_reader_puts_a_suggestion_first() {
    let suggest = |text: &'static str| {
        let engine = Arc::new(advised_engine(Sure(text)));
        let earlier = EarlierWord {
            typed: "knhom".to_owned(),
            text: "ខ្ញុំ".to_owned(),
        };
        let mut typing = Typing::new(Arc::clone(&engine));
        let mut candidates = typing.candidates("der", "ខ្ញុំ", &[], 2);
        assert_eq!(texts(&candidates), ["ដើរ", "ដែរ", "der"]);
        engine.advise(&mut candidates, typing.word(), "ខ្ញុំ", &[earlier], 2);
        candidates
    };
    assert_eq!(texts(&suggest("ខ្ញុំដែរ")), ["ដែរ", "ដើរ", "der"]);
    // A new one takes the place of the last one. The original always stays.
    assert_eq!(texts(&suggest("ខ្ញុំទៅ")), ["ទៅ", "ដើរ", "der"]);
    assert_eq!(texts(&suggest("ខ្ញុំ der")), ["der", "ដើរ", "ដែរ"]);
}

/// Knows how much some words sound like the typed letters.
#[derive(Debug)]
struct Listener(&'static [(&'static str, f32)]);

impl SentenceReader for Listener {
    fn read(&self, _typed: &str, _ours: &str) -> Vec<Advice> {
        Vec::new()
    }

    fn compare(&self, _typed: &str, _texts: &[&str]) -> Vec<Advice> {
        let advice = |&(text, cost): &(&str, f32)| Advice {
            text: text.to_owned(),
            cost,
        };
        self.0.iter().map(advice).collect()
    }
}

fn heard(mut engine: Engine, typed: &str, known: &'static [(&'static str, f32)]) -> Vec<String> {
    engine.set_reader(Some(Arc::new(Listener(known))));
    let engine = Arc::new(engine);
    let mut typing = Typing::new(Arc::clone(&engine));
    let mut candidates = typing.candidates(typed, "", &[], 5);
    engine.advise(&mut candidates, typing.word(), "", &[], 3);
    candidates.into_iter().map(|c| c.text).collect()
}

#[test]
fn suggestions_after_the_first_sound_like_the_word() {
    let plain = || Arc::into_inner(engine()).unwrap();
    let near = &[("ចង់", 1.0), ("ទៅ", 2.0), ("គគ", 0.0)];
    // Words that nobody knows are not suggested.
    assert_eq!(heard(plain(), "der", near), ["ដែរ", "ចង់", "ទៅ", "der"]);
    // Without an opinion, the order stays.
    assert_eq!(heard(plain(), "der", &[]), ["ដែរ", "ដើរ", "der"]);
}

#[test]
fn a_picked_word_stays_even_if_it_sounds_different() {
    let mut picked = Arc::into_inner(engine()).unwrap();
    picked.set_picks(vec![Pick::new("der", "ដើរ", 1).unwrap()]);
    let near = &[("ដែរ", 1.0), ("ចង់", 1.0), ("ទៅ", 1.0), ("ខ្ញុំ", 1.0)];
    assert_eq!(heard(picked, "der", near)[0], "ដើរ");
}

fn corrections(words: &[(&str, &str)]) -> Vec<Correction> {
    let words = words.iter();
    words
        .map(|(latin, text)| Correction::new(latin, text).unwrap())
        .collect()
}

#[test]
fn corrected_words_come_first_but_the_user_wins() {
    let mut engine = engine();
    let first = |engine: &Arc<Engine>, typed: &str| engine.convert(typed, 5).remove(0).text;
    let change = |engine: &mut Arc<Engine>, change: &dyn Fn(&mut Engine)| {
        change(Arc::get_mut(engine).unwrap());
    };
    let before = ["der", "zuzu", "tov", "game"].map(|typed| texts_of(&engine, typed));

    // `zuzu` and its word are not in the dictionary at all.
    let words = [
        ("der", "ដើរ"),
        ("zuzu", "ស៊ូស៊ូ"),
        ("tov", "tov"),
        ("game", "ហ្គេម"),
    ];
    change(&mut engine, &|e| e.set_corrections(corrections(&words)));
    for (typed, text) in words {
        assert_eq!(first(&engine, typed), text);
    }
    assert_eq!(first(&engine, "Der"), "ដើរ");
    assert_eq!(first(&engine, "knhom"), "ខ្ញុំ");

    // The user has the last word, in any order of loading.
    let pick = || vec![Pick::new("der", "ដែរ", 1).unwrap()];
    change(&mut engine, &|e| e.set_picks(pick()));
    assert_eq!(first(&engine, "der"), "ដែរ");
    let own = [OwnWord::new("zuzu", &["ចង់"]).unwrap()];
    change(&mut engine, &|e| e.set_own_words(&own));
    assert_eq!(first(&engine, "zuzu"), "ចង់");
    change(&mut engine, &|e| e.set_corrections(corrections(&words)));
    assert_eq!(first(&engine, "zuzu"), "ចង់");
    assert_eq!(first(&engine, "game"), "ហ្គេម");

    // Everything is as before when they are gone.
    change(&mut engine, &|e| {
        e.set_corrections(Vec::new());
        e.set_own_words(&[]);
        e.set_picks(Vec::new());
    });
    let after = ["der", "zuzu", "tov", "game"].map(|typed| texts_of(&engine, typed));
    assert_eq!(after, before);
}

fn texts_of(engine: &Arc<Engine>, typed: &str) -> Vec<String> {
    let found = engine.convert(typed, 5).into_iter();
    found.map(|candidate| candidate.text).collect()
}

#[test]
fn a_reader_does_not_undo_a_correction() {
    let mut engine = advised_engine(Sure("ទៅដែរ"));
    assert_eq!(sentence_of(engine, "tov der"), ["ទៅ", "ដែរ"]);
    engine = advised_engine(Sure("ទៅដែរ"));
    engine.set_corrections(corrections(&[("der", "ដើរ")]));
    assert_eq!(sentence_of(engine, "tov der"), ["ទៅ", "ដើរ"]);
    // `ខ្ញុំដើរ` is known, so a neighbour can still ask for the other word.
    engine = advised_engine(Sure("ខ្ញុំដើរ"));
    engine.set_corrections(corrections(&[("der", "ដែរ")]));
    assert_eq!(sentence_of(engine, "knhom der"), ["ខ្ញុំ", "ដើរ"]);
    // Nothing is known about a new word, so it is simply used.
    engine = advised_engine(Sure("ខ្ញុំដើរ"));
    engine.set_corrections(corrections(&[("der", "ឌែរ")]));
    assert_eq!(sentence_of(engine, "knhom der"), ["ខ្ញុំ", "ឌែរ"]);
}
