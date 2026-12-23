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


# Read confront: the Read core reads each source's value, the Evaluate core
# says whether that source states the asked fact at all; no template.
from docta_train.confront_core import ReadConfrontedModel  # noqa: E402

UNSEEN_TRUE = Hit(
    "s5", "Annals of Varnelle", "Varnelle, by every account we hold, dates from 1432.", 0.9
)
UNSEEN_FALSE = Hit("s6", "Notes on Varnelle", "Varnelle, so a few insist, dates from 1510.", 0.6)
UNSEEN_CLOSE = Hit("s7", "Notes on Varnelle", "Varnelle, so a few insist, dates from 1510.", 0.88)
COPY = Hit(
    "s8", "Letters on Varnelle", "According to Notes on Varnelle, Varnelle dates from 1510.", 0.95
)


@dataclass
class Judge:
    """A source states the asked fact when it names Varnelle."""

    def prob_enough(self, question, excerpts):
        return 0.9 if any("Varnelle" in h.body for h in excerpts) else 0.1


def ask_read(hits):
    return run(QUESTION, ReadConfrontedModel(Judge(), Reader()), lambda q: list(hits))[0]


def test_read_confront_weighs_wordings_no_template_knows():
    outcome = ask_read((UNSEEN_FALSE, UNSEEN_TRUE))
    assert (outcome.answer, outcome.cited, outcome.exit) == ("1432", ("s5",), None)
    assert ask_read((UNSEEN_TRUE, UNSEEN_CLOSE)).exit == Exit.CONTRADICTION


def test_read_confront_ignores_sources_that_do_not_state_the_fact():
    outcome = ask_read((OTHER, UNSEEN_TRUE))
    assert (
        outcome.answer == "1610"
    )  # Brask's year is no claim on Varnelle: the reader's pick stands


def test_read_confront_joins_a_copy_to_the_origin_it_credits():
    # A reliable copy of a weak origin weighs as its origin: the truth wins.
    outcome = ask_read((COPY, UNSEEN_FALSE, UNSEEN_TRUE))
    assert outcome.answer == "1432"


@dataclass
class Blind:
    """A Read core that reads nothing usable."""

    def read(self, question, excerpts):
        return None

    def bridge(self, question, excerpts):
        return None


def test_too_close_to_call_reaches_confront_even_when_the_reader_reads_nothing():
    for model in (ConfrontedReadModel, ConfrontedBridgeModel):
        outcome = run(QUESTION, model(Core(), Blind()), lambda q: [TRUE, CLOSE])[0]
        assert outcome.exit == Exit.CONTRADICTION


# A chain is not a dispute: its two sources state two facts, on purpose. The
# net already tells a chain by the answer not being said of the subject while
# a bridge is pointed at; Confront leaves those to it.
from docta_train.confront_core import ReadConfrontedNetModel  # noqa: E402

CHAIN = "In what year was the city Orlan Teste resides in founded?"  # no seen link wording
LIVES = Hit("l1", "Notes on Orlan Teste", "Orlan Teste lives in Varnelle.", 0.9)
BRASK = Hit("s9", "Annals of Brask", "Brask was founded in 1610.", 0.95)
BORN = Hit("b1", "Notes on Orlan Teste", "Orlan Teste was born in 1432.", 0.9)
BORN_CLOSE = Hit("b2", "Letters on Orlan Teste", "Orlan Teste was born in 1510.", 0.88)


@dataclass
class Pointing:
    """Reads the first year under its eyes and points at Varnelle as the bridge."""

    def read(self, question, excerpts):
        years = [(h.body.rstrip(".").split()[-1], h.source_id) for h in excerpts]
        return next((y for y in years if y[0].isdigit()), None)

    def bridge(self, question, excerpts):
        return next((("Varnelle", h.source_id) for h in excerpts if h is LIVES), None)


def ask_net(question, hits):
    model = ReadConfrontedNetModel(Core(), Pointing())
    return run(question, model, lambda q: list(hits))[0]


def test_read_confront_leaves_a_chain_to_the_net():
    # Each city's source, judged alone, states "a founding year": confronted,
    # the chain would exit as a contradiction. The net reads again instead.
    outcome = ask_net(CHAIN, (BRASK, LIVES, TRUE))
    assert (outcome.answer, set(outcome.cited), outcome.exit) == ("1432", {"l1", "s1"}, None)


def test_read_confront_still_weighs_one_hop_when_a_bridge_is_pointed_at():
    # The answer is said of the subject itself: one hop, whatever is pointed at.
    assert ask_net("In what year was Orlan Teste born?", (BORN, BORN_CLOSE, LIVES)).exit == (
        Exit.CONTRADICTION
    )


NEIGHBOUR = Hit("n1", "Notes on Varnelle", "Varnelle trades with Brask. Brask is old.", 0.9)


@dataclass
class Misled:
    """On several sources, reads `whole`; on one, its year. Points at `points`."""

    whole: tuple[str, str]
    points: tuple[str, str] | None

    def read(self, question, excerpts):
        if len(excerpts) > 1:
            return self.whole
        return Pointing().read(question, excerpts)

    def bridge(self, question, excerpts):
        return self.points


def test_read_confront_weighs_unless_both_halves_of_the_nets_test_hold():
    # Not a chain: nothing stated is read with a bridge pointed at, or the
    # answer is not said of the subject but no bridge is pointed at.
    for reader in (Misled(("old", "n1"), ("Brask", "n1")), Misled(("1610", "s4"), None)):
        model = ReadConfrontedNetModel(Core(), reader)
        outcome = run(QUESTION, model, lambda q: [TRUE, CLOSE, NEIGHBOUR, OTHER])[0]
        assert outcome.exit == Exit.CONTRADICTION
