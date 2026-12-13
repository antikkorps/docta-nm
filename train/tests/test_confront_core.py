"""Confront in the core loop: when the excerpts disagree on the asked fact,
code weighs the sources by reliability (the challenge rule's `weigh`), and
refuses to settle when they are too close."""

from dataclasses import dataclass

from docta_orchestrator.loop import run
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Exit
from docta_train.confront_core import ConfrontedBridgeModel, ConfrontedReadModel

QUESTION = "In what year was Varnelle founded?"
TRUE = Hit("s1", "Annals of Varnelle", "Varnelle was founded in 1432.", 0.9)
FALSE = Hit("s2", "Notes on Varnelle", "Varnelle was founded in 1510.", 0.6)
CLOSE = Hit("s3", "Notes on Varnelle", "Varnelle was founded in 1510.", 0.88)
OTHER = Hit("s4", "Annals of Brask", "Brask was founded in 1610.", 0.9)


@dataclass
class Core:
    def prob_enough(self, question, excerpts):
        return 0.9


@dataclass
class Reader:
    """Points at the first excerpt's year, as a Read core fooled by order would."""

    def read(self, question, excerpts):
        first = excerpts[0]
        return first.body.rstrip(".").split()[-1], first.source_id

    def bridge(self, question, excerpts):
        return None


def ask(hits, model=ConfrontedReadModel):
    return run(QUESTION, model(Core(), Reader()), lambda q: list(hits))[0]


def test_a_disagreement_is_settled_by_the_more_reliable_source():
    outcome = ask((FALSE, TRUE))
    assert (outcome.answer, outcome.cited, outcome.exit) == ("1432", ("s1",), None)


def test_two_sources_too_close_to_call_exit_as_a_contradiction():
    outcome = ask((TRUE, CLOSE))
    assert (outcome.answer, outcome.exit) == (None, Exit.CONTRADICTION)


def test_without_a_disagreement_the_reader_answers():
    outcome = ask((OTHER, TRUE))
    assert (outcome.answer, outcome.cited) == ("1610", ("s4",))  # the reader's own pick


def test_the_bridge_model_confronts_too():
    assert ask((TRUE, CLOSE), ConfrontedBridgeModel).exit == Exit.CONTRADICTION
