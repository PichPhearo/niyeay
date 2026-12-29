//! Writes spoken numbers with digits.
//!
//! The voice model writes every number as words and puts no spaces between
//! words. People write prices, times and dates with digits, but often leave
//! small amounts as words, as in ពីរនាក់. When a number has more than one
//! meaning, its words stay: they are never wrong, and digits could be.

use super::replace::{self, can_begin, ends_with_any, replace_apart, starts_with_any};

/// The words for 1 to 9. A longer word stands before its own beginning.
const ONES: [(&str, u64); 10] = [
    ("ប្រាំមួយ", 6),
    ("ប្រាំពីរ", 7),
    ("ប្រាំពិល", 7),
    ("ប្រាំបី", 8),
    ("ប្រាំបួន", 9),
    ("ប្រាំ", 5),
    ("មួយ", 1),
    ("ពីរ", 2),
    ("បី", 3),
    ("បួន", 4),
];
const TENS: [(&str, u64); 10] = [
    ("ដប់", 10),
    ("ម្ភៃ", 20),
    ("សាមសិប", 30),
    ("សែសិប", 40),
    ("ហាសិប", 50),
    ("ហុកសិប", 60),
    ("ចិតសិប", 70),
    ("ប៉ែតសិប", 80),
    ("ប៉ែដសិប", 80),
    ("កៅសិប", 90),
];
/// After a word of `ONES` in everyday speech: មួយដណ្ដប់ is 11.
const TEEN: [&str; 2] = ["ដណ្ដប់", "ដណ្តប់"];
const TIMES: [(&str, u64); 6] = [
    ("រយ", 100),
    ("ពាន់", 1_000),
    ("ម៉ឺន", 10_000),
    ("សែន", 100_000),
    ("លាន", MILLION),
    ("កោដិ", 10_000_000),
];
const MILLION: u64 = 1_000_000;
const ZERO: &str = "សូន្យ";
/// The point or comma of a decimal number.
const POINT: [&str; 2] = ["ចុច", "ក្បៀស"];
const HALF: &str = "កន្លះ";

/// Before these, ពីរ is ពី, "from", and the beginning of the next word.
const AFTER_FROM: [&str; 7] = ["របៀប", "រយៈ", "រសៀល", "រដូវ", "រដ្ឋ", "រលក", "របាយ"];
/// មួយ belongs to these words, as in ជាមួយ.
const BEFORE_ONE: [&str; 3] = ["ជា", "ណា", "នី"];

const HOUR: &str = "ម៉ោង";
const MINUTES: &str = "នាទី";
const YEAR: &str = "ឆ្នាំ";
const NUMBER: &str = "លេខ";
/// A small number after these is written with digits.
const BEFORE_SMALL: [&str; 9] = [
    HOUR,
    NUMBER,
    "ថ្ងៃទី",
    "ថ្នាក់ទី",
    "ជាន់ទី",
    "មេរៀនទី",
    "លំហាត់ទី",
    "ទំព័រ",
    "អាយុ",
];
const MONEY: [&str; 2] = ["ដុល្លារ", RIEL];
const RIEL: &str = "រៀល";
/// The smallest banknote. Prices in riel are multiples of it.
const SMALLEST_RIEL: u64 = 100;
/// A small number before these is written with digits.
const AFTER_SMALL: [&str; 15] = [
    "ភាគរយ",
    MINUTES,
    "វិនាទី",
    "គីឡូ",
    "ម៉ែត្រ",
    "សង់ទីម៉ែត្រ",
    "មីលីម៉ែត្រ",
    "លីត្រ",
    "មីលីលីត្រ",
    "ក្រាម",
    "អ៊ីញ",
    "ម៉ាយ",
    "ដឺក្រេ",
    "ហិកតា",
    "តោន",
];
/// Join two numbers of the same kind, as in "from 3 to 5".
const JOINERS: [&str; 3] = ["ទៅដល់", "ទៅ", "ឬ"];

