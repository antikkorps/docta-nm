"""Exact arithmetic and date gaps: same input, same output.

Numbers come in as the text the loop copied (plain digits, an optional sign,
an optional decimal point) and are kept as fractions, so 0.1 + 0.2 is 0.3.
How a number is written in a language is the phrasing's business, not the
tool's.
"""

import re
from collections.abc import Callable
from datetime import date
from fractions import Fraction

from docta_orchestrator.tools.contract import Reading

# ASCII digits only: \d would also take digits of other scripts.
NUMBER = re.compile(r"-?[0-9]+(\.[0-9]+)?")
ISO_DATE = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")
DECIMALS = 12
# Far beyond any figure a text states, and short enough that no result can
# outgrow what Python agrees to write out.
LONGEST = 40

OPERATIONS: dict[str, Callable[[Fraction, Fraction], Fraction]] = {
    "add": lambda a, b: a + b,
    "subtract": lambda a, b: a - b,
    "multiply": lambda a, b: a * b,
    "divide": lambda a, b: a / b,
}


def compute(operation: str, left: str, right: str) -> Reading:
    if operation not in OPERATIONS:
        return Reading(tool="calc", error="unknown operation")
    if not (NUMBER.fullmatch(left) and NUMBER.fullmatch(right)):
        return Reading(tool="calc", error="not a number")
    if max(len(left), len(right)) > LONGEST:
        return Reading(tool="calc", error="number too long")
    a, b = Fraction(left), Fraction(right)
    if operation == "divide" and b == 0:
        return Reading(tool="calc", error="division by zero")
    # Only a quotient may never end; a sum or a product is written in full.
    places = DECIMALS if operation == "divide" else 2 * LONGEST
    result, exact = _decimal(OPERATIONS[operation](a, b), places)
    return Reading(tool="calc", values={"result": result, "exact": "yes" if exact else "no"})


def _decimal(value: Fraction, places: int) -> tuple[str, bool]:
    """The value written out, cut (not rounded) after `places` decimals."""
    whole, rest = divmod(abs(value.numerator), value.denominator)
    digits = []
    while rest and len(digits) < places:
        digit, rest = divmod(rest * 10, value.denominator)
        digits.append(str(digit))
    text = f"{whole}.{''.join(digits)}".rstrip("0").rstrip(".")
    # A value cut down to zero must not read "-0".
    sign = "-" if value < 0 and text != "0" else ""
    return sign + text, rest == 0


def date_gap(start: str, end: str) -> Reading:
    first, last = _date(start), _date(end)
    if first is None or last is None:
        return Reading(tool="date_gap", error="not a date")
    return Reading(
        tool="date_gap",
        values={"days": str((last - first).days), "whole_years": str(_whole_years(first, last))},
    )


def _date(text: str) -> date | None:
    if not ISO_DATE.fullmatch(text):
        return None
    try:
        return date.fromisoformat(text)
    except ValueError:
        return None


def _whole_years(first: date, last: date) -> int:
    if last < first:
        return -_whole_years(last, first)
    # A year is whole once the same month and day come round again.
    return last.year - first.year - ((last.month, last.day) < (first.month, first.day))
