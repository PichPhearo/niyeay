"""Turns a whole recording into text with a loaded model."""

from __future__ import annotations

from typing import Protocol

import numpy as np

from .audio import split_at_pauses
from .decoding import best_text, log_softmax
from .model import Encoded

# Long pieces take much longer to search, so they are cut at pauses.
LONGEST_PIECE_SECONDS = 25.0

_FULL_STOP = "។"
_AND_SO_ON = "។ល។"


class SpeechModel(Protocol):
    blank: int
    end: int

    def encode(self, samples: np.ndarray) -> Encoded | None: ...

    def next_token_scores(self, encoded: Encoded, texts: list[list[int]]) -> np.ndarray: ...

    def text(self, tokens: list[int]) -> str: ...


def transcribe(model: SpeechModel, samples: np.ndarray) -> str:
    text = "".join(
        _transcribe_piece(model, piece)
        for piece in split_at_pauses(samples, LONGEST_PIECE_SECONDS)
    )
    return without_last_full_stop(text)


def without_last_full_stop(text: str) -> str:
    """The model ends nearly every recording with ។, even a single word."""
    return text if text.endswith(_AND_SO_ON) else text.removesuffix(_FULL_STOP)


def _transcribe_piece(model: SpeechModel, samples: np.ndarray) -> str:
    encoded = model.encode(samples)
    if encoded is None:
        return ""
    tokens = best_text(
        log_softmax(encoded.ctc_scores.astype(np.float64)),
        lambda texts: model.next_token_scores(encoded, texts),
        blank=model.blank,
        end=model.end,
    )
    return model.text(tokens)
