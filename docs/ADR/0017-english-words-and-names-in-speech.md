# 17. English words and names in speech

- Status: Accepted
- Date: 2026-12-29

## Context

The voice model only knows Khmer letters. It hears "Facebook" correctly, but writes ហ្វេសប៊ុក. Names have several spellings that sound the same, such as ដារ៉ា and តារា, and the model takes the one it saw most.

## Decision

English words:

- `voice/english.rs` in the app has a short list of spellings that the model really wrote, with the English word for each. Spellings are not guessed.
- Words that people mostly write in Khmer stay: ឆែក is 25 times in our chat messages, "check" 3 times.
- Short spellings can be a part of Khmer words, such as ធីម in ពិធីមង្គល. The list names these cases.

Names:

- The app sends the Khmer texts of "My Words" to the voice service with each recording, at most the 300 newest. They stay on the computer.
- While the service searches for the best text, every letter of such a word gets a bonus of 0.8. So the user's spelling wins if the sound fits about as well. `known_words.py` explains the details.
- The search keeps its 8 usual texts and up to 4 more with known words. When both shared the 8 places, a wrong beginning of a name could push out the right text.
- Words of fewer than four characters get no bonus.
- There is no built-in list of names. It could not know which spelling a person uses.

## Results

One person read 25 sentences with English words into a laptop microphone. The first row is without the list and without digits for numbers.

| | Wrong characters | Sentences without a mistake |
|---|---|---|
| Before | 43.9% | 0 |
| Now | 16.9% | 11 |

Three more only have ឆែក, វីដេអូ or ហ្គេម in Khmer. The list was made from the same recordings, so other words are not better yet.

For names, 118 recordings of the FLEURS Khmer test set were used, with 57 known words: 17 foreign names from these recordings and 40 common Khmer names.

| Bonus per letter | 0 | 0.3 | 0.5 | 0.8 |
|---|---|---|---|---|
| Names found, of 17 | 2 | 6 | 6 | 7 |
| Wrong characters without names | 6.30% | 6.31% | 6.34% | 6.30% |

The same person read 19 sentences with Khmer names. Of the 20 names of people in them, 14 were right without help. Together with two places, 15 of 22 were right without help and 19 with all of them in "My Words". With a bonus of 1.2 it was 21, but the model also wrote a name that nobody said.

## Consequences

- A name that is not in "My Words" is written as the model likes.
- English words that the model hears differently each time, such as "Zoom", are not on the list.
