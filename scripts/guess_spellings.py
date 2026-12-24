"""Guesses how people type Khmer words that have no known spelling yet.

It learns from the known spellings how each Khmer letter is usually written in
Latin letters. Only the Python standard library is needed. See docs/ADR/0006.

    python scripts/guess_spellings.py SPELLINGS COUNTS OUTPUT
    python scripts/guess_spellings.py SPELLINGS COUNTS --test

SPELLINGS is `spellings.tsv` of an imported dictionary, COUNTS the word counts
that were given to the importer. Give OUTPUT to the importer and import again.
`--test` hides known words and reports how often their spelling is guessed.
"""

from __future__ import annotations

import json
import math
import random
import re
import sys
from collections import Counter, defaultdict
from collections.abc import Iterable, Sequence
from pathlib import Path

Units = tuple[str, ...]
Pair = tuple[Units, str]
Pieces = tuple[str, ...]

GUESSES_PER_WORD = 3
# Less likely spellings are left out, except the best one.
MIN_PROBABILITY = 0.04
# One Khmer unit is written with at most this many Latin letters.
MAX_PIECE = 4
LEARNING_ROUNDS = 6
BEAM = 40
# How much more common the correct form of a misspelled word must be.
MISSPELLING_RATIO = 5

KHMER_WORD = re.compile(r"[\u1780-\u17d3\u17dd]{2,}")
# A subscript consonant, a consonant with its register sign, or one other sign.
UNIT = re.compile(r"\u17d2[\u1780-\u17a2]|[\u1780-\u17a2][\u17c9\u17ca]?|.", re.S)

# Khmer consonants belong to two series, which decide how a vowel sounds. The
# signs U+17C9 and U+17CA change the series. These are the o series.
O_SERIES = frozenset("គឃងជឈញឌឍទធនពភមយរលវ")
# As subscripts, these leave the series of the consonant above them unchanged.
WEAK_SUBSCRIPTS = frozenset("ងញណនមយរលវ")


def split_units(word: str) -> Units:
    return tuple(UNIT.findall(word))


def is_full(units: Units, latin: str) -> bool:
    """False for shortcuts such as `nh`, which leave out most sounds."""
    return any(c in "aeiouy" for c in latin) and len(latin) >= 0.6 * len(units)


def is_consonant(unit: str) -> bool:
    return any("\u1780" <= c <= "\u17a2" for c in unit)


def series_before(units: Units, position: int) -> str:
    """The series of the consonants before a unit: `a`, `o`, or `-` for none."""
    result = "-"
    below_is_weak = False
    i = position - 1
    while i >= 0 and not is_consonant(units[i]):
        i -= 1
    while i >= 0 and is_consonant(units[i]):
        unit = units[i]
        is_subscript = unit[0] == "\u17d2"
        letter = unit[-1] if is_subscript else unit[0]
        if unit.endswith("\u17c9"):
            series = "a"
        elif unit.endswith("\u17ca") or letter in O_SERIES:
            series = "o"
        else:
            series = "a"
        if result == "-" or below_is_weak:
            result = series
        if not is_subscript:
            break
        below_is_weak = letter in WEAK_SUBSCRIPTS
        i -= 1
    return result


def align(pairs: Sequence[Pair]) -> list[tuple[Units, Pieces]]:
    """Splits each spelling into one piece, maybe empty, for every Khmer unit.

    Nobody marked which letters belong together. Expectation maximization finds
    it: guess, count how often each piece goes with each unit, and guess again.
    """
    chances: dict[str, dict[str, float]] | None = None

    def chance(unit: str, piece: str) -> float:
        if chances is None:
            return 0.02 if not piece else 0.1 ** abs(len(piece) - 1.4)
        return chances[unit].get(piece, 1e-7)

    for _ in range(LEARNING_ROUNDS):
        counts: defaultdict[str, defaultdict[str, float]] = defaultdict(lambda: defaultdict(float))
        for units, latin in pairs:
            count_pieces(units, latin, chance, counts)
        chances = {
            unit: {p: c / sum(pieces.values()) for p, c in pieces.items() if c > 1e-6}
            for unit, pieces in counts.items()
        }
    aligned = ((units, best_pieces(units, latin, chance)) for units, latin in pairs)
    return [(units, pieces) for units, pieces in aligned if pieces is not None]


