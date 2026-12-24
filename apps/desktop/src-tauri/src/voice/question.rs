//! Puts a question mark after spoken questions.
//!
//! The voice model ends nearly every sentence with ។, also questions. Khmer
//! questions can be recognized by their words, so no model is needed. When a
//! sentence is not clearly a question, it stays as it is: a missing mark is
//! easier to add than a wrong one is to notice.

const FULL_STOP: char = '។';
/// "And so on". Its first ។ does not end a sentence.
const AND_SO_ON: &str = "ល។";

/// Opens a question. At the end of a sentence it means something else.
const OPENING: &str = "តើ";
/// Makes the consonant after it a part of the same syllable, as in ស្តើង.
const JOINER: char = '្';

/// Ask for a reason. They are questions wherever they are.
const WHY: [&str; 7] = [
    "ហេតុអ្វី",
    "ហេតុអី",
    "ហេតុម្ដេច",
    "ហេតុម្តេច",
    "ម៉េចបាន",
    "ម៉េចក៏",
    "ម៉េចមិន",
];

/// "... or not" and "... yet".
const CHOICE_ENDINGS: [&str; 14] = [
    "ឬ",
    "ឬទេ",
    "ឬអត់",
    "ឬនៅ",
    "ឬក៏ទេ",
    "ឬក៏អត់",
    "ហើយនៅ",
    // Common other spellings.
    "ឫ",
    "ឫទេ",
    "ឫអត់",
    "ឫនៅ",
    "រឺទេ",
    "រឺអត់",
    "រឺនៅ",
];

/// "... right?" They also follow a sentence with "not".
const TAG_ENDINGS: [&str; 4] = ["មែនទេ", "មែនអត់", "ត្រូវទេ", "ត្រូវអត់"];

/// "Not" at the end of a statement, but "or not?" when nothing else says no.
const NO_ENDINGS: [&str; 2] = ["ទេ", "អត់"];

/// ណា alone is no question word: ចាំខ្ញុំណា means "wait for me, please".
const QUESTION_WORDS: [&str; 29] = [
    "អ្វី",
    "អី",
    "ម៉េច",
    "ម្ដេច",
    "ម្តេច",
    "នរណា",
    "អ្នកណា",
    "ឯណា",
    "ទៅណា",
    "មកណា",
    "នៅណា",
    "ពីណា",
    "ពេលណា",
    "កាលណា",
    "ថ្ងៃណា",
    "ម៉ោងណា",
    "កន្លែងណា",
    "ត្រង់ណា",
    "ខាងណា",
    "មួយណា",
    "យ៉ាងណា",
    "របៀបណា",
    "ប្រទេសណា",
    "ខេត្តណា",
    HOW_MANY,
    // "Already" does not fit after the others: ញ៉ាំអីហើយ means "have eaten".
    "ប៉ុន្មានហើយ",
    "ម៉េចហើយ",
    "យ៉ាងណាហើយ",
    "យ៉ាងម៉េចហើយ",
];

const HOW_MANY: &str = "ប៉ុន្មាន";
const UNITS: [&str; 12] = [
    "នាក់",
    "ម៉ោង",
    "នាទី",
    "ថ្ងៃ",
    "អាទិត្យ",
    "ខែ",
    "ឆ្នាំ",
    "ដង",
    "រៀល",
    "ដុល្លារ",
    "គីឡូ",
    "ភាគរយ",
];
/// "These last few days".
const LAST_FEW: [&str; 3] = ["ប៉ុន្មានថ្ងៃនេះ", "ប៉ុន្មានខែនេះ", "ប៉ុន្មានឆ្នាំនេះ"];

/// "And you?"
const AND: &str = "ចុះ";
const BACK: &str = "វិញ";
const PEOPLE: [&str; 7] = ["អ្នក", "បង", "ប្អូន", "អូន", "ឯង", "លោក", "គាត់"];

const NEGATIONS: [&str; 6] = ["មិន", "ពុំ", "អត់", "គ្មាន", "កុំ", "ឥត"];
/// With these, ទេ means "only" or "just".
const ONLY: [&str; 3] = ["តែ", "ប៉ុណ្ណោះ", "និយាយលេង"];

