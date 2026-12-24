"""The files of the Krama Khmer model. This service never downloads them."""

from __future__ import annotations

import hashlib
from dataclasses import dataclass
from pathlib import Path

SOURCE = "https://huggingface.co/Nukthean/krama-asr-khmer-onnx"
REVISION = "9554f6e80d9055bb0ee19686fc6bb51f306442e4"


@dataclass(frozen=True)
class ModelFile:
    name: str
    size: int
    sha256: str


CONFIG = "config.json"
VOCABULARY = "vocab.json"
FEATURES = "logmel_params.npz"
ENCODER = "encoder.int8.onnx"
DECODER = "decoder.int8.onnx"

FILES = (
    ModelFile(CONFIG, 1_233, "99a51a11b26b1f7776fecef1c5da07e8ef23ded16b0740ad96de09f6671b0568"),
    ModelFile(VOCABULARY, 86_951, "57f66045dd13336adaf64c6d6ca5015700e571ac4106ba3b1c6442fd16624a71"),
    ModelFile(FEATURES, 133_384, "1451d9bd2fb54b0d9e09e1c28a1b1f1835c36bc057a595c1acb8022066f0fd95"),
    ModelFile(DECODER, 27_637_990, "75e23b003b41cf666d59851e8633a4e10618bda29868ea62401489b6ce259357"),
    ModelFile(ENCODER, 355_974_015, "9f7e20cb46c9a5a379be1b16a29670fa6525be156f317ab6abbe42df815c418e"),
)


class ModelMissing(Exception):
    """At least one model file is not in the folder."""


class ModelDamaged(Exception):
    """A model file is not the one this service was tested with."""


def check_sizes(folder: Path) -> None:
    """Quick check before every load."""
    for file in FILES:
        path = folder / file.name
        if not path.is_file():
            raise ModelMissing(f"{file.name} is missing")
        if path.stat().st_size != file.size:
            raise ModelDamaged(f"{file.name} has the wrong size")


def check_contents(folder: Path) -> None:
    """Full check, for use after the files were copied or downloaded."""
    check_sizes(folder)
    for file in FILES:
        with open(folder / file.name, "rb") as opened:
            if hashlib.file_digest(opened, "sha256").hexdigest() != file.sha256:
                raise ModelDamaged(f"{file.name} has the wrong contents")
