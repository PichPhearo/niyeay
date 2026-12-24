# 11. Khmer numbers and punctuation

- Status: Accepted
- Date: 2026-12-24

## Context

Only words could be typed in Khmer. ១២៣, ។, ៕, ៗ and ៛ had to be copied from somewhere else. People write both 123 and ១២៣, and a dot also belongs to decimals, versions and web addresses.

## Decision

- Show signs as suggestions, like words. Nothing new has to be learned, and Esc keeps what was typed.
- A number offers 123 and ១២៣, and the price with ៛. The user chooses in the settings which kind comes first. At first it is 123, as before.
- A dot directly after a Khmer word offers ។ first, then the dot and ៕. After a number the dot comes first, because it is probably a decimal.
- ៛ also comes after the word រៀល, and ៗ after a word that is typed twice. So no Latin spelling had to be made up for them.
- Numbers and dots after Latin letters that stay, as in `MP3` or `v1.2`, are left alone.
- The word after a number is chosen as if a number word such as បី or លាន stood there, because the word data has no digits. So `3 nak` becomes 3 នាក់, not 3 អ្នក. មួយ is left out, because it is mostly used like "a".
- Signs are not remembered as picks and are not part of a sentence that may still change.
- `signs.rs` in the transliteration crate decides what is offered. The page only finds the number or dot and handles the keys.

## Consequences

- While the suggestions for a number are open, the number keys belong to the number. Another suggestion is chosen with the arrow keys or the mouse.
- Space is typed after a sign. After a Khmer word it is not.
- Khmer abbreviations with dots, such as គ.ស., end with ។ unless the user presses Esc.
- While the suggestions for a word are open, a number key still chooses one of them. So `MP3` needs Esc after `MP`.
