"""The century pattern: what it keeps, and that it keeps it in linear time."""

import subprocess
import sys

import pytest
from docta_orchestrator.delex import numbers


@pytest.mark.parametrize(
    "after",
    [
        "th century",
        "th and 15th centuries",
        "th to 16th century",
        "th, or 15th centuries",
        "th-15th centuries",
        "th, 15th, 16th centuries",
        "th – 5th Century",
    ],
)
def test_lists_and_ranges_of_centuries_match(after):
    assert numbers.CENTURY.match(after)


@pytest.mark.parametrize("after", ["th highest peak", "th and 15th peaks", "th of July"])
def test_ordinals_that_are_not_centuries_do_not_match(after):
    assert not numbers.CENTURY.match(after)


def test_no_backtracking_blow_up_on_separators():
    # CodeQL's case: separators the two runs around an optional word could
    # share, many times over. In a child process so a blow-up cannot hang the suite.
    code = (
        "from docta_orchestrator.delex import numbers\n"
        "numbers.CENTURY.match('st' + '\\t\\t9nd' * 40 + 'x')\n"
    )
    subprocess.run([sys.executable, "-c", code], check=True, timeout=10)
