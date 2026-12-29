"""Finds the most likely text for one piece of sound.

The model gives two opinions. CTC says for every moment which token is heard
there. The decoder says which token should follow the text so far. The search
keeps the best few texts and extends them token by token, scored by both.
See Watanabe et al., "Hybrid CTC/Attention Architecture for End-to-End Speech
Recognition" (2017).
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from .known_words import NOTHING, KnownWords, Progress

# log(0), but still safe to add and subtract.
_IMPOSSIBLE = -1e30

# Token lists of the same length -> decoder scores for the next token, one row per list.
NextTokenScores = Callable[[list[list[int]]], np.ndarray]


@dataclass(frozen=True)
class SearchSettings:
    """Values published with the model."""

    texts_kept: int = 8
    tokens_tried: int = 32
    ctc_weight: float = 0.25
    decoder_weight: float = 0.75
    most_tokens: int = 256


@dataclass(frozen=True)
class _Text:
    tokens: list[int]
    decoder_score: float
    # Log probability that the first t moments say exactly this text, ending
    # with its last token or with a blank. Index 0 is before any sound.
    ends_in_token: np.ndarray
    ends_in_blank: np.ndarray
    known: Progress = NOTHING


@dataclass(frozen=True)
class Help:
    """Words that the search should prefer, and the letters of each token."""

    words: KnownWords
    token_text: Callable[[int], str]
    # Kept in addition to the usual texts. Otherwise a wrong beginning of a known
    # word could push out the right text.
    texts_added: int = 4

    def after(self, known: Progress, token: int) -> Progress:
        return self.words.after(known, self.token_text(token))


def log_softmax(scores: np.ndarray) -> np.ndarray:
    scores = scores - scores.max(axis=-1, keepdims=True)
    return scores - np.log(np.exp(scores).sum(axis=-1, keepdims=True))


def best_text(
    ctc: np.ndarray,
    next_token_scores: NextTokenScores,
    blank: int,
    end: int,
    settings: SearchSettings = SearchSettings(),
    help: Help | None = None,
) -> list[int]:
    """Return the best tokens for `ctc`, the log probabilities (moments, tokens)."""
    ctc = ctc.astype(np.float64)
    moments = len(ctc)
    if moments == 0:
        return []
    only_blanks = np.concatenate(([0.0], np.cumsum(ctc[:, blank])))
    texts = [_Text([], 0.0, np.full(moments + 1, _IMPOSSIBLE), only_blanks)]
    finished: list[tuple[float, list[int]]] = []

    for _ in range(min(settings.most_tokens, moments)):
        rows = log_softmax(next_token_scores([text.tokens for text in texts]).astype(np.float64))
        longer: list[tuple[float, float, int, _Text]] = []
        for text, row in zip(texts, rows, strict=True):
            heard = np.logaddexp(text.ends_in_token[-1], text.ends_in_blank[-1])
            score = settings.ctc_weight * heard
            score += settings.decoder_weight * (text.decoder_score + row[end])
            finished.append((float(score) + text.known.earned, text.tokens))
            longer.extend(_extensions(text, row, ctc, blank, end, settings))
        if not longer:
            break
        longer.sort(key=lambda candidate: -candidate[0])
        finished.sort(key=lambda candidate: -candidate[0])
        finished = finished[: settings.texts_kept]
        longer, others = longer[: settings.texts_kept], longer[settings.texts_kept :]
        most = longer[0][0]
        if help:
            longer += _most_helped(others, help)
            most = max(score + _hoped(help, text, token) for score, _, token, text in longer)
            most += help.words.largest_bonus
        # Without a new known word, scores only go down, so no longer text can still win.
        if len(finished) == settings.texts_kept and most < finished[-1][0]:
            break
        texts = [_extend(text, token, score, ctc, blank, help) for _, score, token, text in longer]

    return max(finished, key=lambda candidate: candidate[0])[1]


def _extensions(
    text: _Text, row: np.ndarray, ctc: np.ndarray, blank: int, end: int, settings: SearchSettings
) -> list[tuple[float, float, int, _Text]]:
    """Score the likeliest next tokens of one text."""
    count = min(settings.tokens_tried, len(row))
    tokens = np.argpartition(-row, count - 1)[:count]
    tokens = tokens[(tokens != end) & (tokens != blank) & np.isfinite(row[tokens])]
    before = np.logaddexp(text.ends_in_token, text.ends_in_blank)[:-1]
    starts = np.repeat(before[:, None], len(tokens), axis=1)
    if text.tokens:
        starts[:, tokens == text.tokens[-1]] = text.ends_in_blank[:-1, None]
    # Probability that the sound begins with the longer text, whatever follows.
    begins = np.logaddexp.reduce(starts + ctc[:, tokens], axis=0)
    decoder_scores = text.decoder_score + row[tokens]
    scores = settings.ctc_weight * begins + settings.decoder_weight * decoder_scores
    return [
        (float(score), float(decoder_score), int(token), text)
        for score, decoder_score, token in zip(scores, decoder_scores, tokens, strict=True)
    ]


def _hoped(help: Help, text: _Text, token: int) -> float:
    return help.after(text.known, token).hoped


def _most_helped(
    others: list[tuple[float, float, int, _Text]], help: Help
) -> list[tuple[float, float, int, _Text]]:
    """The best of the other texts, of those that have a known word or its beginning."""
    helped = []
    for candidate in others:
        score, _, token, text = candidate
        hoped = _hoped(help, text, token)
        if hoped > 0:
            helped.append((score + hoped, candidate))
    helped.sort(key=lambda scored: -scored[0])
    return [candidate for _, candidate in helped[: help.texts_added]]


def _extend(
    text: _Text, token: int, decoder_score: float, ctc: np.ndarray, blank: int, help: Help | None
) -> _Text:
    """Add a token and work out its probabilities for every moment.

    The definition goes moment by moment:
        token[t + 1] = (token[t] or start[t]) and token heard at t
        blank[t + 1] = (blank[t] or token[t]) and blank heard at t
    Taking out the running sums turns both into a cumulative "or", which NumPy
    does in one call.
    """
    # The same token twice in a row needs a blank between them.
    repeated = bool(text.tokens) and text.tokens[-1] == token
    start = text.ends_in_blank if repeated else np.logaddexp(text.ends_in_token, text.ends_in_blank)
    heard = np.concatenate(([0.0], np.cumsum(ctc[:, token])))
    silent = np.concatenate(([0.0], np.cumsum(ctc[:, blank])))
    ends_in_token = np.full(len(heard), _IMPOSSIBLE)
    ends_in_token[1:] = heard[1:] + np.logaddexp.accumulate(start[:-1] - heard[:-1])
    ends_in_blank = np.full(len(heard), _IMPOSSIBLE)
    ends_in_blank[1:] = silent[1:] + np.logaddexp.accumulate(ends_in_token[:-1] - silent[:-1])
    known = help.after(text.known, token) if help else NOTHING
    return _Text([*text.tokens, token], decoder_score, ends_in_token, ends_in_blank, known)
