# 13. A word list that may be published

- Status: Accepted
- Date: 2026-12-24

## Context

The repository contained 25 words. Development used 27,037 words from `data/local/`, which could not be published. Their main source, the [list by Chrea Chanchhunneng](https://github.com/Chhunneng/khmer-text-transliteration), is under the MIT license. But its Khmer words match the Chuon Nath dictionary data, which is under LGPL-2.1, and the list does not say where the words come from.

## Decision

Use each source only for what it can clearly give:

| Part | Source | License |
|---|---|---|
| Which Khmer words exist | [Samdei Type](https://huggingface.co/samdei/samdei-type-mini) word counts, [ICU](https://github.com/unicode-org/icu) Khmer dictionary | Apache-2.0, Unicode-3.0 |
| How common words and word pairs are | Samdei Type | Apache-2.0 |
| How words are typed | Chrea Chanchhunneng, and spellings learned from that list ([ADR 6](0006-guessed-spellings.md)) | MIT |
| Chat spellings and place names | [Samdei Type Resources](https://huggingface.co/datasets/samdei/samdei-type-resources) | CC0-1.0 |

- A word that only the Chhunneng list contains is left out. That is 461 of its 17,848 words.
- `pp` for Phnom Penh is left out. Typing is forgiving, so it also turned `app` and `RUPP` into Phnom Penh. `phone` for the Khmer word is left out because it is a translation.
- Development builds use the same list as the release, so everyone tests what users get.
- `crates/dictionary/examples/build_dictionary.rs` builds the files. `THIRD_PARTY_NOTICES.md` has the credits, which the About page shows.

## Results

26,586 words. Compared with the old development list, on messages of the Samdei Type Bench, with whole sentences:

| | Old list | New list |
|---|---|---|
| Wrong characters, 212 messages | 11.5% | 10.9% |
| Messages without a mistake | 11.3% | 13.7% |
| English letters kept | 92.2% | 92.2% |
| 300 single words, right first | 78.3% | 77.7% |
| 300 single words, in the first five | 95.3% | 95.0% |

A second set of 1,056 messages was measured in four parts. Wrong characters fell from 10.8–11.8% to 10.0–11.2%. The chat spellings and the bench come from the same project, so the gain may be smaller for other people. `pp` was found with these messages, so the row for English letters is not an independent result.

## Consequences

- The files need about 9 MB in the repository and in the app.
- The author of the spellings has not been asked. We rely on the MIT license in that repository. The origin of the spellings themselves is not documented there.
- This is our own reading of the licenses, not legal advice.
- Nearly all entries are `unverified`. Some words are misspellings from web text, and some guesses are wrong.
