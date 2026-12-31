"""Tests for scripts/check_signature.py. Run from the project folder:

uv run --project services/voice pytest tests
"""

import base64
import hashlib
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parents[1] / "scripts"))

from check_signature import problem_with

SETUP = b"the setup file"
NAME = b"12345678"


class Key:
    """A new key, which signs like the tool of Tauri."""

    def __init__(self, folder: Path) -> None:
        self.folder = folder
        folder.mkdir()
        self.openssl("genpkey -algorithm ed25519 -out key")
        self.openssl("pkey -in key -pubout -outform DER -out public")
        self.public = encoded("comment", b"Ed" + NAME + (folder / "public").read_bytes()[-32:])

    def openssl(self, command: str) -> None:
        subprocess.run(["openssl", *command.split()], cwd=self.folder, check=True, capture_output=True)

    def signed(self, data: bytes) -> bytes:
        (self.folder / "data").write_bytes(data)
        self.openssl("pkeyutl -sign -rawin -inkey key -in data -out signature")
        return (self.folder / "signature").read_bytes()

    def sign(self, setup: bytes, version: str) -> str:
        first = self.signed(hashlib.blake2b(setup).digest())
        text = f"timestamp:1\tfile:setup.exe\tversion:{version}"
        second = self.signed(first + text.encode())
        return encoded("comment", b"ED" + NAME + first, f"trusted comment: {text}", second)


def encoded(*lines: str | bytes) -> str:
    texts = [base64.b64encode(line).decode() if isinstance(line, bytes) else line for line in lines]
    return base64.b64encode("\n".join(texts).encode()).decode()


@pytest.fixture
def key(tmp_path: Path) -> Key:
    return Key(tmp_path / "key")


def test_accepts_the_signed_file(key: Key) -> None:
    assert problem_with(SETUP, key.sign(SETUP, "0.2.0"), key.public, "0.2.0") is None


def test_refuses_another_file_and_another_version(key: Key) -> None:
    signature = key.sign(SETUP, "0.2.0")
    assert "another file" in str(problem_with(b"a virus", signature, key.public, "0.2.0"))
    assert "for version 0.2" in str(problem_with(SETUP, signature, key.public, "0.2"))


def test_refuses_the_key_of_somebody_else(key: Key, tmp_path: Path) -> None:
    other = Key(tmp_path / "other")
    # The name of the key is the same, so only the mathematics can tell.
    assert problem_with(SETUP, other.sign(SETUP, "0.2.0"), key.public, "0.2.0") is not None


def test_refuses_a_changed_version_in_the_signature(key: Key) -> None:
    lines = base64.b64decode(key.sign(SETUP, "0.1.0")).decode().replace("0.1.0", "0.2.0")
    changed = base64.b64encode(lines.encode()).decode()
    assert "was changed" in str(problem_with(SETUP, changed, key.public, "0.2.0"))


def test_refuses_something_that_is_not_a_signature(key: Key) -> None:
    for text in ("", "hello", base64.b64encode(b"one line").decode()):
        assert "format" in str(problem_with(SETUP, text, key.public, "0.2.0"))
