# 5. Words typed in pieces

- Status: Accepted
- Date: 2026-12-23

## Context

People do not agree on where to put spaces in Romanized Khmer. Many type one between syllables, such as `sil pak` for សិល្បៈ. Each piece alone became a wrong word.

## Decision

- While a word is typed, also read it together with the one or two words before it. Compare the cost with keeping them separate, plus a small cost for each space (`space_inside`).
- Show joined words in the same list. Choosing one replaces the pieces.
- After a word that stayed Latin, such as `bro` in `bro pg`, only join letters that are exactly a known spelling, and do not put that first if the second part is a word of its own. This was added later, because `bro pg` became បង.
- Never join a word that the user picked, or across punctuation, a second space or a word with a capital letter that stayed Latin.

## Results

The cost was chosen with 264 messages from the tuning part of the bench in [ADR 4](0004-sentences-and-english-words.md). Measured on 212 other messages and on 125 single words that got a space after a syllable by a simple rule:

| | Separate | Joined |
|---|---|---|
| Wrong characters in messages | 14.4% | 13.9% |
| Words with a space, right first | 5.6% | 48.8% |
| Words with a space, right in the list | 6.4% | 60.8% |

These numbers choose each word from the words before it, without changing earlier words afterwards. They cannot be compared directly with ADR 4.

### Two later improvements

- When joining gives the same text as the separate words, the last word gets the lower cost of the two. Before, `rong cham` gave រងចាំ, because រង់ចាំ was only compared as a joined word and then dropped.
- `not_exact`: when the typed text is a known spelling of some word, words with another spelling cost 1.5 more. Before, `nham` gave ខ្ញុំ, which is far more common than ញ៉ាំ. The cost was chosen on the same 264 messages.

Together they changed the wrong characters in the 212 other messages from 13.8% to 12.7%. Single words that were right first stayed about the same (228 of 305, before 227).

## Consequences

- Two real words can sometimes be joined by mistake. The separate word stays in the list, and picking it keeps the word before.
- Each letter costs about three searches instead of one, a few milliseconds in total.
