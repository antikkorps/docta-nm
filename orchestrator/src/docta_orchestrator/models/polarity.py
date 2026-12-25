"""PolarityModel: the rules, plus one that knows "not".

"In which city does Orlan Teste not live?" is answered by the sentence that
denies it ("Orlan Teste does not live in Brask."), and by nothing else: the
city he lives in is no answer, and with no such sentence read the question
is not found. Every other question goes to the rules as they were.

This is the floor of the negation step (docs/design-negation.md): what a
hand-written rule on the seen denying forms scores, case by case. It reads
seen forms only, so on val and ood, whose forms are their own, it does not
know a denial from anything else and falls to the rules below it. A core
that binds polarity has to beat it there.
"""

import re

from docta_orchestrator.models.confront import ChallengeModel
from docta_orchestrator.models.keyword import Found
from docta_orchestrator.models.question_forms import bare
from docta_orchestrator.models.rule_evaluate import NAME, sentences, unopened
from docta_orchestrator.models.templates import NEGATED_QUESTIONS, NEGATED_SENTENCES
from docta_orchestrator.states import Confrontation, Evidence, Exit, Framing, Verdict

Denial = tuple[str, str, str]  # (subject, relation, what it is not linked to)
Asked = tuple[str, str]  # (subject, relation)


def _pattern(template: str) -> re.Pattern[str]:
    """A seen form with a name in each of its slots, as worldgen fills it."""
    escaped = re.escape(template)
    for slot in ("s", "o"):
        escaped = escaped.replace(rf"\{{{slot}\}}", f"(?P<{slot}>{NAME})")
    return re.compile(escaped)


_SENTENCES = [(p, _pattern(t)) for p, ts in NEGATED_SENTENCES.items() for t in ts]
_QUESTIONS = [(p, _pattern(t)) for p, ts in NEGATED_QUESTIONS.items() for t in ts]


def denied(question: str) -> Asked | None:
    """Whose link a seen question on a denial asks, and which; None for any
    other question, a held-out form of the same one included."""
    said = bare(question)
    for pred, pattern in _QUESTIONS:
        m = pattern.fullmatch(said)
        if m:
            return m["s"], pred
    return None


def denials(body: str) -> list[Denial]:
    """Every denial a body states in a seen form, read past a seen opener."""
    found = []
    for sentence in sentences(body):
        said = unopened(sentence)
        found += [
            (m["s"], p, m["o"]) for p, pattern in _SENTENCES if (m := pattern.fullmatch(said))
        ]
    return found


def answer_to(asked: Asked, evidence: Evidence) -> Found | None:
    """What the first source read denies of the asked link, citing it."""
    for hit in evidence:
        for subject, pred, value in denials(hit.body):
            if (subject, pred) == asked:
                return value, (hit.source_id,)
    return None


class PolarityModel(ChallengeModel):
    name = "polarity"

    def evaluate(self, framing: Framing, evidence: Evidence) -> Verdict:
        asked = denied(framing.question)
        if asked is None:
            return super().evaluate(framing, evidence)
        found = answer_to(asked, evidence)
        return Verdict(True) if found else Verdict(False, Exit.NOT_FOUND)

    def confront(self, framing: Framing, evidence: Evidence) -> Confrontation:
        # A denial is under no false claim in this step: nothing to weigh.
        if denied(framing.question):
            return Confrontation()
        return super().confront(framing, evidence)

    def answer(self, framing: Framing, evidence: Evidence) -> Found | None:
        asked = denied(framing.question)
        return answer_to(asked, evidence) if asked else super().answer(framing, evidence)
