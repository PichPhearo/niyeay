"""Checks recorded sound and cuts long recordings at pauses."""

from __future__ import annotations

import numpy as np

SAMPLE_RATE = 16_000
BYTES_PER_SAMPLE = 2
LONGEST_SECONDS = 300
LONGEST_BYTES = LONGEST_SECONDS * SAMPLE_RATE * BYTES_PER_SAMPLE

# A pause is looked for in the last part of a piece, in windows of this length.
_PAUSE_SECONDS = 0.1
_EARLIEST_CUT = 0.6

# Some microphones send nothing at all while it is quiet. A room is never this silent.
_SILENCE = 0.0002
_LONGEST_SILENCE_SECONDS = 0.5


class InvalidAudio(ValueError):
    """The bytes are not a recording this service can use."""


def from_pcm16(data: bytes) -> np.ndarray:
    """Turn 16 kHz mono 16-bit little-endian sound into numbers from -1 to 1."""
    if len(data) % BYTES_PER_SAMPLE:
        raise InvalidAudio("16-bit sound needs an even number of bytes")
    return np.frombuffer(data, dtype="<i2").astype(np.float32) / 32_768


def shorten_silence(samples: np.ndarray) -> np.ndarray:
    """Shorten complete silence. The model invented sentences after some seconds of it."""
    longest = int(_LONGEST_SILENCE_SECONDS * SAMPLE_RATE)
    heard = np.flatnonzero(np.abs(samples) > _SILENCE)
    # Where silence begins, and where it ends.
    starts = np.concatenate(([0], heard + 1))
    ends = np.concatenate((heard, [len(samples)]))
    is_kept = np.ones(len(samples), dtype=bool)
    for index in np.flatnonzero(ends - starts > longest):
        is_kept[starts[index] + longest : ends[index]] = False
    return samples[is_kept]


def split_at_pauses(samples: np.ndarray, longest_seconds: float) -> list[np.ndarray]:
    """Cut a recording into pieces of at most `longest_seconds`, at the quietest places."""
    longest = int(longest_seconds * SAMPLE_RATE)
    window = int(_PAUSE_SECONDS * SAMPLE_RATE)
    pieces = []
    while len(samples) > longest:
        first = int(longest * _EARLIEST_CUT)
        energy = np.concatenate(([0.0], np.cumsum(samples[first:longest].astype(np.float64) ** 2)))
        loudness = energy[window:] - energy[:-window]
        cut = first + int(loudness.argmin()) + window // 2
        pieces.append(samples[:cut])
        samples = samples[cut:]
    pieces.append(samples)
    return pieces
