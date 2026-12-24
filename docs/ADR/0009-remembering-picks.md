# 9. Remembering what the user picks

- Status: Accepted
- Date: 2026-12-24

## Context

Many spellings fit several Khmer words. A user who picks another word than the first should not have to do it again every time. Typed text was never saved before, so this must keep as little as possible.

The costs of the first and second suggestion for the 6,000 most common spellings differ by 6.5 in the middle case, and by 12.7 or more in one of ten. The word before changes a cost by about 1.

## Decision

- Remember a pick only when the user wanted something else than the first suggestion, or changed a word later. Accepting the first suggestion saves nothing.
- Keep one row for each spelling: the letters, the last picked text, and how often it was picked in a row, up to three. There is no date and no sentence. Rows are in the order of the alphabet.
- Put the picked word ahead of the best other one by 1.5 for each time. A fixed bonus would be too small for some spellings and too large for others. After one pick the word before can still decide. After three it hardly can.
- Only exactly the same letters count, with or without capitals. Letters can also be picked to stay as typed.
- Own words win against picks, because the user set their order on purpose.
- The user can turn it off, which also stops using what is saved, and can forget everything. SQLite then overwrites the deleted rows (`secure_delete`).
- The engine has a few picks of its own, for short words that are common in chats: `ok`, `hi`, `yes`, `no` and `lol` stay as typed. Picks and own words of the user win against them.

## Consequences

- One pick is enough in most cases, and a wrong pick is corrected by the next one.
- For a spelling that is used for two words equally often, the last pick comes first unless the word before clearly fits the other.
- Picks are not part of the export of own words.
