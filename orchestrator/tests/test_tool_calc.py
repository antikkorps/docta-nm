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


def test_only_a_quotient_is_ever_cut():
    assert compute("multiply", "0.0000001", "0.0000001").values == {
        "result": "0.00000000000001",
        "exact": "yes",
    }
    assert compute("add", "0.0000000000001", "0").values == {
        "result": "0.0000000000001",
        "exact": "yes",
    }
    assert compute("divide", "1", "1048576").values == {"result": "0.000000953674", "exact": "no"}


def test_a_quotient_cut_down_to_zero_has_no_sign():
    assert compute("divide", "-1", "10000000000000").values == {"result": "0", "exact": "no"}


@pytest.mark.parametrize(
    ("left", "result"), [("-0", "1"), ("-0.0", "1"), ("00012", "13"), ("0.50", "1.5")]
)
def test_odd_but_plain_spellings_of_a_number(left, result):
    assert compute("add", left, "1").values["result"] == result


def test_a_trailing_newline_is_not_part_of_a_number_or_a_date():
    assert compute("add", "12\n", "1").error == "not a number"
    assert date_gap("1902-03-31\n", "1902-03-31").error == "not a date"


@pytest.mark.parametrize("long", ["1" * 41, "0." + "1" * 39, "9" * 5000])
def test_a_number_too_long_gives_no_value_instead_of_failing(long):
    for reading in (compute("multiply", long, "9"), compute("multiply", "9", long)):
        assert (reading.values, reading.error) == ({}, "number too long")


def test_the_longest_numbers_still_multiply_exactly():
    reading = compute("multiply", "9" * 40, "9" * 40)
    assert reading.values == {"result": "9" * 39 + "8" + "0" * 39 + "1", "exact": "yes"}


def test_the_smallest_numbers_still_multiply_exactly():
    tiny = "0." + "0" * 37 + "1"
    assert compute("multiply", tiny, tiny).values == {
        "result": "0." + "0" * 75 + "1",
        "exact": "yes",
    }


def test_a_gap_backwards_from_a_29th_of_february():
    assert date_gap("2024-02-29", "2023-02-28").values == {"days": "-366", "whole_years": "-1"}
    assert date_gap("2025-02-28", "2024-02-29").values == {"days": "-365", "whole_years": "0"}
