//! Consistent Unicode encoding for modern Khmer.
//!
//! The same Khmer word can be stored as different character sequences that look
//! identical. Dictionary lookups need exactly one, so all Khmer text goes
//! through [`normalize`].
//!
//! The rules follow Unicode Technical Note 61, "Khmer Encoding Structure"
//! (<https://www.unicode.org/notes/tn61/>), and its reference implementation
//! `khnormal`, Copyright (c) 2021-2024 SIL Global, MIT License. See
//! `THIRD_PARTY_NOTICES.md`. Differences from `khnormal`:
//!
//! - Only modern Khmer is supported, not Middle Khmer.
//! - Whether a shifter moves below the base is decided by the note's written
//!   rule: the cluster has a strong consonant and no BA.
//! - The vowel U rule applies only directly after the consonants. Other
//!   positions need several vowels in one syllable, which modern Khmer rejects.

use std::fmt;

const BA: char = '\u{1794}';
const DA: char = '\u{178A}';
const TA: char = '\u{178F}';
const RO: char = '\u{179A}';
const VOWEL_AA: char = '\u{17B6}';
const VOWEL_II: char = '\u{17B8}';
const VOWEL_U: char = '\u{17BB}';
const VOWEL_OE: char = '\u{17BE}';
const VOWEL_E: char = '\u{17C1}';
const VOWEL_OO: char = '\u{17C4}';
const NIKAHIT: char = '\u{17C6}';
const MUUSIKATOAN: char = '\u{17C9}';
const TRIISAP: char = '\u{17CA}';
const ROBAT: char = '\u{17CC}';
const SAMYOK: char = '\u{17D0}';
/// Marks the next letter as a subscript.
const COENG: char = '\u{17D2}';
const REPEAT: char = '\u{17D7}';
const ATTHACAN: char = '\u{17DD}';
const ZWNJ: char = '\u{200C}';

/// Character classes, declared in the order they are stored in a syllable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Class {
    Other,
    Base,
    Robat,
    Coeng,
    Shifter,
    Joiner,
    VowelBefore,
    VowelBelow,
    VowelAbove,
    VowelAfter,
    Sign,
    FinalSign,
}

fn classify(c: char) -> Class {
    match c {
        '\u{1780}'..='\u{17A2}' | '\u{17A5}'..='\u{17B3}' => Class::Base,
        ROBAT => Class::Robat,
        COENG => Class::Coeng,
        MUUSIKATOAN | TRIISAP => Class::Shifter,
        ZWNJ => Class::Joiner,
        VOWEL_AA => Class::VowelAfter,
        '\u{17B7}'..='\u{17BA}' => Class::VowelAbove,
        '\u{17BB}'..='\u{17BD}' => Class::VowelBelow,
        '\u{17BE}'..='\u{17C5}' => Class::VowelBefore,
        NIKAHIT | '\u{17CB}' | '\u{17CD}'..='\u{17D1}' | '\u{17D3}' | ATTHACAN => Class::Sign,
        '\u{17C7}' | '\u{17C8}' => Class::FinalSign,
        _ => Class::Other,
    }
}

fn is_base(c: char) -> bool {
    classify(c) == Class::Base
}

/// Consonants that make a cluster "strong" (sonority levels 1-4, without BA).
fn is_strong_consonant(c: char) -> bool {
    matches!(c,
        '\u{1780}'..='\u{1783}' | '\u{1785}'..='\u{1788}' | '\u{178A}'..='\u{178D}'
        | '\u{178F}'..='\u{1792}' | '\u{1795}'..='\u{1797}' | '\u{179E}'..='\u{17A0}'
        | '\u{17A2}')
}

/// True when the consonants of a syllable make TRIISAP, not MUUSIKATOAN, the
/// shifter that is drawn below the base.
fn is_strong_cluster(cluster: &[char]) -> bool {
    cluster.iter().any(|&c| is_strong_consonant(c)) && !cluster.contains(&BA)
}

/// True when the text starts with a sign drawn above the base.
fn starts_with_above_vowel(rest: &[char]) -> bool {
    match rest.first() {
        Some('\u{17B7}'..='\u{17BA}' | &VOWEL_OE | &ATTHACAN) => true,
        Some(&VOWEL_AA) => rest.get(1) == Some(&NIKAHIT),
        _ => false,
    }
}

