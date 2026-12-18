"""The numbers of a date, read by the date's grammar: which is its day, which
its year. Deterministic, from the words alone: the core sees a role, never a
value, so a year stays a year whether it is written "1920" or "20". English
month names for now: they belong to the language, and will come from its
pack. Eras (BC, AD) are not read yet."""

from collections.abc import Sequence

DAY, YEAR = "<day>", "<year>"
DATE_ROLES = (DAY, YEAR)
MONTHS = frozenset(
    ("January", "February", "March", "April", "May", "June", "July", "August",
     "September", "October", "November", "December")
)  # fmt: skip
ORDINAL = frozenset(("st", "nd", "rd", "th"))
DAY_DIGITS = 2  # "July 1970, 12 ..." is a year then another number, not a day then a year


def roles(words: Sequence[str]) -> dict[int, str]:
    """Position of each number that belongs to a date, with its role."""
    out: dict[int, str] = {}
    for at, word in enumerate(words):
        if word in MONTHS:
            day = day_before(words, at)
            if day is not None:
                out[day] = DAY
            out.update(after(words, at, day is not None))
    return out


def day_before(words: Sequence[str], month: int) -> int | None:
    """ "3 July", "3rd July", "the 3rd of July"."""
    at = month - 1
    if at >= 0 and words[at] == "of":
        at -= 1
    if at >= 0 and words[at] in ORDINAL:
        at -= 1
    return at if at >= 0 and words[at].isdigit() else None


def after(words: Sequence[str], month: int, has_day: bool) -> dict[int, str]:
    """ "July 1970", "July of 1970", and with no day before: "July 3, 1970",
    "July 3rd, 1970"."""
    first = month + 2 if words[month + 1 : month + 2] == ["of"] else month + 1
    if not number(words, first):
        return {}
    comma = first + 2 if words[first + 1 : first + 2] and words[first + 1] in ORDINAL else first + 1
    day_first = not has_day and len(words[first]) <= DAY_DIGITS
    if day_first and words[comma : comma + 1] == [","] and number(words, comma + 1):
        return {first: DAY, comma + 1: YEAR}
    return {first: YEAR}


def number(words: Sequence[str], at: int) -> bool:
    return at < len(words) and words[at].isdigit()
