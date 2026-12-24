# 8. The user's settings and own words

- Status: Accepted
- Date: 2026-12-24

## Context

Users need settings that stay, and a way to teach Niyeay their own spellings, names and short forms. Building the engine from the large dictionary takes too long to do it after every change.

## Decision

- Keep settings and own words in one SQLite file, `niyeay.sqlite`, in the data folder of the app. The crate `niyeay-user-data` owns it and knows nothing about Tauri. SQLite is built into the program.
- Number the versions of the file with `user_version`. Never open a file from a newer version, and never replace a damaged one. Niyeay then works with its usual settings.
- Put own words into the same search tree as the dictionary, and take them out again before each change. Only the nodes on their paths are worked out again.
- For exactly the letters of an own word, its Khmer texts always come first, in the order of the user. Context, frequency and English words do not change that.
- In all other cases own words behave like dictionary words: they can be completed, misspelled, joined from pieces and used in sentences. A word that the dictionary does not know counts as 1000 times rarer than the most common word.
- Do not save "Start with Windows". Windows keeps it, and the Task Manager can change it too.

## Consequences

- A change works at once, also in an open typing box.
- Adding a word never changes the cost of other words. Tests compare the engine with a fresh one after words were changed and removed.
- An own spelling that is also an English word always becomes Khmer. The typed text stays in the list.
- The order of the user is fixed, so the engine does not choose between the texts of an own word by context.
