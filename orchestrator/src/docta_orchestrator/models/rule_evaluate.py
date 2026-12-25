"""RuleEvaluateModel: keyword's plan and conclusion, a hand-written Evaluate.

The rule knows the seen templates: it reads which facts the question needs and
checks each one is stated in an excerpt. On seen splits it parses the
generator's own templates, so it is close to an oracle there: a trained core
can hardly beat it on test. Only ood, whose phrasings are new, can show a core
learned more than the templates. On a phrasing it does not know, the rule
falls back to keyword's judgement.
"""

import re
from functools import cache

from docta_orchestrator.models.dates import undated
from docta_orchestrator.models.keyword import KeywordModel
from docta_orchestrator.models.question_forms import bare
from docta_orchestrator.models.templates import (
    ASKED,
    CHAIN_LINKS,
    COMPARED,
    HEDGES,
    MENTIONS,
    OPENERS,
    SENTENCES,
)
from docta_orchestrator.states import Evidence, Exit, Framing, Verdict

Statement = tuple[str, str, str]  # (subject, predicate, object), as written
Need = tuple[str, tuple[str, ...]]  # a subject, then the predicates to follow from it


@cache
def pattern(template: str) -> re.Pattern[str]:
    escaped = re.escape(template).replace(r"\{s\}", "(?P<s>.+?)").replace(r"\{o\}", "(?P<o>.+?)")
    return re.compile(escaped)


# A pronoun opening a sentence is capitalised too, but never a name (worldgen
# excludes the long ones from names; the short ones are below name length).
PRONOUN = r"(?:He|She|They|It|His|Her|Its|Their|Him|Them)\b"
NAME = rf"(?!{PRONOUN})[A-Z][a-z]+(?: [A-Z][a-z]+)*"


# What turns a question into one on a denial (docs/design-negation.md),
# closing what would else read as its subject.
DENIED = re.compile(r" (?:not|never)$")


@cache
def sentence_pattern(template: str) -> re.Pattern[str]:
    """A sentence states a name and a name or number, as worldgen fills it: a
    looser group would let "{o}" swallow a frame ("Records show that 1432")."""
    escaped = re.escape(template).replace(r"\{s\}", f"(?P<s>{NAME})")
    return re.compile(escaped.replace(r"\{o\}", rf"(?P<o>{NAME}|\d+)"))


Entry = tuple[int, str, str, tuple[str, ...]]  # order, predicate, template, its literal pieces


@cache
def sentence_index() -> dict[str, list[Entry]]:
    """The seen templates by the words they close on. With every frame, aside
    and pronoun form there are tens of thousands: trying each regex on each
    sentence took minutes on a small corpus."""
    index: dict[str, list[Entry]] = {}
    order = 0
    for pred, templates in SENTENCES.items():
        for template in templates:
            pieces = tuple(re.split(r"\{[so]\}", template))
            index.setdefault(pieces[-1], []).append((order, pred, template, pieces))
            order += 1
    return index


def candidates(sentence: str) -> list[Entry]:
    """Templates whose fixed words the sentence has, in place: only those can
    match, so only those are tried, in the order of the exported file."""
    found = [
        entry
        for closing, entries in sentence_index().items()
        if sentence.endswith(closing)
        for entry in entries
        if sentence.startswith(entry[3][0]) and all(p in sentence for p in entry[3][1:-1])
    ]
    return sorted(found)


@cache
def mention_patterns() -> list[re.Pattern[str]]:
    """A seen mention as worldgen inserts it: before a name, or after it with
    a closing comma when the clause goes on."""

    def named(wording: str) -> str:
        head, tail = (re.escape(part) for part in wording.split("{m}"))
        return f"{head}{NAME}{tail}"

    before = [f"(?i:{named(w)[0]}){named(w)[1:]}" for w in MENTIONS["before"]]
    after = [named(w) + ",?" for w in MENTIONS["after"]]
    return [re.compile(p) for p in before + after]


def unmentioned(sentence: str) -> list[str]:
    """The sentence with any seen mention taken out: one reading, or two when
    a comma after the name may be the mention's or the aside's that follows."""
    for pattern in mention_patterns():
        m = pattern.search(sentence)
        if m:
            cut = sentence[: m.start()] + sentence[m.end() :]
            cut = cut[0].upper() + cut[1:] if m.start() == 0 else cut
            if m.group().endswith(","):
                return [cut, sentence[: m.start()] + sentence[m.end() - 1 :]]
            return [cut]
    return [sentence]