def count_pieces(units: Units, latin: str, chance, counts) -> None:
    """Adds how likely each piece is, over all ways to split the spelling."""
    length = len(latin)
    # forward[t][i]: chance that the first t units are written as latin[:i]
    forward = [[0.0] * (length + 1) for _ in range(len(units) + 1)]
    forward[0][0] = 1.0
    for t, unit in enumerate(units):
        for i in range(length + 1):
            if forward[t][i]:
                for end in range(i, min(i + MAX_PIECE, length) + 1):
                    forward[t + 1][end] += forward[t][i] * chance(unit, latin[i:end])
    total = forward[-1][length]
    if total <= 0:
        return
    backward = [0.0] * (length + 1)
    backward[length] = 1.0
    for t in range(len(units) - 1, -1, -1):
        earlier = [0.0] * (length + 1)
        for i in range(length + 1):
            for end in range(i, min(i + MAX_PIECE, length) + 1):
                if backward[end]:
                    piece = latin[i:end]
                    share = chance(units[t], piece) * backward[end]
                    earlier[i] += share
                    if forward[t][i]:
                        counts[units[t]][piece] += forward[t][i] * share / total
        backward = earlier


def best_pieces(units: Units, latin: str, chance) -> Pieces | None:
    """The most likely way to split the spelling, or None if there is none."""
    # rows[t][end]: best chance for the first t units, and where the last began
    rows: list[dict[int, tuple[float, int]]] = [{0: (1.0, 0)}]
    for unit in units:
        row: dict[int, tuple[float, int]] = {}
        for i, (so_far, _) in rows[-1].items():
            for end in range(i, min(i + MAX_PIECE, len(latin)) + 1):
                value = so_far * chance(unit, latin[i:end])
                if value > row.get(end, (0.0, 0))[0]:
                    row[end] = (value, i)
        rows.append(row)
    end = len(latin)
    if end not in rows[-1]:
        return None
    pieces: list[str] = []
    for t in range(len(units), 0, -1):
        start = rows[t][end][1]
        pieces.append(latin[start:end])
        end = start
    return tuple(reversed(pieces))


def contexts(units: Units, t: int, pieces: Pieces) -> Iterable[tuple]:
    """What the piece for unit t may depend on, from little to much."""
    unit = units[t]
    series = series_before(units, t)
    next1 = units[t + 1] if t + 1 < len(units) else "$"
    next2 = units[t + 2] if t + 2 < len(units) else "$"
    last1 = (units[t - 1], pieces[t - 1]) if t > 0 else "^"
    last2 = (units[t - 2], pieces[t - 2]) if t > 1 else "^"
    return enumerate(
        (
            (unit,),
            (unit, series),
            (unit, next1, series),
            (unit, next1, next2, series),
            (unit, next1, last1, series),
            (unit, next1, last1, next2, series),
            (unit, next1, last1, next2, last2),
        )
    )


class SpellingModel:
    """Writes Khmer words in Latin letters the way the known spellings do."""

    def __init__(self, pairs: Iterable[Pair]) -> None:
        full = [(units, latin) for units, latin in pairs if is_full(units, latin)]
        # Several spellings of one word share its weight.
        spellings_of = Counter(units for units, _ in full)
        self.counts: defaultdict[tuple, Counter[str]] = defaultdict(Counter)
        for units, pieces in align(full):
            weight = 1 / math.sqrt(spellings_of[units])
            for t, piece in enumerate(pieces):
                for context in contexts(units, t, pieces):
                    self.counts[context][piece] += weight
        self.totals = {key: sum(pieces.values()) for key, pieces in self.counts.items()}

    def pieces(self, units: Units, t: int, before: Pieces) -> dict[str, float]:
        """How likely each piece is for unit t. Rare contexts count for less."""
        result: dict[str, float] = {}
        for context in contexts(units, t, before):
            seen = self.counts.get(context)
            if seen is None:
                break
            total = self.totals[context]
            if not result:
                result = {piece: count / total for piece, count in seen.items()}
                continue
            trust = total / (total + 0.7 * len(seen))
            result = {
                piece: (1 - trust) * chance + trust * seen.get(piece, 0) / total
                for piece, chance in result.items()
            }
        return result

    def spell(self, word: str, limit: int) -> list[tuple[str, float]]:
        """The most likely spellings with their probability, best first."""
        units = split_units(word)
        beam: list[tuple[Pieces, float]] = [((), 1.0)]
        for t in range(len(units)):
            # Only the last two pieces matter, and many beginnings share them.
            next_pieces: dict[Pieces, list[tuple[str, float]]] = {}
            for before, _ in beam:
                if before[-2:] not in next_pieces:
                    likely = self.pieces(units, t, before).items()
                    next_pieces[before[-2:]] = [(p, c) for p, c in likely if c > 1e-3]
            longer = [
                ((*before, piece), so_far * chance)
                for before, so_far in beam
                for piece, chance in next_pieces[before[-2:]]
            ]
            beam = sorted(longer, key=lambda item: -item[1])[:BEAM]
        spellings: Counter[str] = Counter()
        for pieces, probability in beam:
            spellings["".join(pieces)] += probability
        usable = [(s, p) for s, p in spellings.most_common() if len(s) > 1 and is_full(units, s)]
        return usable[:limit]


