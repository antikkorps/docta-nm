"""CoreNetModel: core_bridge, with a net under the answer.

The Read core answers first, as in core_bridge. Code then checks one thing it
can check without reading for the core: the answer is said in a sentence
about the question's subject (one hop), or about the bridge the core itself
pointed at (a chain). If it is not, the model warns, the trace keeps the
warning, and the core reads again, this time only the sentences about that
bridge. Code never picks the answer: the core reads both times.

No wording is read: a held-out link is checked like a seen one.
"""

from dataclasses import replace

from docta_orchestrator.models.keyword import Found, capitalised_words, compared
from docta_orchestrator.models.net import holds, naming
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Evidence, Framing, Verdict

from docta_train.bridge_model import CoreBridgeModel
from docta_train.read_model import stated


class CoreNetModel(CoreBridgeModel):
    name = "core_net"
    warning: str | None = None  # of the last answer read

    def answer(self, framing: Framing, evidence: Evidence) -> Found | None:
        q, read = framing.question, list(evidence)
        self.warning = None
        first = None if compared(q) else self.reader.read(q, read)
        if not first or not stated(first[0]):
            return super().answer(framing, evidence)
        subject = set(capitalised_words(q))
        if holds(naming(read, subject), first):
            return super().answer(framing, evidence)  # said of the subject: one hop
        bridge = self.next_name(q, read)
        if bridge is None:
            return super().answer(framing, evidence)  # nothing to check against
        name = set(bridge[0].split())
        about = naming(read, name)
        if holds(about, first):
            return first[0], tuple(dict.fromkeys((bridge[1], first[1])))
        self.warning = f"the answer {first[0]} is not said about {bridge[0]}: read again"
        beyond = naming(read, name, without=frozenset(subject))
        return self.again(q, about, bridge) if beyond else None  # else: search the bridge

    def again(self, q: str, about: list[Hit], bridge: tuple[str, str]) -> Found | None:
        """The answer read on the sentences about the bridge alone; the bridge
        read back is no answer."""
        second = self.reader.read(q, about)
        if not second or not stated(second[0]) or second[0] == bridge[0]:
            return None
        return second[0], tuple(dict.fromkeys((bridge[1], second[1])))

    def evaluate(self, framing: Framing, evidence: Evidence) -> Verdict:
        self.warning = None
        verdict = super().evaluate(framing, evidence)
        return replace(verdict, warning=self.warning)
