"""Words of the excerpts read as unknown, in training only.

A Read core can learn which phrase of a question goes with which phrase of
a sentence: a few of each per predicate. On a wording never met it has no
pair, and what is left to read by is the subject and what is asked
(experiments/hidden-words). Hiding the plain words of a body, some of the
time, makes the core answer that way in training. Names, numbers, roles
and marks stay: they are what it points at and binds by. The question and
the titles stay as written.
"""

from __future__ import annotations

import random
from collections.abc import Sequence
from dataclasses import dataclass

from docta_train.words import Vocab


@dataclass(frozen=True)
class Hiding:
    words: float  # each plain word of a body, with this probability
    sentences: float  # each sentence of a body, all its plain words
    plain: frozenset[int]
    unk: int
    src: int
    body: int
    stop: int

    @classmethod
    def of(cls, vocab: Vocab, words: float, sentences: float) -> Hiding:
        plain = frozenset(i for i, w in enumerate(vocab.words) if w.isalpha())
        at = vocab.index
        return cls(words, sentences, plain, at["<unk>"], at["<src>"], at["<body>"], at["<stop>"])

    @property
    def off(self) -> bool:
        return self.words <= 0.0 and self.sentences <= 0.0


def hidden(
    ids: list[int], hiding: Hiding, rng: random.Random, keep: Sequence[int] = ()
) -> list[int]:
    """`ids` with a share of its bodies' plain words read as unknown, drawn
    anew at each call; `ids` itself, and no draw, when nothing is hidden.
    The positions in `keep` stay as written: the answer pointed at may be a
    word the vocabulary knows ("Bridge")."""
    if hiding.off:
        return ids
    out, in_body, whole = list(ids), False, False
    for at, token in enumerate(ids):
        if token in (hiding.src, hiding.body, hiding.stop):
            in_body = token != hiding.src and (in_body or token == hiding.body)
            # A sentence starts after a body mark or a stop: its fate is one draw.
            whole = in_body and hiding.sentences > 0.0 and rng.random() < hiding.sentences
        elif in_body and token in hiding.plain and (whole or one(hiding, rng)):
            out[at] = hiding.unk
    for at in keep:
        out[at] = ids[at]
    return out


def one(hiding: Hiding, rng: random.Random) -> bool:
    """Whether one word is hidden on its own; no draw when words are not."""
    return hiding.words > 0.0 and rng.random() < hiding.words