def is_one_sign_apart(a: str, b: str) -> bool:
    i = 0
    while i < min(len(a), len(b)) and a[i] == b[i]:
        i += 1
    return a[i + 1 :] == b[i + 1 :] or a[i + 1 :] == b[i:] or a[i:] == b[i + 1 :]


def misspellings(
    guesses: dict[str, list[str]], known: dict[str, list[str]], counts: dict[str, int]
) -> set[str]:
    """Words that are probably a misspelling of a more common word.

    They differ in one sign, are typed the same, and are much rarer. This also
    removes some real words, about 4% when tried on known words.
    """
    spellings = {word: set(latin) for word, latin in {**guesses, **known}.items()}

    def shortened(word: str) -> set[str]:
        return {word} | {word[:i] + word[i + 1 :] for i in range(len(word))}

    similar: defaultdict[str, set[str]] = defaultdict(set)
    for word in spellings:
        for form in shortened(word):
            similar[form].add(word)

    def has_better(word: str) -> bool:
        enough = MISSPELLING_RATIO * max(counts.get(word, 0), 1)
        return any(
            other != word
            and counts.get(other, 0) >= enough
            and spellings[other] & spellings[word]
            and is_one_sign_apart(word, other)
            for form in shortened(word)
            for other in similar[form]
        )

    return {word for word in guesses if has_better(word)}


def read_spellings(path: Path) -> dict[str, list[str]]:
    """Known spellings of each word, without earlier guesses."""
    known: defaultdict[str, list[str]] = defaultdict(list)
    for line in path.read_text(encoding="utf-8").splitlines()[1:]:
        if line and not line.startswith("#"):
            latin, khmer, kind, *_ = line.split("\t")
            if kind != "guess":
                known[khmer].append(latin)
    return dict(known)


def training_pairs(known: dict[str, list[str]]) -> list[Pair]:
    return [(split_units(word), latin) for word, all_latin in known.items() for latin in all_latin]


def guess_missing(known: dict[str, list[str]], counts: dict[str, int]) -> dict[str, list[str]]:
    """Spellings for all counted Khmer words that have none, common words first."""
    model = SpellingModel(training_pairs(known))
    missing = [w for w in counts if KHMER_WORD.fullmatch(w) and w not in known]
    guesses: dict[str, list[str]] = {}
    for word in sorted(missing, key=lambda w: (-counts[w], w)):
        spelled = model.spell(word, GUESSES_PER_WORD)
        if spelled:
            others = [s for s, probability in spelled[1:] if probability >= MIN_PROBABILITY]
            guesses[word] = [spelled[0][0], *others]
    wrong = misspellings(guesses, known, counts)
    print(f"left out {len(wrong)} probable misspellings")
    return {word: latin for word, latin in guesses.items() if word not in wrong}


def test_on_hidden_words(known: dict[str, list[str]], counts: dict[str, int]) -> None:
    common = sorted(w for w in known if counts.get(w, 0) >= 100 and len(split_units(w)) >= 3)
    hidden = set(random.Random(1).sample(common, 500))
    # Longer words that contain a hidden word would give it away.
    rest = {w: s for w, s in known.items() if not any(h in w for h in hidden)}
    model = SpellingModel(training_pairs(rest))
    guesses = {word: [s for s, _ in model.spell(word, 5)] for word in hidden}
    for limit in (1, 3, 5):
        right = sum(bool(set(guesses[w][:limit]) & set(known[w])) for w in hidden)
        print(f"a known spelling is in the first {limit}: {right / len(hidden):.1%}")


def main(arguments: Sequence[str]) -> None:
    if len(arguments) != 3:
        sys.exit(__doc__)
    spellings, counts_file, output = arguments
    known = read_spellings(Path(spellings))
    counts = json.loads(Path(counts_file).read_text(encoding="utf-8"))["unigrams"]
    if output == "--test":
        test_on_hidden_words(known, counts)
        return
    guesses = guess_missing(known, counts)
    lines = [f"{latin}\t{word}\n" for word, all_latin in guesses.items() for latin in all_latin]
    Path(output).write_text("latin\tkhmer\n" + "".join(lines), encoding="utf-8", newline="\n")
    print(f"{len(guesses)} words, {len(lines)} guessed spellings")


if __name__ == "__main__":
    main(sys.argv[1:])
