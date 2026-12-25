# 15. A small model that reads the whole sentence

- Status: Accepted
- Date: 2026-12-25

## Context

The engine looks up each typed word in the dictionary and then compares neighbours. In 35% of its wrong letters the right word was already among the first five suggestions, but not the first one. Pairs of words say too little about a sentence: `knhom nuk` becomes ខ្ញុំអ្នក instead of ខ្ញុំនឹក.

The suggestions after the first often did not sound like the typed word. `psar` also gave បន្ត, only because that word is so common.

Basic typing must not need a large model, a graphics card or the internet.

## Decision

- Niyeay contains [Samdei Type Mini](https://huggingface.co/samdei/samdei-type-mini), a model with 7.2 million parameters under the Apache License 2.0. Its files need 7.4 MB. Nothing is downloaded later.
- `crates/sentence-model` runs it on the processor with [RTen](https://github.com/robertknight/rten). That library is written in Rust, so there is no extra program file. ONNX Runtime was about 5 milliseconds faster for a piece of a sentence, but needs a file of 23 MB.
- The engine stays in charge and does not know the model. It only has the interface `SentenceReader`, which proposes texts for up to eight typed words with a cost for each. `sentence_model.rs` in the desktop app connects the two. The website uses the engine without the model.
- `advice.rs` splits each proposed text into the typed words and adds the cost that the engine gives to them. The text of the engine is always one of the choices. The lowest sum wins.
- The model has no say about:
  - words from "My Words", and words that the user picked before,
  - names and English words with a capital letter that the engine keeps, such as `TrueMoney`,
  - longer English words that the engine keeps, such as `router`,
  - shortcuts without a vowel, such as `hz`.
- The model also sorts the suggestions after the first by how well they fit the typed letters. It compares twelve words of the engine and adds known words of its own. The best completion, joined words and picked words keep their places. This is not done for shortcuts without a vowel and for own words.
- Without the model, a different vowel costs less than a different consonant, because people leave out and change vowels much more often.
- It can keep a Latin word or turn it into Khmer, but never respell it.
- The model is used for the suggestions while typing, for earlier words of the sentence, and for selected text. Only the newest letters wait for it.
- While a word is typed, the model reads it with the three words before it. Seven took twice as long in long sentences and were not better. When the word is finished, up to eight words are read together.
- The switch "Read the whole sentence" on the page "Typing" turns it off and frees its memory. If the model fails, typing works as before.

## Results

Messages of the Samdei Type Bench. The balance between model and engine was chosen with other messages than these.

| 1,048 messages | Without | With |
|---|---|---|
| Wrong characters | 9.9% | 5.1% |
| Messages without a mistake | 13.6% | 27.3% |
| Wrong characters, 155 messages mostly typed by people | 12.6% | 5.5% |

English words kept: 85.7% without, 90.4% with. Of the messages, 687 got better, 221 stayed the same and 140 got worse.

Typed word by word as in the app, always with the first suggestion, 305 of these messages had 10.7% wrong characters without the model and 6.2% with it.

Single words from the same messages, in 2,259 spellings:

| | Without the model | Model only for the first | Model for all |
|---|---|---|---|
| Right word first | 63.4% | 76.8% | 76.8% |
| Right word among the five | 86.2% | 90.0% | 94.6% |
| Suggestions after the first that sound different | 15.5% | 17.2% | 7.7% |

What sounds different was decided by the model itself, so the last row only shows a direction.

On a laptop with 16 threads a new letter takes 14 milliseconds in the middle and 24 for the slowest 5%. The model uses one thread. It needs about 26 MB of memory, and the setup file grows from 4.2 to 10.9 MB.

## Consequences

- The bench and the model come from the same project, so the gain may be smaller for other people.
- An extra cost for rare words made whole sentences worse, so there is none. A few spellings such as `sleng` for សំឡេង are usual picks instead, because the model prefers a rare word like ស្លែង.
- Some words get worse. The model prefers សុំ for `som`, for example, where សូម was right. Picking the other word once corrects it for good.
- Selected text takes longer: 5,000 letters need 5 seconds instead of 2. Usual messages need a fraction of a second.
- Slow computers have not been tested.
- The training data of the model is under CC BY-SA 4.0. Its makers publish the model under the Apache License 2.0, and we rely on that. This is our own reading, not legal advice.
