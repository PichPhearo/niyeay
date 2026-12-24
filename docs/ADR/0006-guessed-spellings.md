# 6. Guessed spellings for words that have none

- Status: Accepted
- Date: 2026-12-23

## Context

Niyeay finds a word by its known spellings ([ADR 3](0003-matching-by-known-spellings.md)). 9,945 words in the counted Khmer text had none, about 17% of all word use there. Writing them by hand is slow, and each word helps only itself.

## Decision

- `scripts/guess_spellings.py` learns from the known spellings how each Khmer letter is usually written, depending on its series and its neighbours. It then writes up to three spellings for every counted word that has none. It needs only Python and runs on a developer's computer, never in the app.
- These spellings have the kind `guess`. The engine adds a small cost to them (`guess`), so a real spelling wins when both fit.
- A word is left out when it differs in one sign from a word that is at least five times as common and is typed the same. The counted text contains many misspellings, such as ពត៌មាន.
- The importer takes a guess only for words without a real spelling. The script does not learn from guesses.
- Guesses learned from the Chhunneng list stay in `data/local/`, like the list itself. [ADR 13](0013-publishable-word-list.md) changed this.

## Results

500 known words were hidden, together with all longer words that contain them. Then their real spellings were typed:

| | Right word first | In the list |
|---|---|---|
| Without a spelling | 0.8% | 3.7% |
| With guesses | 67.1% | 86.8% |

Messages and words that were not used for any choice:

| | Before | With guesses |
|---|---|---|
| Wrong characters in 212 messages | 12.7% | 11.3% |
| Messages without a mistake | 17 | 22 |
| 305 single words, right first | 74.8% | 76.7% |
| 305 single words, in the list | 90.8% | 94.1% |
| English words kept | 47 of 53 | 47 of 53 |

The cost of a guess, 0.3, was chosen on 264 other messages. Without it, misspellings came first more often. With more, hidden words were found less often. The hidden words above were also looked at for that choice, so their result may be slightly too good.

The word list uses 49 MB of memory instead of 31 MB. A letter still takes about 1 ms.

## Consequences

- Some guesses are wrong, mostly for words that are not said as they are written, such as អាជ្ញាធរ. A native speaker's spelling in `data/dictionary` replaces the guesses for that word at the next import.
- The rule against misspellings also removes some real words: 4.1% when tried on known words.
- Some misspellings remain.
