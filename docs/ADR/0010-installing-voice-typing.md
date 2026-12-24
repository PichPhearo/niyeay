# 10. Installing voice typing

- Status: Accepted
- Date: 2026-12-24

## Context

Voice typing needs Python, two libraries and a model, together 424 MB. Most users only type, so the Niyeay installer must stay small, and nothing large may be downloaded without being asked for.

## Decision

- The page "Voice" has one button that says how much it downloads. Nothing starts without that click.
- The files come from their makers: Python from python.org, NumPy and ONNX Runtime from pypi.org, the model from huggingface.co. Niyeay needs no server of its own.
- `parts.rs` names one exact version of each file with its size and SHA-256 value. A file with another value is deleted and never opened. Tests compare the list with `uv.lock` and `model_files.py`.
- Only HTTPS is used, with the certificates of Windows.
- A download that was cancelled, lost or interrupted by closing Niyeay goes on where it stopped.
- Everything goes into the folder `voice` in the local data of the app. `complete.txt` is written last, so half an installation is never used. A new version of Niyeay with other parts asks for the download again.
- Python is the small "embeddable" version. It is not installed in Windows, and its `_pth` file limits it to its own folders, because it otherwise mixed in parts of another Python on the computer and crashed.
- The code of the service is part of Niyeay and is written next to Python when it starts, so both always fit together.
- "Remove" deletes only this folder.
- A development copy installs and removes voice typing like that of a user. Only if `NIYEAY_VOICE_MODEL` names a model, it uses `services/voice/.venv` with that one, and cannot remove it.
- New libraries: `ureq` (downloads), `zip` and `sha2`. All are MIT or Apache-2.0.

## Consequences

- If one of the files disappears from its site, new installations fail until Niyeay gets a new list.
- ONNX Runtime needs the Visual C++ Redistributable of Microsoft. Many computers have it, but a new Windows may not. Niyeay checks this before the download and shows the address. It has not been tested on a new Windows.
- Only Windows on x86-64 is supported so far.
