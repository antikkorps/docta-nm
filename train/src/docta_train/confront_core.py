"""Confront in the core loop: the challenge rule's weighing behind the cores.

Without it, core_read's Confront was keyword's, which never exits: a core
could only abstain or answer, never say two sources cannot be told apart.
When the excerpts state more than one value for the asked fact, code weighs
the sources by reliability (copies join their origin) and either settles on
one or exits `unresolved_contradiction`. Arbitrating is computable, so it is
code; reading who says what still uses the seen templates (`claims`), so ood
wordings fall back to the Read core unconfronted. Agreeing sources leave the
Read core's answer untouched.
"""

from docta_orchestrator.models.confront import Claim, claims, weigh
from docta_orchestrator.models.keyword import Found
from docta_orchestrator.states import Confrontation, Evidence, Exit, Framing

from docta_train.bridge_model import CoreBridgeModel
from docta_train.read_model import CoreReadModel


def disputed(question: str, evidence: Evidence) -> list[Claim]:
    """The claims on the asked fact, when they do not all agree."""
    found = claims(question, evidence)
    return found if len({c.value for c in found}) > 1 else []


class Confronted:
    """Mixed in before a core model: Confront weighs, Conclude follows it."""

    def confront(self, framing: Framing, evidence: Evidence) -> Confrontation:
        found = disputed(framing.question, evidence)
        if found and weigh(found) is None:
            return Confrontation(exit=Exit.CONTRADICTION)
        return Confrontation()

    def answer(self, framing: Framing, evidence: Evidence) -> Found | None:
        found = disputed(framing.question, evidence)
        settled = weigh(found) if found else None
        if settled:
            return settled.value, settled.cited
        # Too close to call: the Read core's answer lets Evaluate pass, and
        # Confront exits before anything is concluded.
        return super().answer(framing, evidence)  # type: ignore[misc]


class ConfrontedReadModel(Confronted, CoreReadModel):
    pass


class ConfrontedBridgeModel(Confronted, CoreBridgeModel):
    pass
