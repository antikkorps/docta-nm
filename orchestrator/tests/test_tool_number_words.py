"""The number-word tool: a pointed word to its value and back, from the
language's table and nothing else."""

import pytest
from docta_orchestrator.tools.number_table import TABLES, load_table, table_for
from docta_orchestrator.tools.number_words import read_number, write_number

EN, FR = table_for("en"), table_for("fr")


def read(words, table=EN):
    reading = read_number(words, table)
    assert reading.tool == "number_words"
    return (int(reading.values["value"]), reading.values["kind"]) if reading.values else None


@pytest.mark.parametrize(
    ("words", "value"),
    [("six", 6), ("zero", 0), ("forty", 40), ("twenty-one", 21), ("twenty one", 21),
     ("Twenty-One", 21), (" six ", 6), ("ninety-nine", 99)],
)  # fmt: skip
def test_reads_a_cardinal_whatever_its_case_and_hyphen(words, value):
    assert read(words) == (value, "cardinal")


@pytest.mark.parametrize(
    ("words", "value"),
    [("third", 3), ("first", 1), ("twelfth", 12), ("twentieth", 20), ("twenty-first", 21)],
)
def test_reads_an_ordinal_as_a_rank(words, value):
    assert read(words) == (value, "ordinal")


@pytest.mark.parametrize(
    ("words", "value"),
    [("one hundred", 100), ("one hundred and five", 105), ("one hundred five", 105),
     ("nine hundred and ninety-nine", 999), ("two thousand three hundred", 2300),
     ("one thousand and one", 1001), ("three million", 3_000_000),
     ("two hundred thousand", 200_000),
     ("one million two hundred thousand three hundred and four", 1_200_304)],
)  # fmt: skip
def test_reads_a_number_made_with_multipliers(words, value):
    assert read(words) == (value, "cardinal")


@pytest.mark.parametrize(
    "words",
    ["", "weeks", "six weeks", "one two", "twenty thirty", "twenty-eleven", "hundred",
     "one hundred zero", "zero hundred", "one hundred hundred", "eleven hundred",
     "one hundred and", "and five", "one thousand thousand", "two hundred one hundred",
     "two-thirds", "one hundred and first", "6", "sixx", "ten hundred",
     "one thousand million", "one hundred and and five"],
)  # fmt: skip
def test_what_is_no_number_of_the_table_gives_no_value(words):
    reading = read_number(words, EN)
    assert (dict(reading.values), reading.error) == ({}, "not a number word")


@pytest.mark.parametrize(
    ("words", "number"),
    [("soixante et onze", (71, "cardinal")), ("soixante-et-onze", (71, "cardinal")),
     ("quatre-vingts", (80, "cardinal")), ("quatre-vingt-dix-sept", (97, "cardinal")),
     ("cent", (100, "cardinal")), ("deux cents", (200, "cardinal")),
     ("deux cent un", (201, "cardinal")), ("mille", (1000, "cardinal")),
     ("mille neuf cent quatre-vingt-dix", (1990, "cardinal")),
     ("trois mille", (3000, "cardinal")), ("un million", (1_000_000, "cardinal")),
     ("deux millions cent", (2_000_100, "cardinal")),
     ("troisième", (3, "ordinal")), ("première", (1, "ordinal")), ("second", (2, "ordinal")),
     ("quatre-vingtième", (80, "ordinal")), ("quatre-vingt mille", (80_000, "cardinal")),
     ("une", (1, "cardinal")), ("vingt et une", (21, "cardinal")),
     ("quatre-vingt-une", (81, "cardinal")), ("trois cents", (300, "cardinal"))],
)  # fmt: skip
def test_the_same_code_reads_french_from_its_table(words, number):
    assert read(words, FR) == number


@pytest.mark.parametrize(
    "words",
    [
        "un cent",
        "un mille",
        "million",
        "cent et un",
        "zéro cent",
        "six cent cents",
        "cents",
        "cents un",
    ],
)
def test_french_says_a_hundred_without_its_one_and_a_million_with_it(words):
    assert read(words, FR) is None


def test_a_table_changed_changes_the_value_with_no_other_change(tmp_path):
    # The conversion is the table's, held nowhere else: the counterfactual
    # guard against a value learnt by heart.
    text = (TABLES / "en.txt").read_text(encoding="utf-8")
    text = text.replace("cardinal 6 six\n", "cardinal 6 half-dozen\n")
    text = text.replace("cardinal 7 seven\n", "cardinal 7 six\n")
    (tmp_path / "en.txt").write_text(text, encoding="utf-8")
    edited = load_table(tmp_path / "en.txt")
    assert (read("six", edited), read("six")) == ((7, "cardinal"), (6, "cardinal"))
    assert read("half dozen", edited) == (6, "cardinal")
    assert read("seven", edited) is None


def written(value, kind, table=EN):
    reading = write_number(str(value), kind, table)
    return reading.values.get("words", reading.error)


def test_writes_the_first_form_the_table_gives():
    assert [written(6, "cardinal"), written(21, "cardinal"), written(3, "ordinal")] == [
        "six", "twenty-one", "third"]  # fmt: skip
    french = [written(v, k, FR) for v, k in ((80, "cardinal"), (1, "ordinal"), (71, "cardinal"))]
    assert french == ["quatre-vingts", "premier", "soixante et onze"]


def test_says_what_it_has_no_word_for():
    assert written(100, "cardinal") == "no word for this value"
    assert written(0, "ordinal") == "no word for this value"
    assert written("six", "cardinal") == "not a number"
    assert written(-3, "cardinal") == "not a number"
    assert written(6, "fraction") == "unknown kind"


@pytest.mark.parametrize("table", [EN, FR])
@pytest.mark.parametrize("kind", ["cardinal", "ordinal"])
def test_what_it_writes_it_reads_back(table, kind):
    for value in range(1 if kind == "ordinal" else 0, 100):
        assert read(written(value, kind, table), table) == (value, kind)


@pytest.mark.parametrize(
    "words", ["twenty\u2010one", "twenty\u2011one", "Twenty\u00a0one", "twenty\tone"]
)
def test_a_hyphen_of_another_script_or_a_space_of_another_kind_reads_the_same(words):
    assert read(words) == (21, "cardinal")


def test_an_accent_written_in_two_characters_reads_the_same():
    assert read("ze\u0301ro", FR) == (0, "cardinal")
    assert read("troisie\u0300me", FR) == (3, "ordinal")


def test_a_value_too_long_to_be_a_number_is_refused_not_raised():
    assert written("9" * 5000, "cardinal") == "not a number"


def test_what_french_writes_above_a_hundred_reads_as_the_sum_of_its_parts():
    for count in range(2, 10):
        for rest in range(1, 100):
            words = f"{written(count, 'cardinal', FR)} cent {written(rest, 'cardinal', FR)}"
            assert read(words, FR) == (count * 100 + rest, "cardinal")