/// Numbers up to this one are small.
const SMALL: u64 = 10;
/// Fewer digits than this are not a phone or card number.
const SHORTEST_CODE: usize = 4;
/// How far before a code លេខ can stand, in letters: លេខទូរស័ព្ទរបស់ខ្ញុំគឺ.
const CODE_NAME_LETTERS: usize = 40;
/// Directly before a code that is said in groups, such as 12 34.
const BEFORE_CODE: [&str; 4] = [NUMBER, "គឺ", "ទូរស័ព្ទ", "សម្ងាត់"];

/// Replaces the number words that are usually written with digits.
pub fn write_digits(text: &str, khmer_numbers: bool) -> String {
    let places = find(text).into_iter().filter_map(|found| {
        let digits = found.digits?;
        let digits = if khmer_numbers {
            digits.chars().map(khmer_digit).collect()
        } else {
            digits
        };
        Some((found.start..found.end, digits))
    });
    replace_apart(text, places)
}

fn khmer_digit(c: char) -> char {
    let khmer = c
        .to_digit(10)
        .and_then(|digit| char::from_u32(u32::from('០') + digit));
    khmer.unwrap_or(c)
}

/// One or more numbers that directly follow each other.
struct Found {
    start: usize,
    end: usize,
    /// `None` if the words stay.
    digits: Option<String>,
    /// The number, if there is only one and it is small.
    small: Option<u64>,
}

fn find(text: &str) -> Vec<Found> {
    let mut all: Vec<Found> = Vec::new();
    let mut at = 0;
    while let Some(next) = text[at..].chars().next() {
        let Some((start, numbers, length)) = read_run(text, at) else {
            at += next.len_utf8();
            continue;
        };
        let end = start + length;
        let small = match numbers[..] {
            [Number::Whole { value, .. }] if value <= SMALL => Some(value),
            _ => None,
        };
        all.push(Found {
            start,
            end,
            digits: digits(&numbers, &text[..start], &text[end..]),
            small,
        });
        at = end;
    }
    // "3 ទៅបួន" would look strange.
    for i in 1..all.len() {
        let (before, after) = all.split_at_mut(i);
        let (left, right) = (&mut before[i - 1], &mut after[0]);
        if !JOINERS.contains(&text[left.end..right.start].trim()) {
            continue;
        }
        match (left.small, right.small) {
            (Some(value), _) if left.digits.is_none() && right.digits.is_some() => {
                left.digits = Some(value.to_string());
            }
            // មួយ after ទៅ is mostly "a".
            (_, Some(value)) if left.digits.is_some() && right.digits.is_none() && value > 1 => {
                right.digits = Some(value.to_string());
            }
            _ => {}
        }
    }
    all
}

#[derive(Debug, Clone, PartialEq)]
enum Number {
    Whole {
        value: u64,
        /// ពីរពាន់ប្រាំ is 2005 in a year, but 2500 in many prices. This is the
        /// second meaning, if there is one.
        as_price: Option<u64>,
        /// Ends with a word such as រយ.
        is_round: bool,
    },
    Zero,
    /// Already with a point.
    Decimal(String),
}

impl Number {
    /// The digits as they are said in a phone number.
    fn code(&self) -> Option<String> {
        match self {
            Self::Whole { value, .. } => Some(value.to_string()),
            Self::Zero => Some("0".to_owned()),
            Self::Decimal(_) => None,
        }
    }
}

