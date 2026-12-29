"""Helps the search to find words that the user added, such as names.

Many names have several spellings that sound the same. The model prefers the
most common one. A text gets a small bonus for every letter of a known word, so
that the user's spelling wins if the sound fits about as well. The bonus is lost
when the text goes on differently.
"""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass, field

# Shorter words are found inside too many other words.
SHORTEST_WORD = 4


@dataclass
class _Node:
    """A beginning of known words, as a tree of letters."""

    depth: int = 0
    ends_word: bool = False
    longer: dict[str, _Node] = field(default_factory=dict)


@dataclass(frozen=True)
class Progress:
    """What a text has of the known words so far."""

    # For complete words.
    earned: float = 0.0
    # The known words that the end of the text may still become.
    open: tuple[_Node, ...] = ()
    # Also for the letters of a word that is not complete yet.
    hoped: float = 0.0


NOTHING = Progress()


class KnownWords:
    def __init__(self, words: Iterable[str], bonus_per_letter: float) -> None:
        self._start = _Node()
        self._bonus = bonus_per_letter
        # The most that one more word can add.
        self.largest_bonus = 0.0
        for word in words:
            if len(word) >= SHORTEST_WORD:
                self._add(word)

    def _add(self, word: str) -> None:
        node = self._start
        for letter in word:
            node = node.longer.setdefault(letter, _Node(node.depth + 1))
        node.ends_word = True
        self.largest_bonus = max(self.largest_bonus, self._bonus * node.depth)

    def after(self, progress: Progress, added: str) -> Progress:
        """The progress of a text to which `added` is appended."""
        if not self._start.longer:
            return progress
        earned, open_nodes = progress.earned, progress.open
        for letter in added:
            nodes = [
                node.longer[letter]
                for node in (*open_nodes, self._start)
                if letter in node.longer
            ]
            complete = [node.depth for node in nodes if node.ends_word]
            if complete:
                # Each letter counts once, so the next word starts after this one.
                earned += self._bonus * max(complete)
                nodes = []
            open_nodes = tuple(nodes)
        hoped = self._bonus * max((node.depth for node in open_nodes), default=0)
        return Progress(earned, open_nodes, earned + hoped)
