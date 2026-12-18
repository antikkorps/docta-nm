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
DAY_DIGITS = 2  # a longer number beside a month is a year or a count, never its day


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
    return at if small(words, at) else None


def after(words: Sequence[str], month: int, has_day: bool) -> dict[int, str]:
    """ "July 1970", "July of 1970", after a day "3 July, 1970"; and with no
    day before the month: "July 3, 1970", "July 3rd 1970", "July the 3rd,
    1970", or "July 3" alone, a day more often than a year."""
    lead = words[month + 1 : month + 2]
    if lead == ["the"] and not has_day:
        return day_then_year(words, month + 2) if small(words, month + 2) else {}
    skipped = lead == ["of"] or (lead == [","] and has_day)
    first = month + 2 if skipped else month + 1
    if not number(words, first):
        return {}
    if has_day or skipped or not small(words, first):
        return {first: YEAR}
    return day_then_year(words, first)


def day_then_year(words: Sequence[str], day: int) -> dict[int, str]:
    year = year_after_day(words, day)
    return {day: DAY} if year is None else {day: DAY, year: YEAR}


def year_after_day(words: Sequence[str], day: int) -> int | None:
    at = day + 1
    if at < len(words) and words[at] in ORDINAL:
        at += 1
    if at < len(words) and words[at] == ",":
        at += 1
    return at if number(words, at) else None


def number(words: Sequence[str], at: int) -> bool:
    return 0 <= at < len(words) and words[at].isdigit()


def small(words: Sequence[str], at: int) -> bool:
    return number(words, at) and len(words[at]) <= DAY_DIGITS
