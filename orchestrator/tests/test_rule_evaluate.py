"""RuleEvaluateModel: a hand-written Evaluate that knows only the seen templates,
the honest floor a trained Evaluate core has to beat."""

from docta_orchestrator.loop import run
from docta_orchestrator.models.rule_evaluate import (
    RuleEvaluateModel,
    needs,
    read_sentence,
    resolved,
    statements,
)
from docta_orchestrator.search import Hit
from docta_orchestrator.states import Exit

HITS = [
    Hit("s1", "Register of Orlan Teste", "Orlan Teste resides in Varnelle.", 0.9),
    Hit("s2", "Annals of Varnelle", "The founding of Varnelle dates back to 1432.", 0.9),
    Hit("s3", "Notes on Brask", "Brask was founded in 1610. Brask has 300 members.", 0.8),
    Hit("s4", "Notes on Kel Dorn", "Kel Dorn stands 181 cm tall.", 0.8),
]


def ask(question, hits=HITS):
    return run(question, RuleEvaluateModel(), lambda q: hits)[0]


def test_reads_the_facts_a_seen_sentence_states():
    assert read_sentence("Orlan Teste resides in Varnelle.") == [
        ("Orlan Teste", "lives_in", "Varnelle")
    ]
    assert read_sentence("Kel Dorn stands 181 cm tall.") == [("Kel Dorn", "height", "181")]
    assert read_sentence("Varnelle lies by the river.") == []


def test_turns_each_question_shape_into_the_facts_it_needs():
    assert needs("In what year was Brask founded?") == [("Brask", ("founded_in",))]
    assert needs("In what year was the city where Orlan Teste lives founded?") == [
        ("Orlan Teste", ("lives_in", "founded_in"))
    ]
    assert needs("Who is taller, Kel Dorn or Orlan Teste?") == [
        ("Kel Dorn", ("height",)),
        ("Orlan Teste", ("height",)),
    ]
    assert needs("What year was Brask founded in?") is None  # held-out: unknown to the rule


def test_enough_only_when_every_needed_fact_was_read():
    assert ask("In what year was Brask founded?").answer == "1610"
    # Keyword cannot read a chain's answer, so the loop still abstains on it
    # (as for the trained core): check the rule's own judgement directly.
    (chain,) = needs("In what year was the city where Orlan Teste lives founded?")
    assert resolved(chain, statements(tuple(HITS)))
    assert not resolved(chain, statements(tuple(HITS[:1])))


def test_abstains_where_keyword_would_answer_from_the_wrong_fact():
    # Keyword reads "300" next to Brask; the rule knows no population was read.
    assert ask("What is the population of Brask?").exit == Exit.NOT_FOUND


def test_comparison_needs_both_sides():
    assert ask("Who is taller, Kel Dorn or Orlan Teste?").exit == Exit.NOT_FOUND
    taller = Hit("s5", "Notes on Orlan Teste", "Orlan Teste is 175 centimetres tall.", 0.8)
    both = ask("Who is taller, Kel Dorn or Orlan Teste?", [*HITS, taller])
    assert (both.answer, both.exit) == ("Kel Dorn", None)


def test_every_seen_comparison_wording_needs_both_sides():
    taller = Hit("s5", "Notes on Orlan Teste", "Orlan Teste is 175 centimetres tall.", 0.8)
    for q in (
        "Kel Dorn or Orlan Teste: who is taller?",
        "Tell me who is taller: Kel Dorn or Orlan Teste?",
    ):
        assert ask(q).exit == Exit.NOT_FOUND
        assert ask(q, [*HITS, taller]).answer == "Kel Dorn"


def test_unknown_phrasing_falls_back_to_keyword():
    assert ask("How tall is Kel Dorn?").answer == "181"


def test_a_pronoun_reads_as_the_subject_of_the_sentence_before():
    from docta_orchestrator.models.rule_evaluate import read_body

    body = "Kel Dorn lives in Brask. She was born in 1950."
    assert read_body(body) == [
        [("Kel Dorn", "lives_in", "Brask")],
        [("Kel Dorn", "born_in", "1950")],
    ]


