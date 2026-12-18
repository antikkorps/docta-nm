"""The calculation tools: exact results, no value outside their domain."""

import pytest
from docta_orchestrator.tools.calc import compute, date_gap


@pytest.mark.parametrize(
    ("operation", "left", "right", "result"),
    [
        ("add", "1905", "83", "1988"),
        ("subtract", "1902", "1727", "175"),
        ("subtract", "1727", "1902", "-175"),
        ("multiply", "12", "0.5", "6"),
        ("divide", "22737", "3", "7579"),
        ("add", "0.1", "0.2", "0.3"),
        ("multiply", "123456789123456789", "1000000007", "123456789987654312864197523"),
        ("divide", "1", "8", "0.125"),
        ("subtract", "-3", "-3", "0"),
    ],
)
def test_the_four_operations_are_exact(operation, left, right, result):
    reading = compute(operation, left, right)
    assert reading.error is None
    assert reading.values == {"result": result, "exact": "yes"}


def test_a_quotient_that_never_ends_is_cut_and_says_so():
    assert compute("divide", "1", "3").values == {"result": "0.333333333333", "exact": "no"}
    assert compute("divide", "-2", "3").values == {"result": "-0.666666666666", "exact": "no"}


def test_dividing_by_zero_gives_no_value():
    reading = compute("divide", "5", "0")
    assert (reading.values, reading.error) == ({}, "division by zero")


@pytest.mark.parametrize(
    "bad", ["", "twelve", "1,5", "1e3", "0x10", "١٢", " 12", "1.", "--1", "nan", "inf"]
)
def test_what_is_not_a_plain_number_gives_no_value(bad):
    for reading in (compute("add", bad, "1"), compute("add", "1", bad)):
        assert (reading.values, reading.error) == ({}, "not a number")


def test_an_operation_outside_the_list_gives_no_value():
    reading = compute("power", "2", "10")
    assert (reading.values, reading.error) == ({}, "unknown operation")


def test_the_same_call_gives_the_same_reading():
    assert compute("divide", "10", "4") == compute("divide", "10", "4")
    assert compute("divide", "10", "4").tool == "calc"


@pytest.mark.parametrize(
    ("start", "end", "days", "years"),
    [
        ("1727-03-31", "1902-03-31", "63917", "175"),
        ("1727-03-31", "1902-03-30", "63916", "174"),
        ("2024-02-29", "2025-02-28", "365", "0"),
        ("2024-02-29", "2025-03-01", "366", "1"),
        ("2026-12-18", "2026-12-18", "0", "0"),
        ("2026-12-18", "2026-12-17", "-1", "0"),
        ("1902-03-31", "1727-03-31", "-63917", "-175"),
    ],
)
def test_a_gap_between_two_dates_in_days_and_whole_years(start, end, days, years):
    reading = date_gap(start, end)
    assert reading.error is None
    assert reading.values == {"days": days, "whole_years": years}
    assert reading.tool == "date_gap"


@pytest.mark.parametrize(
    "bad",
    ["", "1902", "31/03/1902", "1902-02-30", "1902-3-31", "tomorrow", "19020331", "1902-W13-1"],
)
def test_what_is_not_a_date_gives_no_value(bad):
    for reading in (date_gap(bad, "1902-03-31"), date_gap("1902-03-31", bad)):
        assert (reading.values, reading.error) == ({}, "not a date")
