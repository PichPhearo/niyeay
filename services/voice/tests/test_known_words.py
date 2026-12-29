import numpy as np
import pytest

from niyeay_voice.decoding import Help, SearchSettings, best_text, log_softmax
from niyeay_voice.known_words import NOTHING, KnownWords


def earned(words: KnownWords, *parts: str) -> float:
    progress = NOTHING
    for part in parts:
        progress = words.after(progress, part)
    return progress.earned


def test_a_complete_word_earns_its_letters_in_any_pieces() -> None:
    words = KnownWords(["ដារ៉ា"], 1.0)
    assert earned(words, "បងដារ៉ានៅ") == 5
    assert earned(words, "បង", "ដា", "រ៉", "ា", "នៅ") == 5
    assert earned(words, "ដារ៉ា", "ដារ៉ា") == 10


def test_a_beginning_only_counts_while_it_can_still_become_the_word() -> None:
    words = KnownWords(["ដារ៉ា"], 1.0)
    begun = words.after(NOTHING, "ដារ")
    assert (begun.earned, begun.hoped) == (0, 3)
    failed = words.after(begun, "ក")
    assert (failed.earned, failed.hoped) == (0, 0)


def test_letters_count_once_and_short_words_not_at_all() -> None:
    words = KnownWords(["សុខា", "សុខាភិ", "ទៅ"], 1.0)
    assert earned(words, "សុខាភិ") == 4
    assert earned(words, "ទៅ") == 0


def test_beginnings_of_known_words_do_not_push_out_the_right_text() -> None:
    texts = ["", "ក", "ដា", "ដារ", "ខ", ""]
    # "ក" and then "ខ" is right. "ដា" and "ដារ" only begin like the known word.
    heard = np.log([[0.01, 0.4, 0.28, 0.28, 0.02, 0.01], [0.01] * 4 + [0.95, 0.01], [0.95] + [0.01] * 5])
    ends = np.log([[0.01] * 5 + [0.95]])[0]
    found = best_text(
        log_softmax(heard),
        lambda lists: np.stack([heard[len(tokens)] if len(tokens) < 2 else ends for tokens in lists]),
        blank=0,
        end=5,
        settings=SearchSettings(texts_kept=1),
        help=Help(KnownWords(["ដារ៉ាវី"], 1.0), texts.__getitem__),
    )
    assert found == [1, 4]


@pytest.mark.parametrize(("bonus", "expected"), [(0.0, [1, 3]), (0.3, [2, 3])])
def test_the_search_prefers_a_known_word_that_sounds_the_same(
    bonus: float, expected: list[int]
) -> None:
    texts = ["", "តារា", "ដារ៉ា", "នៅ", ""]
    heard = np.log([[0.02, 0.5, 0.44, 0.02, 0.02], [0.02, 0.02, 0.02, 0.92, 0.02], [0.92] + [0.02] * 4])
    follows = np.log([[0.02, 0.5, 0.44, 0.02, 0.02], [0.02, 0.02, 0.02, 0.92, 0.02], [0.02] * 4 + [0.92]])
    found = best_text(
        log_softmax(heard),
        lambda lists: np.stack([follows[min(len(tokens), 2)] for tokens in lists]),
        blank=0,
        end=4,
        help=Help(KnownWords(["ដារ៉ា"], bonus), texts.__getitem__),
    )
    assert found == expected
