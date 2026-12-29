"""Answers Niyeay's requests one after the other.

The service loads the model at the first request that needs it. It keeps no
recordings and never logs sound or text.
"""

from __future__ import annotations

import time
from collections.abc import Callable
from typing import TYPE_CHECKING, BinaryIO

from . import protocol
from .audio import LONGEST_BYTES, LONGEST_SECONDS, SAMPLE_RATE, InvalidAudio, from_pcm16
from .full_speed import full_speed
from .model_files import ModelDamaged, ModelMissing
from .protocol import BrokenConversation, Request

if TYPE_CHECKING:
    from .transcriber import SpeechModel


class AudioTooLong(Exception):
    pass


# The codes that Niyeay can turn into a message for the user.
_CODES: tuple[tuple[type[Exception], str], ...] = (
    (InvalidAudio, "invalid_audio"),
    (AudioTooLong, "audio_too_long"),
    (ModelMissing, "model_missing"),
    (ModelDamaged, "model_damaged"),
    (MemoryError, "out_of_memory"),
)


class Service:
    def __init__(
        self, requests: BinaryIO, answers: BinaryIO, load_model: Callable[[], SpeechModel]
    ) -> None:
        self._requests = requests
        self._answers = answers
        self._load_model = load_model
        self._model: SpeechModel | None = None

    def run(self) -> int:
        """Work until Niyeay asks to stop or closes the connection. Return the exit code."""
        self._answer({"type": "ready", "protocol": protocol.VERSION})
        try:
            while (request := protocol.read_request(self._requests)) is not None:
                if request.type == "shutdown":
                    self._answer({"id": request.id, "type": "stopped"})
                    break
                self._handle(request)
        except BrokenConversation as error:
            self._answer({"type": "error", "code": "bad_request", "message": str(error)})
            return 2
        return 0

    def _handle(self, request: Request) -> None:
        try:
            answer = self._load() if request.type == "load" else self._transcribe(request)
        except BrokenConversation:
            raise
        except Exception as error:  # one bad recording must not end the service
            answer = _error(error)
        self._answer({"id": request.id, **answer})

    def _load(self) -> dict[str, object]:
        started = time.perf_counter()
        with full_speed():
            self._loaded_model()
        return {"type": "loaded", "seconds": _since(started)}

    def _transcribe(self, request: Request) -> dict[str, object]:
        # The sound is read first in any case, so the next request can be found.
        if request.audio_bytes > LONGEST_BYTES:
            protocol.skip_audio(self._requests, request.audio_bytes)
            raise AudioTooLong(f"a recording can be at most {LONGEST_SECONDS} seconds long")
        samples = from_pcm16(protocol.read_audio(self._requests, request.audio_bytes))
        with full_speed():
            model = self._loaded_model()
            from .transcriber import transcribe

            started = time.perf_counter()
            text = transcribe(model, samples, request.words)
        return {
            "type": "transcript",
            "text": text,
            "audio_seconds": round(len(samples) / SAMPLE_RATE, 3),
            "work_seconds": _since(started),
        }

    def _loaded_model(self) -> SpeechModel:
        if self._model is None:
            self._model = self._load_model()
        return self._model

    def _answer(self, message: dict[str, object]) -> None:
        protocol.write_message(self._answers, message)


def _since(started: float) -> float:
    return round(time.perf_counter() - started, 3)


def _error(error: Exception) -> dict[str, object]:
    for kind, code in _CODES:
        if isinstance(error, kind):
            return {"type": "error", "code": code, "message": str(error)}
    # Unknown errors could quote what was said, so only their kind is passed on.
    return {"type": "error", "code": "internal", "message": type(error).__name__}
