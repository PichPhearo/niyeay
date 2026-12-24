---
name: khmer-transliteration
description: Use when developing Romanized Khmer conversion, Khmer phonetic mapping, candidate generation, dictionary matching, word segmentation, ranking, and transliteration tests.
---

# Khmer Transliteration Engineering

## Objective

Develop a lightweight Romanized Khmer to Khmer conversion engine.

Example:
knh -> ខ្ញុំ
jg -> ចង់
tv -> ទៅ
rean -> រៀន

These examples are initial test targets, not a complete conversion specification.

## Core requirements

- Rust implementation.
- Offline operation.
- Fast incremental conversion.
- Multiple candidate support.
- Automatic best-candidate selection.
- User-selectable alternatives.
- Context-aware ranking.
- Unknown word handling.

## Important linguistic considerations

Romanized Khmer has no single universally followed spelling convention.

Different users may type the same Khmer word differently.

The engine must:

1. Support configurable transliteration rules.
2. Allow multiple possible matches.
3. Rank candidates.
4. Preserve original input.
5. Support ambiguous spellings.
6. Support incomplete words.
7. Avoid destructive conversion.

## Candidate interface

Return structured candidates containing:

- Khmer text.
- Original Romanized input.
- Confidence or ranking score.
- Candidate source.
- Optional word segmentation information.

Scores must be treated as ranking signals, not guaranteed probabilities.

## Data

- Keep vocabulary separate from source code.
- Record dictionary sources.
- Track licensing.
- Avoid invented vocabulary.
- Support future community contributions.

## Testing

Test:
- Common words.
- Full sentences.
- Ambiguous input.
- Incomplete input.
- Unknown input.
- Mixed Khmer and English.
- Incremental typing.
- Unicode correctness.

Do not use an LLM as a mandatory transliteration dependency.
