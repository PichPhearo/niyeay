# 16. Digits for spoken numbers

- Status: Accepted
- Date: 2026-12-29

## Context

The voice model writes numbers as words, without spaces: ម្ភៃប្រាំដុល្លារ. People write 25 ដុល្លារ. In 2,155 chat messages, times, dates and prices mostly have digits. Small amounts are written both ways, and មួយ is nearly always a word, because it also means "a".

## Decision

- Rules in `voice/numbers.rs` in the app replace the words after the recognition. No model is needed. The setting for 123 or ១២៣ is used here too.
- Numbers above ten get digits. Numbers up to ten only get them beside a word that asks for it, such as ម៉ោង, ថ្ងៃទី, លេខ, ដុល្លារ, ភាគរយ or គីឡូ. So ពីរនាក់ stays.
- Whole millions keep their word: 3 លាន.
- When a number is not clear, its words stay. They are never wrong. ពីរពាន់ប្រាំដុល្លារ can be 2005 or 2500, and ពីរបីនាក់ is a guess, not 23.
- In riel the short form is clear, because prices are multiples of 100: ពីរពាន់ប្រាំរៀល is 2500 រៀល.
- Several numbers in a row become one long number only if they begin with សូន្យ or follow លេខ. A phone number is written 012 345 678.

## Results

The voice model heard the 127 recordings of the FLEURS Khmer test set whose text has digits. Of the 183 numbers in these texts, 143 were written in the same way as in the text, and none before. The others were misheard, said differently than written, or stayed words. The rules were adjusted with these recordings, so new ones may do worse.

In 2,490 written texts without spaces, the rules changed 70 places. All of them were numbers.

One person also read 17 sentences with numbers into a laptop microphone. 10 came out exactly as wanted. The others were misheard, mostly where the person spoke numbers quickly: រយ became ឱ្យ or អា, and ប្រាំ became ភាគ. The rules do not repair this, because a wrong price that looks right is worse than a strange word.

## Consequences

- The first number of a guess stays a word too: សាមសិបសែសិប, "thirty or forty".
- ប្រាំមួយ is read as 6, never as 5 and 1.
- ៛, $ and % are not used. The words for them stay.
