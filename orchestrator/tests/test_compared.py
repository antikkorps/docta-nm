"""Every wording of a comparison train may see is known as one by the rules.

The loop and the builder of Evaluate's examples tell a comparison by
`compared`: a wording it misses is answered as a one-hop question, and dug.
"""

import pytest
from docta_orchestrator.models.keyword import capitalised_words, compared
from docta_orchestrator.models.rule_evaluate import needs
from docta_orchestrator.models.templates import COMPARED, COMPARISON_WORDINGS, MORE_COMPARISONS

PAIRS = [("Varnelle", "Brask"), ("Orlan Teste", "Mira Vosk"), ("Varnelle", "Mira Vosk")]
CASES = [(pred, t) for pred, ts in COMPARED.items() for t in ts]


def test_the_added_wordings_are_among_the_cases():
    assert set(MORE_COMPARISONS) == set(COMPARISON_WORDINGS)
    assert all(len(ts) == 3 for ts in MORE_COMPARISONS.values())
    assert len(CASES) == 6 * len(COMPARISON_WORDINGS)


def test_the_added_wordings_stay_out_of_the_list_the_question_builders_draw_from():
    for pred, seen in COMPARISON_WORDINGS.items():
        assert len(seen) == 3
        assert not set(seen) & set(MORE_COMPARISONS[pred])


@pytest.mark.parametrize(("pred", "template"), CASES)
@pytest.mark.parametrize(("a", "b"), PAIRS)
def test_every_wording_is_a_comparison_of_its_two_names(pred, template, a, b):
    question = template.format(s=a, o=b)
    assert compared(question) == (a, b)
    assert capitalised_words(question) == f"{a} {b}".split()
    assert needs(question) == [(a, (pred,)), (b, (pred,))]
