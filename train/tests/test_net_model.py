"""core_net: the answer must be said about the subject or the bridge the core
read; if not, a warning and the core reads again."""

import re

from docta_orchestrator.loop import run
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Exit
from docta_train.bridge_model import CoreBridgeModel
from docta_train.confront_core import ReadConfrontedNetModel
from docta_train.net_model import CoreNetModel

LIVES = Hit("s1", "Notes on Orlan Teste", "Orlan Teste lives in Varnelle.", 0.9)
FOUNDED = Hit("s2", "Annals of Varnelle", "Varnelle was founded in 1432.", 0.9)
BRASK = Hit("s3", "Annals of Brask", "Brask was founded in 1610.", 0.9)
HELD = "In what year was the city Orlan Teste resides in founded?"  # no seen link wording
ONE_HOP = "In what year was Brask founded?"


COMPARE = "Which was founded earlier, Brask or Varnelle?"


class Core:
    def prob_enough(self, question, excerpts):
        return 0.9


class Reader:
    """Misreads while Brask's sentence is under its eyes; reads the bridge right."""

    def __init__(self, wrong=("1610", "s3"), right=("1432", "s2"), bridge=("Varnelle", "s1")):
        self.wrong, self.right, self.next = wrong, right, bridge
        self.bridges = 0

    def read(self, question, excerpts):
        misled = self.wrong and any("Brask" in h.body for h in excerpts)
        found = self.wrong if misled else self.right
        return found if found and found[1] in {h.source_id for h in excerpts} else None

    def bridge(self, question, excerpts):
        self.bridges += 1
        return self.next if self.next and self.next[1] in {h.source_id for h in excerpts} else None


def ask(question=HELD, hits=(LIVES, FOUNDED, BRASK), reader=None):
    outcome, trace = run(question, CoreNetModel(Core(), reader or Reader()), lambda q: list(hits))
    warnings = [s["warning"] for s in trace if s["state"] == "evaluate" and "warning" in s]
    return outcome, warnings


def test_an_answer_said_of_another_entity_is_warned_and_read_again():
    outcome, warnings = ask()
    assert (outcome.answer, set(outcome.cited)) == ("1432", {"s1", "s2"})
    assert warnings == ["the answer 1610 is not said about Varnelle: read again about Varnelle"]


def test_an_answer_said_of_the_bridge_raises_no_warning():
    outcome, warnings = ask(reader=Reader(wrong=None))
    assert (outcome.answer, set(outcome.cited), warnings) == ("1432", {"s1", "s2"}, [])


def test_a_one_hop_answer_said_of_the_subject_is_left_alone():
    reader = Reader()
    outcome, warnings = ask(ONE_HOP, reader=reader)
    assert (outcome.answer, outcome.cited, warnings) == ("1610", ("s3",), [])
    assert reader.bridges == 0  # nothing to check further: the bridge is not read


def test_an_answer_in_a_pronoun_sentence_about_the_bridge_holds():
    founded = Hit(
        "s2", "Annals", "Varnelle is large. In the archives, it was founded in 1432.", 0.9
    )
    outcome, warnings = ask(hits=(LIVES, founded), reader=Reader(wrong=None))
    assert (outcome.answer, warnings) == ("1432", [])


def test_the_bridge_is_searched_before_reading_again():
    searched = []

    def search(query):
        searched.append(query)
        return [LIVES, BRASK] if len(searched) == 1 else [FOUNDED]

    outcome, _ = run(HELD, CoreNetModel(Core(), Reader()), search)
    assert searched[1] == "Varnelle" and outcome.answer == "1432"


def test_reading_the_bridge_again_as_the_answer_is_no_answer():
    reader = Reader(right=("Varnelle", "s1"))
    outcome, warnings = ask(reader=reader)
    assert outcome.exit == Exit.NOT_FOUND and outcome.answer is None


def test_with_no_bridge_read_core_bridge_decides():
    # 1610 is tied to nothing asked: core_bridge refuses it, the net adds nothing.
    outcome, warnings = ask(reader=Reader(bridge=None))
    assert (outcome.exit, warnings) == (Exit.NOT_FOUND, [])


def test_the_link_and_the_value_may_share_a_source():
    both = Hit("s1", "Notes", "Orlan Teste lives in Varnelle. Varnelle was founded in 1432.", 0.9)
    outcome, warnings = ask(hits=(both, BRASK), reader=Reader(right=("1432", "s1")))
    assert (outcome.answer, outcome.cited, len(warnings)) == ("1432", ("s1",), 1)


