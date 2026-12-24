//! Khmer numbers and punctuation.
//!
//! They follow from what was typed, so they need no dictionary.

use crate::{Candidate, CandidateSource, Engine, language::Context};

pub(crate) const FULL_STOP: &str = "។";
const END_OF_TEXT: &str = "៕";
const RIEL: &str = "៛";
/// Written after a word that is said twice.
const REPEAT: &str = "ៗ";
/// The word that `RIEL` stands for.
const RIEL_WORD: &str = "រៀល";

/// Suggestions for a number or a full stop, best first, or `None` if `typed` is
/// neither. The text as typed is always one of them. `before` is the text in
/// front of it.
#[must_use]
pub fn suggest_signs(typed: &str, before: &str, khmer_numbers: bool) -> Option<Vec<Candidate>> {
    let original = candidate(typed.to_owned(), CandidateSource::Original);
    let sign = |text: String| candidate(text, CandidateSource::Sign);
    if typed == "." {
        let last = before.trim_end_matches('\u{200B}').chars().next_back();
        return Some(match last {
            Some(c) if is_khmer_letter(c) => {
                vec![sign(FULL_STOP.into()), original, sign(END_OF_TEXT.into())]
            }
            // Probably a decimal number.
            Some(c) if is_digit(c) => {
                vec![original, sign(FULL_STOP.into())]
            }
            _ => vec![original],
        });
    }
    if typed.is_empty() || !typed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let khmer = khmer_number(typed);
    Some(if khmer_numbers {
        let price = sign(format!("{khmer}{RIEL}"));
        vec![sign(khmer), original, price]
    } else {
        vec![original, sign(khmer), sign(format!("{typed}{RIEL}"))]
    })
}

/// Offers ៛ after the word for it, and ៗ after a word that is typed again.
pub(crate) fn add_signs(
    engine: &Engine,
    candidates: &mut Vec<Candidate>,
    before: &str,
    limit: usize,
) {
    let last = match engine.context_after(before) {
        // ៗ stands directly after the word.
        Context::After(word) if !before.ends_with(' ') => Some(word),
        _ => None,
    };
    let is_repeated = |text: &str| last.is_some() && engine.index.word_id(text) == last;
    let found = candidates.iter().enumerate().find_map(|(position, known)| {
        let sign = match known.text.as_str() {
            _ if known.joins > 0 => return None,
            RIEL_WORD => RIEL,
            text if is_repeated(text) => REPEAT,
            _ => return None,
        };
        Some((position + 1, sign))
    });
    let Some((position, sign)) = found else {
        return;
    };
    candidates.insert(position, candidate(sign.to_owned(), CandidateSource::Sign));
    // The original text comes on top of the limit.
    if candidates.len() > limit + 1 {
        let last = candidates
            .iter()
            .rposition(|c| !matches!(c.source, CandidateSource::Original | CandidateSource::Sign));
        if let Some(last) = last {
            candidates.remove(last);
        }
    }
}

fn candidate(text: String, source: CandidateSource) -> Candidate {
    Candidate {
        text,
        source,
        cost: 0.0,
        joins: 0,
    }
}

pub(crate) fn khmer_number(digits: &str) -> String {
    let zero = u32::from('០');
    digits
        .chars()
        .filter_map(|c| char::from_u32(zero + c.to_digit(10)?))
        .collect()
}

const fn is_khmer_letter(c: char) -> bool {
    matches!(c, '\u{1780}'..='\u{17D3}' | 'ៗ' | '\u{17DD}')
}

/// 0 to 9 or ០ to ៩.
pub(crate) const fn is_digit(c: char) -> bool {
    matches!(c, '0'..='9' | '០'..='៩')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(typed: &str, before: &str, khmer_numbers: bool) -> Vec<String> {
        let found = suggest_signs(typed, before, khmer_numbers).unwrap();
        found.into_iter().map(|c| c.text).collect()
    }

    #[test]
    fn offers_both_kinds_of_numbers() {
        assert_eq!(texts("2026", "", false), ["2026", "២០២៦", "2026៛"]);
        assert_eq!(texts("2026", "", true), ["២០២៦", "2026", "២០២៦៛"]);
        assert_eq!(khmer_number("0123456789"), "០១២៣៤៥៦៧៨៩");
        for typed in ["", "tov", "tv2", "2a", "២", ",", ".."] {
            assert_eq!(suggest_signs(typed, "", true), None, "{typed}");
        }
    }

    #[test]
    fn a_full_stop_is_khmer_after_a_khmer_word() {
        for before in ["ទៅ", "ខ្ញុំ", "យូរៗ", "ទៅ\u{200B}"] {
            assert_eq!(texts(".", before, false), ["។", ".", "៕"], "{before}");
        }
        for before in ["3", "៣"] {
            assert_eq!(texts(".", before, false), [".", "។"], "{before}");
        }
        for before in ["", "ok", "ទៅ ", "។"] {
            assert_eq!(texts(".", before, false), ["."], "{before}");
        }
    }
}
