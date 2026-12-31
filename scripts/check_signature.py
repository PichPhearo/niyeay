"""Checks that installed copies of Niyeay would accept the update in latest.json.

It does the same checks as the updater of Tauri: the setup file must be signed with
the key of Niyeay, for exactly the version that latest.json names. Run it after
scripts/update_info.py:

    python scripts/check_signature.py

It needs OpenSSL 3 and only the Python standard library.
"""

from __future__ import annotations

import base64
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from update_info import CONFIG, SETUP_FILES

# What comes before the 32 bytes of an Ed25519 key in the format of OpenSSL.
KEY_START = bytes.fromhex("302a300506032b6570032100")
COMMENT = "trusted comment: "


def problem_with(setup: bytes, signature: str, public_key: str, version: str) -> str | None:
    """Why the update would be refused, or `None` if it is right.

    `signature` and `public_key` are texts in the format of Minisign, in Base64.
    """
    try:
        key = base64.b64decode(base64.b64decode(public_key).decode().splitlines()[1])
        _, first, comment, second = base64.b64decode(signature).decode().splitlines()
        first, second = base64.b64decode(first), base64.b64decode(second)
    except (ValueError, IndexError):
        return "The signature is not in the format of Minisign."
    # Both begin with two letters for the kind and eight bytes that name the key.
    if first[:2] != b"ED" or first[2:10] != key[2:10]:
        return "It was signed with another key."
    if not is_signed(hashlib.blake2b(setup).digest(), first[10:], key[10:]):
        return "The signature belongs to another file."
    text = comment.removeprefix(COMMENT)
    if not is_signed(first[10:] + text.encode(), second, key[10:]):
        return "The comment of the signature was changed."
    if f"version:{version}" not in text.split("\t"):
        return f"It was not signed for version {version}."
    return None


def is_signed(data: bytes, signature: bytes, key: bytes) -> bool:
    with tempfile.TemporaryDirectory() as name:
        folder = Path(name)
        for file, content in (("data", data), ("signature", signature), ("key", KEY_START + key)):
            (folder / file).write_bytes(content)
        command = "openssl pkeyutl -verify -rawin -pubin -keyform DER -inkey key -sigfile signature -in data"
        result = subprocess.run(command.split(), cwd=folder, capture_output=True, check=False)
    return result.returncode == 0


def main() -> int:
    config = json.loads(CONFIG.read_text(encoding="utf-8"))
    info = json.loads((SETUP_FILES / "latest.json").read_text(encoding="utf-8"))
    update = info["platforms"]["windows-x86_64"]
    setup = SETUP_FILES / update["url"].rsplit("/", 1)[1]
    key = config["plugins"]["updater"]["pubkey"]
    problem = problem_with(setup.read_bytes(), update["signature"], key, info["version"])
    print(problem or f"Installed copies accept {setup.name} as version {info['version']}.")
    return 1 if problem else 0


if __name__ == "__main__":
    sys.exit(main())
