"""Number words to their value and back, from a language's table.

"six" is 6, "twenty-one" 21, "third" the rank 3. The core points at the
words in what it read; this tool gives code the value to compare or to
compute with, and the trace keeps both. It converts what it is handed and
nothing else: it never looks for a number in a text, so "one Member State"
or "third party" only reach it if the core pointed there.

Words the table does not make a number of give no value. Below 100 every
number is listed, so "twenty thirty" is none; above, a multiplier takes a
count before it and a smaller number after it ("two hundred and five"), the
only rule in code. Ordinals above 99, fractions ("two-thirds") and "a
hundred" are not read yet, and say so by giving no value.

Read leniently, on purpose: case, hyphen or space, the agreement of a
multiplier ("deux cent", "trois cents un") and a filler before any smaller
number ("one thousand and two hundred"). A text that errs there still says
one number, and no other.
"""

from docta_orchestrator.tools.contract import Reading
from docta_orchestrator.tools.number_table import KINDS, Multiplier, Table, normal

TOOL = "number_words"
# Counts of the largest multiplier stay below it: "two thousand million" is
# no way a table's largest word is used.
TOP_COUNT = 1000
# No listed value is longer; Python refuses to read thousands of digits.
LONGEST = 40


def read_number(words: str, table: Table) -> Reading:
    """The value and kind ("cardinal" or "ordinal") the words say."""
    said = normal(words)
    found = table.values.get(said)
    if found is None:
        value = _composed(said.split(), table.multipliers, table)
        found = None if value is None else (value, "cardinal")
    if found is None:
        return Reading(tool=TOOL, error="not a number word")
    return Reading(tool=TOOL, values={"value": str(found[0]), "kind": found[1]})


def write_number(value: str, kind: str, table: Table) -> Reading:
    """The words the table writes first for a value it lists."""
    if kind not in KINDS:
        return Reading(tool=TOOL, error="unknown kind")
    if not (value.isascii() and value.isdigit() and len(value) <= LONGEST):
        return Reading(tool=TOOL, error="not a number")
    words = table.written.get((int(value), kind))
    if words is None:
        return Reading(tool=TOOL, error="no word for this value")
    return Reading(tool=TOOL, values={"words": words})


def _composed(tokens: list[str], multipliers: tuple[Multiplier, ...], table: Table) -> int | None:
    """A number of one or more, made of listed cardinals and these
    multipliers (the largest first): read around the largest one it holds."""
    for i, m in enumerate(multipliers):
        at = [j for j, token in enumerate(tokens) if token in m.words]
        if at:
            # A second one ("one hundred hundred") falls in the count or the
            # rest, which hold smaller multipliers only: no number.
            smaller = multipliers[i + 1 :]
            count = _count(tokens[: at[0]], tokens[at[0]], m, smaller, table)
            rest = _rest(tokens[at[0] + 1 :], smaller, table)
            limit = multipliers[i - 1].value // m.value if i else TOP_COUNT
            fits = count is not None and rest is not None and count < limit
            return count * m.value + rest if fits else None
    value, kind = table.values.get(" ".join(tokens), (0, ""))
    return value if kind == "cardinal" and value else None  # no "one hundred zero"


def _count(
    tokens: list[str], word: str, m: Multiplier, smaller: tuple[Multiplier, ...], table: Table
) -> int | None:
    """How many of the multiplier: said before it, but for a count of one
    that a language leaves out ("cent"), which is then never said."""
    if not tokens:
        return 1 if word in m.alone else None
    said = _composed(tokens, smaller, table)
    return None if m.alone and said == 1 else said


def _rest(tokens: list[str], smaller: tuple[Multiplier, ...], table: Table) -> int | None:
    """What follows the multiplier: nothing, or a smaller number, after a
    filler where the language has one ("and")."""
    if not tokens:
        return 0
    if tokens[0] in table.fillers:
        tokens = tokens[1:]
    return _composed(tokens, smaller, table)
