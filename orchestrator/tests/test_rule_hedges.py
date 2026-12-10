"""The rules read past a hedge (worldgen's crate::hedges: "about", "roughly")
to the number it stands before: a near value still states the fact (issue
#142), so a hedged sentence states what it states without the hedge."""

from docta_orchestrator.models.rule_evaluate import read_sentence
from docta_orchestrator.models.templates import HEDGES, TEMPLATE_WORDS


def test_a_hedged_sentence_states_what_it_states_without_the_hedge():
    plain = read_sentence("Varnelle was founded in 1432.")
    assert plain
    for hedge in HEDGES:
        assert read_sentence(f"Varnelle was founded in {hedge}1432.") == plain, hedge


def test_a_hedge_opening_a_sentence_reads_too():
    # A seen template opens on the value ("{o} is the year {s} was founded.").
    plain = read_sentence("1432 is the year Varnelle was founded.")
    assert plain
    assert read_sentence("About 1432 is the year Varnelle was founded.") == plain


def test_a_hedge_word_is_never_taken_for_a_name():
    for hedge in HEDGES:
        word = hedge.strip()
        assert word.capitalize() in TEMPLATE_WORDS, word


def test_a_hedge_away_from_a_number_is_no_fact():
    assert read_sentence("Varnelle lies about the river.") == []
