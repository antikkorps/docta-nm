"""What the Evaluate core can read: its words, and how many of them.

Kept apart from words.py (the vocabulary) and evaluate_data.py (the dataset),
which both need it: neither may import the other at load time."""

import re
from collections.abc import Iterable

from docta_orchestrator.search import Hit

WORD = re.compile(r"[A-Za-z]+|\d+|[^\sA-Za-z\d]")
# Longest example on 20,000 worlds of the richer language: 530 tokens (train),
# 517 (ood); 320 cut 13% of them. Training refuses a longer one.
MAX_LEN = 576


def read_length(question: str, hits: Iterable[Hit]) -> int:
    """Tokens the core reads (Vocab.tokens): <cls> and the question, then
    <src>, title, <body> and body for each excerpt. Words only, so no
    vocabulary is needed to count them."""
    hits = tuple(hits)
    words = len(WORD.findall(question)) + sum(
        len(WORD.findall(h.title)) + len(WORD.findall(h.body)) for h in hits
    )
    return 1 + words + 2 * len(hits)


def readable(question: str, hits: Iterable[Hit], max_len: int = MAX_LEN) -> tuple[Hit, ...]:
    """The excerpts the core can read, in search order, up to the first that
    no longer fits: a real article's passages outgrow its input, and an
    excerpt never read must not count toward enough. Search order is
    relevance, so a later, shorter excerpt never takes a skipped one's place:
    a first, coarse index over whole excerpts."""
    kept: list[Hit] = []
    for h in hits:
        if read_length(question, (*kept, h)) > max_len:
            break
        kept.append(h)
    return tuple(kept)
