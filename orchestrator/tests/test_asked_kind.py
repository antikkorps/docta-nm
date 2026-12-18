"""Whether a question asks a name or a number, on every wording train sees.

"which" and "who" alone told the two apart while every name question held
one; "Where does {s} live?" and "Which year saw the birth of {s}?" do not
follow that.
"""

import pytest
from docta_orchestrator.models.keyword import asked_kind
from docta_orchestrator.models.templates import ASKED, CHAIN_LINKS, MORE_QUESTIONS, QUESTIONS

NAMES = {"lives_in", "based_in", "member_of"}
# A subject, and every way a chain names its first hop: the link's own words
# ("the city where ...", "the guild which ...") must not change the kind.
SUBJECTS = ["Kel Dorn"] + [t.format(s="Kel Dorn") for ts in CHAIN_LINKS.values() for t in ts]
CASES = [(pred, t) for pred, ts in ASKED.items() for t in ts]


@pytest.mark.parametrize(("pred", "template"), CASES)
def test_every_seen_wording_asks_its_predicates_kind(pred, template):
    want = "name" if pred in NAMES else "number"
    for subject in SUBJECTS:
        question = template.format(s=subject)
        assert asked_kind(question) == want, question


def test_the_added_wordings_stay_out_of_the_list_the_question_builders_draw_from():
    # realtext and delex draw a question from QUESTIONS: a wording the loop
    # of record does not train on must not reach their "seen" questions.
    assert set(MORE_QUESTIONS) == set(QUESTIONS)
    for pred, added in MORE_QUESTIONS.items():
        assert len(added) == 3
        assert not set(added) & set(QUESTIONS[pred])
        assert ASKED[pred] == QUESTIONS[pred] + added


@pytest.mark.parametrize(
    ("question", "kind"),
    [
        ("Which was founded earlier, Varna or Brask?", "name"),
        ("Varna or Brask: which has the larger population?", "name"),
        ("Tell me who was born earlier: Kel Dorn or Ana Vell?", "name"),
        ("At what elevation does Varna lie, in metres?", "number"),
        ("Is Varna old?", "number"),
    ],
)
def test_comparisons_and_unknown_wordings_read_as_before(question, kind):
    assert asked_kind(question) == kind