/// The question is only told, as in "I do not know where he goes".
const TOLD: [&str; 10] = [
    "មិនដឹង",
    "អត់ដឹង",
    "ចង់ដឹង",
    "ដឹងថា",
    "សួរថា",
    "ប្រាប់ថា",
    "ប្រាប់ខ្ញុំ",
    "មិនប្រាកដ",
    "មិនចាំ",
    "អត់ចាំ",
];

/// Can follow the words that make a question. The longer ones come first.
const PARTICLES: [&str; 14] = [
    "ឥឡូវនេះ",
    "ថ្ងៃនេះ",
    "ឥឡូវ",
    "ហ្នឹង",
    "នេះ",
    "ដែរ",
    "ខ្លះ",
    "គេ",
    "បាទ",
    "ចាស",
    "ប្អូន",
    "អូន",
    "លោក",
    "បង",
];
/// Alone before ទេ, they are an answer: "no" or "not me".
const ANSWERS: [&str; 6] = ["បាទ", "ចាស", "អូ", "អរ", "ទេ", "ខ្ញុំ"];

/// Ends every sentence that is clearly a question with `?`.
pub fn mark_questions(text: &str) -> String {
    let mut marked = String::with_capacity(text.len() + 1);
    let mut rest = text;
    while let Some((sentence, after)) = rest.split_once(FULL_STOP) {
        marked.push_str(sentence);
        let ends = !after.starts_with(AND_SO_ON);
        marked.push(if ends && is_question(sentence) {
            '?'
        } else {
            FULL_STOP
        });
        rest = after;
    }
    marked.push_str(rest);
    if is_question(rest) {
        marked.push('?');
    }
    marked
}

fn is_question(text: &str) -> bool {
    // The model sometimes writes these marks itself.
    let sentence = text.rsplit(['?', '!']).next().unwrap_or(text).trim();
    if LAST_FEW.iter().any(|few| sentence.ends_with(few)) {
        return is_opened(sentence);
    }
    let sentence = without_particles(sentence);
    let is_told = contains_any(sentence, &TOLD);
    is_opened(sentence)
        || asks_back(sentence)
        || (!is_told && contains_any(sentence, &WHY))
        || (!is_told && before_any(sentence, &CHOICE_ENDINGS).is_some())
        || before_any(sentence, &TAG_ENDINGS)
            .is_some_and(|before| !ends_with_any(before, &NEGATIONS))
        || before_any(sentence, &NO_ENDINGS).is_some_and(is_statement)
        || (!is_told && !contains_any(sentence, &NEGATIONS) && ends_with_question_word(sentence))
}

/// Has តើ before something that is asked directly.
fn is_opened(sentence: &str) -> bool {
    sentence.match_indices(OPENING).any(|(start, _)| {
        let before = &sentence[..start];
        let after = &sentence[start + OPENING.len()..];
        !after.is_empty()
            && !before.ends_with(JOINER)
            && !before.ends_with("ថា")
            && !contains_any(before, &TOLD)
    })
}

fn asks_back(sentence: &str) -> bool {
    sentence
        .strip_prefix(AND)
        .and_then(|rest| rest.strip_suffix(BACK))
        .is_some_and(|who| PEOPLE.iter().any(|person| who.starts_with(person)))
}

fn ends_with_question_word(sentence: &str) -> bool {
    ends_with_any(sentence, &QUESTION_WORDS)
        || before_any(sentence, &UNITS).is_some_and(|before| before.ends_with(HOW_MANY))
}

/// Something that ទេ or អត់ can turn into a question.
fn is_statement(before: &str) -> bool {
    !before.is_empty()
        && !ANSWERS.contains(&before)
        && !contains_any(before, &NEGATIONS)
        && !contains_any(before, &ONLY)
}

fn without_particles(mut sentence: &str) -> &str {
    while let Some(shorter) = before_any(sentence, &PARTICLES).filter(|before| !before.is_empty()) {
        sentence = shorter;
    }
    sentence
}

fn contains_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.contains(word))
}

fn ends_with_any(text: &str, words: &[&str]) -> bool {
    before_any(text, words).is_some()
}