/// Decides how the numbers of one run are written.
fn digits(numbers: &[Number], before: &str, after: &str) -> Option<String> {
    let (before, after) = (before.trim_end(), after.trim_start());
    let is_time = before.ends_with(HOUR);
    match numbers {
        [Number::Decimal(decimal)] => Some(decimal.clone()),
        [Number::Zero] => {
            let is_measured =
                starts_with_any(after, &AFTER_SMALL) || starts_with_any(after, &MONEY);
            (is_measured || is_time || before.ends_with(NUMBER)).then(|| "0".to_owned())
        }
        [
            Number::Whole {
                value,
                as_price,
                is_round,
            },
        ] => {
            let value = *value;
            let is_price = starts_with_any(after, &MONEY);
            if value <= SMALL {
                let is_written = if value == 1 {
                    // "A minute", "a number".
                    is_price
                        || after.starts_with("ភាគរយ")
                        || (ends_with_any(before, &BEFORE_SMALL) && !before.ends_with(NUMBER))
                } else {
                    is_price
                        || ends_with_any(before, &BEFORE_SMALL)
                        || starts_with_any(after, &AFTER_SMALL)
                };
                return is_written.then(|| value.to_string());
            }
            let is_name = before.ends_with(YEAR) || before.ends_with(NUMBER);
            if let Some(price) = as_price
                && !is_name
                && (is_price || value > 1_000)
            {
                // There is no 2005 riel. In dollars, both are possible.
                let is_sure = after.starts_with(RIEL) && price.is_multiple_of(SMALLEST_RIEL);
                return is_sure.then(|| price.to_string());
            }
            // Half of the last word, not half of one: មួយពាន់កន្លះ is 1500.
            if *is_round && value < MILLION && after.starts_with(HALF) {
                return None;
            }
            Some(if value.is_multiple_of(MILLION) {
                format!("{} លាន", value / MILLION)
            } else {
                value.to_string()
            })
        }
        [
            Number::Whole { value: hour, .. },
            Number::Whole { value: minute, .. },
            // "10 or 11 o'clock" is no time.
        ] if is_time && *hour <= 24 && (SMALL..60).contains(minute) && *minute != *hour + 1 => {
            Some(format!("{hour}:{minute:02}"))
        }
        // 2026 said as 20 26.
        [
            Number::Whole { value: first, .. },
            Number::Whole { value: last, .. },
        ] if before.ends_with(YEAR) && (10..=20).contains(first) && (10..100).contains(last) => {
            Some(format!("{first}{last}"))
        }
        _ => code(numbers, before),
    }
}

/// A phone number or another long number that is said digit by digit or in
/// groups. Other numbers in a row are guesses such as ពីរបី, "two or three".
fn code(numbers: &[Number], before: &str) -> Option<String> {
    let starts_with_zero = numbers.first() == Some(&Number::Zero);
    let sentence = before.rsplit(['។', '?', '!']).next().unwrap_or(before);
    let is_named = sentence
        .rfind(NUMBER)
        .is_some_and(|at| sentence[at..].chars().count() <= CODE_NAME_LETTERS);
    let is_spelled = numbers
        .iter()
        .all(|number| matches!(number, Number::Zero | Number::Whole { value: 1..10, .. }));
    let is_code = is_named && (is_spelled || ends_with_any(before, &BEFORE_CODE));
    let digits: String = numbers.iter().map(Number::code).collect::<Option<_>>()?;
    if digits.len() < SHORTEST_CODE || !(starts_with_zero || is_code) {
        return None;
    }
    // Phone numbers have 9 or 10 digits and are written 012 345 678.
    let is_phone = starts_with_zero && matches!(digits.len(), 9 | 10);
    Some(if is_phone {
        format!("{} {} {}", &digits[..3], &digits[3..6], &digits[6..])
    } else {
        digits
    })
}

