"""Scaling a real-text number keeps its decimals, and refuses what is not a
number: a NaN or an infinity has no decimals to keep."""

from decimal import Decimal

import pytest
from docta_orchestrator.delex.numbers import scaled


def test_scaling_keeps_the_decimals_of_the_value():
    assert scaled(Decimal("1402.5"), 1.1) == Decimal("1542.8")
    assert scaled(Decimal("12"), 1.5) == Decimal("18")


@pytest.mark.parametrize("value", ["NaN", "Infinity", "-Infinity"])
def test_a_value_that_is_not_a_finite_number_is_refused(value):
    with pytest.raises(ValueError, match="finite"):
        scaled(Decimal(value), 1.1)
