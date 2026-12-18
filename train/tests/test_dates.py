"""A date's numbers by their role: the day and the year stop being one token."""

import pytest
from docta_orchestrator.search import Hit
from docta_train.dates import DAY, YEAR, roles
from docta_train.evaluate_data import Example
from docta_train.fit_read import fit_read
from docta_train.reader import ReadPredictor, aligned
from docta_train.reading import WORD
from docta_train.words import Vocab
from test_fit_read import TINY, examples


def read(text):
    words = WORD.findall(text)
    return [(words[i], role) for i, role in sorted(roles(words).items())]


@pytest.mark.parametrize(
    "text",
    [
        "born on 3 July 1970.",
        "born on July 3, 1970.",
        "born on July 3rd, 1970.",
        "born on 3rd July 1970.",
        "born on the 3rd of July 1970.",
        "born on the 3 of July of 1970.",
        "born on 3 July, 1970.",
        "born on July the 3rd, 1970.",
        "born on July the 3, 1970.",
    ],
)
def test_every_way_to_write_a_full_date_gives_its_day_and_its_year(text):
    assert read(text) == [("3", DAY), ("1970", YEAR)]


@pytest.mark.parametrize("text", ["born in July 1970, the records say.", "back to July of 1970."])
def test_a_month_and_a_year_hold_no_day(text):
    assert read(text) == [("1970", YEAR)]


def test_a_year_of_two_digits_is_still_the_year():
    assert read("born on 3 July 20.") == [("3", DAY), ("20", YEAR)]
    assert read("born on July 3, 20.") == [("3", DAY), ("20", YEAR)]
    assert read("back to July of 20.") == [("20", YEAR)]


def test_a_number_outside_a_date_has_no_role():
    assert read("Varnelle counts 93062 people. It was founded in 1432, at 310 metres.") == []
    assert read("A height of 194 centimetres. Born in July.") == []


def test_two_dates_in_one_text_are_each_read():
    assert read("Born on 3 July 1970. Founded on May 12th, 1432.") == [
        ("3", DAY), ("1970", YEAR), ("12", DAY), ("1432", YEAR),
    ]  # fmt: skip


def test_a_number_after_the_year_is_no_part_of_the_date():
    assert read("born on 3 July 1970, 12 years before.") == [("3", DAY), ("1970", YEAR)]
    assert read("born in July 1970, 12 years before.") == [("1970", YEAR)]


def test_a_long_number_is_never_a_day():
    assert read("In 1970 May was cold.") == []
    assert read("born in July 1970, 12 years before.") == [("1970", YEAR)]
    assert read("born in July 197, 12 years before.") == [("197", YEAR)]


def test_a_day_after_the_month_needs_no_comma_and_no_year():
    assert read("born on July 3 1970.") == [("3", DAY), ("1970", YEAR)]
    assert read("born on July 3rd 1970.") == [("3", DAY), ("1970", YEAR)]
    assert read("The July 4th celebrations drew 5000 people.") == [("4", DAY)]


def test_with_a_day_before_the_month_the_number_after_is_the_year_alone():
    assert read("born on 3 July 20, 1432 people came.") == [("3", DAY), ("20", YEAR)]


def test_only_of_and_an_ordinal_may_stand_between_a_day_and_its_month():
    assert read("12 people in July 1970.") == [("1970", YEAR)]
    assert read("12 th people July 1970.") == [("1970", YEAR)]
    assert read("12 on of July 1970.") == [("1970", YEAR)]


def test_the_before_a_number_after_the_month_only_opens_a_day():
    assert read("In July the 1970 census counted 12 people.") == []
    assert read("On July the 3rd they left.") == [("3", DAY)]
    assert read("In July of the 3 kings.") == []
    assert read("On 3 July the 5 kings came.") == [("3", DAY)]


def test_a_comma_after_the_month_only_leads_to_the_year_once_a_day_is_read():
    assert read("In July, 1970 people came.") == []


def test_a_month_is_read_by_its_capital():
    # "march" and "may" are also plain words: only the capitalised name counts.
    assert read("They march 5 miles and may 3 times rest.") == []


def test_known_limit_a_number_after_a_day_and_a_comma_passes_for_the_year():
    # The price of reading "July 3, 20" as a year of two digits.
    assert read("born on July 3, 12 years before.") == [("3", DAY), ("12", YEAR)]


BORN = Hit("s1", "Portrait of Orlan", "Orlan was born on 3 July 1970 and is 194 centimetres.", 0.9)
QUESTION = "In what year was Orlan born?"


def built(date_roles):
    worlds = [Example(f"w{k}", "q", "train", QUESTION, (BORN,), True) for k in (1, 2)]
    return Vocab.build(worlds, 2, date_roles=date_roles)


def numbers(vocab):
    return [t for t in vocab.tokens(QUESTION, [BORN]) if t in ("<num>", DAY, YEAR)]


def test_without_roles_every_number_is_the_same_token():
    assert numbers(built(False)) == ["<num>", "<num>", "<num>"]
    assert DAY not in built(False).words


def test_with_roles_a_date_reads_apart_and_other_numbers_stay():
    assert numbers(built(True)) == [DAY, YEAR, "<num>"]


def test_tokens_stay_aligned_with_the_words_read_points_at():
    v = built(True)
    tokens, words = v.tokens(QUESTION, [BORN]), [w for w, _ in aligned(QUESTION, [BORN])]
    assert len(tokens) == len(words)
    assert words[tokens.index(DAY)] == "3" and words[tokens.index(YEAR)] == "1970"
    assert Vocab(v.words).tokens(QUESTION, [BORN]) == v.tokens(QUESTION, [BORN])


def test_a_core_trained_on_roles_is_served_reading_them(tmp_path):
    fit_read(examples("train", 16), examples("val", 4), tmp_path, TINY,
             epochs=1, batch=8, lr=3e-3, seed=0, date_roles=True)  # fmt: skip
    assert numbers(ReadPredictor(tmp_path / "model.pt").vocab) == [DAY, YEAR, "<num>"]


def test_a_core_trained_without_them_is_served_without(tmp_path):
    fit_read(examples("train", 16), examples("val", 4), tmp_path, TINY,
             epochs=1, batch=8, lr=3e-3, seed=0)  # fmt: skip
    assert numbers(ReadPredictor(tmp_path / "model.pt").vocab) == ["<num>", "<num>", "<num>"]
