# 7. Voice model and voice service

- Status: Accepted
- Date: 2026-12-23

## Context

Voice typing must work offline on computers without a graphics card and with 8 GB of memory. The first candidate was Qwen3-ASR-0.6B-Khmer.

## Decision

- Use Krama Khmer ASR v3 (Apache-2.0, 384 MB) with ONNX Runtime on the processor. No PyTorch and no CUDA.
- Keep the service a separate Python program that Niyeay starts on request. They talk over standard input and output, so no network port is opened.
- The desktop app records with `cpal` (Apache-2.0), not the web page. Recording then starts at once and needs no web permission.
- The recognition code is our own. The Python file that comes with the model is not used.
- The service checks the size of the model files before loading. `--check` compares their SHA-256 values.

## Results

Both models heard the same 100 random recordings of the FLEURS Khmer test set. Spaces and punctuation are not counted. The models write numbers and English words in Khmer letters, so the main result uses the 59 recordings that have neither.

| | Krama | Qwen3-ASR-0.6B-Khmer |
|---|---|---|
| Wrong characters, Khmer only | 3.1% | 7.1% |
| Wrong characters, all recordings | 9.5% | 17.1% |
| Recordings without a mistake | 19 of 59 | 6 of 59 |
| Work for 10 s of speech | 1.8 s | 3.8 s |
| Most memory | 1.0 GB | 2.4 GB |

Qwen ran as an 8-bit ONNX copy made for graphics cards, with a setting added that makes it about 13 times faster on processors. On its worst recording the unchanged copy gave the same text. The original PyTorch model was not tested. Krama used 4 threads and Qwen 6, on an Intel i7-13620H.

The finished service: 3.1% wrong characters, 0.85 GB of memory, about 1 s to start and 2 s to load the model. 8 s of speech take about 1 s.

Krama with 20 other recordings:

| Condition | Wrong characters |
|---|---|
| Unchanged | 4.9% |
| Very quiet voice | 4.8% |
| Slow (0.75×), fast (1.4×) | 5.2%, 6.9% |
| Steady noise, 15 dB and 5 dB below the voice | 6.5%, 14.7% |
| Other people talking, 15 dB and 5 dB below the voice | 9.7%, 26.3% |

It wrote nothing for silence, hiss and hum.

## The first and the last word

In real use, the text was worse than from test recordings, mostly at the start and at the end. The app lost sound there: people spoke before the microphone was on, and let go of the keys during the last word. This was measured with 36 Khmer sentences of one person, cut at the edges of the speech:

| Sound | Wrong characters |
|---|---|
| Complete, with some silence around it | 4.4% |
| First 0.1 seconds missing | 14.1% |
| Ends with the speech | 7.6% |
| Last 0.1 seconds missing | 11.0% |
| Ten times quieter | 3.9% |
| Loud noise in the background (10 dB) | 10.8% |

So the app says that it listens only when the first sound has arrived, and records 0.4 seconds longer. Adding silence by computation did not help other speakers (6.5% and 6.7%), so the app does not do it.

## Consequences

- English words and numbers come out in Khmer letters. The model has no Latin letters or digits. The app turns numbers into digits, see [ADR 16](0016-spoken-numbers.md).
- The output has no spaces. The model ends nearly every recording with ។, even a single word, so the service removes the last one.
- It writes ។ after most questions too. `question.rs` in the app replaces it with ? when the words of the sentence clearly ask something, such as តើ, ឬទេ or អ្វី at the end. It is a list of rules, not a model. Questions that only the voice shows stay without a mark.
- Krama was trained partly on other recordings of FLEURS, so real use may be worse. One person read 50 sentences into a laptop microphone: 3.1% wrong characters in 15 everyday sentences, but none of the 10 with English words was right, because these come out in Khmer letters. [ADR 17](0017-english-words-and-names-in-speech.md) improves this. It has not been tested on a slower computer.
- Windows slows down programs without a window, here about eleven times. The service turns that off for itself while it works.
- A graphics card is not used. It can be added later if slower computers need it.
