"""The rules read past an opener (worldgen's crate::openers: "Still,", "In
several accounts,"), as past a seen mention: it asserts nothing, so a
sentence opened by one states what it states without it (issue #141)."""

from docta_orchestrator.models.rule_evaluate import read_sentence
from docta_orchestrator.models.templates import OPENERS, TEMPLATE_WORDS


def test_an_opened_sentence_states_what_it_states_without_the_opener():
    plain = read_sentence("Orlan Teste resides in Varnelle.")
    assert plain
    for opener in OPENERS:
        assert read_sentence(f"{opener}Orlan Teste resides in Varnelle.") == plain, opener


def test_a_lowered_template_word_after_an_opener_reads_too():
    # worldgen lowers the word an opener now follows unless it is a name.
    plain = read_sentence("The founding of Varnelle dates back to 1432.")
    assert plain
    assert read_sentence("Still, the founding of Varnelle dates back to 1432.") == plain


def test_an_opener_alone_is_no_fact():
    assert read_sentence("Still, Varnelle lies by the river.") == []


def test_an_opener_opening_word_is_never_taken_for_a_name():
    for opener in OPENERS:
        first = opener.split(" ")[0].rstrip(",")
        assert first in TEMPLATE_WORDS, first
