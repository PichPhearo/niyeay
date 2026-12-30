"""Turns a whole recording into text with a loaded model."""

from __future__ import annotations

from collections.abc import Sequence
from typing import Protocol

import numpy as np

from .audio import shorten_silence, split_at_pauses
from .decoding import Help, best_text, log_softmax
from .known_words import KnownWords
from .model import Encoded

# Long pieces take much longer to search, so they are cut at pauses.
LONGEST_PIECE_SECONDS = 25.0

# How much a known word is preferred, for each letter. On test recordings, this
# found three times as many names and did not harm the other words. With 1.2, it
# wrote names that nobody said.
_BONUS_PER_LETTER = 0.8

_FULL_STOP = "។"
_AND_SO_ON = "។ល។"


class SpeechModel(Protocol):
    blank: int
    end: int

    def encode(self, samples: np.ndarray) -> Encoded | None: ...

    def next_token_scores(self, encoded: Encoded, texts: list[list[int]]) -> np.ndarray: ...

    def text(self, tokens: list[int]) -> str: ...


def transcribe(model: SpeechModel, samples: np.ndarray, words: Sequence[str] = ()) -> str:
    """Write what was said. `words` are preferred if they sound about right."""
    help = None
    if words:
        help = Help(KnownWords(words, _BONUS_PER_LETTER), lambda token: model.text([token]))
    text = "".join(
        _transcribe_piece(model, piece, help)
        for piece in split_at_pauses(shorten_silence(samples), LONGEST_PIECE_SECONDS)
    )
    return without_last_full_stop(text)


def without_last_full_stop(text: str) -> str:
    """The model ends nearly every recording with ។, even a single word."""
    return text if text.endswith(_AND_SO_ON) else text.removesuffix(_FULL_STOP)


def _transcribe_piece(model: SpeechModel, samples: np.ndarray, help: Help | None) -> str:
    encoded = model.encode(samples)
    if encoded is None:
        return ""
    tokens = best_text(
        log_softmax(encoded.ctc_scores.astype(np.float64)),
        lambda texts: model.next_token_scores(encoded, texts),
        blank=model.blank,
        end=model.end,
        help=help,
    )
    return model.text(tokens)
