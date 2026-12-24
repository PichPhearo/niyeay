# 2. Dictionary files and Khmer text

- Status: Accepted
- Date: 2026-12-23

## Context

Contributors need to read and review dictionary changes. The same Khmer word can also be stored as different character sequences that look identical, which breaks lookups.

## Decision

- Store words and spellings as tab-separated text, and sources with their licences as TOML.
- Reject the whole dictionary if any entry is wrong, and report every mistake with its line.
- Store all Khmer text in the form described by [Unicode Technical Note 61](https://www.unicode.org/notes/tn61/) for modern Khmer.
- Always store subscript DA as subscript TA, because they look identical.

## Consequences

- Text from other programs must be normalized before it is compared with dictionary words.
- Some words are stored differently from dictionaries that use subscript DA. Native speakers should confirm this choice before release.
- Technical Note 61 is guidance, not part of the Unicode Standard, and may change.
- The check covers encoding only. People must still check that words are real and spelled correctly.