/// What comes before the first of `words` that ends the text.
fn before_any<'a>(text: &'a str, words: &[&str]) -> Option<&'a str> {
    words
        .iter()
        .find_map(|word| text.strip_suffix(word))
        .map(str::trim_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_get_a_question_mark() {
        for text in [
            "តើអ្នកទាំងអស់គ្នាកំពុងធ្វើអ្វី",
            "តើគាត់មិនមកទេ",
            "សួស្ដីបងតើបងសុខសប្បាយ",
            "អ្នកកំពុងធ្វើអ្វី",
            "បងធ្វើអីហ្នឹង",
            "ញ៉ាំអីខ្លះ",
            "បងទៅណា",
            "ឯងនៅណាថ្ងៃនេះ",
            "អ្នកណា",
            "ពេលណា",
            "បងមកពីប្រទេសណា",
            "ធ្វើម៉េច",
            "អ្នកថាម៉េច",
            "យ៉ាងម៉េចហើយ",
            "ថ្លៃប៉ុន្មាន",
            "ម៉ោងប៉ុន្មានហើយ",
            "អ្នកមានកូនប៉ុន្មាននាក់",
            "អ្នកអាយុប៉ុន្មានឆ្នាំ",
            "ហេតុអ្វីអ្នកមិនទៅ",
            "ម៉េចបានជាយឺត",
            "អ្នកញ៉ាំបាយហើយឬនៅ",
            "ញ៉ាំបាយហើយនៅ",
            "អ្នកចង់ទៅឬទេ",
            "បងមកឬអត់",
            "ពិតឬ",
            "ញ៉ាំបាយទេ",
            "អ្នកដឹងទេ",
            "អាចជួយខ្ញុំបានទេបង",
            "ទៅលេងទេ",
            "បងទៅអត់",
            "អ្នកជាគ្រូមែនទេ",
            "អ្នកមិនទៅមែនទេ",
            "ចុះអ្នកវិញ",
        ] {
            assert_eq!(mark_questions(text), format!("{text}?"));
        }
    }

    #[test]
    fn other_sentences_stay_as_they_are() {
        for text in [
            "",
            "ខ្ញុំទៅផ្សារ",
            "ខ្ញុំមិនទៅទេ",
            "អត់ទេ",
            "ទេ",
            "បាទទេ",
            "ខ្ញុំគ្មានលុយទេ",
            "កុំភ័យអី",
            "មិនអីទេ",
            "គាត់មិនមែនទេ",
            "មានតែមួយទេ",
            "ខ្ញុំនិយាយលេងទេ",
            "ខ្ញុំអត់",
            "ចាំខ្ញុំណា",
            "ខ្ញុំមិនទៅណាទេ",
            "ខ្ញុំមិនដឹងថាគាត់ទៅណា",
            "ខ្ញុំមិនដឹងថាទៅឬអត់",
            "គាត់សួរថាតើខ្ញុំទៅណា",
            "ខ្ញុំញ៉ាំអីហើយ",
            "ខ្ញុំញ៉ាំបាយហើយ",
            "អ្វីក៏បាន",
            "ក្រដាសនេះស្តើងណាស់",
            "ល្អតើ",
            "ខ្ញុំរវល់ប៉ុន្មានថ្ងៃនេះ",
            "ចុះទៅក្រោមវិញ",
        ] {
            assert_eq!(mark_questions(text), text);
        }
    }

    #[test]
    fn each_sentence_has_its_own_mark() {
        for (spoken, marked) in [
            ("បងទៅណា។ខ្ញុំទៅផ្សារ", "បងទៅណា?ខ្ញុំទៅផ្សារ"),
            ("ខ្ញុំទៅផ្សារ។ចុះបងវិញ", "ខ្ញុំទៅផ្សារ។ចុះបងវិញ?"),
            ("តើបងទៅណា?ខ្ញុំទៅផ្ទះ", "តើបងទៅណា?ខ្ញុំទៅផ្ទះ"),
            ("បងទៅណា?", "បងទៅណា?"),
            ("តើបង។ល។", "តើបង។ល។"),
        ] {
            assert_eq!(mark_questions(spoken), marked);
        }
    }
}