def unopened(sentence: str) -> str:
    """The sentence without a seen opener, its first word capitalised again:
    worldgen lowered it behind the opener unless it was a name."""
    for opener in OPENERS:
        if sentence.startswith(opener):
            rest = sentence[len(opener) :]
            return rest[:1].upper() + rest[1:]
    return sentence


def unhedged(sentence: str) -> str:
    """The sentence without a seen hedge before its number ("about 1432"):
    a near value still states the fact (worldgen's crate::hedges)."""
    return _HEDGED.sub("", sentence)


_HEDGED = re.compile(
    r"\b(?:" + "|".join(re.escape(h.strip()) for h in HEDGES) + r") (?=\d)", re.IGNORECASE
)


def read_sentence(sentence: str, previous: str | None = None) -> list[Statement]:
    """Every fact a seen sentence template states; none for anything else. A
    template without `{s}` names its subject by pronoun, which worldgen writes
    only right after a sentence about the same subject: `previous`. A seen
    mention is read past: it names someone the sentence says nothing about;
    so is an opener, which asserts nothing."""
    for reading in unmentioned(unopened(unhedged(undated(sentence)))):
        found = read_template(reading, previous)
        if found:
            return found
    return []


def read_template(sentence: str, previous: str | None) -> list[Statement]:
    found = []
    for _, pred, template, _ in candidates(sentence):
        m = sentence_pattern(template).fullmatch(sentence)
        if m is None:
            continue
        subject = m["s"] if "{s}" in template else previous
        if subject:
            found.append((subject, pred, m["o"]))
    return found


def read_body(body: str) -> list[list[Statement]]:
    """What each sentence states, a pronoun read as the subject of the
    sentence before; after a sentence the rule cannot read, nothing."""
    read: list[list[Statement]] = []
    previous = None
    for sentence in sentences(body):
        read.append(read_sentence(sentence, previous))
        previous = read[-1][0][0] if read[-1] else None
    return read


def needs(question: str) -> list[Need] | None:
    """The facts a seen question needs; None when its phrasing is unknown."""
    question = bare(question)
    for pred, wordings in COMPARED.items():
        for template in wordings:
            m = pattern(template).fullmatch(question)
            if m:
                return [(m["s"], (pred,)), (m["o"], (pred,))]
    for pred, templates in ASKED.items():
        for template in templates:
            m = pattern(template).fullmatch(question)
            need = chain(m["s"], pred) if m else None
            # "{s}" takes any words, for a chain's link and for the names
            # of real text ("Concord, New Hampshire"): "Orlan Teste not"
            # would make a question on a denial a plain one.
            if need and not DENIED.search(need[0]):
                return [need]
    return None


def chain(subject: str, pred: str) -> Need:
    """ "the city where X lives" asks for a hop through X's city first."""
    for link, templates in CHAIN_LINKS.items():
        for template in templates:
            m = pattern(template).fullmatch(subject)
            if m:
                return (m["s"], (link, pred))
    return (subject, (pred,))


def sentences(body: str) -> list[str]:
    return re.split(r"(?<=\.)\s+", body)


def statements(evidence: Evidence) -> dict[tuple[str, str], str]:
    return {(s, p): o for hit in evidence for stated in read_body(hit.body) for s, p, o in stated}


def resolved(need: Need, known: dict[tuple[str, str], str]) -> bool:
    subject: str | None = need[0]
    for pred in need[1]:
        subject = known.get((subject, pred))
        if subject is None:
            return False
    return True


class RuleEvaluateModel(KeywordModel):
    name = "rule_evaluate"

    def evaluate(self, framing: Framing, evidence: Evidence) -> Verdict:
        wanted = needs(framing.question)
        if wanted is None:
            return super().evaluate(framing, evidence)
        known = statements(evidence)
        # Enough by the rule, but no answer to read: nothing may be stated unsupported.
        if all(resolved(n, known) for n in wanted) and self.answer(framing, evidence):
            return Verdict(True)
        return Verdict(False, Exit.NOT_FOUND)