/// Reads all numbers that begin at `at`. Returns where they start and how long
/// they are.
fn read_run(text: &str, at: usize) -> Option<(usize, Vec<Number>, usize)> {
    let mut start = at;
    if !can_begin(&text[..at]) {
        return None;
    }
    if ends_with_any(&text[..at], &BEFORE_ONE) && text[at..].starts_with("មួយ") {
        start += "មួយ".len();
    }
    let mut numbers = Vec::new();
    let mut end = start;
    while let Some((number, length)) = read_number(&text[end..]) {
        let is_year = matches!(
            number,
            Number::Whole {
                value: 1_000..3_000,
                ..
            }
        ) && text[..start].trim_end().ends_with(YEAR);
        numbers.push(number);
        end += length;
        // The next number is about something else: "in 1976, 30 percent".
        if numbers.len() == 1 && is_year {
            break;
        }
        let spaces = text[end..].len() - text[end..].trim_start().len();
        if spaces > 0 && read_number(&text[end + spaces..]).is_some() {
            end += spaces;
        }
    }
    (!numbers.is_empty()).then_some((start, numbers, end - start))
}

/// Reads one number at the beginning of `text`, with its length.
fn read_number(text: &str) -> Option<(Number, usize)> {
    let (number, length) = if let Some(length) = word(text, ZERO) {
        (Number::Zero, length)
    } else {
        read_whole(text)?
    };
    let decimal = POINT.iter().find_map(|point| {
        let point = word(&text[length..], point)?;
        let (places, places_length) = read_places(&text[length + point..])?;
        let whole = number.code()?;
        Some((
            Number::Decimal(format!("{whole}.{places}")),
            length + point + places_length,
        ))
    });
    Some(decimal.unwrap_or((number, length)))
}

/// What follows the point: digits one by one, or a number below 100.
fn read_places(text: &str) -> Option<(String, usize)> {
    let mut places = String::new();
    let mut length = 0;
    loop {
        let rest = &text[length..];
        let (digits, read) = if let Some(read) = word(rest, ZERO) {
            ("0".to_owned(), read)
        } else if let Some((value, read)) = read_below_hundred(rest) {
            // The beginning of the next number, as in "2.4 500".
            if !places.is_empty() && first_word(&rest[read..], &TIMES).is_some() {
                break;
            }
            (value.to_string(), read)
        } else {
            break;
        };
        places.push_str(&digits);
        length += read;
        if digits.len() > 1 {
            break;
        }
    }
    (!places.is_empty()).then_some((places, length))
}

fn read_whole(text: &str) -> Option<(Number, usize)> {
    let mut total = 0;
    let mut length = 0;
    // Each part must be smaller than the word before it stands for.
    let mut last = u64::MAX;
    let mut as_price = None;
    let mut is_round = false;
    while let Some((small, mut read)) = read_below_hundred(&text[length..]) {
        let mut part = small;
        let mut times = 1;
        while let Some((more, more_read)) = first_word(&text[length + read..], &TIMES) {
            // "Three hundred million", but not "three million hundred".
            if times > 1 && more < MILLION {
                break;
            }
            part = part.checked_mul(more)?;
            times = more;
            read += more_read;
        }
        if part >= last {
            // "Three hundred thirty thousand" counts the thousands.
            let is_count = total < 1_000 && small < last && times >= 1_000;
            if !is_count {
                break;
            }
            part = (total + small).checked_mul(times)?;
            total = 0;
        }
        let is_short = times == 1 && small < SMALL && last < u64::MAX;
        as_price = is_short.then(|| total + small * (last / 10));
        is_round = times > 1;
        total += part;
        length += read;
        last = times;
        if times == 1 {
            break;
        }
    }
    (total > 0).then_some((
        Number::Whole {
            value: total,
            as_price,
            is_round,
        },
        length,
    ))
}

/// 1 to 99.
fn read_below_hundred(text: &str) -> Option<(u64, usize)> {
    if let Some((tens, length)) = first_word(text, &TENS) {
        let ones = first_word(&text[length..], &ONES);
        return Some(match ones {
            Some((ones, more)) => (tens + ones, length + more),
            None => (tens, length),
        });
    }
    let (ones, length) = first_word(text, &ONES)?;
    let teen = TEEN.iter().find_map(|teen| word(&text[length..], teen));
    Some(match teen {
        Some(more) => (10 + ones, length + more),
        None => (ones, length),
    })
}

