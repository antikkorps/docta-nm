"""CoreNetModel: core_bridge, with a net under the answer.

The Read core answers first, as in core_bridge. Code then checks one thing it
can check without reading for the core: the answer is said in a sentence
about the question's subject (one hop), or about the bridge the core itself
pointed at (a chain). If it is not, the model warns, the trace keeps the
warning, and the core reads again, this time only the sentences about that
bridge, and the Evaluate core judges what that reading stands on: the
bridge's sentences and its link to the subject. Code never picks the answer:
the core reads both times.

When the Evaluate core refuses everything read, it judges once more the
bridge's sentences and its link alone; enough there, the verdict is narrow:
only an answer said of that bridge may be stated, and the trace says so.

No link wording is read: a held-out link is checked like a seen one. A link
said with a pronoun ("Orlan Teste is a mason. Varnelle is his home.") ties
the bridge to the subject as one naming both does.
"""

from dataclasses import replace

from docta_orchestrator.models.keyword import Found, capitalised_words, compared
from docta_orchestrator.models.net import holds, naming, pronoun_links
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Evidence, Framing, Verdict

from docta_train.bridge_model import CoreBridgeModel
from docta_train.read_model import stated


class CoreNetModel(CoreBridgeModel):
    name = "core_net"
    warning: str | None = None  # of the last answer read
    narrow = False  # the last verdict stands on the bridge and its link alone

    def answer(self, framing: Framing, evidence: Evidence) -> Found | None:
        q, read = framing.question, list(evidence)
        self.warning = None
        first = None if compared(q) else self.reader.read(q, read)
        bridge = self.unchecked(q, read, first) if first and stated(first[0]) else None
        if bridge is None or not first:
            # Only the whole reading, judged enough, lets core_bridge decide alone.
            return None if self.narrow else super().answer(framing, evidence)
        name, link = bridge
        judged, about, beyond = self.views(q, read, name)
        if holds(about, first):
            return first[0], tuple(dict.fromkeys((link, first[1])))
        does = f"read again about {name}" if beyond else f"search {name}"
        self.warning = f"the answer {first[0]} is not said about {name}: {does}"
        return self.again(q, judged, beyond, name, link) if beyond else None

    def views(self, q: str, read: list[Hit], name: str) -> tuple[list[Hit], list[Hit], list[Hit]]:
        """What the Evaluate core judges about a bridge (its sentences and its
        link to the subject), the bridge's sentences, and those read again
        (the link left out). A pronoun link names the bridge alone, so it
        stays among the bridge's sentences: it is left out of them, and
        judged from the sentence naming the subject."""
        words, asked = set(name.split()), frozenset(capitalised_words(q))
        cuts, said = self.pronoun_link(q, read, name)
        about = naming(read, words, leaving=said)
        return [*cuts, *about], about, naming(read, words, without=asked, leaving=said)

    def pronoun_link(self, q: str, read: list[Hit], name: str) -> tuple[list[Hit], tuple[str, ...]]:
        """The bridge's link when only pronoun sentences say it: the sources
        cut from the subject's sentence down to them, and those sentences.
        Nothing for a bridge a sentence naming the subject brings in: what a
        pronoun sentence says of it then is a fact of the bridge."""
        if any(n == name for n, _ in super().links(q, read)):
            return [], ()
        found = [(cut, said) for n, cut, said in pronoun_links(q, read) if n == name]
        return [cut for cut, _ in found], tuple(said for _, said in found)

    def links(self, question: str, read: list[Hit]) -> list[tuple[str, str]]:
        """As core_bridge, and a name a pronoun sentence brings in about the
        subject is tied to it too."""
        mine = [(n, cut.source_id) for n, cut, _ in pronoun_links(question, read)]
        return list(dict.fromkeys(super().links(question, read) + mine))

    def unchecked(self, q: str, read: list[Hit], first: tuple[str, str]) -> tuple[str, str] | None:
        """The bridge to check the answer against, with the source of its link
        to the subject. None when the answer is said of the subject itself
        (one hop: the bridge is not even read) or when no bridge is pointed
        at: core_bridge decides alone, unless the verdict is narrow (no
        answer then)."""
        if holds(naming(read, set(capitalised_words(q))), first):
            return None
        bridge = self.next_name(q, read)
        if bridge is None:
            return None
        return bridge[0], next(s for n, s in self.links(q, read) if n == bridge[0])

    def again(
        self, q: str, about: list[Hit], beyond: list[Hit], name: str, link: str
    ) -> Found | None:
        """The answer read on the sentences about the bridge alone, its link
        left out: read again, the link would give the subject's own value.
        Judged first, on purpose on more than is read: every sentence naming
        the bridge and its link to the subject. A chain is not enough without its
        link, and the sentence the first answer came from is not there to
        pass for the missing fact. The bridge read back is no answer."""
        if self.core.prob_enough(q, about) < self.threshold:
            return None
        second = self.reader.read(q, beyond)
        if not second or not stated(second[0]) or second[0] == name:
            return None
        return second[0], tuple(dict.fromkeys((link, second[1])))

    def evaluate(self, framing: Framing, evidence: Evidence) -> Verdict:
        self.warning, self.narrow = None, False
        verdict = super().evaluate(framing, evidence)
        name = None if verdict.enough else self.enough_about(framing.question, list(evidence))
        if name:
            self.narrow = True
            if self.answer(framing, evidence):
                said = f"not enough on everything read, enough on {name} and its link"
                return Verdict(True, warning="; ".join(filter(None, (said, self.warning))))
            self.narrow = False
        return replace(verdict, warning=self.warning)

    def enough_about(self, q: str, read: list[Hit]) -> str | None:
        """The bridge, once read, if the Evaluate core says enough on its
        sentences and its link alone: refused on everything read, a chain may
        still be whole in them (measured: one in five of such refusals, none
        of those on a chain no source answers)."""
        bridge = None if compared(q) else self.next_name(q, read)
        if bridge is None:
            return None
        judged, _, beyond = self.views(q, read, bridge[0])
        enough = beyond and self.core.prob_enough(q, judged) >= self.threshold
        return bridge[0] if enough else None