def test_a_pronoun_with_no_readable_sentence_before_states_nothing():
    from docta_orchestrator.models.rule_evaluate import read_body

    assert read_body("She was born in 1950.") == [[]]


def test_a_mention_is_read_past_never_as_the_subject():
    # A seen mention names another entity next to the subject or the bridge
    # and states nothing about it.
    assert read_sentence("Varnelle, not to be confused with Brask, was founded in 1432.") == [
        ("Varnelle", "founded_in", "1432")
    ]
    before = "The one the gazetteers, beside Brask, call Varnelle was founded in 1432."
    assert read_sentence(before) == [("Varnelle", "founded_in", "1432")]
    link = "Orlan Teste resides in the one the indexes, next to Kel Dorn, name Varnelle."
    assert read_sentence(link) == [("Orlan Teste", "lives_in", "Varnelle")]


def test_a_mention_before_an_aside_keeps_the_asides_comma():
    sentence = "Varnelle, often confused with Brask, it is recorded, was founded in 1432."
    assert read_sentence(sentence) == [("Varnelle", "founded_in", "1432")]


def test_a_held_out_mention_wording_is_not_read():
    # The rule knows only what a core trained on train sees.
    assert read_sentence("Varnelle, seldom told apart from Brask, was founded in 1432.") == []


def test_a_shared_frame_is_read_by_its_carrier_noun():
    # Shared frames (docs/design-sentence-structures.md): one structure for
    # several predicates, the noun tells which fact the sentence states.
    assert read_sentence("For Varnelle, the founding year is 1432.") == [
        ("Varnelle", "founded_in", "1432")
    ]
    assert read_sentence("For Varnelle, the headcount is 5210.") == [
        ("Varnelle", "population", "5210")
    ]
    assert read_sentence("Records put the height of Kel Dorn at 181 centimetres.") == [
        ("Kel Dorn", "height", "181")
    ]


def test_rule_evaluate_reads_every_seen_link_wording():
    from docta_orchestrator.models.rule_evaluate import chain
    from docta_orchestrator.models.templates import CHAIN_LINKS

    for link, wordings in CHAIN_LINKS.items():
        for w in wordings:
            assert chain(w.replace("{s}", "Orlan Teste"), "founded_in") == (
                "Orlan Teste",
                (link, "founded_in"),
            ), w


def test_a_seen_date_is_read_as_its_year():
    # Month and day are decor: the fact is the year (worldgen's crate::dates).
    plain = read_sentence("Varnelle was founded in 1432.")
    assert plain
    for date in (
        "on March 29, 1432",
        "on 29 March 1432",
        "in March 1432",
        "on March 29th, 1432",
        "on the 1st of March 1432",
    ):
        assert read_sentence(f"Varnelle was founded {date}.") == plain, date
    since = read_sentence("Varnelle has existed since 1432.")
    assert since and read_sentence("Varnelle has existed since 2 May 1432.") == since


def test_a_held_out_date_form_is_not_read():
    for date in (
        "in March of 1432",
        "on 29th March 1432",
        "on 29 March, 1432",
        "on March the 29th, 1432",
    ):
        assert read_sentence(f"Varnelle was founded {date}.") == [], date


def test_a_month_or_the_word_before_a_date_is_never_a_name():
    from docta_orchestrator.models.templates import TEMPLATE_WORDS

    assert {"March", "May", "December", "On"} <= TEMPLATE_WORDS


def test_a_seen_date_is_read_whatever_follows_the_year():
    # An aside, a joiner or a frame's tail sets a comma right after the year.
    plain = read_sentence("Varnelle was founded in 1432, the records say.")
    assert plain
    for date in (
        "on March 29, 1432",
        "on 29 March 1432",
        "in March 1432",
        "on the 1st of March 1432",
    ):
        assert read_sentence(f"Varnelle was founded {date}, the records say.") == plain, date


def test_the_keyword_model_reads_the_year_of_a_seen_date_not_its_day():
    from docta_orchestrator.models.keyword import _pick

    for date in ("on December 9, 1966", "on 9 December 1966", "on December 9th, 1966"):
        assert _pick(f"Orlan Teste was born {date}.", "number", set()) == "1966", date
