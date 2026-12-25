"""A number table is read whole or refused: one half understood would
convert wrongly in silence."""

import pytest
from docta_orchestrator.tools.number_table import TABLES, load_table, table_for

ENGLISH = (TABLES / "en.txt").read_text(encoding="utf-8")


def refused(tmp_path, text):
    (tmp_path / "xx.txt").write_text(text, encoding="utf-8")
    with pytest.raises(ValueError) as error:
        load_table(tmp_path / "xx.txt")
    return str(error.value)


@pytest.mark.parametrize(
    "line", ["cardinal six 6", "fraction 2 half", "cardinal 6", "times ten 10", "cardinal ６ six"]
)
def test_a_line_that_is_no_entry_is_named_with_its_place(tmp_path, line):
    assert refused(tmp_path, f"# a comment\n\n{line}\n") == f"xx.txt:3: not an entry: {line!r}"


def test_words_saying_two_numbers_are_refused(tmp_path):
    said = refused(tmp_path, ENGLISH + "cardinal 7 Twenty-One\n")
    assert said == "xx.txt: 'Twenty-One' says two numbers"
    assert "'second' says two numbers" in refused(tmp_path, ENGLISH + "cardinal 2 second\n")


def test_a_number_below_a_hundred_left_out_is_named(tmp_path):
    assert refused(tmp_path, ENGLISH.replace("cardinal 42 forty-two\n", "")) == (
        "xx.txt: no cardinal for 42"
    )
    assert refused(tmp_path, ENGLISH.replace("ordinal 1 first\n", "")) == (
        "xx.txt: no ordinal for 1"
    )


@pytest.mark.parametrize("line", ["times 12 twelve", "filler one", "times 144 great gross"])
def test_a_multiplier_or_a_filler_is_one_word_that_is_no_number(tmp_path, line):
    assert "must be one word, and no number" in refused(tmp_path, ENGLISH + line + "\n")


def test_the_same_entry_twice_and_a_second_form_are_read(tmp_path):
    (tmp_path / "en.txt").write_text(ENGLISH + "cardinal 6 six\ncardinal 6 sixe\n", "utf-8")
    table = load_table(tmp_path / "en.txt")
    assert (table.values["sixe"], table.written[6, "cardinal"]) == ((6, "cardinal"), "six")


def test_the_shipped_tables_load_with_their_multipliers_largest_first():
    for language, alone in (("en", set()), ("fr", {"cent", "mille"})):
        table = table_for(language)
        assert [m.value for m in table.multipliers] == [1_000_000, 1000, 100]
        assert {w for m in table.multipliers for w in m.alone} == alone
    assert (table_for("en").fillers, table_for("fr").fillers) == ({"and"}, frozenset())


@pytest.mark.parametrize(
    "line",
    ["cardinal 100 hundert", "ordinal 100 hundredth", "ordinal 0 zeroth", "times 1000 hundred",
     "times 1 once", "times 0 none"],
)  # fmt: skip
def test_an_entry_out_of_its_range_or_a_multiplier_of_two_values_is_refused(tmp_path, line):
    assert refused(tmp_path, ENGLISH + line + "\n").startswith("xx.txt: ")


def test_a_table_that_is_missing_or_is_no_text_is_refused_by_name(tmp_path):
    with pytest.raises(ValueError, match=r"xx\.txt: cannot be read"):
        load_table(tmp_path / "xx.txt")
    (tmp_path / "yy.txt").write_bytes(b"cardinal 0 z\xe9ro\n")
    with pytest.raises(ValueError, match=r"yy\.txt: cannot be read"):
        load_table(tmp_path / "yy.txt")


@pytest.mark.parametrize("language", ["../numbers/en", "EN", "", "en.txt", "zz"])
def test_a_language_is_a_short_lower_case_code_with_a_table(language):
    with pytest.raises(ValueError):
        table_for(language)