/// Returns `text` with every Khmer syllable stored in its one agreed form.
///
/// The result looks the same as the input. Spelling mistakes are kept: use
/// [`check_word`] to find them. Text that is not Khmer is unchanged.
///
/// ```
/// use niyeay_dictionary::khmer::normalize;
/// // Subscript DA and subscript TA look identical, so TA is always stored.
/// assert_eq!(normalize("\u{178E}\u{17D2}\u{178A}"), "\u{178E}\u{17D2}\u{178F}");
/// ```
#[must_use]
pub fn normalize(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut classes: Vec<Class> = chars.iter().map(|&c| classify(c)).collect();
    for i in 1..chars.len() {
        if chars[i - 1] == COENG && classes[i] == Class::Base {
            classes[i] = Class::Coeng;
        }
    }

    let mut output = String::with_capacity(text.len());
    let mut start = 0;
    while start < chars.len() {
        if classes[start] != Class::Base {
            output.push(chars[start]);
            start += 1;
            continue;
        }
        let length = classes[start + 1..]
            .iter()
            .take_while(|&&class| class > Class::Base)
            .count();
        let end = start + 1 + length;
        let mut order: Vec<usize> = (start..end).collect();
        order.sort_by_key(|&i| classes[i]); // stable: equal classes keep their order
        let syllable = order.into_iter().map(|i| chars[i]).collect();
        output.extend(normalize_syllable(syllable));
        start = end;
    }
    output
}

/// Replaces look-alike sequences in one syllable that is already sorted.
fn normalize_syllable(syllable: Vec<char>) -> Vec<char> {
    let mut s = drop_characters_after_coeng(syllable);

    // OE + AA looks like OO + II.
    for i in 1..s.len() {
        if s[i - 1] == VOWEL_OE && s[i] == VOWEL_AA {
            s[i - 1] = VOWEL_OO;
            s[i] = VOWEL_II;
        }
    }
    combine_split_vowel(&mut s, VOWEL_II, VOWEL_OE);
    combine_split_vowel(&mut s, VOWEL_AA, VOWEL_OO);
    for i in 1..s.len() {
        if s[i - 1] == VOWEL_OE && s[i] == VOWEL_U {
            s.swap(i - 1, i);
        }
    }
    replace_u_with_shifter(&mut s);
    put_subscript_ro_last(&mut s);
    for i in 1..s.len() {
        if s[i - 1] == COENG && s[i] == DA {
            s[i] = TA;
        }
    }
    s
}

/// Removes repeated COENG and invisible joiners typed after a COENG.
fn drop_characters_after_coeng(syllable: Vec<char>) -> Vec<char> {
    let mut result: Vec<char> = Vec::with_capacity(syllable.len());
    for c in syllable {
        if result.last() == Some(&COENG) && matches!(c, COENG | ZWNJ) {
            continue;
        }
        result.push(c);
    }
    result
}

/// Joins a vowel typed in two halves, E + `second`, into `combined`. One vowel
/// drawn below the base may sit between the halves.
fn combine_split_vowel(s: &mut Vec<char>, second: char, combined: char) {
    let mut i = 0;
    while i < s.len() {
        if s[i] == VOWEL_E {
            let has_below = s
                .get(i + 1)
                .is_some_and(|&c| classify(c) == Class::VowelBelow);
            let second_at = i + 1 + usize::from(has_below);
            if s.get(second_at) == Some(&second) {
                s[i] = combined;
                s.remove(second_at);
            }
        }
        i += 1;
    }
}

/// A shifter drawn below the base looks like the vowel U. When U is followed by
/// a sign above the base, the shifter was meant.
fn replace_u_with_shifter(s: &mut [char]) {
    let Some(u) = s.iter().position(|&c| classify(c) > Class::Coeng) else {
        return;
    };
    let followed_by_above = starts_with_above_vowel(&s[u + 1..]) || s.get(u + 1) == Some(&SAMYOK);
    if s[u] == VOWEL_U && s[u - 1] != COENG && followed_by_above {
        s[u] = if is_strong_cluster(&s[..u]) {
            TRIISAP
        } else {
            MUUSIKATOAN
        };
    }
}

/// Subscript RO is drawn in front, so its typing order is invisible. It is
/// stored after the other subscript.
fn put_subscript_ro_last(s: &mut [char]) {
    let mut i = 0;
    while i + 3 < s.len() {
        if s[i] == COENG && s[i + 1] == RO && s[i + 2] == COENG && is_base(s[i + 3]) {
            s.swap(i + 1, i + 3);
            i += 4;
        } else {
            i += 1;
        }
    }
}

