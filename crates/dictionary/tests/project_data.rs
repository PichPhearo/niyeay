//! Checks the dictionary files that ship with Niyeay.

use std::path::Path;

use niyeay_dictionary::Dictionary;

#[test]
fn project_dictionary_is_valid() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/dictionary");
    let dictionary = Dictionary::load(&folder).unwrap_or_else(|error| panic!("{error}"));
    assert!(!dictionary.words().is_empty());
    assert!(!dictionary.spellings().is_empty());
}
