"""A twin is said as its original was (docs/design-question-grammar.md):
drawn among the bare clauses train asks, then given the original's lead and
close. Drawn among the templates as train says them, nearly every twin would
be said in a form where half the questions are."""

from docta_train.read_twins import index
from test_read_twins import RECORDS, S_SAME, example, hit, retrieve, twins_of

FORMED = [
    retrieve("t4", "I wonder: how many people live in {s}?", "Brask", "900", "f2"),
    retrieve("t5", "How many people live in {s}, please?", "Brask", "900", "f2"),
    retrieve("t6", "Question: {s} has how many people, kindly?", "Brask", "900", "f2"),
]


def twin_of(question: str) -> str:
    e = example(question, "1432", ("s1",), [hit(S_SAME)])
    [twin] = twins_of(e, RECORDS + FORMED[:2])
    return twin.question


def test_the_clauses_a_twin_draws_from_are_bare():
    assert index(RECORDS + FORMED).templates["population"] == [
        "How many people live in {s}?",
        "{s} has how many people?",
    ]


def test_a_twin_of_a_bare_question_is_bare():
    assert twin_of("In what year was Varnelle founded?") == "How many people live in Varnelle?"


def test_a_twin_takes_its_original_s_lead_and_close():
    assert (
        twin_of("My question: in what year was Varnelle founded?")
        == "My question: how many people live in Varnelle?"
    )
    assert (
        twin_of("In what year was Varnelle founded, I wonder?")
        == "How many people live in Varnelle, I wonder?"
    )
    assert (
        twin_of("Answer me: in what year was Varnelle founded, your guess?")
        == "Answer me: how many people live in Varnelle, your guess?"
    )


def test_the_form_is_said_around_the_template_before_the_name_goes_in():
    e = example("Question: in what year was Varnelle founded?", "1432", ("s1",), [hit(S_SAME)])
    [twin] = twins_of(e, [r for r in RECORDS if r.get("question_id") != "t1"] + FORMED[2:])
    assert twin.question == "Question: Varnelle has how many people?"


def test_a_held_form_is_not_passed_on():
    said = "In what year was Varnelle founded, I am curious?"
    assert twin_of(said) == "How many people live in Varnelle?"


def test_a_comparison_s_twin_takes_the_form_held_before_the_option():
    said = "Tell me which was founded earlier: Varnelle or Brask, please? Varnelle"
    assert twin_of(said) == "How many people live in Varnelle, please?"
