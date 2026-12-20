"""Whether a question asks a name or a number, on every wording train sees.

"which" and "who" alone told the two apart while every name question held
one; "Where does {s} live?" and "Which year saw the birth of {s}?" do not
follow that.
"""

import pytest
from docta_orchestrator.models.keyword import asked_kind
from docta_orchestrator.models.templates import (
    _SEEN,
    ASKED,
    CHAIN_LINKS,
    COMPARISON_WORDINGS,
    MORE_QUESTIONS,
    QUESTIONS,
)

DATE_PART_QUESTIONS = _SEEN["date_part_questions"]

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
        # Three each as before any added wording: the builders' draws stay put.
        assert len(QUESTIONS[pred]) == 3
        assert len(added) >= 3
        assert not set(added) & set(QUESTIONS[pred])
        assert ASKED[pred] == QUESTIONS[pred] + added
    assert "What is the home city of {s}?" in MORE_QUESTIONS["lives_in"]
    assert "Where does {s} live?" in MORE_QUESTIONS["lives_in"]


@pytest.mark.parametrize(
    ("question", "kind"),
    [
        ("Which was founded earlier, Varna or Brask?", "name"),
        ("Varna or Brask: which has the larger population?", "name"),
        ("Tell me who was born earlier: Kel Dorn or Ana Vell?", "name"),
        ("At what elevation does Varna lie, in metres?", "number"),
        ("Is Varna old?", "number"),
        # Wordings the rules never saw read as they did before the fix.
        ("What is the guild of Kel Dorn?", "number"),
        ("Which city is Kel Dorn based in?", "name"),
        ("What year was Varna founded in?", "number"),
        ("What population does Varna have?", "number"),
    ],
)
def test_comparisons_and_unknown_wordings_read_as_before(question, kind):
    assert asked_kind(question) == kind


def test_every_seen_comparison_asks_a_name():
    # The seen three: the kind is only asked of a question `compared` does
    # not know for a comparison, so an added wording without "which" or
    # "who" (test_compared.py) is never asked its kind.
    for wordings in COMPARISON_WORDINGS.values():
        for t in wordings:
            for subject in SUBJECTS:
                assert asked_kind(t.format(s=subject, o="Brask")) == "name", t


def test_a_day_or_month_question_asks_a_number():
    for t in DATE_PART_QUESTIONS:
        for subject in SUBJECTS:
            assert asked_kind(t.format(s=subject)) == "number", t
