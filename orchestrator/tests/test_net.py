"""The net's checks: sentences about a name, and whether an answer is in them."""

from docta_orchestrator.loop import run
from docta_orchestrator.models import KeywordModel
from docta_orchestrator.models.net import groups, holds, naming
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Verdict

BODY = "Varnelle is old. In the archives, it has 300 inhabitants. Brask was founded in 1610."
HIT = Hit("s1", "Annals", BODY, 0.9)
OTHER = Hit("s2", "Notes", "Orlan Teste is tall.", 0.9)


def test_a_sentence_naming_no_one_stays_with_the_one_before():
    assert groups(BODY) == [
        "Varnelle is old. In the archives, it has 300 inhabitants.",
        "Brask was founded in 1610.",
    ]


def test_a_sentence_that_names_its_own_subject_stands_alone():
    # "it" and "its" are there, but each sentence says whom it is about.
    body = "Varnelle has 300 inhabitants. Few would dispute it: Brask keeps its seat in Kelm."
    assert len(groups(body)) == 2


def test_only_the_sentences_naming_a_word_are_kept_under_their_source():
    kept = naming([HIT, OTHER], {"Varnelle"})
    assert [(h.source_id, h.body) for h in kept] == [
        ("s1", "Varnelle is old. In the archives, it has 300 inhabitants.")
    ]
    assert naming([HIT, OTHER], {"Zed"}) == []


def test_a_name_is_matched_by_any_of_its_words():
    assert [h.source_id for h in naming([HIT, OTHER], {"Teste", "Nobody"})] == ["s2"]


def test_an_answer_holds_where_it_is_said_in_its_own_source():
    kept = naming([HIT, OTHER], {"Varnelle"})
    assert holds(kept, ("300", "s1"))
    assert not holds(kept, ("1610", "s1"))  # said of Brask
    assert not holds(kept, ("300", "s2"))  # another source
    assert not holds(kept, ("30", "s1"))  # a whole word, not a part of one


class Warned(KeywordModel):
    def __init__(self, warning):
        self.warning = warning

    def evaluate(self, framing, evidence):
        return Verdict(True, warning=self.warning)


def evaluations(warning):
    hit = Hit("s2", "Annals of Varnelle", "Varnelle was founded in 1432.", 0.9)
    _, trace = run("In what year was Varnelle founded?", Warned(warning), lambda q: [hit])
    return [step for step in trace if step["state"] == "evaluate"]


def test_a_warning_is_written_in_the_trace():
    assert evaluations("the answer is not said about Varnelle")[0]["warning"] == (
        "the answer is not said about Varnelle"
    )


def test_no_warning_leaves_the_trace_as_it_was():
    assert "warning" not in evaluations(None)[0]


def test_sentences_naming_a_word_to_leave_out_are_dropped():
    hit = Hit("s1", "Notes", "Orlan Teste lives in Varnelle. Varnelle was founded in 1432.", 0.9)
    kept = naming([hit], {"Varnelle"}, without=frozenset({"Orlan", "Teste"}))
    assert [h.body for h in kept] == ["Varnelle was founded in 1432."]
