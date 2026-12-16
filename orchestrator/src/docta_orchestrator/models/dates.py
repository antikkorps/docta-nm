"""A seen date read as its year alone: "on March 29, 1432" is "in 1432".

Month and day are decor, the year is the fact (worldgen's crate::dates). The
rules and the keyword model both read past a seen date; a form held out for
val or ood is left as it is, like every held-out wording.
"""

import re

from docta_orchestrator.models.templates import DATES, MONTHS


def _date(form: str) -> re.Pattern[str]:
    """A seen date form after the word that brings it in, its year a group."""
    slots = {"{m}": "(?:" + "|".join(MONTHS) + ")", "{d}": r"\d{1,2}",
             "{D}": r"\d{1,2}(?:st|nd|rd|th)", "{y}": r"(?P<year>\d+)"}  # fmt: skip
    date = re.escape(form)
    for slot, pattern in slots.items():
        date = date.replace(re.escape(slot), pattern)
    # The year must end the date: "March 29th" is no year 29, and "March 29,
    # 1432" none either. A comma before words ("1432, the records say") is
    # the sentence going on.
    return re.compile(r"\b(?P<word>[Ii]n|[Oo]n|since|to) " + date + r"(?!\w|, ?\d)")


_DATES = [_date(form) for form in DATES]


def _year(m: re.Match[str]) -> str:
    word = {"on": "in", "On": "In"}.get(m["word"], m["word"])
    return f"{word} {m['year']}"


def undated(sentence: str) -> str:
    """The sentence with each seen date read as its year alone."""
    for pattern in _DATES:
        sentence = pattern.sub(_year, sentence)
    return sentence
