# ADR 20: Corrected words for everybody

Status: accepted

## Context

Users report words that Niyeay writes wrong ([ADR 19](0019-reports-of-wrong-words.md)). Each correction then needed a change in the dictionary, a new version for Windows and for the Mac, and an update by every user. That is too much work for one word.

## Decision

- A report of a single word has the buttons "Add" and "Ignore" in Telegram. "Add" puts the word on a list on the website, and "Undo" takes it back. A person always decides, because strangers can send bad words.
- Niyeay downloads the list from `https://niyeay.pichphearo.dev/api/words`, 30 seconds after the start and then once a day, and keeps the last one for the time without internet. The request contains only the version of Niyeay. The website sees the internet address, as with any web page.
- The user can turn this off on the page "Typing". Then Niyeay does not download the list and does not use the saved one.
- A corrected word comes first for exactly its letters, like the few words that are built in for this. If the sentence model reads the sentence and another word is known together with a neighbour, that one stays. Own words and picks of the user always win.
- The list is text: a title, and then one line for each word with the letters, a tab and the Khmer word. A Khmer word must pass the same check as an own word of the user. Everything else is left out, so the list can only change words.

## Why not in the dictionary at once

The dictionary is part of the program, is checked by tests, and is public. Corrected words can be moved into it now and then with a new version.

## Why not GitHub

A list in the repository would need a token that may change the code. The website already has the bot, and its database is only for these words.

## Consequences

- A correction reaches users within about a day, also on the Mac, which cannot update itself.
- Whole sentences have no button. They are still corrected by hand.
- Who controls the chat in Telegram or the website can change the words of all users, but nothing else. Turning on two-step verification for both is important.
- Without the website, Niyeay uses the last list and works as before.
- The format may only get more columns. Installed copies ignore them. Another title makes them ignore the whole list and keep the old one.
