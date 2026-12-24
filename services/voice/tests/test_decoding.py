"""Compares the search with trying every possible text on tiny examples."""

import itertools

import numpy as np
import pytest

from niyeay_voice.decoding import SearchSettings, best_text, log_softmax

BLANK, END, TOKENS, MOMENTS = 0, 1, 4, 4
SETTINGS = SearchSettings(texts_kept=500, tokens_tried=TOKENS)


def _random_example(seed: int) -> tuple[np.ndarray, dict[tuple[int, ...], np.ndarray]]:
    rng = np.random.default_rng(seed)
    ctc = log_softmax(rng.normal(0, 2, (MOMENTS, TOKENS)))
    decoder = {}
    for length in range(MOMENTS + 1):
        for text in itertools.product((2, 3), repeat=length):
            scores = rng.normal(0, 2, TOKENS)
            scores[BLANK] = -np.inf
            decoder[text] = scores
    return ctc, decoder


def _said(path: tuple[int, ...]) -> tuple[int, ...]:
    """The text of one CTC path: repeats joined, blanks removed."""
    return tuple(token for token, _ in itertools.groupby(path) if token != BLANK)


def _best_by_trying_everything(
    ctc: np.ndarray, decoder: dict[tuple[int, ...], np.ndarray]
) -> tuple[int, ...]:
    heard: dict[tuple[int, ...], float] = {}
    for path in itertools.product((BLANK, 2, 3), repeat=MOMENTS):
        score = sum(ctc[moment, token] for moment, token in enumerate(path))
        text = _said(path)
        heard[text] = np.logaddexp(heard.get(text, -np.inf), score)

    def total(text: tuple[int, ...]) -> float:
        follows = sum(
            log_softmax(decoder[text[:place]])[token]
            for place, token in enumerate((*text, END))
        )
        return SETTINGS.ctc_weight * heard[text] + SETTINGS.decoder_weight * follows

    return max(heard, key=total)


@pytest.mark.parametrize("seed", range(40))
def test_search_finds_the_best_text(seed: int) -> None:
    ctc, decoder = _random_example(seed)
    found = best_text(
        ctc,
        lambda texts: np.array([decoder[tuple(text)] for text in texts]),
        blank=BLANK,
        end=END,
        settings=SETTINGS,
    )
    assert tuple(found) == _best_by_trying_everything(ctc, decoder)


def test_examples_include_empty_and_repeated_texts() -> None:
    """Otherwise the comparison above would miss the difficult cases."""
    results = [_best_by_trying_everything(*_random_example(seed)) for seed in range(40)]
    assert () in results
    assert any(a == b for text in results for a, b in itertools.pairwise(text))


def test_no_sound_gives_no_text() -> None:
    assert best_text(np.zeros((0, TOKENS)), lambda texts: np.zeros((1, TOKENS)), BLANK, END) == []