def test_nothing_is_read_again_while_only_the_link_names_the_bridge():
    born = Hit("s1", "Notes", "Orlan Teste, born in 1873, lives in Varnelle.", 0.9)
    # Read again on the link alone, the core would answer the subject's own year.
    outcome, _ = ask(hits=(born, BRASK), reader=Reader(right=("1873", "s1")))
    assert (outcome.answer, outcome.exit) == (None, Exit.NOT_FOUND)


def test_a_warning_belongs_to_the_evaluation_that_read():
    class Tiring(Core):
        asked = 0

        def prob_enough(self, question, excerpts):
            self.asked += 1
            return 0.9 if self.asked == 1 else 0.1  # enough once, then never

    model = CoreNetModel(Tiring(), Reader())
    _, trace = run(HELD, model, lambda q: [LIVES, BRASK])
    evaluations = [s for s in trace if s["state"] == "evaluate"]
    warned = ["warning" in s for s in evaluations]
    assert warned[0] and not any(warned[1:]) and len(warned) > 1


def test_the_link_cited_is_the_source_tying_the_subject_to_the_bridge():
    # The bridge pointer may land where the bridge is said again, not on the link.
    for reader in (
        Reader(bridge=("Varnelle", "s2")),
        Reader(wrong=None, bridge=("Varnelle", "s2")),
    ):
        outcome, _ = ask(reader=reader)
        assert (outcome.answer, set(outcome.cited)) == ("1432", {"s1", "s2"})


def test_before_the_bridge_is_read_the_warning_says_it_is_searched():
    _, trace = run(HELD, CoreNetModel(Core(), Reader()), lambda q: [LIVES, BRASK])
    first = next(s for s in trace if s["state"] == "evaluate")
    assert first["warning"] == "the answer 1610 is not said about Varnelle: search Varnelle"


def test_the_link_is_not_read_again():
    born = Hit("s1", "Notes", "Orlan Teste, born in 1873, lives in Varnelle.", 0.9)

    class Narrow(Reader):
        def read(self, question, excerpts):
            if any("1873" in h.body for h in excerpts) and not any(
                "Brask" in h.body for h in excerpts
            ):
                return ("1873", "s1")  # the subject's own year, were the link read again
            return super().read(question, excerpts)

    outcome, _ = ask(hits=(born, FOUNDED, BRASK), reader=Narrow())
    assert outcome.answer == "1432"


def test_the_second_reading_is_judged_before_it_is_stated():
    people = Hit("s2", "Census", "Varnelle has 300 inhabitants.", 0.9)  # no founding year

    class Judge(Core):
        def prob_enough(self, question, excerpts):
            return 0.9 if any("Brask" in h.body for h in excerpts) else 0.1

    model = CoreNetModel(Judge(), Reader(right=("300", "s2")))
    outcome, _ = run(HELD, model, lambda q: [LIVES, people, BRASK])
    assert (outcome.answer, outcome.exit) == (None, Exit.NOT_FOUND)


def test_the_second_reading_is_judged_with_the_link_it_stands_on():
    class Judge(Core):
        """As the Evaluate core was taught: a chain is enough with its link."""

        def prob_enough(self, question, excerpts):
            return 0.9 if any("lives in" in h.body for h in excerpts) else 0.1

    model = CoreNetModel(Judge(), Reader())
    outcome, _ = run(HELD, model, lambda q: [LIVES, FOUNDED, BRASK])
    assert outcome.answer == "1432"


def test_the_second_reading_is_judged_without_what_misled_the_first():
    judged = []

    class Judge(Core):
        def prob_enough(self, question, excerpts):
            judged.append([h.body for h in excerpts])
            return 0.9

    run(HELD, CoreNetModel(Judge(), Reader()), lambda q: [LIVES, FOUNDED, BRASK])
    # The whole reading first, then the link and the bridge: Brask's year is gone.
    assert judged[:2] == [[LIVES.body, FOUNDED.body, BRASK.body], [LIVES.body, FOUNDED.body]]


MASON = Hit("s1", "Notes on Orlan Teste", "Orlan Teste is a mason. He lives in Varnelle.", 0.9)


def test_a_link_said_with_a_pronoun_ties_the_bridge_to_the_subject():
    outcome, warnings = ask(hits=(MASON, FOUNDED, BRASK))
    assert (outcome.answer, set(outcome.cited)) == ("1432", {"s1", "s2"})
    assert warnings == ["the answer 1610 is not said about Varnelle: read again about Varnelle"]


