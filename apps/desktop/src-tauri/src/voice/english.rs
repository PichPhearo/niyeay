//! Writes some spoken English words in Latin letters.
//!
//! The voice model only knows Khmer letters, so "Facebook" becomes ហ្វេសប៊ុក.
//! These are spellings that the model really wrote. Words that people mostly
//! write in Khmer, such as ឆែក and វីដេអូ, stay.

use super::replace::{can_begin, ends_with_any, replace_apart, word};

struct Word {
    heard: &'static str,
    english: &'static str,
    /// Together with these, it is another word.
    not_after: &'static [&'static str],
    not_before: &'static [&'static str],
}

const fn simple(heard: &'static str, english: &'static str) -> Word {
    Word {
        heard,
        english,
        not_after: &[],
        not_before: &[],
    }
}

const WORDS: [Word; 23] = [
    simple("ហ្វេសប៊ុក", "Facebook"),
    simple("តេឡេក្រាម", "Telegram"),
    simple("យូធូប", "YouTube"),
    simple("វ៉ាយហ្វាយ", "Wi-Fi"),
    simple("អាយហ្វូន", "iPhone"),
    simple("អេប៊ីអេ", "ABA"),
    simple("អនឡាញ", "online"),
    simple("អ៊ីមែល", "email"),
    simple("ផាសវើដ", "password"),
    simple("ឡែបថប់", "laptop"),
    simple("មីធីង", "meeting"),
    simple("មេសេនជ័រ", "Messenger"),
    simple("ហ្គូហ្គល", "Google"),
    simple("អាប់ដេត", "update"),
    simple("ឌីឡេវេរី", "delivery"),
    // អែប and សេវ alone are also Khmer words.
    simple("ដោនឡូតអែប", "download app"),
    simple("ដោនឡូត", "download"),
    simple("សេវហ្វាល់", "save file"),
    simple("ហ្វាល់", "file"),
    simple("អ៊ីអន", "AEON"),
    Word {
        // ពិធីមង្គល and វិធីមហោស្រព.
        not_after: &["ិ"],
        not_before: &["ង"],
        ..simple("ធីម", "team")
    },
    Word {
        // ខារ៉ាអូខេ, karaoke.
        not_after: &["រ៉ា"],
        ..simple("អូខេ", "ok")
    },
    Word {
        // ប្រូតេអ៊ីន, ប្រូម៉ូសិន, ប្រូក្រាម and others.
        not_after: &["ប៉"],
        not_before: &["តេ", "តុង", "តូ", "ម៉ូ", "ក្រាម", "ស្តា", "ស្ដា", "ង", "ច", "ស"],
        ..simple("ប្រូ", "bro")
    },
];

/// Replaces the Khmer spellings of the known English words.
pub fn write_english(text: &str) -> String {
    let mut places = Vec::new();
    let mut at = 0;
    while let Some(next) = text[at..].chars().next() {
        let (before, rest) = text.split_at(at);
        let found = WORDS.iter().find(|known| known.is_at(before, rest));
        at += if let Some(known) = found {
            let end = at + known.heard.len();
            places.push((at..end, known.english.to_owned()));
            known.heard.len()
        } else {
            next.len_utf8()
        };
    }
    replace_apart(text, places)
}

impl Word {
    fn is_at(&self, before: &str, rest: &str) -> bool {
        let Some(length) = word(rest, self.heard) else {
            return false;
        };
        let after = &rest[length..];
        can_begin(before)
            && !ends_with_any(before, self.not_after)
            && !self
                .not_before
                .iter()
                .any(|letters| word(after, letters).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_words_are_written_in_english() {
        for (spoken, written) in [
            ("ខ្ញុំឃើញនៅលើហ្វេសប៊ុក", "ខ្ញុំឃើញនៅលើ Facebook"),
            ("វ៉ាយហ្វាយនៅផ្ទះខ្ញុំយឺតណាស់", "Wi-Fi នៅផ្ទះខ្ញុំយឺតណាស់"),
            ("អូខេប្រូចាំខ្ញុំឆែកមើលសិន", "ok bro ចាំខ្ញុំឆែកមើលសិន"),
            ("មានមីធីងជាមួយធីម។", "មាន meeting ជាមួយ team។"),
            ("ប្រូសុខសប្បាយ", "bro សុខសប្បាយ"),
            ("ដោនឡូតអែបនេះទៅ", "download app នេះទៅ"),
            ("ត្រូវអាប់ដេតកុំព្យូទ័រសិន", "ត្រូវ update កុំព្យូទ័រសិន"),
            ("កុំភ្លេចសេវហ្វាល់", "កុំភ្លេច save file"),
            ("ទៅអ៊ីអនជាមួយខ្ញុំទេ", "ទៅ AEON ជាមួយខ្ញុំទេ"),
            ("វីដេអូនោះនៅលើយូធូប?", "វីដេអូនោះនៅលើ YouTube?"),
        ] {
            assert_eq!(write_english(spoken), written);
        }
    }

    #[test]
    fn khmer_words_that_look_like_them_stay() {
        for text in [
            "ពិធីមង្គលការ",
            "កម្មវិធីមហោស្រព",
            "វិធីមួយ",
            "សេវាកម្ម",
            "ទៅច្រៀងខារ៉ាអូខេ",
            "ប្រូតេអ៊ីន",
            "ប្រូតុង",
            "ប្រូម៉ូសិនថ្មី",
            "កម្មវិធីប្រូក្រាម",
        ] {
            assert_eq!(write_english(text), text);
        }
    }
}
