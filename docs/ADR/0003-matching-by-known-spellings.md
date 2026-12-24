# 3. Matching by known spellings

- Status: Accepted
- Date: 2026-12-23

## Context

The first design planned hand-made rules from Khmer letters to Latin letters. That needs many linguistic decisions that only native speakers can make. A list of words with known Romanized spellings was available for development.

## Decision

- Compare the typed letters with the known spellings of each word, and allow differences at a cost.
- Learn the usual differences, such as `j` for `ch`, from words that have several spellings. Store them in `rules.tsv`, so people can review them.
- Rank by the cost of the differences plus how rare the word is. Unfinished words cost extra.
- Keep the search state after every letter, so typing and backspace are cheap.

## Consequences

- No linguistic rule is invented, and no AI model is needed.
- A word without a known spelling cannot be found. Rules from Khmer letters may still be needed for those.
- Accuracy depends on the word list. Measure it with the `evaluate` example, on spellings that are not in the dictionary data.

## First results

Measured with the local development list on 300 hand-typed inputs that were not used for building or tuning. They come from the same author as the list, so results for other people may be lower.

| Measure | Result |
|---|---|
| Right word first | 67.7% |
| Right word in the first five | 82.7% |
| Wanted word missing from the list | 33 of 300 |
| Same test without the learned rules | 65.0% first, 79.0% in five |