def test_what_a_pronoun_says_of_the_subject_is_not_said_of_the_bridge():
    born = Hit("s1", "Notes", "Orlan Teste is a mason. Varnelle is his home. He is 41.", 0.9)
    reader = Reader(wrong=None, right=("41", "s1"))
    outcome, _ = ask(hits=(born, FOUNDED), reader=reader)
    assert outcome.answer is None  # 41 is his age, in the link's own group


def test_a_pronoun_link_is_judged_from_the_sentence_naming_the_subject():
    judged = []

    class Judge(Core):
        def prob_enough(self, question, excerpts):
            judged.append([h.body for h in excerpts])
            return 0.9

    run(HELD, CoreNetModel(Judge(), Reader()), lambda q: [MASON, FOUNDED, BRASK])
    assert judged[1] == [MASON.body, FOUNDED.body]


def test_a_bridge_tied_by_name_keeps_what_a_pronoun_sentence_says_of_it():
    # "it is recorded" holds a pronoun: the bridge's own fact is no link to leave out.
    mixed = Hit(
        "s2", "Annals", "Orlan Teste is 41. Varnelle, it is said, is old. It dates to 1432.", 0.9
    )
    outcome, _ = ask(hits=(LIVES, mixed, BRASK))
    assert outcome.answer == "1432"


def test_core_bridge_stays_as_it_was_on_a_pronoun_link():
    model = CoreBridgeModel(Core(), Reader())
    assert model.next_name(HELD, [MASON, FOUNDED]) is None


class Distracted(Core):
    """Says not enough while Brask's sentence is among what it judges."""

    def prob_enough(self, question, excerpts):
        return 0.1 if any("Brask" in h.body for h in excerpts) else 0.9


def test_refused_on_everything_read_the_bridge_and_its_link_are_judged_alone():
    model = CoreNetModel(Distracted(), Reader())
    outcome, trace = run(HELD, model, lambda q: [LIVES, FOUNDED, BRASK])
    assert (outcome.answer, set(outcome.cited)) == ("1432", {"s1", "s2"})
    said = [s["warning"] for s in trace if s["state"] == "evaluate" and "warning" in s]
    assert said[-1].startswith("not enough on everything read, enough on Varnelle and its link")


def test_the_second_judgment_answers_nothing_said_of_the_subject_alone():
    # 41 is said of Orlan Teste: only the whole reading could let it through.
    aged = Hit("s1", "Notes", "Orlan Teste, 41, lives in Varnelle.", 0.9)
    reader = Reader(wrong=None, right=("41", "s1"))
    outcome, _ = run(HELD, CoreNetModel(Distracted(), reader), lambda q: [aged, FOUNDED, BRASK])
    assert (outcome.answer, outcome.exit) == (None, Exit.NOT_FOUND)


def test_an_answer_said_of_the_bridge_still_needs_the_second_judgment():
    class Never(Core):
        def prob_enough(self, question, excerpts):
            return 0.1

    # Read right at once, of the bridge: nothing but the judgment stands in the way.
    outcome, _ = run(HELD, CoreNetModel(Never(), Reader(wrong=None)), lambda q: [LIVES, FOUNDED])
    assert (outcome.answer, outcome.exit) == (None, Exit.NOT_FOUND)


def test_a_narrow_verdict_is_not_handed_to_the_weighing_of_sources():
    """Under Confront, two years read of two cities pass for a dispute; the
    whole reading refused, only the bridge's own year was judged enough."""
    weak = Hit("s2", "Annals of Varnelle", "Varnelle was founded in 1432.", 0.5)

    class Core:
        def prob_enough(self, question, excerpts):
            if len(excerpts) == 1:  # each annal, read alone, states a founding year
                return 0.9 if "founded" in excerpts[0].body else 0.1
            return 0.1 if any("Brask" in h.body for h in excerpts) else 0.9

    class Each(Reader):
        def read(self, question, excerpts):
            if len(excerpts) == 1:
                year = re.search(r"\d+", excerpts[0].body)
                return (year.group(), excerpts[0].source_id) if year else None
            return super().read(question, excerpts)

    model = ReadConfrontedNetModel(Core(), Each())
    outcome, _ = run(HELD, model, lambda q: [LIVES, weak, BRASK])
    assert (outcome.answer, set(outcome.cited)) == ("1432", {"s1", "s2"})


def test_a_comparison_is_left_to_core_bridge():
    class Options(Reader):
        whole = 0

        def read(self, question, excerpts):
            self.whole += question == COMPARE  # each option is read, never the bare question
            return ("1610", "s3") if question.endswith("Brask") else ("1432", "s2")

    reader = Options()
    outcome, warnings = ask(COMPARE, reader=reader)
    assert (outcome.answer, warnings, reader.whole) == ("Varnelle", [], 0)
