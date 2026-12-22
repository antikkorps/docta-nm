"""The net: deterministic checks on what a core read.

Code never answers here. It checks what can be checked without reading for
the core (is the answer said in a sentence about what was asked?), so that a
model may warn the core and let it read again.
"""

import re

from docta_orchestrator.models.dig import links, proper_names
from docta_orchestrator.models.keyword import capitalised_words
from docta_orchestrator.search import Hit


def groups(body: str) -> list[str]:
    """The body's sentences; one that names no one ("It has 300 inhabitants.")
    is about whom the sentence before named, and stays with it. No list of
    pronouns: a sentence that names its own subject stands alone, whatever
    "it" or "its" it holds."""
    found: list[str] = []
    for sentence in re.split(r"(?<=\.)\s+", body):
        if found and not capitalised_words(sentence):
            found[-1] += " " + sentence
        else:
            found.append(sentence)
    return found


def naming(
    read: list[Hit],
    words: set[str],
    without: frozenset[str] = frozenset(),
    leaving: tuple[str, ...] = (),
) -> list[Hit]:
    """What was read, cut down to the sentences that name one of `words`, and
    none of `without`; a group holding one of the sentences `leaving` is left
    out, in whatever source it is read."""
    kept = []
    for hit in read:
        named = [(g, set(capitalised_words(g))) for g in groups(hit.body)]
        said = [g for g, names in named if words & names and not without & names]
        said = [g for g in said if not any(s in g for s in leaving)]
        if said:
            kept.append(Hit(hit.source_id, hit.title, " ".join(said), hit.reliability))
    return kept


def holds(hits: list[Hit], found: tuple[str, str | None]) -> bool:
    """Whether the answer is said in `hits`, in the source it was read from."""
    word = rf"\b{re.escape(found[0])}\b"
    return any(h.source_id == found[1] and re.search(word, h.body) for h in hits)


# The third person: grammar, not a wording. The same few words in every text.
PRONOUN = re.compile(r"\b(?:he|she|it|his|her|hers|its|him|they|their|them)\b", re.IGNORECASE)


def brings(sentence: str) -> str | None:
    """The one name a pronoun sentence brings in ("Varnelle is his home."),
    if it is such a sentence. One stating a number says it of the one it
    names, and one naming two says one of the other ("It is said that Kel
    is guild to Brask."): neither is about someone named before."""
    names = proper_names(sentence)
    alone = len(names) == 1 and not re.search(r"\d", sentence)
    return names[0] if alone and PRONOUN.search(sentence) else None


def pronoun_links(question: str, read: list[Hit]) -> list[tuple[str, Hit, str]]:
    """Each name a pronoun sentence brings in after a sentence naming the
    question's subject ("Orlan Teste is a mason. Varnelle is his home."):
    the name, the source cut from the sentence naming the subject down to
    that one, and that sentence. A run starts at a sentence naming the
    subject with no pronoun of its own ("Kel is guild to him." is about
    someone else), goes through sentences naming no one, and ends at the
    first sentence naming someone that is no pronoun sentence."""
    subject = set(capitalised_words(question))
    found = []
    for hit in read:
        sentences, start = re.split(r"(?<=\.)\s+", hit.body), None
        for i, sentence in enumerate(sentences):
            names = set(capitalised_words(sentence))
            if subject & names:
                start = None if PRONOUN.search(sentence) else i
            elif names and not brings(sentence):
                start = None
            elif names and start is not None:
                body = " ".join(sentences[start : i + 1])
                cut = Hit(hit.source_id, hit.title, body, hit.reliability)
                found.append((brings(sentence), cut, sentence))
    return [(n, cut, said) for n, cut, said in found if n and not subject & set(n.split())]


def pronoun_link(q: str, read: list[Hit], name: str) -> tuple[list[Hit], tuple[str, ...]]:
    """The bridge's link when only pronoun sentences say it: the sources
    cut from the subject's sentence down to them, and those sentences.
    Nothing for a bridge a sentence naming the subject brings in: what a
    pronoun sentence says of it then is a fact of the bridge."""
    if any(n == name for n, _ in links(q, tuple(read))):
        return [], ()
    found = [(cut, said) for n, cut, said in pronoun_links(q, read) if n == name]
    return [cut for cut, _ in found], tuple(said for _, said in found)


def views(q: str, read: list[Hit], name: str) -> tuple[list[Hit], list[Hit], list[Hit]]:
    """What is judged about a bridge (its sentences and its link to the
    subject), the bridge's sentences, and those read again (the link left
    out). A pronoun link names the bridge alone, so it stays among the
    bridge's sentences: it is left out of them, and judged from the
    sentence naming the subject."""
    words, asked = set(name.split()), frozenset(capitalised_words(q))
    cuts, said = pronoun_link(q, read, name)
    about = naming(read, words, leaving=said)
    return [*cuts, *about], about, naming(read, words, without=asked, leaving=said)