/// Why a piece of text is not an acceptable Khmer word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordError {
    Empty,
    /// The text differs from what [`normalize`] returns.
    NotNormalized,
    /// The character at this position, counted from 0, cannot appear there.
    UnexpectedCharacter {
        position: usize,
        character: char,
    },
}

impl fmt::Display for WordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the Khmer text is empty"),
            Self::NotNormalized => write!(f, "the Khmer text is not in normalized form"),
            Self::UnexpectedCharacter {
                position,
                character,
            } => write!(
                f,
                "U+{:04X} is not allowed at character {}",
                u32::from(*character),
                position + 1
            ),
        }
    }
}

impl std::error::Error for WordError {}

/// Checks that `text` is one normalized word of well-formed Khmer syllables.
///
/// This checks the encoding only. It cannot tell whether the word is real or
/// spelled correctly. The repetition sign (U+17D7) may follow a syllable.
///
/// # Errors
///
/// Returns the first reason why the text is not acceptable.
pub fn check_word(text: &str) -> Result<(), WordError> {
    if text.is_empty() {
        return Err(WordError::Empty);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut position = 0;
    while position < chars.len() {
        let length = syllable_length(&chars[position..]);
        if length == 0 {
            // Report a wrong order as such: normalizing would fix it.
            if normalize(text) != text {
                return Err(WordError::NotNormalized);
            }
            return Err(WordError::UnexpectedCharacter {
                position,
                character: chars[position],
            });
        }
        position += length;
        if chars.get(position) == Some(&REPEAT) {
            position += 1;
        }
    }
    if normalize(text) != text {
        return Err(WordError::NotNormalized);
    }
    Ok(())
}

/// Length of the well-formed syllable at the start of `s`, or 0. The structure
/// is `Base Robat? Coeng{0,2} Shifter? Vowel? Sign{0,2} FinalSign?`.
fn syllable_length(s: &[char]) -> usize {
    let class_at = |i: usize| s.get(i).map(|&c| classify(c));
    if class_at(0) != Some(Class::Base) {
        return 0;
    }
    let mut i = 1;
    if class_at(i) == Some(Class::Robat) {
        i += 1;
    }
    for _ in 0..2 {
        let follows_subscript_ro = i >= 3 && s[i - 2..i] == [COENG, RO];
        if !follows_subscript_ro && s.get(i) == Some(&COENG) && class_at(i + 1) == Some(Class::Base)
        {
            i += 2;
        }
    }
    let strong = is_strong_cluster(&s[..i]);
    if class_at(i) == Some(Class::Shifter) {
        // ZWNJ keeps a shifter above the base. It is only allowed where the
        // shifter would otherwise move below.
        if s.get(i + 1) == Some(&ZWNJ) {
            let above = starts_with_above_vowel(&s[i + 2..]);
            let samyok = is_samyok_context(&s[i + 2..]);
            let moves_below = match s[i] {
                TRIISAP => strong && above,
                _ => !strong && (above || samyok),
            };
            i += if moves_below { 2 } else { 1 };
        } else {
            i += 1;
        }
    }
    if matches!(s.get(i), Some('\u{17B6}'..='\u{17C5}')) {
        i += 1;
    }
    for _ in 0..2 {
        let allowed = match s.get(i) {
            Some(&(SAMYOK | ATTHACAN)) => s[i - 1] != VOWEL_U,
            Some('\u{17D3}') => false, // discouraged lunar date sign
            Some(&c) => classify(c) == Class::Sign,
            None => false,
        };
        if !allowed {
            break;
        }
        i += 1;
    }
    if class_at(i) == Some(Class::FinalSign) {
        i += 1;
    }
    i
}

fn is_samyok_context(rest: &[char]) -> bool {
    let after_vowel = match rest.first() {
        Some('\u{17C1}'..='\u{17C3}') => &rest[1..],
        _ => rest,
    };
    after_vowel.first() == Some(&SAMYOK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_normalizes(input: &str, expected: &str) {
        let show = |s: &str| {
            let codes: Vec<String> = s.chars().map(|c| format!("{:04X}", c as u32)).collect();
            codes.join(" ")
        };
        assert_eq!(show(&normalize(input)), show(expected));
        assert_eq!(show(&normalize(expected)), show(expected), "must be stable");
    }

    #[test]
    fn keeps_normalized_words() {
        for word in ["ខ្ញុំ", "ចង់", "ទៅ", "រៀន", "សង្គ្រាម"]
        {
            assert_normalizes(word, word);
            assert_eq!(check_word(word), Ok(()), "{word}");
        }
    }

    #[test]
    fn keeps_text_that_is_not_khmer() {
        for text in ["", "hello 123!", "wifi 🙂", " \n\t"] {
            assert_normalizes(text, text);
        }
        assert_normalizes(
            "ok \u{178E}\u{17D2}\u{178A} ok",
            "ok \u{178E}\u{17D2}\u{178F} ok",
        );
    }

    #[test]
    fn stores_subscripts_before_vowels() {
        assert_normalizes(
            "\u{1780}\u{17B6}\u{17D2}\u{179A}",
            "\u{1780}\u{17D2}\u{179A}\u{17B6}",
        );
    }

    #[test]
    fn stores_subscript_ro_last() {
        assert_normalizes(
            "\u{1784}\u{17D2}\u{179A}\u{17D2}\u{1782}\u{17B6}",
            "\u{1784}\u{17D2}\u{1782}\u{17D2}\u{179A}\u{17B6}",
        );
    }

    #[test]
    fn joins_vowels_typed_in_two_halves() {
        assert_normalizes("\u{1780}\u{17C1}\u{17B8}", "\u{1780}\u{17BE}");
        assert_normalizes("\u{1780}\u{17C1}\u{17B6}", "\u{1780}\u{17C4}");
    }

    #[test]
    fn replaces_u_below_an_upper_vowel_with_the_right_shifter() {
        // Strong consonant (SA) takes TRIISAP; weak (MO, NYO) and BA take MUUSIKATOAN.
        assert_normalizes("\u{179F}\u{17BB}\u{17B8}", "\u{179F}\u{17CA}\u{17B8}");
        assert_normalizes("\u{1798}\u{17BB}\u{17B8}", "\u{1798}\u{17C9}\u{17B8}");
        assert_normalizes("\u{1789}\u{17BB}\u{17B8}", "\u{1789}\u{17C9}\u{17B8}");
        assert_normalizes("\u{1794}\u{17BB}\u{17B8}", "\u{1794}\u{17C9}\u{17B8}");
    }

    #[test]
    fn keeps_u_followed_by_nikahit() {
        // As in the word for "I": U is a real vowel here.
        assert_normalizes("\u{1789}\u{17BB}\u{17C6}", "\u{1789}\u{17BB}\u{17C6}");
    }

    #[test]
    fn removes_repeated_coeng() {
        assert_normalizes(
            "\u{1780}\u{17D2}\u{17D2}\u{179A}",
            "\u{1780}\u{17D2}\u{179A}",
        );
    }

    #[test]
    fn check_word_rejects_bad_text() {
        let unexpected = |position, character| {
            Err(WordError::UnexpectedCharacter {
                position,
                character,
            })
        };
        assert_eq!(check_word(""), Err(WordError::Empty));
        assert_eq!(check_word("abc"), unexpected(0, 'a'));
        assert_eq!(check_word("ទៅ ទៅ"), unexpected(2, ' '));
        assert_eq!(check_word("ទៅ\u{200B}"), unexpected(2, '\u{200B}'));
        assert_eq!(check_word("\u{17B6}"), unexpected(0, '\u{17B6}'));
        assert_eq!(check_word("\u{1780}\u{17D2}"), unexpected(1, COENG));
        assert_eq!(
            check_word("\u{1780}\u{17B6}\u{17B7}"),
            Err(WordError::NotNormalized)
        );
        assert_eq!(
            check_word("\u{178E}\u{17D2}\u{178A}"),
            Err(WordError::NotNormalized)
        );
    }

    #[test]
    fn check_word_rejects_two_subscript_ro() {
        assert_eq!(check_word("\u{1780}\u{17D2}\u{179A}"), Ok(()));
        assert!(check_word("\u{1780}\u{17D2}\u{179A}\u{17D2}\u{179A}").is_err());
    }

    #[test]
    fn repetition_sign_needs_a_syllable() {
        assert_eq!(check_word("\u{1780}\u{17D7}"), Ok(()));
        assert!(check_word("\u{17D7}").is_err());
    }

    #[test]
    fn joiner_is_only_allowed_where_the_shifter_would_move() {
        assert_eq!(check_word("\u{179F}\u{17CA}\u{200C}\u{17B8}"), Ok(()));
        assert!(check_word("\u{179F}\u{17C9}\u{200C}\u{17B8}").is_err());
        assert!(check_word("\u{179F}\u{17CA}\u{200C}\u{17B6}").is_err());
    }
}
