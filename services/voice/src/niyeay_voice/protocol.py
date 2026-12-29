"""The messages between Niyeay and this service, over standard input and output.

Every message is one line of JSON. After a `transcribe` line, the sound itself
follows as raw bytes. README.md describes all messages.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from typing import BinaryIO, Literal

VERSION = 1
# Room for the known words.
_LONGEST_LINE = 1 << 17
_SKIP_BYTES = 1 << 16

RequestType = Literal["load", "transcribe", "shutdown"]


class BrokenConversation(Exception):
    """The start of the next message can no longer be found, so the service must stop."""


class NobodyListens(Exception):
    """Niyeay ended while the service was working."""


@dataclass(frozen=True)
class Request:
    id: int
    type: RequestType
    audio_bytes: int = 0
    # Words that may be said, such as names.
    words: tuple[str, ...] = ()


def read_request(stream: BinaryIO) -> Request | None:
    """Read the next request. None means Niyeay closed the connection."""
    line = stream.readline(_LONGEST_LINE)
    if not line:
        return None
    if not line.endswith(b"\n"):
        raise BrokenConversation("the request is cut off or too long")
    try:
        message = json.loads(line)
    except ValueError as error:
        raise BrokenConversation("the request is not JSON") from error
    if not isinstance(message, dict):
        raise BrokenConversation("the request is not an object")
    request_id, kind = message.get("id"), message.get("type")
    if not _is_count(request_id) or kind not in ("load", "transcribe", "shutdown"):
        raise BrokenConversation("the request has no valid id and type")
    audio_bytes = message.get("audio_bytes", 0)
    if not _is_count(audio_bytes) or (kind == "transcribe") != ("audio_bytes" in message):
        raise BrokenConversation("the request has no valid audio_bytes")
    words = message.get("words", [])
    if not isinstance(words, list) or not all(isinstance(word, str) for word in words):
        raise BrokenConversation("the request has no valid words")
    return Request(request_id, kind, audio_bytes, tuple(words))


def read_audio(stream: BinaryIO, size: int) -> bytes:
    data = stream.read(size)
    if len(data) != size:
        raise BrokenConversation("the sound is cut off")
    return data


def skip_audio(stream: BinaryIO, size: int) -> None:
    """Pass over sound that is too long, without keeping it in memory."""
    while size > 0:
        size -= len(read_audio(stream, min(size, _SKIP_BYTES)))


def write_message(stream: BinaryIO, message: dict[str, object]) -> None:
    try:
        stream.write(json.dumps(message, ensure_ascii=False).encode("utf-8") + b"\n")
        stream.flush()
    except OSError as error:  # Windows has no single error for a closed connection
        raise NobodyListens from error


def _is_count(value: object) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0
