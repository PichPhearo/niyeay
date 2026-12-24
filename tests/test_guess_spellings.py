"""Tests for scripts/guess_spellings.py. Run from the project folder:

uv run --project services/voice pytest tests
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1] / "scripts"))

from guess_spellings import (
    guess_missing,
    is_one_sign_apart,
    misspellings,
    read_spellings,
    series_before,
    split_units,
)

KNOWN = {
    "កា": ["ka"],
    "គា": ["kea"],
    "តា": ["ta"],
    "ទា": ["tea"],
    "កាត": ["kat"],
    "គាត": ["keat"],
    "តាក": ["tak"],
    "ទាក": ["teak"],
}


def test_keeps_subscripts_and_register_signs_together() -> None:
    assert split_units("ស្រី") == ("ស", "្រ", "ី")
    assert split_units("ប៉ា") == ("ប៉", "ា")


def test_series_decides_the_vowel() -> None:
    def series(word: str) -> str:
        units = split_units(word)
        return series_before(units, len(units) - 1)

    assert [series(w) for w in ("កា", "គា", "ម៉ា", "ស៊ី", "ា")] == ["a", "o", "a", "o", "-"]
    # A weak subscript follows the consonant above it, another one does not.
    assert series("ស្រី") == "a"
    assert series("ស្ទា") == "o"


def test_guesses_words_that_have_no_spelling() -> None:
    guesses = guess_missing(KNOWN, {"កាក": 50, "ទាត": 40, "កា": 90, "abc": 70})
    assert {word: latin[0] for word, latin in guesses.items()} == {"កាក": "kak", "ទាត": "teat"}


def test_finds_probable_misspellings() -> None:
    known = {"ខ្ញុំ": ["khnhom"]}
    counts = {"ខ្ញុំ": 1000, "ខ្ញំ": 30, "ខ្ញា": 30}
    guesses = {"ខ្ញំ": ["khnhom"], "ខ្ញា": ["khnha"]}
    assert misspellings(guesses, known, counts) == {"ខ្ញំ"}
    # Two words that are about as common are both real.
    assert misspellings(guesses, known, {**counts, "ខ្ញំ": 900}) == set()


def test_one_sign_apart() -> None:
    assert is_one_sign_apart("កា", "ក")
    assert is_one_sign_apart("កា", "កី")
    assert not is_one_sign_apart("កា", "តី")


def test_does_not_learn_from_its_own_guesses(tmp_path: Path) -> None:
    file = tmp_path / "spellings.tsv"
    file.write_text(
        "latin\tkhmer\tkind\tsource\tstatus\n"
        "ka\tកា\tvariant\ttest\tverified\n"
        "kak\tកាក\tguess\ttest\tunverified\n",
        encoding="utf-8",
    )
    assert read_spellings(file) == {"កា": ["ka"]}
