# Niyeay Voice Service

Optional, offline Khmer speech-to-text for the microphone button in Niyeay. Users install it on the page "Voice". See [ADR 10](../../docs/ADR/0010-installing-voice-typing.md).

- Typing works without this service.
- Sound stays on the user's computer. The service has no network code, keeps no recordings and never logs sound or text.
- Models are never downloaded without a click of the user or committed to Git.
- After changing a library, the model or the list of Python files, update `apps/desktop/src-tauri/src/voice/parts.rs`. Its tests notice a difference.

## Model

[Krama Khmer ASR v3](https://huggingface.co/Nukthean/krama-asr-khmer-onnx) by Nukthean, Apache-2.0, 384 MB. [ADR 7](../../docs/ADR/0007-voice-model-and-service.md) explains the choice.

For development, download these files of revision `9554f6e80d9055bb0ee19686fc6bb51f306442e4` into `services/voice/models/krama-v3`: `config.json`, `vocab.json`, `logmel_params.npz`, `encoder.int8.onnx` and `decoder.int8.onnx`. The Python file of the model is not needed. Then check them:

```powershell
$env:PYTHONPATH = "src"
uv run python -m niyeay_voice --model models/krama-v3 --check
```

The folder can be a link to another drive. Niyeay normally uses what was installed on the page "Voice", also in development. To use this folder and the code in `src` instead, name it before you start Niyeay:

```powershell
$env:NIYEAY_VOICE_MODEL = "models/krama-v3"
```

## Messages

Niyeay starts `python -m niyeay_voice --model FOLDER` and talks to it over standard input and output. Every message is one line of JSON in UTF-8. The service answers in order and stops when its input is closed.

| Niyeay sends | Answer |
|---|---|
| (start) | `{"type": "ready", "protocol": 1}` |
| `{"id": 1, "type": "load"}` | `{"id": 1, "type": "loaded", "seconds": 1.7}` |
| `{"id": 2, "type": "transcribe", "audio_bytes": 32000}`, then the sound | `{"id": 2, "type": "transcript", "text": "…", "audio_seconds": 1.0, "work_seconds": 0.3}` |
| `{"id": 3, "type": "shutdown"}` | `{"id": 3, "type": "stopped"}` |

The sound is 16 kHz, mono, 16-bit little-endian, without a file header, and at most 5 minutes long. A `transcribe` message can also have `"words": ["ដារ៉ា"]`, words that the user added. They are preferred if they sound about right. Complete silence is shortened to half a second, because the model invented sentences after some seconds of it. `load` is optional: it lets the model load while the user is still speaking.

An error looks like `{"id": 2, "type": "error", "code": "…", "message": "…"}`:

| Code | Meaning |
|---|---|
| `model_missing`, `model_damaged` | The model files are not there or not the right ones |
| `invalid_audio`, `audio_too_long` | This recording cannot be used |
| `out_of_memory`, `internal` | The recognition failed |
| `bad_request` | The conversation is broken. The service stops |

## Code

| File | Task |
|---|---|
| `service.py`, `protocol.py` | Conversation with Niyeay |
| `transcriber.py` | Recording to text |
| `known_words.py` | Prefers words such as names |
| `model.py`, `model_files.py` | Loading and running the model |
| `audio.py`, `features.py` | Preparing the sound |
| `decoding.py` | Search for the best text |
| `full_speed.py` | Stops Windows from slowing the service down |

## Record test sentences

`recording/sentences.tsv` has 80 sentences with everyday words, numbers, English words and names. This opens a page that records them one by one:

```powershell
python recording/record.py --speaker me
```

The recordings stay in `data/local/voice`, which Git ignores. Only record people who agree to it.

## Development

```powershell
uv sync
uv run pytest
```

One test needs the model. It runs if `NIYEAY_VOICE_MODEL` names the model folder.
