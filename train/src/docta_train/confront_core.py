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

from docta_orchestrator.models.confront import CREDIT, TITLE, Claim, claims, weigh
from docta_orchestrator.models.decompose import split_chain
from docta_orchestrator.models.keyword import Found, compared
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Confrontation, Evidence, Exit, Framing

from docta_train.bridge_model import CoreBridgeModel
from docta_train.net_model import CoreNetModel
from docta_train.read_model import CoreReadModel, stated


def disputed(question: str, evidence: Evidence) -> list[Claim]:
    """The claims on the asked fact, when they do not all agree."""
    found = claims(question, evidence)
    return found if len({c.value for c in found}) > 1 else []


def credited(hit: Hit) -> str | None:
    """The title a source repeats ("According to Notes on Varnelle, …"),
    found by its shape, not by a sentence template: ood wordings keep it."""
    split = CREDIT.search(hit.body)
    title = TITLE.search(hit.body[: split.start()]) if split else None
    return title.group() if title and title.group() != hit.title else None


class Confronted(CoreReadModel):
    """core_read whose Confront weighs and whose Conclude follows it; listed
    first beside core_bridge, it gives that model the same Confront."""

    def disputed(self, question: str, evidence: Evidence) -> list[Claim]:
        return disputed(question, evidence)

    def confront(self, framing: Framing, evidence: Evidence) -> Confrontation:
        found = self.disputed(framing.question, evidence)
        if found and weigh(found) is None:
            return Confrontation(exit=Exit.CONTRADICTION)
        return Confrontation()

    def answer(self, framing: Framing, evidence: Evidence) -> Found | None:
        found = self.disputed(framing.question, evidence)
        if not found:
            return super().answer(framing, evidence)
        settled = weigh(found)
        if settled:
            return settled.value, settled.cited
        # Too close to call: any claim lets Evaluate pass (it asks for something
        # to state), and Confront exits before anything is concluded.
        return found[0].value, (found[0].source_id,)


ConfrontedReadModel = Confronted


class ConfrontedBridgeModel(Confronted, CoreBridgeModel):
    pass


class ConfrontedNetModel(Confronted, CoreNetModel):
    pass


class ReadConfronted(Confronted):
    """Who says what, read by the cores instead of templates: the Evaluate
    core judges each source alone (does it state the asked fact?), the Read
    core reads its value there. Retrieve questions only, as `claims`.

    Known limit, accepted (Franck, 2026-12-13): chains are told apart by
    `split_chain`, which knows only seen link wordings, so an ood chain may be
    confronted as if it asked one fact. Measured on ood before it is relied on.
    `ReadConfrontedNetModel` tells a chain its own way."""

    def disputed(self, question: str, evidence: Evidence) -> list[Claim]:
        if compared(question) or split_chain(question):
            return []
        found = []
        for hit in evidence:
            if self.core.prob_enough(question, [hit]) < self.threshold:
                continue
            read = self.reader.read(question, [hit])
            if read and stated(read[0]):
                found.append(
                    Claim(read[0], hit.source_id, hit.title, hit.reliability, credited(hit))
                )
        return found if len({c.value for c in found}) > 1 else []


ReadConfrontedModel = ReadConfronted


class ReadConfrontedBridgeModel(ReadConfronted, CoreBridgeModel):
    pass


class ReadConfrontedNetModel(ReadConfronted, CoreNetModel):
    """As ReadConfronted, and a chain is told apart as the net does it, with no
    seen wording: the answer read is not said of the subject and a bridge is
    pointed at. Its sources state two facts on purpose; judged one by one
    they would pass for two claims on one fact, and the weighed one would
    skip the net's check."""

    def disputed(self, question: str, evidence: Evidence) -> list[Claim]:
        read = list(evidence)
        first = None if compared(question) else self.reader.read(question, read)
        if first and stated(first[0]) and self.unchecked(question, read, first):
            return []
        return super().disputed(question, evidence)