fn first_word(text: &str, words: &[(&str, u64)]) -> Option<(u64, usize)> {
    words
        .iter()
        .find_map(|(name, value)| Some((*value, word(text, name)?)))
}

/// The length of `name` if `text` begins with it as a whole word.
fn word(text: &str, name: &str) -> Option<usize> {
    let length = replace::word(text, name)?;
    let is_dry = name == "ប្រាំ" && text[length..].starts_with('ង');
    let is_from = name.ends_with("ពីរ") && {
        let from = &text[length - 'រ'.len_utf8()..];
        starts_with_any(from, &AFTER_FROM)
    };
    (!is_dry && !is_from).then_some(length)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(pairs: &[(&str, &str)]) {
        for (spoken, written) in pairs {
            assert_eq!(write_digits(spoken, false), *written);
        }
    }

    #[test]
    fn prices_times_and_dates_get_digits() {
        check(&[
            ("អាវនេះថ្លៃម្ភៃប្រាំដុល្លារ", "អាវនេះថ្លៃ 25 ដុល្លារ"),
            ("ប្រាំពាន់រៀល", "5000 រៀល"),
            ("កាហ្វេប្រាំមួយពាន់ប្រាំរយរៀល", "កាហ្វេ 6500 រៀល"),
            ("ជួបគ្នាម៉ោងប្រាំពីរនិងសាមសិបនាទីល្ងាច", "ជួបគ្នាម៉ោង 7 និង 30 នាទីល្ងាច"),
            ("ម៉ោងប្រាំពីរសាមសិបនាទី", "ម៉ោង 7:30 នាទី"),
            ("ម៉ោងប្រាំបីកន្លះព្រឹក", "ម៉ោង 8 កន្លះព្រឹក"),
            ("ម៉ោងបីរសៀល", "ម៉ោង 3 រសៀល"),
            ("ម៉ោងពីររសៀល", "ម៉ោង 2 រសៀល"),
            ("ថ្ងៃទីដប់បួនខែមេសាឆ្នាំពីរពាន់ម្ភៃប្រាំមួយ", "ថ្ងៃទី 14 ខែមេសាឆ្នាំ 2026"),
            ("ឆ្នាំមួយពាន់ប្រាំបួនរយកៅសិបប្រាំបួន", "ឆ្នាំ 1999"),
            ("ឆ្នាំពីរពាន់ប្រាំ", "ឆ្នាំ 2005"),
            ("ឆ្នាំម្ភៃម្ភៃប្រាំមួយ", "ឆ្នាំ 2026"),
            ("ក្នុងឆ្នាំមួយពាន់ប្រាំបួនរយចិតសិបប្រាំមួយសាមសិបភាគរយ", "ក្នុងឆ្នាំ 1976 30 ភាគរយ"),
            ("ហាសិបភាគរយ។", "50 ភាគរយ។"),
            ("ដប់មួយ", "11"),
            ("មួយដណ្ដប់នាក់", "11 នាក់"),
        ]);
    }

    #[test]
    fn large_and_decimal_numbers() {
        check(&[
            ("មួយលានប្រាំសែនរៀល", "1500000 រៀល"),
            ("បីលាននាក់", "3 លាន នាក់"),
            ("បីរយលានដុល្លារ", "300 លាន ដុល្លារ"),
            ("ដប់ប្រាំម៉ឺនរៀល", "150000 រៀល"),
            ("បីរយសាមសិបពាន់នាក់", "330000 នាក់"),
            ("មួយរយម្ភៃលាននាក់", "120 លាន នាក់"),
            (
                "ប្រាំបីរយពីរចុចដប់មួយប្រាំបីរយពីរចុចដប់មួយ",
                "ប្រាំបីរយពីរចុចដប់មួយប្រាំបីរយពីរចុចដប់មួយ",
            ),
            ("សាមសិបប្រាំបីចុចប្រាំដឺក្រេ", "38.5 ដឺក្រេ"),
            ("ពីរចុចសូន្យប្រាំ", "2.05"),
            ("សូន្យចុចប្រាំ", "0.5"),
            ("ពីរចុចប្រាំលាន", "2.5 លាន"),
        ]);
    }

    #[test]
    fn phone_numbers_are_written_in_groups() {
        check(&[
            (
                "លេខទូរស័ព្ទខ្ញុំគឺសូន្យមួយពីរបីបួនប្រាំប្រាំមួយប្រាំពីរប្រាំបី",
                "លេខទូរស័ព្ទខ្ញុំគឺ 012 345 678",
            ),
            ("សូន្យដប់ពីរសាមសិបបួនហាសិបប្រាំមួយចិតសិបប្រាំបី", "012 345 678"),
            ("លេខសម្ងាត់គឺប្រាំបួនបីពីរមួយ", "លេខសម្ងាត់គឺ 9321"),
        ]);
    }

    #[test]
    fn small_amounts_and_guesses_stay_words() {
        for text in [
            "បងប្អូនខ្ញុំមានពីរនាក់",
            "កាហ្វេមួយកែវ",
            "ចាំមួយនាទី",
            "ខ្ញុំទៅជាមួយគាត់",
            "មានមនុស្សមកពីរបីនាក់",
            "រង់ចាំពីរបីម៉ោង",
            "មកម៉ោងដប់ដប់មួយ",
            "ផ្ទះលេខនេះថ្លៃសាមសិបសែសិបដុល្លារ",
            "មួយពីរបីបួន",
            "ទោះបីជាគាត់មក",
            "ចុចមួយ",
            "គាត់ជាលេខមួយ",
            "រាប់ពាន់នាក់",
            "ខ្ញុំនៅសែនសុខ",
            "ពិបាកនៅរដូវប្រាំង",
            "ប្រាំបីភាពយន្ត",
        ] {
            assert_eq!(write_digits(text, false), text);
        }
    }

    #[test]
    fn unclear_prices_stay_words() {
        // 2005 or 2500, 105 or 150.
        for text in ["ពីរពាន់ប្រាំដុល្លារ", "មួយរយប្រាំដុល្លារ", "មួយរយប្រាំរៀល", "មួយពាន់កន្លះ"]
        {
            assert_eq!(write_digits(text, false), text);
        }
        // Nothing costs 2005 riel.
        check(&[
            ("ពីរពាន់ប្រាំរៀល", "2500 រៀល"),
            ("មួយម៉ឺនប្រាំរៀល", "15000 រៀល"),
            ("មួយលានប្រាំរៀល", "1500000 រៀល"),
        ]);
        check(&[("ផ្លូវលេខមួយរយប្រាំ", "ផ្លូវលេខ 105")]);
    }

    #[test]
    fn number_words_inside_other_words_are_left_alone() {
        check(&[
            ("ដើម្បីរយៈពេលវែងអំពីរបៀប", "ដើម្បីរយៈពេលវែងអំពីរបៀប"),
            ("ជាមួយសាមសិបនាក់", "ជាមួយ 30 នាក់"),
        ]);
    }

    #[test]
    fn joined_numbers_look_the_same() {
        check(&[
            ("ម៉ោងបីទៅបួន", "ម៉ោង 3 ទៅ 4"),
            ("ដប់ទៅដប់ប្រាំនាទី", "10 ទៅ 15 នាទី"),
            ("ពីរទៅបីថ្ងៃ", "ពីរទៅបីថ្ងៃ"),
        ]);
    }

    #[test]
    fn khmer_digits_follow_the_setting() {
        assert_eq!(write_digits("ម្ភៃប្រាំដុល្លារ", true), "២៥ ដុល្លារ");
        assert_eq!(write_digits("ពីរចុចប្រាំ", true), "២.៥");
    }
}
