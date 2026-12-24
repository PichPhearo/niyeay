"""Loads the Krama Khmer model and runs it on the processor.

Only this module uses ONNX Runtime. It knows nothing about recordings or about
the conversation with Niyeay.
"""

from __future__ import annotations

import json
import os
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import onnxruntime

from . import model_files
from .features import LogMel

# More threads were hardly faster and slow down the user's other programs.
_MOST_THREADS = 4


@dataclass(frozen=True)
class Encoded:
    """What the model heard in one piece of sound."""

    ctc_scores: np.ndarray  # (moments, tokens)
    memory: np.ndarray  # (1, moments, width), input for the decoder


class KramaModel:
    def __init__(self, folder: Path) -> None:
        model_files.check_sizes(folder)
        config = json.loads((folder / model_files.CONFIG).read_text(encoding="utf-8"))
        special = config["special_tokens"]
        self.blank: int = special["blank_id"]
        self.end: int = special["eos_id"]
        self._never_next = [special["blank_id"], special["unk_id"], special["pad_id"]]
        self._silent = frozenset(special["special_ids"])
        vocabulary = json.loads((folder / model_files.VOCABULARY).read_text(encoding="utf-8"))
        self._tokens: list[str] = vocabulary["tokens"]

        mel = config["logmel"]
        with np.load(folder / model_files.FEATURES, allow_pickle=False) as saved:
            self._features = LogMel(
                window=saved["window"].astype(np.float32),
                filters=saved["mel_filters"].astype(np.float32),
                frame_length=mel["frame_length"],
                hop_length=mel["hop_length"],
                fft_length=mel["fft_length"],
                floor=mel["mel_floor"],
            )
        self._encoder = _open(folder / model_files.ENCODER)
        self._decoder = _open(folder / model_files.DECODER)

    def encode(self, samples: np.ndarray) -> Encoded | None:
        """Listen to one piece of sound. None means it is too short to hold speech."""
        features, real = self._features(samples)
        if features.shape[1] == 0:
            return None
        scores, memory, mask = self._encoder.run(
            ["logits", "encoder_hidden", "encoder_mask"],
            {"input_features": features, "feature_mask": real},
        )
        moments = int(mask[0].sum())
        return Encoded(scores[0, :moments], memory[:, :moments]) if moments else None

    def next_token_scores(self, encoded: Encoded, texts: list[list[int]]) -> np.ndarray:
        """Score every token as the next one of each text. All texts have the same length."""
        count = len(texts)
        memory = np.repeat(encoded.memory, count, axis=0)
        # The model starts a text with the same token that ends it.
        ids = np.array([[self.end, *text] for text in texts], dtype=np.int64)
        scores = self._decoder.run(
            ["logits"],
            {
                "input_ids": ids,
                "encoder_hidden": memory,
                "encoder_mask": np.ones(memory.shape[:2], dtype=bool),
            },
        )[0][:, -1].copy()
        scores[:, self._never_next] = -np.inf
        return scores

    def text(self, tokens: Iterable[int]) -> str:
        return "".join(self._tokens[token] for token in tokens if token not in self._silent)


def _open(path: Path) -> onnxruntime.InferenceSession:
    options = onnxruntime.SessionOptions()
    options.intra_op_num_threads = max(1, min(_MOST_THREADS, (os.cpu_count() or 2) // 2))
    options.log_severity_level = 3  # errors only
    return onnxruntime.InferenceSession(str(path), options, providers=["CPUExecutionProvider"])


onnxruntime.disable_telemetry_events()
