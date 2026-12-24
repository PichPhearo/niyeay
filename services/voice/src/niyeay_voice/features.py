"""Turns sound into the picture of frequencies (log-mel) that the model reads."""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np


@dataclass(frozen=True)
class LogMel:
    window: np.ndarray
    filters: np.ndarray
    frame_length: int
    hop_length: int
    fft_length: int
    floor: float

    def __call__(self, samples: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """Return the features (1, frames, bands) and which frames hold real sound (1, frames)."""
        padded = np.pad(samples.astype(np.float32), (self.frame_length // 2, 0))
        count = max(0, (len(padded) - self.frame_length - 1) // self.hop_length + 1)
        if count == 0:
            return np.zeros((1, 0, self.filters.shape[1]), np.float32), np.zeros((1, 0), bool)
        frames = np.lib.stride_tricks.sliding_window_view(padded, self.frame_length)
        frames = frames[:: self.hop_length][:count] * self.window
        spectrum = np.abs(np.fft.rfft(frames, n=self.fft_length)).astype(np.float32)
        features = np.log(spectrum @ self.filters + np.float32(self.floor))
        real = np.arange(count) * self.hop_length + self.frame_length < len(padded)
        return (features * real[:, None])[None].astype(np.float32), real[None]
