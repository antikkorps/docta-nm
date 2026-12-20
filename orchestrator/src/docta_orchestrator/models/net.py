"""The net: deterministic checks on what a core read.

Code never answers here. It checks what can be checked without reading for
the core (is the answer said in a sentence about what was asked?), so that a
model may warn the core and let it read again.
"""

import re

from docta_orchestrator.models.keyword import capitalised_words
from docta_orchestrator.search import Hit

# A sentence that says "it" or "his" is about what the sentence before named.
_PRONOUN = re.compile(r"\b(?:it|its|he|him|his|she|her|they|them|their)\b", re.IGNORECASE)


def groups(body: str) -> list[str]:
    """The body's sentences, a sentence with a pronoun kept with the one before."""
    found: list[str] = []
    for sentence in re.split(r"(?<=\.)\s+", body):
        if found and _PRONOUN.search(sentence):
            found[-1] += " " + sentence
        else:
            found.append(sentence)
    return found


def naming(read: list[Hit], words: set[str], without: frozenset[str] = frozenset()) -> list[Hit]:
    """What was read, cut down to the sentences that name one of `words`, and
    none of `without`."""
    kept = []
    for hit in read:
        named = [(g, set(capitalised_words(g))) for g in groups(hit.body)]
        said = [g for g, names in named if words & names and not without & names]
        if said:
            kept.append(Hit(hit.source_id, hit.title, " ".join(said), hit.reliability))
    return kept


def holds(hits: list[Hit], found: tuple[str, str | None]) -> bool:
    """Whether the answer is said in `hits`, in the source it was read from."""
    word = rf"\b{re.escape(found[0])}\b"
    return any(h.source_id == found[1] and re.search(word, h.body) for h in hits)
