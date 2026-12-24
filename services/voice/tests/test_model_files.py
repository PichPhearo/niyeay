from pathlib import Path

import pytest

from niyeay_voice import model_files
from niyeay_voice.model_files import ModelDamaged, ModelFile, ModelMissing


@pytest.fixture
def folder(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    sha256_of_abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    monkeypatch.setattr(model_files, "FILES", (ModelFile("a.bin", 3, sha256_of_abc),))
    return tmp_path


def test_complete_files_pass(folder: Path) -> None:
    (folder / "a.bin").write_bytes(b"abc")
    model_files.check_contents(folder)


def test_missing_and_damaged_files_are_found(folder: Path) -> None:
    with pytest.raises(ModelMissing):
        model_files.check_sizes(folder)
    (folder / "a.bin").write_bytes(b"ab")
    with pytest.raises(ModelDamaged):
        model_files.check_sizes(folder)
    (folder / "a.bin").write_bytes(b"abd")
    model_files.check_sizes(folder)
    with pytest.raises(ModelDamaged):
        model_files.check_contents(folder)
