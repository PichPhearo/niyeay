# 4. Sentences and English words

- Status: Accepted
- Date: 2026-12-23

## Context

The right word often depends on its neighbours: `der` can be ដើរ or ដែរ. People also mix English words such as `Game` into Khmer, and those must stay as typed.

## Decision

- Count how often one word follows another (`pairs.tsv`) and use it together with how common the word is. This is a table of counts, not an AI model.
- Choose the words of a sentence together. A later word may change an earlier one, up to eight words back.
- Never change a word the user picked. Clicking a converted word shows its suggestions again.
- Let the typed text compete with the Khmer words. It costs less if it is in `english.txt`, and less again with a capital letter. A close Khmer spelling still wins, so `mean` becomes មាន.
- Allow words typed without a space between them, but only at a high cost.

## Consequences

- Names and brands that are not in the list can still be turned into Khmer. Esc keeps the typed letters.
- An English word that is also a common Khmer spelling becomes Khmer. The original is always in the list.
- The release dictionary has no word pairs yet, so sentence context only works with the local development data. [ADR 13](0013-publishable-word-list.md) changed this.

## First results

Measured with the local development data on 1,057 messages from the Samdei Type Bench that were not used for tuning. 240 other messages from it were used to choose the weights. The word pairs and the bench come from the same project, so results for other people may be lower. Spaces and commas are ignored.

| Method | Wrong characters |
|---|---|
| Each word alone | about 16.4% |
| Using the word before | about 15.9% |
| Whole sentence | about 14.9% |

With whole sentences, about 7% of the messages were completely right, about 91% of the English letters were kept, and Latin letters left by mistake were about 3% of the text. Single words, on the 300 inputs of [ADR 3](0003-matching-by-known-spellings.md): 71.0% first and 86.0% in the first five.

Measure again with the `evaluate_sentences` example.

## Update, 2026-12-23

The import had skipped spellings with spaces or apostrophes, such as `ov puk` for ឪពុក. With them, whole sentences have about 13.9% wrong characters and 8.6% of the messages are completely right. Single words: 75.7% first and 90.7% in the first five. 25 of the 300 single words are still not in the dictionary.
