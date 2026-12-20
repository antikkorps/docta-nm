"""KeywordModel: searches with the question's words, then reads an answer next
to the subject's name with simple rules. Abstains when nothing fits.

It knows nothing of predicates: it keeps the sentence sharing the most words
with the question, then takes a number or a new proper name from it.
"""

import re

from docta_orchestrator.models.dates import undated
from docta_orchestrator.models.templates import SEEN_WORDS, TEMPLATE_WORDS
from docta_orchestrator.states import (
    Conclusion,
    Confrontation,
    Evidence,
    Exit,
    Framing,
    Verdict,
)

# Capitalised only because they open a question or a sentence, never names:
# every capitalised word a seen template writes ("Records", "It", "Which").
QUESTION_WORDS = TEMPLATE_WORDS
NAME = r"\b[A-Z][a-z]+(?: [A-Z][a-z]+)*\b"
Found = tuple[str, tuple[str, ...]]  # (answer, cited source ids)


def _words(text: str) -> set[str]:
    return set(re.findall(r"\w+", text.lower()))


def capitalised_words(text: str) -> list[str]:
    return [w for w in re.findall(r"\b[A-Z][a-z]+\b", text) if w not in QUESTION_WORDS]


# The question's own asking word is its first one: a later "which" or
# "where" belongs to a chain's link ("the guild to which X belongs").
_ASKING = re.compile(r"\b(which|what|who|where|how)\b(?: (is the (?:home|headquarters) city|\w+))?")
# A lead and the noun of what is asked (worldgen's noun_questions): the noun
# tells the kind, whatever asking word the lead or a chain's link holds.
_NOUN = re.compile(
    r"\b(?:which is|do you know|can you tell me|could you tell me|may i ask|would you name)"
    r" the (guild|home city|headquarters city)?"
)


def asked_kind(question: str) -> str:
    """A name after "who", "where", "which" (but "which year") and "what
    city", "what guild", "what is the home (or headquarters) city"; a number
    otherwise. After a lead of the noun questions, a name for the guild and
    the two cities, a number for any other noun."""
    if noun := _NOUN.search(question.lower()):
        return "name" if noun.group(1) else "number"
    found = _ASKING.search(question.lower())
    if not found:
        return "number"
    word, then = found.groups()
    if word == "which":
        return "number" if then == "year" else "name"
    if word == "what":
        return "name" if then in ("city", "guild") or (then or "").endswith(" city") else "number"
    return "number" if word == "how" else "name"


def _pick(sentence: str, kind: str, known: set[str]) -> str | None:
    """A number, or a proper name the question does not already contain."""
    if kind == "number":
        # A seen date is read as its year: its day comes first in the text.
        found = re.search(r"\b\d+\b", undated(sentence))
        return found.group() if found else None
    fresh = [n for n in capitalised_words(sentence) if n not in known]
    return fresh[0] if fresh else None


def scored_answer(
    question: str, evidence: Evidence, subject: list[str], kind: str
) -> tuple[int, str, str] | None:
    """(overlap, answer, source id) from the sentence naming the subject that
    best overlaps the question: the overlap says how well the answer fits."""
    asked, known = _words(question), set(capitalised_words(question))
    best: tuple[int, str, str] | None = None
    for hit in evidence:
        for sentence in re.split(r"(?<=\.)\s+", hit.body):
            answer = _pick(sentence, kind, known)
            if answer is None or not any(name in sentence for name in subject):
                continue
            overlap = len(asked & _words(sentence))
            if best is None or overlap > best[0]:
                best = (overlap, answer, hit.source_id)
    return best


def best_sentence(question: str, evidence: Evidence, subject: list[str], kind: str) -> Found | None:
    best = scored_answer(question, evidence, subject, kind)
    return (best[1], (best[2],)) if best else None


def compared(question: str) -> tuple[str, str] | None:
    """The two names a comparison weighs, in any wording. An opening template
    word is skipped: capitalised, it would join the first name. A question may
    also open on the first name itself, which stays."""
    opening = re.match(r"\W*(\w+)", question)
    skip = opening.end() if opening and opening[1].lower() in SEEN_WORDS else 0
    options = re.search(rf"({NAME}) or ({NAME})", question[skip:])
    return (options[1], options[2]) if options else None


def winner(question: str, a: tuple[str, int], b: tuple[str, int]) -> str:
    """The option a comparison asks for, from each option's value: code, not
    a model, compares. "earlier" asks for the smaller value, all others the larger."""
    return a[0] if (a[1] < b[1]) == ("earlier" in question) else b[0]


def _choice(question: str, evidence: Evidence, a: str, b: str) -> Found | None:
    fa, fb = (best_sentence(question, evidence, capitalised_words(x), "number") for x in (a, b))
    if fa is None or fb is None:
        return None
    (va, sa), (vb, sb) = fa, fb
    return winner(question, (a, int(va)), (b, int(vb))), tuple(dict.fromkeys(sa + sb))


class KeywordModel:
    name = "keyword"

    def answer(self, framing: Framing, evidence: Evidence) -> Found | None:
        q = framing.question
        # Rules on what a question asks, never on its wording: the ood split
        # words questions differently, and a rule fitted to train's openings
        # would hide whatever the judgement gets right there. `compared` reads
        # seen words only to tell an opener from a name; worldgen's tests keep
        # every val and ood opener among them.
        options = compared(q)
        if options:
            return _choice(q, evidence, *options)
        return best_sentence(q, evidence, capitalised_words(q), asked_kind(q))

    def frame(self, question: str) -> Framing:
        return Framing(question)

    def plan(self, framing: Framing, evidence: Evidence, round_: int) -> list[str]:
        return [framing.question] if round_ == 0 else []

    def evaluate(self, framing: Framing, evidence: Evidence) -> Verdict:
        found = self.answer(framing, evidence) is not None
        return Verdict(True) if found else Verdict(False, Exit.NOT_FOUND)

    def confront(self, framing: Framing, evidence: Evidence) -> Confrontation:
        return Confrontation()

    def conclude(self, framing: Framing, evidence: Evidence, confrontation) -> Conclusion:
        found = self.answer(framing, evidence)
        assert found is not None, "evaluate only lets answerable evidence through"
        return Conclusion(found[0], found[1], 0.5)
